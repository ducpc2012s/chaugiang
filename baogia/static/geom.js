// Hình học mặt bằng dùng chung cho bản vẽ 2D và 3D: chỉ phục vụ thao tác kéo thả.
// Diện tích, khối lượng, tiền và cảnh báo chính thức đều do lõi Rust tính.
export const SHARED = 400;
export const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
export const rad = a => a * Math.PI / 180;
export const depth = o => Math.max(o.d, 8);
export const top = o => o.z + o.h + (o.stone ? 40 : 0);
export const isProduct = o => o.kind === 'sp';

/** Đọc số đo: "3650", "3.650", "3,65" (mét), "3.65m", "365cm" → mm. */
export function readMm(t) {
  let s = String(t).trim().toLowerCase().replace(/\s/g, '');
  const u = /(mm|cm|m)$/.exec(s)?.[1];
  if (u) s = s.slice(0, -u.length);
  if (!/^-?\d+([.,]\d+)*$/.test(s)) return null;
  if (u === 'mm' || u === 'cm') { const n = parseFloat(s.replace(',', '.')); return Math.round(u === 'cm' ? n * 10 : n); }
  if (!u && /^-?\d{1,3}(\.\d{3})+$/.test(s)) return parseInt(s.replace(/\./g, ''), 10);
  if (/[.,]/.test(s) || u === 'm') return Math.round(parseFloat(s.replace(',', '.')) * 1000);
  return parseInt(s, 10);
}
export const fmt = n => Math.round(n).toString().replace(/\B(?=(\d{3})+(?!\d))/g, '.');

export const area2 = p => p.reduce((s, a, i) => { const b = p[(i + 1) % p.length]; return s + a[0] * b[1] - b[0] * a[1]; }, 0);

/** Các mặt tường của phòng. Tường tự do coi như "phòng" có đúng một mặt: bên phải khi đi từ a tới b. */
export function walls(room) {
  if (room.a) {
    const { a, b, thick } = room, len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, u = [(b[0] - a[0]) / len, (b[1] - a[1]) / len], n = [-u[1], u[0]], k = thick / 2;
    return [{ i: 0, a: [a[0] + n[0] * k, a[1] + n[1] * k], b: [b[0] + n[0] * k, b[1] + n[1] * k], u, n, len }];
  }
  const p = room.pts, sign = area2(p) >= 0 ? 1 : -1;
  return p.map((a, i) => {
    const b = p[(i + 1) % p.length], dx = b[0] - a[0], dy = b[1] - a[1], len = Math.hypot(dx, dy) || 1;
    const u = [dx / len, dy / len];
    return { i, a, b, u, n: [-u[1] * sign, u[0] * sign], len };
  });
}
/** Các góc ngoài của tường (dịch ra `t` mm, nối góc nhọn có giới hạn). */
export function outer(room, t = room.thick) {
  const w = walls(room), n = w.length;
  return room.pts.map((p, i) => {
    const a = w[(i + n - 1) % n].n, b = w[i].n, k = 1 + a[0] * b[0] + a[1] * b[1];
    const s = t / Math.max(k, t < 0 ? 0.02 : 0.35);
    return [p[0] - (a[0] + b[0]) * s, p[1] - (a[1] + b[1]) * s];
  });
}
export function contains(room, x, y) {
  let inside = false;
  const p = room.pts;
  for (let i = 0, j = p.length - 1; i < p.length; j = i++) {
    const [ax, ay] = p[i], [bx, by] = p[j];
    if ((ay > y) !== (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax) inside = !inside;
  }
  return inside;
}
/** Mọi thứ gắn được cửa: phòng và tường tự do. */
export const hosts = d => [...d.rooms, ...d.walls];
/** Chân tường tự do: đầu nối với tường khác kéo dài nửa bề dày cho kín góc. */
export function freePoly(d, w) {
  const f = walls(w)[0], t = w.thick;
  const ext = p => Math.max(0, ...d.walls.filter(o => o !== w && [o.a, o.b].some(q => Math.max(Math.abs(q[0] - p[0]), Math.abs(q[1] - p[1])) <= 2)).map(o => o.thick / 2));
  const lo = -ext(w.a), hi = f.len + ext(w.b);
  return [[lo, 0], [hi, 0], [hi, t], [lo, t]].map(([s, k]) => [f.a[0] + f.u[0] * s - f.n[0] * k, f.a[1] + f.u[1] * s - f.n[1] * k]);
}
const inPoly = (pts, x, y) => contains({ pts }, x, y);
const near = (p, a, b) => { const dx = b[0] - a[0], dy = b[1] - a[1], t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1), 0, 1); return [a[0] + dx * t, a[1] + dy * t]; };
const edgeDist = (pts, p) => Math.min(...pts.map((a, i) => { const q = near(p, a, pts[(i + 1) % pts.length]); return Math.hypot(q[0] - p[0], q[1] - p[1]); }));
/** Phòng `c` nằm trọn trong phòng `r` (được chung mặt tường). */
export function holds(r, c) {
  if (r === c || Math.abs(area2(c.pts)) >= Math.abs(area2(r.pts))) return false;
  const w = walls(c)[0];
  return contains(r, w.a[0] + w.u[0] * w.len / 2 + w.n[0] * 5, w.a[1] + w.u[1] * w.len / 2 + w.n[1] * 5) && c.pts.every(p => contains(r, ...p) || edgeDist(r.pts, p) <= 2);
}
/** Số lớp phòng bao ngoài. */
export const level = (d, r) => d.rooms.filter(q => holds(q, r)).length;
export const parent = (d, r) => d.rooms.filter(q => holds(q, r)).sort((a, b) => Math.abs(area2(a.pts)) - Math.abs(area2(b.pts)))[0];
/** Khối tường đứng trong lòng phòng: phòng con và tường tự do. */
export const blocks = (d, r) => [...d.rooms.filter(c => holds(r, c)).map(c => outer(c)), ...d.walls.map(w => freePoly(d, w))];
/** Những thứ đi theo khi dời phòng. */
export function cargo(d, r) {
  const at = p => contains(r, ...p) || edgeDist(r.pts, p) <= 2;
  return { objects: d.objects.filter(o => contains(r, o.x, o.y)), rooms: d.rooms.filter(c => holds(r, c)), walls: d.walls.filter(w => at(w.a) && at(w.b)) };
}
/** Lòng trần giật cấp; null nếu trần phẳng hoặc viền rộng quá nửa phòng. */
export function inset(r, b) {
  const p = outer(r, -b).map(q => q.map(Math.round)), ok = walls(r).every((w, i) => { const q = p[(i + 1) % p.length]; return (q[0] - p[i][0]) * w.u[0] + (q[1] - p[i][1]) * w.u[1] > 1; });
  return ok ? p : null;
}
export const tray = r => (r.ceil?.drop > 0 ? inset(r, r.ceil.border) : null);
/** Trần thấp nhất phía trên một vật. */
export const ceilingOver = (r, o) => { const t = tray(r); return t && corners(o).some(p => !inPoly(t, ...p) && edgeDist(t, p) > 1) ? r.h - r.ceil.drop : r.h; };

// ------------------------------------------------------------- Bắt điểm khi vẽ
/** Điểm đáng bám gần `p`: góc, giao điểm, trung điểm, chân vuông góc, rồi tới cạnh tường. */
export function osnap(d, p, tol, { from = null, skip = [], pts = [] } = {}) {
  const segs = [], out = [], add = (q, label, sym, bias) => { const r = Math.hypot(q[0] - p[0], q[1] - p[1]); if (r <= tol && !(from && Math.hypot(q[0] - from[0], q[1] - from[1]) < 5)) out.push({ p: q.map(Math.round), label, sym, k: r + bias * tol }); };
  const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], ring = (q, corner) => q.forEach((a, i) => { segs.push([a, q[(i + 1) % q.length]]); if (corner) add(a, 'Góc', 'end', 0); });
  pts.forEach((q, i) => add(q, i ? 'Điểm đã vẽ' : 'Điểm đầu', 'end', -0.3));
  for (const r of d.rooms) if (!skip.includes(r)) { ring(r.pts, true); ring(outer(r), true); r.pts.forEach((a, i) => add(mid(a, r.pts[(i + 1) % r.pts.length]), 'Trung điểm', 'mid', 0.3)); }
  for (const w of d.walls) if (!skip.includes(w)) { add(w.a, 'Đầu tường', 'end', -0.1); add(w.b, 'Đầu tường', 'end', -0.1); add(mid(w.a, w.b), 'Trung điểm', 'mid', 0.3); ring(freePoly(d, w), true); }
  const by = segs.map(([a, b]) => ({ a, b, q: near(p, a, b) })).filter(s => Math.hypot(s.q[0] - p[0], s.q[1] - p[1]) <= tol);
  const cross = (a, b, c, e) => { const r = [b[0] - a[0], b[1] - a[1]], s = [e[0] - c[0], e[1] - c[1]], den = r[0] * s[1] - r[1] * s[0]; if (Math.abs(den) < 1e-6 * Math.hypot(...r) * Math.hypot(...s)) return null; const t = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / den, u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den; return t >= -1e-6 && t <= 1 + 1e-6 && u >= -1e-6 && u <= 1 + 1e-6 ? [a[0] + r[0] * t, a[1] + r[1] * t] : null; };
  by.forEach((s, i) => {
    for (const t of by.slice(i + 1)) { const q = cross(s.a, s.b, t.a, t.b); if (q) add(q, 'Giao điểm', 'x', 0.15); }
    // Kẻ thẳng ngang / dọc từ điểm trước tới đúng mặt tường.
    if (from) for (const far of [[1e6, 0], [0, 1e6]]) { const q = cross([from[0] - far[0], from[1] - far[1]], [from[0] + far[0], from[1] + far[1]], s.a, s.b); if (q) add(q, 'Chạm tường', 'x', 0.35); }
    add(s.q, 'Trên cạnh tường', 'edge', 0.9);
  });
  return out.sort((a, b) => a.k - b.k)[0] || null;
}
/** Các góc sẵn có, để canh thẳng hàng. */
export const anchors = (d, skip = []) => [...d.rooms.filter(r => !skip.includes(r)).flatMap(r => r.pts), ...d.walls.filter(w => !skip.includes(w)).flatMap(w => [w.a, w.b])];

export function bounds(list) {
  const xs = list.map(p => p[0]), ys = list.map(p => p[1]);
  return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
}
/** Điểm ghi tên phòng: trọng tâm, hoặc điểm giữa một góc nếu trọng tâm rơi ra ngoài (phòng chữ L). */
export function labelPoint(room, avoid = []) {
  if (avoid.length) {
    const c = labelPoint(room); if (!avoid.some(q => inPoly(q, ...c))) return c;
    // Tâm phòng bị phòng con chiếm: lấy chỗ thoáng nhất còn lại.
    const b = bounds(room.pts), n = 14; let best = [c, -1];
    for (let i = 1; i < n; i++) for (let k = 1; k < n; k++) { const p = [b[0] + (b[2] - b[0]) * i / n, b[1] + (b[3] - b[1]) * k / n]; if (!contains(room, ...p) || avoid.some(q => inPoly(q, ...p))) continue; const m = Math.min(edgeDist(room.pts, p), ...avoid.map(q => edgeDist(q, p))); if (m > best[1]) best = [p, m]; }
    return best[0];
  }
  const p = room.pts, a = area2(p) || 1;
  let x = 0, y = 0;
  p.forEach((q, i) => { const r = p[(i + 1) % p.length], c = q[0] * r[1] - r[0] * q[1]; x += (q[0] + r[0]) * c; y += (q[1] + r[1]) * c; });
  x /= 3 * a; y /= 3 * a;
  if (contains(room, x, y)) return [x, y];
  const b = bounds(p), c = [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2];
  return contains(room, ...c) ? c : [(p[0][0] + p[1][0] + p[2][0]) / 3, (p[0][1] + p[1][1] + p[2][1]) / 3];
}

/** Cửa nhìn từ một mặt tường, gồm cả cửa khai ở phòng phía bên kia, hoặc ở phòng bao ngoài có chung mặt tường. */
export function holes(rooms, room, wall) {
  const own = room.openings.filter(o => o.wall === wall.i).map(o => ({ at: o.at, w: o.w, h: o.h, sill: o.sill, o, own: true }));
  for (const other of rooms) {
    if (other === room || !other.openings.length) continue;
    const ow = walls(other);
    for (const o of other.openings) {
      const w = ow[o.wall];
      if (!w) continue;
      const dot = w.n[0] * wall.n[0] + w.n[1] * wall.n[1], gap = -((w.a[0] - wall.a[0]) * wall.n[0] + (w.a[1] - wall.a[1]) * wall.n[1]);
      const back = dot < -0.999 && gap >= -2 && gap <= SHARED, same = dot > 0.999 && Math.abs(gap) <= 2 && (holds(other, room) || holds(room, other));
      if (!back && !same) continue;
      const s = t => (w.a[0] + w.u[0] * t - wall.a[0]) * wall.u[0] + (w.a[1] + w.u[1] * t - wall.a[1]) * wall.u[1];
      const p = s(o.at), q = s(o.at + o.w), lo = Math.max(0, Math.min(p, q)), hi = Math.min(wall.len, Math.max(p, q));
      if (hi - lo > 1) own.push({ at: lo, w: hi - lo, h: o.h, sill: o.sill, o, gap: same ? 0 : gap });
    }
  }
  return own;
}

// ------------------------------------------------------------- Vật đặt trong phòng
export const toPlan = (o, lx, lz) => { const c = Math.cos(rad(o.rot)), s = Math.sin(rad(o.rot)); return [o.x + lx * c - lz * s, o.y + lx * s + lz * c]; };
export const toLocal = (o, x, y) => { const c = Math.cos(rad(o.rot)), s = Math.sin(rad(o.rot)), dx = x - o.x, dy = y - o.y; return [dx * c + dy * s, -dx * s + dy * c]; };
export const corners = o => { const a = o.w / 2, b = depth(o) / 2; return [[-a, -b], [a, -b], [a, b], [-a, b]].map(p => toPlan(o, ...p)); };
/** Sâu nhánh của tủ góc chữ L, null nếu là đồ hình chữ nhật. Trang thiết kế cài hàm đọc cấu tạo tủ. */
let armFn = () => null;
export const setArm = f => { armFn = f; };
export const arm = o => armFn(o);
const rect = (o, x0, z0, x1, z1) => [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(p => toPlan(o, ...p));
/** Chân đế gồm một hình chữ nhật, tủ góc là hai. */
export const pieces = o => { const m = arm(o), a = o.w / 2, b = depth(o) / 2; return m ? [rect(o, -a, -b, a, m - b), rect(o, -a, -b, m - a, b)] : [corners(o)]; };
/** Đường bao trong toạ độ của vật. */
export const outlineLocal = o => { const m = arm(o), a = o.w / 2, b = depth(o) / 2; return m ? [[-a, -b], [a, -b], [a, m - b], [m - a, m - b], [m - a, b], [-a, b]] : [[-a, -b], [a, -b], [a, b], [-a, b]]; };
/** Phòng nhỏ nhất chứa điểm, để phòng con được chọn trước phòng bao ngoài. */
export const roomAt = (d, x, y) => d.rooms.filter(r => contains(r, x, y)).sort((a, b) => Math.abs(area2(a.pts)) - Math.abs(area2(b.pts)))[0];
/** Mặt tường quay về phía điểm (x, y) của tường tự do và mặt ngoài của phòng con. */
function backs(d, x, y, rc) {
  const flip = (w, t) => ({ a: [w.b[0] - w.n[0] * t, w.b[1] - w.n[1] * t], b: [w.a[0] - w.n[0] * t, w.a[1] - w.n[1] * t], u: [-w.u[0], -w.u[1]], n: [-w.n[0], -w.n[1]], len: w.len });
  const out = d.walls.flatMap(r => walls(r).flatMap(w => [{ r, w, back: false }, { r, w: flip(w, r.thick), back: true }]));
  if (rc) for (const r of d.rooms) if (holds(rc, r)) for (const w of walls(r)) out.push({ r, w: flip(w, r.thick), back: true });
  return out.map(f => ({ ...f, holes: f.r.openings.filter(o => o.wall === (f.w.i ?? o.wall) && (f.r.a || onWall(f, o))).map(o => ({ at: f.back ? f.w.len - o.at - o.w : o.at, w: o.w, h: o.h, sill: o.sill })) }));
}
const onWall = (f, o) => { const w = walls(f.r)[o.wall]; return w && Math.abs(w.n[0] + f.w.n[0]) + Math.abs(w.n[1] + f.w.n[1]) < 1e-6 && Math.hypot(w.b[0] - w.n[0] * f.r.thick - f.w.a[0], w.b[1] - w.n[1] * f.r.thick - f.w.a[1]) < 1; };
/** Góc phòng lồi gần nhất cho tủ góc: lưng áp một tường, hông trái áp tường kia. */
function cornerSpot(d, o, x, y) {
  let best = null;
  for (const r of d.rooms) { const ws = walls(r); ws.forEach((w, i) => {
    const v = r.pts[i], p = ws[(i + ws.length - 1) % ws.length], cr = p.n[0] * w.n[1] - p.n[1] * w.n[0]; if (Math.abs(cr) < 0.999) return;
    const [L, B] = cr > 0 ? [p, w] : [w, p], out = [L.n[0] - B.n[0], L.n[1] - B.n[1]];
    if (contains(r, v[0] + out[0] * 20, v[1] + out[1] * 20) || contains(r, v[0] - out[0] * 20, v[1] - out[1] * 20)) return;
    const c = [v[0] + L.n[0] * o.w / 2 + B.n[0] * o.d / 2, v[1] + L.n[1] * o.w / 2 + B.n[1] * o.d / 2], k = Math.hypot(c[0] - x, c[1] - y);
    if (k < 700 && (!best || k < best.k)) best = { k, x: c[0], y: c[1], rot: facing(B.n), wall: B };
  }); }
  return best;
}
const facing = n => Math.round((Math.atan2(-n[0], n[1]) * 180 / Math.PI + 360) % 360 * 1000) / 1000;
const zHit = (a, b) => a.z < top(b) - 2 && b.z < top(a) - 2;
const ghost = k => ['tham', 'den-tha', 'den-op', 'rem', 'o-dien', 'cong-tac', 'tu-dien', 'cap-nuoc', 'thoat-nuoc', 'ong-gas', 'tranh'].includes(k);

/** Vị trí tốt nhất khi kéo vật tới (x, y): áp lưng vào tường, khít cạnh nhau, vào góc. */
export function snap(d, o, x, y, { tol = 120, free = false, wall = true } = {}) {
  if (free) return { x: Math.round(x), y: Math.round(y), rot: o.rot };
  const dep = depth(o);
  let best = null;
  const rc = roomAt(d, x, y);
  if (arm(o)) { const c = cornerSpot(d, o, x, y); if (c) return c; }
  if (wall) {
    for (const f of backs(d, x, y, rc)) {
      const px = x - f.w.a[0], py = y - f.w.a[1], s = px * f.w.u[0] + py * f.w.u[1], dist = px * f.w.n[0] + py * f.w.n[1];
      if (s < 0 || s > f.w.len || dist < -f.r.thick / 2 || dist > dep / 2 + 350) continue;
      const score = Math.abs(dist - dep / 2); if (!best || score < best.score) best = { score, w: f.w, s, r: f.r, holes: f.holes };
    }
    for (const r of d.rooms) for (const w of walls(r)) {
      const px = x - w.a[0], py = y - w.a[1], s = px * w.u[0] + py * w.u[1], dist = px * w.n[0] + py * w.n[1];
      if (s < -150 || s > w.len + 150 || dist < -200 || dist > dep / 2 + 350) continue;
      if (!contains(r, x, y) && dist > 0) continue;
      const score = Math.abs(dist - dep / 2) + (r === rc ? 0 : 200);
      if (!best || score < best.score) best = { score, w, s, r };
    }
  }
  if (best) {
    const { w, r } = best, rot = facing(w.n);
    const h = o.w / 2, cand = [h, w.len - h];
    const span = pts => { const c = pts.map(p => [(p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1], (p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1]]);
      const lo = Math.min(...c.map(p => p[0])), hi = Math.max(...c.map(p => p[0])), n0 = Math.min(...c.map(p => p[1])), n1 = Math.max(...c.map(p => p[1])); return n0 > dep || n1 < 1 ? null : [lo, hi]; };
    for (const q of d.objects) {
      if (q === o || q.id === o.id || ghost(q.kind) || q.kind === 'tham') continue;
      for (const pc of pieces(q)) { const e = span(pc); if (!e) continue; const [lo, hi] = e; cand.push(lo - h, hi + h); if (!zHit(q, o)) cand.push(lo + h, hi - h, (lo + hi) / 2); }
    }
    if (rc) for (const b of blocks(d, rc)) { const e = span(b); if (e) cand.push(e[0] - h, e[1] + h); }
    for (const q of best.holes || holes(d.rooms, r, w)) { cand.push(q.at - h, q.at + q.w + h); if (o.z >= q.sill + q.h || top(o) <= q.sill || o.kind === 'rem') cand.push(q.at + q.w / 2); }
    let s = Math.round(best.s / 10) * 10, near = tol;
    for (const c of cand) if (Math.abs(c - best.s) < near) { near = Math.abs(c - best.s); s = c; }
    return { x: w.a[0] + w.u[0] * s + w.n[0] * dep / 2, y: w.a[1] + w.u[1] * s + w.n[1] * dep / 2, rot, wall: w };
  }
  let nx = Math.round(x / 10) * 10, ny = Math.round(y / 10) * 10;
  const t = Math.min(tol, 100), r = rc, q = { ...o, x: 0, y: 0 };
  if (r) for (const w of walls(r)) {
    const e = Math.max(...corners(q).map(p => -(p[0] * w.n[0] + p[1] * w.n[1])));
    const dist = (nx - w.a[0]) * w.n[0] + (ny - w.a[1]) * w.n[1];
    if (Math.abs(dist - e) < t) { nx += w.n[0] * (e - dist); ny += w.n[1] * (e - dist); }
  }
  let mx = t / 2, my = t / 2;
  for (const p of d.objects) if (p.id !== o.id && !ghost(p.kind) && Math.hypot(p.x - nx, p.y - ny) < 2500) {
    if (Math.abs(p.x - nx) < mx) { mx = Math.abs(p.x - nx); nx = p.x; }
    if (Math.abs(p.y - ny) < my) { my = Math.abs(p.y - ny); ny = p.y; }
  }
  return { x: nx, y: ny, rot: o.rot };
}

/** Khoảng trống bên trái / phải (nhìn từ phía trước) tới tường hoặc vật kế bên. */
export function gaps(d, o) {
  const out = [Infinity, Infinity], dep = depth(o) / 2, w = o.w / 2, m = arm(o), front = m ? m - dep : dep;
  const r = roomAt(d, o.x, o.y);
  if (r) for (const lz of [-dep + 4, (front - dep) / 2, front - 4]) {
    for (const [side, dir] of [[0, -1], [1, 1]]) for (const [i, a] of r.pts.entries()) {
      const p = toLocal(o, ...a), q = toLocal(o, ...r.pts[(i + 1) % r.pts.length]);
      if ((p[1] > lz) === (q[1] > lz)) continue;
      const x = p[0] + (q[0] - p[0]) * (lz - p[1]) / (q[1] - p[1]);
      if (x * dir > 0) out[side] = Math.min(out[side], x * dir - w);
    }
  }
  const things = d.objects.filter(q => q.id !== o.id && !ghost(q.kind) && zHit(q, o)).flatMap(pieces);
  if (r) things.push(...blocks(d, r));
  for (const q of things) {
    const c = q.map(p => toLocal(o, ...p));
    const z0 = Math.min(...c.map(p => p[1])), z1 = Math.max(...c.map(p => p[1]));
    if (z0 > front - 3 || z1 < -dep + 3) continue;
    const lo = Math.min(...c.map(p => p[0])), hi = Math.max(...c.map(p => p[0]));
    if (hi <= -w + 5) out[0] = Math.min(out[0], -w - hi);
    else if (lo >= w - 5) out[1] = Math.min(out[1], lo - w);
  }
  return out.map(v => Number.isFinite(v) ? Math.max(0, Math.round(v)) : null);
}

/** Đổi kích thước về một phía, giữ nguyên phía đối diện. side: l, r, f (trước), t (trên). */
export function resize(o, side, size) {
  size = clamp(Math.round(size), side === 'f' ? 20 : 30, 12000);
  if (side === 't') { o.h = size; return; }
  const g = side === 'f' ? size - o.d : size - o.w;
  [o.x, o.y] = side === 'f' ? toPlan(o, 0, g / 2) : toPlan(o, side === 'r' ? g / 2 : -g / 2, 0);
  if (side === 'f') o.d = size; else o.w = size;
}

// ------------------------------------------------------------- Phòng
/** Thay các góc phòng, giữ cửa đứng yên tại chỗ. */
export function setPts(room, pts) {
  const old = walls(room), at = room.openings.map(o => { const w = old[o.wall]; return [w.a[0] + w.u[0] * o.at, w.a[1] + w.u[1] * o.at]; });
  room.pts = pts.map(p => p.map(Math.round));
  const now = walls(room);
  room.openings.forEach((o, i) => { const w = now[o.wall]; o.at = clamp(Math.round((at[i][0] - w.a[0]) * w.u[0] + (at[i][1] - w.a[1]) * w.u[1]), 0, Math.max(0, Math.round(w.len) - o.w)); });
}
/** Gõ lại chiều dài một tường: đẩy các góc sau nó cho tới khi gặp tường song song. */
export function setWallLength(room, i, len) {
  const w = walls(room), n = w.length, g = len - w[i].len, v = [w[i].u[0] * g, w[i].u[1] * g];
  const pts = room.pts.map(p => [...p]);
  let k = (i + 1) % n;
  for (let step = 0; step < n - 1; step++) {
    pts[k] = [pts[k][0] + v[0], pts[k][1] + v[1]];
    const e = w[k], par = Math.abs(e.u[0] * w[i].u[1] - e.u[1] * w[i].u[0]) < 0.02;
    if (par) {
      if (e.len - (e.u[0] * v[0] + e.u[1] * v[1]) < 100) return false;
      setPts(room, pts); return true;
    }
    k = (k + 1) % n;
    if (k === i) break;
  }
  const only = room.pts.map(p => [...p]), j = (i + 1) % n;
  only[j] = [only[j][0] + v[0], only[j][1] + v[1]];
  setPts(room, only); return true;
}
export function moveWall(room, i, g) {
  const w = walls(room)[i], pts = room.pts.map(p => [...p]), j = (i + 1) % pts.length;
  for (const k of [i, j]) pts[k] = [pts[k][0] + w.n[0] * g, pts[k][1] + w.n[1] * g];
  return pts;
}
/** Dịch chuyển phòng có hít vào phòng bên cạnh, chừa đúng một bề dày tường. */
export function snapRoom(rooms, room, pts, tol) {
  const me = walls({ ...room, pts }), fix = [0, 0];
  for (const ax of [0, 1]) {
    let near = tol;
    for (const a of me) {
      if (Math.abs(a.u[ax]) > 0.01) continue;
      for (const r of rooms) if (r !== room) for (const b of walls(r)) {
        if (Math.abs(b.u[ax]) > 0.01) continue;
        const o = 1 - ax, lo = Math.max(Math.min(a.a[o], a.b[o]), Math.min(b.a[o], b.b[o])), hi = Math.min(Math.max(a.a[o], a.b[o]), Math.max(b.a[o], b.b[o]));
        if (hi - lo < -1500) continue;
        const back = a.n[ax] * b.n[ax] < 0;
        const goal = back ? b.a[ax] + a.n[ax] * Math.max(r.thick, room.thick) : b.a[ax];
        const g = goal - a.a[ax];
        if (Math.abs(g) < near) { near = Math.abs(g); fix[ax] = g; }
      }
    }
  }
  return fix;
}
/** Chiều dài còn thiếu để vòng đo khép kín, dưới dạng các tường cần thêm. */
export function chainPoints(start, steps) {
  const pts = [start];
  for (const s of steps) { const p = pts[pts.length - 1]; pts.push([p[0] + Math.round(Math.cos(rad(s.dir)) * s.len), p[1] + Math.round(Math.sin(rad(s.dir)) * s.len)]); }
  return pts;
}
export function closing(steps) {
  const e = chainPoints([0, 0], steps).at(-1), last = steps.at(-1), h = { len: Math.abs(e[0]), dir: e[0] > 0 ? 180 : 0 }, v = { len: Math.abs(e[1]), dir: e[1] > 0 ? 270 : 90 };
  const order = last && (last.dir % 180 === 0) ? [v, h] : [h, v];
  return order.filter(s => s.len > 0);
}

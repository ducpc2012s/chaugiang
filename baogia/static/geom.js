// Hình học mặt bằng dùng chung cho bản vẽ 2D và 3D: chỉ phục vụ thao tác kéo thả.
// Diện tích, khối lượng, tiền và cảnh báo chính thức đều do lõi Rust tính.
export const SHARED = 600;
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

// ------------------------------------------------------------- Tường thẳng, tường cong
const dot = (a, b) => a[0] * b[0] + a[1] * b[1], sub = (a, b) => [a[0] - b[0], a[1] - b[1]], go = (p, u, k) => [p[0] + u[0] * k, p[1] + u[1] * k], hyp = v => Math.hypot(v[0], v[1]);
export const thickOf = (r, i = 0) => (r.a ? r.thick : r.wt?.[i] || r.thick);
export const arcOf = (r, i = 0) => (r.a ? r.arc || 0 : r.arc?.[i] || 0);
/** Cung tròn dây a–b, độ vồng `s` (dương = sang phải khi đi từ a tới b). `r` mang dấu của `s`. */
export function arcInfo(a, b, s) {
  const c = hyp(sub(b, a)) || 1, u = [(b[0] - a[0]) / c, (b[1] - a[1]) / c], n = [-u[1], u[0]], m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], r = (c * c / 4 + s * s) / (2 * s), turn = 4 * Math.atan(2 * Math.abs(s) / c);
  return { c, r, turn, len: Math.abs(r) * turn, o: go(m, n, s - r), apex: go(m, n, s), n };
}
/** Điểm đầu và các điểm giữa của cung, không gồm b. */
export function arcPts(a, b, s, step = 5) {
  if (!s) return [a];
  const { o, turn } = arcInfo(a, b, s), n = Math.max(2, Math.ceil(turn * 90 / Math.PI / step)) * 2, v = sub(a, o);
  return Array.from({ length: n }, (_, k) => { const t = -Math.sign(s) * turn * k / n, c = Math.cos(t), q = Math.sin(t); return k ? [o[0] + v[0] * c - v[1] * q, o[1] + v[0] * q + v[1] * c] : a; });
}
/** Độ vồng mới khi dây cung đổi chiều dài mà giữ nguyên bán kính. */
export function keepArc(s, c0, c1) {
  if (!s || Math.abs(c0 - c1) < 0.5) return s;
  return arcFor(Math.abs((c0 * c0 / 4 + s * s) / (2 * s)), c1, Math.sign(s), Math.abs(s) > c0 / 2);
}
export function arcFor(r, c, side, major = false) { const h = Math.sqrt(Math.max(0, r * r - c * c / 4)); return Math.round(side * clamp(r <= c / 2 ? c / 2 : major ? r + h : r - h, 1, c)); }
const bent = r => !!r.arc?.some?.(Boolean);
/** Đường bao phòng; tường cong chia thành đoạn 5°. */
export const outline = r => (bent(r) ? r.pts.flatMap((a, i) => arcPts(a, r.pts[(i + 1) % r.pts.length], arcOf(r, i)).map((p, k) => ({ i, p, corner: !k }))) : r.pts.map((p, i) => ({ i, p, corner: true })));
export const poly = r => (bent(r) ? outline(r).map(q => q.p) : r.pts);
const side = (i, a, b, sign, thick, arc = 0) => { const len = hyp(sub(b, a)) || 1, u = [(b[0] - a[0]) / len, (b[1] - a[1]) / len]; return { i, a, b, u, n: [-u[1] * sign, u[0] * sign], len, thick, arc }; };
/** Các mặt tường của phòng; tường cong trả dây cung. Tường tự do coi như "phòng" có đúng một mặt: bên phải khi đi từ a tới b. */
export function walls(room) {
  if (room.a) { const w = side(0, room.a, room.b, 1, room.thick, room.arc || 0), k = room.thick / 2; return [{ ...w, a: go(w.a, w.n, k), b: go(w.b, w.n, k) }]; }
  const p = room.pts, sign = area2(poly(room)) >= 0 ? 1 : -1;
  return p.map((a, i) => side(i, a, p[(i + 1) % p.length], sign, thickOf(room, i), arcOf(room, i)));
}
/** Các đoạn mặt tường thật, tường cong gồm nhiều đoạn cùng số `i`; thứ tự khớp với `poly`. */
export function segs(room) {
  if (!bent(room)) return walls(room);
  const o = outline(room), sign = area2(o.map(q => q.p)) >= 0 ? 1 : -1;
  return o.map((q, k) => side(q.i, q.p, o[(k + 1) % o.length].p, sign, thickOf(room, q.i), arcOf(room, q.i)));
}
/** Mép ngoài của tường (dịch ra `t` mm, mặc định theo bề dày từng tường), thứ tự khớp với `poly`. */
export function outer(room, t, less = 0) {
  const w = segs(room), n = w.length;
  const out = w.map((b, k) => {
    const a = w[(k + n - 1) % n], ta = t ?? a.thick - less, tb = t ?? b.thick - less, c = dot(a.n, b.n);
    let x, y; if (Math.abs(ta - tb) < 1e-9 || 1 - c * c < 0.02) x = y = (Math.abs(ta) > Math.abs(tb) ? ta : tb) / Math.max(1 + c, (t ?? 1) < 0 ? 0.02 : 0.35); else { x = (ta - c * tb) / (1 - c * c); y = (tb - c * ta) / (1 - c * c); }
    return [b.a[0] - a.n[0] * x - b.n[0] * y, b.a[1] - a.n[1] * x - b.n[1] * y];
  });
  if (bent(room)) trim(w, out, k => -(t ?? w[k].thick - less));
  return out;
}
/** Đường dời của cung có thể ngắn hơn cung gốc: bỏ các đoạn đầu cung bị lật, giữ nguyên số đỉnh (đỉnh bị bỏ trùng nhau). Như `Room::trim` trong Rust. */
function trim(w, out, by) {
  const n = w.length, live = w.map(() => true);
  for (;;) {
    const on = w.map((_, k) => k).filter(k => live[k]), m = on.length, at = on.findIndex((k, j) => w[k].arc && (w[on[(j + m - 1) % m]].i !== w[k].i || w[on[(j + 1) % m]].i !== w[k].i) && dot(sub(out[(k + 1) % n], out[k]), w[k].u) < 0);
    if (at < 0 || m <= 3) return;
    const a = on[(at + m - 1) % m], b = on[(at + 1) % m], p = w[a], q = w[b], den = p.u[0] * q.u[1] - p.u[1] * q.u[0]; if (Math.abs(den) < 1e-6) return;
    const e = sub(go(q.a, q.n, by(b)), go(p.a, p.n, by(a))), x = go(go(p.a, p.n, by(a)), p.u, (e[0] * q.u[1] - e[1] * q.u[0]) / den);
    live[on[at]] = false; for (let k = (a + 1) % n; ; k = (k + 1) % n) { out[k] = x; if (k === b) break; }
  }
}
export function contains(room, x, y) {
  let inside = false;
  const p = poly(room);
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
  if (w.arc) {
    const mid = [...arcPts(w.a, w.b, w.arc), w.b], { o, r } = arcInfo(w.a, w.b, w.arc), out = mid.map(p => [(p[0] - o[0]) / r, (p[1] - o[1]) / r]), n = mid.length - 1;
    if (lo < 0) { mid.unshift([mid[0][0] + out[0][1] * lo, mid[0][1] - out[0][0] * lo]); out.unshift(out[0]); }
    if (hi > f.len) { const m = out.at(-1), p = w.b, k = hi - f.len; mid.push([p[0] + m[1] * k, p[1] - m[0] * k]); out.push(m); }
    return [...mid.map((p, k) => go(p, out[k], t / 2)), ...mid.map((p, k) => go(p, out[k], -t / 2)).reverse()];
  }
  return [[lo, 0], [hi, 0], [hi, t], [lo, t]].map(([s, k]) => [f.a[0] + f.u[0] * s - f.n[0] * k, f.a[1] + f.u[1] * s - f.n[1] * k]);
}
export const inPoly = (pts, x, y) => contains({ pts }, x, y);
export const near = (p, a, b) => { const dx = b[0] - a[0], dy = b[1] - a[1], t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1), 0, 1); return [a[0] + dx * t, a[1] + dy * t]; };
export const edgeDist = (pts, p) => Math.min(...pts.map((a, i) => { const q = near(p, a, pts[(i + 1) % pts.length]); return Math.hypot(q[0] - p[0], q[1] - p[1]); }));
const size2 = r => Math.abs(area2(poly(r)));
/** Phòng `c` nằm trọn trong phòng `r` (được chung mặt tường). */
export function holds(r, c) {
  if (r === c || size2(c) >= size2(r)) return false;
  const w = segs(c)[0], me = poly(r);
  return contains(r, w.a[0] + w.u[0] * w.len / 2 + w.n[0] * 5, w.a[1] + w.u[1] * w.len / 2 + w.n[1] * 5) && poly(c).every(p => contains(r, ...p) || edgeDist(me, p) <= 2);
}
/** Số lớp phòng bao ngoài. */
export const level = (d, r) => d.rooms.filter(q => holds(q, r)).length;
export const parent = (d, r) => d.rooms.filter(q => holds(q, r)).sort((a, b) => size2(a) - size2(b))[0];
/** Khối tường đứng trong lòng phòng: phòng con và tường tự do. */
export const blocks = (d, r) => [...d.rooms.filter(c => holds(r, c)).map(c => outer(c)), ...d.walls.map(w => freePoly(d, w))];
/** Những thứ đi theo khi dời phòng. */
export function cargo(d, r) {
  const at = p => contains(r, ...p) || edgeDist(poly(r), p) <= 2;
  return { objects: d.objects.filter(o => contains(r, o.x, o.y)), rooms: d.rooms.filter(c => holds(r, c)), walls: d.walls.filter(w => at(w.a) && at(w.b)) };
}
/** Lòng trần giật cấp; null nếu trần phẳng hoặc viền rộng quá nửa phòng. */
export function inset(r, b) {
  const p = outer(r, -b).map(q => q.map(Math.round)), ok = segs(r).every((w, i) => { const q = p[(i + 1) % p.length]; return (q[0] - p[i][0]) * w.u[0] + (q[1] - p[i][1]) * w.u[1] > (w.arc ? -2 : 1); });
  return ok ? p : null;
}
export const tray = r => (r.ceil?.drop > 0 ? inset(r, r.ceil.border) : null);
/** Trần thấp nhất phía trên một vật. */
export const ceilingOver = (r, o) => { const t = tray(r); return t && corners(o).some(p => !inPoly(t, ...p) && edgeDist(t, p) > 1) ? r.h - r.ceil.drop : r.h; };

// ------------------------------------------------------------- Bắt điểm khi vẽ
/** Các khoảng trống [lo, hi] dọc đoạn thẳng A→B sau khi trừ các bức tường khác cắt ngang hoặc chạm vào mặt tường. */
export function wallSpans(d, A, B, n = null, { skip = [], self = null, selfWall = -1, probe = 2, bothSides = false } = {}) {
  const L = hyp(sub(B, A));
  if (L < 20) return [];
  const u = [(B[0] - A[0]) / L, (B[1] - A[1]) / L], m = n || [-u[1], u[0]];
  const polys = [];
  for (const fw of d.walls) {
    if (fw === self || skip.includes(fw)) continue;
    // Bỏ qua tường tự do nối thẳng hàng cùng tim ở ngay đầu mút của chính bức tường đang xét.
    if (self?.a && !fw.arc && Math.abs(dot(dirOf(fw), u)) > 0.995 && [fw.a, fw.b].some(q => same(q, self.a) || same(q, self.b))) continue;
    polys.push(freePoly(d, fw));
  }
  for (const rm of d.rooms) {
    if (skip.includes(rm)) continue;
    const ring = poly(rm), out = outer(rm), ss = segs(rm), kLen = ring.length;
    for (let k = 0; k < kLen; k++) {
      if (rm === self && ss[k].i === selfWall) continue;
      const j = (k + 1) % kLen;
      polys.push([ring[k], ring[j], out[j], out[k]]);
    }
  }
  const cuts = [];
  const clipPoly = (orig, q) => {
    const loc = q.map(v => { const dx = v[0] - orig[0], dy = v[1] - orig[1]; return [dx * u[0] + dy * u[1], dx * m[0] + dy * m[1]]; });
    const xs = [];
    for (let i = 0, j = loc.length - 1; i < loc.length; j = i++) {
      const a = loc[j], b = loc[i];
      if ((a[1] > 0) !== (b[1] > 0)) xs.push(a[0] + (b[0] - a[0]) * (-a[1]) / (b[1] - a[1]));
    }
    xs.sort((x, y) => x - y);
    for (let i = 0; i + 1 < xs.length; i += 2) {
      const lo = Math.max(0, xs[i]), hi = Math.min(L, xs[i + 1]);
      if (hi - lo > 0.5) cuts.push([lo, hi]);
    }
  };
  const origins = bothSides ? [A, go(A, m, probe), go(A, m, -probe)] : [go(A, m, probe)];
  for (const orig of origins) for (const q of polys) clipPoly(orig, q);
  if (!cuts.length) return [[0, L]];
  cuts.sort((a, b) => a[0] - b[0]);
  const merged = [];
  for (const c of cuts) {
    if (!merged.length || c[0] > merged.at(-1)[1] + 1) merged.push([...c]);
    else merged.at(-1)[1] = Math.max(merged.at(-1)[1], c[1]);
  }
  const spans = [];
  let cur = 0;
  for (const [lo, hi] of merged) {
    if (lo - cur >= 20) spans.push([cur, lo]);
    cur = Math.max(cur, hi);
  }
  if (L - cur >= 20) spans.push([cur, L]);
  return spans;
}
/** Các khoảng tường thông thoáng trên vật chủ `r` (phòng hoặc tường tự do) tại mặt tường `w`. */
export function hostSpans(d, r, w, skip = []) {
  if (!w || w.arc) return [[0, w?.len || 0]];
  if (!r.a) return wallSpans(d, w.a, w.b, w.n, { skip, self: r, selfWall: w.i });
  // Tường tự do: một cửa xuyên qua cả 2 mặt nên gom đoạn bị cắt ở cả mặt trước, tim và mặt sau.
  const backA = go(w.a, w.n, -w.thick), backB = go(w.b, w.n, -w.thick), midA = go(w.a, w.n, -w.thick / 2), midB = go(w.b, w.n, -w.thick / 2);
  const s1 = wallSpans(d, w.a, w.b, w.n, { skip, self: r }), s2 = wallSpans(d, backA, backB, [-w.n[0], -w.n[1]], { skip, self: r }), s3 = wallSpans(d, midA, midB, w.n, { skip, self: r, bothSides: true });
  const intersect = (A, B) => {
    const out = [];
    for (const a of A) for (const b of B) { const lo = Math.max(a[0], b[0]), hi = Math.min(a[1], b[1]); if (hi - lo >= 20) out.push([lo, hi]); }
    return out;
  };
  const both = intersect(intersect(s1, s2), s3);
  return both.length ? both : [[0, w.len]];
}
/** Điểm đáng bám gần `p`: góc, giao điểm, trung điểm (theo từng đoạn bị tường cắt), chân vuông góc, rồi tới cạnh tường. */
export function osnap(d, p, tol, { from = null, skip = [], pts = [] } = {}) {
  const lines = [], out = [], add = (q, label, sym, bias) => { const r = Math.hypot(q[0] - p[0], q[1] - p[1]); if (r <= tol && !(from && Math.hypot(q[0] - from[0], q[1] - from[1]) < 5)) out.push({ p: q.map(Math.round), label, sym, k: r + bias * tol }); };
  const ring = (q, corner) => q.forEach((a, i) => { lines.push([a, q[(i + 1) % q.length]]); if (corner(i)) add(a, 'Góc', 'end', 0); });
  pts.forEach((q, i) => add(q, i ? 'Điểm đã vẽ' : 'Điểm đầu', 'end', -0.3));
  for (const r of d.rooms) if (!skip.includes(r)) {
    const o = outline(r), at = i => o[i].corner; ring(o.map(q => q.p), at); ring(outer(r), at);
    for (const w of walls(r)) {
      if (w.arc) add(arcInfo(w.a, w.b, w.arc).apex, 'Trung điểm', 'mid', 0.3);
      else for (const [lo, hi] of wallSpans(d, w.a, w.b, w.n, { skip, self: r, selfWall: w.i })) add(go(w.a, w.u, (lo + hi) / 2), 'Trung điểm', 'mid', 0.28);
    }
  }
  for (const w of d.walls) if (!skip.includes(w)) {
    add(w.a, 'Đầu tường', 'end', -0.1); add(w.b, 'Đầu tường', 'end', -0.1);
    const q = freePoly(d, w), n = q.length; ring(q, i => [0, n / 2 - 1, n / 2, n - 1].includes(i));
    if (w.arc) {
      add(arcInfo(w.a, w.b, w.arc).apex, 'Trung điểm', 'mid', 0.3);
    } else {
      const f = walls(w)[0], fn = f.n, bn = [-fn[0], -fn[1]];
      for (const [lo, hi] of wallSpans(d, q[0], q[1], fn, { skip, self: w })) add(go(q[0], f.u, (lo + hi) / 2), 'Trung điểm', 'mid', 0.26);
      for (const [lo, hi] of wallSpans(d, q[3], q[2], bn, { skip, self: w })) add(go(q[3], f.u, (lo + hi) / 2), 'Trung điểm', 'mid', 0.26);
      for (const [lo, hi] of wallSpans(d, w.a, w.b, fn, { skip, self: w, bothSides: true })) add(go(w.a, f.u, (lo + hi) / 2), 'Trung điểm', 'mid', 0.32);
    }
  }
  const by = lines.map(([a, b]) => ({ a, b, q: near(p, a, b) })).filter(s => Math.hypot(s.q[0] - p[0], s.q[1] - p[1]) <= tol);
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
/** Danh sách các phòng và các khu khép kín bị chia bởi tường tự do, dùng cho Sơ đồ phòng & Chế độ tập trung phòng. */
export function roomZones(d) {
  const segCross = (a, b, c, e) => {
    const r = sub(b, a), s = sub(e, c), den = r[0] * s[1] - r[1] * s[0];
    if (Math.abs(den) < 1e-6 * hyp(r) * hyp(s)) return null;
    const t = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / den;
    const u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den;
    return t >= -1e-5 && t <= 1 + 1e-5 && u >= -1e-5 && u <= 1 + 1e-5 ? [a[0] + r[0] * t, a[1] + r[1] * t] : null;
  };
  const subFaces = r => {
    const rPoly = poly(r), rb = bounds(rPoly), pad = 250;
    const kids = d.rooms.filter(c => holds(r, c));
    const innerWalls = d.walls.filter(w => {
      const m = [(w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2];
      const wb = bounds(w.arc ? [...arcPts(w.a, w.b, w.arc), w.b] : [w.a, w.b]);
      if (wb[2] < rb[0] - pad || wb[0] > rb[2] + pad || wb[3] < rb[1] - pad || wb[1] > rb[3] + pad) return false;
      return contains(r, ...m) || contains(r, ...w.a) || contains(r, ...w.b) || edgeDist(rPoly, m) <= 40;
    });
    if (!innerWalls.length) return [];
    const raw = [];
    const pushRing = pts => { for (let i = 0; i < pts.length; i++) raw.push([pts[i], pts[(i + 1) % pts.length], 0]); };
    pushRing(rPoly);
    for (const c of kids) pushRing(outer(c));
    // Tường tự do: nếu đầu tường chỉ dừng ở mặt tường kia thì nới tới đúng tim để khép kín đồ thị mặt phẳng.
    const freeSegs = innerWalls.map(w => {
      if (w.arc) {
        const ps = [...arcPts(w.a, w.b, w.arc), w.b];
        return ps.slice(0, -1).map((p, i) => [p, ps[i + 1], w.thick]);
      }
      return [[w.a, w.b, w.thick]];
    }).flat();
    const baseLines = [...raw, ...freeSegs];
    const snapEnd = (pt, other, maxReach) => {
      const v = sub(pt, other), l = hyp(v);
      if (l < 1) return pt;
      const u = [v[0] / l, v[1] / l];
      let best = null, bestD = maxReach;
      for (const [a, b] of baseLines) {
        if ((same(a, pt) && same(b, other)) || (same(b, pt) && same(a, other))) continue;
        const s = sub(b, a), den = u[0] * s[1] - u[1] * s[0];
        if (Math.abs(den) < 1e-4 * hyp(s)) continue;
        const t = ((a[0] - pt[0]) * s[1] - (a[1] - pt[1]) * s[0]) / den;
        const k = ((a[0] - pt[0]) * u[1] - (a[1] - pt[1]) * u[0]) / den;
        if (t >= -2 && t <= bestD && k >= -0.02 && k <= 1.02) { bestD = t; best = go(pt, u, t); }
      }
      return best || pt;
    };
    const allSegs = [...raw];
    for (const [a, b, th] of freeSegs) {
      const reach = Math.max(th, 120) + 30;
      const na = snapEnd(a, b, reach), nb = snapEnd(b, a, reach);
      allSegs.push([na, nb, th]);
    }
    const verts = [];
    const vid = pt => {
      for (let i = 0; i < verts.length; i++) if (Math.hypot(verts[i][0] - pt[0], verts[i][1] - pt[1]) <= 4) return i;
      verts.push([Math.round(pt[0]), Math.round(pt[1])]);
      return verts.length - 1;
    };
    const splits = allSegs.map(([a, b]) => [a, b]);
    for (let i = 0; i < allSegs.length; i++) {
      const [a, b] = allSegs[i];
      for (let j = i + 1; j < allSegs.length; j++) {
        const [c, e] = allSegs[j], x = segCross(a, b, c, e);
        if (x) { splits[i].push(x); splits[j].push(x); }
      }
    }
    const edgeSet = new Set(), adj = new Map();
    const addEdge = (u, v) => {
      if (u === v) return;
      const key = u < v ? `${u}:${v}` : `${v}:${u}`;
      if (edgeSet.has(key)) return;
      edgeSet.add(key);
      if (!adj.has(u)) adj.set(u, []);
      if (!adj.has(v)) adj.set(v, []);
      adj.get(u).push(v);
      adj.get(v).push(u);
    };
    for (let i = 0; i < allSegs.length; i++) {
      const [a, b] = allSegs[i], v = sub(b, a), l2 = v[0] * v[0] + v[1] * v[1] || 1;
      const pts = splits[i].map(q => [q, ((q[0] - a[0]) * v[0] + (q[1] - a[1]) * v[1]) / l2]).sort((p, q) => p[1] - q[1]);
      for (let k = 0; k + 1 < pts.length; k++) {
        if (Math.hypot(pts[k + 1][0][0] - pts[k][0][0], pts[k + 1][0][1] - pts[k][0][1]) < 4) continue;
        addEdge(vid(pts[k][0]), vid(pts[k + 1][0]));
      }
    }
    for (const [u, list] of adj) {
      const pu = verts[u];
      list.sort((a, b) => Math.atan2(verts[a][1] - pu[1], verts[a][0] - pu[0]) - Math.atan2(verts[b][1] - pu[1], verts[b][0] - pu[0]));
    }
    const used = new Set(), faces = [];
    for (const [u, list] of adj) {
      for (const v of list) {
        const start = `${u}->${v}`;
        if (used.has(start)) continue;
        const cyc = [];
        let cur = u, nxt = v, guard = 0;
        while (guard++ < 300) {
          const hk = `${cur}->${nxt}`;
          if (used.has(hk)) break;
          used.add(hk);
          cyc.push(cur);
          const nbrs = adj.get(nxt);
          if (!nbrs?.length) { cyc.length = 0; break; }
          const backIdx = nbrs.indexOf(cur);
          if (backIdx < 0) { cyc.length = 0; break; }
          const prev = nxt;
          nxt = nbrs[(backIdx - 1 + nbrs.length) % nbrs.length];
          cur = prev;
          if (cur === u && nxt === v) break;
        }
        if (cyc.length < 3 || cur !== u || nxt !== v) continue;
        const pts = cyc.map(idx => verts[idx]);
        const a2 = area2(pts);
        if (a2 < 2 * 250000) continue; // > 0.25 m² và đúng hướng trong (CW trên hệ toạ độ Y xuống)
        const cPt = labelPoint({ pts });
        if (!contains(r, ...cPt)) continue;
        if (kids.some(k => contains(k, ...cPt))) continue;
        faces.push({ pts, area: Math.round(a2 / 2e4) / 100, center: cPt, bounds: bounds(pts) });
      }
    }
    if (faces.length < 2) return [];
    faces.sort((a, b) => Math.round(a.center[1] / 900) - Math.round(b.center[1] / 900) || a.center[0] - b.center[0]);
    return faces;
  };
  const out = [];
  const sortedRooms = [...d.rooms].sort((a, b) => level(d, a) - level(d, b));
  for (const r of sortedRooms) {
    const rPoly = poly(r), rArea = Math.round(Math.abs(area2(rPoly)) / 2e4) / 100;
    const subs = subFaces(r);
    out.push({ key: `r:${r.id}`, kind: 'room', roomId: r.id, name: r.name || 'Phòng', poly: rPoly, bounds: bounds(rPoly), area: rArea, hasZones: subs.length >= 2, level: level(d, r) });
    subs.forEach((f, idx) => {
      out.push({ key: `z:${r.id}:${idx}`, kind: 'zone', roomId: r.id, idx, name: `${r.name || 'Phòng'} · Khu ${idx + 1}`, poly: f.pts, bounds: f.bounds, area: f.area, level: level(d, r) + 0.5 });
    });
  }
  return out;
}

export function bounds(list) {
  const xs = list.map(p => p[0]), ys = list.map(p => p[1]);
  return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
}
/** Điểm ghi tên phòng: trọng tâm, hoặc điểm giữa một góc nếu trọng tâm rơi ra ngoài (phòng chữ L). */
export function labelPoint(room, avoid = []) {
  if (avoid.length) {
    const c = labelPoint(room); if (!avoid.some(q => inPoly(q, ...c))) return c;
    // Tâm phòng bị phòng con chiếm: lấy chỗ thoáng nhất còn lại.
    const b = bounds(poly(room)), n = 14; let best = [c, -1];
    for (let i = 1; i < n; i++) for (let k = 1; k < n; k++) { const p = [b[0] + (b[2] - b[0]) * i / n, b[1] + (b[3] - b[1]) * k / n]; if (!contains(room, ...p) || avoid.some(q => inPoly(q, ...p))) continue; const m = Math.min(edgeDist(poly(room), p), ...avoid.map(q => edgeDist(q, p))); if (m > best[1]) best = [p, m]; }
    return best[0];
  }
  const p = poly(room), a = area2(p) || 1;
  let x = 0, y = 0;
  p.forEach((q, i) => { const r = p[(i + 1) % p.length], c = q[0] * r[1] - r[0] * q[1]; x += (q[0] + r[0]) * c; y += (q[1] + r[1]) * c; });
  x /= 3 * a; y /= 3 * a;
  if (contains(room, x, y)) return [x, y];
  const b = bounds(p), c = [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2];
  return contains(room, ...c) ? c : [(p[0][0] + p[1][0] + p[2][0]) / 3, (p[0][1] + p[1][1] + p[2][1]) / 3];
}

/** Cửa nhìn từ một mặt tường, gồm cả cửa khai ở phòng phía bên kia, hoặc ở phòng bao ngoài có chung mặt tường. */
export function holes(rooms, room, wall) {
  if (wall.arc) return [];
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
let cutFn = () => false;
/** Tủ góc vát chéo: mặt cánh nối thẳng hai đầu nhánh. */
export const setCut = f => { cutFn = f; };
export const cutCorner = o => cutFn(o);
export const outlineLocal = o => { const m = arm(o), a = o.w / 2, b = depth(o) / 2; return m && cutFn(o) ? [[-a, -b], [a, -b], [a, m - b], [m - a, b], [-a, b]] : m ? [[-a, -b], [a, -b], [a, m - b], [m - a, m - b], [m - a, b], [-a, b]] : [[-a, -b], [a, -b], [a, b], [-a, b]]; };
/** Phòng nhỏ nhất chứa điểm, để phòng con được chọn trước phòng bao ngoài. */
export const roomAt = (d, x, y) => d.rooms.filter(r => contains(r, x, y)).sort((a, b) => size2(a) - size2(b))[0];
/** Mặt tường quay về phía điểm (x, y) của tường tự do và mặt ngoài của phòng con. */
function backs(d, x, y, rc) {
  const flip = (w, t) => ({ a: [w.b[0] - w.n[0] * t, w.b[1] - w.n[1] * t], b: [w.a[0] - w.n[0] * t, w.a[1] - w.n[1] * t], u: [-w.u[0], -w.u[1]], n: [-w.n[0], -w.n[1]], len: w.len });
  const out = d.walls.filter(r => !r.arc).flatMap(r => walls(r).flatMap(w => [{ r, w, back: false }, { r, w: flip(w, r.thick), back: true }]));
  if (rc) for (const r of d.rooms) if (holds(rc, r)) for (const w of walls(r)) if (!w.arc) out.push({ r, w: flip(w, w.thick), back: true });
  return out.map(f => ({ ...f, holes: f.r.openings.filter(o => o.wall === (f.w.i ?? o.wall) && (f.r.a || onWall(f, o))).map(o => ({ at: f.back ? f.w.len - o.at - o.w : o.at, w: o.w, h: o.h, sill: o.sill })) }));
}
const onWall = (f, o) => { const w = walls(f.r)[o.wall]; return w && Math.abs(w.n[0] + f.w.n[0]) + Math.abs(w.n[1] + f.w.n[1]) < 1e-6 && Math.hypot(w.b[0] - w.n[0] * w.thick - f.w.a[0], w.b[1] - w.n[1] * w.thick - f.w.a[1]) < 1; };
/** Góc phòng lồi gần nhất cho tủ góc: lưng áp một tường, hông trái áp tường kia. */
function cornerSpot(d, o, x, y) {
  let best = null;
  for (const r of d.rooms) { const ws = walls(r); ws.forEach((w, i) => {
    const v = r.pts[i], p = ws[(i + ws.length - 1) % ws.length], cr = p.n[0] * w.n[1] - p.n[1] * w.n[0]; if (Math.abs(cr) < 0.999 || p.arc || w.arc) return;
    const [L, B] = cr > 0 ? [p, w] : [w, p], out = [L.n[0] - B.n[0], L.n[1] - B.n[1]];
    if (contains(r, v[0] + out[0] * 20, v[1] + out[1] * 20) || contains(r, v[0] - out[0] * 20, v[1] - out[1] * 20)) return;
    const c = [v[0] + L.n[0] * o.w / 2 + B.n[0] * o.d / 2, v[1] + L.n[1] * o.w / 2 + B.n[1] * o.d / 2], k = Math.hypot(c[0] - x, c[1] - y);
    if (k < 700 && (!best || k < best.k)) best = { k, x: c[0], y: c[1], rot: facing(B.n), wall: B };
  }); }
  return best;
}
const facing = n => Math.round((Math.atan2(-n[0], n[1]) * 180 / Math.PI + 360) % 360 * 1000) / 1000;
const zHit = (a, b) => a.z < top(b) - 2 && b.z < top(a) - 2;
const ghost = k => ['tham', 'den-tha', 'den-op', 'quat-tran', 'rem', 'o-dien', 'cong-tac', 'tu-dien', 'cap-nuoc', 'thoat-nuoc', 'ong-gas', 'tranh', 'guong-led', 'guong-tron', 'den-tuong', 'gia-khan', 'sen-am', 'binh-nong-lanh', 'hut-mui-am', 'hut-mui-kinh-vat', 'hut-mui-kinh-cong'].includes(k);

/** Vị trí tốt nhất khi kéo vật tới (x, y): áp lưng vào tường, khít cạnh nhau, vào góc. */
export function snap(d, o, x, y, { tol = 120, free = false, wall = true } = {}) {
  if (free) return { x: Math.round(x), y: Math.round(y), rot: o.rot };
  // Tủ âm tường: thân lùi vào tường, chỉ nẹp viền nổi ra ngoài.
  const dep = depth(o) - 2 * sink(o);
  let best = null;
  const rc = roomAt(d, x, y);
  if (arm(o)) { const c = cornerSpot(d, o, x, y); if (c) return c; }
  if (wall) {
    for (const f of backs(d, x, y, rc)) {
      const px = x - f.w.a[0], py = y - f.w.a[1], s = px * f.w.u[0] + py * f.w.u[1], dist = px * f.w.n[0] + py * f.w.n[1];
      if (s < 0 || s > f.w.len || dist < Math.min(-f.r.thick / 2, dep / 2 - 50) || dist > Math.max(dep / 2, 0) + 350) continue;
      const score = Math.abs(dist - dep / 2); if (!best || score < best.score) best = { score, w: f.w, s, r: f.r, holes: f.holes };
    }
    for (const r of d.rooms) for (const w of walls(r)) {
      if (w.arc) continue;
      const px = x - w.a[0], py = y - w.a[1], s = px * w.u[0] + py * w.u[1], dist = px * w.n[0] + py * w.n[1];
      if (s < -150 || s > w.len + 150 || dist < Math.min(-200, dep / 2 - 200) || dist > Math.max(dep / 2, 0) + 350) continue;
      if (!contains(r, x, y) && dist > 0) continue;
      const score = Math.abs(dist - dep / 2) + (r === rc ? 0 : 200);
      if (!best || score < best.score) best = { score, w, s, r };
    }
  }
  if (best) {
    const { w, r } = best, rot = facing(w.n);
    const h = o.w / 2, cand = [h, w.len - h];
    const span = pts => { const c = pts.map(p => [(p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1], (p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1]]);
      const lo = Math.min(...c.map(p => p[0])), hi = Math.max(...c.map(p => p[0])), n0 = Math.min(...c.map(p => p[1])), n1 = Math.max(...c.map(p => p[1])); return n0 > Math.max(dep, 20) || n1 < 1 ? null : [lo, hi]; };
    for (const q of d.objects) {
      if (q === o || q.id === o.id || ghost(q.kind) || q.kind === 'tham') continue;
      for (const pc of pieces(q)) { const e = span(pc); if (!e) continue; const [lo, hi] = e; cand.push(lo - h, hi + h); if (!zHit(q, o)) cand.push(lo + h, hi - h, (lo + hi) / 2); }
    }
    if (rc) for (const b of blocks(d, rc)) { const e = span(b); if (e) cand.push(e[0] - h, e[1] + h); }
    for (const q of best.holes || holes(d.rooms, r, w)) { cand.push(q.at - h, q.at + q.w + h); if (o.z >= q.sill + q.h || top(o) <= q.sill || o.kind === 'rem') cand.push(q.at + q.w / 2); }
    let s = Math.round(best.s / 10) * 10, near = tol;
    for (const c of cand) if (Math.abs(c - best.s) < near) { near = Math.abs(c - best.s); s = c; }
    if (near === tol) {
      const midTol = Math.min(tol * 0.55, 65);
      for (const [lo, hi] of wallSpans(d, w.a, w.b, w.n, { self: r, selfWall: w.i ?? -1 })) {
        if (hi - lo >= o.w) {
          const m = (lo + hi) / 2;
          if (Math.abs(m - best.s) < midTol) { s = m; break; }
        }
      }
    }
    return { x: w.a[0] + w.u[0] * s + w.n[0] * dep / 2, y: w.a[1] + w.u[1] * s + w.n[1] * dep / 2, rot, wall: w };
  }
  let nx = Math.round(x / 10) * 10, ny = Math.round(y / 10) * 10;
  const t = Math.min(tol, 100), r = rc, q = { ...o, x: 0, y: 0 };
  if (r) for (const w of walls(r)) {
    if (w.arc) continue;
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
// ------------------------------------------------------------- Tủ âm tường
/** Phần thân tủ chìm vào tường, 0 nếu là tủ đặt nổi. Trang thiết kế cài hàm đọc cấu tạo tủ. */
let sinkFn = () => 0;
export const setSink = f => { sinkFn = f; };
export const sink = o => sinkFn(o);
/** Phòng chứa một vật; tủ âm tường tính theo mặt trước. */
export const roomFor = (d, o) => (sink(o) ? roomAt(d, ...toPlan(o, 0, depth(o) / 2 + 30)) : roomAt(d, o.x, o.y));
/** Các tủ có nẹp âm tường. */
export const sunken = d => d.objects.filter(o => sink(o));
/** Ô khoét trên một mặt tường cho tủ âm: chỉ những tủ có mặt trước ngang mặt tường đó. */
export function niches(d, r, w, back = false) {
  if (w.arc) return []; const n = back ? w.n.map(v => -v) : w.n, t = back ? w.thick : 0;
  return sunken(d).flatMap(o => {
    const f = [-Math.sin(rad(o.rot)), Math.cos(rad(o.rot))], p = toPlan(o, 0, sink(o) - depth(o) / 2), e = [p[0] - w.a[0], p[1] - w.a[1]], at = e[0] * w.u[0] + e[1] * w.u[1], off = e[0] * n[0] + e[1] * n[1] + t;
    return f[0] * n[0] + f[1] * n[1] > 0.99 && Math.abs(off) < 25 && at > 0 && at < w.len ? [{ at: at - o.w / 2, w: o.w, sill: o.z, h: o.h, o, niche: true }] : [];
  });
}
export function gaps(d, o) {
  const out = [Infinity, Infinity], dep = depth(o) / 2, w = o.w / 2, m = arm(o), front = m ? m - dep : dep;
  const r = roomFor(d, o), ring = r ? poly(r) : [];
  if (r) for (const lz of sink(o) ? [front - 4] : [-dep + 4, (front - dep) / 2, front - 4]) {
    for (const [side, dir] of [[0, -1], [1, 1]]) for (const [i, a] of ring.entries()) {
      const p = toLocal(o, ...a), q = toLocal(o, ...ring[(i + 1) % ring.length]);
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
// ------------------------------------------------------------- Dời tường mà không làm méo hình
// Tường chỉ tịnh tiến theo phương vuông góc với nó; tường nối vào thì dài ra hoặc ngắn lại theo đúng hướng cũ.
/** Giao của đường thẳng (p, u) với (q, v); null nếu gần song song. */
const meet = (p, u, q, v) => { const den = u[0] * v[1] - u[1] * v[0]; if (Math.abs(den) < 0.02) return null; const e = sub(q, p); return go(p, u, (e[0] * v[1] - e[1] * v[0]) / den); };
const same = (p, q) => Math.abs(p[0] - q[0]) <= 2 && Math.abs(p[1] - q[1]) <= 2, ENDS = ['a', 'b'];
const dirOf = w => { const v = sub(w.b, w.a), l = hyp(v) || 1; return [v[0] / l, v[1] / l]; };
const chord = w => hyp(sub(w.b, w.a));
/** Các mặt tường phải đi cùng mặt (r, i): mặt bên kia của cùng bức tường, tường phòng con chung mặt, tường tự do nối thẳng hàng. */
export function group(d, r, i) {
  const out = [{ r, i }], has = (q, k) => out.some(m => m.r === q && m.i === k);
  for (let at = 0; at < out.length; at++) {
    const m = out[at], w = walls(m.r)[m.i]; if (w.arc) continue;
    for (const q of hosts(d)) for (const v of walls(q)) {
      if (v.arc || has(q, v.i) || !q.a !== !m.r.a) continue;
      const c = dot(v.n, w.n); if (Math.abs(c) < 0.9999) continue;
      if (q.a) { if (ENDS.some(j => ENDS.some(k => same(m.r[j], q[k])))) out.push({ r: q, i: 0 }); continue; }
      const gap = -dot(sub(v.a, w.a), w.n), s = [v.a, v.b].map(p => dot(sub(p, w.a), w.u)), over = Math.min(w.len, Math.max(...s)) - Math.max(0, Math.min(...s));
      if (over > 20 && (c < 0 ? gap >= -2 && gap <= Math.max(w.thick, v.thick) + 2 : Math.abs(gap) <= 2 && (holds(q, m.r) || holds(m.r, q)))) out.push({ r: q, i: v.i });
    }
  }
  return out;
}
/** Chụp lại hình học để thử, kéo hoặc huỷ; gọi kết quả để trả về như cũ. */
export function freeze(d) {
  const c = structuredClone, R = d.rooms.map(r => [r, c({ pts: r.pts, openings: r.openings, wt: r.wt || [], arc: r.arc || [], thick: r.thick })]), W = d.walls.map(w => [w, c({ a: w.a, b: w.b, arc: w.arc || 0, openings: w.openings, thick: w.thick })]), O = d.objects.map(o => [o, { x: o.x, y: o.y }]);
  return () => { for (const [o, v] of [...R, ...W, ...O]) Object.assign(o, c(v)); };
}
/** Cửa trên tường tự do đứng yên khi đầu tường trượt dọc theo tường từ `a` cũ (hướng `u`). */
const holdDoors = (w, a, u) => { const k = dot(sub(w.a, a), u), len = chord(w); for (const o of w.openings) o.at = clamp(Math.round(o.at - k), 0, Math.max(0, Math.round(len) - o.w)); };
/** Dời tường rời dọc theo chính nó, đồ treo trên tường đi cùng. */
export function slideWall(d, w, k) { const u = dirOf(w), on = backed(d, facesOf({ r: w, i: 0 })); w.a = go(w.a, u, k).map(Math.round); w.b = go(w.b, u, k).map(Math.round); for (const o of on) { o.x += u[0] * k; o.y += u[1] * k; } }
/** Đầu tường tự do `p` có tựa lên bức tường `m` không. */
const leans = (p, m, faceOnly) => {
  const w = walls(m.r)[m.i], e = sub(p, w.a), s = dot(e, w.u), k = dot(e, w.n);
  return !w.arc && s >= -2 && s <= w.len + 2 && (faceOnly ? Math.abs(k) <= 2 : k <= 2 && k >= -w.thick - 2);
};
/** Tường tự do có dính với gì không: nối đầu, tựa vào tường khác, hoặc có tường khác tựa vào. */
export const attached = (d, w) => hosts(d).some(q => q !== w && (q.a && ENDS.some(k => leans(q[k], { r: w, i: 0 })) || walls(q).some(v => ENDS.some(k => leans(w[k], { r: q, i: v.i })))));
/** Đồ vật áp lưng vào mặt tường (tủ góc: cả hông trái), cùng những thứ đặt trên hay trong nó. */
function backed(d, faces) {
  const on = o => faces.some(f => { const e = sub([o.x, o.y], f.a), s = dot(e, f.u), k = dot(e, f.n), t = Math.abs(((o.rot - facing(f.n)) % 360 + 540) % 360 - 180); return s > -2 && s < f.len + 2 && (t < 0.5 && Math.abs(k - depth(o) / 2 + sink(o)) <= 3 || arm(o) && Math.abs(t - 90) < 0.5 && Math.abs(k - o.w / 2) <= 3 && dot([Math.cos(rad(o.rot)), Math.sin(rad(o.rot))], f.n) > 0.9); });
  const list = d.objects.filter(on);
  return [...list, ...d.objects.filter(q => !list.includes(q) && !ghost(q.kind) && list.some(o => isProduct(o) && pieces(o).some(c => inPoly(c, q.x, q.y))))];
}
/** Hai mặt của một bức tường tự do, hoặc mặt trong của tường phòng. */
const facesOf = m => { const w = walls(m.r)[m.i]; return m.r.a ? [w, { ...w, a: go(w.a, w.n, -w.thick), n: [-w.n[0], -w.n[1]] }] : [w]; };
/**
 * Dời mặt tường (r, i) đi `g` mm theo pháp tuyến. Trả về hàm đổi số thứ tự tường cũ sang mới, hoặc null nếu không dời được
 * (tường kề sẽ bị lật hoặc ngắn hơn 50 mm); khi đó hình giữ nguyên.
 */
export function pushWall(d, r, i, g, { alone = false, set = null } = {}) {
  const w0 = walls(r)[i], v = [w0.n[0] * g, w0.n[1] * g], list = set || (alone ? [{ r, i }] : group(d, r, i)), undo = freeze(d), maps = new Map();
  const on = (q, k) => list.some(m => m.r === q && m.i === k), plus = p => [p[0] + v[0], p[1] + v[1]], round = p => p.map(Math.round);
  const things = backed(d, list.flatMap(facesOf)), put = []; // mọi vị trí mới tính từ hình cũ rồi mới ghi
  for (const w of d.walls) {
    const u = dirOf(w), moving = on(w, 0);
    for (const k of ENDS) {
      const p = w[k], mates = d.walls.filter(q => q !== w).flatMap(q => ENDS.filter(e => same(q[e], p)).map(e => [q, e]));
      if (moving) {
        let to = null;
        for (const [q, e] of mates) if (!on(q, 0)) { const x = meet(plus(p), u, p, dirOf(q)); if (x) { to ||= x; put.push([q, e, x]); } }
        if (!to) for (const q of hosts(d)) if (q !== w) for (const f of walls(q)) if (!to && !on(q, f.i) && leans(p, { r: q, i: f.i })) to = meet(plus(p), u, p, f.u);
        put.push([w, k, to || plus(p)]);
      } else if (!mates.some(([q]) => on(q, 0))) { const m = list.find(m => leans(p, m, !!set)), x = m && meet(p, u, plus(p), walls(m.r)[m.i].u); if (x) put.push([w, k, x]); }
    }
  }
  const free = d.walls.map(w => [w, dirOf(w), chord(w), w.a]);
  let ok = true;
  for (const q of new Set(list.filter(m => !m.r.a).map(m => m.r))) {
    const ws = walls(q), n = ws.length, at = [];
    ws.forEach((b, k) => {
      const a = ws[(k + n - 1) % n], ma = on(q, a.i), mb = on(q, k), p = q.pts[k];
      if (ma === mb) { at.push({ p: ma ? plus(p) : p, k }); return; }
      const x = meet(p, (ma ? b : a).u, plus(p), (ma ? a : b).u);
      if (x) at.push({ p: x, k }); else at.push({ p: ma ? plus(p) : p, k: null }, { p: ma ? p : plus(p), k }); // thẳng hàng: tách bậc vuông góc
    });
    at.forEach((e, j) => { e.p = round(e.p); e.j = j; });
    const drop = new Set();
    at.forEach((e, j) => {
      const len = dot(sub(at[(j + 1) % at.length].p, e.p), ws[e.k ?? 0].u); if (e.k === null) return;
      const old = ws[e.k], own = q.openings.some(o => o.wall === e.k);
      if (Math.abs(len) < 1 && !own && at.length - drop.size > 3) drop.add(e); else if (len < Math.min(50, old.len - 1)) ok = false;
    });
    const keep = at.filter(e => !drop.has(e)), idx = new Map(keep.map((e, j) => [e.k, j]));
    const doors = q.openings.map(o => go(ws[o.wall].a, ws[o.wall].u, o.at));
    const wt = keep.map(e => (e.k === null ? 0 : q.wt?.[e.k] || 0)), arc = keep.map((e, j) => (e.k === null ? 0 : keepArc(arcOf(q, e.k), ws[e.k].len, hyp(sub(keep[(j + 1) % keep.length].p, e.p)))));
    q.pts = keep.map(e => e.p); if (q.wt?.length) q.wt = wt; if (q.arc?.length) q.arc = arc;
    const now = walls(q);
    q.openings.forEach((o, j) => { o.wall = idx.get(o.wall) ?? 0; const w = now[o.wall]; o.at = clamp(Math.round(dot(sub(doors[j], w.a), w.u)), 0, Math.max(0, Math.round(w.len) - o.w)); });
    maps.set(q, k => idx.get(k) ?? k);
  }
  for (const [w, k, p] of put) w[k] = round(p);
  for (const [w, u, len, a] of free) { const now = dot(sub(w.b, w.a), u); if (now < Math.min(50, len - 1)) ok = false; holdDoors(w, a, u); if (w.arc) w.arc = keepArc(w.arc, len, chord(w)); }
  if (!ok || d.rooms.some(q => maps.has(q) && crossed(q.pts))) { undo(); return null; }
  for (const o of things) { o.x = Math.round((o.x + v[0]) * 100) / 100; o.y = Math.round((o.y + v[1]) * 100) / 100; }
  return maps.get(r) || (k => k);
}
function crossed(p) {
  const n = p.length, t = (a, b, c) => Math.sign((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
  for (let i = 0; i < n; i++) for (let j = i + 2; j < n; j++) { if (!i && j === n - 1) continue; const [a, b, c, e] = [p[i], p[i + 1], p[j], p[(j + 1) % n]]; if (t(a, b, c) * t(a, b, e) < 0 && t(c, e, a) * t(c, e, b) < 0) return true; }
  return false;
}
/** Khoảng dời gần `g` nhất để mặt tường thẳng hàng với tường khác, hoặc áp lưng đúng một bề dày; không có thì trả `g`. */
export function alignWall(d, r, i, g, tol) {
  const w = walls(r)[i], set = group(d, r, i); let best = g, near = tol;
  for (const q of hosts(d)) for (const v of walls(q)) {
    const c = dot(v.n, w.n); if (v.arc || Math.abs(c) < 0.9999 || set.some(m => m.r === q && m.i === v.i)) continue;
    const e = dot(sub(v.a, w.a), w.n), goals = r.a || q.a ? [e, e - (c > 0 ? v.thick : -v.thick), ...(r.a ? [e + w.thick] : [])] : c > 0 ? [e] : q === r ? [] : [e + Math.max(w.thick, v.thick)];
    if (r.a && q.a) goals.unshift(e + w.thick / 2 - (c > 0 ? 1 : -1) * v.thick / 2); // trùng tim
    for (const k of goals) if (Math.abs(k - g) < near) { near = Math.abs(k - g); best = k; }
  }
  return best;
}
/** Kéo góc phòng tới `q`. `keep`: hai tường ở góc giữ nguyên hướng, cả hai cùng tịnh tiến. */
export function moveCorner(d, r, k, q, keep) {
  const ws = walls(r), n = ws.length, a = ws[(k + n - 1) % n], b = ws[k], e = sub(q, r.pts[k]);
  if (keep && !a.arc && !b.arc && Math.abs(a.u[0] * b.u[1] - a.u[1] * b.u[0]) > 0.02) {
    const undo = freeze(d), m = pushWall(d, r, a.i, dot(e, a.n)); if (m && pushWall(d, r, m(k), dot(e, b.n))) return true;
    undo(); return false;
  }
  const pts = r.pts.map(p => [...p]), old = ws.map(w => w.len); pts[k] = q; setPts(r, pts);
  if (bent(r)) { const now = walls(r); r.arc = now.map((w, i) => Math.round(arcOf(r, i) * w.len / old[i])); }
  return true;
}
/** Kéo đầu `k` của tường tự do tới `q`. `keep`: chỉ dài ra, ngắn lại theo hướng cũ; ở góc nối thì dời cả hai tường. */
export function moveEnd(d, w, k, q, keep) {
  const u = dirOf(w), len = chord(w), p = w[k], e = sub(q, p), other = k === 'a' ? 'b' : 'a', mates = d.walls.filter(o => o !== w).flatMap(o => ENDS.filter(x => same(o[x], p)).map(x => [o, x]));
  if (keep) {
    const turn = mates.find(([o]) => !o.arc && Math.abs(u[0] * dirOf(o)[1] - u[1] * dirOf(o)[0]) > 0.02);
    if (turn && !w.arc) { const undo = freeze(d); if (pushWall(d, w, 0, dot(e, walls(w)[0].n)) && pushWall(d, turn[0], 0, dot(e, walls(turn[0])[0].n))) return true; undo(); return false; }
    if (!w.arc) q = go(p, u, dot(e, u));
  }
  q = q.map(Math.round); if (hyp(sub(q, w[other])) < 50 || (keep && !w.arc && dot(sub(q, w[other]), sub(p, w[other])) <= 0)) return false;
  const a = w.a; w[k] = q; if (k === 'a') holdDoors(w, a, u); if (w.arc) w.arc = Math.round(w.arc * chord(w) / len);
  for (const [o, x] of mates) { const l = chord(o); o[x] = [...q]; if (o.arc) o.arc = Math.round(o.arc * chord(o) / l); }
  return true;
}
/** Mọi mặt tường của bản vẽ, dùng chung cho nhiều lần đo thông thủy. */
export function scan(d) {
  const free = d.walls.map(q => [q, freePoly(d, q)]), sons = d.rooms.filter(q => d.rooms.some(p => holds(p, q))).map(q => [q, outer(q)]);
  return { lines: [...d.rooms.flatMap(q => [poly(q), outer(q)]), ...free.map(q => q[1])].flatMap(q => q.map((a, k) => [a, q[(k + 1) % q.length]])), solid: [...free, ...sons] };
}
/** Khoảng thông thủy từ hai phía của bức tường tới tường đối diện gần nhất: { front, back }, mỗi phía { v, p, q } hoặc null. */
export function clear(d, r, i, all = scan(d)) {
  const w = walls(r)[i], rise = w.arc * (w.n[1] * w.u[0] - w.n[0] * w.u[1]); // tường cong đo từ đỉnh cung
  const { lines } = all, solid = all.solid.filter(q => q[0] !== r).map(q => q[1]);
  const gap = r.a ? w.thick : Math.max(w.thick, ...group(d, r, i).filter(m => m.r !== r && dot(walls(m.r)[m.i].n, w.n) < 0).map(m => -dot(sub(walls(m.r)[m.i].a, w.a), w.n)).filter(v => v <= SHARED));
  const cast = (from, n) => {
    let best = null, loose = null; // loose: phía đối diện là tường xiên hoặc cong, đo tại một điểm
    for (const f of w.arc ? [0.5] : [0.35, 0.5, 0.65, 0.2, 0.8, 0.08, 0.92]) {
      const p = go(go(w.a, w.u, w.len * f), w.n, from + rise), probe = go(p, n, 1); if (solid.some(q => inPoly(q, ...probe)) || !roomAt(d, ...probe) && !r.a) continue;
      let hit = null;
      for (const [a, b] of lines) {
        const e = sub(b, a), l = hyp(e), den = n[0] * e[1] - n[1] * e[0]; if (l < 1 || Math.abs(den) < 1e-6 * l) continue;
        const h = sub(a, p), t = (h[0] * e[1] - h[1] * e[0]) / den, s = (h[0] * n[1] - h[1] * n[0]) / den;
        if (t > 0.5 && s >= 0 && s <= 1 && (!hit || t < hit.v - 0.01)) hit = { v: t, flat: Math.abs(dot(e, n)) < 0.002 * l };
      }
      if (hit?.flat && (!best || hit.v < best.v - 0.5)) best = { v: hit.v, p, q: go(p, n, hit.v) };
      else if (hit && !hit.flat) loose ||= { v: hit.v, p, q: go(p, n, hit.v) };
    }
    return best || loose;
  };
  return { front: cast(0, w.n), back: cast(-gap, [-w.n[0], -w.n[1]]) };
}
/** Gõ khoảng thông thủy: tường (r, i) tự dời tới đúng vị trí. */
export function setClear(d, r, i, where, v) { const c = clear(d, r, i)[where]; return c ? pushWall(d, r, i, (where === 'front' ? 1 : -1) * (c.v - v)) : null; }
/** Gõ chiều dài một mặt tường: dời bức tường ở đầu cuối (hoặc `prefer`, tường đang chọn). */
export function setWallLength(d, r, i, len, prefer) {
  const ws = walls(r), n = ws.length, w = ws[i], g = len - w.len, next = (i + 1) % n, prev = (i + n - 1) % n;
  for (const j of prefer === prev ? [prev, next] : [next, prev]) { const c = dot(w.u, ws[j].n); if (Math.abs(c) < 0.02) continue; if (pushWall(d, r, j, (j === next ? g : -g) * c)) return true; }
  // Hai đầu đều thẳng hàng với tường này: chỉ có thể dời điểm chia.
  if (Math.abs(dot(w.u, ws[next].n)) >= 0.02 || ws[next].len - g < 50) return false;
  const pts = r.pts.map(p => [...p]); pts[next] = go(pts[next], w.u, g); setPts(r, pts); return true;
}
/** Đổi bề dày. Tường phòng: mặt trong của phòng `r` đứng yên, mặt bên kia dời. Tường tự do: nở đều hai bên tim. */
export function setThick(d, r, i, v) {
  if (r.a) {
    const undo = freeze(d), w = walls(r)[0], g = (v - r.thick) / 2;
    if (!w.arc) for (const f of facesOf({ r, i: 0 })) {
      const at = go(f.a, f.n, g), move = d.walls.filter(q => q !== r).flatMap(q => ENDS.filter(k => { const e = sub(q[k], f.a); return Math.abs(dot(e, f.n)) <= 2 && dot(e, f.u) >= -2 && dot(e, f.u) <= f.len + 2; }).map(k => [q, k, meet(q[k], dirOf(q), at, f.u)]));
      for (const o of backed(d, [f])) { o.x += f.n[0] * g; o.y += f.n[1] * g; }
      for (const [q, k, x] of move) if (x) { const a = q.a, u = dirOf(q); q[k] = x.map(Math.round); holdDoors(q, a, u); }
    }
    r.thick = v; if (d.walls.some(q => chord(q) < 10)) { undo(); return false; } return true;
  }
  const undo = freeze(d), w = walls(r)[i], all = group(d, r, i), far = all.filter(m => dot(walls(m.r)[m.i].n, w.n) < 0), gap = far.length ? -dot(sub(walls(far[0].r)[far[0].i].a, w.a), w.n) : 0;
  for (const m of all) if (!m.r.a) { m.r.wt = m.r.pts.map((_, k) => m.r.wt?.[k] || 0); m.r.wt[m.i] = v === m.r.thick ? 0 : v; }
  if (far.length && Math.abs(v - gap) > 0.5 && !pushWall(d, far[0].r, far[0].i, v - gap, { set: far })) { undo(); return false; }
  return true;
}
export function setRoomThick(d, r, v) { const undo = freeze(d); for (let i = 0; i < r.pts.length; i++) if (!setThick(d, r, i, v)) { undo(); return false; } r.thick = v; r.wt = []; return true; }
/** Đặt độ vồng cho tường (r, i); 0 = nắn thẳng. Trả false nếu tường đang có cửa. */
export function setArc(r, i, s) {
  if (s && r.openings.some(o => o.wall === i)) return false;
  const c = r.a ? chord(r) : walls(r)[i].len; s = Math.round(clamp(s, -c, c));
  if (r.a) r.arc = s; else { r.arc = r.pts.map((_, k) => arcOf(r, k)); r.arc[i] = s; if (!bent(r)) r.arc = []; }
  return true;
}
/** Chia đôi một cung: điểm giữa cung và độ vồng của mỗi nửa. */
export function halfArc(a, b, s) { const { r, apex } = arcInfo(a, b, s), p = apex.map(Math.round), c = hyp(sub(p, a)); return [p, arcFor(Math.abs(r), c, Math.sign(s))]; }
/** Vòng tường vẽ theo tim khép kín → mặt trong của phòng, kể cả đoạn cong. */
export function closeLoop(pts, arcs, thick) {
  pts = [...pts]; arcs = pts.map((_, i) => arcs[i] || 0);
  while (pts.length < 3) { const i = Math.max(0, arcs.findIndex(Boolean)), a = pts[i], b = pts[(i + 1) % pts.length], [p, s] = halfArc(a, b, arcs[i]); pts.splice(i + 1, 0, p); arcs.splice(i, 1, s, s); }
  const loop = { pts, arc: arcs }, o = outline(loop), sh = outer({ ...loop, thick }, -thick / 2), inner = o.flatMap((q, k) => (q.corner ? [sh[k].map(Math.round)] : [])), sign = area2(o.map(q => q.p)) >= 0 ? 1 : -1;
  return { pts: inner, arc: arcs.some(Boolean) ? arcs.map((s, i) => { if (!s) return 0; const k = arcInfo(pts[i], pts[(i + 1) % pts.length], s), a = inner[i], b = inner[(i + 1) % inner.length], m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]; return Math.round(clamp(dot(sub(go(k.apex, k.n, sign * thick / 2), m), k.n), -hyp(sub(b, a)), hyp(sub(b, a)))); }) : [] };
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
        const goal = back ? b.a[ax] + a.n[ax] * Math.max(a.thick, b.thick) : b.a[ax];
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

// Bản vẽ mặt đứng, mặt cắt: chiếu thẳng góc chính các tấm ván mà lõi Rust dùng để dựng 3D và để cắt,
// nên số đo trên bản vẽ không thể lệch với bảng cắt. Ở đây chỉ tính toán và dựng SVG, không giữ trạng thái.
import { flatten, rectPath } from './panel.js';
import { rad, walls, holes, corners, depth, top, fmt, isProduct, inPoly, edgeDist, poly, roomAt, roomFor, freePoly, toPlan, sink } from './geom.js';
import { shelfYsOf } from './cabin.js';

const NS = 'http://www.w3.org/2000/svg';
export const el = (tag, at = {}, ...kids) => { const n = document.createElementNS(NS, tag); for (const [k, v] of Object.entries(at)) if (v !== undefined && v !== null && v !== false) n.setAttribute(k, v); n.append(...kids.flat().filter(Boolean)); return n; };
const mix = (a, b, t) => '#' + [1, 3, 5].map(i => Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - t) + parseInt(b.slice(i, i + 2), 16) * t).toString(16).padStart(2, '0')).join('');
const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
/** Bỏ các mốc trùng nhau (lệch dưới `tol`), xếp tăng dần. */
export const marks = (list, tol = 5) => [...list].sort((a, b) => a - b).filter((v, i, l) => !i || v - l[i - 1] > tol);

// ------------------------------------------------------------- Chiếu
/** Hướng nhìn một vật riêng lẻ; trả [ngang, đứng, độ gần mắt] của điểm x, y, z trong hệ của vật. */
export const VIEWS = {
  truoc: () => (x, y, z) => [x, y, z], trai: () => (x, y, z) => [z, y, -x],
  canh: o => (x, y, z) => [depth(o) - z, y, x], tren: () => (x, y, z) => [x, -z, y],
};
/** Hướng nhìn vào một mặt tường: `O` là đầu bên trái khi đứng nhìn, `R` sang phải, `N` về phía người nhìn. */
export function wallFrame(w, back) {
  const N = back ? w.n.map(v => -v) : w.n, k = back ? w.thick : 0, a = [w.a[0] - w.n[0] * k, w.a[1] - w.n[1] * k], b = [w.b[0] - w.n[0] * k, w.b[1] - w.n[1] * k], R = [N[1], -N[0]];
  return { O: dot(w.u, R) > 0 ? a : b, R, N, len: w.len };
}
export const onWall = (f, p) => { const q = [p[0] - f.O[0], p[1] - f.O[1]]; return [dot(q, f.R), dot(q, f.N)]; };
const wallMap = (f, o) => (x, y, z) => { const [s, t] = onWall(f, toPlan(o, x - o.w / 2, z - depth(o) / 2)); return [s, y + o.z, t]; };

/** Hình chiếu của một khối. `cut`: mặt phẳng cắt, phần gần mắt hơn mặt cắt bị bỏ đi. */
function flat(p, map0, k, cut) {
  // Tấm đặt xiên quay quanh một trục của tủ trước khi chiếu.
  const turn = p.t && (([a, m, n, deg]) => { const t = rad(deg / 100), c = Math.cos(t), s = Math.sin(t), [i, j] = a === 0 ? [1, 2] : a === 1 ? [2, 0] : [0, 1], [mi, mj] = (a === 1 ? [n, m] : [m, n]).map((v, q) => v * k[[i, j][q]]); return q => { const e = [...q], x = q[i] - mi, y = q[j] - mj; e[i] = mi + x * c - y * s; e[j] = mj + x * s + y * c; return e; }; })(p.t), map = turn ? (...q) => map0(...turn(q)) : map0;
  const a = p.o.map((v, i) => v * k[i]), b = p.o.map((v, i) => (v + p.d[i]) * k[i]), c = [];
  for (const x of [a[0], b[0]]) for (const y of [a[1], b[1]]) for (const z of [a[2], b[2]]) c.push(map(x, y, z));
  const at = i => [Math.min(...c.map(q => q[i])), Math.max(...c.map(q => q[i]))], [s0, s1] = at(0), [v0, v1] = at(1); let [t0, t1] = at(2);
  if (cut !== undefined && t0 >= cut - 0.01) return null;
  const hit = cut !== undefined && t1 > cut + 0.01, o = map(0, 0, 0), dir = i => { const e = map(...[0, 1, 2].map(j => +(j === i))); return e.map((v, j) => v - o[j]); };
  const ax = { y: 1, c: 1, x: 0, z: 2 }[p.k], along = ax !== undefined && Math.abs(dir(ax)[2]) > 0.99, f = { p, s0, s1, v0, v1, t: hit ? cut : t1, cut: hit, round: p.k === 'e' || along, front: dir(2)[2] > 0.99, flip: dir(0)[0] < 0 };
  // Nhìn vào mặt tấm: vẽ theo biên dạng thật, lỗ khoét và phần phay; tấm xiên nhìn cạnh là một tứ giác.
  if (!hit && (p.s || p.t)) {
    const [l, w] = p.s?.[1] || [0, 1, 2].filter(i => i !== [0, 1, 2].reduce((m, i) => (p.d[i] < p.d[m] ? i : m), 0)), n = 3 - l - w, thin = p.t && Math.abs(dir(n)[2]) <= 0.3 ? p.t[0] : null;
    const spot = (u, v) => { const q = [0, 0, 0]; q[l] = (p.o[l] + u) * k[l]; q[w] = (p.o[w] + v) * k[w]; q[n] = (p.o[n] + p.d[n]) * k[n]; return map(...q).slice(0, 2); }, box = q => [[q[0], q[1]], [q[2], q[1]], [q[2], q[3]], [q[0], q[3]]].map(c => spot(c[0] / 10, c[1] / 10));
    if (thin !== null && Math.abs(dir(thin)[2]) > 0.99) { const [i, j] = [0, 1, 2].filter(q => q !== thin), z = (a[thin] + b[thin]) / 2; f.path = [[[a[i], a[j]], [b[i], a[j]], [b[i], b[j]], [a[i], b[j]]].map(([x, y]) => { const q = [0, 0, 0]; q[i] = x; q[j] = y; q[thin] = z; return map(...q).slice(0, 2); })]; }
    else if (p.s && Math.abs(dir(n)[2]) > 0.3) { const g = p.s[0]; f.path = [g.o?.length ? g.o : rectPath([p.d[l] * 10, p.d[w] * 10]), ...(g.h || [])].map(q => flatten(q).map(c => spot(c[0] / 10, c[1] / 10))); const front = dir(n)[2] > 0, bevel = m => m[3] >= 3 && m[2] >= 120; f.bevel = front ? (g.c || []).filter(bevel).map(m => { const q = box(m[0]); return { lo: [0, 1].map(i => Math.min(...q.map(c => c[i]))), hi: [0, 1].map(i => Math.max(...q.map(c => c[i]))) }; }) : [];
      f.mills = front ? (g.c || []).filter(m => !bevel(m)).flatMap(m => (m[3] === 1 ? [box(m[0])] : [box(m[0]), m[1] && box(m[1])])).filter(Boolean) : []; }
  }
  return f;
}
/** Mọi khối của một vật, xếp từ xa tới gần: mặt trước gần hơn thì che mặt sau, đúng với các tấm không lồng nhau. */
export function project(shape, o, map, { cut, skip } = {}) {
  if (!shape.prims) return []; const f = shape.from, k = [o.w / f[0], o.h / f[2], depth(o) / Math.max(f[1], 8)];
  return shape.prims.filter(p => !skip?.(p)).map(p => flat(p, map, k, cut)).filter(Boolean).sort((a, b) => a.t - b.t);
}
/** Cánh, mặt ngăn kéo, tay nắm: bỏ đi thì thấy lòng tủ. Cánh lùa đứng yên và mặt giả không có chuyển động nên nhận theo vị trí. */
const THICK = 45, FACE = new Set(['canh', 'kinh', 'may', 'guong']), isFront = D => p => p.m === 'taynam' || (FACE.has(p.m) && (!!p.v || (p.d[2] <= THICK && p.o[2] > D / 2)));

// ------------------------------------------------------------- Giấy vẽ
/** Vùng vẽ: `k` điểm ảnh cho 1 mm, `box` = [trái, dưới, phải, trên] theo mm, `pad` = lề [trái, trên, phải, dưới] theo điểm ảnh. */
class Sheet {
  constructor(k, box, pad, name, fs = 11) {
    Object.assign(this, { k, box, pad, fs }); this.w = (box[2] - box[0]) * k + pad[0] + pad[2]; this.h = (box[3] - box[1]) * k + pad[1] + pad[3];
    this.svg = el('svg', { viewBox: `0 0 ${this.w} ${this.h}`, width: this.w, height: this.h, class: 'bv', role: 'img', 'aria-label': name });
  }
  X(v) { return this.pad[0] + (v - this.box[0]) * this.k; }
  Y(v) { return this.pad[1] + (this.box[3] - v) * this.k; }
  add(tag, at, ...kids) { const n = el(tag, at, ...kids); this.svg.append(n); return n; }
  rect(s0, v0, s1, v1, at) { return this.add('rect', { x: this.X(s0), y: this.Y(v1), width: Math.max(0.4, (s1 - s0) * this.k), height: Math.max(0.4, (v1 - v0) * this.k), ...at }); }
  line(a, b, c, d, cls) { return this.add('line', { x1: a, y1: b, x2: c, y2: d, class: cls }); }
  text(x, y, t, cls = '', at = {}) { const n = this.add('text', { x, y, class: cls, 'font-size': this.fs, ...at }); n.textContent = t; return n; }
  wide(t) { return String(t).length * this.fs * 0.56 + 4; }
  /** Chuỗi kích thước ngang tại độ cao `y` (điểm ảnh). `mute`: đoạn không ghi số (bề dày ván). */
  dimX(list, y, { mute, cls = '' } = {}) {
    const m = marks(list, 1); if (m.length < 2) return; this.line(this.X(m[0]) - 4, y, this.X(m.at(-1)) + 4, y, 'kt'); let up = 0;
    // Nhiều ô đều nhau sát quá (ô chai): ghi một lần “5 × 106”.
    const runs = {}, seg = m.slice(1).map((v, i) => [i + 1, Math.round(v - m[i])]).filter(q => !mute?.(q[1])); for (let a = 0; a < seg.length;) { let b = a + 1; while (b < seg.length && Math.abs(seg[b][1] - seg[a][1]) <= 1) b++; if (b - a > 2 && seg[a][1] * this.k < this.wide(fmt(seg[a][1]))) for (let j = a; j < b; j++) runs[seg[j][0]] = j > a ? 0 : [b - a, m[seg[a][0] - 1], m[seg[b - 1][0]]]; a = b; }
    m.forEach((v, i) => {
      const x = this.X(v); this.line(x - 3, y + 3, x + 3, y - 3, 'kt vach'); if (!i) return; const n = Math.round(v - m[i - 1]); if (mute?.(n)) { up = 0; return; }
      if (i in runs) { up = 0; if (runs[i]) this.text((this.X(runs[i][1]) + this.X(runs[i][2])) / 2, y - 4, `${runs[i][0]} × ${fmt(n)}`, 'so ' + cls); return; }
      const px = (v - m[i - 1]) * this.k, tight = px < this.wide(fmt(n)); up = tight ? (up + 1) % 3 || 1 : 0; this.text(x - px / 2, y - 4 - up * this.fs * (tight ? 0.95 : 0), fmt(n), 'so ' + cls);
    });
  }
  /** Chuỗi kích thước đứng tại hoành độ `x`; số nằm phía ngoài (`side` −1 trái, 1 phải). */
  dimY(list, x, { mute, side = -1, cls = '' } = {}) {
    const m = marks(list, 1); if (m.length < 2) return; this.line(x, this.Y(m[0]) + 4, x, this.Y(m.at(-1)) - 4, 'kt');
    m.forEach((v, i) => {
      const y = this.Y(v); this.line(x - 3, y + 3, x + 3, y - 3, 'kt vach'); if (!i) return; const n = Math.round(v - m[i - 1]); if (mute?.(n)) return; const px = (v - m[i - 1]) * this.k, c = y + px / 2;
      if (px >= this.wide(fmt(n))) this.text(x - 4, c, fmt(n), 'so ' + cls, { transform: `rotate(-90 ${x - 4} ${c})` });
      else if (px >= this.fs * 0.8) this.text(x + side * 6, c + this.fs * 0.35, fmt(n), 'so ' + cls + (side < 0 ? ' cuoi' : ' dau'));
    });
  }
}

/** Vẽ các khối đã chiếu. `ink.of(chất liệu, vật)` trả màu, hoặc rỗng khi vẽ nét. */
function draw(S, list, o, ink, { cut = false } = {}) {
  for (const f of list) {
    const { p } = f, glass = p.m === 'kinh', mk = p.c && (p.m === 'canh' || p.m === 'thung' || p.m === 'hau') ? `${p.m}@${p.c}` : p.m, base = ink.of(mk, o), fill = f.cut ? (ink.color ? mix(base, '#3a2a1c', 0.5) : '#6d665e') : ink.color ? (p.m === 'hau' ? mix(base, '#6b5a48', 0.14) : cut && !glass ? mix(base, '#ffffff', 0.35) : base) : p.m === 'taynam' ? '#4a443d' : ['den', 'man', 'kinhden', 'vachbep'].includes(p.m) ? '#dcd9d4' : '#ffffff';
    const at = { fill, class: 'khoi' + (f.cut ? ' cat' : ''), 'fill-opacity': glass && !f.cut ? 0.45 : undefined }, W = (f.s1 - f.s0) * S.k, H = (f.v1 - f.v0) * S.k;
    const go = l => 'M' + l.map(q => S.X(q[0]).toFixed(1) + ' ' + S.Y(q[1]).toFixed(1)).join('L') + 'Z';
    if (f.path) { S.add('path', { d: f.path.map(go).join(''), 'fill-rule': 'evenodd', ...at }); if (f.mills?.length && W > 14) S.add('path', { d: f.mills.map(go).join(''), class: 'phay' });
      // Vát mép: dải sẫm chạy sát cạnh nắm; tỉ lệ nhỏ vẫn phải nhìn ra nên có bề rộng tối thiểu.
      for (const { lo, hi } of f.bevel || []) { const thin = hi[0] - lo[0] < hi[1] - lo[1] ? 0 : 1, wide = Math.max(hi[thin] - lo[thin], 3 / S.k), end = lo[thin] - [f.s0, f.v0][thin] > [f.s1, f.v1][thin] - hi[thin]; if (end) lo[thin] = hi[thin] - wide; else hi[thin] = lo[thin] + wide; S.rect(lo[0], lo[1], hi[0], hi[1], { class: 'vat' }); } }
    else if (f.round && !f.cut) S.add('ellipse', { cx: S.X((f.s0 + f.s1) / 2), cy: S.Y((f.v0 + f.v1) / 2), rx: W / 2, ry: H / 2, ...at });
    else if (p.k === 'c' && !f.cut) { const t = p.r / 100, m = Math.max(1, t), c = S.X((f.s0 + f.s1) / 2), a = W / 2 * t / m, b = W / 2 / m; S.add('polygon', { points: `${c - a},${S.Y(f.v1)} ${c + a},${S.Y(f.v1)} ${c + b},${S.Y(f.v0)} ${c - b},${S.Y(f.v0)}`, ...at }); }
    else S.rect(f.s0, f.v0, f.s1, f.v1, { ...at, rx: p.k === 'r' && !f.cut ? Math.min(p.r * S.k, W / 2, H / 2) : undefined });
    if (f.front && !f.cut && p.v && (p.m === 'canh' || p.m === 'kinh') && W > 12 && H > 12) sign(S, f);
  }
}
/** Ký hiệu mở cánh: hai nét đứt chụm về phía tay nắm; cánh lùa có mũi tên. */
function sign(S, f) {
  const [kind, x] = f.p.v, [a, b, c, d] = [S.X(f.s0) + 2, S.X(f.s1) - 2, S.Y(f.v1) + 2, S.Y(f.v0) - 2];
  if (kind === 1 || kind === 4) { const left = (x < f.p.o[0] + f.p.d[0] / 2) !== f.flip, [h, t] = left ? [a, b] : [b, a]; S.add('polyline', { points: `${h},${c} ${t},${(c + d) / 2} ${h},${d}`, class: 'mo' }); }
  else if (kind === 5) S.add('polyline', { points: `${a},${c} ${(a + b) / 2},${d} ${b},${c}`, class: 'mo' });
  else if (kind === 3) { const y = (c + d) / 2, m = (a + b) / 2, r = Math.min(26, (b - a) / 4), s = (x > 0) !== f.flip ? 1 : -1; S.add('path', { d: `M${m - r} ${y}H${m + r}M${m + s * r} ${y}l${-s * 6} -4M${m + s * r} ${y}l${-s * 6} 4`, class: 'mo lien' }); }
}
const tag = (S, x, y, n) => { const r = S.fs * 0.82; S.add('g', { class: 'the' }, el('circle', { cx: x, cy: y, r })); S.text(x, y + S.fs * 0.35, n, 'the-so'); };

// ------------------------------------------------------------- Mặt đứng tường
const HUNG = 400;
/** Những gì thấy khi đứng trong phòng nhìn vào một mặt tường. `c.shape(o)`, `c.point(o)`, `c.fixed(o)`: hình khối, điểm điện nước, đồ gắn cố định. */
export function wallScene(d, r, w, back, c) {
  const f = wallFrame(w, back), free = !!r.a, room = free ? roomAt(d, (r.a[0] + r.b[0]) / 2 + f.N[0] * r.thick, (r.a[1] + r.b[1]) / 2 + f.N[1] * r.thick) : r, H = r.h, span = o => { const q = corners(o).map(p => onWall(f, p)), s = q.map(v => v[0]), t = q.map(v => v[1]); return { s0: Math.min(...s), s1: Math.max(...s), t0: Math.min(...t), t1: Math.max(...t) }; };
  const all = d.objects.filter(o => !room || roomFor(d, o) === room || edgeDist(poly(room), [o.x, o.y]) < 60).map(o => ({ o, ...span(o) })).filter(q => q.s1 > 1 && q.s0 < f.len - 1 && q.t1 > 0 && (q.t0 > -120 || sink(q.o)));
  const near = all.filter(q => q.t0 < 150), under = q => near.find(n => n !== q && isProduct(n.o) && q.o.z > n.o.z + 1 && inPoly(corners(n.o), q.o.x, q.o.y) && q.o.z <= top(n.o) + 30);
  const items = all.filter(q => near.includes(q) || under(q)).map(q => ({ ...q, on: !!under(q), point: c.point(q.o) })), 
    // Đồ rời: chỉ những món đứng giữa phòng; đồ áp các tường khác nằm bên cạnh hoặc sau lưng người nhìn.
    ring = room ? walls(room).filter(v => !v.arc).map(v => wallFrame(v)) : [], away = q => !ring.some(g => corners(q.o).some(p => { const [a, t] = onWall(g, p); return t < 150 && a > -50 && a < g.len + 50; })),
    seat = q => all.some(n => n !== q && q.o.z > n.o.z + 1 && inPoly(corners(n.o), q.o.x, q.o.y) && !away(n)), loose = all.filter(q => !items.some(i => i.o === q.o) && !c.point(q.o) && away(q) && !seat(q));
  const open = (free ? r.openings.map(o => ({ ...o, o })) : holes(d.rooms, r, w)).map(o => { const at = v => onWall(f, [w.a[0] + w.u[0] * v, w.a[1] + w.u[1] * v])[0], [p, q] = [at(o.at), at(o.at + o.w)]; return { s0: Math.min(p, q), s1: Math.max(p, q), v0: o.sill, v1: o.sill + o.h, o: o.o }; });
  // Vách tự do chạm vào mặt tường này: cắt ngang vách.
  const cuts = d.walls.filter(q => q !== r && !q.arc).map(q => { const l = freePoly(d, q).map(p => onWall(f, p)), hit = l.filter(p => p[1] < 12 && p[1] > -q.thick - 12); return hit.length >= 2 && Math.max(...l.map(p => p[1])) > 60 ? { s0: Math.min(...hit.map(p => p[0])), s1: Math.max(...hit.map(p => p[0])), h: q.h } : null; }).filter(q => q && q.s1 > 1 && q.s0 < f.len - 1);
  return { f, len: f.len, h: H, drop: !free && r.ceil?.drop > 0 ? H - r.ceil.drop : 0, items, loose, open, cuts, wall: w, room, free };
}
/** Các mốc kích thước của một mặt tường, tách riêng để thử được mà không cần trình duyệt. */
export function wallMarks(s) {
  const cl = v => Math.min(s.len, Math.max(0, v)), main = s.items.filter(q => !q.point && !q.on), low = main.filter(q => q.o.z < HUNG && q.o.h > 60), high = main.filter(q => q.o.z >= HUNG), ends = [0, s.len], edge = l => l.flatMap(q => [cl(q.s0), cl(q.s1)]), prod = main.filter(q => isProduct(q.o));
  const point = s.items.filter(q => q.point), lv = marks([0, s.h, ...(s.drop ? [s.drop] : []), ...prod.flatMap(q => [q.o.z, top(q.o)])]);
  return {
    low: marks([...ends, ...edge(low), ...edge(s.open.filter(q => q.v0 < HUNG)), ...edge(s.cuts)]), high: high.length || s.open.some(q => q.v0 >= HUNG) ? marks([...ends, ...edge(high), ...edge(s.open.filter(q => q.v0 >= HUNG))]) : [],
    point: point.length ? marks([...ends, ...point.map(q => cl((q.s0 + q.s1) / 2))]) : [], left: lv, right: s.open.length ? marks([0, s.h, ...s.open.flatMap(q => [q.v0, Math.min(s.h, q.v1)])]) : [],
  };
}
export const wallPad = m => [m.left.length > 2 ? 62 : 40, m.high.length ? 40 : 20, m.right.length ? 40 : 18, 26 + 22 + (m.point.length ? 22 : 0) + (m.low.length > 2 ? 22 : 0)];
/** Vẽ một mặt tường. `o.loose`: vẽ cả đồ rời đứng giữa phòng; `o.sel`: vật đang chọn. */
export function drawWall(s, c, k, ink, { loose = false, sel = null, fs = 11, name = 'Mặt đứng tường' } = {}) {
  const m = wallMarks(s), S = new Sheet(k, [-60, -60, s.len + 60, s.h + 60], wallPad(m), name, fs), list = [...s.items, ...(loose ? s.loose : [])];
  S.rect(-60, -60, s.len + 60, s.h + 60, { class: 'gach' }); S.rect(0, 0, s.len, s.h, { class: 'tuong', fill: ink.color ? ink.wall(s) : '#fff' });
  if (s.drop) S.rect(0, s.drop, s.len, s.h, { class: 'gach tran' });
  for (const q of s.open) {
    const g = c.opening(q.o), v1 = Math.min(s.h, q.v1), n = g.leaves, W = (q.s1 - q.s0) / n, t = g.kind === 'trong' ? 0 : 45; S.rect(q.s0, q.v0, q.s1, v1, { fill: g.kind === 'trong' ? '#efece6' : ink.color ? g.frame : '#fff', class: 'khoi' });
    if (t) for (let i = 0; i < n; i++) { const a = q.s0 + W * i + (i ? t / 2 : t), b = q.s0 + W * (i + 1) - (i < n - 1 ? t / 2 : t), y0 = q.v0 + (g.kind === 'di' ? 0 : t); S.rect(a, y0, b, v1 - t, { fill: g.kind === 'di' ? (ink.color ? g.leaf : '#fff') : ink.color ? '#dbe8ea' : '#f4f7f7', class: 'khoi' });
      if (g.kind === 'di') { const left = n > 1 ? i % 2 === 0 : Math.abs(onWall(s.f, g.hinge)[0] - q.s0) < (q.s1 - q.s0) / 2, [h, e] = (left ? [a, b] : [b, a]).map(v => S.X(v)); S.add('polyline', { points: `${h},${S.Y(v1 - t)} ${e},${S.Y((y0 + v1) / 2)} ${h},${S.Y(y0)}`, class: 'mo' }); S.rect((left ? b - 90 : a + 60), 1000 + q.v0, (left ? b - 60 : a + 90), 1130 + q.v0, { fill: '#4a443d' }); }
      else S.add('path', { d: `M${S.X(a) + W * k * 0.2} ${S.Y(y0 + (v1 - y0) * 0.35)}L${S.X(a) + W * k * 0.45} ${S.Y(y0 + (v1 - y0) * 0.65)}`, class: 'kinh' }); }
    if ((q.s1 - q.s0) * k > S.wide(g.name)) S.text(S.X((q.s0 + q.s1) / 2), S.Y((q.v0 + v1) / 2) + fs * 0.35, g.name, 'ghi');
  }
  for (const q of s.cuts) S.rect(q.s0, 0, q.s1, q.h, { class: 'cat', fill: '#6d665e' });
  const flats = list.map(q => ({ q, l: project(c.shape(q.o), q.o, wallMap(s.f, q.o)) }));
  // Các vật che nhau theo từng vật: vật nào có mặt trước gần mắt hơn thì vẽ sau.
  flats.sort((a, b) => a.q.t1 - b.q.t1); for (const { q, l } of flats) draw(S, l, q.o, ink);
  S.line(S.X(0), S.Y(0), S.X(s.len), S.Y(0), 'san'); let n = 0; const legend = [];
  for (const q of list) {
    if (q.point) { S.text(S.X((q.s0 + q.s1) / 2), S.Y(q.o.z + q.o.h) - 4, '+' + fmt(q.o.z), 'cao'); continue; }
    n++; legend.push({ n, o: q.o }); tag(S, S.X((Math.max(0, q.s0) + Math.min(s.len, q.s1)) / 2), Math.max(S.Y(q.o.z + q.o.h) + Math.min(fs * 1.5, q.o.h * k / 2), S.pad[1] + fs), n);
  }
  for (const { q } of flats) S.rect(q.s0, q.o.z, q.s1, q.o.z + Math.max(q.o.h, 8 / k), { class: 'cham' + (sel === q.o.id ? ' on' : ''), 'data-o': q.o.id });
  for (const q of s.open) S.svg.insertBefore(S.rect(q.s0, q.v0, q.s1, Math.min(s.h, q.v1), { class: 'cham' + (sel === q.o.id ? ' on' : ''), 'data-c': q.o.id }), S.svg.querySelector('.cham'));
  let y = S.Y(-60) + 20; if (m.low.length > 2) { S.dimX(m.low, y); y += 22; } if (m.point.length) { S.dimX(m.point, y, { cls: 'nuoc' }); y += 22; } S.dimX([0, s.len], y + 2, { cls: 'tong' });
  if (m.high.length) S.dimX(m.high, S.pad[1] - 10);
  if (m.left.length > 2) S.dimY(m.left, S.pad[0] - 12); S.dimY([0, s.h], S.pad[0] - (m.left.length > 2 ? 44 : 12), { cls: 'tong' });
  if (m.right.length) S.dimY(m.right, S.X(s.len + 60) + 12, { side: 1 });
  return { svg: S.svg, legend, S, marks: m };
}

// ------------------------------------------------------------- Chi tiết một món
/** Khoảng trống lọt lòng dọc theo một đường: từ các mốc tấm chắn suy ra từng khe. */
const gapsOf = (list, lo, hi) => { const l = list.filter(q => q[1] > lo && q[0] < hi).sort((a, b) => a[0] - b[0]), out = []; let at = null; for (const [a, b] of l) { if (at !== null && a - at > 1) out.push([at, a]); at = Math.max(at ?? -Infinity, b); } return out; };
const boardsAt = (prims, x) => prims.filter(p => !p.v && p.k === 'b' && p.d[1] <= THICK && p.d[2] > 100 && p.o[0] <= x && p.o[0] + p.d[0] >= x).map(p => [p.o[1], p.o[1] + p.d[1]]);
const postsAt = (prims, y) => prims.filter(p => !p.v && p.k === 'b' && p.d[0] <= THICK && p.d[1] > 60 && p.d[2] > 100 && p.o[1] <= y && p.o[1] + p.d[1] >= y).map(p => [p.o[0], p.o[0] + p.d[0]]);
/** Các ngăn trong lòng tủ, đo lọt lòng từ chính vị trí tấm ván. `xs`: mỗi khoang một hoành độ để dò. */
export function compartments(prims, xs) {
  const out = []; for (const x of xs) for (const [a, b] of gapsOf(boardsAt(prims, x), -1, 1e6)) {
    const y = (a + b) / 2, g = gapsOf(postsAt(prims, y), -1, 1e6).find(q => q[0] <= x && q[1] >= x); if (!g || b - a < 25) continue;
    if (prims.some(p => p.v?.[0] === 2 && p.o[0] < x && p.o[0] + p.d[0] > x && p.o[1] < b && p.o[1] + p.d[1] > a)) continue; // ngăn kéo choán chỗ
    if (prims.some(p => !p.v && p.m === 'thung' && p.d[2] <= THICK && p.o[2] > 100 && p.d[1] > 60 && p.d[0] > (g[1] - g[0]) * 0.6 && p.o[0] < x && p.o[0] + p.d[0] > x && p.o[1] >= a - 1 && p.o[1] + p.d[1] <= b + 1)) continue; // ngăn kéo âm
    out.push({ x0: g[0], x1: g[1], y0: a, y1: b });
  }
  return out;
}
/** Số liệu bản vẽ chi tiết: khoang, vị trí cắt, mốc kích thước. `lay` là cách chia khoang (nếu có), `bay` là khoang đang xem. */
export function detailOf(o, shape, { lay, plinth = 0, bay = 0, inside = false, arm = false } = {}) {
  const P = (shape.prims || []), H = top(o) - o.z, D = depth(o), bays = lay?.bays || []; let xs = bays.filter(b => !b.cabin.void).map(b => b.x + b.w * 0.36);
  if (inside && !bays.length) xs = gapsOf(postsAt(P, plinth + (o.h - plinth) * 0.52), -1, 1e6).filter(g => g[1] - g[0] > 120).map(g => g[0] + (g[1] - g[0]) * 0.36);
  const b = bays[Math.min(bay, bays.length - 1)], cutX = b ? b.x + b.w * 0.36 : xs[Math.min(bay, xs.length - 1)] ?? o.w * 0.36, rooms = inside && !arm ? compartments(P, xs) : [];
  // Mặt cắt bằng: tránh đi qua đợt hoặc tấm ngang.
  const flatBoards = P.filter(p => p.d[1] <= THICK).map(p => [p.o[1] - 4, p.o[1] + p.d[1] + 4]), want = plinth + (lay ? lay.tiers[0] : o.h - plinth) * 0.55; let cutY = want; for (let i = 0; i < 200; i++) { const y = want + (i % 2 ? 1 : -1) * Math.ceil(i / 2) * 5; if (y > plinth + 20 && y < o.h - 20 && !flatBoards.some(q => y > q[0] && y < q[1])) { cutY = y; break; } }
  const tiers = lay ? lay.tiers.reduce((l, t) => [...l, l.at(-1) + t], [plinth]) : [], zones = b ? b.tiers.flatMap((l, t) => (b.cabin.void && !t ? [] : l.flatMap(z => [plinth + z.y, plinth + z.y + z.h]))) : [];
  const fronts = P.filter(p => isFront(D)(p) && p.m !== 'taynam').map(p => p.o[2] + p.d[2]), box = P.filter(p => !p.v && p.m === 'thung').map(p => p.o[2] + p.d[2]);
  // Nẹp viền tủ âm tường, phào… nhô ra ngoài khổ tủ.
  const ext = Math.max(0, ...P.filter(p => !p.v && p.o[2] >= 0).flatMap(p => [-p.o[0], p.o[0] + p.d[0] - o.w, -p.o[1], p.o[1] + p.d[1] - H]));
  return { cutX, cutY, plinth, bays, rooms, ext: ext > 100 ? 0 : ext, W: o.w, H, D, h: o.h, marks: { x: marks([0, ...bays.flatMap(q => [q.x, q.x + q.w]), o.w], 1), y: marks([0, plinth, ...tiers, ...zones, o.h, H], 1), sec: marks([0, o.h, H, ...boardsAt(P, cutX).flat()], 0.5), depth: marks([0, ...(box.length ? [Math.max(...box)] : []), ...(fronts.length ? [Math.max(...fronts)] : []), D], 1), posts: marks([0, o.w, ...postsAt(P, cutY).flat()], 0.5) } };
}
const PAD = [58, 34, 50, 32], padOf = fs => PAD.map(v => v * fs / 11);
/** Kích thước giấy của một hình chi tiết ở tỉ lệ `k`, để xếp hình trước khi vẽ. */
export const figSize = (d, kind, k, fs = 11) => { const PAD = padOf(fs), w = kind === 'cat' || kind === 'trai' || kind === 'canh' ? d.D : d.W, h = kind === 'bang' || kind === 'tren' ? d.D : d.H; return [(w + 40 + 2 * (d.ext || 0)) * k + PAD[0] + PAD[2], (h + 40 + 2 * (d.ext || 0)) * k + PAD[1] + PAD[3]]; };
/** Vẽ một hình chi tiết: `truoc` mặt đứng, `trong` bỏ cánh, `cat` mặt cắt đứng, `bang` mặt cắt bằng, `trai`, `canh`, `tren` nhìn từ ngoài. */
export function drawFig(kind, o, shape, d, k, ink, { fs = 11, box = null, name = '', cutMarks = true, edit = null } = {}) {
  const flatTop = kind === 'bang' || kind === 'tren', side = kind === 'cat' || kind === 'trai' || kind === 'canh', W = side ? d.D : d.W, H = d.H, E = 20 + (d.ext || 0);
  const S = new Sheet(k, flatTop ? [-E, -d.D - E, W + E, E] : [-E, -E, W + E, H + E], padOf(fs), name, fs), u = fs / 11, cut = kind === 'cat' ? -d.cutX : kind === 'bang' ? d.cutY : undefined;
  const map = VIEWS[{ truoc: 'truoc', trong: 'truoc', cat: 'trai', trai: 'trai', canh: 'canh', bang: 'tren', tren: 'tren' }[kind]](o);
  draw(S, project(shape, o, map, { cut, skip: kind === 'trong' ? isFront(depth(o)) : null }), o, ink, { cut: cut !== undefined });
  const X0 = S.X(-E), X1 = S.X(W + E), Y0 = S.Y(S.box[1]), Y1 = S.Y(S.box[3]), thin = n => n <= THICK;
  if (!flatTop) S.line(X0 - 6, S.Y(0), X1 + 6, S.Y(0), 'san');
  if (kind === 'truoc') { if (d.marks.x.length > 2) S.dimX(d.marks.x, Y1 - 8); S.dimX([0, W], Y0 + 20 * u, { cls: 'tong' }); S.dimY([0, H], X0 - 22 * u, { cls: 'tong' }); if (d.marks.y.length > 2) S.dimY(d.marks.y, X1 + 12 * u, { side: 1 }); }
  else if (kind === 'trong') {
    S.dimX(d.marks.posts, Y0 + 20 * u, { mute: thin }); S.dimY([0, H], X0 - 22 * u, { cls: 'tong' });
    for (const q of d.rooms) { const w = fmt(q.x1 - q.x0), v = fmt(q.y1 - q.y0), x = S.X((q.x0 + q.x1) / 2), y = S.Y((q.y0 + q.y1) / 2), pw = (q.x1 - q.x0) * k, ph = (q.y1 - q.y0) * k, one = `${w} × ${v}`; if (pw > S.wide(one) && ph > fs * 1.2) S.text(x, y + fs * 0.35, one, 'long'); else if (pw > S.wide(w + '×') && ph > fs * 2.3) { S.text(x, y - fs * 0.15, w + ' ×', 'long'); S.text(x, y + fs, v, 'long'); } }
  } else if (kind === 'cat') { S.dimY(d.marks.sec, X0 - 8, { mute: thin }); S.dimY([0, H], X0 - 40 * u, { cls: 'tong' }); S.dimX(d.marks.depth, Y0 + 20 * u, { mute: n => n < 8 }); }
  else if (side) { S.dimX([0, W], Y0 + 20 * u, { cls: 'tong' }); S.dimY([0, H], X0 - 22 * u, { cls: 'tong' }); }
  else { S.dimX([0, W], Y0 + 20 * u, { cls: 'tong' }); if (kind === 'bang' && d.marks.posts.length > 2) S.dimX(d.marks.posts, Y1 - 8, { mute: thin }); S.dimY([-d.D, 0], X0 - 22 * u, { cls: 'tong' }); }
  // Vết cắt A–A và B–B trên mặt đứng.
  if (cutMarks && (kind === 'truoc' || kind === 'trong')) {
    const x = S.X(d.cutX), y = S.Y(d.cutY); S.add('path', { d: `M${x} ${Y1 + 2}v9M${x} ${Y0 - 2}v-9M${X0 + 2} ${y}h9M${X1 - 2} ${y}h-9`, class: 'vet' }); S.text(x + 7, Y0 - 1, 'A', 'vet-chu'); S.text(X0 - 10, y + 4, 'B', 'vet-chu');
  }
  if (box) S.rect(box.x, box.y, box.x + box.w, box.y + box.h, { class: 'cham on tinh' });
  if (kind === 'truoc' || kind === 'trong') {
    d.bays.forEach((b, i) => b.tiers.forEach((l, t) => l.forEach((z, j) => {
      if (b.cabin.void && !t && j) return;
      const q = b.cabin.void && !t ? [0, b.tiers[0].reduce((m, e) => Math.max(m, e.y + e.h), 0)] : [z.y, z.y + z.h];
      S.rect(b.x, d.plinth + q[0], b.x + b.w, d.plinth + q[1], { class: 'cham', 'data-z': `${i}.${t}.${j}` });
    })));
  }
  // Tay nắm kéo chỉnh trực tiếp trên Mặt đứng chi tiết (chỉ hiện khi thao tác, không hiện khi in).
  if (edit && (kind === 'truoc' || kind === 'trong') && d.bays.length > 0) {
    const totalH = d.bays[0]?.tiers?.reduce((sum, ts) => sum + ts.reduce((a, q) => a + q.h, 0), 0) || Math.max(100, d.h - d.plinth);
    const yTop = S.Y(d.plinth + totalH), yBot = S.Y(d.plinth), midY = (yTop + yBot) / 2;
    const tipOf = t => { const n = el('title'); n.textContent = t; return n; };
    if (kind === 'truoc') {
      d.bays.forEach((b, i) => {
        const bw = b.w * k;
        if (bw > 18) S.add('rect', { x: S.X(b.x), y: Y1 - 24, width: bw, height: 18, class: 'bv-dim-hit', 'data-dim-bay': String(i) }, tipOf(`Bấm để nhập bề rộng khoang ${i + 1} (${fmt(b.w)} mm)`));
      });
    }
    // Kéo vách ngăn (hồi tủ) giữa hai khoang để đổi bề rộng trực tiếp.
    for (let i = 0; i + 1 < d.bays.length; i++) {
      const gx = S.X(d.bays[i + 1].x);
      S.add('line', { x1: gx, y1: yTop, x2: gx, y2: yBot, class: 'bv-guide' });
      S.add('rect', { x: gx - 2.5, y: midY - 14, width: 5, height: 28, rx: 2.5, class: 'bv-pill' });
      S.add('rect', { x: gx - 7, y: yTop, width: 14, height: Math.max(12, yBot - yTop), class: 'bv-keo doc', 'data-drag': 'div', 'data-i': String(i) },
        tipOf(`Kéo ngang để chỉnh bề rộng khoang ${i + 1} (${fmt(d.bays[i].w)} mm) & khoang ${i + 2} (${fmt(d.bays[i + 1].w)} mm)`));
    }
    // Khoang đang chọn (hoặc khoang 1): kéo cả khoang sang trái/phải, kéo ngăn ô và kéo đợt tủ.
    const bi = Math.min(edit.sel?.i ?? 0, d.bays.length - 1), b = d.bays[bi];
    if (b) {
      if (d.bays.length >= 2) {
        const bwPx = b.w * k, pw = Math.min(Math.max(26, bwPx - 16), 54), mx = S.X(b.x + b.w / 2), my = yTop - 7;
        S.add('rect', { x: mx - pw / 2, y: my, width: pw, height: 14, rx: 7, class: 'bv-bay-pill' });
        S.add('path', { d: `M${mx - 7} ${my + 7}h14M${mx - 4.5} ${my + 4.3}l-2.7 2.7 2.7 2.7M${mx + 4.5} ${my + 4.3}l2.7 2.7-2.7 2.7`, class: 'bv-bay-ic' });
        S.add('rect', { x: Math.max(S.X(b.x) + 7, mx - pw / 2 - 4), y: my - 3, width: Math.min(Math.max(16, bwPx - 14), pw + 8), height: 20, class: 'bv-keo bay', 'data-drag': 'bay', 'data-i': String(bi) },
          tipOf(`Kéo ngang để di chuyển khoang ${bi + 1} (${fmt(b.w)} mm); hồi tủ, đợt và các khoang bên cạnh tự co giãn theo`));
      }
      const ti = Math.min(edit.sel?.t ?? 0, Math.max(0, b.tiers.length - 1));
      const slots = b.cabin.void && !ti ? [] : b.tiers[ti] || [];
      slots.slice(0, -1).forEach((q, zi) => {
        const gy = S.Y(d.plinth + q.y), bx = S.X(b.x), bw = b.w * k;
        S.add('rect', { x: bx + bw / 2 - 14, y: gy - 2.5, width: 28, height: 5, rx: 2.5, class: 'bv-pill' });
        S.add('rect', { x: bx + 6, y: gy - 6, width: Math.max(10, bw - 12), height: 12, class: 'bv-keo ngang', 'data-drag': 'zone', 'data-i': String(bi), 'data-t': String(ti), 'data-z': String(zi) },
          tipOf('Kéo dọc để chỉnh chiều cao hai ô'));
      });
      const zi = Math.min(edit.sel?.z ?? 0, Math.max(0, slots.length - 1)), curSlot = slots[zi];
      const hood = !ti && b.cabin.hood && b.cabin.hood !== 'khong';
      const dish = !ti && b.cabin.dish && b.cabin.dish !== 'khong';
      if (curSlot && !hood && !dish) {
        const ys = shelfYsOf(curSlot.zone, curSlot.h), bx = S.X(b.x), bw = b.w * k;
        ys.forEach((dy, si) => {
          const sy = S.Y(d.plinth + curSlot.y + dy);
          S.add('rect', { x: bx + bw / 2 - 12, y: sy - 2, width: 24, height: 4, rx: 2, class: 'bv-pill shelf' });
          S.add('rect', { x: bx + 6, y: sy - 6, width: Math.max(10, bw - 12), height: 12, class: 'bv-keo ngang shelf', 'data-drag': 'shelf', 'data-i': String(bi), 'data-t': String(ti), 'data-z': String(zi), 'data-s': String(si) },
            tipOf(`Kéo dọc để dời đợt ${si + 1} (cách đáy ô ${fmt(dy)} mm)`));
        });
      }
    }
    S.svg._fig = { o, S, d };
  }
  return S;
}

// ------------------------------------------------------------- Tỉ lệ
export const SCALES = [5, 10, 15, 20, 25, 30, 40, 50, 75, 100, 150, 200];
export const PX = 96 / 25.4; // điểm ảnh cho 1 mm giấy khi in
/** Tỉ lệ chẵn lớn nhất mà `fits(k)` còn vừa giấy. */
export const paperScale = fits => SCALES.find(n => fits(PX / n)) || SCALES.at(-1);

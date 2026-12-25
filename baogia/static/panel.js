// Tấm ván có biên dạng: đường cong, lỗ khoét và phần phay do lõi Rust tính (src/form.rs), ở đây chỉ dựng hình.
// Toạ độ phần mười mm trong mặt tấm: x theo chiều dài, y theo chiều rộng.

const TAU = Math.PI * 2;
/** Tâm cung nối `a` tới `b`; bán kính có dấu, dương là tâm nằm bên trái. */
function centre(a, b) {
  const dx = b[0] - a[0], dy = b[1] - a[1], c = Math.hypot(dx, dy) || 1e-9, r = Math.max(Math.abs(a[2]), c / 2), k = Math.sqrt(Math.max(0, r * r - c * c / 4)) * Math.sign(a[2]);
  return { m: [(a[0] + b[0]) / 2 - dy / c * k, (a[1] + b[1]) / 2 + dx / c * k], r, sweep: 2 * Math.asin(Math.min(1, c / 2 / r)) * Math.sign(a[2]) };
}
/** Đường khép kín [[x, y, r]…] thành đa giác. */
export function flatten(path, step = 0.13) {
  return path.flatMap((a, i) => {
    const b = path[(i + 1) % path.length]; if (!a[2]) return [[a[0], a[1]]];
    const { m, r, sweep } = centre(a, b), n = Math.max(2, Math.ceil(Math.abs(sweep) / step)), s = Math.atan2(a[1] - m[1], a[0] - m[0]);
    return Array.from({ length: n }, (_, k) => (k ? [m[0] + r * Math.cos(s + sweep * k / n), m[1] + r * Math.sin(s + sweep * k / n)] : [a[0], a[1]]));
  });
}
export const rectPath = ([l, w]) => [[0, 0, 0], [l, 0, 0], [l, w, 0], [0, w, 0]];
/** Đường SVG; `P(x, y)` đổi sang toạ độ trang, `k` điểm ảnh cho một đơn vị. */
export function svgPath(path, P, k) {
  const [o, u, v] = [P(0, 0), P(1, 0), P(0, 1)], turn = (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0]) > 0, f = q => q.map(n => +n.toFixed(2)).join(' ');
  return path.map((a, i) => { const b = path[(i + 1) % path.length], q = f(P(b[0], b[1])); return (i ? '' : 'M' + f(P(a[0], a[1]))) + (a[2] ? `A${Math.abs(a[2] * k).toFixed(2)} ${Math.abs(a[2] * k).toFixed(2)} 0 0 ${a[2] > 0 === turn ? 1 : 0} ${q}` : `L${q}`); }).join('') + 'Z';
}

// ------------------------------------------------------------- Mặt tấm như một bề mặt cao thấp
/** Độ sâu phần phay tại (u, v). */
function dig(m, u, v) {
  const [[x0, y0, x1, y1], isle, d, kind] = m; if (u <= x0 || u >= x1 || v <= y0 || v >= y1) return 0;
  if (isle && u > isle[0] && u < isle[2] && v > isle[1] && v < isle[3]) return 0;
  if (isle || kind === 0) return d;
  if (kind > 2) return d * [(y1 - v) / (y1 - y0), (v - y0) / (y1 - y0), (x1 - u) / (x1 - x0), (u - x0) / (x1 - x0)][kind - 3];
  const t = Math.abs((v - y0) / (y1 - y0) * 2 - 1); return kind === 1 ? d * (1 - t) : d * Math.sqrt(Math.max(0, 1 - t * t));
}
/** Cắt mặt tấm thành các dải đứng rồi thành hình thang; mỗi hình thang có độ sâu riêng. Chỗ khoét thủng sâu hết bề dày.
 *  Trả các mặt phẳng [4 đỉnh [u, v, sâu], hướng, mặt sau?]. */
export function relief(form, [L, W, T]) {
  const solid = flatten(form.o?.length ? form.o : rectPath([L, W])), holes = (form.h || []).map(h => flatten(h)), mills = form.c || [], loops = [solid, ...holes];
  const lines = loops.flatMap(p => p.map((a, i) => [a, p[(i + 1) % p.length]])), bands = [], xs = new Set([0, L]);
  for (const l of loops) for (const p of l) xs.add(p[0]);
  for (const [r, isle, , kind] of mills) for (const q of [r, isle]) if (q) {
    xs.add(q[0]); xs.add(q[2]); const n = q === r && !isle ? (kind === 1 ? 2 : kind === 2 ? 6 : 1) : 1;
    for (let k = 0; k <= n; k++) { const y = q[1] + (q[3] - q[1]) * (n === 6 ? (1 - Math.cos(Math.PI * k / n)) / 2 : k / n); bands.push([y, q[0], q[2]]); }
  }
  // Nơi đường khoét cắt ngang mép phần phay cũng là một mốc chia dải.
  for (const [a, b] of lines) if (a[1] !== b[1]) for (const [y, x0, x1] of bands) { const t = (y - a[1]) / (b[1] - a[1]); if (t > 0 && t < 1) { const x = a[0] + (b[0] - a[0]) * t; if (x > x0 && x < x1) xs.add(x); } }
  const cut = [...xs].filter(x => x >= 0 && x <= L).sort((a, b) => a - b).filter((x, i, l) => !i || x - l[i - 1] > 0.5), out = [], strips = [];
  const depthAt = (u, v) => mills.reduce((m, q) => Math.max(m, dig(q, u, v)), 0);
  for (let i = 0; i + 1 < cut.length; i++) {
    const [x0, x1] = [cut[i], cut[i + 1]], mid = (x0 + x1) / 2, hit = [];
    for (const [a, b] of lines) if (Math.min(a[0], b[0]) < mid && Math.max(a[0], b[0]) > mid) { const y = x => a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]); hit.push([y(x0), y(x1), y(mid), true]); }
    for (const [y, a, b] of bands) if (a < mid && b > mid) hit.push([y, y, y, false]);
    hit.sort((a, b) => a[2] - b[2]); let on = false; const cells = [];
    for (let k = 0; k + 1 < hit.length; k++) {
      if (hit[k][3]) on = !on; const a = hit[k], b = hit[k + 1]; if (b[2] - a[2] < 0.3) continue;
      const v = (a[2] + b[2]) / 2, z = (u, q) => (on ? depthAt(u + (mid - u) * 1e-4, q + (v - q) * 1e-4) : T); cells.push({ a, b, on, z: [z(x0, a[0]), z(x1, a[1]), z(x1, b[1]), z(x0, b[0])] });
    }
    strips.push({ x0, x1, cells });
    // Vách đứng giữa hai hình thang kề nhau trong cùng một dải.
    const wall = (y0, y1, p, q, s) => { if (Math.abs(p[0] - q[0]) + Math.abs(p[1] - q[1]) > 0.5) out.push([[[x0, y0, p[0]], [x1, y1, p[1]], [x1, y1, q[1]], [x0, y0, q[0]]], [-(y1 - y0) * s, (x1 - x0) * s, 0]]); }, lo = [T, T];
    cells.forEach((c, k) => {
      const prev = cells[k - 1], below = prev ? [prev.z[3], prev.z[2]] : lo, at = [c.z[0], c.z[1]]; wall(c.a[0], c.a[1], below, at, below[0] + below[1] > at[0] + at[1] ? -1 : 1);
      if (k === cells.length - 1) wall(c.b[0], c.b[1], [c.z[3], c.z[2]], lo, 1);
      if (!c.on) return; const q = [[x0, c.a[0], c.z[0]], [x1, c.a[1], c.z[1]], [x1, c.b[1], c.z[2]], [x0, c.b[0], c.z[3]]]; out.push([q, null], [q.map(p => [p[0], p[1], T]), [0, 0, 1], true]);
    });
  }
  // Vách ở ranh giới hai dải kề nhau.
  const profile = (s, side) => (s ? s.cells.map(c => (side ? [c.a[1], c.b[1], c.z[1], c.z[2]] : [c.a[0], c.b[0], c.z[0], c.z[3]])).filter(q => q[1] - q[0] > 0.3) : []);
  const read = (l, v) => { const q = l.find(c => v > c[0] && v < c[1]); return q ? q[2] + (q[3] - q[2]) * (v - q[0]) / (q[1] - q[0]) : T; };
  for (let i = 0; i <= strips.length; i++) {
    const l = profile(strips[i - 1], 1), r = profile(strips[i], 0), x = strips[i] ? strips[i].x0 : strips[i - 1].x1, ys = [...new Set([...l, ...r].flatMap(q => [q[0], q[1]]))].sort((a, b) => a - b);
    for (let k = 0; k + 1 < ys.length; k++) {
      const [a, b] = [ys[k], ys[k + 1]], m = (a + b) / 2; if (b - a < 0.3) continue; const p = read(l, m), q = read(r, m); if (Math.abs(p - q) < 0.5) continue;
      const e = (list, v) => read(list, v + (m - v) * 1e-3); out.push([[[x, a, e(l, a)], [x, b, e(l, b)], [x, b, e(r, b)], [x, a, e(r, a)]], [p > q ? -1 : 1, 0, 0]]);
    }
  }
  return out;
}
export { TAU };

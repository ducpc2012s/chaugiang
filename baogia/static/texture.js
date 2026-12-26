// Vân vật liệu tính bằng nhiễu theo từng điểm ảnh, không dùng ảnh ngoài. Mọi vân lặp khít hai chiều.
const mix = (a, b, t) => a + (b - a) * t, soft = t => t * t * (3 - 2 * t), hexOf = c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16));
const cl = v => (v < 0 ? 0 : v > 1 ? 1 : v);
/** Nhiễu mượt lặp lại sau `n` × `m` ô; toạ độ 0–1. */
function noise(seed, n, m) {
  const g = new Float32Array(n * m); let s = (seed * 9301 + 49297) % 233280 || 1; for (let i = 0; i < g.length; i++) { s = (s * 16807) % 2147483647; g[i] = s / 2147483647; }
  return (u, v) => { const x = u * n, y = v * m, i = Math.floor(x), j = Math.floor(y), a = soft(x - i), b = soft(y - j), x0 = ((i % n) + n) % n, x1 = (x0 + 1) % n, y0 = ((j % m) + m) % m * n, y1 = ((j + 1) % m + m) % m * n; return mix(mix(g[y0 + x0], g[y0 + x1], a), mix(g[y1 + x0], g[y1 + x1], a), b); };
}
const layers = (seed, n, m, k) => { const l = Array.from({ length: k }, (_, i) => noise(seed + i * 31, n << i, m << i)); return (u, v) => { let s = 0, w = 0.5, t = 0; for (const f of l) { s += f(u, v) * w; t += w; w /= 2; } return s / t; }; };
/** Mỗi kiểu trả độ sáng (−1…1) hoặc màu [r, g, b] tại (u, v). Kích thước thật tính bằng mét. */
const KINDS = {
  go: { px: [512, 1280], size: [0.62, 2.05], rough: 0.5, bump: 1, make: seed => wood(seed, 17, 0.8) },
  goth: { px: [512, 1024], size: [0.5, 2.0], rough: 0.5, bump: 1, make: seed => wood(seed, 26, 0) },
  da: { px: [768, 768], size: [1.5, 1.5], rough: 0.14, bump: 0, make: (seed, base) => {
    const a = layers(seed, 2, 2, 5), b = layers(seed + 9, 3, 3, 5), c = layers(seed + 4, 5, 5, 4), dark = base[0] + base[1] + base[2] < 260, pale = base[0] > 210, ink = dark ? [205, 200, 190] : pale ? [126, 128, 134] : [226, 226, 224];
    return (u, v) => {
      const m = a(u, v), w = (m - 0.5) * 1.5, q = Math.abs(b(u + w * 0.34, v + w * 0.24) - 0.5), r = Math.abs(c(u + w * 0.2, v - w * 0.26) - 0.5);
      // Mây loang nhẹ, vân lớn đứt quãng, vân tơ mảnh.
      const k = cl(cl(0.62 - m) * (dark ? 0.05 : 0.34) + cl(1 - q * 26) ** 3 * 0.75 * cl(a(v, u) * 2.6 - 0.75) + cl(1 - r * 60) * 0.2); return base.map((n, i) => mix(n, ink[i], k));
    };
  } },
  tra: { px: [768, 768], size: [1.2, 1.2], rough: 0.4, bump: 1, make: (seed, base) => { const a = layers(seed, 2, 9, 4), b = noise(seed + 5, 46, 150), c = noise(seed + 8, 3, 22); return (u, v) => { const w = a(u, v) - 0.5, k = c(u + w * 0.1, v + w * 0.12), hole = b(u, v) > 0.86 && k > 0.52 ? 0.24 : 0; return base.map((n, i) => n * (0.9 + k * 0.2 - hole) - (i === 2 ? k * 8 : 0)); }; } },
  betong: { px: [640, 640], size: [1.4, 1.4], rough: 0.86, bump: 1, make: seed => { const a = layers(seed, 2, 2, 5), b = noise(seed + 3, 220, 220), p = noise(seed + 6, 70, 70); return (u, v) => (a(u, v) - 0.5) * 0.62 + (b(u, v) - 0.5) * 0.07 - cl((p(u, v) - 0.955) * 12) * 0.3; } },
  maicat: { px: [768, 768], size: [0.9, 0.9], rough: 0.22, bump: 0, make: (seed, base) => {
    // Hạt đá: ô Voronoi lệch tâm, mỗi hạt một màu, chừa mạch xi măng.
    const N = 34, tone = [[96, 88, 80], [187, 151, 120], [206, 199, 188], [139, 146, 143], [176, 110, 82], [70, 72, 76]], pts = []; let s = seed * 7919 + 11; const r = () => { s = (s * 16807) % 2147483647; return s / 2147483647; }; for (let i = 0; i < N * N; i++) pts.push([r(), r(), 0.12 + r() * 0.34, Math.floor(r() * tone.length), r()]);
    return (u, v) => { const x = u * N, y = v * N, i = Math.floor(x), j = Math.floor(y); let best = null, d0 = 9; for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) { const p = pts[((j + b + N) % N) * N + (i + a + N) % N], dx = x - i - a - p[0], dy = y - j - b - p[1], t = p[4] * 3, d = Math.hypot(dx * Math.cos(t) + dy * Math.sin(t), (dy * Math.cos(t) - dx * Math.sin(t)) * 1.5) / p[2]; if (d < d0) { d0 = d; best = p; } } return d0 < 1 && best[4] > 0.22 ? tone[best[3]] : base; };
  } },
  vai: { px: [512, 512], size: [0.16, 0.16], rough: 0.96, bump: 1.6, make: seed => { const a = noise(seed, 9, 128), b = noise(seed + 2, 128, 9), c = noise(seed + 7, 256, 256), N = 64; return (u, v) => { const x = u * N, y = v * N, over = (Math.floor(x) + Math.floor(y)) % 2, p = Math.sin(Math.PI * (x % 1)), q = Math.sin(Math.PI * (y % 1)); return (over ? p * 0.8 + a(u, v) * 0.5 : q * 0.8 + b(u, v) * 0.5) * 0.42 - 0.3 + (c(u, v) - 0.5) * 0.12; }; } },
  kl: { px: [512, 512], size: [0.5, 0.5], rough: 0.34, metal: 0.85, bump: 0.4, make: seed => { const a = noise(seed, 3, 512), b = noise(seed + 2, 7, 256); return (u, v) => (a(u, v) - 0.5) * 0.17 + (b(u, v) - 0.5) * 0.1; } },
};
/**
 * Vân gỗ như lát cắt qua thân cây: vòng năm là khoảng cách tới tâm cây, tâm cây lúc nông lúc sâu theo chiều dài ván
 * nên giữa ván thành vân núi, hai bên thành vân thẳng. `flat` = 0: xẻ xuyên tâm, chỉ có vân thẳng.
 */
function wood(seed, rings, flat) {
  const lift = layers(seed, 1, 3, 3), sway = layers(seed + 3, 2, 3, 3), fib = noise(seed + 5, 256, 7), fine = noise(seed + 7, 512, 26), tone = noise(seed + 9, 5, 2), pore = noise(seed + 11, 300, 46), each = noise(seed + 13, 61, 1);
  const mid = 0.38 + (seed * 7 % 25) / 100, top = (seed * 13 % 100) / 100;
  return (u, v) => {
    const x = (((u - mid + 1.5) % 1) - 0.5) * 2, deep = flat ? 0.16 + Math.abs(((v + top) % 1) - 0.5) * flat + (lift(0, v) - 0.5) * 0.22 : 0, bend = (sway(u, v) - 0.5) * (flat ? 0.16 : 0.1), t = (flat ? Math.sqrt(x * x + deep * deep) + bend * Math.max(0.15, 1 - Math.abs(x)) : u + bend * 0.35) * rings, k = Math.floor(t), f = t - k;
    // Gỗ sớm nhạt, gỗ muộn sẫm dần rồi dứt; mỗi vòng đậm nhạt khác nhau.
    const late = f < 0.74 ? (f / 0.74) ** 2.2 : 1 - soft((f - 0.74) / 0.26), w = 0.35 + each(((k * 0.618) % 1 + 1) % 1, 0) * 0.95, p = pore(u, v);
    return 0.06 - late * w * 0.17 + (fib(u, v) - 0.5) * 0.13 + (fine(u, v) - 0.5) * 0.11 + (tone(u, v) - 0.5) * 0.1 - (p > 0.7 ? (p - 0.7) * 0.75 * (0.25 + late) : 0);
  };
}
const seedOf = t => [...t].reduce((a, c) => (a * 31 + c.charCodeAt(0)) % 9973, 7);
/** Vẽ vân lên canvas; `scale` thu nhỏ cho ô màu mẫu. */
export function texture(kind, hex, code, scale = 1) {
  const K = KINDS[kind], [w, h] = K.px.map(v => Math.round(v * scale)), base = hexOf(hex), f = K.make(seedOf(code), base), c = document.createElement('canvas'); c.width = w; c.height = h;
  const g = c.getContext('2d'), im = g.createImageData(w, h), d = im.data;
  for (let y = 0, o = 0; y < h; y++) for (let x = 0; x < w; x++, o += 4) { const q = f((x + 0.5) / w, (y + 0.5) / h); for (let i = 0; i < 3; i++) d[o + i] = typeof q === 'number' ? (q < 0 ? base[i] * (1 + q) : base[i] + (255 - base[i]) * q * 0.75) : q[i]; d[o + 3] = 255; }
  g.putImageData(im, 0, 0); return c;
}
export const props = kind => KINDS[kind];
export const isWood = kind => kind === 'go' || kind === 'goth';
const chips = new Map();
/** Ảnh nhỏ của một màu để làm nút chọn; màu trơn trả null. */
export function chip([code, , hex, kind]) {
  if (!KINDS[kind]) return null;
  const k = `${code}:${hex}:${kind}`;
  if (!chips.has(k)) { const full = texture(kind, hex, code, isWood(kind) ? 0.22 : 0.16), c = document.createElement('canvas'); c.width = c.height = 60; const g = c.getContext('2d'); if (kind === 'vai') g.drawImage(texture(kind, hex, code, 0.5), 0, 0, 60, 60, 0, 0, 60, 60); else g.drawImage(full, 0, 0, Math.min(full.width, isWood(kind) ? 80 : full.width), Math.min(full.height, isWood(kind) ? 90 : full.height), 0, 0, 60, 60); chips.set(k, c.toDataURL()); }
  return chips.get(k);
}

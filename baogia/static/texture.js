// Vân vật liệu tính bằng nhiễu theo từng điểm ảnh, không dùng ảnh ngoài. Mọi vân lặp khít hai chiều.
const mix = (a, b, t) => a + (b - a) * t, soft = t => t * t * (3 - 2 * t);
const normHex = (c, fb = '#d8d4cc') => {
  if (typeof c !== 'string') return fb;
  const t = c.trim();
  if (/^#[0-9a-f]{6}$/i.test(t)) return t;
  if (/^#[0-9a-f]{3}$/i.test(t)) return `#${t[1]}${t[1]}${t[2]}${t[2]}${t[3]}${t[3]}`;
  return fb;
};
const hexOf = c => { const h = normHex(c); return [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16)); };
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
const hasOwn = (o, k) => typeof k === 'string' && Object.prototype.hasOwnProperty.call(o, k);
const seedOf = t => [...String(t || '')].reduce((a, c) => (a * 31 + c.charCodeAt(0)) % 9973, 7);
export const props = kind => (hasOwn(KINDS, kind) ? KINDS[kind] : undefined);
export const isWood = kind => kind === 'go' || kind === 'goth';
/** Vẽ vân lên canvas; `scale` thu nhỏ cho ô màu mẫu. */
export function texture(kind, hex, code, scale = 1) {
  const sc = Number.isFinite(scale) && scale > 0 ? scale : 1;
  const K = props(kind);
  if (!K) {
    const s = Math.max(1, Math.round(64 * sc)), c = document.createElement('canvas');
    c.width = c.height = s;
    const g = c.getContext('2d');
    g.fillStyle = normHex(hex);
    g.fillRect(0, 0, s, s);
    return c;
  }
  const [w, h] = K.px.map(v => Math.max(1, Math.round(v * sc))), base = hexOf(hex), f = K.make(seedOf(code), base), c = document.createElement('canvas'); c.width = w; c.height = h;
  const g = c.getContext('2d'), im = g.createImageData(w, h), d = im.data;
  for (let y = 0, o = 0; y < h; y++) for (let x = 0; x < w; x++, o += 4) { const q = f((x + 0.5) / w, (y + 0.5) / h); for (let i = 0; i < 3; i++) d[o + i] = typeof q === 'number' ? (q < 0 ? base[i] * (1 + q) : base[i] + (255 - base[i]) * q * 0.75) : q[i]; d[o + 3] = 255; }
  g.putImageData(im, 0, 0); return c;
}
const chips = new Map();
/** Ảnh nhỏ của một màu để làm nút chọn; màu trơn trả null. */
export function chip(tup) {
  if (!Array.isArray(tup)) return null;
  const [code, , hex, kind] = tup;
  if (!props(kind)) return null;
  const k = `${code}:${hex}:${kind}`;
  if (!chips.has(k)) { const full = texture(kind, hex, code, isWood(kind) ? 0.22 : 0.16), c = document.createElement('canvas'); c.width = c.height = 60; const g = c.getContext('2d'); if (kind === 'vai') g.drawImage(texture(kind, hex, code, 0.5), 0, 0, 60, 60, 0, 0, 60, 60); else g.drawImage(full, 0, 0, Math.min(full.width, isWood(kind) ? 80 : full.width), Math.min(full.height, isWood(kind) ? 90 : full.height), 0, 0, 60, 60); chips.set(k, c.toDataURL()); }
  return chips.get(k);
}

// ------------------------------------------------------------- PBR Profiles & Channel Packing
/**
 * Map a board SKU's `(surface, finish, pattern, kind, hasTex)` metadata to its physical PBR profile.
 * Zero Three.js dependency; deterministic across all 45 live catalog triples and custom SKUs.
 */
export function pbrProfile(surface, finish, pattern, kind, hasTex) {
  const s = typeof surface === 'string' ? surface.trim().toLowerCase() : '';
  const f = typeof finish === 'string' ? finish.trim().toLowerCase() : '';
  const p = typeof pattern === 'string' ? pattern.trim().toLowerCase() : '';
  const k = typeof kind === 'string' ? kind.trim().toLowerCase() : 'matte';
  const tex = !!hasTex;

  // 1. Decor upholstery (sofa/chair/rug/pillow)
  if (k === 'fabric') {
    return { name: 'fabric_decor', physical: false, roughness: 0.94, metalness: 0, clearcoat: 0, clearcoatRoughness: 0, envMapIntensity: 0.55, bumpScale: tex ? 1.10 : 0, roughVar: tex ? 0.05 : 0, metalMap: false };
  }
  // 2. SuperMatte & Matte Acrylic (never forced mirror-gloss even on acr18 board)
  if (f === 'supermatte' || (s === 'acrylic' && f === 'matte')) {
    return { name: 'supermatte', physical: false, roughness: 0.85, metalness: 0, clearcoat: 0, clearcoatRoughness: 0, envMapIntensity: 0.65, bumpScale: tex ? 0.20 : 0, roughVar: tex ? 0.04 : 0, metalMap: false };
  }
  // 3. Pearlescent finishes (Acrylic / Laminate pearl)
  if (f === 'pearl') {
    return { name: 'pearl', physical: true, roughness: 0.24, metalness: 0.18, clearcoat: 0.65, clearcoatRoughness: 0.14, envMapIntensity: 1.25, bumpScale: tex ? 0.10 : 0, roughVar: tex ? 0.04 : 0, metalMap: false };
  }
  // 4a. High-gloss metallic (Acrylic metallic / Glossy Metallica / metallic on gloss front)
  if ((f === 'metallic' || p === 'kl') && (s === 'acrylic' || f === 'gloss' || k === 'gloss')) {
    return { name: 'gloss_metallic', physical: true, roughness: 0.18, metalness: 0.78, clearcoat: 0.90, clearcoatRoughness: 0.05, envMapIntensity: 1.50, bumpScale: tex ? 0.12 : 0, roughVar: tex ? 0.05 : 0, metalMap: tex };
  }
  // 4b. Brushed / satin metallic (Laminate Metallica / Melamine metallic)
  if (f === 'metallic' || p === 'kl') {
    return { name: 'metallic', physical: false, roughness: 0.30, metalness: 0.78, clearcoat: 0, clearcoatRoughness: 0, envMapIntensity: 1.45, bumpScale: tex ? 0.30 : 0, roughVar: tex ? 0.08 : 0, metalMap: tex };
  }
  // 5. Acrylic High-Gloss (solid or printed pattern under mirror acrylic topcoat)
  if (s === 'acrylic') {
    return { name: 'acrylic_gloss', physical: true, roughness: 0.07, metalness: 0, clearcoat: 1.00, clearcoatRoughness: 0.045, envMapIntensity: 1.35, bumpScale: 0, roughVar: 0, metalMap: false };
  }
  // 6. High-Gloss Laminate
  if (f === 'gloss') {
    return { name: 'laminate_gloss', physical: true, roughness: 0.10, metalness: 0, clearcoat: 0.90, clearcoatRoughness: 0.06, envMapIntensity: 1.25, bumpScale: 0, roughVar: 0, metalMap: false };
  }
  // 7. Glossy board front override (only for custom/uncategorized SKUs without an explicit non-gloss surface/pattern)
  if (k === 'gloss' && (!s || s === 'khac') && f !== 'matte' && f !== 'textured' && f !== 'fabric' && p !== 'vai' && p !== 'betong' && p !== 'tra') {
    return { name: 'board_gloss', physical: true, roughness: 0.07, metalness: 0, clearcoat: 1.00, clearcoatRoughness: 0.045, envMapIntensity: 1.35, bumpScale: 0, roughVar: 0, metalMap: false };
  }
  // 8. Concrete & Travertine (strictly before marble_stone and melamine/laminate)
  if (p === 'betong' || p === 'tra') {
    return { name: 'concrete', physical: false, roughness: 0.82, metalness: 0, clearcoat: 0, clearcoatRoughness: 0, envMapIntensity: 0.75, bumpScale: tex ? 0.85 : 0, roughVar: tex ? 0.10 : 0, metalMap: false };
  }
  // 9. Woven fabric / linen / leather
  if (f === 'fabric' || p === 'vai') {
    return { name: 'fabric', physical: false, roughness: 0.94, metalness: 0, clearcoat: 0, clearcoatRoughness: 0, envMapIntensity: 0.55, bumpScale: tex ? 1.10 : 0, roughVar: tex ? 0.05 : 0, metalMap: false };
  }
  // 10. Natural Veneer (deep wood pores + warm satin PU coat)
  if (s === 'veneer') {
    return { name: 'veneer', physical: true, roughness: 0.52, metalness: 0, clearcoat: 0.18, clearcoatRoughness: 0.32, envMapIntensity: 1.00, bumpScale: tex ? 0.88 : 0, roughVar: tex ? 0.14 : 0, metalMap: false };
  }
  // 11. Polished Marble / Stone / Terrazzo (excludes matte/textured decorative patterns)
  if ((p === 'da' || p === 'maicat' || f === 'stone') && f !== 'matte' && f !== 'textured') {
    return { name: 'marble_stone', physical: true, roughness: 0.18, metalness: 0.02, clearcoat: 0.45, clearcoatRoughness: 0.12, envMapIntensity: 1.15, bumpScale: tex ? 0.18 : 0, roughVar: tex ? 0.06 : 0, metalMap: false };
  }
  // 12. Laminate HPL
  if (s === 'laminate') {
    return { name: 'laminate', physical: false, roughness: 0.44, metalness: 0, clearcoat: 0, clearcoatRoughness: 0, envMapIntensity: 0.95, bumpScale: tex ? (f === 'textured' ? 0.72 : isWood(p) ? 0.55 : 0.25) : 0, roughVar: tex ? 0.10 : 0, metalMap: false };
  }
  // 13. Textured Melamine (synchronized / deep emboss)
  if (f === 'textured') {
    return { name: 'melamine_textured', physical: false, roughness: tex ? 0.56 : 0.60, metalness: 0, clearcoat: 0, clearcoatRoughness: 0, envMapIntensity: tex ? 0.88 : 0.85, bumpScale: tex ? 0.68 : 0, roughVar: tex ? 0.11 : 0, metalMap: false };
  }
  // 14. Default Melamine & legacy/custom fallback
  return { name: 'melamine', physical: false, roughness: 0.52, metalness: 0, clearcoat: 0, clearcoatRoughness: 0, envMapIntensity: 0.90, bumpScale: tex ? (isWood(p) ? 0.42 : 0.35) : 0, roughVar: tex ? 0.09 : 0, metalMap: false };
}

export const needsPbrTex = p => !!(p && (p.bumpScale > 0 || p.roughVar > 0 || p.metalMap));

/** Meter-scale physical tile dimensions `[mw, mh]` for real WebP swatch maps. */
export function tileSize(texAspect, pattern, img) {
  const iw = img ? (img.naturalWidth || img.width || 0) : 0;
  const ih = img ? (img.naturalHeight || img.height || 0) : 0;
  if (texAspect === 2 || (!texAspect && iw > 0 && ih > iw * 1.4)) return [1.22, 2.44];
  switch (pattern) {
    case 'vai': return [0.32, 0.32];
    case 'kl': return [0.60, 0.60];
    case 'da':
    case 'betong':
    case 'tra':
    case 'maicat': return [1.22, 1.22];
    case 'go':
    case 'goth': return [0.90, 0.90];
    default: return [1.0, 1.0];
  }
}

let _readCanvas = null, _readCtx = null;

/**
 * Derive a single packed linear PBR canvas from a decoded swatch image/canvas:
 *   R = bump height [0..255]        (Three.js bumpMap .x)
 *   G = absolute roughness [0..255] (Three.js roughnessMap .g; set mat.roughness = 1.0 when attached)
 *   B = absolute metalness [0..255] (Three.js metalnessMap .b; set mat.metalness = 1.0 when attached; 255 if !metalMap)
 *   A = 255
 * Returns null if profile does not need any derived PBR maps.
 */
export function buildPbrMaps(img, profile) {
  if (!img || !needsPbrTex(profile)) return null;
  const w = img.naturalWidth || img.width || 0;
  const h = img.naturalHeight || img.height || 0;
  if (!w || !h) return null;

  if (!_readCanvas) {
    _readCanvas = document.createElement('canvas');
    _readCtx = _readCanvas.getContext('2d', { willReadFrequently: true });
  }
  if (_readCanvas.width !== w || _readCanvas.height !== h) {
    _readCanvas.width = w;
    _readCanvas.height = h;
  }
  _readCtx.clearRect(0, 0, w, h);
  _readCtx.drawImage(img, 0, 0, w, h);
  const src = _readCtx.getImageData(0, 0, w, h).data;

  const n = w * h;
  const luma = new Float32Array(n);
  const hist = new Uint32Array(256);
  for (let i = 0, o = 0; i < n; i++, o += 4) {
    const L = 0.299 * src[o] + 0.587 * src[o + 1] + 0.114 * src[o + 2];
    luma[i] = L;
    const b = (L + 0.5) | 0;
    hist[b < 0 ? 0 : b > 255 ? 255 : b]++;
  }

  // 5th–95th percentile contrast window in O(256)
  const t05 = n * 0.05, t95 = n * 0.95;
  let acc = 0, lo = 0, hi = 255, gotLo = false;
  for (let b = 0; b < 256; b++) {
    acc += hist[b];
    if (!gotLo && acc >= t05) { lo = b; gotLo = true; }
    if (acc >= t95) { hi = b; break; }
  }
  const mid = (lo + hi) * 0.5;
  // Minimum contrast floor (10) prevents 0/0 NaN on flat textures (span===0)
  // and suppresses 1–2 LSB WebP block amplification on near-flat swatches.
  const invSpan = 1 / Math.max(hi - lo, 10);

  const outCanvas = document.createElement('canvas');
  outCanvas.width = w;
  outCanvas.height = h;
  const outCtx = outCanvas.getContext('2d');
  const outImg = outCtx.createImageData(w, h);
  const out = outImg.data;

  const baseR = profile.roughness;
  const twoRV = 2 * profile.roughVar;
  const baseM = profile.metalness;
  const useM = !!profile.metalMap;

  for (let y = 0; y < h; y++) {
    const ym = y > 0 ? y - 1 : 0;
    const yp = y + 1 < h ? y + 1 : h - 1;
    const row = y * w, rowm = ym * w, rowp = yp * w;
    for (let x = 0; x < w; x++) {
      const xm = x > 0 ? x - 1 : 0;
      const xp = x + 1 < w ? x + 1 : w - 1;
      const idx = row + x;
      const L = luma[idx];
      // Clamped-edge 4-neighbor average matches MIRRORED_REPEAT boundary reflection
      const avg = 0.25 * (luma[row + xm] + luma[row + xp] + luma[rowm + x] + luma[rowp + x]);
      let nL = 0.5 + (L - mid) * invSpan;
      if (nL < 0) nL = 0; else if (nL > 1) nL = 1;
      let hp = 0.5 + (L - avg) * invSpan * 2.0;
      if (hp < 0) hp = 0; else if (hp > 1) hp = 1;

      const o = idx * 4;
      let hgt = nL * 0.7 + hp * 0.3;
      if (hgt < 0) hgt = 0; else if (hgt > 1) hgt = 1;
      out[o] = (hgt * 255 + 0.5) | 0;

      let r = baseR + (0.5 - nL) * twoRV;
      if (r < 0.045) r = 0.045; else if (r > 1) r = 1;
      out[o + 1] = (r * 255 + 0.5) | 0;

      if (useM) {
        let m = baseM + (nL - 0.5) * 0.14;
        if (m < 0) m = 0; else if (m > 1) m = 1;
        out[o + 2] = (m * 255 + 0.5) | 0;
      } else {
        out[o + 2] = 255;
      }
      out[o + 3] = 255;
    }
  }
  outCtx.putImageData(outImg, 0, 0);
  return outCanvas;
}

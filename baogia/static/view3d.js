// Cảnh 3D: dựng phòng và các khối do lõi Rust trả về, chọn / kéo / kéo giãn vật.
import {
  Scene, PerspectiveCamera, WebGLRenderer, Group, Mesh, Color, Vector2, Vector3, Plane, Raycaster, BufferGeometry, Float32BufferAttribute,
  CylinderGeometry, SphereGeometry, ShapeGeometry, Shape, BoxGeometry, EdgesGeometry, LineSegments, LineBasicMaterial, MeshStandardMaterial, MeshPhysicalMaterial, MeshBasicMaterial,
  CanvasTexture, PMREMGenerator, DirectionalLight, HemisphereLight, SRGBColorSpace, NeutralToneMapping, PCFShadowMap, RepeatWrapping, DoubleSide,
  OrbitControls, RoomEnvironment, RoundedBoxGeometry, mergeGeometries,
} from './three.js';
import { walls, outer, holes, bounds, rad, depth, top, labelPoint, roomAt } from './geom.js';

const M = 0.001;
let seed = 7;
const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; };

// ------------------------------------------------------------- Vật liệu
function canvas(w, h, draw) { const c = document.createElement('canvas'); c.width = w; c.height = h; draw(c.getContext('2d'), w, h); return c; }
function shade(hex, k) { const c = new Color(hex); return '#' + (k < 0 ? c.multiplyScalar(1 + k) : c.lerp(new Color('#fff'), k)).getHexString(); }
function woodGrain(g, x, y, w, h, hex, dens = 1) {
  g.save(); g.beginPath(); g.rect(x, y, w, h); g.clip();
  g.fillStyle = hex; g.fillRect(x, y, w, h);
  const cx = x + w * (0.25 + rnd() * 0.5), cy = y + h * rnd();
  for (let i = 0; i < w / 2.2 * dens; i++) {
    const px = x + rnd() * w, d = (px - cx) / w, a = 0.05 + rnd() * 0.12;
    g.strokeStyle = shade(hex, rnd() < 0.72 ? -0.35 : 0.3); g.globalAlpha = a; g.lineWidth = 0.6 + rnd() * 1.6;
    g.beginPath(); g.moveTo(px, y);
    // Vân bè ra quanh một "tâm" để giống vân gỗ xẻ tiếp tuyến.
    for (let t = 0; t <= 8; t++) { const yy = y + h * t / 8, b = Math.exp(-(((yy - cy) / h) ** 2) * 7); g.lineTo(px + d * w * 0.34 * b + (rnd() - 0.5) * 1.6, yy); }
    g.stroke();
  }
  g.restore(); g.globalAlpha = 1;
}
function tex(c, mw, mh) {
  const t = new CanvasTexture(c);
  t.colorSpace = SRGBColorSpace; t.wrapS = t.wrapT = RepeatWrapping; t.repeat.set(1 / mw, 1 / mh); t.anisotropy = 8;
  return t;
}
const floorTex = {
  g: hex => tex(canvas(768, 1024, (g, w, h) => {
    const n = 6, pw = w / n;
    for (let i = 0; i < n; i++) for (let k = -1, off = ((i * 0.37) % 1) * h; k < 2; k++) {
      const y = off + k * h, tone = shade(hex, (rnd() - 0.5) * 0.16);
      woodGrain(g, i * pw, y, pw, h, tone, 0.8);
      g.fillStyle = 'rgba(40,25,10,.4)'; g.fillRect(i * pw, y, pw, 1.6);
    }
    g.fillStyle = 'rgba(40,25,10,.32)'; for (let i = 0; i < n; i++) g.fillRect(i * pw, 0, 1.4, h);
  }), 1.14, 1.6),
  o: hex => tex(canvas(512, 512, (g, w) => {
    g.fillStyle = hex; g.fillRect(0, 0, w, w);
    for (let i = 0; i < 260; i++) { g.globalAlpha = 0.05; g.fillStyle = rnd() < 0.5 ? '#fff' : '#8a8378'; g.beginPath(); g.ellipse(rnd() * w, rnd() * w, 8 + rnd() * 50, 4 + rnd() * 16, rnd() * 3, 0, 7); g.fill(); }
    g.globalAlpha = 1; g.strokeStyle = 'rgba(90,82,72,.5)'; g.lineWidth = 3; g.strokeRect(0, 0, w, w);
  }), 0.8, 0.8),
  '': hex => tex(canvas(64, 64, (g, w) => { g.fillStyle = hex; g.fillRect(0, 0, w, w); }), 1, 1),
};
const FIXED = {
  taynam: { color: '#3b3733', metalness: 0.75, roughness: 0.35 }, inox: { color: '#c9ccce', metalness: 0.95, roughness: 0.24 }, inoxtoi: { color: '#7d8184', metalness: 0.8, roughness: 0.4 },
  nem: { color: '#f4f1ea', roughness: 0.95 }, goi: { color: '#ffffff', roughness: 0.95 }, goi2: { color: '#8c6a4f', roughness: 0.95 }, da: { color: '#ece9e4', roughness: 0.16, metalness: 0.02 },
  go: { color: '#6a4a33', roughness: 0.55 }, den: { color: '#242425', roughness: 0.5 }, trang: { color: '#f5f4f1', roughness: 0.5 }, xamtoi: { color: '#4c4e51', roughness: 0.5, metalness: 0.3 },
  su: { color: '#fafaf8', roughness: 0.12 }, kinhden: { color: '#0e0f11', roughness: 0.08, metalness: 0.2 }, vachbep: { color: '#b9babb', roughness: 0.4 },
  man: { color: '#11151c', roughness: 0.18, emissive: '#1b2a3c', emissiveIntensity: 0.55 }, guong: { color: '#dfe7ea', roughness: 0.03, metalness: 1 },
  la: { color: '#4d7442', roughness: 0.8 }, la2: { color: '#6b9152', roughness: 0.8 }, dat: { color: '#3f3227', roughness: 1 }, than: { color: '#6d5a3f', roughness: 0.9 },
  densang: { color: '#fff4dc', emissive: '#ffe2ad', emissiveIntensity: 1.5 }, chaoden: { color: '#f2e6cf', emissive: '#f0cf98', emissiveIntensity: 0.35, roughness: 0.9, side: DoubleSide },
  nuoc: { color: '#bfe0e6', roughness: 0.05 }, vairem: { color: '#e4dac8', roughness: 1 }, tuong: { color: '#e9e5dd', roughness: 0.95 },
};
const cache = new Map();
const memo = (k, f) => { if (!cache.has(k)) cache.set(k, f()); return cache.get(k); };
const glass = () => memo('kinh', () => new MeshPhysicalMaterial({ color: '#cfe3e4', roughness: 0.05, transparent: true, opacity: 0.28, depthWrite: false, side: DoubleSide }));
const FABRIC = /sofa|ghe|don|tham|goi/;
export class Materials {
  constructor(finishes, floors) { this.f = new Map(finishes.map(f => [f[0], f])); this.fl = new Map(floors.map(f => [f[0], f])); }
  finish(code, kind) {
    const f = this.f.get(code) || this.f.get('trang');
    return memo(`f:${f[0]}:${kind}`, () => {
      const rough = { gloss: 0.1, fabric: 0.95, matte: 0.56 }[kind];
      if (f[3]) return new MeshStandardMaterial({ map: tex(canvas(512, 1024, (g, w, h) => woodGrain(g, 0, 0, w, h, f[2])), 0.6, 1.25), roughness: Math.min(rough, 0.62) });
      return kind === 'gloss' ? new MeshPhysicalMaterial({ color: f[2], roughness: 0.12, clearcoat: 1, clearcoatRoughness: 0.05 }) : new MeshStandardMaterial({ color: f[2], roughness: rough });
    });
  }
  get(key, o, gloss) {
    if (key === 'canh') return this.finish(o.color, gloss ? 'gloss' : 'matte');
    if (key === 'thung' || key === 'hau') return this.finish(o.color2 || 'trang', 'matte');
    if (key === 'chinh') return this.finish(o.color, FABRIC.test(o.kind) ? 'fabric' : 'matte');
    if (key === 'kinh') return glass();
    if (key === 'kinhmau') return memo('kinhmau', () => new MeshPhysicalMaterial({ color: '#d9e4df', roughness: 0.06, clearcoat: 1 }));
    if (key === 'tranh') return memo('tranh', () => new MeshStandardMaterial({ roughness: 0.9, map: tex(canvas(256, 256, (g, w) => {
      g.fillStyle = '#efe6d6'; g.fillRect(0, 0, w, w);
      for (const [c, x, y, r] of [['#c98d5e', 90, 100, 58], ['#5f7257', 160, 165, 66], ['#2f4256', 195, 80, 34], ['#e2c7a2', 60, 190, 44]]) { g.fillStyle = c; g.beginPath(); g.arc(x, y, r, 0, 7); g.fill(); }
    }), 0.9, 0.6) }));
    return memo('x:' + key, () => new MeshStandardMaterial(FIXED[key] || { color: '#bbb' }));
  }
  floor(code) { const f = this.fl.get(code) || [...this.fl.values()][0]; return memo('s:' + f[0], () => new MeshStandardMaterial({ map: floorTex[f[3]](f[2]), roughness: f[3] === 'o' ? 0.3 : 0.55 })); }
  paint(hex) { return memo('p:' + hex, () => new MeshStandardMaterial({ color: hex, roughness: 0.96 })); }
}

// ------------------------------------------------------------- Khối
const FACES = [[0, 1], [0, -1], [1, 1], [1, -1], [2, 1], [2, -1]];
/** Hộp có toạ độ vân theo mét, vân chạy theo trục `g`. */
function board(d, g) {
  const pos = [], nor = [], uv = [], off = [rnd() * 3, rnd() * 3];
  for (const [ax, s] of FACES) {
    const rest = [0, 1, 2].filter(a => a !== ax), v = rest.includes(g) ? g : rest[1], u = rest.find(a => a !== v);
    const P = (a, b) => { const p = [0, 0, 0]; p[ax] = s * d[ax] / 2; p[u] = a * d[u] / 2; p[v] = b * d[v] / 2; return p; };
    const q = [P(-1, -1), P(1, -1), P(1, 1), P(-1, 1)], t = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
    // Thứ tự đỉnh phải để pháp tuyến hướng ra ngoài.
    const e = k => [0, 1, 2].map(c => q[k][c] - q[0][c]), [m, n1] = [e(1), e(2)], c = (ax + 1) % 3, r = (ax + 2) % 3;
    const flip = (m[c] * n1[r] - m[r] * n1[c]) * s < 0;
    for (const i of flip ? [0, 2, 1, 0, 3, 2] : [0, 1, 2, 0, 2, 3]) {
      pos.push(...q[i]); const n = [0, 0, 0]; n[ax] = s; nor.push(...n); uv.push(t[i][0] * d[u] / 2 + off[0], t[i][1] * d[v] / 2 + off[1]);
    }
  }
  return raw(pos, nor, uv);
}
function raw(pos, nor, uv) {
  const b = new BufferGeometry();
  b.setAttribute('position', new Float32BufferAttribute(pos, 3)); b.setAttribute('normal', new Float32BufferAttribute(nor, 3)); b.setAttribute('uv', new Float32BufferAttribute(uv, 2));
  return b;
}
function solid(p) {
  const d = p.d.map(v => v * M), big = Math.max(...p.d) > 250;
  let g;
  switch (p.k) {
    case 'b': g = board(d, p.g); break;
    case 'r': { const r = Math.min((p.r || 10) * M, Math.min(...d) / 2 - 1e-4); g = r > 0.0015 ? new RoundedBoxGeometry(...d, r > 0.02 ? 4 : 2, r) : board(d, 1); break; }
    case 'e': g = new SphereGeometry(0.5, 18, 12).scale(...d); break;
    case 'c': { const t = p.r / 100, k = Math.max(1, t); g = new CylinderGeometry(0.5 * t / k, 0.5 / k, 1, 32).scale(...d); break; }
    default: {
      g = new CylinderGeometry(0.5, 0.5, 1, big ? 40 : 14);
      if (p.k === 'x') g.rotateZ(Math.PI / 2); if (p.k === 'z') g.rotateX(Math.PI / 2);
      g.scale(...d);
    }
  }
  if (g.index) g = g.toNonIndexed();
  for (const n of Object.keys(g.attributes)) if (!['position', 'normal', 'uv'].includes(n)) g.deleteAttribute(n);
  return g;
}

/** Dựng một vật từ danh sách khối. Gốc toạ độ ở tâm mặt đáy. */
export function build(prims, o, mats, gloss) {
  const root = new Group(), parts = new Map(), sx = o.w / 2, sz = depth(o) / 2;
  for (const p of prims) {
    const key = p.v ? p.v.join() : '';
    if (!parts.has(key)) parts.set(key, { v: p.v, by: new Map() });
    const by = parts.get(key).by, pivot = p.v?.[0] === 1 ? p.v[1] : 0, pz = p.v?.[0] === 1 ? hinge(prims, p.v) : 0;
    const g = solid(p).translate((p.o[0] + p.d[0] / 2 - (p.v?.[0] === 1 ? pivot : sx)) * M, (p.o[1] + p.d[1] / 2) * M, (p.o[2] + p.d[2] / 2 - (p.v?.[0] === 1 ? pz : sz)) * M);
    if (!by.has(p.m)) by.set(p.m, []);
    by.get(p.m).push(g);
    parts.get(key).at = p.v?.[0] === 1 ? [(pivot - sx) * M, (pz - sz) * M] : null;
  }
  for (const { v, by, at } of parts.values()) {
    const grp = v ? new Group() : root;
    if (v) { root.add(grp); if (at) grp.position.set(at[0], 0, at[1]); grp.userData.v = v; }
    for (const [m, list] of by) {
      const mesh = new Mesh(list.length > 1 ? mergeGeometries(list) : list[0], mats.get(m, o, gloss));
      mesh.castShadow = m !== 'kinh'; mesh.receiveShadow = m !== 'kinh';
      grp.add(mesh);
    }
  }
  return root;
}
const hinge = (prims, v) => Math.min(...prims.filter(p => p.v && p.v[1] === v[1] && p.v[0] === 1).map(p => p.o[2]));
export function swing(root, open) {
  for (const g of root.children) if (g.userData.v) {
    const [t, , left] = g.userData.v;
    if (t === 1) g.rotation.y = open ? (left ? -1 : 1) * 1.75 : 0; else g.position.z = open ? g.userData.v[1] * M : 0;
  }
}
const dispose = g => g.traverse(m => { if (m.geometry) m.geometry.dispose(); });

/** Tường, sàn, trần, cửa của một phòng. */
function buildRoom(rooms, r, mats) {
  const root = new Group(), parts = [], H = r.h * M, out = outer(r, r.thick - 1.5), n = r.pts.length;
  const cap = memo('cap', () => new MeshStandardMaterial({ color: '#8f8579', roughness: 0.95, side: DoubleSide })), white = memo('len', () => new MeshStandardMaterial({ color: '#f7f5f1', roughness: 0.6 }));
  const shape = new Shape(r.pts.map(p => new Vector2(p[0] * M, p[1] * M)));
  for (const up of [true, false]) {
    const g = new ShapeGeometry(shape), p = g.attributes.position, nn = g.attributes.normal, idx = g.index.array;
    for (let i = 0; i < p.count; i++) { p.setXYZ(i, p.getX(i), up ? 0 : H, p.getY(i)); nn.setXYZ(i, 0, up ? 1 : -1, 0); }
    if (up) for (let i = 0; i < idx.length; i += 3) [idx[i + 1], idx[i + 2]] = [idx[i + 2], idx[i + 1]];
    const m = new Mesh(g, up ? mats.floor(r.floor) : memo('tran', () => new MeshStandardMaterial({ color: '#fbfaf7', roughness: 1, emissive: '#fbfaf7', emissiveIntensity: 0.32 })));
    m.receiveShadow = up; m.userData.room = r.id; m.userData.ceiling = !up;
    root.add(m);
  }
  walls(r).forEach((w, i) => {
    const grp = new Group(), stub = new Group(), t = (r.thick - 1.5) * M, hs = holes(rooms, r, w), L = w.len * M;
    const P = (s, y, back = 0) => [(w.a[0] + w.u[0] * s / M - w.n[0] * back / M) * M, y, (w.a[1] + w.u[1] * s / M - w.n[1] * back / M) * M];
    const face = { p: [], n: [], t: [] }, rim = { p: [], n: [], t: [] }, base = { p: [], n: [], t: [] };
    const N = [w.n[0], 0, w.n[1]];
    // Mặt quay vào phòng phải là mặt trước: xét chiều đi của tường.
    const cw = w.u[0] * w.n[1] - w.u[1] * w.n[0] > 0;
    const quad = (B, a, b, c, d, nn) => { for (const q of cw ? [a, b, c, a, c, d] : [a, c, b, a, d, c]) { B.p.push(...q); B.n.push(...nn); B.t.push(q[0] + q[2], q[1]); } };
    const cuts = [0, L]; hs.forEach(o => cuts.push(o.at * M, (o.at + o.w) * M));
    const xs = [...new Set(cuts.map(v => Math.min(L, Math.max(0, v))))].sort((a, b) => a - b);
    for (let k = 0; k + 1 < xs.length; k++) {
      const [s0, s1] = [xs[k], xs[k + 1]], mid = (s0 + s1) / 2;
      if (s1 - s0 < 1e-5) continue;
      const gapsY = hs.filter(o => o.at * M < mid && (o.at + o.w) * M > mid).map(o => [o.sill * M, Math.min(H, (o.sill + o.h) * M)]).sort((a, b) => a[0] - b[0]);
      let y = 0;
      for (const [g0, g1] of [...gapsY, [H, H]]) { if (g0 - y > 1e-5) quad(face, P(s0, y), P(s1, y), P(s1, g0), P(s0, g0), N); y = Math.max(y, g1); }
      if (!gapsY.some(g => g[0] < 0.01)) quad(base, P(s0, 0, -0.012), P(s1, 0, -0.012), P(s1, 0.08, -0.012), P(s0, 0.08, -0.012), N);
    }
    for (const o of hs) {
      const s0 = Math.max(0, o.at * M), s1 = Math.min(L, (o.at + o.w) * M), y0 = o.sill * M, y1 = Math.min(H, (o.sill + o.h) * M), th = (o.own ? t : (o.gap || r.thick) * M / 2);
      quad(rim, P(s0, y0), P(s0, y0, th), P(s0, y1, th), P(s0, y1), [w.u[0], 0, w.u[1]]); quad(rim, P(s1, y0), P(s1, y0, th), P(s1, y1, th), P(s1, y1), [-w.u[0], 0, -w.u[1]]);
      quad(rim, P(s0, y1), P(s1, y1), P(s1, y1, th), P(s0, y1, th), [0, -1, 0]); quad(rim, P(s0, y0 + 0.001), P(s1, y0 + 0.001), P(s1, y0 + 0.001, th), P(s0, y0 + 0.001, th), [0, 1, 0]);
    }
    const j = (i + 1) % n, V = (p, y) => [p[0] * M, y, p[1] * M], edge = { p: [], n: [], t: [] };
    quad(edge, V(r.pts[i], H), V(r.pts[j], H), V(out[j], H), V(out[i], H), [0, 1, 0]);
    quad(edge, V(r.pts[i], 0), V(out[i], 0), V(out[i], H), V(r.pts[i], H), [-w.u[0], 0, -w.u[1]]); quad(edge, V(r.pts[j], 0), V(out[j], 0), V(out[j], H), V(r.pts[j], H), [w.u[0], 0, w.u[1]]);
    const add = (G, B, m, sh) => { if (!B.p.length) return; const q = new Mesh(raw(B.p, B.n, B.t), m); q.receiveShadow = sh; q.userData.wall = [r.id, i]; G.add(q); return q; };
    add(grp, face, mats.paint(r.wall), true); add(grp, base, white, true); const cut = add(grp, edge, cap, false);
    const rimM = memo('rim', () => new MeshStandardMaterial({ color: '#efebe3', roughness: 0.9, side: DoubleSide }));
    add(grp, rim, rimM, false);
    // Tường quay lưng về người xem chỉ còn chân tường thấp để nhìn vào trong.
    const low = { p: [], n: [], t: [] }, h0 = 0.09;
    quad(low, V(r.pts[i], h0), V(r.pts[j], h0), V(out[j], h0), V(out[i], h0), [0, 1, 0]); quad(low, V(out[i], 0), V(out[j], 0), V(out[j], h0), V(out[i], h0), [-w.n[0], 0, -w.n[1]]);
    add(stub, low, cap, false);
    root.add(grp, stub);
    const rec = { grp, stub, cut, a: new Vector3(...P(L / 2, H / 2)), n: new Vector3(...N), doors: [], room: r.id, i };
    for (const o of hs) if (o.own) {
      const d = buildOpening(o.o, mats); d.position.set(...P(o.at * M, o.sill * M, t / 2));
      d.rotation.y = -Math.atan2(w.u[1], w.u[0]); d.userData.opening = o.o.id;
      d.userData.side = cw ? 1 : -1;
      if (!cw) d.scale.z = -1;
      root.add(d); rec.doors.push(d);
    } else rec.see = (rec.see || []).concat(o.o.id);
    parts.push(rec);
  });
  return { root, parts };
}
/** Cánh cửa và khung: x dọc tường, z hướng vào phòng. */
function buildOpening(o, mats) {
  const g = new Group(), w = o.w * M, h = o.h * M, f = 0.045;
  const wood = memo('khuon', () => new MeshStandardMaterial({ color: '#f1ede5', roughness: 0.5 })), dark = memo('nhom', () => new MeshStandardMaterial({ color: '#3a3a3c', roughness: 0.4, metalness: 0.5 }));
  const bar = (G, x, y, z, a, b, c, m) => { const q = new Mesh(new BoxGeometry(a, b, c), m); q.position.set(x + a / 2, y + b / 2, z); q.castShadow = true; G.add(q); return q; };
  const frame = (G, x, y, a, b, t, z, m) => { bar(G, x, y, z, t, b, t, m); bar(G, x + a - t, y, z, t, b, t, m); bar(G, x, y + b - t, z, a, t, t, m); bar(G, x, y, z, a, t, t, m); };
  if (o.kind === 'trong') return g;
  if (o.kind === 'di') {
    bar(g, 0, 0, 0, f, h, 0.12, wood); bar(g, w - f, 0, 0, f, h, 0.12, wood); bar(g, 0, h - f, 0, w, f, 0.12, wood);
    const leaf = new Group(), lw = w - 2 * f;
    const left = !o.flip; leaf.position.set(left ? f : w - f, 0, o.out ? -0.03 : 0.03);
    bar(leaf, left ? 0 : -lw, 0.006, 0, lw, h - f - 0.008, 0.04, mats.finish('soi', 'matte'));
    const hx = left ? lw - 0.09 : -lw + 0.04;
    for (const z of [0.045, -0.045]) bar(leaf, hx, 1, z, 0.05, 0.16, 0.03, dark);
    leaf.userData.leaf = (left ? -1 : 1) * (o.out ? -1 : 1);
    g.add(leaf);
    return g;
  }
  const n = o.kind === 'lua' ? Math.max(2, Math.round(o.w / 1100)) : Math.max(1, Math.round(o.w / 750)), t = o.kind === 'lua' ? 0.05 : 0.04;
  frame(g, 0, 0, w, h, t, 0, dark);
  const p = w / n;
  for (let i = 0; i < n; i++) {
    const z = o.kind === 'lua' && i % 2 ? 0.025 : -0.012;
    frame(g, i * p, 0, p, h, t, z, dark);
    const q = new Mesh(new BoxGeometry(p - t, h - t, 0.008), memo('kinhcua', () => new MeshPhysicalMaterial({ color: '#d5e9f2', emissive: '#bcdcee', emissiveIntensity: 0.35, transparent: true, opacity: 0.42, roughness: 0.04, depthWrite: false })));
    q.position.set(i * p + p / 2, h / 2, z); g.add(q);
  }
  return g;
}

/** Lùi máy vừa đủ để mọi điểm nằm trong khung hình. */
function frame(cam, c, dir, pts, fill) {
  const th = Math.tan(rad(cam.fov) / 2) * fill; let lo = 0.02, hi = 90;
  for (let i = 0; i < 26; i++) {
    const k = (lo + hi) / 2; cam.position.copy(c).addScaledVector(dir, k); cam.lookAt(c); cam.updateMatrixWorld();
    if (pts.every(p => { const q = p.clone().applyMatrix4(cam.matrixWorldInverse), t = -q.z * th; return q.z < -0.05 && Math.abs(q.y) < t && Math.abs(q.x) < t * cam.aspect; })) hi = k; else lo = k;
  }
  cam.position.copy(c).addScaledVector(dir, hi); cam.lookAt(c);
}
// ------------------------------------------------------------- Khung nhìn
const HANDLES = { l: '#c4622d', r: '#c4622d', f: '#c4622d', t: '#c4622d' };
export class View3D {
  constructor(el, st) {
    this.el = el; this.st = st; this.items = new Map(); this.rooms = new Map(); this.open = false; this.walk = null;
    const r = this.r = new WebGLRenderer({ canvas: el, antialias: true, preserveDrawingBuffer: false, powerPreference: 'high-performance' });
    r.toneMapping = NeutralToneMapping; r.toneMappingExposure = 0.9; r.shadowMap.enabled = true; r.shadowMap.type = PCFShadowMap;
    this.scene = new Scene(); this.scene.background = new Color('#dcd7ce');
    const pm = new PMREMGenerator(r); this.scene.environment = pm.fromScene(new RoomEnvironment(), 0.04).texture; this.scene.environmentIntensity = 0.5;
    this.sky = new HemisphereLight('#ffffff', '#cfc8bd', 0.9); this.scene.add(this.sky);
    const s = this.sun = new DirectionalLight('#fff9f0', 1.55); s.castShadow = true; s.shadow.mapSize.set(2048, 2048); s.shadow.bias = -0.0004; s.shadow.normalBias = 0.03; s.shadow.radius = 5;
    this.scene.add(s, s.target);
    this.cam = new PerspectiveCamera(42, 1, 0.05, 200); this.cam.position.set(6, 9, 10);
    this.ctl = new OrbitControls(this.cam, el); this.ctl.maxPolarAngle = Math.PI / 2 - 0.02; this.ctl.minDistance = 0.6; this.ctl.maxDistance = 60; this.ctl.zoomToCursor = true;
    this.ctl.addEventListener('change', () => this.draw());
    this.marks = new Group(); this.scene.add(this.marks);
    this.ray = new Raycaster(); this.ptr();
    new ResizeObserver(() => this.size()).observe(el.parentElement);
  }
  size() {
    const b = this.el.parentElement.getBoundingClientRect();
    if (b.width < 2 || b.height < 2) return;
    this.r.setPixelRatio(Math.min(devicePixelRatio, 2)); this.r.setSize(b.width, b.height, false);
    this.cam.aspect = b.width / b.height; this.cam.updateProjectionMatrix(); this.draw();
  }
  draw() { if (!this.wait) { this.wait = true; requestAnimationFrame(() => { this.wait = false; this.paint(); }); } }
  paint() {
    if (!this.el.offsetParent) return;
    // Ẩn tường và trần nằm giữa người xem và căn phòng.
    const c = this.cam.position, seen = new Set();
    const v = new Vector3();
    for (const { parts } of this.rooms.values()) for (const w of parts) {
      const on = !!this.walk || v.copy(c).sub(w.a).dot(w.n) > 0;
      w.grp.visible = on; w.stub.visible = !on; w.cut.visible = !this.walk;
      if (on) { w.doors.forEach(d => seen.add(d.userData.opening)); (w.see || []).forEach(id => seen.add(id)); }
    }
    for (const { parts } of this.rooms.values()) for (const w of parts) for (const d of w.doors) d.visible = seen.has(d.userData.opening);
    const s = Math.max(0.03, c.distanceTo(this.ctl.target) * 0.011);
    this.marks.children.forEach(m => { if (m.userData.side) m.scale.setScalar(s); });
    this.r.render(this.scene, this.cam);
    this.st.onFrame?.();
  }
  /** Đồng bộ cảnh với dữ liệu; chỉ dựng lại những gì đã đổi. */
  sync() {
    const { d, mats } = this.st, sig = JSON.stringify(d.rooms.map(r => [r.pts, r.openings, r.thick]));
    const live = new Set();
    for (const r of d.rooms) {
      live.add(r.id);
      const key = sig + r.id + r.h + r.floor + r.wall, old = this.rooms.get(r.id);
      if (old?.key === key) continue;
      if (old) { this.scene.remove(old.root); dispose(old.root); }
      const b = buildRoom(d.rooms, r, mats); b.key = key; this.rooms.set(r.id, b); this.scene.add(b.root); this.light = true;
      this.leaves(b.root);
    }
    for (const [id, b] of this.rooms) if (!live.has(id)) { this.scene.remove(b.root); dispose(b.root); this.rooms.delete(id); this.light = true; }
    const alive = new Set();
    for (const o of d.objects) {
      alive.add(o.id);
      const { prims, key, from } = this.st.shape(o);
      let it = this.items.get(o.id);
      if (prims) {
        const k = key + o.color + '|' + o.color2 + '|' + from.join();
        if (it?.key !== k) {
          if (it) { this.scene.remove(it.g); dispose(it.g); }
          const g = build(prims, { ...o, w: from[0], d: from[1], h: from[2] }, mats, this.st.gloss(o));
          g.userData.id = o.id; it = { g, key: k }; this.items.set(o.id, it); this.scene.add(g); swing(g, this.open);
        }
        it.g.scale.set(o.w / from[0], o.h / from[2], depth(o) / Math.max(from[1], 8));
      }
      if (it) { it.g.position.set(o.x * M, o.z * M, o.y * M); it.g.rotation.y = -rad(o.rot); }
    }
    for (const [id, it] of this.items) if (!alive.has(id)) { this.scene.remove(it.g); dispose(it.g); this.items.delete(id); }
    if (this.light) { this.light = false; this.aim(); }
    this.mark(); this.draw();
  }
  leaves(root) { root.traverse(g => { if (g.userData.leaf) g.rotation.y = this.open ? g.userData.leaf * 1.45 : 0; }); }
  setOpen(v) { this.open = v; for (const it of this.items.values()) swing(it.g, v); for (const b of this.rooms.values()) this.leaves(b.root); this.draw(); }
  box() { const p = this.st.d.rooms.flatMap(r => r.pts).concat(this.st.d.objects.map(o => [o.x, o.y])); return p.length ? bounds(p) : [0, 0, 5000, 4000]; }
  aim() {
    const b = this.box(), cx = (b[0] + b[2]) / 2 * M, cz = (b[1] + b[3]) / 2 * M, R = Math.max(2, Math.hypot(b[2] - b[0], b[3] - b[1]) / 2 * M) + 1;
    const s = this.sun; s.position.set(cx - R * 0.55, R * 2.1 + 3, cz + R * 0.75); s.target.position.set(cx, 0, cz);
    Object.assign(s.shadow.camera, { left: -R, right: R, top: R, bottom: -R, near: 0.5, far: R * 5 + 10 }); s.shadow.camera.updateProjectionMatrix();
  }
  /** Nhìn toàn cảnh, hoặc vào một vùng. */
  fit(b = this.box(), dir = [-0.35, 1.05, 0.9]) {
    this.stopWalk();
    const c = new Vector3((b[0] + b[2]) / 2 * M, 0.9, (b[1] + b[3]) / 2 * M), n = new Vector3(...dir).normalize(), ends = [];
    for (const x of [b[0], b[2]]) for (const z of [b[1], b[3]]) for (const y of [0, 2.7]) ends.push(new Vector3(x * M, y, z * M));
    frame(this.cam, c, n, ends, 0.93); this.ctl.target.copy(c); this.ctl.update(); this.draw();
  }
  faceObject(o) {
    this.stopWalk();
    const f = [-Math.sin(rad(o.rot)), Math.cos(rad(o.rot))], c = new Vector3(o.x * M, (o.z + o.h / 2) * M, o.y * M), k = Math.max(o.w, o.h, 900) * M * 1.75;
    this.ctl.target.copy(c); this.cam.position.set(c.x + f[0] * k - f[1] * k * 0.35, Math.max(c.y + 0.35, 1.5), c.z + f[1] * k + f[0] * k * 0.35); this.ctl.update(); this.draw();
  }
  // Đi trong phòng: kéo để nhìn quanh, lăn chuột hoặc phím mũi tên để bước.
  startWalk(room) {
    const p = room ? labelPoint(room) : [2000, 2000], b = room ? bounds(room.pts) : [0, 0, 4000, 4000];
    this.saved = [this.cam.position.clone(), this.ctl.target.clone()];
    const wide = b[2] - b[0] > b[3] - b[1], inset = 500;
    const at = room && roomAt({ rooms: [room] }, wide ? b[2] - inset : p[0], wide ? p[1] : b[3] - inset) ? (wide ? [b[2] - inset, p[1]] : [p[0], b[3] - inset]) : p;
    this.walk = { yaw: wide ? Math.PI / 2 : 0, pitch: -0.12 }; this.ctl.enabled = false; this.cam.fov = 68; this.sky.intensity = 1.5; this.cam.position.set(at[0] * M, 1.55, at[1] * M); this.look();
  }
  stopWalk() { if (!this.walk) return; this.walk = null; this.sky.intensity = 0.9; this.ctl.enabled = true; this.cam.fov = 42; this.cam.updateProjectionMatrix(); this.cam.position.copy(this.saved[0]); this.ctl.target.copy(this.saved[1]); this.ctl.update(); this.st.onWalk?.(); this.draw(); }
  look() { this.cam.rotation.set(this.walk.pitch, this.walk.yaw, 0, 'YXZ'); this.cam.updateProjectionMatrix(); this.draw(); }
  step(f, s) { const y = this.walk.yaw; this.cam.position.x += -Math.sin(y) * f + Math.cos(y) * s; this.cam.position.z += -Math.cos(y) * f - Math.sin(y) * s; this.draw(); }

  mark() {
    for (const m of [...this.marks.children]) { this.marks.remove(m); m.geometry.dispose(); }
    const o = this.st.picked();
    for (const w of this.st.badIds()) { const q = this.st.d.objects.find(x => x.id === w); if (q && q !== o) this.outline(q, '#d0402b'); }
    if (!o) return;
    this.outline(o, '#c4622d');
    if (this.st.sizable(o)) for (const side of ['l', 'r', 'f', 't']) {
      const m = new Mesh(new SphereGeometry(1, 16, 12), new MeshBasicMaterial({ color: HANDLES[side], depthTest: false, transparent: true })); m.renderOrder = 9; m.userData.side = side;
      m.position.copy(this.handleAt(o, side)); this.marks.add(m);
    }
  }
  handleAt(o, side) {
    const c = Math.cos(rad(o.rot)), s = Math.sin(rad(o.rot)), lx = side === 'l' ? -o.w / 2 : side === 'r' ? o.w / 2 : 0, lz = side === 'f' ? depth(o) / 2 : 0;
    return new Vector3((o.x + lx * c - lz * s) * M, (side === 't' ? top(o) : o.z + o.h / 2) * M, (o.y + lx * s + lz * c) * M);
  }
  outline(o, color) {
    const g = new BoxGeometry(o.w * M + 0.012, (top(o) - o.z) * M + 0.012, depth(o) * M + 0.012), e = new EdgesGeometry(g); g.dispose();
    const l = new LineSegments(e, new LineBasicMaterial({ color, depthTest: false, transparent: true })); l.renderOrder = 8;
    l.position.set(o.x * M, (o.z + top(o)) / 2 * M, o.y * M); l.rotation.y = -rad(o.rot); this.marks.add(l);
  }
  aimRay(e) { const b = this.el.getBoundingClientRect(); this.ray.setFromCamera(new Vector2((e.clientX - b.left) / b.width * 2 - 1, 1 - (e.clientY - b.top) / b.height * 2), this.cam); return this.ray; }
  /** Điểm trên mặt phẳng ngang cao `y` mét. */
  floor(e, y = 0) { const p = new Vector3(); return this.aimRay(e).ray.intersectPlane(new Plane(new Vector3(0, 1, 0), -y), p) ? [p.x / M, p.z / M, p] : null; }
  hit(e) {
    this.aimRay(e);
    const h = this.ray.intersectObjects(this.marks.children.filter(m => m.userData.side), false)[0];
    if (h) return { side: h.object.userData.side };
    const list = [...this.items.values()].map(i => i.g), walls3 = [...this.rooms.values()].flatMap(r => r.root.children.filter(c => c.visible && !c.userData.ceiling));
    for (const x of this.ray.intersectObjects([...list, ...walls3], true)) {
      let g = x.object;
      let vis = true; for (let q = g; q; q = q.parent) if (!q.visible) vis = false;
      if (!vis) continue;
      while (g && g.userData.id === undefined && g.userData.opening === undefined && !g.userData.wall && g.userData.room === undefined) g = g.parent;
      if (!g) continue;
      const u = g.userData;
      return { id: u.id, opening: u.opening, wall: u.wall, room: u.room, p: x.point };
    }
    return {};
  }
  ptr() {
    const el = this.el; let act = null;
    el.addEventListener('pointerdown', e => {
      if (e.button || this.st.busy?.()) return;
      const h = this.hit(e), o = this.st.picked();
      act = { x: e.clientX, y: e.clientY, h, moved: false };
      if (this.walk) { act.look = { ...this.walk }; }
      else if (h.side && o) { act.kind = 'size'; act.side = h.side; act.o = o; }
      else if (o && h.id === o.id) { act.kind = 'move'; act.o = o; const q = this.floor(e, h.p.y); act.y = h.p.y; act.off = q ? [o.x - q[0], o.y - q[1]] : [0, 0]; }
      if (act.kind) { this.ctl.enabled = false; e.stopImmediatePropagation(); }
      el.setPointerCapture(e.pointerId);
    }, true);
    el.addEventListener('pointermove', e => {
      if (!act) { if (e.pointerType === 'mouse' && !this.walk) { const h = this.hit(e), o = this.st.picked(); el.style.cursor = h.side ? 'grab' : o && h.id === o.id ? 'move' : h.id || h.opening ? 'pointer' : ''; } return; }
      if (!act.moved && Math.hypot(e.clientX - act.x, e.clientY - act.y) < 5) return;
      act.moved = true;
      if (act.look) { this.walk.yaw = act.look.yaw + (e.clientX - act.x) * 0.0042; this.walk.pitch = Math.max(-1.2, Math.min(1.2, act.look.pitch + (e.clientY - act.y) * 0.0036)); this.look(); }
      else if (act.kind === 'move') { const q = this.floor(e, act.y); if (q) this.st.move(act.o, q[0] + act.off[0], q[1] + act.off[1], e); }
      else if (act.kind === 'size') {
        const o = act.o, axis = act.side === 't' ? new Vector3(0, 1, 0) : (([x, z]) => new Vector3(x, 0, z))(act.side === 'f' ? [-Math.sin(rad(o.rot)), Math.cos(rad(o.rot))] : [Math.cos(rad(o.rot)) * (act.side === 'r' ? 1 : -1), Math.sin(rad(o.rot)) * (act.side === 'r' ? 1 : -1)]);
        const from = this.handleAt(o, act.side), ray = this.aimRay(e).ray, w0 = from.clone().sub(ray.origin), b = axis.dot(ray.direction), den = 1 - b * b;
        if (den < 0.02) return;
        const t = (b * ray.direction.dot(w0) - axis.dot(w0)) / den;
        this.st.stretch(o, act.side, (act.side === 't' ? o.h : act.side === 'f' ? o.d : o.w) + t / M, e);
      }
    });
    const end = e => {
      if (!act) return;
      const a = act; act = null; if (!this.walk) this.ctl.enabled = true;
      if (a.kind && a.moved) this.st.commit();
      else if (!a.moved && e.type === 'pointerup') this.st.pick(a.h.id ? { type: 'object', id: a.h.id } : a.h.opening ? { type: 'opening', id: a.h.opening } : a.h.wall ? { type: 'wall', id: a.h.wall[0], wall: a.h.wall[1] } : a.h.room ? { type: 'room', id: a.h.room } : null);
    };
    el.addEventListener('pointerup', end); el.addEventListener('pointercancel', end);
    el.addEventListener('wheel', e => { if (this.walk) { e.preventDefault(); this.step(-Math.sign(e.deltaY) * 0.25, 0); } }, { passive: false });
  }
  screen(v) { const p = v.clone().project(this.cam), b = this.el.getBoundingClientRect(); return [(p.x + 1) / 2 * b.width, (1 - p.y) / 2 * b.height, p.z < 1]; }
  /** Chụp ảnh sạch (không khung chọn) ở độ phân giải cao. */
  shot(w = 1920, h = 1200) {
    const [ow, oh] = [this.el.width, this.el.height], ratio = this.r.getPixelRatio();
    this.marks.visible = false; this.r.setPixelRatio(1); this.r.setSize(w, h, false); this.cam.aspect = w / h; this.cam.updateProjectionMatrix(); this.wait = false;
    const show = this.el.offsetParent; if (show) this.paint(); else this.r.render(this.scene, this.cam);
    const url = this.el.toDataURL('image/png');
    this.marks.visible = true; this.r.setPixelRatio(ratio); this.r.setSize(ow / ratio, oh / ratio, false); this.cam.aspect = ow / oh; this.cam.updateProjectionMatrix(); this.size();
    return url;
  }
}

/** Ảnh nhỏ cho thư viện, dùng chung một bộ dựng hình. */
export class Thumbs {
  constructor(mats) {
    this.mats = mats; this.r = new WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true }); this.r.setSize(176, 132, false); this.r.toneMapping = NeutralToneMapping; this.r.toneMappingExposure = 0.86;
    this.scene = new Scene(); const pm = new PMREMGenerator(this.r); this.scene.environment = pm.fromScene(new RoomEnvironment(), 0.04).texture; this.scene.environmentIntensity = 0.7;
    const s = new DirectionalLight('#fff9f0', 1.5); s.position.set(-2, 4, 3); this.scene.add(s, new HemisphereLight('#ffffff', '#c9b9a0', 0.9));
    this.cam = new PerspectiveCamera(26, 4 / 3, 0.01, 100);
  }
  make(prims, o) {
    const g = build(prims, o, this.mats, false); this.scene.add(g);
    const w = o.w * M, h = top({ ...o, z: 0 }) * M, d = depth(o) * M, c = new Vector3(0, h / 2, 0), pts = [];
    for (const x of [-w / 2, w / 2]) for (const y of [0, h]) for (const z of [-d / 2, d / 2]) pts.push(new Vector3(x, y, z));
    frame(this.cam, c, new Vector3(-0.55, 0.42, 1).normalize(), pts, 0.94);
    this.r.render(this.scene, this.cam); const url = this.r.domElement.toDataURL('image/png');
    this.scene.remove(g); dispose(g); return url;
  }
  free() { this.r.dispose(); this.r.forceContextLoss(); }
}

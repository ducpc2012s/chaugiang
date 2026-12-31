// Cảnh 3D: dựng phòng và các khối do lõi Rust trả về, chọn / kéo / kéo giãn vật.
import {
  Scene, PerspectiveCamera, WebGLRenderer, Group, Mesh, Color, Vector2, Vector3, Plane, Raycaster, BufferGeometry, Float32BufferAttribute,
  CylinderGeometry, SphereGeometry, ShapeGeometry, Shape, BoxGeometry, EdgesGeometry, LineSegments, LineBasicMaterial, MeshStandardMaterial, MeshPhysicalMaterial, MeshBasicMaterial,
  CanvasTexture, PMREMGenerator, DirectionalLight, HemisphereLight, SRGBColorSpace, NeutralToneMapping, PCFShadowMap, RepeatWrapping, DoubleSide,
  OrbitControls, RoomEnvironment, RoundedBoxGeometry, mergeGeometries,
} from './three.js';
import { relief } from './panel.js';
import { texture, props, pbrProfile, needsPbrTex, tileSize, buildPbrMaps } from './texture.js';
import { walls, segs, poly, arcInfo, outer, holes, niches, bounds, rad, depth, top, labelPoint, roomAt, roomFor, sunken, freePoly, level, parent, holds, edgeDist, inPoly, blocks, inset, tray, arm, pieces, toPlan } from './geom.js';
import { lensToFov } from './camera_director.js';

const M = 0.001;
const MIRRORED_REPEAT = 1002; // Three.js r188 MirroredRepeatWrapping (native gl.MIRRORED_REPEAT)
const MAX_TEX_MATS = 64;
const SAFE_WHITE = ['ac-101sh', 'Trắng', '#f5f4f0', '', 'Màu trơn', 'melamine', 'matte', '', 0];
const SAFE_FLOOR = ['go-sang', 'Sàn gỗ', '#c9a97c', 'g'];
const HEX_RE = /^#[0-9a-f]{6}$/i;
const TEX_HASH_RE = /^[0-9a-f]{16}$/;
const safeHex = (h, fb = '#f5f4f0') => {
  if (typeof h !== 'string') return fb;
  const t = h.trim();
  if (HEX_RE.test(t)) return t;
  if (/^#[0-9a-f]{3}$/i.test(t)) return `#${t[1]}${t[1]}${t[2]}${t[2]}${t[3]}${t[3]}`;
  return fb;
};
const hasOwn = (o, k) => typeof k === 'string' && Object.prototype.hasOwnProperty.call(o, k);
let nextMatGen = 1;
const BUILTIN_LEGACY_ALIASES = {
  'anh-dao': 'ac-mel-ms-605-rm',
  'be': 'ac-mel-ms-220-1-mm',
  'be-tong': 'ac-mel-ms-lux458-mtl',
  'be-tong-dam': 'ac-mel-ms-lux430-mtl',
  'cam-xe': 'bt-mel-bt-37',
  'co-vit': 'gml-mel-ml-219',
  'da-marquina': 'ac-lam-lf-7403-hg',
  'da-trang': 'mp-mel-0136',
  'da-travertine': 'ac-lam-lk-pf4421-d',
  'da-xam': 'bt-mel-bt-60',
  'dat-nung': 'ac-mel-ms-lq243',
  'den': 'ac-mel-ms-230-sc05',
  'den-xuoc': 'ac-lam-ll-2502',
  'do-dun': 'gml-mel-ml-027',
  'dong-xuoc': 'ac-lam-lf-d2807',
  'go-do': 'bt-mel-bt-07',
  'hong-dat': 'ac-mel-ms-222-zn',
  'hong-phan': 'gml-mel-ml-226',
  'huong': 'mp-mel-0303',
  'kem': 'ac-mel-ms-245-ap',
  'mun': 'mp-mel-0338',
  'nau-dat': 'ac-mel-ms-lux234-prl',
  'nhom-xuoc': 'ac-lam-lf-dh191-srm',
  'oc-cho': 'ac-440rl',
  'oc-cho-dam': 'ac-mel-ms-432-pl',
  'soi': 'ac-388ev',
  'soi-khoi': 'ac-mel-ms-467-sc04',
  'soi-trang': 'mp-mel-0320',
  'soi-xam': 'ac-mel-ms-465-sc04',
  'tan-bi': 'mp-mel-mh202',
  'teak': 'bt-mel-bt-31',
  'terrazzo': 'ac-lam-lf-8812-ck',
  'thong': 'mp-mel-p1334-stp2-egger',
  'tram': 'ac-mel-ms-4601-t',
  'trang': 'ac-101sh',
  'trang-am': 'ac-mel-ms-9205-s',
  'vai-lanh': 'mp-mel-pf425-stp3-egger',
  'vai-xam': 'ac-mel-ms-9326-fr',
  'vang-mu': 'ac-mel-ms-lq285',
  'xam-dam': 'ac-mel-ms-lq240',
  'xam-kem': 'ac-mel-ms-269-sh',
  'xam-nhat': 'ac-mel-ms-258-sh',
  'xanh-bac': 'gml-mel-ml-217',
  'xanh-khoi': 'ac-mel-ms-214-zn',
  'xanh-la': 'mp-mel-0029-lu',
  'xanh-reu': 'ac-mel-ms-216-zn',
  'xanh-than': 'bt-mel-sc-028m',
};
let seed = 7;
const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; };

// Three.js r188 ignores material.envMapIntensity when material.envMap === null (uses scene.environmentIntensity).
// Scale scene.environmentIntensity per draw via onBeforeRender and restore via obj.onAfterRender so per-material
// envMapIntensity works identically across both View3D (0.5) and Thumbs (0.7) without cross-context envMap refs.
function restoreSceneEnv(_r, scene) {
  if (scene?.userData?._savedEnv !== undefined) {
    scene.environmentIntensity = scene.userData._savedEnv;
    scene.userData._savedEnv = undefined;
  }
}
function scaleSceneEnv(_r, scene, _c, _g, obj) {
  if (!scene || !scene.environment || this.envMap) return;
  if (scene.userData._savedEnv === undefined) scene.userData._savedEnv = scene.environmentIntensity;
  scene.environmentIntensity = scene.userData._savedEnv * this.envMapIntensity;
  if (obj && !obj._envAfterHooked) {
    const prev = obj.onAfterRender;
    obj.onAfterRender = function (r, s, c, g, mat, grp) {
      restoreSceneEnv(r, s);
      if (prev) prev.call(this, r, s, c, g, mat, grp);
    };
    obj._envAfterHooked = true;
  }
}
function attachEnvScale(m, envIntensity) {
  m.envMapIntensity = envIntensity;
  m._envHook = scaleSceneEnv;
  m.onBeforeRender = scaleSceneEnv;
  return m;
}
function syncClone(q, m) {
  q.color.copy(m.color);
  q.map = m.map;
  q.bumpMap = m.bumpMap;
  q.bumpScale = m.bumpScale;
  q.roughnessMap = m.roughnessMap;
  q.roughness = m.roughness;
  q.metalnessMap = m.metalnessMap;
  q.metalness = m.metalness;
  q.envMapIntensity = m.envMapIntensity;
  if ('clearcoat' in m && 'clearcoat' in q) {
    q.clearcoat = m.clearcoat;
    q.clearcoatRoughness = m.clearcoatRoughness;
  }
  if (m._envHook) {
    q._envHook = m._envHook;
    q.onBeforeRender = m._envHook;
  }
  q.vertexColors = true;
  q.needsUpdate = true;
}

// ------------------------------------------------------------- Vật liệu
function canvas(w, h, draw) { const c = document.createElement('canvas'); c.width = w; c.height = h; draw(c.getContext('2d'), w, h); return c; }
function shade(hex, k) { const c = new Color(hex); return '#' + (k < 0 ? c.multiplyScalar(1 + k) : c.lerp(new Color('#fff'), k)).getHexString(); }
function makeTex(c, mw, mh, srgb, wrap) {
  const t = new CanvasTexture(c);
  t.colorSpace = srgb ? SRGBColorSpace : '';
  t.wrapS = t.wrapT = wrap;
  t.repeat.set(1 / mw, 1 / mh);
  t.anisotropy = 8;
  return t;
}
function tex(c, mw, mh) { return makeTex(c, mw, mh, true, RepeatWrapping); }
const floorTex = {
  g: (hex, code) => {
    // Mỗi thanh ván lấy một mảnh khác nhau của cùng một tấm vân gỗ.
    const src = texture('go', hex, code), n = 6;
    return tex(canvas(768, 1024, (g, w, h) => {
      const pw = w / n;
      for (let i = 0; i < n; i++) for (let k = -1, off = ((i * 0.37) % 1) * h; k < 2; k++) {
        const y = off + k * h, x0 = ((i * 137 + (k & 1) * 61) % (src.width - 100)), y0 = (i * 211 + (k & 1) * 97) % (src.height - 760); g.drawImage(src, x0, y0, 100, 760, i * pw, y, pw + 0.5, h);
        g.fillStyle = (i * 7 + (k & 1) * 3) % 5 < 2 ? 'rgba(30,15,0,.09)' : (i * 5 + (k & 1)) % 4 < 1 ? 'rgba(255,245,230,.1)' : 'rgba(0,0,0,0)'; g.fillRect(i * pw, y, pw, h); g.fillStyle = 'rgba(40,25,10,.4)'; g.fillRect(i * pw, y, pw, 1.6);
      }
      g.fillStyle = 'rgba(40,25,10,.32)'; for (let i = 0; i < n; i++) g.fillRect(i * pw, 0, 1.4, h);
    }), 1.14, 1.6);
  },
  o: hex => tex(canvas(512, 512, (g, w) => {
    g.fillStyle = hex; g.fillRect(0, 0, w, w);
    for (let i = 0; i < 260; i++) { g.globalAlpha = 0.05; g.fillStyle = rnd() < 0.5 ? '#fff' : '#8a8378'; g.beginPath(); g.ellipse(rnd() * w, rnd() * w, 8 + rnd() * 50, 4 + rnd() * 16, rnd() * 3, 0, 7); g.fill(); }
    g.globalAlpha = 1; g.strokeStyle = 'rgba(90,82,72,.5)'; g.lineWidth = 3; g.strokeRect(0, 0, w, w);
  }), 0.8, 0.8),
  '': hex => tex(canvas(64, 64, (g, w) => { g.fillStyle = hex; g.fillRect(0, 0, w, w); }), 1, 1),
};
export const FIXED = {
  taynam: { color: '#3b3733', metalness: 0.75, roughness: 0.35 }, inox: { color: '#c9ccce', metalness: 0.95, roughness: 0.24 }, inoxtoi: { color: '#7d8184', metalness: 0.8, roughness: 0.4 },
  inoxxam: { color: '#5c6066', metalness: 0.85, roughness: 0.28 }, vang: { color: '#c9a66b', metalness: 0.9, roughness: 0.25 }, denmo: { color: '#1f2023', metalness: 0.45, roughness: 0.42 },
  nem: { color: '#f4f1ea', roughness: 0.95 }, goi: { color: '#ffffff', roughness: 0.95 }, goi2: { color: '#8c6a4f', roughness: 0.95 }, da: { color: '#ece9e4', roughness: 0.16, metalness: 0.02 },
  go: { color: '#6a4a33', roughness: 0.55 }, den: { color: '#242425', roughness: 0.5 }, trang: { color: '#f5f4f1', roughness: 0.5 }, xamtoi: { color: '#4c4e51', roughness: 0.5, metalness: 0.3 },
  su: { color: '#fafaf8', roughness: 0.12 }, suto: { color: '#e3e2dd', roughness: 0.18 }, kinhden: { color: '#0e0f11', roughness: 0.08, metalness: 0.2 }, vachbep: { color: '#b9babb', roughness: 0.4 },
  may: { color: '#d9bd8b', roughness: 0.8 }, chai: { color: '#1f3a2b', roughness: 0.08, metalness: 0.1 },
  man: { color: '#11151c', roughness: 0.18, emissive: '#1b2a3c', emissiveIntensity: 0.55 }, guong: { color: '#dfe7ea', roughness: 0.03, metalness: 1 },
  la: { color: '#4d7442', roughness: 0.8 }, la2: { color: '#6b9152', roughness: 0.8 }, dat: { color: '#3f3227', roughness: 1 }, than: { color: '#6d5a3f', roughness: 0.9 },
  densang: { color: '#fff4dc', emissive: '#ffe2ad', emissiveIntensity: 1.5 }, ledam: { color: '#fff0cc', emissive: '#ffd889', emissiveIntensity: 1.35 },
  chaoden: { color: '#f2e6cf', emissive: '#f0cf98', emissiveIntensity: 0.35, roughness: 0.9, side: DoubleSide },
  nuoc: { color: '#bfe0e6', roughness: 0.05 }, vairem: { color: '#e4dac8', roughness: 1 }, tuong: { color: '#e9e5dd', roughness: 0.95 },
};
const cache = new Map();
const memo = (k, f) => { if (!cache.has(k)) cache.set(k, f()); return cache.get(k); };
const glass = () => memo('kinh', () => new MeshPhysicalMaterial({ color: '#cfe3e4', roughness: 0.05, transparent: true, opacity: 0.28, depthWrite: false, side: DoubleSide }));
const FABRIC = /sofa|ghe|don|tham|goi/;
export class Materials {
  constructor(finishes = [], floors = [], opts = {}) {
    this._gen = nextMatGen++;
    this._disposed = false;
    this.f = new Map();
    for (const item of finishes || []) {
      if (Array.isArray(item) && typeof item[0] === 'string' && item[0]) this.f.set(item[0], item);
    }
    this.fl = new Map();
    for (const item of floors || []) {
      if (Array.isArray(item) && typeof item[0] === 'string' && item[0]) this.fl.set(item[0], item);
    }
    this._first = this.f.values().next().value || SAFE_WHITE;
    this._firstFloor = this.fl.values().next().value || SAFE_FLOOR;

    // Prototype-safe alias Map: honor explicit opts.aliases (even empty {}), fall back to 47 built-in aliases only when omitted.
    const hasAliasesOpt = !!(opts && Object.prototype.hasOwnProperty.call(opts, 'aliases') && opts.aliases !== undefined);
    const rawAliases = hasAliasesOpt ? opts.aliases : BUILTIN_LEGACY_ALIASES;
    this.aliases = new Map();
    if (rawAliases instanceof Map) {
      for (const [k, v] of rawAliases) if (typeof k === 'string' && typeof v === 'string') this.aliases.set(k, v);
    } else if (rawAliases && typeof rawAliases === 'object') {
      for (const [k, v] of Object.entries(rawAliases)) if (typeof v === 'string') this.aliases.set(k, v);
    }

    const optStr = v => (typeof v === 'string' ? v.trim() : '');
    this.defaultWhite = optStr(opts?.defaultWhite)
      || (this.f.has('ac-101sh') ? 'ac-101sh' : this.f.has('trang') ? 'trang' : this._first[0]);
    this.defaultWood = optStr(opts?.defaultWood)
      || optStr(opts?.defaultColor)
      || (this.f.has('ac-388ev') ? 'ac-388ev' : this.f.has('soi') ? 'soi' : this.defaultWhite);

    this._onUpdate = typeof opts?.onUpdate === 'function' ? opts.onUpdate : null;
    this._views = new Set();
    this._solidCache = new Map();
    this._texCache = new Map();
    this._imgCache = new Map();
    this._imgInflight = new Map();
    this._imgInflightPreload = new Set();
    this._preloadPins = new Map();
    this._preloaded = new Set();
    this._pending = new Set();
    this._minImgCap = MAX_TEX_MATS;
  }
  addListener(fn) { if (typeof fn === 'function' && !this._disposed) this._views.add(fn); }
  removeListener(fn) { this._views.delete(fn); }
  _notify() {
    if (this._disposed) return;
    this._onUpdate?.();
    for (const fn of this._views) fn();
  }
  resolve(code) {
    const k = typeof code === 'string' ? code.trim() : '';
    if (k) {
      const exact = this.f.get(k);
      if (exact) return exact;
      const mapped = this.aliases.get(k);
      if (mapped) {
        const hit = this.f.get(mapped);
        if (hit) return hit;
      }
    }
    const dw = this.defaultWhite;
    if (dw) {
      const hit = this.f.get(dw);
      if (hit) return hit;
      const dwMapped = this.aliases.get(dw);
      if (dwMapped) {
        const mhit = this.f.get(dwMapped);
        if (mhit) return mhit;
      }
    }
    return this.f.get('ac-101sh') || this.f.get('trang') || this._first || SAFE_WHITE;
  }
  resolveId(code) { return this.resolve(code)[0]; }
  _createBaseMat(hex, prof) {
    const base = { color: safeHex(hex), roughness: prof.roughness, metalness: prof.metalness };
    const m = prof.physical
      ? new MeshPhysicalMaterial({ ...base, clearcoat: prof.clearcoat, clearcoatRoughness: prof.clearcoatRoughness })
      : new MeshStandardMaterial(base);
    m._disposed = false;
    m._clones = new Set();
    return attachEnvScale(m, prof.envMapIntensity);
  }
  _applyCanvasMaps(m, albedoCanvas, mw, mh, prof, wrap) {
    const colorTex = makeTex(albedoCanvas, mw, mh, true, wrap);
    m.map = colorTex;
    m.color.set('#ffffff');
    if (needsPbrTex(prof)) {
      const pbrCanvas = buildPbrMaps(albedoCanvas, prof);
      if (pbrCanvas) {
        const pbrTex = makeTex(pbrCanvas, mw, mh, false, wrap);
        if (prof.bumpScale > 0) {
          m.bumpMap = pbrTex;
          m.bumpScale = prof.bumpScale;
        }
        if (prof.roughVar > 0) {
          m.roughnessMap = pbrTex;
          m.roughness = 1.0;
        }
        if (prof.metalMap) {
          m.metalnessMap = pbrTex;
          m.metalness = 1.0;
        }
      }
    }
    m.needsUpdate = true;
    if (m._clones) for (const q of m._clones) syncClone(q, m);
  }
  _hasLiveTexHash(texHash) {
    for (const m of this._texCache.values()) {
      if (m._texHash === texHash) return true;
    }
    return false;
  }
  _loadImage(texHash, fromPreload = false) {
    if (this._disposed || !TEX_HASH_RE.test(texHash)) return Promise.resolve(null);
    if (this._imgCache.has(texHash)) {
      const img = this._imgCache.get(texHash);
      this._imgCache.delete(texHash);
      this._imgCache.set(texHash, img);
      if (fromPreload && this._preloadPins.has(texHash)) {
        this._preloaded.add(texHash);
      }
      return Promise.resolve(img);
    }
    if (this._imgInflight.has(texHash)) {
      if (fromPreload) this._imgInflightPreload.add(texHash);
      return this._imgInflight.get(texHash);
    }
    if (fromPreload) this._imgInflightPreload.add(texHash);
    const p = new Promise(resolve => {
      const img = new Image();
      img.decoding = 'async';
      img.onload = () => {
        this._imgInflight.delete(texHash);
        const wasPreload = this._imgInflightPreload.delete(texHash);
        if (this._disposed) {
          resolve(null);
          return;
        }
        const live = this._hasLiveTexHash(texHash);
        if (!wasPreload && !live) {
          resolve(img);
          return;
        }
        const pinned = this._preloadPins.has(texHash);
        this._imgCache.delete(texHash);
        this._imgCache.set(texHash, img);
        if (pinned) this._preloaded.add(texHash);
        this._trimImgCache(pinned || this._preloadPins.size > 0, texHash);
        resolve(img);
      };
      img.onerror = () => {
        this._imgInflight.delete(texHash);
        this._imgInflightPreload.delete(texHash);
        resolve(null);
      };
      img.src = `/static/tex/${texHash}.webp`;
    });
    this._imgInflight.set(texHash, p);
    return p;
  }
  finish(code, kind = 'matte') {
    const f = this.resolve(code);
    const id = f[0] || '';
    const hex = safeHex(f[2]);
    const pat = typeof f[3] === 'string' ? f[3] : '';
    const surf = typeof f[5] === 'string' ? f[5] : '';
    const fin = typeof f[6] === 'string' ? f[6] : '';
    const texHash = typeof f[7] === 'string' && TEX_HASH_RE.test(f[7]) ? f[7] : '';
    const aspect = Number(f[8]) || 0;
    const slot = kind || 'matte';
    const hasProcedural = !texHash && !!props(pat);
    const hasTex = !!(texHash || hasProcedural);
    const key = `${id}|${hex}|${pat}|${surf}|${fin}|${texHash}|${aspect}|${slot}`;

    if (this._disposed) {
      return this._createBaseMat(hex, pbrProfile(surf, fin, pat, slot, hasTex));
    }

    if (!hasTex) {
      if (!this._solidCache.has(key)) {
        const prof = pbrProfile(surf, fin, pat, slot, false);
        this._solidCache.set(key, this._createBaseMat(hex, prof));
      }
      return this._solidCache.get(key);
    }

    if (this._texCache.has(key)) {
      const hit = this._texCache.get(key);
      this._texCache.delete(key);
      this._texCache.set(key, hit);
      if (hit._texHash) {
        this._preloaded.delete(hit._texHash);
        if (this._imgCache.has(hit._texHash)) {
          const img = this._imgCache.get(hit._texHash);
          this._imgCache.delete(hit._texHash);
          this._imgCache.set(hit._texHash, img);
        }
      }
      return hit;
    }

    const prof = pbrProfile(surf, fin, pat, slot, true);
    const m = this._createBaseMat(hex, prof);
    m._texHash = texHash;
    this._texCache.set(key, m);

    if (texHash) {
      const hydrate = img => {
        if (this._disposed || m._disposed) return;
        const w = img ? (img.naturalWidth || img.width || 0) : 0;
        const h = img ? (img.naturalHeight || img.height || 0) : 0;
        if (w > 0 && h > 0) {
          const c = canvas(w, h, g => g.drawImage(img, 0, 0, w, h));
          const [mw, mh] = tileSize(aspect, pat, img);
          this._applyCanvasMaps(m, c, mw, mh, prof, MIRRORED_REPEAT);
        } else {
          const K = props(pat);
          if (K) {
            const c = texture(pat, hex, id);
            this._applyCanvasMaps(m, c, K.size[0], K.size[1], prof, RepeatWrapping);
          }
        }
      };
      if (this._imgCache.has(texHash)) {
        const cached = this._imgCache.get(texHash);
        this._imgCache.delete(texHash);
        this._imgCache.set(texHash, cached);
        this._preloaded.delete(texHash);
        hydrate(cached);
        return m;
      }
      if (!this._disposed) {
        this._preloaded.delete(texHash);
        const p = this._loadImage(texHash, false).then(img => {
          if (this._disposed || m._disposed) return;
          hydrate(img);
          this._notify();
        }).finally(() => this._pending.delete(p));
        this._pending.add(p);
      }
      return m;
    }

    const K = props(pat);
    if (K) {
      const c = texture(pat, hex, id);
      this._applyCanvasMaps(m, c, K.size[0], K.size[1], prof, RepeatWrapping);
    }
    return m;
  }
  async preload(codes) {
    if (this._disposed) return;
    const list = typeof codes === 'string'
      ? [codes]
      : (codes && typeof codes[Symbol.iterator] === 'function' ? [...codes] : []);
    const hashes = new Set();
    for (const code of list) {
      if (typeof code !== 'string' || !code.trim()) continue;
      const f = this.resolve(code);
      const h = typeof f?.[7] === 'string' && TEX_HASH_RE.test(f[7]) ? f[7] : '';
      if (h) hashes.add(h);
    }
    const pinned = hashes.size > 0 && hashes.size <= MAX_TEX_MATS ? [...hashes] : [];
    for (const h of pinned) {
      this._preloadPins.set(h, (this._preloadPins.get(h) || 0) + 1);
    }
    try {
      if (hashes.size) {
        await Promise.allSettled([...hashes].map(h => this._loadImage(h, true)));
      }
      await this.whenReady();
    } finally {
      for (const h of pinned) {
        if (!this._disposed && this._imgCache.has(h)) this._preloaded.add(h);
        const n = (this._preloadPins.get(h) || 0) - 1;
        if (n > 0) this._preloadPins.set(h, n);
        else this._preloadPins.delete(h);
      }
    }
  }
  async whenReady() {
    while (!this._disposed && this._pending.size > 0) {
      await Promise.allSettled([...this._pending]);
    }
  }
  _disposeMat(m) {
    if (!m || m._disposed) return;
    m._disposed = true;
    const texs = new Set([m.map, m.bumpMap, m.roughnessMap, m.metalnessMap]);
    if (m._clones) {
      for (const q of m._clones) {
        q._disposed = true;
        q.map = q.bumpMap = q.roughnessMap = q.metalnessMap = null;
        q.dispose();
      }
      m._clones.clear();
    }
    m._toned = null;
    m.map = m.bumpMap = m.roughnessMap = m.metalnessMap = null;
    for (const t of texs) if (t) t.dispose();
    m.dispose();
  }
  trim(activeScene) {
    if (this._disposed) return;
    if (this._texCache.size > MAX_TEX_MATS) {
      const active = new Set();
      if (activeScene && typeof activeScene.traverse === 'function') {
        activeScene.traverse(obj => {
          const mat = obj?.material;
          if (!mat) return;
          if (Array.isArray(mat)) {
            for (const q of mat) {
              if (!q) continue;
              active.add(q);
              if (q._base) active.add(q._base);
            }
          } else {
            active.add(mat);
            if (mat._base) active.add(mat._base);
          }
        });
      }
      const isUsed = m => active.has(m) || (m._clones && [...m._clones].some(q => active.has(q)));
      for (const [k, m] of [...this._texCache]) {
        if (this._texCache.size <= MAX_TEX_MATS) break;
        if (isUsed(m)) continue;
        this._texCache.delete(k);
        this._disposeMat(m);
      }
    }
    const activeHashes = new Set();
    for (const m of this._texCache.values()) {
      if (m._texHash) activeHashes.add(m._texHash);
    }
    this._minImgCap = Math.max(MAX_TEX_MATS, activeHashes.size);
    this._trimImgCache(this._preloadPins.size > 0);
  }
  _trimImgCache(allowDisplaceLive = false, protectHash = '') {
    const cap = Math.max(MAX_TEX_MATS, this._minImgCap);
    if (this._imgCache.size <= cap) return;
    const liveHashes = new Set();
    const unhydratedHashes = new Set();
    for (const m of this._texCache.values()) {
      if (!m._texHash) continue;
      liveHashes.add(m._texHash);
      if (!m.map) unhydratedHashes.add(m._texHash);
    }
    const evictPass = pred => {
      if (this._imgCache.size <= cap) return;
      for (const h of [...this._imgCache.keys()]) {
        if (this._imgCache.size <= cap) break;
        if (!pred(h)) continue;
        this._imgCache.delete(h);
        this._preloaded.delete(h);
      }
    };
    evictPass(h => !liveHashes.has(h) && !this._preloadPins.has(h) && !this._preloaded.has(h));
    if (!allowDisplaceLive && this._preloaded.size === 0) return;
    evictPass(h => !unhydratedHashes.has(h) && !this._preloadPins.has(h) && !this._preloaded.has(h) && h !== protectHash);
    evictPass(h => !unhydratedHashes.has(h) && !this._preloadPins.has(h) && h !== protectHash);
    evictPass(h => !this._preloadPins.has(h) && h !== protectHash);
    evictPass(h => !this._preloadPins.has(h));
    evictPass(h => h !== protectHash);
  }
  disposeAll() {
    if (this._disposed) return;
    this._disposed = true;
    for (const m of this._texCache.values()) this._disposeMat(m);
    for (const m of this._solidCache.values()) this._disposeMat(m);
    this._texCache.clear();
    this._solidCache.clear();
    this._imgCache.clear();
    this._imgInflight.clear();
    this._imgInflightPreload.clear();
    this._preloadPins.clear();
    this._preloaded.clear();
    this._pending.clear();
    this._minImgCap = MAX_TEX_MATS;
    this._views.clear();
    this._onUpdate = null;
  }
  get(key, o, gloss) {
    if (typeof key === 'string') {
      const at = key.indexOf('@');
      if (at > 0) {
        const base = key.slice(0, at), col = key.slice(at + 1);
        return this.finish(col, base === 'canh' && gloss ? 'gloss' : 'matte');
      }
    }
    if (key === 'canh') return this.finish(o?.color, gloss ? 'gloss' : 'matte');
    if (key === 'thung' || key === 'hau') return this.finish(o?.color2 || this.defaultWhite, 'matte');
    if (key === 'chinh') return this.finish(o?.color, FABRIC.test(o?.kind || '') ? 'fabric' : 'matte');
    if (key === 'kinh') return glass();
    // Mây đan mắt cáo: nan chéo và nan đứng ngang, ô trống nhìn xuyên được.
    if (key === 'may') return memo('may', () => { const t = tex(canvas(128, 128, (g, w) => { g.clearRect(0, 0, w, w); const line = (x0, y0, x1, y1, k, c) => { g.strokeStyle = c; g.lineWidth = k; g.beginPath(); g.moveTo(x0, y0); g.lineTo(x1, y1); g.stroke(); }; for (const [k, c] of [[15, '#a98552'], [11, '#dfc291'], [4, '#ecd6ad']]) { for (const p of [0, 64, 128]) { line(p, 0, p, w, k, c); line(0, p, w, p, k, c); } for (const p of [-128, -64, 0, 64, 128]) { line(p, 0, p + w, w, k * 0.72, c); line(p + w, 0, p, w, k * 0.72, c); } } }), 0.03, 0.03); return new MeshStandardMaterial({ map: t, roughness: 0.8, alphaTest: 0.5, side: DoubleSide }); });
    // Gương thủy trà & kính sọc cường lực: phản xạ đồng ấm kèm sọc đứng tinh tế.
    if (key === 'kinhsoc') return memo('kinhsoc', () => {
      const c = canvas(256, 256, (g, w, h) => {
        g.fillStyle = '#5c4b3f'; g.fillRect(0, 0, w, h);
        for (let x = 0; x < w; x += 12) {
          const gr = g.createLinearGradient(x, 0, x + 12, 0);
          gr.addColorStop(0, '#44372d'); gr.addColorStop(0.45, '#8c745f'); gr.addColorStop(0.75, '#6a5647'); gr.addColorStop(1, '#3e3228');
          g.fillStyle = gr; g.fillRect(x, 0, 12, h);
        }
      });
      const t = tex(c, 0.28, 0.5), b = tex(c, 0.28, 0.5); b.colorSpace = '';
      return new MeshPhysicalMaterial({ map: t, bumpMap: b, bumpScale: 0.008, color: '#bfa68e', metalness: 0.62, roughness: 0.14, clearcoat: 1, clearcoatRoughness: 0.06, side: DoubleSide });
    });
    // Hoa văn CNC cắt xuyên (chữ Vạn / hình học) có lỗ rỗng nhìn xuyên sáng trong 3D.
    if (key === 'cnc') return memo('cnc', () => {
      const c = canvas(256, 256, (g, w) => {
        g.clearRect(0, 0, w, w);
        g.strokeStyle = '#6c4930'; g.lineCap = 'square';
        g.lineWidth = 22; g.strokeRect(11, 11, w - 22, w - 22);
        g.lineWidth = 14;
        g.strokeRect(46, 46, w - 92, w - 92);
        g.beginPath();
        g.moveTo(w / 2, 11); g.lineTo(w / 2, w - 11);
        g.moveTo(11, w / 2); g.lineTo(w - 11, w / 2);
        g.moveTo(46, 86); g.lineTo(86, 86); g.lineTo(86, 46);
        g.moveTo(w - 46, 86); g.lineTo(w - 86, 86); g.lineTo(w - 86, 46);
        g.moveTo(46, w - 86); g.lineTo(86, w - 86); g.lineTo(86, w - 46);
        g.moveTo(w - 46, w - 86); g.lineTo(w - 86, w - 86); g.lineTo(w - 86, w - 46);
        g.stroke();
        g.lineWidth = 10; g.strokeStyle = '#8b6142';
        g.strokeRect(94, 94, w - 188, w - 188);
      });
      const t = tex(c, 0.26, 0.26);
      return new MeshStandardMaterial({ map: t, roughness: 0.58, alphaTest: 0.45, side: DoubleSide });
    });
    // Tranh Trúc Chỉ tròn có đèn LED hắt sáng vàng ấm 3000K + họa tiết hoa sen.
    if (key === 'trucchi') return memo('trucchi', () => {
      const c = canvas(512, 512, (g, w) => {
        const cx = w / 2, cy = w / 2, R = w * 0.49;
        const gr = g.createRadialGradient(cx, cy, 12, cx, cy, R);
        gr.addColorStop(0, '#fff7d6'); gr.addColorStop(0.55, '#f2b84b'); gr.addColorStop(0.88, '#b86c1c'); gr.addColorStop(1, '#5d3414');
        g.fillStyle = gr; g.fillRect(0, 0, w, w);
        g.strokeStyle = 'rgba(122, 58, 12, 0.55)'; g.lineWidth = 4;
        for (const r of [R * 0.92, R * 0.82, R * 0.56]) { g.beginPath(); g.arc(cx, cy, r, 0, Math.PI * 2); g.stroke(); }
        g.save(); g.translate(cx, cy);
        for (let i = 0; i < 12; i++) {
          g.rotate(Math.PI / 6);
          g.beginPath(); g.moveTo(0, -18); g.quadraticCurveTo(36, -95, 0, -172); g.quadraticCurveTo(-36, -95, 0, -18);
          g.fillStyle = 'rgba(255, 244, 198, 0.42)'; g.fill(); g.stroke();
        }
        g.restore();
        g.beginPath(); g.arc(cx, cy, 34, 0, Math.PI * 2); g.fillStyle = '#fff5c8'; g.fill(); g.stroke();
      });
      const t = new CanvasTexture(c); t.colorSpace = SRGBColorSpace;
      return new MeshStandardMaterial({ map: t, emissive: '#ffbe4d', emissiveMap: t, emissiveIntensity: 0.85, roughness: 0.45 });
    });
    if (key === 'kinhmau') return memo('kinhmau', () => new MeshPhysicalMaterial({ color: '#d9e4df', roughness: 0.06, clearcoat: 1 }));
    if (key === 'tranh') return memo('tranh', () => new MeshStandardMaterial({ roughness: 0.9, map: tex(canvas(256, 256, (g, w) => {
      g.fillStyle = '#efe6d6'; g.fillRect(0, 0, w, w);
      for (const [c, x, y, r] of [['#c98d5e', 90, 100, 58], ['#5f7257', 160, 165, 66], ['#2f4256', 195, 80, 34], ['#e2c7a2', 60, 190, 44]]) { g.fillStyle = c; g.beginPath(); g.arc(x, y, r, 0, 7); g.fill(); }
    }), 0.9, 0.6) }));
    const fk = hasOwn(FIXED, key) ? key : '';
    return memo('x:' + fk, () => new MeshStandardMaterial(fk ? FIXED[fk] : { color: '#bbb' }));
  }
  floor(code) {
    const f = this.fl.get(code) || this._firstFloor || SAFE_FLOOR;
    const kind = hasOwn(floorTex, f[3]) ? f[3] : '';
    const fn = floorTex[kind];
    const hex = safeHex(f[2], '#c9a97c');
    return memo(`s:${f[0]}:${hex}:${kind}`, () => new MeshStandardMaterial({ map: fn(hex, f[0]), roughness: kind === 'o' ? 0.3 : 0.55 }));
  }
  paint(hex) { const c = safeHex(hex, '#f2efe9'); return memo('p:' + c, () => new MeshStandardMaterial({ color: c, roughness: 0.96 })); }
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
/** Tấm có biên dạng: mặt trước cao thấp theo phần phay, thủng ở chỗ khoét. Tâm khối ở gốc như các khối khác. */
function carved(p) {
  const [form, [l, w]] = p.s, t = 3 - l - w, D = p.d, faces = relief(form, [D[l] * 10, D[w] * 10, D[t] * 10]), pos = [], nor = [], uv = [], off = [rnd() * 3, rnd() * 3], g = p.g === l ? 0 : 1, tone = [], T = D[t] * 10;
  // Nướng bóng vào chỗ lõm: vách tối, đáy rãnh tối dần theo độ sâu; nhìn thẳng mặt vẫn thấy rõ phần phay.
  const low = Math.max(1, ...faces.filter(f => !f[1]).flatMap(f => f[0].map(q => q[2]))), dark = (quad, dir) => { if (dir) return quad.map(() => (Math.abs(dir[2]) > 0.5 ? 1 : Math.max(...quad.map(q => q[2])) < T - 1 ? 0.5 : 0.86)); const z = quad.map(q => q[2]), level = Math.max(...z) - Math.min(...z) < 0.5; return z.map(v => (level ? (v > 0.5 ? 0.93 : 1) : 1 - 0.52 * (v / low) ** 1.3)); };
  const at = q => { const v = [0, 0, 0]; v[l] = q[0] / 1e4 - D[l] * M / 2; v[w] = q[1] / 1e4 - D[w] * M / 2; v[t] = D[t] * M / 2 - q[2] / 1e4; return v; };
  const cross = (a, b, c) => { const m = b.map((v, i) => v - a[i]), n = c.map((v, i) => v - a[i]); return [m[1] * n[2] - m[2] * n[1], m[2] * n[0] - m[0] * n[2], m[0] * n[1] - m[1] * n[0]]; };
  for (const [quad, dir] of faces) {
    // Hướng nhìn thấy: mặt trên nhìn ra trước, vách nhìn về phía trống.
    const want = [0, 0, 0]; if (dir) { want[l] = dir[0]; want[w] = dir[1]; want[t] = -dir[2]; } else want[t] = 1;
    const P = quad.map(at), C = dark(quad, dir); for (const [a, b, c] of [[0, 1, 2], [0, 2, 3]]) {
      let n = cross(P[a], P[b], P[c]), len = Math.hypot(...n); if (len < 1e-12) continue; n = n.map(v => v / len); const back = n[0] * want[0] + n[1] * want[1] + n[2] * want[2] < 0; if (back) n = n.map(v => -v);
      for (const i of back ? [a, c, b] : [a, b, c]) { tone.push(C[i], C[i], C[i]); pos.push(...P[i]); nor.push(...n); const q = quad[i], along = q[g] / 1e4, side = (dir && Math.abs(dir[2]) < 0.5 ? q[1 - g] + q[2] : q[1 - g]) / 1e4; uv.push(side + off[0], along + off[1]); }
    }
  }
  const b = raw(pos, nor, uv); if (form.c?.length) b.setAttribute('color', new Float32BufferAttribute(tone, 3)); return b;
}
function solid(p) {
  if (p.s) return carved(p);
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
  const bifoldY = new Set(prims.filter(p => p.v?.[0] === 6).map(p => p.v[1]));
  const liftZ = topY => prims.find(p => p.v?.[0] === 5 && p.v[1] === topY)?.v[2] ?? depth(o);
  // Bản lề: cánh thường xoay quanh mép cánh; cánh gập của tủ góc xoay quanh nếp gập nằm trên cánh thứ nhất.
  // Cánh nâng xoay quanh cạnh trên; cánh dưới gập đôi (Blum HF) xoay quanh bản lề giữa gắn vào cánh trên.
  const axis = v => (v?.[0] === 1 ? [v[1], hinge(prims, v)] : v?.[0] === 4 ? [v[2], v[2]] : v?.[0] === 5 ? [sx, v[2], v[1]] : v?.[0] === 6 ? [sx, liftZ(v[1]), v[2]] : null);
  for (const p of prims) {
    const key = p.v ? p.v.join() + '|' + (p.t || '') : '';
    if (!parts.has(key)) parts.set(key, { v: p.v, t: p.t, by: new Map() });
    const by = parts.get(key).by, ax = axis(p.v), [cx, cz, cy = 0] = ax || [sx, sz];
    const g = solid(p);
    if (p.t && !p.v) {
      // Tấm đứng yên đặt xiên: quay quanh điểm giữa của nó.
      const [a, m, n, deg] = p.t, c = a === 1 ? [m, 0, n] : a === 2 ? [m, n, 0] : [0, m, n], move = k => g.translate(...p.o.map((v, i) => k * (i === a ? 0 : (v + p.d[i] / 2 - c[i]) * M)));
      move(1); g[['rotateX', 'rotateY', 'rotateZ'][a]](rad(deg / 100)); move(-1);
    }
    g.translate((p.o[0] + p.d[0] / 2 - cx) * M, (p.o[1] + p.d[1] / 2 - cy) * M, (p.o[2] + p.d[2] / 2 - cz) * M);
    const matKey = p.c && (p.m === 'canh' || p.m === 'thung' || p.m === 'hau') ? `${p.m}@${p.c}` : p.m;
    const kind = matKey + (g.attributes.color ? '*' : ''); if (!by.has(kind)) by.set(kind, []);
    by.get(kind).push([g, p.p]);
    parts.get(key).at = ax && [(cx - sx) * M, (cz - sz) * M, cy * M];
  }
  for (const { v, t, by, at } of parts.values()) {
    const grp = v ? new Group() : root;
    if (v?.[0] === 4) {
      const out = new Group(), hz = hinge(prims, [1, v[1]]); out.position.set((v[1] - sx) * M, 0, (hz - sz) * M); grp.position.set((v[2] - v[1]) * M, 0, (v[2] - hz) * M);
      out.userData.v = [1, v[1], 0]; out.userData.fold = grp; out.add(grp); root.add(out);
    } else if (v?.[0] === 6) {
      const out = new Group(), hz = liftZ(v[1]); out.position.set(0, v[1] * M, (hz - sz) * M); grp.position.set(0, (v[2] - v[1]) * M, 0);
      out.userData.v = [5, v[1], hz]; out.userData.bifold = true; out.userData.foldLift = grp; out.add(grp); root.add(out);
    } else if (v) {
      if (at) grp.position.set(at[0], at[2], at[1]); grp.userData.v = v;
      if (v[0] === 5 && bifoldY.has(v[1])) grp.userData.bifold = true;
      if (t) { const face = new Group(), [x, z] = [(t[1] - sx) * M, (t[2] - sz) * M]; face.position.set(x, 0, z); face.rotation.y = rad(t[3] / 100); grp.position.x -= x; grp.position.z -= z; face.add(grp); root.add(face); } else root.add(grp);
    }
    for (const [kind, list] of by) {
      const m = kind.replace('*', '');
      const mesh = new Mesh(list.length > 1 ? mergeGeometries(list.map(q => q[0])) : list[0][0], kind === m ? mats.get(m, o, gloss) : toned(mats.get(m, o, gloss))), clear = m === 'kinh' || m === 'may';
      // Tam giác nào thuộc tấm nào, để bấm trúng đúng một tấm ván.
      let n = 0; mesh.userData.panels = list.map(([g, p]) => [n += g.attributes.position.count / 3, p]);
      mesh.castShadow = !clear; mesh.receiveShadow = m !== 'kinh';
      grp.add(mesh);
    }
  }
  return root;
}
/** Bản sao của vật liệu có nhân thêm bóng nướng sẵn ở từng đỉnh. */
function toned(m) {
  if (m._toned && !m._toned._disposed) return m._toned;
  const q = m.clone();
  q.vertexColors = true;
  if (m._envHook) {
    q._envHook = m._envHook;
    q.onBeforeRender = m._envHook;
  }
  q._base = m;
  q._disposed = false;
  m._toned = q;
  if (!m._clones) m._clones = new Set();
  m._clones.add(q);
  return q;
}
const hinge = (prims, v) => Math.min(...prims.filter(p => p.v && p.v[1] === v[1] && p.v[0] === 1).map(p => p.o[2]));
export function swing(root, open) {
  root.traverse(g => {
    if (!g.userData.v) return; const [t, , left] = g.userData.v;
    if (g.userData.fold) g.userData.fold.rotation.y = open ? 1.4 : 0;
    if (g.userData.foldLift) g.userData.foldLift.rotation.x = open ? 1.25 : 0;
    // `left` & 1 = bản lề trái, & 2 = sát dãy tủ vuông góc nên chỉ mở tới 90°.
    if (t === 5) g.rotation.x = open ? (g.userData.bifold ? -1.95 : -1.45) : 0;
    else if (t === 7) { g.position.y = open ? -g.userData.v[2] * M : 0; g.position.z = open ? g.userData.v[1] * M : 0; }
    else if (t === 1) g.rotation.y = open ? (left & 1 ? -1 : 1) * (left & 2 ? 1.54 : 1.75) : 0; else if (t === 3) g.position.x = open ? g.userData.v[1] * M : 0; else g.position.z = open ? g.userData.v[1] * M : 0;
  });
}
const dispose = g => g.traverse(m => { if (m.geometry) m.geometry.dispose(); });

const cap = () => memo('cap', () => new MeshStandardMaterial({ color: '#8f8579', roughness: 0.95, side: DoubleSide })), rimMat = () => memo('rim', () => new MeshStandardMaterial({ color: '#efebe3', roughness: 0.9, side: DoubleSide })), skirting = () => memo('len', () => new MeshStandardMaterial({ color: '#f7f5f1', roughness: 0.6 }));
/** Pháp tuyến hướng tâm để tường cong đổ bóng mượt, không lộ từng đoạn. */
function round(B, o, N) { for (let k = 0; k < B.p.length; k += 3) { const x = B.p[k] - o[0] * M, z = B.p[k + 2] - o[1] * M, l = Math.hypot(x, z) || 1, s = x * N[0] + z * N[2] < 0 ? -1 : 1; B.n[k] = s * x / l; B.n[k + 1] = 0; B.n[k + 2] = s * z / l; } }
const buf = () => ({ p: [], n: [], t: [] });
/** Tứ giác a-b-c-d quay mặt về phía `nn`. */
function quadTo(B, a, b, c, d, nn) {
  const e = b.map((v, i) => v - a[i]), f = c.map((v, i) => v - a[i]), k = (e[1] * f[2] - e[2] * f[1]) * nn[0] + (e[2] * f[0] - e[0] * f[2]) * nn[1] + (e[0] * f[1] - e[1] * f[0]) * nn[2];
  for (const q of k > 0 ? [a, b, c, a, c, d] : [a, c, b, a, d, c]) { B.p.push(...q); B.n.push(...nn); B.t.push(q[0] + q[2], q[1]); }
}
/** Mặt tường từ s0 tới s1 cao H, chừa các ô cửa. `P(s, y)` đổi toạ độ dọc tường sang không gian. */
function wallFace(B, P, s0, s1, H, hs, N) {
  const xs = [...new Set([s0, s1, ...hs.flatMap(o => [o.at * M, (o.at + o.w) * M])].map(v => Math.min(s1, Math.max(s0, v))))].sort((a, b) => a - b);
  for (let k = 0; k + 1 < xs.length; k++) {
    const [a, b] = [xs[k], xs[k + 1]], mid = (a + b) / 2; if (b - a < 1e-5) continue;
    let y = 0;
    for (const [g0, g1] of [...hs.filter(o => o.at * M < mid && (o.at + o.w) * M > mid).map(o => [Math.min(H, o.sill * M), Math.min(H, (o.sill + o.h) * M)]).sort((p, q) => p[0] - q[0]), [H, H]]) { if (g0 - y > 1e-5) quadTo(B, P(a, y), P(b, y), P(b, g0), P(a, g0), N); y = Math.max(y, g1); }
  }
}
const meshOf = (B, m, shadow) => { const q = new Mesh(raw(B.p, B.n, B.t), m); q.receiveShadow = true; q.castShadow = !!shadow; return q; };

/** Tường tự do cong: chân tường là hai cung, `freePoly` trả nửa đầu là mặt phải, nửa sau đi ngược là mặt trái. */
function buildBent(d, w, mats) {
  const root = new Group(), grp = new Group(), q = freePoly(d, w), n = q.length / 2, H = w.h * M, V = (p, y) => [p[0] * M, y, p[1] * M], { o } = arcInfo(w.a, w.b, w.arc), face = buf(), top = buf(), at = k => [q[k], q[2 * n - 1 - k]];
  for (let k = 0; k + 1 < n; k++) {
    const [a, b] = at(k), [c, e] = at(k + 1), l = Math.hypot(a[0] - b[0], a[1] - b[1]) || 1, N = [(a[0] - b[0]) / l, 0, (a[1] - b[1]) / l], R = N.map(v => -v);
    for (const [s, t, m] of [[a, c, N], [b, e, R]]) { const B = buf(); quadTo(B, V(s, 0), V(t, 0), V(t, H), V(s, H), m); round(B, o, m); face.p.push(...B.p); face.n.push(...B.n); face.t.push(...B.t); }
    quadTo(top, V(a, H), V(c, H), V(e, H), V(b, H), [0, 1, 0]);
  }
  for (const [k, j] of [[0, 1], [n - 1, n - 2]]) { const [a, b] = at(k), [c] = at(j), l = Math.hypot(a[0] - c[0], a[1] - c[1]) || 1; quadTo(face, V(a, 0), V(b, 0), V(b, H), V(a, H), [(a[0] - c[0]) / l, 0, (a[1] - c[1]) / l]); }
  const r = roomAt(d, (w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2);
  grp.add(meshOf(face, mats.paint(w.wall), true), meshOf(top, r && w.h < r.h - 5 ? mats.paint(w.wall) : cap())); grp.userData.free = w.id; root.add(grp);
  return { root, parts: [{ always: true, grp, stub: new Group(), cut: new Group(), doors: [], a: new Vector3((w.a[0] + w.b[0]) / 2 * M, H / 2, (w.a[1] + w.b[1]) / 2 * M), n: new Vector3() }] };
}
/** Tường tự do: khối hai mặt, có cửa, luôn nhìn thấy. */
function buildFree(d, w, mats) {
  if (w.arc) return buildBent(d, w, mats);
  const root = new Group(), grp = new Group(), f = walls(w)[0], t = w.thick * M, H = w.h * M, poly = freePoly(d, w), hs = w.openings.map(o => ({ at: o.at, w: o.w, h: o.h, sill: o.sill }));
  const s = p => ((p[0] - f.a[0]) * f.u[0] + (p[1] - f.a[1]) * f.u[1]) * M, s0 = s(poly[0]), s1 = s(poly[1]), N = [f.n[0], 0, f.n[1]], R = N.map(v => -v), U = [f.u[0], 0, f.u[1]], up = [0, 1, 0];
  const P = (q, y, back = 0) => [(f.a[0] + f.u[0] * q / M - f.n[0] * back / M) * M, y, (f.a[1] + f.u[1] * q / M - f.n[1] * back / M) * M];
  const face = buf(), rim = buf(), top = buf();
  wallFace(face, P, s0, s1, H, [...hs, ...niches(d, w, f)], N); wallFace(face, (q, y) => P(q, y, t), s0, s1, H, [...hs, ...niches(d, w, f, true)], R);
  quadTo(face, P(s0, 0), P(s0, H), P(s0, H, t), P(s0, 0, t), U.map(v => -v)); quadTo(face, P(s1, 0), P(s1, H), P(s1, H, t), P(s1, 0, t), U);
  quadTo(top, P(s0, H), P(s1, H), P(s1, H, t), P(s0, H, t), up);
  for (const o of hs) { const a = o.at * M, b = (o.at + o.w) * M, y0 = o.sill * M, y1 = Math.min(H, (o.sill + o.h) * M); quadTo(rim, P(a, y0), P(a, y1), P(a, y1, t), P(a, y0, t), U); quadTo(rim, P(b, y0), P(b, y1), P(b, y1, t), P(b, y0, t), U.map(v => -v)); if (y1 < H) quadTo(rim, P(a, y1), P(b, y1), P(b, y1, t), P(a, y1, t), [0, -1, 0]); if (y0 > 0) quadTo(rim, P(a, y0), P(b, y0), P(b, y0, t), P(a, y0, t), up); }
  const r = roomAt(d, (w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2);
  grp.add(meshOf(face, mats.paint(w.wall), true), meshOf(top, r && w.h < r.h - 5 ? mats.paint(w.wall) : cap())); if (rim.p.length) grp.add(meshOf(rim, rimMat()));
  grp.userData.free = w.id; root.add(grp);
  const doors = w.openings.map(o => { const g = buildOpening(o, mats); g.position.set(...P(o.at * M, o.sill * M, t / 2)); g.rotation.y = -Math.atan2(f.u[1], f.u[0]); g.userData.opening = o.id; root.add(g); return g; });
  return { root, parts: [{ always: true, grp, stub: new Group(), cut: new Group(), doors, a: new Vector3((w.a[0] + w.b[0]) / 2 * M, H / 2, (w.a[1] + w.b[1]) / 2 * M), n: new Vector3() }] };
}
/** Trần giật cấp: viền thấp quanh tường, thành đứng và ánh đèn hắt. */
function buildTray(r, edge, mats, dy) {
  const g = new Group(), H = r.h * M - dy, L = (r.h - r.ceil.drop) * M - dy, V = (p, y) => [p[0] * M, y, p[1] * M], white = memo('tran', () => new MeshStandardMaterial({ color: '#fbfaf7', roughness: 1, emissive: '#fbfaf7', emissiveIntensity: 0.32 }));
  const led = r.ceil.led, face = led ? inset(r, Math.max(1, r.ceil.border - 120)) || edge : edge, ring = buf(), side = buf(), glow = buf(), lip = buf(), ring0 = poly(r), n = ring0.length, tint = [];
  const far = led ? [900, 700, 500, 300, 150].map(k => inset(r, r.ceil.border + k)).find(Boolean) : null;
  segs(r).forEach((w, i) => {
    const j = (i + 1) % n, N = [w.n[0], 0, w.n[1]];
    quadTo(ring, V(ring0[i], L), V(ring0[j], L), V(edge[j], L), V(edge[i], L), [0, -1, 0]);
    quadTo(side, V(face[i], L), V(face[j], L), V(face[j], H), V(face[i], H), N);
    quadTo(lip, V(edge[i], L), V(edge[j], L), V(edge[j], L + 0.02), V(edge[i], L + 0.02), N);
    if (far) for (const [a, b, c, e, ka, kb] of [[face[i], face[j], far[j], far[i], 1, 0]]) { const k0 = glow.p.length; quadTo(glow, V(a, H - 0.004), V(b, H - 0.004), V(c, H - 0.004), V(e, H - 0.004), [0, -1, 0]); for (let k = k0; k < glow.p.length; k += 3) { const at = [glow.p[k], glow.p[k + 2]], on = [a, b].some(q => Math.hypot(q[0] * M - at[0], q[1] * M - at[1]) < 1e-6); tint.push(1, 0.8, 0.5, on ? ka * 0.85 : kb); } }
  });
  const add = (B, m) => { if (B.p.length) { const q = meshOf(B, m); q.receiveShadow = false; g.add(q); return q; } };
  add(ring, white);
  const risers = new Group(); g.add(risers); for (const B of [side, lip]) { const q = meshOf(B, B === side && led ? memo('tranled', () => new MeshStandardMaterial({ color: '#ffe3b0', emissive: '#ffcf87', emissiveIntensity: 0.9, side: DoubleSide })) : memo('trandung', () => new MeshStandardMaterial({ color: '#f1efe9', roughness: 1, emissive: '#f1efe9', emissiveIntensity: 0.18, side: DoubleSide }))); risers.add(q); }
  if (glow.p.length) { const q = add(glow, memo('quang', () => new MeshBasicMaterial({ vertexColors: true, transparent: true, depthWrite: false }))); q.geometry.setAttribute('color', new Float32BufferAttribute(tint, 4)); }
  // Nhìn từ trên xuống chỉ còn đường viền mảnh để biết trần có giật cấp.
  const e = new BufferGeometry(), pts = []; edge.forEach((p, i) => pts.push(...V(p, L), ...V(edge[(i + 1) % n], L))); e.setAttribute('position', new Float32BufferAttribute(pts, 3));
  const line = new LineSegments(e, memo('vien', () => new LineBasicMaterial({ color: '#a2907b' }))); g.add(line);
  g.traverse(q => { q.userData.ceiling = true; });
  return { g, risers, line, y: L };
}

/** Tường, sàn, trần, cửa của một phòng. */
function buildRoom(d, r, mats) {
  const rooms = d.rooms, up1 = parent(d, r), dy = level(d, r) * 0.0012, step = tray(r);
  const root = new Group(), parts = [], H = r.h * M, out = outer(r, undefined, 1.5), ring = poly(r), n = ring.length, all = segs(r);
  const capM = cap(), white = skirting();
  const shape = new Shape(ring.map(p => new Vector2(p[0] * M, p[1] * M)));
  for (const up of [true, false]) {
    const g = new ShapeGeometry(shape), p = g.attributes.position, nn = g.attributes.normal, idx = g.index.array;
    for (let i = 0; i < p.count; i++) { p.setXYZ(i, p.getX(i), up ? dy : H - dy, p.getY(i)); nn.setXYZ(i, 0, up ? 1 : -1, 0); }
    if (up) for (let i = 0; i < idx.length; i += 3) [idx[i + 1], idx[i + 2]] = [idx[i + 2], idx[i + 1]];
    const m = new Mesh(g, up ? mats.floor(r.floor) : memo('tran', () => new MeshStandardMaterial({ color: '#fbfaf7', roughness: 1, emissive: '#fbfaf7', emissiveIntensity: 0.32 })));
    m.receiveShadow = up; m.userData.room = r.id; m.userData.ceiling = !up;
    root.add(m);
  }
  all.forEach((w, i) => {
    const grp = new Group(), stub = new Group(), t = (w.thick - 1.5) * M, hs = holes(rooms, r, w), sunk = niches(d, r, w), L = w.len * M;
    // Phòng con chung mặt tường với phòng ngoài: nhích mặt tường vào 1 mm để hai màu sơn không chớp.
    const P = (s, y, back = 0) => PP(s, y, back - dy), PP = (s, y, back) => [(w.a[0] + w.u[0] * s / M - w.n[0] * back / M) * M, y, (w.a[1] + w.u[1] * s / M - w.n[1] * back / M) * M];
    if (up1) { // Mặt ngoài của phòng con, nhìn thấy khi đi trong phòng bao ngoài.
      const at = p => ((p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1]) * M, B = buf(), H2 = Math.min(H, up1.h * M);
      wallFace(B, (s, y) => PP(s, y, w.thick * M), at(out[i]), at(out[(i + 1) % n]), H2, hs.filter(o => o.own), [-w.n[0], 0, -w.n[1]]);
      const q = meshOf(B, mats.paint(up1.wall)); q.userData.wall = [r.id, w.i]; grp.add(q);
    }
    const face = { p: [], n: [], t: [] }, rim = { p: [], n: [], t: [] }, base = { p: [], n: [], t: [] };
    const N = [w.n[0], 0, w.n[1]];
    // Mặt quay vào phòng phải là mặt trước: xét chiều đi của tường.
    const cw = w.u[0] * w.n[1] - w.u[1] * w.n[0] > 0;
    const quad = (B, a, b, c, d, nn) => { for (const q of cw ? [a, b, c, a, c, d] : [a, c, b, a, d, c]) { B.p.push(...q); B.n.push(...nn); B.t.push(q[0] + q[2], q[1]); } };
    const cuts = [0, L]; [...hs, ...sunk].forEach(o => cuts.push(o.at * M, (o.at + o.w) * M));
    const xs = [...new Set(cuts.map(v => Math.min(L, Math.max(0, v))))].sort((a, b) => a - b);
    for (let k = 0; k + 1 < xs.length; k++) {
      const [s0, s1] = [xs[k], xs[k + 1]], mid = (s0 + s1) / 2;
      if (s1 - s0 < 1e-5) continue;
      const gapsY = [...hs, ...sunk].filter(o => o.at * M < mid && (o.at + o.w) * M > mid).map(o => [o.sill * M, Math.min(H, (o.sill + o.h) * M)]).sort((a, b) => a[0] - b[0]);
      let y = 0;
      for (const [g0, g1] of [...gapsY, [H, H]]) { if (g0 - y > 1e-5) quad(face, P(s0, y), P(s1, y), P(s1, g0), P(s0, g0), N); y = Math.max(y, g1); }
      if (!gapsY.some(g => g[0] < 0.01)) quad(base, P(s0, 0, -0.012), P(s1, 0, -0.012), P(s1, 0.08, -0.012), P(s0, 0.08, -0.012), N);
    }
    for (const o of hs) {
      const s0 = Math.max(0, o.at * M), s1 = Math.min(L, (o.at + o.w) * M), y0 = o.sill * M, y1 = Math.min(H, (o.sill + o.h) * M), th = (o.own ? t : (o.gap || w.thick) * M / 2);
      quad(rim, P(s0, y0), P(s0, y0, th), P(s0, y1, th), P(s0, y1), [w.u[0], 0, w.u[1]]); quad(rim, P(s1, y0), P(s1, y0, th), P(s1, y1, th), P(s1, y1), [-w.u[0], 0, -w.u[1]]);
      quad(rim, P(s0, y1), P(s1, y1), P(s1, y1, th), P(s0, y1, th), [0, -1, 0]); quad(rim, P(s0, y0 + 0.001), P(s1, y0 + 0.001), P(s1, y0 + 0.001, th), P(s0, y0 + 0.001, th), [0, 1, 0]);
    }
    const j = (i + 1) % n, V = (p, y) => [p[0] * M, y, p[1] * M], edge = { p: [], n: [], t: [] };
    if (w.arc) { const { o } = arcInfo(r.pts[w.i], r.pts[(w.i + 1) % r.pts.length], w.arc); round(face, o, N); round(base, o, N); }
    quad(edge, V(ring[i], H), V(ring[j], H), V(out[j], H), V(out[i], H), [0, 1, 0]);
    // Giữa các đoạn của cùng một tường cong không có mặt đầu tường, để không lộ sọc đứng.
    if (all[(i + n - 1) % n].i !== w.i) quad(edge, V(ring[i], 0), V(out[i], 0), V(out[i], H), V(ring[i], H), [-w.u[0], 0, -w.u[1]]); if (all[j].i !== w.i) quad(edge, V(ring[j], 0), V(out[j], 0), V(out[j], H), V(ring[j], H), [w.u[0], 0, w.u[1]]);
    const add = (G, B, m, sh) => { if (!B.p.length) return; const q = new Mesh(raw(B.p, B.n, B.t), m); q.receiveShadow = sh; q.userData.wall = [r.id, w.i]; G.add(q); return q; };
    add(grp, face, mats.paint(r.wall), true); add(grp, base, white, true); const cut = add(grp, edge, capM, false);
    add(grp, rim, rimMat(), false);
    // Tường quay lưng về người xem chỉ còn chân tường thấp để nhìn vào trong.
    const low = { p: [], n: [], t: [] }, h0 = 0.09;
    quad(low, V(ring[i], h0), V(ring[j], h0), V(out[j], h0), V(out[i], h0), [0, 1, 0]); quad(low, V(out[i], 0), V(out[j], 0), V(out[j], h0), V(out[i], h0), [-w.n[0], 0, -w.n[1]]);
    add(stub, low, capM, false);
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
  const tr = step && buildTray(r, step, mats, dy); if (tr) root.add(tr.g);
  return { root, parts, tray: tr };
}
/** Cánh cửa và khung: x dọc tường, z hướng vào phòng. */
function buildOpening(o, mats) {
  const g = new Group(), w = o.w * M, h = o.h * M, f = 0.045;
  const oc = typeof o.color === 'string' ? o.color.trim() : '';
  const own = oc ? mats.finish(oc, 'matte') : null;
  const wood = memo('khuon', () => new MeshStandardMaterial({ color: '#f1ede5', roughness: 0.5 })), dark = memo('nhom', () => new MeshStandardMaterial({ color: '#3a3a3c', roughness: 0.4, metalness: 0.5 })), rail = own || dark;
  const bar = (G, x, y, z, a, b, c, m) => { const q = new Mesh(new BoxGeometry(a, b, c), m); q.position.set(x + a / 2, y + b / 2, z); q.castShadow = true; G.add(q); return q; };
  const frame = (G, x, y, a, b, t, z, m) => { bar(G, x, y, z, t, b, t, m); bar(G, x + a - t, y, z, t, b, t, m); bar(G, x, y + b - t, z, a, t, t, m); bar(G, x, y, z, a, t, t, m); };
  if (o.kind === 'trong') return g;
  if (o.kind === 'di') {
    bar(g, 0, 0, 0, f, h, 0.12, wood); bar(g, w - f, 0, 0, f, h, 0.12, wood); bar(g, 0, h - f, 0, w, f, 0.12, wood);
    const two = o.leaves > 1, lw = (w - 2 * f) / (two ? 2 : 1);
    for (const left of two ? [true, false] : [!o.flip]) {
      const leaf = new Group(); leaf.position.set(left ? f : w - f, 0, o.out ? -0.03 : 0.03);
      bar(leaf, left ? 0.001 : -lw + 0.001, 0.006, 0, lw - 0.002, h - f - 0.008, 0.04, own || mats.finish(mats.defaultWood, 'matte'));
      const hx = left ? lw - 0.09 : -lw + 0.04;
      for (const z of [0.045, -0.045]) bar(leaf, hx, 1, z, 0.05, 0.16, 0.03, dark);
      leaf.userData.leaf = (left ? -1 : 1) * (o.out ? -1 : 1);
      g.add(leaf);
    }
    g.userData.hasMovers = true;
    return g;
  }
  const n = o.leaves || (o.kind === 'lua' ? Math.max(2, Math.round(o.w / 1100)) : Math.max(1, Math.round(o.w / 750))), t = o.kind === 'lua' ? 0.05 : 0.04;
  const glassMat = memo('kinhcua', () => new MeshPhysicalMaterial({ color: '#d5e9f2', emissive: '#bcdcee', emissiveIntensity: 0.35, transparent: true, opacity: 0.42, roughness: 0.04, depthWrite: false }));
  frame(g, 0, 0, w, h, t, 0, rail);
  const p = w / n;
  for (let i = 0; i < n; i++) {
    if (o.kind === 'lua') {
      const front = n >= 4 ? (i > 0 && i < n - 1) : (i % 2 === 1), z = front ? 0.025 : -0.012;
      const sash = new Group(); sash.position.set(i * p, 0, 0);
      frame(sash, 0, 0, p, h, t, z, rail);
      const q = new Mesh(new BoxGeometry(p - t, h - t, 0.008), glassMat);
      q.position.set(p / 2, h / 2, z); sash.add(q);
      if (front) { sash.userData.slide = [i * p, (n >= 4 && i >= n / 2 ? 1 : -1) * p * 0.82]; g.userData.hasMovers = true; }
      g.add(sash);
    } else {
      const left = i === 0, right = n > 1 && i === n - 1;
      if (left || right) {
        const sash = new Group(); sash.position.set(left ? 0 : w, 0, -0.012);
        frame(sash, left ? 0 : -p, 0, p, h, t, 0, rail);
        const q = new Mesh(new BoxGeometry(p - t, h - t, 0.008), glassMat);
        q.position.set(left ? p / 2 : -p / 2, h / 2, 0); sash.add(q);
        sash.userData.leaf = left ? 0.78 : -0.78;
        g.userData.hasMovers = true;
        g.add(sash);
      } else {
        frame(g, i * p, 0, p, h, t, -0.012, rail);
        const q = new Mesh(new BoxGeometry(p - t, h - t, 0.008), glassMat);
        q.position.set(i * p + p / 2, h / 2, -0.012); g.add(q);
      }
    }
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
    this.el = el; this.st = st; this.items = new Map(); this.rooms = new Map();
    this.openedObjects = new Set(); this.openedOpenings = new Set(); this.openMode = false; this.focus = null; this.walk = null;
    const r = this.r = new WebGLRenderer({ canvas: el, antialias: true, preserveDrawingBuffer: false, powerPreference: 'high-performance' });
    r.toneMapping = NeutralToneMapping; r.toneMappingExposure = 0.9; r.shadowMap.enabled = true; r.shadowMap.type = PCFShadowMap;
    this.scene = new Scene(); this.scene.background = new Color('#e9e6e0');
    const pm = new PMREMGenerator(r), env = new RoomEnvironment();
    this._envRT = pm.fromScene(env, 0.04);
    this.scene.environment = this._envRT.texture;
    this.scene.environmentIntensity = 0.5;
    env.dispose(); pm.dispose();
    this._mats = null; this._redraw = () => this.draw();
    this._bindMats(st?.mats);
    this.sky = new HemisphereLight('#ffffff', '#cfc8bd', 0.9); this.scene.add(this.sky);
    const s = this.sun = new DirectionalLight('#fff9f0', 1.55); s.castShadow = true; s.shadow.mapSize.set(2048, 2048); s.shadow.bias = -0.0004; s.shadow.normalBias = 0.03; s.shadow.radius = 5;
    this.scene.add(s, s.target);
    this.cam = new PerspectiveCamera(42, 1, 0.05, 200); this.cam.position.set(6, 9, 10);
    this.ctl = new OrbitControls(this.cam, el); this.ctl.maxPolarAngle = Math.PI / 2 - 0.02; this.ctl.minDistance = 0.6; this.ctl.maxDistance = 60; this.ctl.zoomToCursor = true;
    this.ctl.addEventListener('change', () => this.draw()); this.ctl.addEventListener('start', () => { this.auto = null; });
    this.marks = new Group(); this.scene.add(this.marks);
    this.ray = new Raycaster(); this.ptr();
    this._ro = new ResizeObserver(() => this.size());
    this._ro.observe(el.parentElement);
  }
  _bindMats(mats) {
    if (this._mats === mats) return;
    this._mats?._views?.delete(this._redraw);
    this._mats = mats || null;
    this._mats?._views?.add(this._redraw);
  }
  get open() { return this.openCount() > 0; }
  size() {
    if (this._disposed) return;
    const b = this.el.parentElement.getBoundingClientRect();
    if (b.width < 2 || b.height < 2) return;
    this.r.setPixelRatio(Math.min(devicePixelRatio, 2)); this.r.setSize(b.width, b.height, false);
    this.cam.aspect = b.width / b.height; this.cam.updateProjectionMatrix(); if (this.auto && !this.walk) this.fit(...this.auto); else this.draw();
  }
  draw() { if (!this._disposed && !this.wait) { this.wait = true; requestAnimationFrame(() => { this.wait = false; this.paint(); }); } }
  paint() {
    if (this._disposed || !this.el.offsetParent) return;
    // Ẩn tường và trần nằm giữa người xem và căn phòng.
    const c = this.cam.position, seen = new Set();
    const v = new Vector3();
    for (const { root, parts } of this.rooms.values()) {
      if (!root.visible) continue;
      for (const w of parts) {
        const on = w.always || !!this.walk || v.copy(c).sub(w.a).dot(w.n) > 0;
        w.grp.visible = on; w.stub.visible = !on; w.cut.visible = !this.walk;
        if (on) { w.doors.forEach(d => seen.add(d.userData.opening)); (w.see || []).forEach(id => seen.add(id)); }
      }
    }
    for (const { root, parts } of this.rooms.values()) if (root.visible) for (const w of parts) for (const d of w.doors) d.visible = seen.has(d.userData.opening);
    for (const { root, tray: t } of this.rooms.values()) if (root.visible && t) { t.risers.visible = c.y < t.y; t.line.visible = c.y >= t.y; }
    const s = Math.max(0.03, c.distanceTo(this.ctl.target) * 0.011);
    this.marks.children.forEach(m => { if (m.userData.side) m.scale.setScalar(s); });
    this.r.render(this.scene, this.cam);
    restoreSceneEnv(this.r, this.scene);
    this.st.onFrame?.();
  }
  /** Đồng bộ cảnh với dữ liệu; chỉ dựng lại những gì đã đổi. */
  sync() {
    if (this._disposed) return;
    const { d, mats } = this.st, mgen = mats?._gen || 0;
    this._bindMats(mats);
    const dents = sunken(d).map(o => [o.x, o.y, o.z, o.w, o.d, o.h, o.rot]), sig = JSON.stringify(dents) + JSON.stringify(d.rooms.map(r => [r.pts, r.wt, r.arc, r.openings, r.thick, r.h, r.wall, r.ceil]));
    const live = new Set(), liveOpenings = new Set();
    for (const r of d.rooms) {
      live.add(r.id);
      for (const op of r.openings) liveOpenings.add(op.id);
      const key = `${mgen}|${sig}${r.id}|${r.floor}`, old = this.rooms.get(r.id);
      if (old?.key === key) continue;
      if (old) { this.scene.remove(old.root); dispose(old.root); }
      const b = buildRoom(d, r, mats); b.key = key; this.rooms.set(r.id, b); this.scene.add(b.root); this.light = true;
      this.applyLeaves(b.root);
    }
    const near = JSON.stringify([dents, d.walls.map(w => [w.a, w.b, w.thick, w.arc]), d.rooms.map(r => [r.pts, r.arc, r.h])]);
    for (const w of d.walls) {
      live.add(w.id);
      for (const op of w.openings) liveOpenings.add(op.id);
      const key = `${mgen}|${near}${JSON.stringify([w.h, w.wall, w.openings])}`, old = this.rooms.get(w.id);
      if (old?.key === key) continue;
      if (old) { this.scene.remove(old.root); dispose(old.root); }
      const b = buildFree(d, w, mats); b.key = key; this.rooms.set(w.id, b); this.scene.add(b.root); this.light = true; this.applyLeaves(b.root);
    }
    for (const [id, b] of this.rooms) if (!live.has(id)) { this.scene.remove(b.root); dispose(b.root); this.rooms.delete(id); this.light = true; }
    for (const oid of [...this.openedOpenings]) if (!liveOpenings.has(oid)) this.openedOpenings.delete(oid);
    const alive = new Set();
    for (const o of d.objects) {
      alive.add(o.id);
      const { prims, key, from } = this.st.shape(o);
      let it = this.items.get(o.id);
      if (prims) {
        const gl = this.st.gloss?.(o) ? 1 : 0;
        const k = `${mgen}|${key}|${o.color || ''}|${o.color2 || ''}|${gl}|${from.join()}`;
        if (it?.key !== k) {
          if (it) { this.scene.remove(it.g); dispose(it.g); }
          const g = build(prims, { ...o, w: from[0], d: from[1], h: from[2] }, mats, !!gl);
          let hasMovers = false; g.traverse(ch => { if (ch.userData.v) hasMovers = true; });
          g.userData.id = o.id; it = { g, key: k, hasMovers }; this.items.set(o.id, it); this.scene.add(g);
          swing(g, this.openedObjects.has(o.id));
        }
        it.g.scale.set(o.w / from[0], o.h / from[2], depth(o) / Math.max(from[1], 8));
      }
      if (it) { it.g.position.set(o.x * M, o.z * M, o.y * M); it.g.rotation.y = -rad(o.rot); }
    }
    for (const [id, it] of this.items) if (!alive.has(id)) { this.scene.remove(it.g); dispose(it.g); this.items.delete(id); this.openedObjects.delete(id); }
    mats?.trim?.(this.scene);
    this.applyFocus();
    if (this.light) { this.light = false; this.aim(); }
    this.mark(); this.draw();
  }
  /** Đóng / mở cánh của từng cửa đi, cửa lùa, cửa sổ trong một nhánh phòng/tường. */
  applyOpening(doorGroup, open) {
    doorGroup.traverse(g => {
      if (g.userData.leaf) g.rotation.y = open ? g.userData.leaf * 1.45 : 0;
      if (g.userData.slide) g.position.x = g.userData.slide[0] + (open ? g.userData.slide[1] : 0);
    });
  }
  applyLeaves(root) {
    root.traverse(g => {
      if (g.userData.opening !== undefined) this.applyOpening(g, this.openedOpenings.has(g.userData.opening));
    });
  }
  isObjectOpen(id) { return this.openedObjects.has(id); }
  isOpeningOpen(id) { return this.openedOpenings.has(id); }
  hasItem(id) { return this.items.has(id); }
  canOpenObject(id) { return !!this.items.get(id)?.hasMovers; }
  canOpenOpening(id) {
    for (const b of this.rooms.values()) for (const p of b.parts) for (const d of p.doors) if (d.userData.opening === id) return !!d.userData.hasMovers;
    return false;
  }
  openCount() { return this.openedObjects.size + this.openedOpenings.size; }
  setObjectOpen(id, v) {
    const it = this.items.get(id);
    if (v) this.openedObjects.add(id); else this.openedObjects.delete(id);
    if (it) swing(it.g, !!v);
    this.draw();
  }
  setOpeningOpen(id, v) {
    if (v) this.openedOpenings.add(id); else this.openedOpenings.delete(id);
    for (const b of this.rooms.values()) for (const p of b.parts) for (const d of p.doors) if (d.userData.opening === id) this.applyOpening(d, !!v);
    this.draw();
  }
  toggleObject(id) { const next = !this.openedObjects.has(id); this.setObjectOpen(id, next); return next; }
  toggleOpening(id) { const next = !this.openedOpenings.has(id); this.setOpeningOpen(id, next); return next; }
  setOpenMode(v) { this.openMode = !!v; if (!this.openMode) this.el.style.cursor = ''; }
  setOpen(v) {
    this.openedObjects.clear(); this.openedOpenings.clear();
    if (v) {
      for (const [id, it] of this.items) if (it.hasMovers && it.g.visible) this.openedObjects.add(id);
      for (const b of this.rooms.values()) if (b.root.visible) for (const p of b.parts) for (const d of p.doors) if (d.userData.hasMovers) this.openedOpenings.add(d.userData.opening);
    }
    for (const [id, it] of this.items) swing(it.g, this.openedObjects.has(id));
    for (const b of this.rooms.values()) this.applyLeaves(b.root);
    this.draw();
  }
  /** Chế độ thiết kế riêng từng phòng / khu: ẩn các phòng và đồ vật ngoài vùng đang chọn. */
  setFocus(f) { this.focus = f || null; this.applyFocus(); this.draw(); }
  applyFocus() {
    const F = this.focus, d = this.st.d;
    if (!F || !d) {
      for (const b of this.rooms.values()) b.root.visible = true;
      for (const it of this.items.values()) it.g.visible = true;
      this.r.clippingPlanes = [];
      return;
    }
    const targetRoom = d.rooms.find(r => r.id === F.roomId);
    const keepRooms = new Set([F.roomId]);
    if (targetRoom && F.kind === 'room') {
      for (const c of d.rooms) if (holds(targetRoom, c)) keepRooms.add(c.id);
    }
    const touchesZone = w => {
      const m = [(w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2];
      const pad = Math.max(w.thick, 120) + 80;
      return [w.a, w.b, m].some(pt => inPoly(F.poly, ...pt) || edgeDist(F.poly, pt) <= pad);
    };
    for (const r of d.rooms) { const b = this.rooms.get(r.id); if (b) b.root.visible = keepRooms.has(r.id); }
    for (const w of d.walls) { const b = this.rooms.get(w.id); if (b) b.root.visible = touchesZone(w); }
    for (const o of d.objects) {
      const it = this.items.get(o.id);
      if (it) it.g.visible = this.st.inFocus ? this.st.inFocus(o) : true;
    }
    if (F.kind === 'zone' && F.bounds) {
      const pad = 220, [x0, y0, x1, y1] = F.bounds;
      this.r.clippingPlanes = [
        new Plane(new Vector3(1, 0, 0), -(x0 - pad) * M),
        new Plane(new Vector3(-1, 0, 0), (x1 + pad) * M),
        new Plane(new Vector3(0, 0, 1), -(y0 - pad) * M),
        new Plane(new Vector3(0, 0, -1), (y1 + pad) * M),
      ];
    } else {
      this.r.clippingPlanes = [];
    }
  }
  box() {
    if (this.focus?.bounds) return this.focus.bounds;
    const p = this.st.d.rooms.flatMap(poly).concat(this.st.d.walls.flatMap(w => [w.a, w.b]), this.st.d.objects.map(o => [o.x, o.y]));
    return p.length ? bounds(p) : [0, 0, 5000, 4000];
  }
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
    frame(this.cam, c, n, ends, 0.93); this.ctl.target.copy(c); this.ctl.update(); this.auto = [b, dir]; this.draw();
  }
  faceObject(o) {
    this.stopWalk(); this.auto = null;
    const f = [-Math.sin(rad(o.rot)), Math.cos(rad(o.rot))], c = new Vector3(o.x * M, (o.z + o.h / 2) * M, o.y * M), k = Math.max(o.w, o.h, 900) * M * (arm(o) ? 1.25 : 1.75), q = arm(o) ? -1.05 : 0.35; // tủ góc nhìn chéo vào góc mở cánh
    const px = c.x + f[0] * k - f[1] * k * q, pz = c.z + f[1] * k + f[0] * k * q, r = roomFor(this.st.d, o); let y = Math.max(c.y + 0.35, 1.5);
    // Phòng không đủ chỗ lùi: nâng mắt nhìn lên để thấy qua đầu bức tường chắn.
    if (r) for (let t = 0.1; t <= 1; t += 0.02) if (roomAt(this.st.d, (c.x + (px - c.x) * t) / M, (c.z + (pz - c.z) * t) / M) !== r) { y = Math.max(y, Math.min((r.h * M + 0.1) / t, r.h * M + 4)); break; }
    this.ctl.target.copy(c); this.cam.position.set(px, y, pz); this.ctl.update(); this.draw();
  }
  // Đi trong phòng: kéo để nhìn quanh, lăn chuột hoặc phím mũi tên để bước.
  startWalk(room) {
    const p = room ? labelPoint(room, blocks(this.st.d, room)) : [2000, 2000], b = room ? bounds(poly(room)) : [0, 0, 4000, 4000];
    this.saved = [this.cam.position.clone(), this.ctl.target.clone()];
    const wide = b[2] - b[0] > b[3] - b[1], inset = 500;
    const at = room && roomAt(this.st.d, wide ? b[2] - inset : p[0], wide ? p[1] : b[3] - inset) === room ? (wide ? [b[2] - inset, p[1]] : [p[0], b[3] - inset]) : p;
    this.walk = { yaw: wide ? Math.PI / 2 : 0, pitch: -0.12 }; this.ctl.enabled = false; this.cam.fov = 68; this.sky.intensity = 1.5; this.cam.position.set(at[0] * M, 1.55, at[1] * M); this.look();
  }
  stopWalk() { if (!this.walk) return; this.walk = null; this.sky.intensity = 0.9; this.ctl.enabled = true; this.cam.fov = 42; this.cam.updateProjectionMatrix(); this.cam.position.copy(this.saved[0]); this.ctl.target.copy(this.saved[1]); this.ctl.update(); this.st.onWalk?.(); this.draw(); }
  look() { this.cam.rotation.set(this.walk.pitch, this.walk.yaw, 0, 'YXZ'); this.cam.updateProjectionMatrix(); this.draw(); }
  step(f, s) { const y = this.walk.yaw; this.cam.position.x += -Math.sin(y) * f + Math.cos(y) * s; this.cam.position.z += -Math.cos(y) * f - Math.sin(y) * s; this.draw(); }

  mark() {
    for (const m of [...this.marks.children]) {
      this.marks.remove(m);
      m.geometry?.dispose?.();
      if (Array.isArray(m.material)) m.material.forEach(q => q?.dispose?.());
      else m.material?.dispose?.();
    }
    const o = this.st.picked();
    for (const w of this.st.badIds()) { const q = this.st.d.objects.find(x => x.id === w); if (q && q !== o) this.outline(q, '#d0402b'); }
    if (!o) return;
    if (o.group) for (const peer of this.st.groupPeers?.(o) || []) if (peer !== o) this.outline(peer, '#9c7858');
    this.outline(o, '#c4622d');
    const q = this.st.part3?.(o);
    if (q) {
      const box = new BoxGeometry(...q.d.map(v => v * M + 0.006)), e = new EdgesGeometry(box); box.dispose();
      const l = new LineSegments(e, new LineBasicMaterial({ color: '#1d6fa5', depthTest: false, transparent: true })), [x, y] = toPlan(o, q.o[0] + q.d[0] / 2 - o.w / 2, q.o[2] + q.d[2] / 2 - depth(o) / 2);
      l.renderOrder = 11; l.position.set(x * M, (o.z + q.o[1] + q.d[1] / 2) * M, y * M); l.rotation.y = -rad(o.rot); this.marks.add(l);
    }
    const b = !q && this.st.bayBox?.(o);
    if (b) {
      const box = new BoxGeometry(b.w * M, b.h * M, 0.03), l = new LineSegments(new EdgesGeometry(box), new LineBasicMaterial({ color: '#1d6fa5', depthTest: false, transparent: true })), [x, y] = toPlan(o, b.x + b.w / 2 - o.w / 2, depth(o) / 2 + 8); box.dispose();
      l.renderOrder = 10; l.position.set(x * M, (o.z + b.y + b.h / 2) * M, y * M); l.rotation.y = -rad(o.rot); this.marks.add(l);
    }
    if (this.st.sizable(o)) for (const side of ['l', 'r', 'f', 't']) {
      const m = new Mesh(new SphereGeometry(1, 16, 12), new MeshBasicMaterial({ color: HANDLES[side], depthTest: false, transparent: true })); m.renderOrder = 9; m.userData.side = side;
      m.position.copy(this.handleAt(o, side)); this.marks.add(m);
    }
  }
  handleAt(o, side) {
    const c = Math.cos(rad(o.rot)), s = Math.sin(rad(o.rot)), lx = side === 'l' ? -o.w / 2 : side === 'r' ? o.w / 2 : side === 'f' && arm(o) ? (arm(o) - o.w) / 2 : 0, m = arm(o), lz = side === 'f' ? depth(o) / 2 : m && side === 'r' ? (m - o.d) / 2 : 0;
    return new Vector3((o.x + lx * c - lz * s) * M, (side === 't' ? top(o) : o.z + o.h / 2) * M, (o.y + lx * s + lz * c) * M);
  }
  outline(o, color) {
    const m = arm(o), rects = m ? [[o.w, m], [m, o.d]] : [[o.w, depth(o)]];
    for (const [i, [w, dp]] of rects.entries()) {
      const g = new BoxGeometry(w * M + 0.012, (top(o) - o.z) * M + 0.012, dp * M + 0.012), e = new EdgesGeometry(g); g.dispose();
      const l = new LineSegments(e, new LineBasicMaterial({ color, depthTest: false, transparent: true })), q = pieces(o)[i]; l.renderOrder = 8;
      l.position.set((q[0][0] + q[2][0]) / 2 * M, (o.z + top(o)) / 2 * M, (q[0][1] + q[2][1]) / 2 * M); l.rotation.y = -rad(o.rot); this.marks.add(l);
    }
  }
  aimRay(e) { const b = this.el.getBoundingClientRect(); this.ray.setFromCamera(new Vector2((e.clientX - b.left) / b.width * 2 - 1, 1 - (e.clientY - b.top) / b.height * 2), this.cam); return this.ray; }
  /** Điểm trên mặt phẳng ngang cao `y` mét. */
  floor(e, y = 0) { const p = new Vector3(); return this.aimRay(e).ray.intersectPlane(new Plane(new Vector3(0, 1, 0), -y), p) ? [p.x / M, p.z / M, p] : null; }
  hit(e) {
    this.aimRay(e);
    if (!this.openMode) {
      const h = this.ray.intersectObjects(this.marks.children.filter(m => m.userData.side), false)[0];
      if (h) return { side: h.object.userData.side };
    }
    const list = [...this.items.values()].filter(i => i.g.visible).map(i => i.g);
    const walls3 = [...this.rooms.values()].filter(r => r.root.visible).flatMap(r => r.root.children.filter(c => c.visible && !c.userData.ceiling));
    for (const x of this.ray.intersectObjects([...list, ...walls3], true)) {
      let g = x.object;
      let vis = true; for (let q = g; q; q = q.parent) if (!q.visible) vis = false;
      if (!vis) continue;
      while (g && g.userData.id === undefined && g.userData.opening === undefined && !g.userData.wall && g.userData.free === undefined && g.userData.room === undefined) g = g.parent;
      if (!g) continue;
      const u = g.userData;
      return { id: u.id, free: u.free, opening: u.opening, wall: u.wall, room: u.room, p: x.point, panel: x.object.userData.panels?.find(q => x.faceIndex < q[0])?.[1] };
    }
    return {};
  }
  ptr() {
    const el = this.el; let act = null, held = 0, right = null;
    const menu = e => { const h = this.hit(e), o = this.st.picked(), sel = h.side && o ? { type: 'object', id: o.id } : target(h); this.st.menu(e, sel, h.p ? [h.p.x / M, h.p.z / M] : this.floor(e)?.slice(0, 2), h.p ? h.p.y / M : undefined, h.panel); };
    const target = h => (h.id ? { type: 'object', id: h.id } : h.opening ? { type: 'opening', id: h.opening } : h.free ? { type: 'free', id: h.free } : h.wall ? { type: 'wall', id: h.wall[0], wall: h.wall[1] } : h.room ? { type: 'room', id: h.room } : null);
    el.addEventListener('contextmenu', e => e.preventDefault());
    // Chuột phải: bấm mở menu, kéo thì dời khung nhìn.
    el.addEventListener('pointerdown', e => { right = e.button === 2 ? [e.clientX, e.clientY] : null; }, true);
    el.addEventListener('pointerup', e => { if (e.button === 2 && right && Math.hypot(e.clientX - right[0], e.clientY - right[1]) < 5) menu(e); right = null; });
    el.addEventListener('pointerdown', e => {
      if (e.button || this.st.busy?.()) return;
      const h = this.hit(e), o = this.st.picked();
      act = { x: e.clientX, y: e.clientY, h, moved: false };
      clearTimeout(held); if (e.pointerType === 'touch') held = e.isPrimary ? setTimeout(() => { if (act && !act.moved) { act = null; if (!this.walk) this.ctl.enabled = true; menu(e); } }, 520) : 0;
      if (this.walk) { act.look = { ...this.walk }; }
      else if (this.openMode) { /* Bấm vào tủ hoặc cửa để mở/đóng từng cái; kéo vẫn xoay khung nhìn bình thường. */ }
      else if (h.side && o) { act.kind = 'size'; act.side = h.side; act.o = o; }
      else if (o && h.id === o.id) { act.kind = 'move'; act.o = o; const q = this.floor(e, h.p.y); act.y = h.p.y; act.off = q ? [o.x - q[0], o.y - q[1]] : [0, 0]; }
      if (act.kind) { this.ctl.enabled = false; e.stopImmediatePropagation(); }
      el.setPointerCapture(e.pointerId);
    }, true);
    el.addEventListener('pointermove', e => {
      if (!act) {
        if (e.pointerType === 'mouse' && !this.walk) {
          const h = this.hit(e), o = this.st.picked();
          if (this.openMode) el.style.cursor = (h.id && this.canOpenObject(h.id)) || (h.opening && this.canOpenOpening(h.opening)) ? 'pointer' : '';
          else el.style.cursor = h.side ? 'grab' : o && h.id === o.id ? 'move' : h.id || h.opening || h.free ? 'pointer' : '';
        }
        return;
      }
      if (!act.moved && Math.hypot(e.clientX - act.x, e.clientY - act.y) < 5) return;
      act.moved = true; clearTimeout(held);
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
      clearTimeout(held); if (!act) return;
      const a = act, o = this.st.picked(); act = null; if (!this.walk) this.ctl.enabled = true;
      if (a.kind && a.moved) this.st.commit();
      else if (!a.moved && e.type === 'pointerup' && this.openMode) this.st.onOpenClick?.(a.h);
      else if (!a.moved && e.type === 'pointerup' && o && a.h.id === o.id && this.st.pickAt?.(o, a.h.p.x / M, a.h.p.z / M, a.h.p.y / M, false, a.h.panel)) { /* chọn khoang trong tủ đang mở */ }
      else if (!a.moved && e.type === 'pointerup') this.st.pick(target(a.h));
    };
    el.addEventListener('pointerup', end); el.addEventListener('pointercancel', end);
    el.addEventListener('wheel', e => { if (this.walk) { e.preventDefault(); this.step(-Math.sign(e.deltaY) * 0.25, 0); } }, { passive: false });
  }
  screen(v) { const p = v.clone().project(this.cam), b = this.el.getBoundingClientRect(); return [(p.x + 1) / 2 * b.width, (1 - p.y) / 2 * b.height, p.z < 1]; }
  /** Chụp ảnh sạch (không khung chọn) ở độ phân giải cao. */
  shot(w = 1920, h = 1200) {
    const [ow, oh] = [this.el.width, this.el.height], ratio = this.r.getPixelRatio();
    this.marks.visible = false; this.r.setPixelRatio(1); this.r.setSize(w, h, false); this.cam.aspect = w / h; this.cam.updateProjectionMatrix(); this.wait = false;
    const show = this.el.offsetParent; if (show) this.paint(); else { this.r.render(this.scene, this.cam); restoreSceneEnv(this.r, this.scene); }
    const url = this.el.toDataURL('image/png');
    this.marks.visible = true; this.r.setPixelRatio(ratio); this.r.setSize(ow / ratio, oh / ratio, false); this.cam.aspect = ow / oh; this.cam.updateProjectionMatrix(); this.size();
    return url;
  }
  /** Trả về trạng thái camera hiện tại của khung nhìn 3D (để chỉnh tiếp từ góc đang xoay tay). */
  currentCamera() {
    const p = this.cam.position, t = this.ctl.target;
    let tgt = [t.x, t.y, t.z];
    if (this.walk) {
      const dir = new Vector3(0, 0, -1).applyQuaternion(this.cam.quaternion);
      tgt = [p.x + dir.x * 3, p.y + dir.y * 3, p.z + dir.z * 3];
    }
    const lensMm = Math.round(12 / Math.tan(rad(this.cam.fov) / 2));
    return { pos: [p.x, p.y, p.z], target: tgt, lensMm };
  }
  /** Chụp ảnh sạch theo góc máy kiến trúc (2 điểm tụ Tilt-Shift, mặt phẳng cắt 3D theo khoảng cách & góc xoay, cắt trần, xuyên tường sau lưng). */
  shotWith(camSpec, w = 1280, h = 800) {
    if (!camSpec || camSpec.mode === 'current' || !camSpec.pos || !camSpec.target) return this.shot(w, h);
    const [ow, oh] = [this.el.width, this.el.height], ratio = this.r.getPixelRatio();
    const oldPos = this.cam.position.clone(), oldQuat = this.cam.quaternion.clone(), oldFov = this.cam.fov, oldSky = this.sky.intensity;
    const oldClips = this.r.clippingPlanes;
    const hiddenItems = [];
    const hiddenCeils = [];
    const cutMode = camSpec.cutMode || (camSpec.mode === 'cutaway' ? 'cutaway' : camSpec.virtualBack ? 'auto_back' : 'closed');
    const interior = cutMode !== 'cutaway';
    const hideCeiling = !!camSpec.cutCeiling || cutMode === 'cutaway';
    const cutDist = Math.max(0, Number(camSpec.cutDist || 0));
    const cutAngle = rad(Number(camSpec.cutAngleDeg || 0));
    try {
      this.marks.visible = false;
      this.r.setPixelRatio(1);
      this.r.setSize(w, h, false);
      this.cam.aspect = w / h;
      this.cam.fov = lensToFov(camSpec.lensMm);
      this.cam.position.set(camSpec.pos[0], camSpec.pos[1], camSpec.pos[2]);
      this.cam.lookAt(camSpec.target[0], camSpec.target[1], camSpec.target[2]);
      const shiftPx = camSpec.twoPoint === false ? 0 : Math.round((camSpec.shift || 0) * h);
      if (shiftPx !== 0) this.cam.setViewOffset(w, h, 0, shiftPx, w, h);
      else this.cam.clearViewOffset();
      this.cam.updateProjectionMatrix();
      this.cam.updateMatrixWorld();
      this.sky.intensity = interior && !hideCeiling ? 1.48 : 0.98;

      const c = this.cam.position, v = new Vector3(), seen = new Set();

      // Mặt phẳng cắt 3D thật (Section / Near Clipping Plane) đặt trước ống kính `cutDist` mét, xoay góc `cutAngle`.
      if (cutDist > 0.05) {
        const fx = camSpec.target[0] - c.x, fz = camSpec.target[2] - c.z;
        const fl = Math.hypot(fx, fz) || 1;
        const ux = fx / fl, uz = fz / fl;
        const ca = Math.cos(cutAngle), sa = Math.sin(cutAngle);
        const nx = ux * ca - uz * sa, nz = ux * sa + uz * ca;
        const cutOrigin = new Vector3(c.x + ux * cutDist, c.y, c.z + uz * cutDist);
        const cutNormal = new Vector3(nx, 0, nz).normalize();
        const clipPlane = new Plane().setFromNormalAndCoplanarPoint(cutNormal, cutOrigin);
        this.r.clippingPlanes = [...oldClips, clipPlane];
      } else {
        this.r.clippingPlanes = [...oldClips];
      }

      // Chế độ xuyên tường sau lưng: gom các tường sau lưng của phòng mục tiêu để ẩn sạch vật chắn ở phòng kế bên.
      const useAutoBack = cutMode === 'auto_back' && !!camSpec.roomId;
      const backWalls = [];
      if (useAutoBack) {
        const targetRoom = this.rooms.get(camSpec.roomId);
        if (targetRoom) {
          for (const part of targetRoom.parts) {
            if (!part.always && v.copy(c).sub(part.a).dot(part.n) <= 0.02) backWalls.push(part);
          }
        }
      }
      const behindBack = pt => backWalls.some(bw => v.copy(pt).sub(bw.a).dot(bw.n) < -0.02);

      for (const [rid, { root, parts }] of this.rooms) {
        if (!root.visible) continue;
        const isTarget = camSpec.roomId && rid === camSpec.roomId;
        if (hideCeiling) {
          for (const ch of root.children) {
            if (ch.userData?.ceiling && ch.visible) {
              ch.visible = false;
              hiddenCeils.push(ch);
            }
          }
        }
        for (const part of parts) {
          let on;
          if (cutMode === 'cutaway') {
            on = part.always || v.copy(c).sub(part.a).dot(part.n) > 0;
          } else if (cutMode === 'closed' || cutMode === 'section') {
            on = true;
          } else if (isTarget) {
            on = part.always || v.copy(c).sub(part.a).dot(part.n) > 0.02;
          } else if (backWalls.length) {
            on = !behindBack(part.a) && (part.always || v.copy(c).sub(part.a).dot(part.n) > 0);
          } else {
            on = true;
          }
          part.grp.visible = on;
          part.stub.visible = cutMode === 'cutaway' && !on;
          if (part.cut) part.cut.visible = cutMode === 'cutaway';
          if (on) {
            part.doors.forEach(d => seen.add(d.userData.opening));
            (part.see || []).forEach(id => seen.add(id));
          }
        }
      }
      for (const { root, parts } of this.rooms.values()) if (root.visible) for (const part of parts) for (const d of part.doors) d.visible = seen.has(d.userData.opening);
      for (const { root, tray: t } of this.rooms.values()) {
        if (root.visible && t) {
          t.risers.visible = !hideCeiling && c.y < t.y;
          t.line.visible = hideCeiling || c.y >= t.y;
        }
      }

      if (backWalls.length) {
        for (const o of this.st.d.objects) {
          if (roomFor(this.st.d, o)?.id === camSpec.roomId) continue;
          const it = this.items.get(o.id);
          if (!it || !it.g.visible) continue;
          const pt = new Vector3(o.x * M, (o.z + o.h / 2) * M, o.y * M);
          if (behindBack(pt)) {
            it.g.visible = false;
            hiddenItems.push(it.g);
          }
        }
      }

      this.r.render(this.scene, this.cam);
      return this.el.toDataURL('image/png');
    } finally {
      restoreSceneEnv(this.r, this.scene);
      for (const g of hiddenItems) g.visible = true;
      for (const ch of hiddenCeils) ch.visible = true;
      this.r.clippingPlanes = oldClips;
      this.cam.clearViewOffset();
      this.cam.fov = oldFov;
      this.cam.position.copy(oldPos);
      this.cam.quaternion.copy(oldQuat);
      this.sky.intensity = oldSky;
      this.marks.visible = true;
      this.r.setPixelRatio(ratio);
      this.r.setSize(ow / ratio, oh / ratio, false);
      this.cam.aspect = ow / oh;
      this.cam.updateProjectionMatrix();
      this.size();
    }
  }
  /** Đưa một góc máy tuỳ chỉnh ra khung nhìn 3D chính để người dùng xem hoặc xoay thêm bằng tay. */
  applyShot(camSpec) {
    if (!camSpec || !camSpec.pos || !camSpec.target) return;
    this.stopWalk();
    this.auto = null;
    this.cam.clearViewOffset();
    this.cam.fov = Math.max(22, Math.min(72, lensToFov(camSpec.lensMm)));
    this.cam.position.set(camSpec.pos[0], camSpec.pos[1], camSpec.pos[2]);
    this.ctl.target.set(camSpec.target[0], camSpec.target[1], camSpec.target[2]);
    this.cam.updateProjectionMatrix();
    this.ctl.update();
    this.draw();
  }
  dispose() {
    if (this._disposed) return;
    this._disposed = true;
    this._bindMats(null);
    this._ro?.disconnect();
    this._ro = null;
    for (const b of this.rooms.values()) { this.scene.remove(b.root); dispose(b.root); }
    this.rooms.clear();
    for (const it of this.items.values()) { this.scene.remove(it.g); dispose(it.g); }
    this.items.clear();
    for (const m of [...this.marks.children]) {
      this.marks.remove(m);
      m.geometry?.dispose?.();
      if (Array.isArray(m.material)) m.material.forEach(q => q?.dispose?.());
      else m.material?.dispose?.();
    }
    this._envRT?.dispose();
    this._envRT = null;
    this.scene.environment = null;
    this.ctl?.dispose?.();
    this.r?.dispose?.();
  }
}

/** Ảnh nhỏ cho thư viện, dùng chung một bộ dựng hình. */
export class Thumbs {
  constructor(mats) {
    this.mats = mats; this.r = new WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true }); this.r.setSize(176, 132, false); this.r.toneMapping = NeutralToneMapping; this.r.toneMappingExposure = 0.86;
    this.scene = new Scene();
    const pm = new PMREMGenerator(this.r), env = new RoomEnvironment();
    this._envRT = pm.fromScene(env, 0.04);
    this.scene.environment = this._envRT.texture;
    this.scene.environmentIntensity = 0.7;
    env.dispose(); pm.dispose();
    const s = new DirectionalLight('#fff9f0', 1.5); s.position.set(-2, 4, 3); this.scene.add(s, new HemisphereLight('#ffffff', '#c9b9a0', 0.9));
    this.cam = new PerspectiveCamera(26, 4 / 3, 0.01, 100);
  }
  make(prims, o) {
    const g = build(prims, o, this.mats, false); this.scene.add(g);
    const w = o.w * M, h = top({ ...o, z: 0 }) * M, d = depth(o) * M, c = new Vector3(0, h / 2, 0), pts = [];
    for (const x of [-w / 2, w / 2]) for (const y of [0, h]) for (const z of [-d / 2, d / 2]) pts.push(new Vector3(x, y, z));
    frame(this.cam, c, new Vector3(o.corner ? 0.9 : -0.55, o.corner ? 0.7 : 0.42, 1).normalize(), pts, 0.94);
    this.r.render(this.scene, this.cam); restoreSceneEnv(this.r, this.scene); const url = this.r.domElement.toDataURL('image/png');
    this.scene.remove(g); dispose(g); return url;
  }
  makeCombo(preview) {
    if (!preview?.length) return '';
    const root = new Group();
    let x0 = Infinity, x1 = -Infinity, z0 = Infinity, z1 = -Infinity, y0 = Infinity, y1 = -Infinity, angled = false;
    for (const pc of preview) {
      if (!pc.prims?.length) continue;
      const g = build(pc.prims, pc, this.mats, false);
      g.position.set(pc.dx * M, pc.z * M, pc.dy * M);
      g.rotation.y = -rad(pc.rot || 0);
      root.add(g);
      const r = rad(pc.rot || 0), sn = Math.abs(Math.sin(r)), cs = Math.abs(Math.cos(r));
      const hw = (pc.w * cs + depth(pc) * sn) / 2 * M, hd = (pc.w * sn + depth(pc) * cs) / 2 * M;
      x0 = Math.min(x0, pc.dx * M - hw); x1 = Math.max(x1, pc.dx * M + hw);
      z0 = Math.min(z0, pc.dy * M - hd); z1 = Math.max(z1, pc.dy * M + hd);
      y0 = Math.min(y0, pc.z * M); y1 = Math.max(y1, top(pc) * M);
      if (Math.abs(pc.rot || 0) > 10 || Math.abs(pc.dy || 0) > 350) angled = true;
    }
    if (!root.children.length) return '';
    this.scene.add(root);
    const c = new Vector3((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), pts = [];
    for (const x of [x0, x1]) for (const y of [y0, y1]) for (const z of [z0, z1]) pts.push(new Vector3(x, y, z));
    frame(this.cam, c, new Vector3(angled ? 0.62 : -0.48, angled ? 0.58 : 0.44, 1).normalize(), pts, 0.92);
    this.r.render(this.scene, this.cam); restoreSceneEnv(this.r, this.scene); const url = this.r.domElement.toDataURL('image/png');
    this.scene.remove(root); dispose(root); return url;
  }
  free() { this._envRT?.dispose(); this._envRT = null; this.scene.environment = null; this.r.dispose(); this.r.forceContextLoss(); }
}

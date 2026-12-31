// Mặt bằng 2D: vẽ và thao tác trên canvas. Đơn vị là mm, chỉ đổi sang điểm ảnh khi vẽ.
import { flatten } from './panel.js';
import { walls, segs, poly, outer, bounds, corners, depth, top, toPlan, toLocal, labelPoint, snapRoom, arcInfo, arcPts, freeze, pushWall, slideWall, alignWall, attached, moveCorner, moveEnd, setArc, clear, scan, near as onLine, inPoly, edgeDist, gaps, chainPoints, fmt, clamp, rad, hosts, freePoly, level, blocks, cargo, tray, osnap, anchors, arm, cutCorner, outlineLocal, roomAt } from './geom.js';

const INK = '#2b2621', OAK = '#c4622d', WALL = '#4b443c', PAPER = '#fdfcfa';
const KEYS = {
  taynam: '#4a4541', inox: '#cfd2d4', inoxtoi: '#8a8e91', inoxxam: '#686d73', vang: '#cfa96c', denmo: '#2a2b2f', nem: '#f6f3ec', goi: '#ffffff', goi2: '#a07c5e', da: '#eceae5', go: '#7d5a40', den: '#3a3a3c', trang: '#f6f5f2', xamtoi: '#5b5d60', su: '#fbfbf9', suto: '#e5e4df',
  kinhden: '#1d1f22', vachbep: '#c3c4c5', man: '#1b222c', guong: '#dfe7ea', la: '#5d8450', la2: '#7ba362', dat: '#4d4033', than: '#7d6a4e', densang: '#fff1cf', ledam: '#ffeab8', chaoden: '#f3e7cf', nuoc: '#cfe7ec', vairem: '#e4dac8', tuong: '#b3a99b', tranh: '#c98d5e', may: '#dcc598', chai: '#3f5a49',
};
const BLUE = '#3f6f8f';
/** Góc chữ dọc theo hướng `u`, luôn đọc xuôi. */
const flat = u => { const a = Math.atan2(u[1], u[0]); return a > Math.PI / 2 + 0.01 || a <= -Math.PI / 2 + 0.01 ? a + Math.PI : a; };
const FAINT = new Set(['den-tha', 'den-op', 'quat-tran', 'den-tuong', 'dieu-hoa', 'binh-nong-lanh', 'dam', 'rem', 'hut-mui', 'hut-mui-am', 'hut-mui-kinh-vat', 'hut-mui-kinh-cong']);
const DEF_HEX = '#f5f4f0', DEF_FLOOR_HEX = '#e4dccf';
const trimStr = v => (typeof v === 'string' ? v.trim() : '');
const own = (o, k) => (o && typeof k === 'string' && Object.prototype.hasOwnProperty.call(o, k) ? o[k] : undefined);
const aliasOf = (aliases, k) => {
  if (!aliases || typeof k !== 'string' || !k) return undefined;
  if (aliases instanceof Map) return trimStr(aliases.get(k)) || undefined;
  if (typeof aliases === 'object') return trimStr(own(aliases, k)) || undefined;
  return undefined;
};
const HEX_CSS_RE = /^#(?:[0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})$/i;
const hexOf = v => {
  if (Array.isArray(v)) return typeof v[2] === 'string' && HEX_CSS_RE.test(v[2].trim()) ? v[2].trim() : null;
  if (v && typeof v === 'object') return typeof v.hex === 'string' && HEX_CSS_RE.test(v.hex.trim()) ? v.hex.trim() : null;
  if (typeof v === 'string' && HEX_CSS_RE.test(v.trim())) return v.trim();
  return null;
};
const getFinish = (f, k) => {
  if (!f || typeof k !== 'string' || !k) return undefined;
  if (f instanceof Map) return f.get(k);
  if (Array.isArray(f)) return f.find(q => Array.isArray(q) && q[0] === k);
  return undefined;
};
const firstFinish = f => {
  if (!f) return undefined;
  if (f instanceof Map) return f.values().next().value;
  if (Array.isArray(f)) return f[0];
  return undefined;
};

export class Plan {
  constructor(el, st) {
    this.el = el; this.st = st; this.s = 0.08; this.ox = 60; this.oy = 60; this.boxes = []; this.tool = null; this.dims = true; this.magnet = true; this.keep = true; this.mark = null;
    this.ptr(); new ResizeObserver(() => this.size()).observe(el.parentElement);
  }
  size() {
    const b = this.el.parentElement.getBoundingClientRect();
    if (b.width < 2 || b.height < 2) return;
    const first = !this.w; if (!first) { this.ox += (b.width - this.w) / 2; this.oy += (b.height - this.h) / 2; } this.w = b.width; this.h = b.height; this.r = Math.min(devicePixelRatio || 1, 2);
    this.el.width = Math.round(b.width * this.r); this.el.height = Math.round(b.height * this.r);
    if (first) this.fit(); else if (this.auto) this.fit(this.auto); else this.draw(); // chưa ai thu phóng thì giữ vừa khung
  }
  X(x) { return x * this.s + this.ox; } Y(y) { return y * this.s + this.oy; }
  at(e) { const b = this.el.getBoundingClientRect(); return [(e.clientX - b.left - this.ox) / this.s, (e.clientY - b.top - this.oy) / this.s]; }
  px(e) { const b = this.el.getBoundingClientRect(); return [e.clientX - b.left, e.clientY - b.top]; }
  extent() {
    if (this.st.focus?.bounds) { const b = this.st.focus.bounds; return [b[0] - 250, b[1] - 250, b[2] + 250, b[3] + 250]; }
    const d = this.st.d, p = d.rooms.flatMap(r => outer(r)).concat(d.walls.flatMap(w => freePoly(d, w)), d.objects.flatMap(corners));
    return p.length ? bounds(p) : [-300, -300, 6000, 4500];
  }
  fit(b = this.extent()) {
    if (!this.w) return;
    const m = Math.min(46, this.w * 0.08); this.auto = b;
    this.s = clamp(Math.min((this.w - 2 * m) / Math.max(500, b[2] - b[0]), (this.h - 2 * m) / Math.max(500, b[3] - b[1])), 0.004, 0.6);
    this.ox = this.w / 2 - (b[0] + b[2]) / 2 * this.s; this.oy = this.h / 2 - (b[1] + b[3]) / 2 * this.s; this.draw();
  }
  zoom(k, cx = this.w / 2, cy = this.h / 2) { this.auto = null; const n = clamp(this.s * k, 0.004, 1.2), q = n / this.s; this.ox = cx - (cx - this.ox) * q; this.oy = cy - (cy - this.oy) * q; this.s = n; this.draw(); }
  draw() { if (!this.wait) { this.wait = true; requestAnimationFrame(() => { this.wait = false; if (this.w && this.el.offsetParent) this.paint(this.el.getContext('2d'), this.r); }); } }

  path(g, pts, close = true) { g.beginPath(); pts.forEach((p, i) => g[i ? 'lineTo' : 'moveTo'](this.X(p[0]), this.Y(p[1]))); if (close) g.closePath(); }
  paint(g, ratio, clean = false) {
    const { d, mats } = this.st, sel = clean ? null : this.st.sel, F = clean ? null : this.st.focus, w = this.w, h = this.h;
    g.setTransform(ratio, 0, 0, ratio, 0, 0); g.clearRect(0, 0, w, h); g.fillStyle = clean ? '#fff' : '#f6f5f2'; g.fillRect(0, 0, w, h);
    this.boxes = []; g.lineJoin = 'round';
    if (!clean) this.grid(g);
    // Phòng con vẽ sau phòng bao ngoài; cùng lớp thì vẽ hết tường rồi mới tới sàn.
    const lv = d.rooms.map(r => level(d, r));
    for (let k = 0; k <= Math.max(0, ...lv); k++) { const list = d.rooms.filter((_, i) => lv[i] === k);
    for (const r of list) { const o = outer(r); g.fillStyle = WALL; const q = poly(r); q.forEach((_, i) => { const j = (i + 1) % q.length; this.path(g, [q[i], q[j], o[j], o[i]]); g.fill(); g.strokeStyle = WALL; g.lineWidth = 0.6; g.stroke(); }); }
    for (const r of list) {
      const fl = mats?.fl;
      const f = (fl instanceof Map ? (fl.get(r.floor) || fl.values().next().value) : Array.isArray(fl) ? (fl.find(q => Array.isArray(q) && q[0] === r.floor) || fl[0]) : null);
      this.path(g, poly(r)); g.fillStyle = PAPER; g.fill(); g.globalAlpha = 0.32; g.fillStyle = hexOf(f) || DEF_FLOOR_HEX; g.fill(); g.globalAlpha = 1;
      if (sel?.type === 'room' && sel.id === r.id) { g.globalAlpha = 0.12; g.fillStyle = OAK; g.fill(); g.globalAlpha = 1; }
      const t = tray(r); if (t) { this.path(g, t); g.strokeStyle = '#a2907b'; g.lineWidth = 1; g.setLineDash([7, 4]); g.stroke(); g.setLineDash([]); }
    } }
    for (const w of d.walls) {
      const on = sel?.type === 'free' && sel.id === w.id, r = roomAt(d, (w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2);
      // Tường lửng không chạm trần vẽ nhạt hơn.
      this.path(g, freePoly(d, w)); g.fillStyle = r && w.h < r.h - 5 ? '#a0968a' : WALL; g.fill(); if (on) { g.strokeStyle = OAK; g.lineWidth = 2.5; g.stroke(); }
    }
    for (const r of hosts(d)) this.openings(g, r, sel);
    if (sel?.type === 'wall') { const r = d.rooms.find(q => q.id === sel.id), q = r ? segs(r).filter(w => w.i === sel.wall) : []; if (q.length) { this.path(g, [q[0].a, ...q.map(w => w.b)], false); g.strokeStyle = OAK; g.lineWidth = 5; g.stroke(); } }
    const bad = new Set(clean ? [] : this.st.badIds());
    const list = [...d.objects].sort((a, b) => (a.kind === 'tham' ? -1 : top(a)) - (b.kind === 'tham' ? -1 : top(b)));
    for (const o of list) this.object(g, o, bad.has(o.id));
    // Khi bật Chế độ thiết kế riêng từng phòng: làm mờ dịu mọi khu vực nằm ngoài phòng đang chọn.
    if (F?.poly?.length >= 3) {
      g.save();
      g.beginPath();
      g.rect(0, 0, w, h);
      F.poly.forEach((pt, idx) => g[idx ? 'lineTo' : 'moveTo'](this.X(pt[0]), this.Y(pt[1])));
      g.closePath();
      g.fillStyle = 'rgba(246, 245, 242, 0.74)';
      g.fill('evenodd');
      g.beginPath();
      F.poly.forEach((pt, idx) => g[idx ? 'lineTo' : 'moveTo'](this.X(pt[0]), this.Y(pt[1])));
      g.closePath();
      g.strokeStyle = OAK; g.lineWidth = 2; g.setLineDash([7, 4]); g.stroke(); g.setLineDash([]);
      g.restore();
    }
    const notes = this.dims && sel?.type !== 'object' ? this.clearDims(g, sel, clean) : null; // nét DIM nằm dưới mọi nhãn chữ
    if (F?.kind === 'zone') {
      const [zx, zy] = labelPoint({ pts: F.poly });
      this.text(g, F.name, this.X(zx), this.Y(zy) - 8, { size: 13, bold: true, bg: 'rgba(253,252,250,.88)', fg: '#a04012' });
      this.text(g, F.area + ' m²', this.X(zx), this.Y(zy) + 9, { size: 11.5, fg: '#5c544b', bg: 'rgba(253,252,250,.88)' });
    } else {
      for (const r of d.rooms) if (!F || r.id === F.roomId) this.roomName(g, r, sel);
    }
    if (sel?.type === 'object') { const o = this.st.picked(); if (o) this.selected(g, o); }
    else if (notes) { for (const r of hosts(d)) if (!F || r.id === F.roomId || r.a) this.wallDims(g, r, clean); notes.forEach(f => f()); }
    if (!clean) { this.handles(g, sel); this.toolGhost(g); }
  }
  grid(g) {
    const step = this.s * 1000 < 26 ? 5000 : 1000, x0 = Math.floor(-this.ox / this.s / step) * step, y0 = Math.floor(-this.oy / this.s / step) * step;
    g.strokeStyle = 'rgba(120,105,85,.09)'; g.lineWidth = 1; g.beginPath();
    for (let x = x0; this.X(x) < this.w; x += step) { g.moveTo(this.X(x), 0); g.lineTo(this.X(x), this.h); }
    for (let y = y0; this.Y(y) < this.h; y += step) { g.moveTo(0, this.Y(y)); g.lineTo(this.w, this.Y(y)); }
    g.stroke();
  }
  openings(g, r, sel) {
    walls(r).forEach(w => r.openings.filter(o => o.wall === w.i).forEach(o => {
      const P = (s, k) => [w.a[0] + w.u[0] * s - w.n[0] * k, w.a[1] + w.u[1] * s - w.n[1] * k], t = w.thick, a = o.at, b = o.at + o.w, on = sel?.type === 'opening' && sel.id === o.id;
      this.path(g, [P(a, -2), P(b, -2), P(b, t + 2), P(a, t + 2)]); g.fillStyle = on ? '#f3d9c6' : PAPER; g.fill(); g.strokeStyle = on ? OAK : WALL; g.lineWidth = on ? 2 : 1; g.stroke();
      const line = (p, q, lw = 1) => { this.path(g, [p, q], false); g.lineWidth = lw; g.stroke(); };
      if (o.kind === 'di') {
        const two = o.leaves > 1, k = o.out ? t : 0, dir = o.out ? 1 : -1, L = two ? o.w / 2 : o.w;
        for (const right of two ? [false, true] : [o.flip]) {
        const hinge = right ? b : a, H = P(hinge, k), T = P(hinge, k + dir * L), E = P(right ? b - L : a + L, k);
        line(H, T, 2.2);
        const a0 = Math.atan2(T[1] - H[1], T[0] - H[0]), a1 = Math.atan2(E[1] - H[1], E[0] - H[0]); let df = a1 - a0; while (df > Math.PI) df -= 2 * Math.PI; while (df < -Math.PI) df += 2 * Math.PI;
        g.beginPath(); g.arc(this.X(H[0]), this.Y(H[1]), L * this.s, a0, a1, df < 0); g.lineWidth = 0.8; g.setLineDash([4, 3]); g.stroke(); g.setLineDash([]); }
      } else if (o.kind === 'lua') { const n = Math.max(2, o.leaves || 2), p = o.w / n, e = o.w * 0.02; for (let i = 0; i < n; i++) line(P(a + p * i - (i ? e : 0), t * (i % 2 ? 0.62 : 0.38)), P(a + p * (i + 1) + (i < n - 1 ? e : 0), t * (i % 2 ? 0.62 : 0.38)), 2.2); }
      else if (o.kind === 'so') { line(P(a, t * 0.35), P(b, t * 0.35)); line(P(a, t * 0.65), P(b, t * 0.65)); }
    }));
  }
  resolveColor(raw) {
    const st = this.st || {}, mats = st.mats;
    const f = mats?.f ?? st.finishes;
    const aliases = st.colorAliases ?? st.aliases ?? mats?.aliases;
    const defW = trimStr(typeof st.defaultWhite === 'function' ? st.defaultWhite() : st.defaultWhite) || trimStr(mats?.defaultWhite) || 'ac-101sh';
    const k = typeof raw === 'string' ? raw.trim() : '';
    // 1. Exact finish match (preserves customized legacy colors retained in DB)
    const exact = getFinish(f, k);
    const eh = hexOf(exact);
    if (eh) return eh;
    // 2. Explicit alias lookup on st / mats (supports Map or plain Object, prototype-safe)
    const mapped = aliasOf(aliases, k);
    if (mapped) {
      const hh = hexOf(getFinish(f, mapped));
      if (hh) return hh;
    }
    // 3. Context resolveColor(k) hook (supports tuple, { hex }, hex string, or canonical ID)
    if (typeof st.resolveColor === 'function') {
      const rc = st.resolveColor(k || defW);
      const rh = hexOf(rc) || (typeof rc === 'string' ? hexOf(getFinish(f, rc.trim())) : null);
      if (rh) return rh;
    }
    // 4. Materials.resolve(k) (handles built-in fallback aliases + defaultWhite chain)
    if (typeof mats?.resolve === 'function') {
      const mh = hexOf(mats.resolve(k || defW));
      if (mh) return mh;
    }
    // 5. Fallback chain: defaultWhite -> alias(defaultWhite) -> 'ac-101sh' -> 'trang' -> first finish -> '#f5f4f0'
    const dwMapped = aliasOf(aliases, defW);
    for (const cand of [defW, dwMapped || '', 'ac-101sh', 'trang']) {
      const h = hexOf(getFinish(f, cand));
      if (h) return h;
    }
    return hexOf(firstFinish(f)) || DEF_HEX;
  }
  color(key, o) {
    if (typeof key === 'string') {
      const at = key.indexOf('@');
      if (at > 0) return this.resolveColor(key.slice(at + 1));
    }
    const defW = trimStr(typeof this.st?.defaultWhite === 'function' ? this.st.defaultWhite() : this.st?.defaultWhite) || trimStr(this.st?.mats?.defaultWhite) || 'ac-101sh';
    if (key === 'canh' || key === 'chinh') return this.resolveColor(o?.color);
    if (key === 'thung' || key === 'hau') return this.resolveColor(o?.color2 || defW);
    if (key === 'kinh' || key === 'kinhmau') return '#cfe3e2';
    return own(KEYS, key) || '#cccccc';
  }
  object(g, o, bad) {
    const { prims, from } = this.st.shape(o), high = o.kind === 'sp' ? o.z >= 1100 : FAINT.has(o.kind);
    g.save(); g.translate(this.X(o.x), this.Y(o.y)); g.rotate(rad(o.rot)); g.scale(this.s, this.s);
    const W = o.w, D = depth(o), lw = 1 / this.s;
    g.globalAlpha = high ? 0.42 : 1;
    if (prims) {
      const kx = W / from[0], kz = D / Math.max(from[1], 8);
      for (const p of [...prims].sort((a, b) => a.o[1] + a.d[1] - b.o[1] - b.d[1])) {
        if (p.v && p.v[0] === 2 && p.o[1] + p.d[1] < o.h - 40) continue;
        const x = p.o[0] * kx - W / 2, z = p.o[2] * kz - D / 2, w = p.d[0] * kx, dd = p.d[2] * kz;
        if (Math.min(w, dd) * this.s < 0.4) continue;
        g.beginPath();
        // Đợt, đáy, nóc có biên dạng: vẽ đúng đường cong của tấm.
        if (p.s && !p.s[1].includes(1) && p.s[0].o) { const [a] = p.s[1]; for (const [i, q] of flatten(p.s[0].o).entries()) { const v = [q[0] / 10, q[1] / 10]; if (a) v.reverse(); g[i ? 'lineTo' : 'moveTo'](x + v[0] * kx, z + v[1] * kz); } g.closePath(); }
        else if (p.t?.[0] === 1) { const [, m, n, deg] = p.t, t = rad(-deg / 100), c = Math.cos(t), s = Math.sin(t); [[p.o[0], p.o[2]], [p.o[0] + p.d[0], p.o[2]], [p.o[0] + p.d[0], p.o[2] + p.d[2]], [p.o[0], p.o[2] + p.d[2]]].forEach(([a, b], i) => g[i ? 'lineTo' : 'moveTo']((m + (a - m) * c - (b - n) * s) * kx - W / 2, (n + (a - m) * s + (b - n) * c) * kz - D / 2)); g.closePath(); }
        else if (p.k === 'y' || p.k === 'c' || p.k === 'e') g.ellipse(x + w / 2, z + dd / 2, w / 2, dd / 2, 0, 0, 7);
        else if (p.k === 'r') g.roundRect(x, z, w, dd, Math.min(p.r || 10, w / 2, dd / 2)); else g.rect(x, z, w, dd);
        const mk = p.c && (p.m === 'canh' || p.m === 'thung' || p.m === 'hau') ? `${p.m}@${p.c}` : p.m;
        g.fillStyle = this.color(mk, o); g.fill(); g.strokeStyle = 'rgba(43,38,33,.42)'; g.lineWidth = lw * 0.7; g.stroke();
      }
    }
    g.globalAlpha = 1;
    const L = outlineLocal(o), line = (pts, shut) => { g.beginPath(); pts.forEach((p, i) => g[i ? 'lineTo' : 'moveTo'](...p)); if (shut) g.closePath(); };
    if (o.stone) { g.fillStyle = 'rgba(238,236,231,.93)'; line(L, true); g.fill(); }
    if (o.kind === 'sp' || !prims) {
      g.strokeStyle = bad ? '#c4301c' : INK; g.lineWidth = lw * (bad ? 2.4 : 1.2); if (high) g.setLineDash([6 * lw, 4 * lw]);
      line(L, true); g.stroke();
      if (high && L.length > 4) { g.lineWidth = lw * 0.7; line([L[0], L[3]]); g.stroke(); }
      else if (high) { g.lineWidth = lw * 0.7; g.beginPath(); g.moveTo(-W / 2, -D / 2); g.lineTo(W / 2, D / 2); g.moveTo(W / 2, -D / 2); g.lineTo(-W / 2, D / 2); g.stroke(); }
      g.setLineDash([]);
      this.bays(g, o, lw);
      // Vạch đậm = mặt trước, nơi mở cánh.
      if (o.kind === 'sp' && D > 100) { g.strokeStyle = INK; g.lineWidth = lw * 2.6; line(L.slice(2, L.length > 5 ? 5 : 4)); g.stroke(); }
    } else if (bad) { g.strokeStyle = '#c4301c'; g.lineWidth = lw * 2; g.strokeRect(-W / 2, -D / 2, W, D); }
    g.restore();
  }
  /** Vách chia khoang, góc khuất, nẹp bù và khoang đang chọn. */
  bays(g, o, lw) {
    const l = this.st.layOf?.(o); if (!l?.lay) return; const W = o.w, D = depth(o), e = l.ends, sel = this.st.bayOf?.(o);
    if (sel && l.lay.bays[sel.i]) { const b = l.lay.bays[sel.i]; g.fillStyle = 'rgba(29,111,165,.28)'; g.fillRect(b.x - W / 2, -D / 2, b.w, D); }
    g.strokeStyle = 'rgba(43,38,33,.5)'; g.lineWidth = lw * 0.8; g.beginPath();
    for (const b of l.lay.bays.slice(1)) { g.moveTo(b.bx - W / 2, -D / 2); g.lineTo(b.bx - W / 2, D / 2); }
    g.stroke();
    e.forEach((q, k) => {
      const at = v => (k ? W / 2 - v : v - W / 2);
      if (q.blind) { g.beginPath(); g.moveTo(at(0), D / 2); g.lineTo(at(q.blind), -D / 2); g.moveTo(at(0), -D / 2); g.lineTo(at(q.blind), D / 2); g.stroke(); }
      if (q.filler) { g.fillStyle = OAK; const a = at(q.blind), b = at(q.blind + q.filler); g.fillRect(Math.min(a, b), D / 2 - 22, Math.abs(b - a), 22); }
    });
  }
  text(g, t, x, y, { size = 12, bold, bg, fg = INK, angle = 0, hit } = {}) {
    g.font = `${bold ? 600 : 400} ${size}px "Segoe UI", system-ui, "Noto Sans", sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle';
    const w = g.measureText(t).width + 10, h = size + 7;
    g.save(); g.translate(x, y); g.rotate(angle);
    if (bg) { g.fillStyle = bg; g.beginPath(); g.roundRect(-w / 2, -h / 2, w, h, 4); g.fill(); }
    g.fillStyle = fg; g.fillText(t, 0, 0.5); g.restore();
    if (hit) this.boxes.push({ x, y, w, h, angle, ...hit });
    return w;
  }
  roomName(g, r, sel) {
    const [x, y] = labelPoint(r, blocks(this.st.d, r)), i = this.st.info?.rooms[r.id], b = bounds(poly(r)), room = (b[2] - b[0]) * this.s;
    if (room < 40) return;
    const f = sel?.type === 'object' ? 0.35 : 1, free = Math.max(24, room - (this.dims && f === 1 ? 42 : 10)); g.globalAlpha = f;
    let name = r.name || 'Phòng', sz = 13;
    for (const s of [13, 11.5, 10.5]) {
      sz = s;
      g.font = `600 ${sz}px "Segoe UI", system-ui, "Noto Sans", sans-serif`;
      if (g.measureText(name).width <= free) break;
    }
    if (g.measureText(name).width > free) { while (name.length > 2 && g.measureText(name + '…').width > free) name = name.slice(0, -1); name = name.trimEnd() + '…'; }
    if (free > 22) this.text(g, name, this.X(x), this.Y(y) - 8, { size: sz, bold: true, bg: 'rgba(253,252,250,.85)', hit: { act: 'room', r } });
    if (i && free > 38) this.text(g, i.area + ' m²', this.X(x), this.Y(y) + 9, { size: Math.min(11.5, sz), fg: '#5c544b', bg: 'rgba(253,252,250,.85)' });
    g.globalAlpha = 1;
  }
  wallDims(g, r, clean) {
    const ws = walls(r), b = r.pts ? bounds(r.pts) : null, tight = ws.length === 4 && Math.min(b[2] - b[0], b[3] - b[1]) * this.s < 120;
    for (const w of ws) {
      if (w.arc) { // Tường cong: ghi chiều dài cung và bán kính, đặt cạnh đỉnh cung.
        const k = arcInfo(w.a, w.b, w.arc); if (k.len * this.s < 90) continue;
        const q = arcPts(w.a, w.b, w.arc), c = q[Math.round(q.length * 0.24)], R = Math.abs(k.r), n = [(c[0] - k.o[0]) / R, (c[1] - k.o[1]) / R], off = (r.a ? (Math.sign(w.arc) > 0 ? 0 : w.thick) : w.thick) + 14 / this.s; // phía lồi, lệch khỏi đỉnh cung để chừa chỗ cho DIM
        this.text(g, `${fmt(k.len)} · R ${fmt(R)}`, this.X(c[0] + n[0] * off), this.Y(c[1] + n[1] * off), { size: 12, angle: flat([-n[1], n[0]]), bg: 'rgba(255,255,255,.9)', fg: '#6f4628', bold: true, hit: { act: 'radius', r, i: w.i, v: Math.round(R) } }); continue;
      }
      // Phòng hẹp trên màn hình: hai cạnh kề là đủ, chừa chỗ cho tên phòng.
      const px = w.len * this.s; if (px < 58 || (tight && w.i > 1)) continue;
      const a = flat(w.u), x = this.X(w.a[0] + w.u[0] * w.len / 2) + w.n[0] * 13,
        y = this.Y(w.a[1] + w.u[1] * w.len / 2) + w.n[1] * 13;
      this.text(g, fmt(w.len), x, y, { size: 12, angle: a, bg: clean ? 'rgba(255,255,255,.85)' : 'rgba(255,255,255,.9)', fg: '#6f4628', bold: true, hit: { act: r.a ? 'flen' : 'len', r, i: w.i, v: Math.round(w.len) } });
    }
  }
  /** DIM thông thủy từ mỗi vách tới tường đối diện ở hai phía; tường đang chọn vẽ trước để số đo thuộc về nó. */
  clearDims(g, sel, clean) {
    const d = this.st.d, list = d.walls.map(r => ({ r, i: 0 })), all = scan(d), seen = new Set(), notes = [], on = sel?.type === 'free' ? list.find(q => q.r.id === sel.id) : sel?.type === 'wall' && d.rooms.some(r => r.id === sel.id) ? { r: d.rooms.find(r => r.id === sel.id), i: sel.wall } : null;
    if (on) list.unshift(on);
    for (const { r, i } of list) {
      const mine = !!on && r === on.r, c = clear(d, r, i, all);
      for (const side of ['front', 'back']) {
        const m = c[side]; if (!m || m.v * this.s < (mine ? 8 : 30)) continue;
        const key = [m.p, m.q].map(p => p.map(v => Math.round(v / 5)).join()).sort().join('|'); if (seen.has(key)) continue; seen.add(key);
        const u = [(m.q[0] - m.p[0]) / m.v, (m.q[1] - m.p[1]) / m.v], x0 = this.X(m.p[0]), y0 = this.Y(m.p[1]), x1 = this.X(m.q[0]), y1 = this.Y(m.q[1]);
        g.strokeStyle = mine ? BLUE : 'rgba(63,111,143,.6)'; g.lineWidth = mine ? 1.6 : 1; g.beginPath(); g.moveTo(x0, y0); g.lineTo(x1, y1);
        for (const [x, y] of [[x0, y0], [x1, y1]]) { g.moveTo(x - u[1] * 6, y + u[0] * 6); g.lineTo(x + u[1] * 6, y - u[0] * 6); g.moveTo(x - (u[0] - u[1]) * 4, y - (u[1] + u[0]) * 4); g.lineTo(x + (u[0] - u[1]) * 4, y + (u[1] + u[0]) * 4); }
        g.stroke();
        // Tên phòng nằm giữa phòng: số đo lùi về phía tường khi bị trùng.
        notes.push(() => { const px = m.v * this.s, t = fmt(m.v); let k = 0.5; for (const q of [0.5, 0.3, 0.7, 0.18, 0.82]) { const x = x0 + (x1 - x0) * q, y = y0 + (y1 - y0) * q; if (!this.boxes.some(b => { const c = Math.abs(Math.cos(b.angle)), n = Math.abs(Math.sin(b.angle)); return Math.abs(b.x - x) < (b.w * c + b.h * n) / 2 + 11 + 12 * Math.abs(u[0]) && Math.abs(b.y - y) < (b.w * n + b.h * c) / 2 + 11 + 12 * Math.abs(u[1]); })) { k = q; break; } }
        const off = px < 46 ? 16 : 0;
        this.text(g, t, x0 + (x1 - x0) * k - Math.abs(u[1]) * -off, y0 + (y1 - y0) * k - Math.abs(u[0]) * off, { size: 12, bold: true, angle: off ? 0 : flat(u), bg: clean ? '#fff' : mine ? '#d8e9f4' : '#e8f1f7', fg: '#25506b', hit: { act: 'clear', side, r, i, v: Math.round(m.v) } }); });
      }
    }
    if (on && !clean) { // Bề dày của tường đang chọn, bấm vào để đổi.
      const w = walls(on.r)[on.i]; if (!w || w.len * this.s < 70) return notes;
      const k = w.arc ? arcInfo(w.a, w.b, w.arc).apex : [w.a[0] + w.u[0] * w.len * 0.8, w.a[1] + w.u[1] * w.len * 0.8], out = w.thick + 13 / this.s;
      notes.push(() => this.text(g, `Dày ${fmt(w.thick)}`, this.X(k[0] - w.n[0] * out), this.Y(k[1] - w.n[1] * out), { size: 11, bold: true, angle: flat(w.u), bg: OAK, fg: '#fff', hit: { act: 'thick', r: on.r, i: on.i, v: w.thick } }));
    }
    return notes;
  }
  /** Khoảng cách trái / phải và kích thước của vật đang chọn. */
  selected(g, o) {
    if (o.group) {
      g.save(); g.strokeStyle = '#9c7858'; g.lineWidth = 1.6; g.setLineDash([6, 4]);
      for (const peer of this.st.groupPeers?.(o) || []) if (peer !== o) { this.path(g, outlineLocal(peer).map(p => toPlan(peer, ...p))); g.stroke(); }
      g.restore();
    }
    g.strokeStyle = OAK; g.lineWidth = 2; this.path(g, outlineLocal(o).map(p => toPlan(o, ...p))); g.stroke();
    const gp = gaps(this.st.d, o), dep = depth(o) / 2, a0 = rad(o.rot); let a = a0; a = Math.atan2(Math.sin(a), Math.cos(a)); if (a > Math.PI / 2 + 0.01 || a <= -Math.PI / 2 + 0.01) a += Math.PI;
    gp.forEach((v, k) => {
      if (!v || v * this.s < 5) return;
      const s = k ? 1 : -1, p = toPlan(o, s * o.w / 2, 0), q = toPlan(o, s * (o.w / 2 + v), 0);
      g.strokeStyle = '#3f6f8f'; g.lineWidth = 1.2; this.path(g, [p, q], false); g.stroke();
      for (const e of [p, q]) { g.beginPath(); g.arc(this.X(e[0]), this.Y(e[1]), 2.5, 0, 7); g.fillStyle = '#3f6f8f'; g.fill(); }
      const m = toPlan(o, s * (o.w / 2 + v / 2), 0);
      this.text(g, fmt(v), this.X(m[0]), this.Y(m[1]) - (Math.abs(Math.cos(a)) > 0.7 ? 11 : 0), { size: 12, bold: true, bg: '#e3eef5', fg: '#25506b', hit: { act: 'gap', side: k, v } });
    });
    const f = toPlan(o, 0, dep), n = [-Math.sin(a0), Math.cos(a0)];
    this.text(g, `${fmt(o.w)} × ${fmt(o.d)}`, this.X(f[0]) + n[0] * 64, this.Y(f[1]) + n[1] * 28, { size: 12, bold: true, bg: '#fff', fg: '#6f4628', hit: { act: 'size', v: o.w } });
  }
  spots(sel = this.st.sel) {
    const out = [], P = (x, y, k) => out.push({ x: this.X(x), y: this.Y(y), ...k });
    if (sel?.type === 'object') {
      const o = this.st.picked(); if (!o) return out;
      if (this.st.sizable(o)) for (const [side, x, z] of [['l', -o.w / 2, 0], ['r', o.w / 2, 0], ['f', arm(o) ? (arm(o) - o.w) / 2 : 0, depth(o) / 2]]) P(...toPlan(o, x, z), { side });
      const b = toPlan(o, 0, -depth(o) / 2), n = [Math.sin(rad(o.rot)), -Math.cos(rad(o.rot))]; out.push({ x: this.X(b[0]) + n[0] * 26, y: this.Y(b[1]) + n[1] * 26, turn: true, from: [this.X(b[0]), this.Y(b[1])] });
    } else if (sel?.type === 'room' || sel?.type === 'wall') { const r = this.st.d.rooms.find(q => q.id === sel.id); r?.pts.forEach((p, i) => P(...p, { corner: i, r })); if (r) for (const w of walls(r)) if (w.arc && (sel.type === 'room' || sel.wall === w.i)) P(...arcInfo(w.a, w.b, w.arc).apex, { bend: w.i, r }); }
    else if (sel?.type === 'free') { const w = this.st.d.walls.find(q => q.id === sel.id); if (w) { for (const end of ['a', 'b']) P(...w[end], { end, w }); if (w.arc) P(...arcInfo(w.a, w.b, w.arc).apex, { bend: 0, r: w }); } }
    else if (sel?.type === 'opening') { const [r, o] = this.st.opening(sel.id); if (o) { const w = walls(r)[o.wall]; for (const [e, t] of [[0, o.at], [1, o.at + o.w]]) P(w.a[0] + w.u[0] * t - w.n[0] * w.thick / 2, w.a[1] + w.u[1] * t - w.n[1] * w.thick / 2, { edge: e }); } }
    return out;
  }
  handles(g, sel) {
    for (const s of this.spots(sel)) {
      if (s.from) { g.strokeStyle = OAK; g.lineWidth = 1.5; g.beginPath(); g.moveTo(...s.from); g.lineTo(s.x, s.y); g.stroke(); }
      g.beginPath(); g.arc(s.x, s.y, s.turn ? 9 : 6.5, 0, 7); g.fillStyle = s.turn ? OAK : '#fff'; g.fill(); g.strokeStyle = OAK; g.lineWidth = 2; g.stroke();
      if (s.turn) { g.strokeStyle = '#fff'; g.lineWidth = 1.6; g.beginPath(); g.arc(s.x, s.y, 4.2, -0.6, 4.2); g.stroke(); }
    }
  }
  toolGhost(g) {
    const t = this.tool; if (!t) return;
    g.strokeStyle = OAK; g.lineWidth = 2.5;
    if (t.kind === 'rect' && t.a && t.b) {
      const [x0, y0, x1, y1] = bounds([t.a, t.b]); this.path(g, [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]); g.globalAlpha = 0.15; g.fillStyle = OAK; g.fill(); g.globalAlpha = 1; g.stroke();
      this.text(g, `${fmt(x1 - x0)} × ${fmt(y1 - y0)}`, this.X((x0 + x1) / 2), this.Y((y0 + y1) / 2), { size: 14, bold: true, bg: '#fff' });
    }
    if (t.kind === 'wall' && t.pts.length && t.next) {
      const p = t.pts.at(-1), q = t.next, n = Math.hypot(q[0] - p[0], q[1] - p[1]);
      if (t.end) { // Đang chọn độ cong của đoạn vừa vẽ.
        const k = arcInfo(p, t.end, t.bend || 1); g.globalAlpha = 0.45; g.fillStyle = OAK; this.path(g, freePoly({ walls: [] }, { a: p, b: t.end, thick: t.thick, arc: t.bend })); g.fill(); g.globalAlpha = 1;
        g.setLineDash([5, 4]); g.lineWidth = 1; this.path(g, [p, t.end], false); g.stroke(); g.setLineDash([]);
        this.text(g, t.bend ? `R ${fmt(Math.abs(k.r))} · dài ${fmt(k.len)}` : 'Tường thẳng', this.X(k.apex[0]), this.Y(k.apex[1]) - 18, { size: 13, bold: true, bg: '#fff', fg: '#6f4628' });
      } else if (n > 1) { g.globalAlpha = 0.45; g.fillStyle = OAK; this.path(g, freePoly({ walls: [] }, { a: p, b: q, thick: t.thick })); g.fill(); g.globalAlpha = 1; this.text(g, fmt(n), this.X((p[0] + q[0]) / 2), this.Y((p[1] + q[1]) / 2) - 16, { size: 13, bold: true, bg: '#fff', fg: '#6f4628' }); }
    }
    const chain = t.kind === 'draw' ? [...t.pts, ...(t.next ? [t.next] : [])] : t.kind === 'survey' ? chainPoints([0, 0], t.steps).map(p => [p[0] + t.at[0], p[1] + t.at[1]]) : [];
    if (chain.length) {
      if (chain.length > 1) { this.path(g, chain, false); g.stroke(); }
      for (let i = 0; i + 1 < chain.length; i++) { const [p, q] = [chain[i], chain[i + 1]], n = Math.hypot(q[0] - p[0], q[1] - p[1]); if (n * this.s > 20) this.text(g, fmt(n), this.X((p[0] + q[0]) / 2), this.Y((p[1] + q[1]) / 2), { size: 13, bold: true, bg: '#fff', fg: '#6f4628' }); }
      const e = chain.at(-1), f = chain[0], open = chain.length > 2 && Math.hypot(e[0] - f[0], e[1] - f[1]) > 1;
      if (open && t.kind === 'survey') { g.setLineDash([5, 5]); g.strokeStyle = '#c4301c'; g.lineWidth = 1.5; this.path(g, [e, f], false); g.stroke(); g.setLineDash([]); }
      for (const [p, c] of [[f, '#55604a'], [e, open ? '#c4301c' : '#55604a']]) { g.beginPath(); g.arc(this.X(p[0]), this.Y(p[1]), 6, 0, 7); g.fillStyle = c; g.fill(); }
    }
    this.snapMark(g);
  }
  /** Dấu bắt điểm: vuông = góc, tam giác = trung điểm, chéo = giao điểm, tròn = trên cạnh. */
  snapMark(g) {
    const m = this.mark; if (!m) return; const x = this.X(m.p[0]), y = this.Y(m.p[1]), k = 7;
    g.strokeStyle = '#1f7a4d'; g.lineWidth = 1; g.setLineDash([5, 4]); for (const a of m.guides || []) { g.beginPath(); g.moveTo(this.X(a[0]), this.Y(a[1])); g.lineTo(x, y); g.stroke(); } g.setLineDash([]);
    if (!m.sym) return;
    g.lineWidth = 2.4; g.beginPath();
    if (m.sym === 'end') g.rect(x - k, y - k, 2 * k, 2 * k); else if (m.sym === 'mid') { g.moveTo(x - k, y + k * 0.8); g.lineTo(x + k, y + k * 0.8); g.lineTo(x, y - k); g.closePath(); }
    else if (m.sym === 'x') { g.moveTo(x - k, y - k); g.lineTo(x + k, y + k); g.moveTo(x + k, y - k); g.lineTo(x - k, y + k); } else g.arc(x, y, k * 0.8, 0, 7);
    g.stroke(); this.text(g, m.label, x, y - 24, { size: 12, bold: true, bg: '#1f7a4d', fg: '#fff' });
  }

  // ----------------------------------------------------------- Thao tác
  hit(e) {
    const [x, y] = this.px(e), touch = e.pointerType === 'touch', near = touch ? 20 : 11, [mx, my] = this.at(e), d = this.st.d;
    const spot = this.spots().map(s => ({ s, r: Math.hypot(s.x - x, s.y - y) })).filter(q => q.r < near).sort((a, b) => a.r - b.r)[0];
    if (spot) return { spot: spot.s };
    for (const b of [...this.boxes].reverse()) { const c = Math.cos(b.angle), s = Math.sin(b.angle), dx = x - b.x, dy = y - b.y; if (Math.abs(dx * c + dy * s) < b.w / 2 + 2 && Math.abs(-dx * s + dy * c) < b.h / 2 + 2 && b.act !== 'room') return { box: b }; }
    // Bấm đúng thân tường thì ưu tiên tường, dù có đồ kê sát.
    const wall = d.walls.some(w => inPoly(freePoly(d, w), mx, my)) || d.rooms.some(r => segs(r).some(w => { const s = (mx - w.a[0]) * w.u[0] + (my - w.a[1]) * w.u[1], k = -((mx - w.a[0]) * w.n[0] + (my - w.a[1]) * w.n[1]); return s > 0 && s < w.len && k > 0 && k < w.thick; }));
    const inside = o => { if (cutCorner(o)) return inPoly(outlineLocal(o).map(p => toPlan(o, ...p)), mx, my); const [lx, lz] = toLocal(o, mx, my), m = wall ? 0 : 3 / this.s; const a = arm(o); return Math.abs(lx) < o.w / 2 + m && Math.abs(lz) < Math.max(depth(o) / 2 + m, wall ? 0 : 7 / this.s) && (!a || lx < a - o.w / 2 + m || lz < a - o.d / 2 + m); };
    const cur = this.st.picked(); if (cur && (!this.st.focus || this.st.inFocus(cur)) && inside(cur)) return { o: cur };
    const o = d.objects.filter(q => (!this.st.focus || this.st.inFocus(q)) && inside(q)).sort((a, b) => (b.kind === 'tham' ? -1 : top(b)) - (a.kind === 'tham' ? -1 : top(a)))[0];
    if (o) return { o };
    for (const r of hosts(d)) for (const w of walls(r)) {
      const s = (mx - w.a[0]) * w.u[0] + (my - w.a[1]) * w.u[1], k = -((mx - w.a[0]) * w.n[0] + (my - w.a[1]) * w.n[1]), m = 5 / this.s;
      const q = r.openings.find(q => q.wall === w.i && s > q.at && s < q.at + q.w && k > -m && k < w.thick + m); if (q) return { op: q, r };
    }
    const pad = (touch ? 12 : 5) / this.s, free = d.walls.map(w => { const q = freePoly(d, w); return { w, r: inPoly(q, mx, my) ? 0 : edgeDist(q, [mx, my]) }; }).filter(q => q.r < pad).sort((a, b) => a.r - b.r || (b.w.id === this.st.sel?.id) - (a.w.id === this.st.sel?.id))[0]?.w;
    if (free) return { free };
    let best = null;
    for (const r of d.rooms) for (const w of segs(r)) {
      const s = (mx - w.a[0]) * w.u[0] + (my - w.a[1]) * w.u[1], k = -((mx - w.a[0]) * w.n[0] + (my - w.a[1]) * w.n[1]), m = (touch ? 12 : 6) / this.s;
      if (s < 0 || s > w.len || k < -m || k > w.thick + m / 2) continue;
      const on = this.st.sel?.id === r.id ? -1e6 : 0, q = Math.abs(k) + on; if (!best || q < best.q) best = { q, wall: w.i, r };
    }
    if (best) return best;
    const b = this.boxes.find(b => b.act === 'room' && Math.abs(x - b.x) < b.w / 2 && Math.abs(y - b.y) < b.h);
    const r = b?.r || roomAt(d, mx, my);
    return r ? { room: r, name: !!b } : {};
  }
  ortho(p, q, e) { const s = v => Math.round(v / 10) * 10; if (e.shiftKey || !p) return q.map(s); const dx = Math.abs(q[0] - p[0]), dy = Math.abs(q[1] - p[1]); return dx > dy ? [s(q[0]), dy < dx * 0.3 ? p[1] : s(q[1])] : [dx < dy * 0.3 ? p[0] : s(q[0]), s(q[1])]; }
  ptr() {
    const el = this.el, st = this.st, fingers = new Map(); let act = null, pinch = null, held = 0;
    el.addEventListener('contextmenu', e => e.preventDefault());
    el.addEventListener('wheel', e => { e.preventDefault(); const [x, y] = this.px(e); this.zoom(Math.exp(-clamp(e.deltaY, -90, 90) * 0.0022), x, y); }, { passive: false });
    el.addEventListener('pointerdown', e => {
      fingers.set(e.pointerId, this.px(e)); el.setPointerCapture(e.pointerId);
      if (fingers.size === 2) { if (act?.moved && act.kind !== 'pan') st.commit(); act = null; const [a, b] = [...fingers.values()]; pinch = { r: Math.hypot(a[0] - b[0], a[1] - b[1]), c: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] }; return; }
      const [x, y] = this.px(e), p = this.at(e), t = this.tool;
      act = { x, y, p, kind: 'pan', ox: this.ox, oy: this.oy, button: e.button };
      clearTimeout(held); if (e.button) return;
      // Giữ ngón tay trên màn cảm ứng thay cho chuột phải.
      if (e.pointerType === 'touch') held = setTimeout(() => { if (act && !act.moved && fingers.size === 1) { act = null; this.menu(e); } }, 520);
      if (t?.kind === 'rect') { act.kind = 'rect'; t.a = this.snapTo(p, e).p; return; }
      if (t?.kind === 'draw' || t?.kind === 'wall') { act.kind = 'draw'; return; }
      const h = act.h = this.hit(e);
      if (h.spot?.side) Object.assign(act, { kind: 'size', o: st.picked() });
      else if (h.spot?.turn) Object.assign(act, { kind: 'turn', o: st.picked() });
      else if (h.spot?.corner !== undefined) Object.assign(act, { kind: 'corner', r: h.spot.r, i: h.spot.corner, undo: freeze(st.d), at: h.spot.r.pts[h.spot.corner] });
      else if (h.spot?.bend !== undefined) act.kind = 'bend';
      else if (h.spot?.edge !== undefined) act.kind = 'edge';
      else if (h.spot?.end) Object.assign(act, { kind: 'end', w: h.spot.w, undo: freeze(st.d), joined: this.joined(h.spot.w, h.spot.end) });
      else if (h.free && st.sel?.id === h.free.id) Object.assign(act, { kind: 'wall', r: h.free, i: 0, undo: freeze(st.d), alone: !attached(st.d, h.free) });
      else if (h.o) { Object.assign(act, { kind: 'move', o: h.o, off: [h.o.x - p[0], h.o.y - p[1]] }); }
      else if (h.op) act.kind = 'open';
      else if (h.wall !== undefined && st.sel?.id === h.r.id) Object.assign(act, { kind: 'wall', r: h.r, i: h.wall, undo: freeze(st.d) });
      else if (h.name) Object.assign(act, { kind: 'room', r: h.room, pts: h.room.pts.map(q => [...q]), with: this.load(h.room) });
    });
    el.addEventListener('pointermove', e => {
      if (fingers.has(e.pointerId)) fingers.set(e.pointerId, this.px(e));
      if (pinch && fingers.size === 2) { const [a, b] = [...fingers.values()], r = Math.hypot(a[0] - b[0], a[1] - b[1]), c = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]; this.ox += c[0] - pinch.c[0]; this.oy += c[1] - pinch.c[1]; this.zoom(r / Math.max(1, pinch.r), ...c); pinch = { r, c }; return; }
      const p = this.at(e), [x, y] = this.px(e), t = this.tool;
      if (t?.end && (!act || !act.moved)) { t.bend = this.bend(t.pts.at(-1), t.end, p, e); this.mark = null; this.draw(); }
      else if ((t?.kind === 'draw' || t?.kind === 'wall') && (!act || !act.moved)) { t.next = this.drawPoint(p, e); this.draw(); }
      else if (t?.kind === 'rect' && !act) { this.mark = this.snapTo(p, e); this.draw(); }
      if (!act) { if (e.pointerType === 'mouse') this.cursor(e); return; }
      if (!act.moved && Math.hypot(x - act.x, y - act.y) < (e.pointerType === 'touch' ? 10 : act.kind === 'wall' ? 6 : 4)) return;
      act.moved = true; clearTimeout(held);
      switch (act.kind) {
        case 'pan': case 'draw': this.auto = null; this.ox = act.ox + x - act.x; this.oy = act.oy + y - act.y; break;
        case 'rect': this.mark = this.snapTo(p, e); t.b = this.mark.p; break;
        case 'end': { const w = act.w, k = act.h.spot.end, o = k === 'a' ? 'b' : 'a', keep = this.keep !== e.altKey && !act.joined.some(([q]) => q.arc) && !w.arc; act.undo(); let at = p; if (keep && !act.joined.length) at = onLine(p, w[o], [w[o][0] + (w[k][0] - w[o][0]) * 1000, w[o][1] + (w[k][1] - w[o][1]) * 1000]); this.mark = this.snapTo(at, e, { from: keep && act.joined.length ? null : w[o], skip: [w, ...act.joined.map(j => j[0])] }); if (moveEnd(st.d, w, k, this.mark.p, keep)) act.last = this.mark.p; else if (act.last) moveEnd(st.d, w, k, act.last, keep); st.live(); break; }
        case 'bend': { const { r, bend: i } = act.h.spot, w = r.a ? r : { a: r.pts[i], b: r.pts[(i + 1) % r.pts.length] }; setArc(r, i, this.bend(w.a, w.b, p, e)); st.live(); break; }
        case 'move': if (st.sel?.id !== act.o.id) st.pick({ type: 'object', id: act.o.id }); st.move(act.o, p[0] + act.off[0], p[1] + act.off[1], e); break;
        case 'turn': { const o = act.o; let a = Math.atan2(p[1] - o.y, p[0] - o.x) * 180 / Math.PI + 90; a = e.shiftKey ? Math.round(a) : Math.round(a / 15) * 15; o.rot = (a + 360) % 360; st.live(); break; }
        case 'size': { const o = act.o, [lx, lz] = toLocal(o, ...p), s = act.h.spot.side; st.stretch(o, s, s === 'f' ? lz + o.d / 2 : (s === 'r' ? lx : -lx) + o.w / 2, e); break; }
        case 'corner': { const { r, i } = act, keep = this.keep !== e.altKey, n = r.pts.length; act.undo(); const on = this.snapTo(p, e, { skip: [r] }); this.mark = on; const q = [...on.p]; if (!on.sym && !e.shiftKey) { if (keep) for (const a of [0, 1]) { if (Math.abs(q[a] - act.at[a]) < 9 / this.s) q[a] = act.at[a]; } else for (const k of [(i + 1) % n, (i + n - 1) % n]) for (const a of [0, 1]) if (Math.abs(q[a] - r.pts[k][a]) < 9 / this.s) q[a] = r.pts[k][a]; } if (moveCorner(st.d, r, i, q, keep)) act.last = q; else if (act.last) moveCorner(st.d, r, i, act.last, keep); st.live(); break; }
        case 'wall': this.slide(act, p, e); break;
        case 'room': { const g = [p[0] - act.p[0], p[1] - act.p[1]], pts = act.pts.map(q => [Math.round((q[0] + g[0]) / 10) * 10, Math.round((q[1] + g[1]) / 10) * 10]), f = e.shiftKey ? [0, 0] : snapRoom(st.d.rooms, act.r, pts, 14 / this.s); act.r.pts = pts.map(q => [Math.round(q[0] + f[0]), Math.round(q[1] + f[1])]); const v = [act.r.pts[0][0] - act.pts[0][0], act.r.pts[0][1] - act.pts[0][1]]; for (const put of act.with) put(v); if (st.sel?.id !== act.r.id) st.pick({ type: 'room', id: act.r.id }); st.live(); break; }
        case 'open': st.slideOpening(act.h.op, act.h.r, p); break;
        case 'edge': st.stretchOpening(act.h.spot.edge, p); break;
      }
      this.draw();
    });
    const end = e => {
      clearTimeout(held); fingers.delete(e.pointerId); if (pinch) { if (fingers.size < 2) pinch = null; act = null; return; }
      if (!act) return;
      const a = act, t = this.tool; act = null; if (a.kind !== 'draw') this.mark = null;
      if (e.type === 'pointercancel') { if (a.moved && a.kind !== 'pan') st.commit(); return; }
      if (a.button) { if (a.button === 2 && !a.moved) this.menu(e); return; }
      if (a.kind === 'rect') { const [x0, y0, x1, y1] = t.b ? bounds([t.a, t.b]) : [0, 0, 0, 0]; t.a = t.b = null; if (x1 - x0 >= 300 && y1 - y0 >= 300) st.addRoom([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], true); this.draw(); return; }
      if (a.moved) { if (!['pan', 'draw'].includes(a.kind)) st.commit(); return; }
      if (a.kind === 'draw' && t.end) { st.arcPoint(this.bend(t.pts.at(-1), t.end, a.p, e)); return; }
      if (a.kind === 'draw' && t.kind === 'wall') { st.wallPoint(st.typed(t, this.drawPoint(a.p, e))); return; }
      if (a.kind === 'draw') { const q = st.typed(t, this.drawPoint(a.p, e)), f = t.pts[0]; if (f && t.pts.length > 2 && q[0] === f[0] && q[1] === f[1]) st.finishDraw(); else { const l = t.pts.at(-1); if (!l || l[0] !== q[0] || l[1] !== q[1]) t.pts.push(q); st.drawn(); } this.draw(); return; }
      const h = a.h || {};
      if (h.box) st.editDim(h.box);
      else if (h.o) st.pick({ type: 'object', id: h.o.id }); else if (h.op) st.pick({ type: 'opening', id: h.op.id }); else if (h.free) st.pick({ type: 'free', id: h.free.id });
      else if (h.wall !== undefined) st.pick({ type: 'wall', id: h.r.id, wall: h.wall }); else if (h.room) st.pick({ type: 'room', id: h.room.id }); else if (!h.spot) st.pick(null);
    };
    el.addEventListener('pointerup', end); el.addEventListener('pointercancel', end);
  }
  /** Chuột phải: báo vật nằm dưới con trỏ để mở menu của nó. */
  menu(e) {
    const st = this.st, at = this.at(e); if (this.tool && this.tool.kind !== 'survey') { st.menu(e, null, at); return; }
    const h = this.hit(e), b = h.box, r = b?.r, wall = r && b.i !== null && b.i !== undefined;
    st.menu(e, h.spot || (b && !r) ? st.sel : wall ? (r.a ? { type: 'free', id: r.id } : { type: 'wall', id: r.id, wall: b.i }) : h.o ? { type: 'object', id: h.o.id } : h.op ? { type: 'opening', id: h.op.id } : h.free ? { type: 'free', id: h.free.id } : h.wall !== undefined ? { type: 'wall', id: h.r.id, wall: h.wall } : h.room ? { type: 'room', id: h.room.id } : null, at);
  }
  /** Kéo thân tường: luôn tính lại từ hình lúc bắt đầu kéo, tường chỉ tịnh tiến nên hình không méo dù tay rung. */
  slide(act, p, e) {
    const { d } = this.st; act.undo();
    const { r, i } = act, w = walls(r)[i], v = [p[0] - act.p[0], p[1] - act.p[1]], n = e.shiftKey ? 1 : 10, by = k => Math.round((v[0] * k[0] + v[1] * k[1]) / n) * n;
    let g = by(w.n), s = act.alone ? by(w.u) : 0; if (!e.shiftKey && this.magnet && !w.arc) g = alignWall(d, r, i, g, 8 / this.s);
    // Tường rời dời được cả dọc, nhưng phải kéo hẳn theo hướng đó.
    if (act.free || Math.abs(s) * this.s > 24) act.free = true; else s = 0;
    const put = (g, s) => { const to = g ? pushWall(d, r, i, g) : k => k; if (to && s) slideWall(d, r, s); return to; };
    let to = put(g, s); if (to) act.last = [g, s]; else to = act.last ? put(...act.last) : k => k;
    this.st.sel = r.a ? { type: 'free', id: r.id } : { type: 'wall', id: r.id, wall: to(i) }; this.st.live();
  }
  /** Độ vồng của cung a–b đi qua ngang con trỏ; gần thẳng thì hít về thẳng. */
  bend(a, b, p, e) { const k = arcInfo(a, b, 1), s = (p[0] - (a[0] + b[0]) / 2) * k.n[0] + (p[1] - (a[1] + b[1]) / 2) * k.n[1]; return Math.abs(s) * this.s < 5 ? 0 : clamp(e.shiftKey ? Math.round(s) : Math.round(s / 10) * 10, -Math.floor(k.c), Math.floor(k.c)); }
  /** Đầu tường khác đang nối vào đầu `k` của tường `w`. */
  joined(w, k) { return this.st.d.walls.filter(o => o !== w).flatMap(o => ['a', 'b'].filter(q => Math.hypot(o[q][0] - w[k][0], o[q][1] - w[k][1]) <= 2).map(q => [o, q])); }
  /** Đồ vật, phòng con và tường tự do đi theo khi dời phòng. */
  load(r) {
    const c = cargo(this.st.d, r);
    return [...c.objects.map(o => { const { x, y } = o; return v => { o.x = x + v[0]; o.y = y + v[1]; }; }), ...c.rooms.map(q => { const b = q.pts; return v => { q.pts = b.map(p => [p[0] + v[0], p[1] + v[1]]); }; }), ...c.walls.map(w => { const { a, b } = w; return v => { w.a = [a[0] + v[0], a[1] + v[1]]; w.b = [b[0] + v[0], b[1] + v[1]]; }; })];
  }
  /** Điểm sau khi bắt điểm, giữ vuông góc và canh thẳng hàng. Giữ Shift để tự do. */
  snapTo(p, e, { from = null, skip = [], pts = [] } = {}) {
    const q = this.ortho(from, p, e); if (e.shiftKey || !this.magnet) { const f = pts[0]; return f && pts.length > 2 && Math.hypot(p[0] - f[0], p[1] - f[1]) < 14 / this.s ? { p: [...f], label: 'Điểm đầu', sym: 'end' } : { p: q }; }
    const d = this.st.d, c = osnap(d, p, (e.pointerType === 'touch' ? 22 : 13) / this.s, { from, skip, pts }), lock = from ? [0, 1].map(a => q[a] === from[a]) : [false, false];
    // Đang kẻ thẳng dọc theo một bức tường thì giữ phương, không bị hút sang tường đó.
    if (c && !(c.sym === 'edge' && (lock[0] || lock[1]))) return c;
    const guides = [];
    for (const a of [0, 1]) if (!lock[a]) { let near = 9 / this.s; for (const m of [...pts, ...anchors(d, skip)]) { const g = Math.abs(p[a] - m[a]); if (g < near) { near = g; q[a] = m[a]; guides[a] = m; } } }
    return { p: q, guides: guides.filter(Boolean) };
  }
  drawPoint(p, e) { const t = this.tool; this.mark = this.snapTo(p, e, { from: t.pts.at(-1), pts: t.pts }); return this.mark.p; }
  cursor(e) {
    if (this.tool) { this.el.style.cursor = 'crosshair'; return; }
    const h = this.hit(e);
    const w = h.free ? walls(h.free)[0] : h.wall !== undefined && walls(h.r)[h.wall], on = w && this.st.sel?.id === (h.free || h.r).id;
    this.el.style.cursor = h.spot ? 'grab' : h.box ? 'text' : on ? (Math.abs(w.n[0]) > 0.9 ? 'ew-resize' : Math.abs(w.n[1]) > 0.9 ? 'ns-resize' : 'move') : h.o || h.op || h.name ? 'move' : h.wall !== undefined || h.free ? 'pointer' : '';
  }
  shot(w = 1800, h = 1200) {
    const keep = [this.w, this.h, this.s, this.ox, this.oy], c = document.createElement('canvas'); c.width = w; c.height = h;
    this.w = w / 2; this.h = h / 2; const b = this.extent(), m = 30; this.s = Math.min((this.w - 2 * m) / (b[2] - b[0]), (this.h - 2 * m) / (b[3] - b[1])); this.ox = this.w / 2 - (b[0] + b[2]) / 2 * this.s; this.oy = this.h / 2 - (b[1] + b[3]) / 2 * this.s;
    this.paint(c.getContext('2d'), 2, true); [this.w, this.h, this.s, this.ox, this.oy] = keep; this.draw(); return c.toDataURL('image/png');
  }
}

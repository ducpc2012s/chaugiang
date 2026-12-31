// Khung "Mặt đứng": xem từng bức tường, bản vẽ chi tiết từng món, và in ra giấy đúng tỉ lệ.
import { walls, bounds, poly, roomAt, roomFor, fmt, isProduct, depth } from './geom.js';
import { el, wallScene, wallMarks, wallPad, drawWall, detailOf, drawFig, figSize, paperScale, PX } from './drawing.js';
import { FIXED } from './view3d.js';

const CAPTION = { truoc: 'Mặt đứng', trong: 'Mặt đứng bỏ cánh', cat: 'Mặt cắt A–A', bang: 'Mặt cắt B–B, nhìn từ trên', trai: 'Mặt bên trái', canh: 'Mặt đứng cạnh kia', tren: 'Nhìn từ trên' };
const CAP = 26;

/** `x`: các hàm và trạng thái của trang thiết kế mà khung này cần. */
export function elevations(x) {
  const { h, icon, btn, S, menu } = x, head = h('div.md-top'), body = h('div.md-body'), box = h('div.tk-md', {}, head, body), keep = k => { try { return localStorage.getItem(k); } catch { return null; } };
  let mode = 'tuong', room = null, face = null, obj = null, zoom = 1, color = keep('tk-md-mau') !== '0', loose = false, held = 0;
  const validHex = s => typeof s === 'string' && /^#[0-9a-f]{3}([0-9a-f]{3})?$/i.test(s.trim());
  const normHex = (s, fb = '#f5f4f0') => {
    if (typeof s !== 'string') return fb;
    const t = s.trim();
    if (/^#[0-9a-f]{6}$/i.test(t)) return t;
    if (/^#[0-9a-f]{3}$/i.test(t)) return `#${t[1]}${t[1]}${t[2]}${t[2]}${t[3]}${t[3]}`;
    return fb;
  };
  const cleanStr = v => (typeof v === 'string' ? v.trim() : '');
  const cleanLabel = v => { const s = cleanStr(v); return s && s !== 'undefined' ? s : ''; };
  const own = (o, k) => (o && typeof k === 'string' && Object.prototype.hasOwnProperty.call(o, k) ? o[k] : undefined);
  const aliasOf = (aliases, k) => {
    if (!aliases || typeof k !== 'string' || !k) return undefined;
    const v = aliases instanceof Map ? aliases.get(k) : (typeof aliases === 'object' ? own(aliases, k) : undefined);
    return cleanStr(v) || undefined;
  };
  const defWhite = () => cleanStr(typeof x.defaultWhite === 'function' ? x.defaultWhite() : x.defaultWhite)
    || cleanStr(S?.defaultWhite) || cleanStr(S?.mats?.defaultWhite) || 'ac-101sh';
  const defWood = () => cleanStr(typeof x.defaultColor === 'function' ? x.defaultColor() : x.defaultColor)
    || cleanStr(typeof x.defaultWood === 'function' ? x.defaultWood() : x.defaultWood)
    || cleanStr(S?.defaultColor) || cleanStr(S?.mats?.defaultWood) || 'ac-388ev';

  const tupleEntry = (m, fallbackId, matched = true) => {
    const id = cleanStr(m[0]) || fallbackId;
    const label = cleanLabel(m[1]) || cleanLabel(x.finish?.(id));
    const hx = validHex(m[2]) ? m[2] : (validHex(x.hex?.(id)) ? x.hex(id) : undefined);
    return { id, label, hex: normHex(hx), matched };
  };
  const matsExact = id => {
    if (!id || !S?.mats) return null;
    if (S.mats.f instanceof Map) {
      const m = S.mats.f.get(id);
      return Array.isArray(m) && m.length >= 3 ? tupleEntry(m, id, true) : null;
    }
    if (typeof S.mats.resolve === 'function') {
      const m = S.mats.resolve(id);
      return Array.isArray(m) && m.length >= 3 && cleanStr(m[0]) === id ? tupleEntry(m, id, true) : null;
    }
    return null;
  };
  const finishExact = id => {
    if (!id || typeof x.finish !== 'function') return null;
    const label = cleanLabel(x.finish(id));
    if (!label) return null;
    const hx = x.hex?.(id);
    return { id, label, hex: normHex(validHex(hx) ? hx : undefined), matched: true };
  };
  const hexExact = id => {
    if (!id || S?.mats || typeof x.finish === 'function' || typeof x.hex !== 'function') return null;
    const hx = x.hex(id);
    return validHex(hx) ? { id, label: '', hex: normHex(hx), matched: true } : null;
  };
  const lookupId = (id, aliases) => {
    if (!id) return null;
    const mapped = aliasOf(aliases, id) || aliasOf(S?.mats?.aliases, id);
    const hasAlias = !!(mapped && mapped !== id);
    // 1. Exact match in S.mats (preserves customized legacy IDs exact-first)
    const me = matsExact(id);
    if (me) return me;
    // 2. Alias match in S.mats (canonicalizes legacy IDs like 'soi' -> 'ac-388ev' atomically)
    if (hasAlias) {
      const ma = matsExact(mapped);
      if (ma) return ma;
    }
    // 3. Mock S.mats without .f Map: distinguish internal alias hit from default fallback
    if (S?.mats && !(S.mats.f instanceof Map) && typeof S.mats.resolve === 'function') {
      const m = S.mats.resolve(hasAlias ? mapped : id);
      if (Array.isArray(m) && m.length >= 3) {
        const mid = cleanStr(m[0]);
        const defM = S.mats.resolve('');
        const defId = Array.isArray(defM) ? cleanStr(defM[0]) : '';
        if (mid && (mid === id || (hasAlias && mid === mapped) || mid !== defId)) return tupleEntry(m, mid, true);
      }
    }
    // 4. x.finish catalog (standalone without S.mats, or custom ID outside S.mats.f)
    const fe = finishExact(id);
    if (fe) {
      if (hasAlias) {
        const fa = finishExact(mapped);
        if (fa && fa.label === fe.label && fa.hex === fe.hex) return fa;
      }
      return fe;
    }
    if (hasAlias) {
      const fa = finishExact(mapped);
      if (fa) return fa;
    }
    // 5. Minimal standalone mock without S.mats and without x.finish (x.hex only)
    if (hasAlias) {
      const ha = hexExact(mapped);
      if (ha) return ha;
    }
    return hexExact(id);
  };
  const resolveEntry = (raw, fallback) => {
    const fb = cleanStr(fallback) || defWhite();
    const code = cleanStr(raw) || fb;
    const aliases = x.colorAliases ?? x.aliases ?? S?.colorAliases ?? S?.aliases ?? S?.mats?.aliases;

    // Stage 1: Optional Mode 1 x.resolveColor(code) (tuple, color object, hex string, or candidate ID)
    let cand = code;
    if (typeof x.resolveColor === 'function') {
      const rc = x.resolveColor(code);
      if (Array.isArray(rc) && rc.length >= 3) {
        return { id: cleanStr(rc[0]) || code, label: cleanLabel(rc[1]), hex: normHex(rc[2]), matched: true };
      }
      if (rc && typeof rc === 'object' && !Array.isArray(rc) && rc !== Object.prototype && ('id' in rc || 'label' in rc || 'name' in rc || 'display' in rc || 'hex' in rc)) {
        const label = cleanLabel(rc.label) || cleanLabel(rc.name) || cleanLabel(rc.display);
        return { id: cleanStr(rc.id) || code, label, hex: normHex(rc.hex), matched: true };
      }
      if (typeof rc === 'string') {
        const s = rc.trim();
        if (s) {
          if (validHex(s)) return { id: code, label: '', hex: normHex(s), matched: true };
          cand = s;
        }
      }
    }

    // Stage 2: Unified catalog resolution (Mode 1 string / Mode 2 / Mode 3)
    const hit = lookupId(cand, aliases);
    if (hit) return hit;

    // Stage 3: Single-source fallback (guarantees id, label, hex all originate from fb / S.mats fallback)
    if (fb !== cand) {
      const fbHit = lookupId(fb, aliases);
      if (fbHit) return { ...fbHit, matched: false };
    }
    if (typeof S?.mats?.resolve === 'function') {
      const m = S.mats.resolve(fb);
      if (Array.isArray(m) && m.length >= 3) return tupleEntry(m, fb, false);
    }
    return { id: fb, label: '', hex: '#f5f4f0', matched: false };
  };
  const colorHex = (raw, fb) => resolveEntry(raw, fb).hex;
  const colorLabel = (raw, fb) => resolveEntry(raw, fb).label;
  const colorId = (raw, fb) => resolveEntry(raw, fb).id;

  const ink = () => ({
    color,
    of: (m, o) => {
      if (typeof m === 'string') {
        const at = m.indexOf('@');
        if (at > 0) return colorHex(m.slice(at + 1));
      }
      if (m === 'canh' || m === 'chinh') return colorHex(o?.color);
      if (m === 'thung' || m === 'hau') return colorHex(o?.color2 || defWhite());
      if (m === 'kinh') return '#cfe3e4';
      if (m === 'kinhmau') return '#d9e4df';
      return normHex(own(FIXED, m)?.color, '#bbbbbb');
    },
    wall: s => normHex(s?.wallColor, '#f2efe9'),
  });
  const safeOpening = o => {
    const g = x.opening?.(o);
    if (!g) return g;
    const oc = cleanStr(o?.color);
    const leaf = validHex(g.leaf) ? normHex(g.leaf) : colorHex(oc || defWood(), defWood());
    let frame = validHex(g.frame) ? normHex(g.frame) : (g.kind === 'di' ? '#f1ede5' : '#55555a');
    // Pre-M4 design.js falls back to '#55555a' (or undefined) when a legacy color on a window/sliding door misses C.hexes:
    if (g.kind !== 'di' && oc && (!validHex(g.frame) || (frame === '#55555a' && S?.mats?.f && !S.mats.f.has(oc)))) {
      const entry = resolveEntry(oc);
      if (entry.matched) frame = entry.hex;
    }
    return { ...g, leaf, frame };
  };
  const ctx = { shape: o => S.shape(o), point: o => x.points.has(o.kind), opening: safeOpening };

  // ---- Danh sách mặt tường
  const outside = () => S.d.walls.filter(w => !roomOf(w)), roomOf = w => roomAt(S.d, (w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2);
  const rooms = () => [...S.d.rooms.map(r => ({ id: r.id, name: r.name || 'Phòng', r })), ...(outside().length ? [{ id: 0, name: 'Tường rời', r: null }] : [])];
  function faces(q) {
    const free = q.r ? S.d.walls.filter(w => roomOf(w) === q.r) : outside();
    return [...(q.r ? walls(q.r).map(w => ({ key: 't' + w.i, name: `Tường ${w.i + 1}`, r: q.r, w, i: w.i, back: false })) : []), ...free.flatMap((f, n) => [false, true].map(back => ({ key: `v${f.id}${back ? 's' : 't'}`, name: `Vách ${n + 1}, mặt ${back ? 'sau' : 'trước'}`, r: f, w: walls(f)[0], i: 0, back })))];
  }
  const scene = f => { const s = wallScene(S.d, f.r, f.w, f.back, ctx); s.wallColor = normHex(f.r.wall, '#f2efe9'); return s; };
  const busy = f => { const s = scene(f); return s.items.filter(q => isProduct(q.o)).length * 3 + s.items.length + s.open.length; };
  const best = l => l.map(f => [f, busy(f)]).sort((a, b) => b[1] - a[1])[0]?.[0];
  function current() {
    const l = rooms(), q = l.find(r => r.id === room) || l[0]; if (!q) return null; room = q.id;
    const fs = faces(q), f = fs.find(v => v.key === face) || best(fs); face = f?.key; return { l, q, fs, f };
  }
  /** Tường mà một món áp vào: món phải hiện ở mặt đứng của tường đó, ưu tiên tường sau lưng. */
  function wallOf(o) {
    const r = roomFor(S.d, o), q = rooms().find(v => (r ? v.id === r.id : !v.id)); if (!q) return null; const a = o.rot * Math.PI / 180, fwd = [-Math.sin(a), Math.cos(a)];
    const l = faces(q).map(f => { const s = scene(f), it = s.items.find(i => i.o === o); return it && { f, k: (s.f.N[0] * fwd[0] + s.f.N[1] * fwd[1] > 0.9 ? 0 : 1000) + Math.abs(it.t0) }; }).filter(Boolean).sort((m, n) => m.k - n.k); return l[0] ? { room: q.id, key: l[0].f.key } : { room: q.id, key: null };
  }

  // ---- Chi tiết một món
  const spec = o => (isProduct(o) ? x.spec(o) : null), boxy = o => x.byParts(o) && ['thung', 'goc'].includes(spec(o)?.shape);
  function detail(o) {
    const s = spec(o), b = boxy(o), corner = b && s.shape === 'goc', kinds = corner ? ['truoc', 'canh', 'trong', 'tren'] : b ? ['truoc', 'trong', 'cat', 'bang'] : ['truoc', 'trai', 'tren'], lay = x.lay(o), bay = S.bay?.id === o.id ? S.bay.i : 0;
    const d = detailOf(o, S.shape(o), { lay, plinth: b ? s.plinth : 0, bay, inside: b, arm: corner }); return { o, kinds, d, many: lay?.bays.length > 1, bay: Math.min(bay, Math.max(0, (lay?.bays.length || 1) - 1)) };
  }
  /** Xếp hình từ trái sang, hết chỗ thì xuống hàng; trả chiều cao cần dùng, hoặc vô cực nếu có hình rộng quá khổ. */
  function stack(q, k, W, fs = 11, GAP = 28) { let row = 0, tall = 0, sum = 0; for (const n of q.kinds) { const [w, t] = figSize(q.d, n, k, fs); if (w > W) return Infinity; if (row && row + GAP + w > W) { sum += tall + CAP; row = 0; tall = 0; } row += (row ? GAP : 0) + w; tall = Math.max(tall, t); } return sum + tall + CAP; }
  const figures = (q, k, fs, live) => {
    const sel = S.bay?.id === q.o.id ? S.bay : { i: q.bay, t: 0, z: 0 };
    const canEdit = live && q.d.bays.length > 0 && x.bayAct;
    return q.kinds.map(n => h('figure', {}, h('figcaption', {}, CAPTION[n] + (n === 'cat' && q.many ? `, khoang ${q.bay + 1}` : '')), drawFig(n, q.o, S.shape(q.o), q.d, k, ink(), { fs, name: `${CAPTION[n]} ${x.name(q.o)}`, cutMarks: q.kinds.includes('cat'), box: live && (n === 'truoc' || n === 'trong') ? x.bayBox(q.o) : null, edit: canEdit && (n === 'truoc' || n === 'trong') ? { sel } : null }).svg));
  };
  function facts(o) {
    const s = spec(o), b = boxy(o), one = (t, v) => v && h('div', {}, h('dt', {}, t), h('dd', {}, v)), mat = c => x.board(c), by = o && x.byParts(o);
    return h('dl.md-so', {}, one('Kích thước', `${fmt(o.w)} × ${fmt(depth(o))} × ${fmt(o.h)} mm`), one('Đáy cách sàn', o.z > 0 && `${fmt(o.z)} mm`), by && [one('Ván thùng', mat(s.carcass)), one('Ván cánh', mat(s.front)), b && one('Ván hậu', mat(s.back))], x.byParts(o) && s.front && one('Màu cánh', colorLabel(o.color)), b && one('Màu thùng', colorLabel(o.color2 || defWhite())), b && [one('Bản lề', !s.sliding && x.hardware(s.hinge)), one('Ray ngăn kéo', x.hardware(s.slide)), one('Tay nắm', x.hardware(s.handle)), one('Phào chân', s.plinth > 0 && `${fmt(s.plinth)} mm`)], !isProduct(o) && !x.points.has(o.kind) && one('Màu', colorLabel(o.color)), one('Mặt đá', o.stone && 'dày 40 mm'));
  }
  const goods = () => { const by = new Map(); for (const o of S.d.objects) { if (!isProduct(o)) continue; const r = roomFor(S.d, o), k = r ? r.name || 'Phòng' : 'Ngoài phòng'; if (!by.has(k)) by.set(k, []); by.get(k).push(o); } return [...by]; };

  // ---- Dựng khung
  const seg = (list, label) => h('div.tk-seg', { role: 'group', 'aria-label': label }, list.map(([t, on, fn]) => h('button' + (on ? '.on' : ''), { type: 'button', 'aria-pressed': String(on), onclick: fn }, t)));
  const go = f => () => { f(); render(); }, room0 = (label, v, list, set) => h('select', { 'aria-label': label, onchange: e => { set(e.target.value); render(); } }, list(v));
  function tools() {
    return h('div.md-cong', {}, btn('color', 'Tô màu', go(() => { color = !color; try { localStorage.setItem('tk-md-mau', color ? '1' : '0'); } catch { /* bỏ qua */ } }), { on: color, title: color ? 'Đang tô màu, bấm để xem nét' : 'Tô màu' }),
      mode === 'tuong' && btn('decor', 'Đồ rời', go(() => { loose = !loose; }), { on: loose, title: 'Hiện cả đồ đặt giữa phòng, không áp tường này' }),
      btn('minus', 'Thu nhỏ', go(() => { zoom = Math.max(1, zoom / 1.35); }), { off: zoom <= 1 }), btn('plus', 'Phóng to', go(() => { zoom = Math.min(8, zoom * 1.35); }), { off: zoom >= 8 }), btn('print', 'In mặt đứng', e => printMenu(e.currentTarget)));
  }
  function render() {
    if (!box.offsetParent) return; const keepX = body.scrollLeft, keepY = body.scrollTop, o = mode === 'tu' ? S.d.objects.find(q => q.id === obj) || S.picked() || goods()[0]?.[1][0] : null, c = current();
    const modes = seg([['Theo tường', mode === 'tuong', go(() => { mode = 'tuong'; zoom = 1; })], [innerWidth < 560 ? 'Từng món' : 'Chi tiết từng món', mode === 'tu', go(() => { mode = 'tu'; zoom = 1; obj = S.picked()?.id ?? obj; })]], 'Kiểu mặt đứng');
    if (mode === 'tu') renderItem(o, modes); else renderWall(c, modes);
    body.scrollLeft = keepX; body.scrollTop = keepY;
  }
  const none = t => body.replaceChildren(h('p.empty', {}, t));
  function renderWall(c, modes) {
    head.replaceChildren(modes, ...(c?.f ? [c.l.length > 1 && room0('Phòng', room, () => c.l.map(r => h('option', { value: r.id, selected: r.id === room }, r.name)), v => { room = +v; face = null; zoom = 1; }), h('div.md-tuong', {}, seg(c.fs.map(f => [f.name, f === c.f, go(() => { face = f.key; zoom = 1; })]), 'Chọn tường')), tools()] : []).filter(Boolean));
    if (!c?.f) { none('Chưa có tường nào. Hãy dựng phòng ở Mặt bằng, mặt đứng sẽ tự có.'); return; }
    const s = scene(c.f), p = wallPad(wallMarks(s)), W = body.clientWidth - 24, H = body.clientHeight - (W < 700 ? 40 : 128), k0 = Math.min((W - p[0] - p[2]) / (s.len + 120), (H - p[1] - p[3]) / (s.h + 120)), k = Math.max(k0, W < 700 ? 0.075 : 0.02) * zoom, sel = S.sel?.type === 'object' || S.sel?.type === 'opening' ? S.sel.id : null;
    const g = drawWall(s, ctx, k, ink(), { loose, sel, name: `Mặt đứng ${c.f.name}, ${c.q.name}` }); g.svg._see = { s, f: c.f, S: g.S };
    body.replaceChildren(h('div.md-hinh', {}, g.svg), h('div.md-duoi', {}, c.q.r && key(c), h('div.md-ds', {}, legend(g.legend), !s.items.length && !s.open.length && h('p.mute', {}, 'Tường này chưa có cửa hay đồ áp vào. Chuột phải để thêm cửa.'), h('small', {}, c.f.w.arc ? 'Tường cong vẽ theo dây cung, chiều dài là khoảng cách hai đầu. ' : '', 'Bấm đúp vào tủ để xem chi tiết, chuột phải để chỉnh.'))));
  }
  const legend = l => l.map(q => h('button.md-mon' + (S.sel?.id === q.o.id ? '.on' : ''), { type: 'button', title: 'Xem bản vẽ chi tiết', onclick: () => showObject(q.o) }, h('i', {}, String(q.n)), h('span', {}, x.name(q.o)), h('small', {}, [q.o.w, depth(q.o), q.o.h].map(fmt).join(' × '))));
  /** Mặt bằng nhỏ của phòng: bấm vào cạnh nào thì xem tường đó. */
  function key(c) {
    const b = bounds(poly(c.q.r)), k = Math.min(104 / (b[2] - b[0]), 76 / (b[3] - b[1])), X = v => 8 + (v - b[0]) * k, Y = v => 8 + (v - b[1]) * k, svg = el('svg', { width: (b[2] - b[0]) * k + 16, height: (b[3] - b[1]) * k + 16, class: 'md-khoa', role: 'group', 'aria-label': 'Chọn tường trên mặt bằng' });
    svg.append(el('polygon', { points: poly(c.q.r).map(p => `${X(p[0])},${Y(p[1])}`).join(' ') }));
    for (const f of c.fs) { if (f.back) continue; const l = el('line', { x1: X(f.w.a[0]), y1: Y(f.w.a[1]), x2: X(f.w.b[0]), y2: Y(f.w.b[1]), class: f === c.f || f.w === c.f.w ? 'on' : '' }), hit = el('line', { x1: X(f.w.a[0]), y1: Y(f.w.a[1]), x2: X(f.w.b[0]), y2: Y(f.w.b[1]), class: 'cham' }), t = el('title'); t.textContent = f.name; hit.append(t); hit.addEventListener('click', go(() => { face = f.key; zoom = 1; })); svg.append(l, hit); }
    const w = c.f.w, m = [(w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2], n = c.f.back ? w.n.map(v => -v) : w.n, q = [X(m[0]) + n[0] * 24, Y(m[1]) + n[1] * 24], u = [-n[1], n[0]]; svg.append(el('path', { d: `M${q[0]} ${q[1]}L${q[0] - n[0] * 15} ${q[1] - n[1] * 15}m${n[0] * 5 + u[0] * 4} ${n[1] * 5 + u[1] * 4}l${-n[0] * 5 - u[0] * 4} ${-n[1] * 5 - u[1] * 4}l${n[0] * 5 - u[0] * 4} ${n[1] * 5 - u[1] * 4}`, class: 'nhin' }));
    return svg;
  }
  function renderItem(o, modes) {
    const l = goods(); obj = o?.id ?? null;
    head.replaceChildren(modes, ...(o ? [h('select', { 'aria-label': 'Chọn món', onchange: e => { zoom = 1; showObject(S.d.objects.find(q => q.id === +e.target.value)); } }, !isProduct(o) && h('option', { value: o.id, selected: true }, x.name(o)), l.map(([r, q]) => h('optgroup', { label: r }, q.map(v => h('option', { value: v.id, selected: v === o }, `${x.name(v)} ${fmt(v.w)}`))))), h('button', { type: 'button', onclick: () => { const w = wallOf(o); mode = 'tuong'; zoom = 1; if (w) { room = w.room; face = w.key; } render(); } }, 'Xem trên tường'), tools()] : []));
    if (!o) { none('Chưa có món nội thất nào trong bản vẽ.'); return; }
    if (!S.shape(o).prims) { none('Đang dựng hình…'); return; }
    const q = detail(o), W = Math.max(280, body.clientWidth - 28), H = body.clientWidth < 700 ? 1e9 : Math.max(320, body.clientHeight - 116); let lo = 0.01, hi = 0.6; for (let i = 0; i < 22; i++) { const m = (lo + hi) / 2; if (stack(q, m, W) <= H) lo = m; else hi = m; }
    body.replaceChildren(h('div.md-ten', {}, h('h3', {}, x.name(o)), h('small', {}, roomFor(S.d, o)?.name || '')), h('div.md-bo', {}, figures(q, lo * zoom, 11, true)), h('div.md-duoi', {}, facts(o)), h('small.md-chu', {}, q.d.bays.length > 1 ? 'Kéo vạch ngăn giữa khoang để chỉnh rộng · kéo tay nắm ↔ để dời cả khoang (các khoang kề & đợt tự co giãn) · bấm số đo phía trên để nhập nhanh. ' : '', q.d.rooms.length ? 'Số ghi trong lòng tủ là rộng × cao lọt lòng. ' : '', 'Nét đứt trên cánh chụm về phía tay nắm. Số đo mm.'));
  }

  // ---- Bấm chọn & kéo chỉnh trực tiếp trên Mặt đứng chi tiết
  function hit(e) {
    const t = e.target.closest?.('.cham, .bv'), see = t?.closest('.bv')?._see; if (!t) return null;
    if (mode === 'tu') { const o = S.d.objects.find(q => q.id === obj), z = t.dataset?.z; return o && { sel: { type: 'object', id: o.id }, bay: z && x.lay(o) ? z.split('.').map(Number) : null }; }
    if (!see) return null; const r = see.S.svg.getBoundingClientRect(), k = see.S.w / r.width, s = ((e.clientX - r.left) * k - see.S.pad[0]) / see.S.k + see.S.box[0], v = see.S.box[3] - ((e.clientY - r.top) * k - see.S.pad[1]) / see.S.k, F = see.s.f, at = [F.O[0] + F.R[0] * s + F.N[0], F.O[1] + F.R[1] * s + F.N[1]], d = t.dataset || {};
    const sel = d.o ? { type: 'object', id: +d.o } : d.c ? { type: 'opening', id: +d.c } : s > 0 && s < see.s.len && v > 0 && v < see.s.h ? (see.f.r.a ? { type: 'free', id: see.f.r.id } : { type: 'wall', id: see.f.r.id, wall: see.f.i }) : null; return { sel, at, up: v };
  }
  let dragged = false;
  body.addEventListener('click', e => {
    if (dragged) { dragged = false; return; }
    if (held) { held = 0; return; }
    const dimHit = e.target.closest?.('[data-dim-bay]');
    if (dimHit && mode === 'tu') {
      const fig = dimHit.closest('.bv')?._fig;
      if (fig && x.editBayWidth) { e.stopPropagation(); x.editBayWidth(fig.o, +dimHit.dataset.dimBay, e.clientX, e.clientY); }
      return;
    }
    const q = hit(e); if (!q) return; if (q.bay) { S.sel = q.sel; x.setBay(q.sel.id, ...q.bay); if (e.detail === 2) x.openPanel(); return; }
    if (mode === 'tu') return; if (e.detail === 2 && q.sel?.type === 'object') { showObject(S.d.objects.find(o => o.id === q.sel.id)); return; } S.pick(q.sel); if (e.detail === 2 && q.sel) x.openPanel();
  });
  const ask = e => { const q = hit(e); if (!q) return; if (q.bay) { S.sel = q.sel; x.setBay(q.sel.id, ...q.bay); x.showMenu(e.clientX, e.clientY, null, 'khoang'); } else S.menu(e, q.sel, q.at, q.up); };
  body.addEventListener('contextmenu', e => { e.preventDefault(); if (!held) ask(e); });
  let timer; const off = () => clearTimeout(timer); // giữ ngón tay = chuột phải
  body.addEventListener('pointerdown', e => {
    off(); held = 0;
    const grip = e.button === 0 && mode === 'tu' && e.target.closest?.('.bv-keo[data-drag]');
    if (grip && x.bayAct) {
      const fig = grip.closest('.bv')?._fig;
      if (fig) {
        e.preventDefault(); e.stopPropagation();
        const { o, S: sh, d } = fig, act = x.bayAct(o), rect = sh.svg.getBoundingClientRect(), r = rect.width / sh.w, scale = sh.k * r;
        const kind = grip.dataset.drag, i = +grip.dataset.i, from = [e.clientX, e.clientY], st = {};
        const armDrag = () => { dragged = true; const done = () => setTimeout(() => { dragged = false; }, 0); addEventListener('pointerup', done, { once: true }); addEventListener('pointercancel', done, { once: true }); };
        if (S.sel?.id !== o.id) S.sel = { type: 'object', id: o.id };
        if (kind === 'div') {
          const b0 = d.bays[i], b1 = d.bays[i + 1];
          if (b0 && b1) {
            armDrag();
            act.drag(e, q => act.width(i, b0.w, b0.w + b1.w, (q.clientX - from[0]) / scale, q));
          }
        } else if (kind === 'bay') {
          S.bay = { id: o.id, i, t: S.bay?.id === o.id ? S.bay.t : 0, z: S.bay?.id === o.id ? S.bay.z : 0 };
          armDrag();
          act.drag(e, q => act.moveBay(i, (q.clientX - from[0]) / scale, q, st));
        } else if (kind === 'zone') {
          const ti = +grip.dataset.t, zi = +grip.dataset.z, slots = d.bays[i]?.tiers?.[ti] || [];
          if (slots[zi] && slots[zi + 1]) {
            armDrag();
            act.drag(e, q => act.height(i, ti, zi, slots[zi].h, slots[zi].h + slots[zi + 1].h, (q.clientY - from[1]) / scale, q));
          }
        } else if (kind === 'shelf') {
          const ti = +grip.dataset.t, zi = +grip.dataset.z, si = +grip.dataset.s, slot = d.bays[i]?.tiers?.[ti]?.[zi];
          if (slot) {
            const ys = x.shelfYsOf(slot.zone, slot.h), startY = ys[si];
            if (startY !== undefined) {
              armDrag();
              act.drag(e, q => act.shelf(i, ti, zi, si, startY, (from[1] - q.clientY) / scale, slot.h, q, st));
            }
          }
        }
        return;
      }
    }
    if (e.pointerType !== 'touch') return; const p = [e.clientX, e.clientY]; timer = setTimeout(() => { held = 1; ask(e); }, 520); body.onpointermove = q => { if (Math.hypot(q.clientX - p[0], q.clientY - p[1]) > 9) off(); };
  });
  for (const t of ['pointerup', 'pointercancel']) body.addEventListener(t, off);
  body.addEventListener('wheel', e => { if (!e.ctrlKey) return; e.preventDefault(); const z = Math.min(8, Math.max(1, zoom * (e.deltaY < 0 ? 1.15 : 1 / 1.15))); if (z !== zoom) { zoom = z; render(); } }, { passive: false });

  // ---- Mở từ nơi khác
  function showObject(o) { if (!o) return; mode = 'tu'; obj = o.id; zoom = 1; body.scrollTop = 0; if (S.sel?.id !== o.id) S.pick({ type: 'object', id: o.id }); render(); }
  function showWall(r, i, back) { mode = 'tuong'; zoom = 1; const free = !!r.a, q = free ? roomOf(r) : r; room = q?.id ?? 0; face = i === undefined ? null : free ? `v${r.id}${back ? 's' : 't'}` : 't' + i; render(); }
  /** Vào khung này mà đang chọn sẵn thứ gì thì mở đúng chỗ của nó. */
  function follow() {
    const s = S.sel, o = S.picked(); if (o && !x.points.has(o.kind) && isProduct(o)) { if (mode === 'tu') obj = o.id; else { const w = wallOf(o); if (w) { room = w.room; face = w.key; } } }
    else if (s?.type === 'wall' || s?.type === 'free') showWall((s.type === 'free' ? S.d.walls : S.d.rooms).find(r => r.id === s.id), s.wall || 0); else if (s?.type === 'room') { if (room !== s.id) { room = s.id; face = null; } mode = 'tuong'; }
    else if (s?.type === 'opening') { const [r, q] = S.opening(s.id); if (q) showWall(r, r.a ? 0 : q.wall); }
    else if (x.focusRoomId?.()) { const fr = x.focusRoomId(); if (room !== fr) { room = fr; face = null; } mode = 'tuong'; }
  }

  // ---- In
  const PAGE = [1040, 712]; // A4 ngang trừ lề, điểm ảnh
  /** Chiều cao phần chữ ba cột dưới hình, `n` là số ký tự một dòng trong ô: ước lượng dư để không tràn sang tờ sau. */
  const textRoom = (cells, n) => { let t = 0; for (let i = 0; i < cells.length; i += 3) t += 4 + 15 * Math.max(...cells.slice(i, i + 3).map(v => Math.ceil(v.length / n))); return t ? t + 14 : 0; };
  const page = (title, scale, ...kids) => h('section.bv-to', {}, h('header', {}, h('div', {}, h('h2', {}, title), h('small', {}, [S.d.name, S.d.customer?.name, S.d.customer?.address].filter(Boolean).join(' · '))), h('div', {}, h('b', {}, x.company()), h('small', {}, `Tỉ lệ 1:${scale} · số đo mm · ${new Date().toLocaleDateString('vi-VN')}`))), ...kids);
  function wallPage(q, f) {
    const s = scene(f), p = wallPad(wallMarks(s)), H = PAGE[1] - 62 - textRoom(s.items.filter(i => !i.point).map(i => `${x.name(i.o)} 0.000 × 0.000 × 0.000 00.`), 50), scale = paperScale(k => (s.len + 120) * k + p[0] + p[2] <= PAGE[0] && (s.h + 120) * k + p[1] + p[3] <= H);
    const g = drawWall(s, ctx, PX / scale, ink(), { fs: 9.5 }); g.svg.querySelectorAll('.cham').forEach(e => e.remove()); return page(`${q.name}: ${f.name}`, scale, h('div.md-hinh', {}, g.svg), h('ol.bv-ds', {}, g.legend.map(l => h('li', {}, h('b', {}, `${l.n}. `), x.name(l.o), ` ${[l.o.w, depth(l.o), l.o.h].map(fmt).join(' × ')}`))));
  }
  function itemPage(o, count, where) {
    const q = { ...detail(o), bay: S.bay?.id === o.id ? S.bay.i : 0 }, info = facts(o), room = textRoom([...info.querySelectorAll('dd')].map(v => v.textContent), 34), scale = paperScale(k => stack(q, k, PAGE[0], 9.5, 12) <= PAGE[1] - 62 - room), f = figures(q, PX / scale, 9.5, false); for (const n of f) n.querySelectorAll('.cham').forEach(e => e.remove());
    return page(x.name(o) + (count > 1 ? `, ${count} cái giống nhau` : '') + (where ? ` · ${where}` : ''), scale, h('div.md-bo', {}, f), info);
  }
  const wallPages = q => faces(q).filter(f => { const s = scene(f); return s.items.length || s.open.length; }).map(f => wallPage(q, f));
  function itemPages(list) {
    const same = new Map(); for (const o of list) { if (!isProduct(o)) continue; const k = JSON.stringify([x.name(o), o.w, o.d, o.h, colorId(o.color), colorId(o.color2 || defWhite()), o.stone, x.spec(o)]), r = roomFor(S.d, o)?.name; if (!same.has(k)) same.set(k, { o, n: 0, at: new Set() }); const q = same.get(k); q.n++; if (r) q.at.add(r); }
    return [...same.values()].map(q => itemPage(q.o, q.n, [...q.at].join(', ')));
  }
  function printMenu(at) {
    const c = current(), o = S.d.objects.find(q => q.id === obj), inRoom = r => S.d.objects.filter(q => (roomFor(S.d, q) || null) === r);
    x.under(at, () => [mode === 'tu' && o ? menu.item(icon('front'), 'In món đang xem', () => x.print(() => [itemPage(o, 1, roomFor(S.d, o)?.name)])) : c?.f && menu.item(icon('wall'), 'In tường đang xem', () => x.print(() => [wallPage(c.q, c.f)])),
      c?.q && menu.item(icon('home'), `In cả ${c.q.name}`, () => x.print(() => [...wallPages(c.q), ...itemPages(inRoom(c.q.r))])), menu.item(icon('print'), 'In trọn bộ công trình', () => x.print(allPages))], 'In mặt đứng');
  }
  const allPages = () => [...rooms().flatMap(wallPages), ...itemPages(S.d.objects)];
  let wait = false; const redraw = () => { if (!wait) { wait = true; requestAnimationFrame(() => { wait = false; render(); }); } };
  new ResizeObserver(redraw).observe(body);
  return { box, redraw, follow, showObject, showWall, allPages };
}

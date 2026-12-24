// Trang thiết kế: thư viện, thao tác, khung thông số, tự lưu. Số liệu và tiền do lõi Rust trả về.
import { View3D, Thumbs, Materials } from './view3d.js';
import { Plan } from './plan.js';
import { walls, poly, outer, bounds, snap, gaps, resize, setWallLength, setClear, setThick, setRoomThick, setArc, arcOf, arcInfo, arcFor, halfArc, closeLoop, moveEnd, pushWall, slideWall, attached, clear, closing, chainPoints, corners, depth, roomAt, readMm, fmt, clamp, isProduct, hosts, cargo, ceilingOver, setArm, tray, arm, area2, toLocal } from './geom.js';
import { joiner, elevation, layout, tiersOf, lead, endsOf, mini, zone, cabin, PRESETS, KINDS, TRIM, MIN_CABIN, MIN_ZONE } from './cabin.js';

const root = document.getElementById('tk'), id = root.dataset.id;
const copy = v => structuredClone(v);
/** Tạo phần tử: h('button.primary', {onclick}, 'Chữ') */
function h(tag, props = {}, ...kids) {
  const [name, ...cls] = tag.split('.'), el = document.createElement(name);
  if (cls.length) el.className = cls.join(' ');
  for (const [k, v] of Object.entries(props || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
    else if (k === 'color') el.style.background = v;
    else if (k in el && k !== 'list') el[k] = v; else el.setAttribute(k, v === true ? '' : v);
  }
  el.append(...kids.flat(9).filter(k => k !== null && k !== undefined && k !== false));
  return el;
}
const ICON = {
  di: 'M5 21V3h11v18M3 21h18M13 12h.5', lua: 'M3 4h18v16H3zM12 4v16M8 12h.5M15.5 12h.5', so: 'M4 5h16v14H4zM12 5v14M4 12h16', trong: 'M4 21V4h16v17M2 21h4M18 21h4',
  undo: 'M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3', redo: 'm15 14 5-5-5-5M20 9H10a6 6 0 0 0 0 12h3', rect: 'M4 5h16v14H4z', l: 'M4 4h8v8h8v8H4z', tape: 'M3 7h18v10H3zM7 7v4M11 7v6M15 7v4M19 7v6', pen: 'M4 20l4-1L20 7l-3-3L5 16zM14 6l4 4',
  fit: 'M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5', cam: 'M4 8h4l2-3h4l2 3h4v11H4zM12 16.5a3 3 0 1 0 0-6 3 3 0 0 0 0 6', print: 'M7 9V4h10v5M7 17H4V9h16v8h-3M7 14h10v6H7z', walk: 'M12 5.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3M9 21l2.5-7L9 11l2-4 3 1 1 3 3 1M14 21l-1.500-5',
  wall: 'M3 9h18v6H3zM9 9v6M15 9v6', arc: 'M3 19C3 9 9 4 21 4M8 19c0-6 4-10 13-10M3 19h5M21 4v5', keep: 'M5 4v15h15M5 13h6v6', magnet: 'M6 4v8a6 6 0 0 0 12 0V4h-4v8a2 2 0 0 1-4 0V4zM6 8h4M14 8h4',
  open: 'M4 21V3h9v18M13 5l6 2v15l-6-1M10 12h.5', dims: 'M3 12h18M6 9l-3 3 3 3M18 9l3 3-3 3',
};
const icon = n => { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('aria-hidden', 'true'); const p = document.createElementNS(s.namespaceURI, 'path'); p.setAttribute('d', ICON[n]); s.append(p); return s; };
let toastT;
function toast(msg, good) { const t = document.getElementById('toast'); t.textContent = msg; t.className = good ? 'good' : ''; t.hidden = false; clearTimeout(toastT); toastT = setTimeout(() => { t.hidden = true; }, good ? 2600 : 7000); }
const saved = t => { document.getElementById('saved').textContent = t; };
async function api(path, opt) {
  const r = await fetch(path, opt);
  if (r.redirected && r.url.endsWith('/dang-nhap')) { location = '/dang-nhap'; throw new Error('Cần đăng nhập lại'); }
  if (!r.ok) throw Object.assign(new Error(await r.text() || 'Có lỗi xảy ra.'), { status: r.status });
  return r;
}
const asJson = (method, body) => ({ method, headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) });

const DOORS = {
  di: { name: 'Cửa đi', w: 900, h: 2150, sill: 0 }, lua: { name: 'Cửa lùa / ban công', w: 2400, h: 2300, sill: 0 },
  so: { name: 'Cửa sổ', w: 1400, h: 1400, sill: 900 }, trong: { name: 'Ô trống', w: 1000, h: 2300, sill: 0 },
};
const PAINTS = ['#f2efe9', '#ffffff', '#e9e4da', '#e3d5c3', '#d9c3ae', '#dfe5e1', '#c3cec4', '#d5dde4', '#b9c4cf', '#e3e6e6', '#c9c5bd', '#8b8f8a'];
const POINTS = new Set(['o-dien', 'cong-tac', 'tu-dien', 'cap-nuoc', 'thoat-nuoc', 'ong-gas']);

// ------------------------------------------------------------- Trạng thái
let C; // danh mục: sản phẩm, đồ trang trí, vật tư
const S = {
  d: null, sel: null, info: null, mats: null, placing: null,
  picked: () => (S.sel?.type === 'object' ? S.d.objects.find(o => o.id === S.sel.id) : null),
  badIds: () => (S.info?.warnings || []).flatMap(w => w.ids),
  sizable: o => !POINTS.has(o.kind),
  gloss: o => /acrylic|bóng/i.test(C.board.get(specOf(o)?.front) || ''),
  busy: () => !!S.placing,
  opening(oid) { for (const r of hosts(S.d)) { const o = r.openings.find(q => q.id === oid); if (o) return [r, o]; } return []; },
  bay: null, // khoang đang chọn trong tủ đang chọn: { id, i, t, z }
  pick(sel) { S.sel = sel; if (S.bay && S.bay.id !== sel?.id) S.bay = null; panel(); paint(); },
  live() { paint(); if (S.sel?.type === 'free' || S.sel?.type === 'wall' || (S.sel?.type === 'object' && cabinet(S.picked()))) panel(); },
  move(o, x, y, e) { const own = o.kind === 'sp' ? true : C.decor.get(o.kind)?.item.wall; Object.assign(o, pos(snap(S.d, o, x, y, { tol: snapTol(), free: e.shiftKey, wall: own }))); S.live(); },
  stretch(o, side, size, e) {
    let v = e.shiftKey ? size : Math.round(size / 10) * 10;
    if (!e.shiftKey && (side === 'l' || side === 'r')) { const g = gaps(S.d, o)[side === 'r' ? 1 : 0]; if (g !== null && Math.abs(o.w + g - v) < snapTol() * 0.7) v = o.w + g; }
    if (side === 't') { const r = roomAt(S.d, o.x, o.y); if (r && !e.shiftKey) for (const h of [r.h, ceilingOver(r, o)]) if (Math.abs(o.z + v - h) < 60) v = h - o.z; }
    resize(o, side, v); S.live();
  },
  slideOpening(o, r, p) {
    const w = walls(r).filter(w => !w.arc).map(w => ({ w, s: (p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1], k: Math.abs((p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1]) })).filter(q => q.s > -300 && q.s < q.w.len + 300).sort((a, b) => a.k - b.k)[0];
    if (!w) return; o.wall = w.w.i; let at = Math.round((w.s - o.w / 2) / 10) * 10; const mid = (w.w.len - o.w) / 2; if (Math.abs(at - mid) < 60) at = mid;
    o.at = Math.round(clamp(at, 0, Math.max(0, w.w.len - o.w))); if (S.sel?.id !== o.id) S.pick({ type: 'opening', id: o.id }); S.live();
  },
  stretchOpening(edge, p) {
    const [r, o] = S.opening(S.sel.id), w = walls(r)[o.wall], s = Math.round(clamp((p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1], 0, w.len) / 10) * 10;
    if (edge) o.w = Math.max(200, s - o.at); else { const end = o.at + o.w; o.at = Math.min(s, end - 200); o.w = end - o.at; } S.live();
  },
  /** Đã gõ chiều dài rồi bấm lên bản vẽ: điểm bấm chỉ để chọn hướng. */
  typed(t, q) { if (t.end) return q; const v = readMm(hintBar.querySelector('input')?.value || ''), l = t.pts.at(-1); if (!l || !(v >= 50 && v <= 50000)) return q; const n = Math.hypot(q[0] - l[0], q[1] - l[1]); return n < 1 ? q : [0, 1].map(i => Math.round(l[i] + (q[i] - l[i]) * v / n)); },
  bayOf: o => (S.bay?.id === o.id && S.picked() === o ? S.bay : null), layOf, bayBox, pickAt,
  commit, addRoom, finishDraw, editDim, shape, wallPoint, arcPoint, drawn: () => hint(),
};
const pos = p => ({ x: Math.round(p.x * 100) / 100, y: Math.round(p.y * 100) / 100, rot: p.rot });
const snapTol = () => clamp(16 / plan.s, 40, 220);
const newId = () => ++S.d.next_id;
const specOf = o => o.spec || C.product.get(o.product?.id)?.product.spec || o.product?.spec;
const byParts = o => isProduct(o) && (C.product.get(o.product.id)?.product || o.product).cost_mode === 'boctach';
setArm(o => { if (!byParts(o)) return null; const s = specOf(o); return s?.shape === 'goc' ? Math.min(s.arm > 0 ? s.arm : Math.trunc(Math.min(o.w, o.d) * 2 / 3), o.w, o.d) : null; });
const nameOf = o => o.name || (isProduct(o) ? o.product.name : C.decor.get(o.kind)?.item.name) || 'Đồ vật';

// ------------------------------------------------------------- Hình khối từ lõi Rust
const shapes = new Map(), asking = new Map(), last = new Map(); let askT;
function shape(o) {
  const spec = isProduct(o) ? specOf(o) : null, by = byParts(o);
  const key = JSON.stringify([o.kind, o.w, o.d, o.h, o.stone, by, spec]);
  if (shapes.has(key)) { const r = { ...shapes.get(key), key, from: [o.w, o.d, o.h] }; last.set(o.id, r); return r; }
  asking.set(key, { key, kind: o.kind, w: o.w, d: o.d, h: o.h, stone: !!o.stone, by_spec: by, spec });
  clearTimeout(askT); askT = setTimeout(askShapes, 60);
  // Trong lúc chờ, kéo giãn tạm hình cũ.
  return last.get(o.id) || { prims: null, key, from: [o.w, o.d, o.h] };
}
async function askShapes() {
  const list = [...asking.values()]; asking.clear(); if (!list.length) return;
  try { for (let i = 0; i < list.length; i += 400) { const got = await (await api('/thiet-ke/hinh', asJson('POST', list.slice(i, i + 400)))).json(); for (const [k, v] of Object.entries(got)) shapes.set(k, v); } }
  catch (e) { toast('Không dựng được hình: ' + e.message); return; }
  if (shapes.size > 3000) for (const k of [...shapes.keys()].slice(0, 1500)) shapes.delete(k);
  paint(); if (S.picked() && cabinet(S.picked()) && !grabbing && !panBox.contains(document.activeElement)) panel();
}

// ------------------------------------------------------------- Tủ chia khoang, ghép góc
/** Tủ thùng tính theo cấu tạo, chia khoang được (tủ góc chữ L và cánh lùa có cách chia riêng). */
const boxed = o => !!o && byParts(o) && specOf(o)?.shape === 'thung', cabinet = o => boxed(o) && !(specOf(o).sliding > 0);
const J = joiner({ spec: specOf, can: boxed, plain: o => specOf({ ...o, spec: null }) });
let grabbing = false;
function layOf(o) {
  if (!cabinet(o)) return null; const s = specOf(o);
  // Tủ đã tự chia thì tính ngay tại chỗ; tủ chia tự động lấy kết quả của lõi Rust.
  const lay = s.cabins?.length ? layout(s, o.w, tiersOf(s, o.h)) : shape(o).lay; return lay ? { lay, ends: endsOf(s) } : null;
}
function bayBox(o) {
  const b = S.bayOf(o), l = b && layOf(o)?.lay, q = l?.bays[b.i]; if (!q) return null; const s = specOf(o), z = q.cabin.void && !b.t ? null : q.tiers[b.t]?.[b.z];
  return z ? { x: q.x, w: q.w, y: s.plinth + z.y, h: z.h } : { x: q.x, w: q.w, y: 0, h: s.plinth + l.tiers[0] };
}
/** Bấm vào mặt tủ trong 3D: chọn đúng khoang và ô tại điểm đó. */
function pickAt(o, x, y, up) {
  const l = layOf(o)?.lay, s = specOf(o); if (!l?.bays.length) return false; const lx = clamp(toLocal(o, x, y)[0] + o.w / 2, 0, o.w), h = up - o.z - s.plinth;
  let i = l.bays.findIndex(b => lx < b.x + b.w); if (i < 0) i = l.bays.length - 1;
  const t = l.tiers[1] && h > l.tiers[0] ? 1 : 0, z = l.bays[i].cabin.void && !t ? 0 : Math.max(0, l.bays[i].tiers[t].findIndex(q => h >= q.y)); S.bay = { id: o.id, i, t, z }; panel(); paint(); return true;
}
/** Đổi tủ sang danh sách khoang riêng để sửa; giữ nguyên hình hiện tại. */
function own(o) {
  const s = specOf(o); if (!s.cabins?.length) { const l = shape(o).lay; if (!l?.bays.length) { toast('Đang tính khoang tủ, thử lại sau giây lát'); return null; } o.spec = o.spec || copy(s); o.spec.cabins = l.bays.map(b => copy(b.cabin)); }
  else if (!o.spec) o.spec = copy(s);
  return o.spec.cabins;
}
const geoKey = o => JSON.stringify([o.x, o.y, o.z, o.rot, o.w, o.d, o.h, o.solo, o.trim, o.product?.id, { ...specOf(o), ends: 0, cabins: 0 }]);
function joinUp(again) {
  const old = new Map((base ? JSON.parse(base).objects : []).map(o => [o.id, o])), ids = new Set(again), sized = new Set();
  for (const o of S.d.objects) { const p = old.get(o.id); if (!p || geoKey(p) !== geoKey(o)) ids.add(o.id); if (p && p.w !== o.w) sized.add(o.id); old.delete(o.id); }
  for (const k of old.keys()) ids.add(k); // tủ vừa xoá: dãy kia trở lại bình thường
  if (!ids.size) return; const was = new Map(S.d.objects.map(o => [o.id, o.w])), fresh = J.join(S.d, ids, sized), cut = S.d.objects.filter(o => o.w !== was.get(o.id));
  if (fresh.length) toast(`Đã ghép góc ${fresh.map(o => nameOf(o)).join(' với ')}. ${cut.length ? cut.map(o => `${nameOf(o)} cắt còn ${fmt(o.w)} mm cho vừa chỗ.`).join(' ') : 'Cánh và ngăn kéo tránh nhau, có nẹp bù.'}`, true);
}

// ------------------------------------------------------------- Lưu, hoàn tác
let base = '', undo = [], redo = [], saveT, dirty = false, saving = null, stuck = false, rev = 0;
/** `again`: tủ cần tính lại chỗ ghép dù chưa đổi gì. */
function commit(again) {
  for (const r of hosts(S.d)) for (const o of r.openings) { o.at = Math.round(o.at); o.w = Math.round(o.w); }
  joinUp(Array.isArray(again) ? again : []);
  const now = JSON.stringify(S.d);
  if (now === base) { panel(); paint(); return; }
  undo.push(base); if (undo.length > 150) undo.shift(); redo = []; base = now; changed();
}
function changed() { dirty = true; saved('Đang lưu…'); clearTimeout(saveT); saveT = setTimeout(save, 450); panel(); paint(); toolbar(); }
function back(from, to) { if (!from.length) return; to.push(base); base = from.pop(); S.d = JSON.parse(base); if (S.sel && !exists(S.sel)) S.sel = null; S.bay = null; changed(); }
const exists = s => (s.type === 'object' ? S.d.objects.some(o => o.id === s.id) : s.type === 'opening' ? !!S.opening(s.id)[1] : s.type === 'free' ? S.d.walls.some(w => w.id === s.id) : S.d.rooms.some(r => r.id === s.id && (s.wall === undefined || s.wall < r.pts.length)));
async function save() {
  clearTimeout(saveT);
  if (saving) { await saving; if (dirty) return save(); return; }
  if (!dirty || stuck) return;
  dirty = false;
  saving = (async () => {
    try {
      const r = await (await api(`/thiet-ke/${id}`, asJson('PUT', { rev, design: S.d }))).json();
      rev = r.rev; S.info = r.info;
      saved('Đã lưu ' + new Date().toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' })); panel(); paint();
    } catch (e) {
      dirty = true;
      if (e.status === 409) { stuck = true; saved('Chưa lưu được'); banner(e.message); }
      else if (e.status) { saved('Chưa lưu được'); toast(e.message); }
      else { saved('Mất kết nối'); toast('Mất kết nối với phần mềm. Thay đổi vẫn còn trên màn hình và sẽ được lưu lại khi có kết nối.'); saveT = setTimeout(save, 5000); }
      return;
    }
  })();
  await saving; saving = null; if (dirty && !stuck) { clearTimeout(saveT); saveT = setTimeout(save, saveT ? 1500 : 450); }
}
/** Chờ lưu xong rồi mới rời trang. */
async function flush() { for (let i = 0; i < 6 && (dirty || saving); i++) { await save(); } if (dirty) throw new Error('Bản vẽ chưa lưu được nên chưa chuyển trang.'); }
function banner(msg) { root.prepend(h('div.tk-banner', {}, msg, h('button', { onclick: () => { dirty = false; location.reload(); } }, 'Tải lại trang'))); }
addEventListener('beforeunload', e => { if (dirty || saving) e.preventDefault(); });
document.addEventListener('click', e => { const a = e.target.closest('a[href]'); if (!a || a.target || a.download || !(dirty || saving)) return; e.preventDefault(); e.stopPropagation(); flush().then(() => { location = a.href; }).catch(x => toast(x.message)); }, true);

// ------------------------------------------------------------- Phòng
function addRoom(pts, place = false, name, more) {
  const last = S.d.rooms.at(-1);
  const r = { id: newId(), name: name || `Phòng ${S.d.rooms.length + 1}`, pts: pts.map(p => p.map(Math.round)), h: last?.h || 2700, thick: last?.thick || 100, wt: [], arc: [], floor: last?.floor || 'go-soi', wall: '#f2efe9', openings: [], finish: { floor: false, skirt: false, ceiling: false, paint: false }, ceil: { drop: 0, border: 450, led: false }, ...more };
  if (!place && S.d.rooms.length) { const a = bounds(S.d.rooms.flatMap(poly)), b = bounds(poly(r)); r.pts = r.pts.map(p => [p[0] - b[0] + a[2] + r.thick, p[1] - b[1] + a[1]]); }
  S.d.rooms.push(r); S.sel = { type: 'room', id: r.id }; commit(); setTool(null); fit(); return r;
}
function finishDraw() { const p = plan.tool.pts; if (p.length < 3) { toast('Cần ít nhất 3 góc để khép thành phòng'); return; } const b = bounds(p); if (b[2] - b[0] < 200 || b[3] - b[1] < 200) { toast('Phòng quá nhỏ'); return; } addRoom(p, true); }
// Tường tự do: mỗi lần bấm thêm một đoạn, dừng lúc nào cũng được. Bấm lại điểm đầu thì khép thành phòng.
const draftWall = { thick: 100, h: 0 };
function wallPoint(q) {
  const t = plan.tool, l = t.pts.at(-1), f = t.pts[0];
  if (l && Math.hypot(q[0] - l[0], q[1] - l[1]) < 50) return;
  if (l && t.curve) { t.end = [...q]; t.bend = 0; t.next = null; hint(); paint(); return; }
  if (l && t.pts.length > 2 && q[0] === f[0] && q[1] === f[1]) { t.arcs.push(0); closeWalls(); return; }
  addWall(l, q, 0);
}
/** Bấm lần ba của tường cong: chốt độ vồng, dương là sang phải theo chiều vẽ. */
function arcPoint(s) {
  const t = plan.tool, l = t.pts.at(-1), q = t.end, f = t.pts[0]; t.end = null;
  if (q[0] === f[0] && q[1] === f[1] && (t.pts.length > 2 || (s && t.arcs[0]))) { t.arcs.push(s); closeWalls(); return; }
  addWall(l, q, s);
}
function addWall(l, q, arc) {
  const t = plan.tool;
  if (l) {
    const r = roomAt(S.d, (l[0] + q[0]) / 2, (l[1] + q[1]) / 2), w = { id: newId(), a: [...l], b: [...q], h: draftWall.h || r?.h || S.d.rooms[0]?.h || 2700, thick: t.thick, arc, wall: r?.wall || '#f2efe9', openings: [] };
    S.d.walls.push(w); t.ids.push(w.id); t.arcs.push(arc); commit();
  }
  t.pts.push([...q]); t.next = null; hint(); paint();
}
function closeWalls() {
  const t = plan.tool, mine = S.d.walls.filter(w => t.ids.includes(w.id));
  const { pts, arc } = closeLoop(t.pts, t.arcs, t.thick);
  if (Math.abs(area2(poly({ pts, arc }))) < 2 * 90000) { toast('Vòng tường quá nhỏ để thành phòng'); return; }
  S.d.walls = S.d.walls.filter(w => !t.ids.includes(w.id));
  addRoom(pts, true, null, { arc, thick: t.thick, ...(mine[0] && { h: mine[0].h }) });
  toast('Tường đã khép kín nên thành một phòng, có sàn và tính được m².', true);
}
function setTool(t) { if (t && S.sel) S.pick(null); plan.tool = t; plan.mark = null; S.placing = null; if (t && view === '3d') setView('2d'); if (t && innerWidth < 900) root.classList.remove('lib'); library(); hint(); paint(); }
function hint(t = plan.tool) {
  const text = S.placing ? 'Bấm vào chỗ muốn đặt. Esc để thôi.' : t?.kind === 'rect' ? 'Kéo chuột chéo từ góc này sang góc kia của phòng' : t?.kind === 'draw' ? (t.pts.length ? 'Bấm góc tiếp theo, hoặc gõ chiều dài rồi bấm về hướng muốn vẽ. Bấm lại điểm đầu để khép.' : 'Bấm góc đầu tiên của phòng') : t?.end ? 'Rê chuột để uốn cong rồi bấm, hoặc gõ bán kính và Enter.' : t?.kind === 'wall' ? (t.pts.length ? 'Bấm điểm cuối tường, hoặc gõ chiều dài rồi bấm về hướng muốn vẽ.' : 'Bấm điểm đầu của tường. Tường không cần khép kín.') : '';
  const long = (t?.kind === 'draw' || t?.kind === 'wall') && t.pts.length ? h('input.num', { placeholder: t.end ? 'Bán kính' : 'Dài mm', inputMode: 'decimal', 'aria-label': t.end ? 'Bán kính tường cong' : 'Chiều dài đoạn đang vẽ', 'data-f': 'dai', onkeydown: e => { e.stopPropagation(); if (e.key === 'Enter') { e.preventDefault(); byLength(readMm(e.target.value)); } if (e.key === 'Escape') { e.target.blur(); if (!e.target.value) setTool(null); else e.target.value = ''; } } }) : null;
  hintBar.replaceChildren(...(text ? [h('span', {}, text), long, t?.kind === 'wall' && !t.end && h('div.tk-seg', { role: 'group', 'aria-label': 'Kiểu tường' }, [['Thẳng', false], ['Cong', true]].map(([n, v]) => h('button' + (!!t.curve === v ? '.on' : ''), { type: 'button', 'aria-pressed': String(!!t.curve === v), onclick: () => { t.curve = v; hint(); library(); } }, n))), t?.kind === 'wall' && t.ids.length > 0 && h('button', { onclick: () => setTool(null) }, 'Xong'), t?.kind === 'draw' && h('button', { onclick: finishDraw }, 'Khép phòng'), h('button', { onclick: () => { cancelPlacing(); setTool(null); } }, 'Thôi')].filter(Boolean) : [])); hintBar.hidden = !text;
}
/** Đặt điểm tiếp theo đúng chiều dài vừa gõ, theo hướng con trỏ. */
function byLength(v) {
  const t = plan.tool, l = t.pts.at(-1);
  if (t.end) { const c = Math.hypot(t.end[0] - l[0], t.end[1] - l[1]); if (v === null || v < c / 2 || v > 1000000) { toast(`Bán kính phải từ ${fmt(Math.ceil(c / 2))} mm, bằng nửa khoảng cách hai đầu tường`); return; } arcPoint(arcFor(v, c, Math.sign(t.bend) || 1, Math.abs(t.bend) > c / 2)); return; }
  if (v === null || v < 50 || v > 50000) { toast('Gõ chiều dài từ 50 đến 50.000 mm'); return; }
  const n = t.next, p = t.pts.at(-2), dir = n && Math.hypot(n[0] - l[0], n[1] - l[1]) > 1 ? [n[0] - l[0], n[1] - l[1]] : p ? [p[1] - l[1], l[0] - p[0]] : [1, 0], k = v / Math.hypot(...dir), q = [Math.round(l[0] + dir[0] * k), Math.round(l[1] + dir[1] * k)];
  if (t.kind === 'wall') wallPoint(q); else { t.pts.push(q); t.next = null; hint(); paint(); }
  const x = Math.min(...[plan.X(q[0]), plan.w - plan.X(q[0]), plan.Y(q[1]), plan.h - plan.Y(q[1])]); if (x < 30 && plan.tool) plan.fit(bounds([...hosts(S.d).flatMap(r => r.a ? [r.a, r.b] : poly(r)), ...plan.tool.pts]));
}
/** Sửa số đo ngay trên bản vẽ. */
function editDim(b) {
  if ((b.act === 'clear' || b.act === 'thick') && S.sel?.id !== b.r.id) S.pick(b.r.a ? { type: 'free', id: b.r.id } : { type: 'wall', id: b.r.id, wall: b.i }); // tô cam bức tường sắp dời
  const box = pop, inp = h('input.num', { value: fmt(b.v), inputMode: 'decimal', 'aria-label': 'Số đo (mm)' }); let done = false;
  const close = ok => {
    if (done) return; done = true; box.hidden = true; if (!ok) return;
    const v = readMm(inp.value); if (v === null || v < 0 || v > 50000) { toast('Số đo chưa hợp lệ'); return; } if (v === b.v) return;
    if (b.act === 'len') { if (v < 100 || !setWallLength(S.d, b.r, b.i, v, S.sel?.type === 'wall' && S.sel.id === b.r.id ? S.sel.wall : undefined)) { toast('Không đặt được số đo này vì tường kề quá ngắn'); return; } }
    else if (b.act === 'flen') { if (!setFree(b.r, v)) return; }
    else if (b.act === 'clear') { const to = setClear(S.d, b.r, b.i, b.side, v); if (!to) { toast('Không dời được tới đó vì tường nối vào quá ngắn'); return; } if (!b.r.a) S.sel = { type: 'wall', id: b.r.id, wall: to(b.i) }; }
    else if (b.act === 'thick') { if (!thicken(b.r, b.i, v)) return; }
    else if (b.act === 'radius') { if (!setRadius(b.r, b.i, v)) return; }
    else if (b.act === 'gap') setGap(S.picked(), b.side, v); else resize(S.picked(), 'r', Math.max(30, v));
    commit();
  };
  inp.addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter') close(true); if (e.key === 'Escape') close(false); });
  inp.addEventListener('blur', () => close(true));
  box.replaceChildren(inp, h('span', {}, b.act === 'clear' ? 'mm thông thủy' : 'mm')); box.style.left = clamp(b.x - 60, 4, plan.w - 130) + 'px'; box.style.top = clamp(b.y - 20, 4, plan.h - 44) + 'px'; box.hidden = false; setTimeout(() => { inp.focus(); inp.select(); });
}
/** Đổi chiều dài tường tự do: dời đầu không tựa vào tường khác, mặc định là đầu b; tường nối ở đó tịnh tiến theo. */
function setFree(w, v) {
  v = Math.max(50, v); const l = Math.hypot(w.b[0] - w.a[0], w.b[1] - w.a[1]) || 1, to = (p, q) => [0, 1].map(i => p[i] + (q[i] - p[i]) * v / l), was = JSON.stringify([w.a, w.b]);
  const held = p => S.d.rooms.some(r => walls(r).some(f => { const k = (p[0] - f.a[0]) * f.n[0] + (p[1] - f.a[1]) * f.n[1], s = (p[0] - f.a[0]) * f.u[0] + (p[1] - f.a[1]) * f.u[1]; return k < 2 && k > -f.thick - 2 && s > -2 && s < f.len + 2; }));
  for (const k of held(w.b) && !held(w.a) ? ['a', 'b'] : ['b', 'a']) if (moveEnd(S.d, w, k, to(w[k === 'a' ? 'b' : 'a'], w[k]), true) && JSON.stringify([w.a, w.b]) !== was) return true;
  toast('Không đặt được chiều dài này vì tường nối vào quá ngắn'); return false;
}
function thicken(r, i, v) {
  if (v < 30 || v > 600) { toast('Tường dày từ 30 đến 600 mm'); return false; }
  if (i === null ? setRoomThick(S.d, r, v) : setThick(S.d, r, i, v)) return true;
  toast('Không đổi được vì phòng bên cạnh quá hẹp'); return false;
}
const ends = (r, i) => (r.a ? [r.a, r.b] : [r.pts[i], r.pts[(i + 1) % r.pts.length]]);
function setRadius(r, i, v) {
  const [a, b] = ends(r, i), c = Math.hypot(b[0] - a[0], b[1] - a[1]), s = arcOf(r, i);
  if (v < Math.floor(c / 2)) { toast(`Bán kính phải từ ${fmt(Math.ceil(c / 2))} mm, bằng nửa khoảng cách hai đầu tường`); return false; }
  return setArc(r, i, arcFor(v, c, Math.sign(s) || 1, Math.abs(s) > c / 2));
}
/** Ô chỉnh độ cong của một bức tường; tường thẳng thì chỉ có nút uốn cong. */
function arcTools(r, i) {
  const s = arcOf(r, i), [a, b] = ends(r, i), c = Math.hypot(b[0] - a[0], b[1] - a[1]), put = v => { if (!setArc(r, i, v)) { toast('Hãy dời hoặc xoá cửa trên tường này trước khi uốn cong'); return; } commit(); };
  if (!s) return h('div.tk-row', {}, h('button', { onclick: () => { const w = walls(r)[i], out = r.a ? 1 : -Math.sign(w.n[0] * -w.u[1] + w.n[1] * w.u[0]); put(out * Math.round(c * 0.02) * 10); } }, 'Uốn cong tường này'));
  const k = arcInfo(a, b, s);
  return h('div.tk-thick', {}, h('div.tk-2', {}, mm('Bán kính', Math.round(Math.abs(k.r)), v => setRadius(r, i, v), { min: 1, max: 1000000 }), mm('Độ vồng', Math.abs(s), v => { setArc(r, i, Math.sign(s) * v); }, { min: 1, max: Math.floor(c) })),
    h('div.tk-row', {}, h('button', { onclick: () => put(-s) }, 'Đổi chiều cong'), h('button', { onclick: () => put(0) }, 'Nắn thẳng')), h('p.mute', {}, `Dài theo cung ${fmt(k.len)} mm. Kéo chấm giữa cung để chỉnh.`));
}
/** Ô bề dày kèm các cỡ tường hay gặp. */
const thickTools = (r, i, v, label) => h('div.tk-thick', {}, mm(label, v, x => thicken(r, i, x), { min: 30, max: 600 }), h('div.tk-seg', { role: 'group', 'aria-label': label }, [70, 100, 110, 150, 200, 220].map(x => h('button' + (x === v ? '.on' : ''), { type: 'button', onclick: () => { if (thicken(r, i, x)) commit(); } }, String(x)))));
/** Khoảng thông thủy hai phía của tường đang chọn. */
function clearTools(r, i) {
  const c = clear(S.d, r, i), list = [['front', c.front], ['back', c.back]].filter(q => q[1]); if (!list.length) return null;
  const dir = m => { const x = m.q[0] - m.p[0], y = m.q[1] - m.p[1]; return Math.abs(x) > Math.abs(y) ? (x > 0 ? 'sang phải' : 'sang trái') : y > 0 ? 'xuống dưới' : 'lên trên'; };
  return h('div.tk-thick', {}, h('h4', {}, 'Thông thủy tới tường đối diện'), h('div.tk-2', {}, list.map(([k, m]) => mm(`Đo ${dir(m)}`, Math.round(m.v), v => { const to = setClear(S.d, r, i, k, v); if (!to) { toast('Không dời được tới đó vì tường nối vào quá ngắn'); return false; } if (!r.a) S.sel = { type: 'wall', id: r.id, wall: to(i) }; }, { min: 0, max: 50000 }))));
}
function setGap(o, side, v) { const g = gaps(S.d, o)[side]; if (g === null) return; const k = (side ? 1 : -1) * (g - v), a = o.rot * Math.PI / 180; o.x += Math.cos(a) * k; o.y += Math.sin(a) * k; }
function fillWall(o) { const [l, r] = gaps(S.d, o); if (l === null && r === null) { toast('Không có tường hay tủ hai bên để kéo tới'); return; } if (l) resize(o, 'l', o.w + l); if (r) resize(o, 'r', o.w + r); commit(); }
const rotate = (o, a) => { o.rot = (o.rot + a + 360) % 360; const r = roomAt(S.d, o.x, o.y); if (r) for (const w of walls(r)) { if (w.arc) continue; const m = Math.min(...corners(o).map(p => (p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1])); if (m < 0 && m > -3000) { o.x -= w.n[0] * m; o.y -= w.n[1] * m; } } commit(); };
function duplicate(o) { const c = copy(o); c.id = newId(); const a = o.rot * Math.PI / 180, [, r] = gaps(S.d, o), k = r === null || r >= o.w ? o.w : -o.w; c.x += Math.cos(a) * k; c.y += Math.sin(a) * k; S.d.objects.push(c); S.sel = { type: 'object', id: c.id }; commit(); }
function duplicateRoom(r) {
  const c = copy(r), b = bounds(poly(r)), all = bounds(S.d.rooms.flatMap(poly)), dx = all[2] + Math.max(r.thick, ...(r.wt || [])) - b[0]; c.id = newId(); c.name = r.name + ' (2)'; c.openings.forEach(o => { o.id = newId(); }); c.pts = r.pts.map(p => [p[0] + dx, p[1]]);
  const g = cargo(S.d, r), doors = q => { q.openings.forEach(o => { o.id = newId(); }); return q; };
  for (const o of g.objects) S.d.objects.push({ ...copy(o), id: newId(), x: o.x + dx });
  for (const q of g.rooms) S.d.rooms.push(doors({ ...copy(q), id: newId(), pts: q.pts.map(p => [p[0] + dx, p[1]]) }));
  for (const w of g.walls) S.d.walls.push(doors({ ...copy(w), id: newId(), a: [w.a[0] + dx, w.a[1]], b: [w.b[0] + dx, w.b[1]] }));
  S.d.rooms.push(c); S.sel = { type: 'room', id: c.id }; commit(); fit();
}
function remove(s = S.sel) {
  if (!s) return;
  if (s.type === 'object') S.d.objects = S.d.objects.filter(o => o.id !== s.id);
  else if (s.type === 'opening') { const [r, o] = S.opening(s.id); r.openings = r.openings.filter(q => q !== o); }
  else if (s.type === 'free') S.d.walls = S.d.walls.filter(w => w.id !== s.id);
  else if (s.type === 'room') { const r = S.d.rooms.find(q => q.id === s.id), inside = S.d.objects.filter(o => roomAt(S.d, o.x, o.y) === r); if (inside.length && !confirm(`Xoá “${r.name}” cùng ${inside.length} đồ vật bên trong?`)) return; S.d.objects = S.d.objects.filter(o => !inside.includes(o)); S.d.rooms = S.d.rooms.filter(q => q !== r); }
  else return;
  S.sel = null; commit(); toast('Đã xoá. Bấm Hoàn tác nếu xoá nhầm.', true);
}

// ------------------------------------------------------------- Đặt đồ từ thư viện
function makeObject(card) {
  if (card.product) { const p = card.product; return { id: 0, kind: 'sp', name: '', x: 0, y: 0, z: p.elev, rot: 0, w: p.w, d: p.d, h: p.h, color: lastColor.color, color2: lastColor.color2, product: copy(p), spec: null, stone: p.cost_mode === 'boctach' && p.spec.top_rails, skip: false }; }
  const e = card.item; return { id: 0, kind: e.kind, name: '', x: 0, y: 0, z: e.z, rot: 0, w: e.size[0], d: e.size[1], h: e.size[2], color: e.color, color2: '', product: null, spec: null, stone: false, skip: false };
}
const lastColor = { color: 'soi', color2: 'trang' };
/** Đặt lên mặt tủ / dưới gầm: chỉnh cao độ theo thứ đang có tại chỗ đó. */
function restOn(o) {
  if (!['chau', 'bep-tu', 'lavabo', 'lo-nuong', 'may-tinh', 'den-ban', 'cay-nho', 'tv'].includes(o.kind)) return;
  const under = S.d.objects.filter(q => q !== o && q.kind !== 'tham' && !POINTS.has(q.kind) && q.z < 500 && q.h > 300 && q.h < 1100 && Math.abs((o.x - q.x) * Math.cos(q.rot * Math.PI / 180) + (o.y - q.y) * Math.sin(q.rot * Math.PI / 180)) < q.w / 2 && Math.abs(-(o.x - q.x) * Math.sin(q.rot * Math.PI / 180) + (o.y - q.y) * Math.cos(q.rot * Math.PI / 180)) < depth(q) / 2 + 60);
  const t = under.map(q => q.z + q.h + (q.stone ? 40 : 0)).sort((a, b) => b - a)[0]; if (t && !(o.kind === 'tv' && t < 600)) o.z = t;
}
function placeAt(e) {
  const P = S.placing, over = document.elementFromPoint(e.clientX, e.clientY); let p = null;
  if (over === plan.el) p = plan.at(e); else if (v3 && over === v3.el) p = v3.floor(e);
  if (!p) { if (P.on) unplace(); paint(); return; }
  if (P.door) {
    let best = null;
    for (const r of hosts(S.d)) for (const w of walls(r)) { if (w.arc) continue; const s = (p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1], k = Math.abs((p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1]); if (s > 0 && s < w.len && k < 900 && (!best || k < best.k) && w.len >= 300) best = { r, w, s, k }; }
    unplace(); if (best) { const o = P.door; o.w = Math.min(P.width, Math.round(best.w.len)); o.wall = best.w.i; o.h = Math.min(o.h, best.r.h - o.sill); let at = Math.round((best.s - o.w / 2) / 10) * 10; const mid = (best.w.len - o.w) / 2; if (Math.abs(at - mid) < 80) at = mid; o.at = Math.round(clamp(at, 0, best.w.len - o.w)); best.r.openings.push(o); P.on = true; }
  } else {
    const o = P.o; Object.assign(o, pos(snap(S.d, o, p[0], p[1], { tol: snapTol(), wall: P.wall }))); restOn(o);
    if (!P.on) { S.d.objects.push(o); P.on = true; }
  }
  paint();
}
function unplace() { const P = S.placing; if (!P) return; S.d.objects = S.d.objects.filter(o => o !== P.o); if (P.door) for (const r of hosts(S.d)) r.openings = r.openings.filter(o => o !== P.door); P.on = false; }
function cancelPlacing() { if (!S.placing) return; unplace(); S.placing = null; hint(); library(); paint(); }
function drop() { const P = S.placing; S.placing = null; hint(); if (P.on) { S.sel = P.door ? { type: 'opening', id: P.door.id } : { type: 'object', id: P.o.id }; if (P.o?.kind === 'sp') openPanel('chon'); commit(); } library(); }
function startPlacing(card) {
  if (!hosts(S.d).length) { toast('Hãy dựng phòng hoặc vẽ tường trước, rồi đặt đồ vào.'); return false; }
  plan.tool = null; S.sel = null;
  if (card.door) { const k = DOORS[card.door]; S.placing = { card, width: k.w, door: { id: newId(), kind: card.door, wall: 0, at: 0, w: k.w, h: k.h, sill: k.sill, flip: false, out: false } }; }
  else { const o = makeObject(card); o.id = newId(); S.placing = { card, o, wall: card.product ? true : card.item.wall }; shape(o); }
  hint(); return true;
}
/** Kéo thả từ thẻ; chạm nhẹ thì chuyển sang chế độ "bấm để đặt". */
function dragCard(el, card) {
  el.addEventListener('pointerdown', e => {
    if (e.button) return; const x = e.clientX, y = e.clientY; let on = false;
    const mv = q => { if (!on) { const dx = q.clientX - x, dy = q.clientY - y; if (Math.hypot(dx, dy) < 8 || (q.pointerType === 'touch' && Math.abs(dy) > Math.abs(dx))) return; if (!startPlacing(card)) { stop(); return; } on = true; try { el.releasePointerCapture(q.pointerId); } catch { /* chưa giữ */ } document.body.classList.add('tk-drag'); } q.preventDefault(); placeAt(q); };
    const stop = () => { removeEventListener('pointermove', mv); removeEventListener('pointerup', up); removeEventListener('pointercancel', no); document.body.classList.remove('tk-drag'); };
    const up = q => { stop(); if (on) { placeAt(q); if (S.placing?.on) { drop(); root.classList.remove('lib'); } else cancelPlacing(); } };
    const no = () => { stop(); if (on) cancelPlacing(); };
    addEventListener('pointermove', mv, { passive: false }); addEventListener('pointerup', up); addEventListener('pointercancel', no);
  });
  el.addEventListener('dragstart', e => e.preventDefault());
  el.addEventListener('click', () => { if (S.placing) { cancelPlacing(); if (S.placing?.card === card) return; } if (startPlacing(card)) { root.classList.remove('lib'); library(); } });
}

// ------------------------------------------------------------- Khung trang
let view = 'both', plan, v3 = null, tab = 'phong', find = '', side = 'gia';
const libBox = h('aside.tk-lib', { 'aria-label': 'Thư viện' }), panBox = h('aside.tk-pan', { 'aria-label': 'Thông số' }), stage = h('div.tk-stage'), hintBar = h('div.tk-hint', { hidden: true }), pop = h('div.tk-pop', { hidden: true }), bar = h('div.tk-bar'), views = h('div.tk-views'), sheet = h('div.tk-print');
const P2 = h('div.tk-2d', {}, h('canvas', { 'aria-label': 'Mặt bằng' }), pop), P3 = h('div.tk-3d', {}, h('canvas', { 'aria-label': 'Phối cảnh 3D' })), walkPad = h('div.tk-walk', { hidden: true });
let wait3 = false;
function paint() { plan?.draw(); if (v3 && !wait3) { wait3 = true; requestAnimationFrame(() => { wait3 = false; if (view !== '2d') v3.sync(); }); } }
function fit() { plan.fit(); v3?.fit(); }
function setView(v) { view = v; stage.dataset.view = v; try { localStorage.setItem('tk-view', v); } catch { /* bỏ qua */ } toolbar(); requestAnimationFrame(() => { plan.size(); v3?.size(); fit(); paint(); }); }
const btn = (ic, text, onclick, o = {}) => h('button' + (o.on ? '.on' : ''), { onclick, title: o.title || text, disabled: o.off, 'aria-pressed': o.on === undefined ? undefined : String(!!o.on), 'aria-label': text }, icon(ic), o.wide && h('span', {}, text));
function toolbar() {
  const seg = (v, t) => h('button' + (view === v ? '.on' : ''), { onclick: () => setView(v), 'aria-pressed': String(view === v) }, t);
  bar.replaceChildren(
    h('button.tk-only', { onclick: () => { root.classList.toggle('lib'); root.classList.remove('pan'); } }, 'Thư viện'),
    h('input.tk-name', { value: S.d.name, 'aria-label': 'Tên công trình', placeholder: 'Tên công trình', onchange: e => { S.d.name = e.target.value; commit(); } }),
    btn('undo', 'Hoàn tác', () => back(undo, redo), { off: !undo.length, title: 'Hoàn tác (Ctrl+Z)' }), btn('redo', 'Làm lại', () => back(redo, undo), { off: !redo.length, title: 'Làm lại (Ctrl+Y)' }),
    h('div.tk-seg', { role: 'group', 'aria-label': 'Kiểu xem' }, seg('2d', 'Mặt bằng'), seg('both', 'Cả hai'), seg('3d', '3D')),
    btn('fit', 'Vừa màn hình', fit), btn('dims', 'Số đo', () => { plan.dims = !plan.dims; toolbar(); paint(); }, { on: plan.dims }),
    btn('magnet', 'Bắt điểm', () => { plan.magnet = !plan.magnet; toolbar(); toast(plan.magnet ? 'Đã bật bắt điểm: góc, trung điểm, giao điểm, cạnh tường' : 'Đã tắt bắt điểm', true); }, { on: plan.magnet, title: 'Bắt điểm vào góc, trung điểm, giao điểm, cạnh tường (F3)' }),
    btn('keep', 'Giữ góc', () => { plan.keep = !plan.keep; toolbar(); toast(plan.keep ? 'Kéo góc phòng, đầu tường: các tường giữ nguyên hướng' : 'Kéo góc phòng, đầu tường: tường được phép xiên', true); }, { on: plan.keep, title: 'Giữ nguyên góc giữa các tường khi kéo chấm tròn. Giữ Alt để tạm đổi.' }),
    v3 && btn('open', 'Mở cánh', () => { v3.setOpen(!v3.open); toolbar(); }, { on: v3.open, wide: true }), v3 && btn('walk', 'Đi trong phòng', walk, { on: !!v3.walk, wide: true }),
    v3 && btn('cam', 'Lưu ảnh 3D', photo), btn('print', 'In bản vẽ', printSheet),
    h('button.tk-only.tk-end', { onclick: () => { root.classList.toggle('pan'); root.classList.remove('lib'); } }, 'Thông số'));
}
function walk() {
  if (v3.walk) { v3.stopWalk(); return; }
  if (!S.d.rooms.length) { toast('Hãy dựng phòng trước.'); return; }
  const o = S.picked(), r = S.d.rooms.find(q => q.id === S.sel?.id) || (o && roomAt(S.d, o.x, o.y)) || S.d.rooms[0];
  if (view === '2d') setView('3d'); S.sel = null; v3.startWalk(r); walkPad.hidden = false; panel(); toolbar(); v3.sync();
}
const fileName = () => (S.d.name || 'thiet-ke').normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/đ/g, 'd').replace(/Đ/g, 'D').replace(/[^\w-]+/g, '-').replace(/^-+|-+$/g, '').toLowerCase() || 'thiet-ke';
function photo() { if (view === '2d') setView('both'); requestAnimationFrame(() => requestAnimationFrame(() => { v3.sync(); const a = h('a', { href: v3.shot(), download: `${fileName()}-3d.png` }); a.click(); toast('Đã lưu ảnh 3D vào thư mục tải xuống', true); })); }
async function printSheet() {
  try { await flush(); } catch (e) { toast(e.message); return; }
  if (v3) { v3.sync(); }
  const imgs = [plan.shot(), v3 && v3.shot(1800, 1050)].filter(Boolean).map(src => h('img', { src, alt: '' }));
  await Promise.all(imgs.map(i => i.decode().catch(() => { })));
  const c = S.d.customer;
  sheet.replaceChildren(h('header', {}, h('b', {}, C.company), h('h1', {}, S.d.name || 'Bản vẽ bố trí nội thất'), h('p', {}, [c.name, c.phone, c.address].filter(Boolean).join(' · '))), h('h2', {}, 'Mặt bằng bố trí (mm)'), imgs[0], imgs[1] ? h('section', {}, h('h2', {}, 'Phối cảnh'), imgs[1]) : '',
    h('h2', {}, 'Danh mục nội thất'), h('table', {}, h('thead', {}, h('tr', {}, ...['Vị trí', 'Hạng mục', 'Số lượng', 'Khối lượng'].map(t => h('th', {}, t)))), h('tbody', {}, S.info.lines.flatMap(l => l.rows.map((r, i) => h('tr', {}, h('td', {}, i ? '' : l.room), h('td', {}, r.name), h('td', {}, String(r.count)), h('td', {}, `${r.qty} ${r.unit}`)))))));
  document.title = `${S.d.name || 'Thiết kế'} · Bản vẽ`; print();
}

// ------------------------------------------------------------- Thư viện (trái)
let thumbs = new Map();
const cardKey = c => (c.door ? 'd:' + c.door : c.product ? 'p:' + c.product.id : 'k:' + c.item.kind);
function card(c) {
  const name = c.door ? DOORS[c.door].name : c.product ? c.product.name : c.item.name, z = c.door ? [DOORS[c.door].w, DOORS[c.door].h] : c.product ? [c.product.w, c.product.d, c.product.h] : c.item.size;
  const pic = c.door ? h('span.tk-ic', {}, icon(c.door)) : h('img', { alt: '', width: 176, height: 132, src: thumbs.get(cardKey(c)) || undefined, 'data-k': undefined });
  const el = h('button.tk-card' + (S.placing?.card === c ? '.on' : ''), { type: 'button', title: `Kéo “${name}” vào phòng` }, pic, h('b', {}, name), h('small', {}, z.map(fmt).join(' × ')), c.product && h('small.tk-price', {}, c.price));
  if (!c.door) el.dataset.thumb = cardKey(c);
  dragCard(el, c); return el;
}
const fold = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/đ/gi, 'd').toLowerCase();
const doorCards = Object.keys(DOORS).map(door => ({ door }));
function library() {
  const keepY = libBox.querySelector('.tk-list')?.scrollTop || 0, t = plan.tool;
  const tabs = [['phong', 'Phòng & cửa'], ['go', 'Tủ, đồ gỗ'], ['khac', 'Đồ trang trí']];
  const groups = (list, g) => { const m = new Map(); for (const c of list) { const k = g(c); if (!m.has(k)) m.set(k, []); m.get(k).push(c); } return [...m].flatMap(([k, l]) => [h('h4', {}, k), h('div.tk-cards', {}, l.map(card))]); };
  let body;
  const q = fold(find.trim()), hit = c => fold(c.product ? c.product.name + ' ' + c.product.group : c.item.name + ' ' + c.item.group).includes(q);
  if (q) { const l = [...C.products, ...C.decors].filter(hit); body = l.length ? groups(l, c => (c.product ? 'Tủ, đồ gỗ' : 'Đồ trang trí')) : [h('p.mute', {}, 'Không có mẫu nào khớp.')]; }
  else if (tab === 'phong') body = t?.kind === 'survey' ? survey() : roomTools();
  else if (tab === 'go') body = [h('p.mute', {}, 'Đo và tính tiền theo Bảng giá của xưởng.'), ...groups(C.products, c => c.product.group)];
  else body = groups(C.decors, c => c.item.group);
  libBox.replaceChildren(h('div.tk-tabs', { role: 'tablist' }, tabs.map(([k, n]) => h('button' + (tab === k && !q ? '.on' : ''), { role: 'tab', 'aria-selected': String(tab === k), onclick: () => { tab = k; find = ''; if (t?.kind === 'survey' && k !== 'phong') plan.tool = null; library(); libBox.querySelector('.tk-list').scrollTop = 0; } }, n))),
    h('input.tk-find', { type: 'search', placeholder: 'Tìm mẫu…', 'aria-label': 'Tìm mẫu', value: find, oninput: e => { find = e.target.value; const at = e.target.selectionStart; library(); const f = libBox.querySelector('.tk-find'); f.focus(); f.setSelectionRange(at, at); } }),
    h('div.tk-list', {}, body));
  libBox.querySelector('.tk-list').scrollTop = keepY;
}
const field = (label, value, set, o = {}) => h('label.f' + (o.cls ? '.' + o.cls : ''), {}, h('span', {}, label), h('span.box', {}, h('input.num', { value, inputMode: 'decimal', 'data-f': o.k || label, onchange: e => set(e.target.value, e.target) }), o.unit !== '' && h('i', {}, o.unit || 'mm')));
const mm = (label, value, set, o = {}) => field(label, value === null || value === undefined ? '' : fmt(value), (t, el) => { const v = readMm(t); if (v === null || v < (o.min ?? 1) || v > (o.max ?? 20000)) { toast(`${label}: nhập số từ ${fmt(o.min ?? 1)} đến ${fmt(o.max ?? 20000)} mm`); el.value = fmt(value); return; } if (set(v) === false) { el.value = value === null ? '' : fmt(value); return; } commit(); }, o);
const draft = { w: 4000, l: 3500, h: 2700, w2: 1500, l2: 1500, kind: 'rect' };
const newWall = (curve = false, from) => ({ kind: 'wall', pts: from ? [[...from]] : [], ids: [], arcs: [], thick: draftWall.thick, curve });
function roomTools() {
  const num = (label, k) => field(label, fmt(draft[k]), (t, el) => { const v = readMm(t); if (v === null || v < 300 || v > 50000) { toast('Nhập số từ 300 đến 50.000 mm'); el.value = fmt(draft[k]); return; } draft[k] = v; });
  const l = draft.kind === 'l';
  const make = () => { document.activeElement?.blur(); const { w, l: d, w2, l2 } = draft; if (l && (w2 >= w || l2 >= d)) { toast('Phần khuyết phải nhỏ hơn phòng'); return; } const r = addRoom(l ? [[0, 0], [w, 0], [w, d - l2], [w - w2, d - l2], [w - w2, d], [0, d]] : [[0, 0], [w, 0], [w, d], [0, d]]); if (r.h !== draft.h) { r.h = draft.h; commit(); } };
  const tool = (ic, name, note, fn, on) => h('button.tk-tool' + (on ? '.on' : ''), { type: 'button', onclick: fn }, icon(ic), h('span', {}, h('b', {}, name), h('small', {}, note)));
  return [
    h('form.tk-room', { onsubmit: e => { e.preventDefault(); make(); } }, h('h4', {}, 'Nhập kích thước lọt lòng'),
      h('div.tk-seg', {}, h('button' + (l ? '' : '.on'), { type: 'button', onclick: () => { draft.kind = 'rect'; library(); } }, 'Chữ nhật'), h('button' + (l ? '.on' : ''), { type: 'button', onclick: () => { draft.kind = 'l'; library(); } }, 'Chữ L')),
      h('div.tk-3', {}, num('Ngang', 'w'), num('Dọc', 'l'), num('Cao', 'h')), l && h('div.tk-2', {}, num('Khuyết ngang', 'w2'), num('Khuyết dọc', 'l2')), h('button.primary', {}, '+ Thêm phòng')),
    h('h4', {}, 'Hoặc vẽ trên mặt bằng'),
    tool('wall', 'Vẽ tường tự do', 'Vách ngăn, tường lửng; không cần khép kín', () => setTool(plan.tool?.kind === 'wall' && !plan.tool.curve ? null : newWall()), plan.tool?.kind === 'wall' && !plan.tool.curve),
    tool('arc', 'Vẽ tường cong', 'Bấm hai đầu, rê chuột để uốn rồi bấm lần ba', () => setTool(plan.tool?.kind === 'wall' && plan.tool.curve ? null : newWall(true)), plan.tool?.kind === 'wall' && !!plan.tool.curve),
    plan.tool?.kind === 'wall' && h('div.tk-2', {}, field('Dày tường', fmt(draftWall.thick), (t, el) => { const v = readMm(t); if (v === null || v < 30 || v > 600) { toast('Tường dày từ 30 đến 600 mm'); el.value = fmt(draftWall.thick); return; } draftWall.thick = v; plan.tool.thick = v; paint(); }), field('Cao tường', draftWall.h ? fmt(draftWall.h) : 'tới trần', (t, el) => { const v = readMm(t); draftWall.h = v >= 100 && v <= 12000 ? v : 0; el.value = draftWall.h ? fmt(v) : 'tới trần'; })),
    tool('tape', 'Đo vòng quanh phòng', 'Nhập lần lượt từng tường theo sổ khảo sát', () => { const b = S.d.rooms.length ? bounds(S.d.rooms.flatMap(r => outer(r))) : [0, 0, 0, 0]; setTool({ kind: 'survey', steps: [], at: S.d.rooms.length ? [b[2] + 200, b[1] + 100] : [0, 0] }); }),
    tool('rect', 'Kéo khung chữ nhật', 'Kéo bên trong phòng có sẵn để dựng phòng con', () => setTool(plan.tool?.kind === 'rect' ? null : { kind: 'rect' }), plan.tool?.kind === 'rect'),
    tool('pen', 'Vẽ từng góc', 'Bấm từng góc, phòng hình gì cũng được', () => setTool(plan.tool?.kind === 'draw' ? null : { kind: 'draw', pts: [] }), plan.tool?.kind === 'draw'),
    h('h4', {}, 'Cửa'), h('div.tk-cards', {}, doorCards.map(card)),
    h('h4', {}, 'Hiện trạng công trình'), h('div.tk-cards', {}, C.decors.filter(c => c.item.group === 'Hiện trạng').map(card)),
  ];
}
// Nhập số đo theo sổ khảo sát: đi một vòng quanh phòng, mỗi tường một dòng.
const ARROW = { 0: '→', 90: '↓', 180: '←', 270: '↑' };
function survey() {
  const t = plan.tool, inp = h('input.num', { inputMode: 'decimal', placeholder: 'Dài tường, vd 3650', 'aria-label': 'Chiều dài tường', 'data-f': 'survey' });
  const add = dir => { const v = readMm(inp.value); if (v === null || v < 10 || v > 50000) { toast('Gõ chiều dài tường trước, rồi bấm hướng đi'); inp.focus(); return; } t.steps.push({ len: v, dir }); again(); };
  const again = () => { library(); const p = chainPoints(t.at, t.steps), all = bounds([...S.d.rooms.flatMap(r => r.pts), ...p]); plan.fit([all[0] - 300, all[1] - 300, all[2] + 300, all[3] + 300]); libBox.querySelector('[data-f=survey]')?.focus(); };
  inp.addEventListener('keydown', e => { const k = { ArrowRight: 0, ArrowDown: 90, ArrowLeft: 180, ArrowUp: 270 }[e.key]; if (k !== undefined && inp.value) { e.preventDefault(); add(k); } else if (e.key === 'Enter') { e.preventDefault(); add(t.steps.length ? (t.steps.at(-1).dir + 90) % 360 : 0); } });
  const miss = t.steps.length ? closing(t.steps) : [], err = t.steps.length > 2 ? miss.map(s => `${s.dir % 180 ? 'dọc' : 'ngang'} ${fmt(s.len)} mm`).join(', ') : '';
  // Cùng dung sai với lõi Rust: 1% chu vi, từ 30 đến 150 mm.
  const fine = miss.every(s => s.len <= clamp(Math.trunc(t.steps.reduce((n, s) => n + s.len, 0) / 100), 30, 150));
  const finish = async () => {
    try { const c = await (await api('/thiet-ke/khep', asJson('POST', t.steps))).json(); const spread = c.dx || c.dy; addRoom(c.pts); toast(spread ? `Đã khép phòng. Sai số đo ${fmt(Math.hypot(c.dx, c.dy))} mm được chia đều vào các tường.` : 'Đã khép phòng, số đo khớp tuyệt đối.', true); }
    catch (e) { toast(e.message); }
  };
  return [h('h4', {}, 'Đo vòng quanh phòng'), h('p.mute', {}, 'Đứng ở một góc, đi một vòng. Gõ chiều dài rồi bấm hướng đi (hoặc phím mũi tên); Enter = rẽ phải.'), inp,
    h('div.tk-dirs', {}, [270, 180, 0, 90].map(a => h('button.d' + a, { type: 'button', onclick: () => add(a), 'aria-label': { 0: 'Sang phải', 90: 'Xuống', 180: 'Sang trái', 270: 'Lên' }[a] }, ARROW[a]))),
    h('ol.tk-steps', {}, t.steps.map((s, i) => h('li', {}, h('span', {}, ARROW[s.dir]), h('input.num', { value: fmt(s.len), inputMode: 'decimal', 'aria-label': `Tường ${i + 1}`, onchange: e => { const v = readMm(e.target.value); if (v >= 10 && v <= 50000) s.len = v; again(); } }), h('button.link', { type: 'button', title: 'Bỏ tường này', 'aria-label': `Bỏ tường ${i + 1}`, onclick: () => { t.steps.splice(i, 1); again(); } }, '×')))),
    t.steps.length > 2 && h('p' + (err && !fine ? '.lo' : '.tk-ok'), {}, !err ? 'Vòng đo đã khép kín.' : fine ? `Lệch ${err}, trong mức cho phép. Bấm Hoàn tất để chia đều.` : `Còn hở ${err}`),
    h('div.tk-row', {}, t.steps.length > 1 && !fine && h('button', { type: 'button', onclick: () => { t.steps.push(...miss.filter(s => s.len >= 10)); again(); } }, 'Tự khép kín'), h('button.primary', { type: 'button', disabled: t.steps.length < 3, onclick: finish }, 'Hoàn tất phòng'), h('button', { type: 'button', onclick: () => setTool(null) }, 'Thôi'))];
}

// ------------------------------------------------------------- Thông số (phải)
let panT, wide = false;
const openPanel = s => { side = s; };
function panel() { clearTimeout(panT); panT = setTimeout(renderPanel); }
function renderPanel() {
  const act = panBox.contains(document.activeElement) ? document.activeElement : null, key = act?.dataset?.f, y = panBox.querySelector('.tk-list')?.scrollTop || 0, open = new Set([...panBox.querySelectorAll('details[open]')].map(d => d.dataset.k)), was = panBox.dataset.of, of = JSON.stringify(S.sel);
  const s = S.sel; let body;
  const fw = s?.type === 'free' && S.d.walls.find(w => w.id === s.id);
  if (fw) body = freePanel(fw); else if (s?.type === 'object' && S.picked()) body = objectPanel(S.picked()); else if (s?.type === 'opening' && S.opening(s.id)[1]) body = openingPanel(...S.opening(s.id)); else if (s && S.d.rooms.some(r => r.id === s.id)) body = roomPanel(S.d.rooms.find(r => r.id === s.id), s.wall); else body = projectPanel();
  root.classList.toggle('rong', wide && s?.type === 'object' && cabinet(S.picked()));
  panBox.dataset.of = of; const list = h('div.tk-list', {}, body);
  panBox.replaceChildren(list, summary());
  for (const d of panBox.querySelectorAll('details')) if (open.has(d.dataset.k)) d.open = true;
  if (was === of) list.scrollTop = y;
  if (key) { const n = panBox.querySelector(`[data-f="${CSS.escape(key)}"]`); if (n) { n.focus({ preventScroll: true }); n.select?.(); } }
}
const head = (title, sub) => h('div.tk-head', {}, h('div', {}, h('h3', {}, title), sub && h('small', {}, sub)), h('button.link', { onclick: () => S.pick(null), 'aria-label': 'Bỏ chọn', title: 'Bỏ chọn' }, '×'));
const swatches = (label, list, cur, set) => h('div.tk-sw', { role: 'group', 'aria-label': label }, h('span', {}, label), h('div', {}, list.map(([code, name, hex, wood]) => h('button' + (code === cur ? '.on' : '') + (wood === true ? '.wood' : ''), { type: 'button', title: name, 'aria-label': name, 'aria-pressed': String(code === cur), color: hex, onclick: () => { set(code); commit(); } }))));
const select = (label, list, cur, set, none) => h('label.f', {}, h('span', {}, label), h('select', { 'data-f': label, onchange: e => { set(e.target.value); commit(); } }, none && h('option', { value: '', selected: !cur }, none), list.map(([v, n]) => h('option', { value: v, selected: v === cur }, n))));
const check = (label, on, set) => h('label.chk', {}, h('input', { type: 'checkbox', checked: on, onchange: e => { set(e.target.checked); commit(); } }), label);
const count = (label, v, max, set, zero) => h('div.tk-count', {}, h('span', {}, label), h('div', {}, h('button', { type: 'button', 'aria-label': `Bớt ${label}`, disabled: v <= 0, onclick: () => { set(v - 1); commit(); } }, '−'), h('b', {}, v === 0 && zero ? zero : String(v)), h('button', { type: 'button', 'aria-label': `Thêm ${label}`, disabled: v >= max, onclick: () => { set(v + 1); commit(); } }, '+')));

function objectPanel(o) {
  const p = isProduct(o) ? (C.product.get(o.product.id)?.product || o.product) : null, row = S.info?.objects[o.id], [gl, gr] = gaps(S.d, o), r = roomAt(S.d, o.x, o.y);
  const warns = (S.info?.warnings || []).filter(w => w.ids.includes(o.id)).map(w => w.text).concat(row?.notes || []);
  return [head(nameOf(o), r?.name),
    warns.map(w => h('p.tk-warn', {}, w)),
    h('div.tk-row', {}, h('button', { onclick: () => rotate(o, 90) }, 'Xoay 90°'), h('button', { onclick: () => duplicate(o) }, 'Nhân bản'), p && h('button', { onclick: () => fillWall(o), title: 'Kéo dài tới tường hoặc tủ hai bên' }, 'Kéo kín tường'), v3 && h('button', { onclick: () => { if (view === '2d') setView('both'); v3.faceObject(o); } }, 'Nhìn gần'), h('button.danger', { onclick: () => remove() }, 'Xoá')),
    S.sizable(o) && h('div.tk-3', {}, mm('Dài', o.w, v => { const [l, q] = gaps(S.d, o); resize(o, l !== null && l < 5 ? 'r' : q !== null && q < 5 ? 'l' : 'r', v); }, { k: 'w' }), mm('Sâu', o.d, v => resize(o, 'f', v), { min: p ? 0 : 1 }), mm('Cao', o.h, v => { o.h = v; })),
    h('div.tk-3', {}, mm('Cách trái', gl, v => setGap(o, 0, v), { min: 0 }), mm('Cách phải', gr, v => setGap(o, 1, v), { min: 0 }), mm('Cách sàn', o.z, v => { o.z = v; }, { min: 0 })),
    p ? [cabinet(o) && cabinPanel(o), cornerPanel(o), productPanel(o, p, row)] : !POINTS.has(o.kind) && swatches('Màu', C.finishes, o.color, v => { o.color = v; }),
    h('label.f', {}, h('span', {}, 'Tên hiển thị'), h('input', { value: o.name, placeholder: isProduct(o) ? p.name : C.decor.get(o.kind)?.item.name, 'data-f': 'name', onchange: e => { o.name = e.target.value; commit(); } }))];
}
function productPanel(o, p, row) {
  const s = specOf(o), by = p.cost_mode === 'boctach', edit = f => v => { if (!o.spec) o.spec = copy(s); f(o.spec, v); }, corner = by && s.shape === 'goc', box = by && (s.shape === 'thung' || corner), lua = box && !corner && s.sliding > 0, mine = box && !corner && !lua && s.cabins?.length > 0;
  const slide = edit((q, v) => { q.sliding = v === 1 ? (s.sliding > 1 ? 0 : 2) : v; if (q.sliding) { q.slider ||= C.sliders[0]?.[0] || ''; q.track ||= C.tracks[0]?.[0] || ''; } });
  const set = k => edit((q, v) => { q[k] = v; });
  return [
    by && s.front && swatches('Màu cánh / mặt ngoài', C.finishes, o.color, v => { o.color = v; lastColor.color = v; }), box && swatches('Màu thùng', C.finishes, o.color2, v => { o.color2 = v; lastColor.color2 = v; }),
    mismatch(o, s, by) && h('small', {}, mismatch(o, s, by)),
    h('div.tk-checks', {}, box && check('Có mặt đá phía trên', o.stone, v => { o.stone = v; }), check('Khách tự lo, không báo giá', o.skip, v => { o.skip = v; })),
    box && h('details', { 'data-k': 'chia' }, h('summary', {}, corner ? 'Cấu tạo tủ góc' : mine ? 'Phào chân, tấm che, tầng kịch trần' : 'Chia nhanh theo số lượng'),
      corner ? mm('Sâu thân tủ (cả cánh)', arm(o), set('arm'), { min: 200, max: Math.min(o.w, o.d) - 150 }) : [!mine && count('Cánh lùa', s.sliding, 8, slide, 'không, cánh mở'), !mine && count('Số khoang', s.modules, 12, set('modules'), 'tự chia'),
        !lua && !mine && [count('Khoang ngăn kéo', s.drawer_modules, 12, set('drawer_modules')), count('Ngăn kéo mỗi khoang', s.drawers_per_module, 8, set('drawers_per_module')), count('Khoang hở', s.open_modules, 12, set('open_modules'))], !mine && count('Ngăn kéo âm', s.inner_drawers, 20, set('inner_drawers'))],
      !mine && count('Số đợt' + (corner ? '' : ' mỗi khoang'), s.shelves, 12, set('shelves')), !corner && !lua && !mine && count('Cánh mỗi khoang', s.doors_per_module, 2, set('doors_per_module'), 'tự chọn'), count('Tấm che hồi', s.end_panels, 2, set('end_panels')),
      h('div.tk-2', {}, mm('Phào chân', s.plinth, set('plinth'), { min: 0, max: 500 }), mm('Tầng kịch trần', s.upper_h, set('upper_h'), { min: 0, max: 2400 }))),
    by && h('details', { 'data-k': 'vattu' }, h('summary', {}, 'Vật liệu, phụ kiện'),
      select('Ván thùng', C.boards, s.carcass, set('carcass')), select('Ván cánh', C.boards, s.front, set('front'), 'Không có cánh'), box && select('Ván hậu', C.boards, s.back, set('back'), 'Không có hậu'), lua && select('Bộ cánh lùa', C.sliders, s.slider, set('slider'), 'Không'), lua && select('Ray cánh lùa', C.tracks, s.track, set('track'), 'Không'), box && !lua && select(corner ? 'Bản lề góc' : 'Bản lề', C.hinges, s.hinge, set('hinge'), 'Không'), box && !corner && select('Ray ngăn kéo', C.slides, s.slide, set('slide'), 'Không'), select('Tay nắm', C.handles, s.handle, set('handle'), 'Không')),
    o.spec && h('button.link', { onclick: () => { o.spec = null; S.bay = null; commit([o.id]); } }, 'Trả cấu tạo về mẫu trong Bảng giá'),
    box && h('button', { onclick: () => keepAsProduct(o) }, 'Lưu tủ này thành mẫu'),
    row && !o.skip && h('div.tk-cost', {}, h('span', {}, `${row.qty} ${row.unit} × ${row.price} đ`), h('b', {}, row.amount + ' đ'), row.from_cost && h('small', {}, 'Khác mẫu niêm yết nên giá tính từ giá vốn + lợi nhuận'), row.margin && h('small.noibo' + (row.low ? '.lo' : ''), {}, `Lãi ${row.margin}%`)),
  ];
}
// ------------------------------------------------------------- Ghép góc, chia khoang
function cornerPanel(o) {
  const list = boxed(o) ? J.joints(S.d, o).filter((r, i, l) => l.findIndex(q => q.other === r.other) === i) : [], redo = (...q) => commit([o.id, ...q.map(x => x.id)]); if (!list.length) return null;
  const done = (ok, r, msg) => { if (!ok) { toast(msg); return; } redo(r.other); };
  const good = !o.solo && list.every(r => r.ok && !r.other.solo && (r.type !== 'run' || r.fits));
  return h('details.tk-ghep', { 'data-k': 'goc' + good, open: !good }, h('summary', {}, good ? `Đã ghép góc với ${list.map(r => nameOf(r.other)).join(', ')}` : 'Góc giao với tủ khác'),
    list.map(r => {
      const off = o.solo || r.other.solo, name = nameOf(r.other), lack = r.type === 'run' && !r.fits;
      return h('div.tk-goc', {}, h('p' + (r.ok && !off ? '.mute' : '.tk-warn'), {}, off ? `Đang tắt ghép góc với ${name}.` : r.type === 'tall' ? `${nameOf(r.a)} cao hơn hẳn nên cánh bị ${nameOf(r.b)} chắn phần dưới. Hãy cho dãy thấp chạy suốt vào góc.` : lack ? `${r.runs ? 'Tủ này' : name} chạy vào góc nhưng chỉ dài ${fmt(r.a.w)} mm, cần ít nhất ${fmt(r.need)} mm để có cánh lấy đồ trong góc.` : !r.ok ? `Chưa ghép góc với ${name}: cánh có thể vướng nhau.` : r.type === 'corner' ? `Chạm góc với ${name}, hai bên đã có nẹp bù.` : r.runs ? `Chạy suốt vào góc, khuất ${fmt(r.cover)} mm sau ${name}.` : `Đâm vào mặt trước ${name}, có nẹp bù.`),
        h('div.tk-row', {}, !off && !r.ok && !lack && r.type !== 'tall' && h('button.primary', { onclick: () => redo(r.other) }, 'Ghép góc'),
          !off && lack && h('button.primary', { onclick: () => done(J.widen(S.d, r), r, 'Không còn chỗ để nới; hãy đổi dãy chạy suốt hoặc dùng tủ góc liền khối') }, `Nới tới ${fmt(r.need)} mm`),
          !off && r.type !== 'corner' && h('button' + (r.type === 'tall' ? '.primary' : ''), { onclick: () => done(J.swap(S.d, r), r, 'Dãy đang chạy suốt quá ngắn để đổi') }, 'Đổi dãy chạy suốt'),
          !off && r.type === 'run' && cornerCard(r.a) && h('button', { onclick: () => useCorner(r) }, 'Dùng tủ góc chữ L')));
    }),
    !o.solo && h('div.tk-2', {}, mm('Nẹp bù ở góc', o.trim || TRIM, v => { o.trim = v === TRIM ? 0 : v; }, { min: 15, max: 300 })),
    check('Tự ghép góc với tủ vuông góc', !o.solo, v => { o.solo = !v; }));
}
/** Mẫu tủ góc liền khối hợp với tủ `a`: cùng loại treo hoặc đặt sàn, cao gần nhất. */
const cornerCard = a => (specOf(a).front ? C.products.filter(c => c.product.spec.shape === 'goc' && c.product.cost_mode === 'boctach' && (c.product.elev > 1000) === (a.z > 1000) && Math.abs(c.product.h - a.h) < 500).sort((p, q) => Math.abs(p.product.h - a.h) - Math.abs(q.product.h - a.h))[0] : null);
function useCorner(r) {
  const a = r.a, o = makeObject(cornerCard(a)), s = specOf(a); o.id = newId(); Object.assign(o, { z: a.z, h: a.h, color: a.color, color2: a.color2, stone: a.stone });
  const q = o.spec = copy(o.product.spec); Object.assign(q, { arm: a.d, plinth: s.plinth, carcass: s.carcass, front: s.front, back: s.back, edge: s.edge, front_edge: s.front_edge, handle: s.handle });
  if (o.w < a.d + 250) o.w = o.d = a.d + 300;
  if (a.d !== r.b.d) { toast('Hai dãy tủ sâu khác nhau nên chưa thay được bằng tủ góc liền khối'); return; }
  if (!J.corner(S.d, r, o)) { toast('Một trong hai dãy quá ngắn để nhường chỗ cho tủ góc'); return; }
  S.sel = { type: 'object', id: o.id }; S.bay = null; commit([a.id, r.b.id]);
}
function drag(e, move) {
  grabbing = true; const mv = q => { move(q); S.live(); }, up = () => { grabbing = false; removeEventListener('pointermove', mv); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); commit(); };
  addEventListener('pointermove', mv); addEventListener('pointerup', up); addEventListener('pointercancel', up);
}
const step = (v, e) => (e.shiftKey ? Math.round(v) : Math.round(v / 10) * 10);
function cabinPanel(o) {
  const L = layOf(o), s = specOf(o); if (!L) return h('p.mute', {}, 'Đang tính khoang tủ…'); const lay = L.lay; if (!lay.bays.length) return null;
  const n = lay.bays.length, sel = S.bayOf(o); if (sel) { sel.i = Math.min(sel.i, n - 1); sel.t = Math.min(sel.t, lay.tiers.length - 1); sel.z = Math.min(sel.z, lay.bays[sel.i].tiers[sel.t].length - 1); }
  const act = {
    pick: (i, t, z) => { S.bay = { id: o.id, i, t, z }; panel(); paint(); }, drag,
    dim: i => { act.pick(i, 0, 0); setTimeout(() => { const f = panBox.querySelector('[data-f=rongkhoang]'); f?.focus(); f?.select(); }, 30); },
    width: (i, w, sum, v, e) => { const c = own(o); if (!c) return; let x = clamp(step(w + v, e), MIN_CABIN, sum - MIN_CABIN); if (!e.shiftKey && Math.abs(x - sum / 2) < 12) x = Math.round(sum / 2); c[i].w = x; c[i + 1].w = sum - x; },
    height: (i, t, z, q, sum, v, e) => { const c = own(o); if (!c) return; const zs = c[i][t ? 'up' : 'zones'], x = clamp(step(q + v, e), MIN_ZONE, sum - MIN_ZONE); zs[z].h = x; if (zs[z + 1].h > 0 || !zs.some((r, k) => k !== z && !r.h)) zs[z + 1].h = sum - x; },
  };
  const edit = f => () => { const c = own(o); if (!c) return; if (f(c) === false) return; commit(); }, W = root.classList.contains('rong') && innerWidth > 900 ? 508 : innerWidth > 1180 || innerWidth <= 900 ? 290 : 260;
  const near = merging(o);
  return h('div.tk-tu', {},
    h('div.tk-head', {}, h('h4', {}, `Mặt đứng, ${n} khoang`), innerWidth > 900 && h('button', { 'aria-pressed': String(wide), onclick: () => { wide = !wide; panel(); } }, wide ? 'Thu nhỏ' : 'Phóng to')),
    elevation(o, s, lay, sel, W, act),
    sel ? bayTools(o, lay, sel, edit) : h('p.mute', {}, 'Bấm một khoang để chỉnh. Kéo vạch giữa hai khoang để đổi bề rộng; bấm số đo để gõ. Trong 3D cũng bấm chọn được.'),
    h('div.tk-row', {}, h('button', { onclick: edit(c => { const i = sel ? sel.i + 1 : c.length; if (c.length >= 40 || lay.bays.reduce((a, b) => a + b.w, 0) < (c.length + 1) * 200) { toast('Tủ không còn chỗ cho khoang mới, hãy kéo dài tủ trước'); return false; } c.splice(i, 0, sel ? copy(c[sel.i]) : cabin([zone('canh', { shelves: 1 })])); c[i].w = 0; if (c.every((q, k) => k === i || q.w)) c.forEach(q => { q.w = 0; }); S.bay = { id: o.id, i, t: 0, z: 0 }; }) }, '+ Khoang'),
      s.cabins?.some(c => c.w) && h('button', { onclick: edit(c => { c.forEach(q => { q.w = 0; }); }) }, 'Chia đều'),
      near && h('button', { title: `Gộp với ${nameOf(near.q)} thành một dãy`, onclick: () => merge(o, near) }, 'Gộp với tủ kề'),
      sel && n > 1 && h('button', { onclick: () => splitOff(o, lay, sel.i) }, 'Tách thành tủ rời')));
}
function bayTools(o, lay, sel, edit) {
  const b = lay.bays[sel.i], c = b.cabin, n = lay.bays.length, slots = b.tiers[sel.t], q = slots[sel.z], z = q.zone, list = r => r[sel.i][sel.t ? 'up' : 'zones'], gone = c.void && !sel.t;
  const s = specOf(o), tall = lay.tiers[sel.t] > 1500, set = (k, v) => edit(r => { const l = list(r); if (!l.length) l.push(copy(z)); l[sel.z][k] = v; })();
  const num = (label, k, max, zero) => count(label, z[k], max, v => { const r = own(o); if (r) { const l = list(r); if (!l.length) l.push(copy(z)); l[sel.z][k] = v; } }, zero), wide1 = z.n === 1 || (!z.n && b.w <= 600), rods = z.kind === 'canh' || z.kind === 'ho';
  return h('div.tk-wall', { 'data-k': 'khoang' },
    h('div.tk-head', {}, h('h4', {}, `Khoang ${sel.i + 1} trên ${n}`), h('div.tk-row', {},
      h('button', { disabled: !sel.i, title: 'Đổi chỗ sang trái', 'aria-label': 'Đổi chỗ sang trái', onclick: edit(r => { r.splice(sel.i - 1, 0, ...r.splice(sel.i, 1)); S.bay.i--; }) }, '←'),
      h('button', { disabled: sel.i === n - 1, title: 'Đổi chỗ sang phải', 'aria-label': 'Đổi chỗ sang phải', onclick: edit(r => { r.splice(sel.i + 1, 0, ...r.splice(sel.i, 1)); S.bay.i++; }) }, '→'),
      h('button', { disabled: b.w < 2 * MIN_CABIN + 100, onclick: edit(r => { const half = Math.floor(b.w / 2), p = copy(r[sel.i]); r[sel.i].w = half; p.w = b.w - half; r.splice(sel.i + 1, 0, p); }) }, 'Chia đôi'),
      h('button.danger', { disabled: n < 2, onclick: edit(r => { r.splice(sel.i, 1); S.bay = null; }) }, 'Xoá'))),
    h('div.tk-2', {}, mm('Bề rộng', b.w, v => { const r = own(o); if (!r) return false; const others = lay.bays.filter((_, i) => i !== sel.i), sum = lay.bays.reduce((a, x) => a + x.w, 0); if (n > 1 && v > sum - (n - 1) * MIN_CABIN) { toast(`Rộng nhất ${fmt(sum - (n - 1) * MIN_CABIN)} mm khi các khoang khác còn ${MIN_CABIN} mm`); return false; }
      r[sel.i].w = v; if (n === 1) { r[0].w = 0; resize(o, 'r', o.w + v - b.w); } else if (r.every(x => x.w)) { const k = others.length && r.findIndex((x, i) => i === (sel.i + 1 < n ? sel.i + 1 : sel.i - 1)); r[k].w = 0; } }, { min: MIN_CABIN, max: 12000, k: 'rongkhoang' }),
      s.cabins?.[sel.i]?.w > 0 ? h('button', { onclick: edit(r => { r[sel.i].w = 0; }) }, 'Để tự chia') : h('p.mute', {}, 'Đang tự chia')),
    !sel.t && check('Khoang trống, không làm thùng (máy rửa bát, máy giặt…)', c.void, v => { const r = own(o); if (r) r[sel.i].void = v; }),
    !gone && [h('div.tk-mau', { role: 'group', 'aria-label': 'Mẫu khoang' }, PRESETS.filter(p => !p[2] || tall).filter(p => p[0] !== '3 ngăn kéo' || !tall).map(([name, f]) => h('button', { type: 'button', title: name, onclick: edit(r => { r[sel.i][sel.t ? 'up' : 'zones'] = f(); S.bay.z = 0; }) }, mini(f()), h('span', {}, name)))),
      h('h4', {}, slots.length > 1 ? `Ô ${sel.z + 1} trên ${slots.length}, tính từ trên xuống` : 'Mặt trước của khoang'),
      h('div.tk-kieu', { role: 'group', 'aria-label': 'Kiểu ô' }, KINDS.map(([k, name]) => h('button' + (z.kind === k ? '.on' : ''), { type: 'button', 'aria-pressed': String(z.kind === k), onclick: () => edit(r => { const l = list(r); if (!l.length) l.push(copy(z)); Object.assign(l[sel.z], { kind: k, n: k === 'keo' ? Math.max(2, z.kind === 'keo' ? z.n : Math.round(q.h / 260)) : 0 }); })() }, name))),
      z.kind === 'canh' && [num('Số cánh', 'n', 3, 'tự chọn'), wide1 && h('div.tk-count', {}, h('span', {}, 'Bản lề'), h('div.tk-seg', {}, [[0, 'Tự chọn'], [1, 'Trái'], [2, 'Phải']].map(([v, t]) => h('button' + (z.side === v ? '.on' : ''), { type: 'button', 'aria-pressed': String(z.side === v), onclick: () => set('side', v) }, t))))],
      z.kind === 'keo' && num('Số ngăn kéo', 'n', 8), (rods || z.kind === 'nang') && num('Số đợt', 'shelves', 12), rods && num('Ngăn kéo âm', 'inner', 8), rods && q.h > 900 && check('Suốt treo áo', z.rod, v => { const r = own(o); if (r) { const l = list(r); if (!l.length) l.push(copy(z)); l[sel.z].rod = v; } }),
      !['ho', 'tb'].includes(z.kind) && s.front && select('Mặt cánh của ô này', C.boards.filter(x => x[0] !== s.front), z.front === s.front ? '' : z.front, v => { const r = own(o); if (r) { const l = list(r); if (!l.length) l.push(copy(z)); l[sel.z].front = v; } }, 'Giống cả tủ'),
      slots.length > 1 && h('div.tk-2', {}, mm('Chiều cao ô', q.h, v => { const r = own(o); if (!r) return false; const l = list(r), most = lay.tiers[sel.t] - (slots.length - 1) * MIN_ZONE; if (v > most) { toast(`Cao nhất ${fmt(most)} mm`); return false; } l[sel.z].h = v; if (l.every(x => x.h)) l[sel.z + 1 < l.length ? sel.z + 1 : sel.z - 1].h = 0; }, { min: MIN_ZONE, k: 'caoo' }), z.h > 0 ? h('button', { onclick: () => set('h', 0) }, 'Để tự chia') : h('p.mute', {}, 'Đang tự chia')),
      h('div.tk-row', {}, [['+ Ô phía trên', 0], ['+ Ô phía dưới', 1]].map(([t, k]) => h('button', { disabled: slots.length >= 8 || q.h < 2 * MIN_ZONE, onclick: edit(r => { const l = list(r); if (!l.length) l.push(copy(z)); if (l.every(x => x.h)) l[sel.z].h = 0; l.splice(sel.z + k, 0, zone(k ? 'keo' : 'canh', k ? { n: 1 } : {})); S.bay.z += k; }) }, t)),
        slots.length > 1 && h('button.danger', { onclick: edit(r => { const l = list(r); l.splice(sel.z, 1); if (l.every(x => x.h)) l[0].h = 0; S.bay.z = 0; }) }, 'Bỏ ô'))]);
}
/** Tủ nằm khít bên cạnh, cùng cỡ và vật liệu nên gộp được thành một dãy. */
function merging(o) {
  const s = specOf(o), same = ['carcass', 'front', 'back', 'edge', 'front_edge', 'hinge', 'slide', 'handle', 'leg', 'plinth', 'upper_h', 'top_rails'];
  for (const q of S.d.objects) {
    if (q === o || !cabinet(q) || q.skip !== o.skip || q.stone !== o.stone || q.d !== o.d || q.h !== o.h || q.z !== o.z || q.color !== o.color || q.color2 !== o.color2 || Math.abs(q.rot - o.rot) > 0.5) continue;
    const [x, y] = toLocal(o, q.x, q.y), r = specOf(q); if (Math.abs(y) > 2 || Math.abs(Math.abs(x) - (o.w + q.w) / 2) > 2 || same.some(k => s[k] !== r[k])) continue; return { q, right: x > 0 };
  }
  return null;
}
function merge(o, { q, right }) {
  const la = layOf(o)?.lay, lb = layOf(q)?.lay, a = own(o), b = own(q); if (!a || !b) return; a.forEach((c, i) => { c.w = la.bays[i].w; }); b.forEach((c, i) => { c.w = lb.bays[i].w; });
  const w = o.w + q.w, e = endsOf(q.spec); o.spec.cabins = right ? [...a, ...b] : [...b, ...a]; o.spec.ends = right ? [endsOf(o.spec)[0], e[1]] : [e[0], endsOf(o.spec)[1]]; resize(o, right ? 'r' : 'l', w);
  S.d.objects = S.d.objects.filter(x => x !== q); S.bay = null; commit([o.id]); toast('Đã gộp thành một dãy tủ', true);
}
/** Tách khoang `i` thành tủ rời; phần bên phải (nếu có) thành một tủ nữa. */
function splitOff(o, lay, i) {
  const c = own(o); if (!c) return; c.forEach((x, k) => { x.w = lay.bays[k].w; }); const part = (from, to) => {
    if (from >= to) return null; const p = copy(o), l = lay.bays[from], r = lay.bays[to - 1], x0 = from ? l.bx : 0, x1 = to < c.length ? lay.bays[to].bx : o.w; p.w = x1 - x0; p.spec.cabins = copy(c.slice(from, to)); p.link = [0, 0]; p.spec.ends = [0, 1].map(k => ((k ? to === c.length : !from) ? copy(endsOf(o.spec)[k]) : { blind: 0, filler: 0, butt: false }));
    const a = o.rot * Math.PI / 180, m = (x0 + x1 - o.w) / 2; p.x = Math.round((o.x + Math.cos(a) * m) * 100) / 100; p.y = Math.round((o.y + Math.sin(a) * m) * 100) / 100; if (r) p.spec.cabins.forEach(x => { if (to - from === 1) x.w = 0; }); return p;
  };
  const [L, M, R] = [part(0, i), part(i, i + 1), part(i + 1, c.length)]; M.id = L ? newId() : o.id; if (R) R.id = newId();
  S.d.objects.splice(S.d.objects.indexOf(o), 1, ...[L, M, R].filter(Boolean)); S.sel = { type: 'object', id: M.id }; S.bay = null; commit([M.id, ...(R ? [R.id] : []), ...(L ? [L.id] : [])]);
}
/** Lưu tủ đã chỉnh thành mẫu trong Bảng giá. */
async function keepAsProduct(o) {
  const name = prompt('Tên mẫu trong thư viện:', o.name || nameOf(o) + ' (riêng)')?.trim(); if (!name) return;
  try { const c = await (await api('/thiet-ke/mau', asJson('POST', { ...o, name }))).json(), i = C.products.findIndex(p => p.product.id === c.product.id); if (i < 0) C.products.push(c); else C.products[i] = c; C.product.set(c.product.id, c);
    if (v3) { const t = new Thumbs(S.mats), z = c.product; try { thumbs.set(cardKey(c), t.make(c.prims, { kind: 'sp', w: z.w, d: z.d, h: z.h, color: o.color || 'soi', color2: o.color2 || 'trang', stone: o.stone })); } finally { t.free(); } }
    library(); toast(`Đã lưu “${name}” vào thư viện, nhóm ${c.product.group}`, true);
  } catch (e) { toast(e.message); }
}
function mismatch(o, s, by) {
  if (!by || !s.front || /kính/i.test(C.board.get(s.front) || '')) return '';
  const wood = C.finishes.find(f => f[0] === o.color)?.[3], grain = C.grains.has(s.front);
  return !wood && grain ? 'Đang chọn màu trơn nhưng ván cánh là loại vân gỗ. Nếu làm màu này, hãy đổi ván trong “Vật liệu, phụ kiện” để tính đúng giá.' : wood && !grain ? 'Đang chọn màu vân gỗ nhưng ván cánh là loại trơn. Nếu làm vân gỗ, hãy đổi ván trong “Vật liệu, phụ kiện” để giữ đúng chiều vân khi cắt.' : '';
}
function openingPanel(r, o) {
  const w = walls(r)[o.wall], len = Math.round(w.len);
  return [head(DOORS[o.kind].name, r.a ? 'Tường tự do' : r.name), h('div.tk-row', {}, o.kind === 'di' && h('button', { onclick: () => { o.flip = !o.flip; commit(); } }, 'Đổi bên bản lề'), o.kind === 'di' && h('button', { onclick: () => { o.out = !o.out; commit(); } }, 'Đổi chiều mở'), h('button.danger', { onclick: () => remove() }, 'Xoá')),
    select('Loại', Object.entries(DOORS).map(([k, v]) => [k, v.name]), o.kind, v => { o.kind = v; }),
    h('div.tk-3', {}, mm('Rộng', o.w, v => { o.w = Math.min(v, len); o.at = clamp(o.at, 0, len - o.w); }, { min: 100 }), mm('Cao', o.h, v => { o.h = v; }, { min: 100 }), mm('Cách sàn', o.sill, v => { o.sill = v; }, { min: 0 })),
    h('div.tk-2', {}, mm('Tới góc đầu tường', o.at, v => { o.at = clamp(v, 0, len - o.w); }, { min: 0 }), mm('Tới góc cuối tường', len - o.at - o.w, v => { o.at = clamp(len - o.w - v, 0, len - o.w); }, { min: 0 }))];
}
const paints = (cur, set) => h('div.tk-sw', {}, h('span', {}, 'Màu tường'), h('div', {}, PAINTS.map(c => h('button' + (c === cur ? '.on' : ''), { type: 'button', color: c, 'aria-label': 'Màu ' + c, onclick: () => { set(c); commit(); } })), h('input', { type: 'color', value: cur, 'aria-label': 'Màu khác', onchange: e => { set(e.target.value); commit(); } })));
function freePanel(w) {
  const len = Math.round(Math.hypot(w.b[0] - w.a[0], w.b[1] - w.a[1])), r = roomAt(S.d, (w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2);
  return [head('Tường tự do', r?.name),
    h('div.tk-row', {}, h('button', { onclick: () => { draftWall.thick = w.thick; setTool(newWall(false, w.b)); } }, 'Vẽ nối tiếp'), r && w.h !== r.h && h('button', { onclick: () => { w.h = r.h; commit(); } }, 'Cao tới trần'), h('button.danger', { onclick: () => remove() }, 'Xoá')),
    h('div.tk-2', {}, mm(w.arc ? 'Hai đầu cách' : 'Dài', len, v => setFree(w, v), { min: 50, max: 50000, k: 'Dài' }), mm('Cao', w.h, v => { w.h = v; }, { min: 50, max: 12000 })),
    thickTools(w, 0, w.thick, 'Dày'), clearTools(w, 0), arcTools(w, 0),
    paints(w.wall, v => { w.wall = v; }),
    h('p.mute', {}, 'Kéo thân tường để dời song song, kéo chấm tròn để đổi đầu tường, phím mũi tên để nhích. Hai mặt tường tính vào sơn tường và len chân tường của phòng; chân tường trừ khỏi diện tích sàn.')];
}
/** Kiểu trần: phẳng hoặc giật cấp. */
function ceilPanel(r, i) {
  const c = r.ceil, on = c.drop > 0;
  return h('details', { 'data-k': 'tran', open: on }, h('summary', {}, on ? `Trần giật cấp, hạ ${fmt(c.drop)} mm` : 'Trần phẳng'),
    h('div.tk-seg', {}, h('button' + (on ? '' : '.on'), { type: 'button', onclick: () => { c.drop = 0; commit(); } }, 'Phẳng'), h('button' + (on ? '.on' : ''), { type: 'button', onclick: () => { if (on) return; const b = bounds(r.pts); Object.assign(c, { drop: 150, border: Math.round(clamp(Math.min(b[2] - b[0], b[3] - b[1]) * 0.15, 200, 500) / 50) * 50, led: true }); commit(); } }, 'Giật cấp')),
    on && [h('div.tk-2', {}, mm('Hạ xuống', c.drop, v => { c.drop = v; }, { min: 20, max: Math.min(1000, r.h - 1000) }), mm('Rộng viền', c.border, v => { c.border = v; }, { min: 150, max: 5000 })), check(`Đèn LED hắt trần${i && c.led ? ` (${i.led} md)` : ''}`, c.led, v => { c.led = v; }),
      tray(r) ? h('p.mute', {}, `Dưới viền còn cao ${fmt(r.h - c.drop)} mm. Bấm “Đi trong phòng” để nhìn trần.`) : h('p.tk-warn', {}, 'Viền rộng quá nửa phòng, hãy giảm bớt.')]);
}
function roomPanel(r, wall) {
  const i = S.info?.rooms[r.id], w = walls(r);
  return [head(r.name || 'Phòng', i && `${i.area} m² sàn · ${i.wall} m² tường`),
    h('div.tk-row', {}, h('button', { onclick: () => duplicateRoom(r) }, 'Nhân bản'), v3 && h('button', { onclick: () => { if (view === '2d') setView('both'); v3.fit(bounds(poly(r))); } }, 'Nhìn gần'), h('button.danger', { onclick: () => remove({ type: 'room', id: r.id }) }, 'Xoá phòng')),
    h('label.f', {}, h('span', {}, 'Tên phòng'), h('input', { value: r.name, 'data-f': 'rname', onchange: e => { r.name = e.target.value; commit(); } })),
    wall !== undefined && h('div.tk-wall', {}, h('h4', {}, `Tường ${wall + 1} đang chọn`), thickTools(r, wall, w[wall].thick, 'Dày tường này'), clearTools(r, wall), arcTools(r, wall)),
    mm('Cao trần', r.h, v => { r.h = v; }, { min: 1000, max: 12000 }), thickTools(r, null, r.wt?.some(Boolean) ? null : r.thick, 'Dày mọi tường của phòng'),
    h('details', { 'data-k': 'tuong', open: wall !== undefined }, h('summary', {}, `Chiều dài ${w.length} tường`), h('div.tk-2', {}, w.map(q => mm(`Tường ${q.i + 1}`, Math.round(q.len), v => { if (!setWallLength(S.d, r, q.i, v)) { toast('Không đặt được vì tường kề quá ngắn'); return false; } }, { min: 100, max: 50000, cls: q.i === wall ? 'hot' : '' })))),
    wall !== undefined && h('div.tk-row', {}, h('button', { onclick: () => { splitWall(r, wall); } }, 'Thêm góc giữa tường này'), r.pts.length > 3 && h('button', { onclick: () => { dropCorner(r, wall); } }, 'Bỏ góc đầu tường')),
    swatches('Sàn', C.floors, r.floor, v => { r.floor = v; }), paints(r.wall, v => { r.wall = v; }), ceilPanel(r, i),
    h('h4', {}, 'Đưa vào báo giá'), h('div.tk-checks', {}, check(`Lát sàn${i ? ` (${i.area} m²)` : ''}`, r.finish.floor, v => { r.finish.floor = v; }), check(`Len chân tường${i ? ` (${i.skirt} md)` : ''}`, r.finish.skirt, v => { r.finish.skirt = v; }), check(`Trần${i ? ` (${i.ceiling} m²)` : ''}`, r.finish.ceiling, v => { r.finish.ceiling = v; }), check(`Sơn tường${i ? ` (${i.wall} m²)` : ''}`, r.finish.paint, v => { r.finish.paint = v; }))];
}
function splitWall(r, i) { const old = walls(r)[i], [m, s] = old.arc ? halfArc(old.a, old.b, old.arc) : [[Math.round((old.a[0] + old.b[0]) / 2), Math.round((old.a[1] + old.b[1]) / 2)], 0], half = Math.hypot(m[0] - old.a[0], m[1] - old.a[1]); const n = r.pts.length; r.wt = Array.from({ length: n }, (_, k) => r.wt?.[k] || 0); r.arc = Array.from({ length: n }, (_, k) => arcOf(r, k)); r.wt.splice(i, 0, r.wt[i]); r.arc.splice(i, 1, s, s); r.pts.splice(i + 1, 0, m); for (const o of r.openings) { if (o.wall > i) o.wall++; else if (o.wall === i && o.at + o.w / 2 > half) { o.wall++; o.at = Math.max(0, Math.round(o.at - half)); } } commit(); toast('Đã thêm góc. Kéo nửa tường để tạo bậc, hoặc tắt “Giữ góc” rồi kéo chấm tròn để tường xiên.', true); }
function dropCorner(r, i) { if (r.openings.some(o => o.wall === i || o.wall === (i + r.pts.length - 1) % r.pts.length)) { toast('Hãy dời cửa khỏi hai tường kề góc này trước'); return; } const n = r.pts.length; r.wt = Array.from({ length: n }, (_, k) => r.wt?.[k] || 0); r.arc = Array.from({ length: n }, (_, k) => arcOf(r, k)); r.arc[(i + n - 1) % n] = 0; r.wt.splice(i, 1); r.arc.splice(i, 1); r.pts.splice(i, 1); for (const o of r.openings) if (o.wall > i) o.wall--; S.sel = { type: 'room', id: r.id }; commit(); }
function projectPanel() {
  const c = S.d.customer, i = S.info, inp = (label, k) => h('label.f', {}, h('span', {}, label), h('input', { value: c[k], 'data-f': 'c' + k, onchange: e => { c[k] = e.target.value; commit(); } }));
  return [
    i.warnings.length ? h('div', {}, h('h4', {}, `Cần xem lại (${i.warnings.length})`), i.warnings.map(w => h('button.tk-warn', { onclick: () => { const t = w.ids[0]; if (t === undefined) return; S.pick(S.d.objects.some(o => o.id === t) ? { type: 'object', id: t } : S.opening(t)[1] ? { type: 'opening', id: t } : S.d.walls.some(w => w.id === t) ? { type: 'free', id: t } : { type: 'room', id: t }); } }, w.text))) : null,
    i.lines.length ? h('div', {}, h('h4', {}, 'Khối lượng và giá'), i.lines.map(l => h('div.tk-lines', {}, h('div', {}, h('b', {}, l.room), h('b', {}, l.sum)), l.rows.map(r => h('button', { type: 'button', disabled: !r.ids.length, onclick: () => S.pick({ type: 'object', id: r.ids[0] }) }, h('span', {}, r.name, r.count > 1 ? ` ×${r.count}` : ''), h('small', {}, `${r.qty} ${r.unit}`), h('span', {}, r.amount), r.notes.map(n => h('small.lo', {}, n))))))) : S.d.rooms.length ? h('p.mute', {}, 'Kéo tủ, kệ, giường từ thư viện vào phòng. Khối lượng và giá sẽ hiện ở đây.') : h('p.mute', {}, 'Bắt đầu bằng cách nhập kích thước phòng ở khung bên trái.'),
    h('details', { 'data-k': 'khach' }, h('summary', {}, c.name ? `Khách hàng: ${c.name}` : 'Thông tin khách hàng'), inp('Tên khách', 'name'), inp('Điện thoại', 'phone'), inp('Địa chỉ công trình', 'address')),
    h('label.f', {}, h('span', {}, 'Ghi chú khảo sát'), h('textarea', { rows: 3, 'data-f': 'note', value: S.d.note, onchange: e => { S.d.note = e.target.value; commit(); } }))];
}
function summary() {
  const i = S.info, q = i.quote, any = i.lines.length > 0;
  return h('div.tk-sum', {}, h('div', {}, h('span', {}, 'Tạm tính, chưa thuế'), h('b', {}, i.subtotal + ' đ')), i.margin && h('small.noibo', {}, `Lãi dự kiến ${i.margin}%`),
    q && h('small', {}, `Báo giá ${q.code}: ${q.total} đ${q.stale ? ' (chưa khớp bản vẽ)' : ' (khớp bản vẽ)'}`),
    h('button.primary', { disabled: !any, onclick: toQuote }, !q ? 'Tạo báo giá' : !q.stale ? 'Mở báo giá' : q.locked ? 'Lập bản điều chỉnh' : 'Cập nhật báo giá'), any && h('a.btn', { href: `/thiet-ke/${id}/vat-tu` }, 'Vật tư & cắt ván'));
}
async function toQuote() {
  try {
    await flush(); const q = S.info.quote;
    if (q && !q.stale) { location = `/bao-gia/${q.id}`; return; }
    if (q?.locked && !confirm(`Báo giá ${q.code} đã khoá (${q.status}). Lập bản điều chỉnh mới theo bản vẽ hiện tại?`)) return;
    const r = await api(`/thiet-ke/${id}/bao-gia`, { method: 'POST' }); location = r.headers.get('x-goto');
  } catch (e) { toast(e.message); }
}

// ------------------------------------------------------------- Phím tắt
addEventListener('keydown', e => {
  if (e.target.matches('input, textarea, select')) { if (e.key === 'Enter' && e.target.matches('.tk-pan input, .tk-name')) e.target.blur(); return; }
  const o = S.picked(), k = e.key.toLowerCase(), cmd = e.ctrlKey || e.metaKey, arrow = { arrowleft: [-1, 0], arrowright: [1, 0], arrowup: [0, -1], arrowdown: [0, 1] }[k];
  if (e.key === 'Escape') { if (S.placing) cancelPlacing(); else if (plan.tool) setTool(null); else if (v3?.walk) v3.stopWalk(); else S.pick(null); }
  else if (cmd && k === 'z') { e.preventDefault(); if (e.shiftKey) back(redo, undo); else back(undo, redo); } else if (cmd && k === 'y') { e.preventDefault(); back(redo, undo); }
  else if (cmd && k === 'd' && o) { e.preventDefault(); duplicate(o); }
  else if (e.key === 'F3') { e.preventDefault(); plan.magnet = !plan.magnet; toolbar(); }
  else if (!cmd && /^\d$/.test(e.key) && plan.tool?.pts?.length) { const f = hintBar.querySelector('input'); if (f) { e.preventDefault(); f.focus(); f.value = e.key; } }
  else if (e.key === 'Enter' && plan.tool?.kind === 'wall') setTool(null);
  else if (cmd) { /* phím tắt của trình duyệt */ }
  else if (v3?.walk && arrow) { e.preventDefault(); if (arrow[0]) { v3.walk.yaw -= arrow[0] * 0.12; v3.look(); } else v3.step(-arrow[1] * 0.2, 0); }
  else if (e.key === 'Delete' || e.key === 'Backspace') { if (S.sel && S.sel.type !== 'wall') { e.preventDefault(); remove(); } }
  else if (k === 'r' && o) rotate(o, 90);
  else if (arrow && o) { e.preventDefault(); const n = e.shiftKey ? 100 : e.altKey ? 1 : 10; o.x += arrow[0] * n; o.y += arrow[1] * n; commit(); }
  else if (arrow && (S.sel?.type === 'free' || S.sel?.type === 'wall')) {
    // Nhích tường đang chọn theo phương vuông góc với nó; tường rời đi được cả dọc.
    const s = S.sel, r = s.type === 'free' ? S.d.walls.find(w => w.id === s.id) : S.d.rooms.find(q => q.id === s.id), i = s.wall || 0, w = walls(r)[i], n = e.shiftKey ? 100 : e.altKey ? 1 : 10, k = arrow[0] * w.n[0] + arrow[1] * w.n[1]; e.preventDefault();
    if (Math.abs(k) > 0.3) { const to = pushWall(S.d, r, i, Math.sign(k) * n); if (!to) { toast('Không dời thêm được vì tường nối vào quá ngắn'); return; } if (!r.a) S.sel = { ...s, wall: to(i) }; commit(); }
    else if (r.a && !attached(S.d, r)) { slideWall(S.d, r, Math.sign(arrow[0] * w.u[0] + arrow[1] * w.u[1]) * n); commit(); }
  }
});

// ------------------------------------------------------------- Khởi động
(async () => {
  let D;
  try { D = await (await api(`/thiet-ke/${id}/du-lieu`)).json(); } catch (e) { root.replaceChildren(h('p.empty', {}, 'Không mở được bản vẽ: ' + e.message)); return; }
  C = { products: D.products, decors: D.decor, finishes: D.finishes, floors: D.floors, boards: D.boards, grains: new Set(D.grains), hinges: D.hinges, slides: D.slides, handles: D.handles, sliders: D.sliders, tracks: D.tracks, company: D.company, product: new Map(D.products.map(p => [p.product.id, p])), decor: new Map(D.decor.map(p => [p.item.kind, p])), board: new Map(D.boards) };
  S.d = D.design; S.info = D.info; rev = D.rev; base = JSON.stringify(S.d); S.mats = new Materials(D.finishes, D.floors);
  try { view = localStorage.getItem('tk-view') || (innerWidth < 900 ? '2d' : 'both'); } catch { /* bỏ qua */ }
  if (innerWidth < 900 && view === 'both') view = '2d';
  walkPad.append(...[['↑', .35, 0, 0], ['↺', 0, 0, .3], ['↻', 0, 0, -.3], ['↓', -.35, 0, 0]].map(([t, f, s, a]) => h('button', { 'aria-label': { '↑': 'Tiến', '↓': 'Lùi', '↺': 'Quay trái', '↻': 'Quay phải' }[t], onclick: () => { if (a) { v3.walk.yaw += a; v3.look(); } else v3.step(f, s); } }, t)), h('button.primary', { onclick: () => v3.stopWalk() }, 'Thoát'));
  P3.append(walkPad); views.append(P2, P3); stage.append(views, hintBar); stage.dataset.view = view; root.replaceChildren(bar, libBox, stage, panBox, sheet); document.body.classList.add('tk-page');
  // Khi đang đặt đồ, vùng vẽ nhận thao tác trước cả hai khung nhìn.
  for (const t of ['pointerdown', 'pointermove', 'pointerup']) views.addEventListener(t, e => { if (!S.placing || document.body.classList.contains('tk-drag')) return; e.stopPropagation(); if (t !== 'pointerup' || e.pointerType === 'touch') placeAt(e); if (t === 'pointerup' && S.placing?.on) drop(); }, true);
  // Chạm vào bản vẽ thì đóng ngăn kéo trên màn hình nhỏ.
  views.addEventListener('pointerdown', () => root.classList.remove('lib', 'pan'));
  plan = new Plan(P2.querySelector('canvas'), S);
  try { v3 = new View3D(P3.querySelector('canvas'), S); S.onWalk = () => { walkPad.hidden = true; toolbar(); }; }
  catch (e) { console.warn(e); P3.replaceChildren(h('p.empty', {}, 'Máy này chưa bật được đồ hoạ 3D (WebGL). Mặt bằng, khối lượng và báo giá vẫn dùng bình thường.')); }
  toolbar(); library(); renderPanel(); plan.size(); if (v3) { v3.size(); v3.sync(); v3.fit(); }
  root.dataset.ready = '1';
  if (v3) {
    const t = new Thumbs(S.mats), todo = [...C.products, ...C.decors];
    const next = () => {
      const end = performance.now() + 14;
      while (todo.length && performance.now() < end) {
        const c = todo.shift(), z = c.product ? [c.product.w, c.product.d, c.product.h] : c.item.size, wood = c.product ? (/bep|lavabo/.test(c.product.id) ? 'xanh-reu' : 'soi') : c.item.color;
        try { const u = t.make(c.prims, { kind: c.product ? 'sp' : c.item.kind, w: z[0], d: z[1], h: z[2], color: wood, color2: 'trang', stone: c.product?.spec.top_rails, corner: c.product?.spec.shape === 'goc' }); thumbs.set(cardKey(c), u); const im = libBox.querySelector(`[data-thumb="${CSS.escape(cardKey(c))}"] img`); if (im) im.src = u; } catch (e) { console.warn(cardKey(c), e); }
      }
      if (todo.length) setTimeout(next, 8); else { t.free(); root.dataset.thumbs = '1'; }
    };
    setTimeout(next, 60);
  }
})();

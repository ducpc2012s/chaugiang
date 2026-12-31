// Trang thiết kế: thư viện, thao tác, khung thông số, tự lưu. Số liệu và tiền do lõi Rust trả về.
import { View3D, Thumbs, Materials } from './view3d.js';
import { Plan } from './plan.js';
import { walls, poly, outer, bounds, snap, gaps, resize, setWallLength, setClear, setThick, setRoomThick, setArc, arcOf, arcInfo, arcFor, halfArc, closeLoop, moveEnd, pushWall, slideWall, attached, clear, closing, chainPoints, corners, depth, top, roomAt, roomFor, setSink, readMm, fmt, clamp, isProduct, hosts, cargo, ceilingOver, setArm, setCut, tray, arm, area2, toLocal, toPlan, hostSpans, roomZones, inPoly, edgeDist, labelPoint, freePoly } from './geom.js';
import { Menu, typing } from './menu.js';
import { elevations } from './elevation.js';
import { crafts } from './craft.js';
import { chip, isWood } from './texture.js';
import { joiner, elevation, layout, tiersOf, lead, endsOf, mini, zone, cabin, shelfYsOf, PRESETS, KINDS, TRIM, MIN_CABIN, MIN_ZONE } from './cabin.js';
import { createRenderAI } from './render_ai.js';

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
    else if (k in el && k !== 'list') { el[k] = v; if (k === 'value') el._v = v; } else el.setAttribute(k, v === true ? '' : v);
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
  turn: 'M20 11a8 8 0 1 0-2.300 6.300M20 4v7h-7', copy: 'M9 9h11v11H9zM5 15H4V4h11v1', wide: 'M3 5v14M21 5v14M7 12h10M10 9l-3 3 3 3M14 9l3 3-3 3', eye: 'M2 12s3.500-6 10-6 10 6 10 6-3.500 6-10 6S2 12 2 12zM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6', trash: 'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5',
  color: 'M12 3s6 6.500 6 11a6 6 0 0 1-12 0c0-4.500 6-11 6-11z', box: 'M4 8l8-4 8 4v8l-8 4-8-4zM4 8l8 4 8-4M12 12v8', front: 'M3 5h18v14H3zM9 5v14M15 5v14M7 11v2M17 11v2', part: 'M4 4h16v5H4zM4 12h7v8H4zM14 12h6v8h-6z', gear: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 9.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5M9 19.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5', swap: 'M4 8h14l-4-4M20 16H6l4 4', corner: 'M4 4v16h16M4 12h8v8',
  canh: 'M5 3h14v18H5zM8 6h8v12H8z', nam: 'M6 3h12v18H6zM15 9v6', khoet: 'M4 5h16v14H4zM9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0', sua: 'M4 5h16v14H4zM4 10h16M10 10v9', bo: 'M4 4v16h5A11 11 0 0 0 20 9V4z', floor: 'M3 17l9 4 9-4-9-4zM12 3v7', ceil: 'M3 5h18M6 5v4h12V5', bill: 'M6 3h12v18l-3-2-3 2-3-2-3 2zM9 8h6M9 12h6', more: 'M6 12a1 1 0 1 0-2 0 1 1 0 0 0 2 0M13 12a1 1 0 1 0-2 0 1 1 0 0 0 2 0M20 12a1 1 0 1 0-2 0 1 1 0 0 0 2 0', side: 'M4 5h16v14H4zM15 5v14', burger: 'M4 7h16M4 12h16M4 17h16', plus: 'M12 5v14M5 12h14', minus: 'M5 12h14', dung: 'M3 20V5h18v15M3 20h18M6 20v-7h7v7M9.500 13v7M15 8h4v5h-4z', save: 'M5 4h11l3 3v13H5zM8 4v5h7V4M8 20v-6h8v6', reset: 'M4 12a8 8 0 1 0 2.500-5.800M4 4v5h5', check: 'M5 12.500l4.500 4.500L19 7.500', decor: 'M8 21h8l1-7H7zM12 14V8M12 8c0-3 2-5 5-5 0 3-2 5-5 5zM12 10c0-2-2-4-5-4 0 2 2 4 5 4z', home: 'M4 11l8-7 8 7v9H4zM10 20v-6h4v6', text: 'M5 6V4h14v2M12 4v16M9 20h6', x: 'M6 6l12 12M18 6L6 18',
  sparkle: 'M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9L12 3zM19 3v3M17.5 4.5h3M5 17v3M3.5 18.5h3',
  map: 'M3 4h18v16H3zM3 12h18M11 4v16',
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
const C = {}; // danh mục: sản phẩm, đồ trang trí, vật tư (cập nhật tại chỗ để các mô-đun dùng chung)
/** Tìm đoạn tường thông thoáng chứa điểm `s` (từ các bức tường cắt ngang gần nhất) và vị trí chính giữa đoạn cho cửa rộng `ow`. */
function wallMidFor(r, w, s, ow) {
  const spans = hostSpans(S.d, r, w);
  let pick = spans.find(([lo, hi]) => s >= lo - 2 && s <= hi + 2);
  if (!pick) pick = spans.sort((a, b) => Math.min(Math.abs(s - a[0]), Math.abs(s - a[1])) - Math.min(Math.abs(s - b[0]), Math.abs(s - b[1])))[0] || [0, w.len];
  const [lo, hi] = pick;
  return [lo, hi, lo + (hi - lo - ow) / 2];
}
const S = {
  d: null, sel: null, info: null, mats: null, placing: null, moveGroup: false, focus: null,
  picked: () => (S.sel?.type === 'object' ? S.d.objects.find(o => o.id === S.sel.id) : null),
  groupPeers: o => (o?.group ? S.d.objects.filter(q => q.group === o.group) : o ? [o] : []),
  badIds: () => (S.info?.warnings || []).flatMap(w => w.ids),
  sizable: o => !POINTS.has(o.kind),
  gloss: o => { const m = C.boardMeta?.[specOf(o)?.front]; return m ? !!m.gloss : /acrylic|bóng/i.test(C.board?.get(specOf(o)?.front) || ''); },
  busy: () => !!S.placing,
  opening(oid) { for (const r of hosts(S.d)) { const o = r.openings.find(q => q.id === oid); if (o) return [r, o]; } return []; },
  inFocus(o) {
    const F = S.focus; if (!F || !o) return true;
    if (F.kind === 'room') return roomFor(S.d, o)?.id === F.roomId;
    const pt = sunkIn(o) ? toPlan(o, 0, depth(o) / 2 + 30) : [o.x, o.y];
    return inPoly(F.poly, ...pt) || edgeDist(F.poly, pt) <= 80;
  },
  onOpenClick(h) {
    if (h.id) {
      const o = S.d.objects.find(q => q.id === h.id);
      if (o && canOpenObj(o)) { toggleOpenObj(o); return; }
      if (o) toast(`${nameOf(o)} không có cánh hoặc ngăn kéo để mở.`);
      return;
    }
    if (h.opening) {
      const [, op] = S.opening(h.opening);
      if (op && op.kind !== 'trong') { toggleOpenDoor(op); return; }
      toast('Ô trống này không có cánh cửa để mở.');
      return;
    }
    toast('Bấm trực tiếp vào tủ hoặc cửa trong khung 3D để mở / đóng riêng. Bấm Esc để thoát.', true);
  },
  part: null, // tấm ván đang trỏ: { id, key }
  part3: o => (craft && S.part?.id === o.id ? craft.part(o) : null),
  bay: null, // khoang đang chọn trong tủ đang chọn: { id, i, t, z }
  pick(sel) {
    const prev = S.picked(), next = sel?.type === 'object' ? S.d.objects.find(o => o.id === sel.id) : null;
    if (!next?.group || next.group !== prev?.group) S.moveGroup = false;
    S.sel = sel; if (S.bay && S.bay.id !== sel?.id) S.bay = null; if (S.part && S.part.id !== sel?.id) S.part = null; panel(); toolbar(); paint();
  },
  live() { paint(); if (S.sel?.type === 'free' || S.sel?.type === 'wall' || (S.sel?.type === 'object' && cabinet(S.picked()))) panel(); },
  move(o, x, y, e) {
    const peers = o.group && (S.moveGroup || e.altKey) ? S.groupPeers(o) : null;
    if (peers && peers.length > 1) {
      const ids = new Set(peers.map(q => q.id));
      const nx = e.shiftKey ? Math.round(x) : Math.round(x / 10) * 10, ny = e.shiftKey ? Math.round(y) : Math.round(y / 10) * 10;
      let dx = nx - o.x, dy = ny - o.y;
      if (!e.shiftKey) {
        const b = bounds(peers.flatMap(q => corners(q))), bw = b[2] - b[0], bd = b[3] - b[1];
        const cx = (b[0] + b[2]) / 2 + dx, cy = (b[1] + b[3]) / 2 + dy;
        const fakeD = { ...S.d, objects: S.d.objects.filter(q => !ids.has(q.id)) };
        const sn = snap(fakeD, { id: -999, kind: 'combo', w: bw, d: bd, h: 2000, z: 0, x: cx, y: cy, rot: 0 }, cx, cy, { tol: Math.min(snapTol(), 90), free: false, wall: false });
        dx = sn.x - (b[0] + b[2]) / 2; dy = sn.y - (b[1] + b[3]) / 2;
      }
      for (const q of peers) { q.x = Math.round((q.x + dx) * 100) / 100; q.y = Math.round((q.y + dy) * 100) / 100; }
      S.live(); return;
    }
    const ownW = o.kind === 'sp' ? true : C.decor.get(o.kind)?.item.wall;
    const sn = snap(S.d, o, x, y, { tol: snapTol(), free: e.shiftKey, wall: ownW });
    Object.assign(o, pos(sn));
    adaptPlacement(o, { free: !!e.shiftKey, wall: sn.wall || null });
    S.live();
  },
  stretch(o, side, size, e) {
    let v = e.shiftKey ? size : Math.round(size / 10) * 10;
    if (!e.shiftKey && (side === 'l' || side === 'r')) { const g = gaps(S.d, o)[side === 'r' ? 1 : 0]; if (g !== null && Math.abs(o.w + g - v) < snapTol() * 0.7) v = o.w + g; }
    if (side === 't') { const r = roomFor(S.d, o); if (r && !e.shiftKey) for (const h of [r.h, ceilingOver(r, o)]) if (Math.abs(o.z + v - h) < 60) v = h - o.z; }
    resize(o, side, v); S.live();
  },
  slideOpening(o, r, p) {
    const w = walls(r).filter(w => !w.arc).map(w => ({ w, s: (p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1], k: Math.abs((p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1]) })).filter(q => q.s > -300 && q.s < q.w.len + 300).sort((a, b) => a.k - b.k)[0];
    if (!w) return; o.wall = w.w.i; let at = Math.round((w.s - o.w / 2) / 10) * 10;
    const [, , mid] = wallMidFor(r, w.w, w.s, o.w);
    if (Math.abs(at - mid) < 60) at = mid;
    o.at = Math.round(clamp(at, 0, Math.max(0, w.w.len - o.w))); if (S.sel?.id !== o.id) S.pick({ type: 'opening', id: o.id }); S.live();
  },
  stretchOpening(edge, p) {
    const [r, o] = S.opening(S.sel.id), w = walls(r)[o.wall], s = Math.round(clamp((p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1], 0, w.len) / 10) * 10;
    if (edge) o.w = Math.max(200, s - o.at); else { const end = o.at + o.w; o.at = Math.min(s, end - 200); o.w = end - o.at; } S.live();
  },
  /** Đã gõ chiều dài rồi bấm lên bản vẽ: điểm bấm chỉ để chọn hướng. */
  typed(t, q) { if (t.end) return q; const v = readMm(hintBar.querySelector('input')?.value || ''), l = t.pts.at(-1); if (!l || !(v >= 50 && v <= 50000)) return q; const n = Math.hypot(q[0] - l[0], q[1] - l[1]); return n < 1 ? q : [0, 1].map(i => Math.round(l[i] + (q[i] - l[i]) * v / n)); },
  bayOf: o => (S.bay?.id === o.id && S.picked() === o ? S.bay : null), layOf, bayBox, pickAt,
  menu: openMenuAt, commit, addRoom, finishDraw, editDim, shape, wallPoint, arcPoint, drawn: () => hint(),
};
const pos = p => ({ x: Math.round(p.x * 100) / 100, y: Math.round(p.y * 100) / 100, rot: p.rot });
const snapTol = () => clamp(16 / plan.s, 40, 220);
const newId = () => ++S.d.next_id;
const specOf = o => o?.spec || (o?.product ? C.product.get(o.product.id)?.product.spec || o.product.spec : null);
const byParts = o => isProduct(o) && !!o.product && (C.product.get(o.product.id)?.product || o.product).cost_mode === 'boctach';
const sunkIn = o => { if (!byParts(o)) return 0; const s = specOf(o); return s?.shape === 'thung' && s.recess > 0 ? o.d - (C.thick[s.front || s.carcass] || 17) : 0; };
setSink(sunkIn); setCut(o => specOf(o)?.plan === 'cheo');
setArm(o => { if (!byParts(o)) return null; const s = specOf(o); return s?.shape === 'goc' ? Math.min(s.arm > 0 ? s.arm : Math.trunc(Math.min(o.w, o.d) * 2 / 3), o.w, o.d) : null; });
const nameOf = o => o.name || (isProduct(o) ? o.product.name : C.decor.get(o.kind)?.item.name) || 'Đồ vật';

// ------------------------------------------------------------- Hình khối từ lõi Rust
const shapes = new Map(), asking = new Map(), last = new Map(); let askT;
function shape(o) {
  const spec = isProduct(o) ? specOf(o) : null, by = byParts(o);
  const key = JSON.stringify([o.kind, o.w, o.d, o.h, o.stone, by, spec]);
  if (shapes.has(key)) { const r = { ...shapes.get(key), key, stale: false, from: [o.w, o.d, o.h] }; last.set(o.id, r); return r; }
  asking.set(key, { key, kind: o.kind, w: o.w, d: o.d, h: o.h, stone: !!o.stone, by_spec: by, spec });
  clearTimeout(askT); askT = setTimeout(askShapes, 60);
  // Trong lúc chờ, kéo giãn tạm hình cũ nhưng giữ nguyên key của prims cũ để View3D dựng lại khi hình mới về.
  const prev = last.get(o.id);
  return prev ? { ...prev, stale: true } : { prims: null, key, stale: true, from: [o.w, o.d, o.h] };
}
async function askShapes() {
  const list = [...asking.values()]; asking.clear(); if (!list.length) return;
  try { for (let i = 0; i < list.length; i += 400) { const got = await (await api('/thiet-ke/hinh', asJson('POST', list.slice(i, i + 400)))).json(); for (const [k, v] of Object.entries(got)) shapes.set(k, v); } }
  catch (e) { toast('Không dựng được hình: ' + e.message); return; }
  if (shapes.size > 3000) for (const k of [...shapes.keys()].slice(0, 1500)) shapes.delete(k);
  paint(); craft?.refresh(); if (S.picked() && byParts(S.picked()) && !grabbing && !(panBox.contains(document.activeElement) && typing(document.activeElement))) panel();
}

// ------------------------------------------------------------- Tủ chia khoang, ghép góc
/** Tủ thùng tính theo cấu tạo, chia khoang được (cả cánh mở lẫn khoang trong tủ cánh lùa). */
const boxed = o => !!o && byParts(o) && specOf(o)?.shape === 'thung', cabinet = o => boxed(o);
const J = joiner({ spec: specOf, can: boxed, plain: o => specOf({ ...o, spec: null }) });
let grabbing = false;
function layOf(o) {
  if (!cabinet(o)) return null; const s = specOf(o), shObj = shape(o), sh = shObj.lay, fresh = !shObj.stale && shapes.has(shObj.key);
  let lay;
  if ((grabbing || !fresh) && s.cabins?.length) {
    const clad = sh?.clad || [0, 0], wb = Math.max(100, o.w - clad[0] - clad[1]);
    lay = layout(s.sliding > 0 ? { ...s, ends: undefined } : s, wb, tiersOf(s, o.h));
    if (clad[0]) for (const b of lay.bays) { b.x += clad[0]; b.bx += clad[0]; }
    if (sh?.ends) lay.ends = sh.ends;
    if (sh?.t) lay.t = sh.t;
  } else {
    lay = sh || (s.cabins?.length ? layout(s.sliding > 0 ? { ...s, ends: undefined } : s, o.w, tiersOf(s, o.h)) : null);
  }
  return lay ? { lay, ends: endsOf(s) } : null;
}
function bayBox(o) {
  const b = S.bayOf(o), l = b && layOf(o)?.lay, q = l?.bays[b.i]; if (!q) return null; const s = specOf(o), z = q.cabin.void && !b.t ? null : q.tiers[b.t]?.[b.z];
  return z ? { x: q.x, w: q.w, y: s.plinth + z.y, h: z.h } : { x: q.x, w: q.w, y: 0, h: s.plinth + l.tiers[0] };
}
/** Bấm vào mặt tủ trong 3D: chọn đúng khoang và ô tại điểm đó. */
function pickAt(o, x, y, up = 0, quiet, panelAt) {
  // Chuột phải trỏ đúng một tấm; chuột trái bấm lần hai vào khoang đang chọn mới vào tới tấm.
  const was = S.bayOf(o), got = pickBay(o, x, y, up), now = S.bayOf(o), same = !now || (was && was.i === now.i && was.t === now.t && was.z === now.z), key = shape(o).panels?.[panelAt]?.key;
  S.part = key && (quiet || (same && S.sel?.id === o.id && S.seen === o.id)) ? { id: o.id, key } : null; S.seen = o.id; if (!quiet) { panel(); paint(); } return got || !!S.part;
}
function pickBay(o, x, y, up) {
  const l = layOf(o)?.lay, s = specOf(o); if (!l?.bays.length) return false; const lx = clamp(toLocal(o, x, y)[0] + o.w / 2, 0, o.w), h = up - o.z - s.plinth;
  let i = l.bays.findIndex(b => lx < b.x + b.w); if (i < 0) i = l.bays.length - 1;
  const t = l.tiers[1] && h > l.tiers[0] ? 1 : 0, z = l.bays[i].cabin.void && !t ? 0 : Math.max(0, l.bays[i].tiers[t].findIndex(q => h >= q.y)); S.bay = { id: o.id, i, t, z }; return true;
}
/** Đổi tủ sang danh sách khoang riêng để sửa; giữ nguyên hình hiện tại kể cả khi khoang đàn hồi đã nhân bản. */
function own(o) {
  const s = specOf(o);
  if (!s.cabins?.length) {
    const l = layOf(o)?.lay || shape(o).lay;
    if (!l?.bays.length) { toast('Đang tính khoang tủ, thử lại sau giây lát'); return null; }
    o.spec = o.spec || copy(s);
    o.spec.cabins = l.bays.map(b => copy(b.cabin));
  } else {
    const l = layOf(o)?.lay;
    if (l?.bays.length && l.bays.length !== s.cabins.length) {
      o.spec = o.spec || copy(s);
      o.spec.cabins = l.bays.map(b => ({ ...copy(b.cabin), repeat: false }));
    } else if (!o.spec) {
      o.spec = copy(s);
    }
  }
  return o.spec.cabins;
}
const geoKey = o => JSON.stringify([o.x, o.y, o.z, o.rot, o.w, o.d, o.h, o.solo, o.trim, o.product?.id, { ...specOf(o), ends: 0, cabins: 0 }]);
function joinUp(again) {
  const prev = base ? JSON.parse(base) : null, old = new Map((prev ? prev.objects : []).map(o => [o.id, o])), ids = new Set(again), sized = new Set();
  for (const o of S.d.objects) { const p = old.get(o.id); if (!p || geoKey(p) !== geoKey(o)) ids.add(o.id); if (p && p.w !== o.w) sized.add(o.id); old.delete(o.id); }
  for (const k of old.keys()) ids.add(k); // tủ vừa xoá: dãy kia trở lại bình thường
  if (prev && (JSON.stringify(prev.rooms) !== JSON.stringify(S.d.rooms) || JSON.stringify(prev.walls) !== JSON.stringify(S.d.walls))) ids.add(-1);
  if (!ids.size) return; const was = new Map(S.d.objects.map(o => [o.id, o.w])), fresh = J.join(S.d, ids, sized), cut = S.d.objects.filter(o => o.w !== was.get(o.id));
  if (fresh.length) toast(`Đã ghép góc ${fresh.map(o => nameOf(o)).join(' với ')}. ${cut.length ? cut.map(o => `${nameOf(o)} cắt còn ${fmt(o.w)} mm cho vừa chỗ.`).join(' ') : 'Cánh và ngăn kéo tránh nhau, có nẹp bù.'}`, true);
}

// ------------------------------------------------------------- Lưu, hoàn tác & Danh mục mã màu hãng
let base = '', undo = [], redo = [], saveT, dirty = false, saving = null, stuck = false, rev = 0, libraryRev = 0, reloading = false, lastLibCheck = 0;
const NON_ASCII = /[^\x00-\x7f]/;
const fold = s => {
  const str = String(s || '');
  if (!str) return '';
  return NON_ASCII.test(str)
    ? str.normalize('NFD').replace(/[\u0300-\u036f\u1ab0-\u1aff\u1dc0-\u1dff]/g, '').replace(/[đĐ]/g, 'd').toLowerCase()
    : str.toLowerCase();
};
const fmtNum = n => String(Math.trunc(Number(n) || 0)).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
const patKeywords = pat => {
  if (pat === 'go' || pat === 'goth') return 'van go';
  if (!pat) return 'don sac mau tron';
  if (pat === 'da') return 'van da';
  if (pat === 'tra') return 'van da travertine';
  if (pat === 'vai') return 'van vai';
  if (pat === 'kl') return 'kim loai';
  if (pat === 'betong') return 'be tong trang tri';
  if (pat === 'maicat') return 'terrazzo trang tri';
  return 'trang tri';
};
const matchesMultiTokens = (hay, tokens) => {
  const words = hay.split(/[^a-z0-9]+/).filter(Boolean);
  return tokens.every(tk => {
    if (/\d/.test(tk)) return hay.includes(tk);
    if (tk.length <= 2) return words.includes(tk);
    return words.some(w => w === tk || w.startsWith(tk));
  });
};
const VENDOR_BRANDS = ['An Cường', 'Minh Long', 'Mộc Phát', 'Ba Thanh'];
const VENDOR_SET = new Set(VENDOR_BRANDS);
const DEF_SURFACES = [['melamine', 'Melamine'], ['laminate', 'Laminate'], ['acrylic', 'Acrylic'], ['veneer', 'Veneer'], ['khac', 'Khác']];
const SURF_BADGE = { melamine: 'MEL', laminate: 'LAM', acrylic: 'ACR', veneer: 'VEN', khac: 'KHÁC' };
const TEX_RE = /^[0-9a-f]{16}$/;
const HEX_RE = /^#[0-9a-fA-F]{3,8}$/;
const BUILTIN_ID_RE = /^(ac-|gml-|mp-|bt-)/;
const RECENT_COLORS_KEY = 'tk-recent-colors';
const CP_BATCH = 60;
const CP_PATTERNS = [
  ['all', 'Tất cả'],
  ['go', 'Vân gỗ'],
  ['tr', 'Đơn sắc'],
  ['da', 'Vân đá'],
  ['vai', 'Vân vải'],
  ['kl', 'Kim loại'],
  ['khac', 'Trang trí'],
];

function readRecentColors() {
  try {
    const arr = JSON.parse(localStorage.getItem(RECENT_COLORS_KEY) || '[]');
    return Array.isArray(arr) ? arr.filter(x => typeof x === 'string' && x) : [];
  } catch { return []; }
}
function pushRecentColor(code) {
  const id = resolveColor(code);
  if (!id) return;
  try {
    const seen = new Set([id]);
    const rest = [];
    for (const x of readRecentColors()) {
      const r = resolveColor(x);
      if (r && !seen.has(r)) { seen.add(r); rest.push(r); }
    }
    const next = [id, ...rest].slice(0, 6);
    localStorage.setItem(RECENT_COLORS_KEY, JSON.stringify(next));
  } catch { /* bỏ qua */ }
}
async function fetchColors(revalidate = false, url = '/api/colors') {
  const r = await api(url, revalidate ? { cache: 'no-cache' } : undefined);
  return r.json();
}
const defWood = () => C.defaultColor || 'ac-388ev';
const defWhite = () => C.defaultWhite || 'ac-101sh';
/** Ánh xạ mã màu theo thứ tự: mã thật trong bảng giá trước, rồi mới tới alias mã cũ. */
function resolveColor(code) {
  if (!code) return '';
  if (C.hexes?.has(code)) return code;
  const alias = C.colorAliases && Object.hasOwn(C.colorAliases, code) ? C.colorAliases[code] : '';
  if (alias && C.hexes?.has(alias)) return alias;
  return code;
}
function findFinish(code) {
  if (!code) return null;
  const direct = C.hexes?.get(code);
  if (direct) return direct;
  const alias = C.colorAliases && Object.hasOwn(C.colorAliases, code) ? C.colorAliases[code] : '';
  return (alias && C.hexes?.get(alias)) || null;
}
function colorHex(code, fallback = '#f3f1ec') {
  const h0 = findFinish(code)?.[2];
  return h0 && HEX_RE.test(h0) ? h0 : fallback;
}
function colorLabel(code) {
  return findFinish(code)?.[1] || '';
}
function hydrateColors(D, apiColors) {
  const fCache = new Map();
  const fc = s => {
    if (!s) return '';
    let v = fCache.get(s);
    if (v === undefined) { v = fold(s); fCache.set(s, v); }
    return v;
  };
  const brands = apiColors?.brands?.length ? apiColors.brands : [...VENDOR_BRANDS, 'Xưởng'];
  const surfaces = apiColors?.surfaces?.length ? apiColors.surfaces : DEF_SURFACES;
  const patterns = apiColors?.patterns?.length ? apiColors.patterns : [['go', 'Vân gỗ'], ['', 'Đơn sắc'], ['da', 'Vân đá'], ['betong', 'Bê tông'], ['vai', 'Vân vải'], ['kl', 'Kim loại']];
  const aliases = apiColors?.aliases || D.colorAliases || {};
  const defaultColor = apiColors?.defaultColor || D.defaultColor || 'ac-388ev';
  const defaultWhite = apiColors?.defaultWhite || D.defaultWhite || 'ac-101sh';
  const finishes = [];
  const hexes = new Map();
  const colorMeta = Object.create(null);
  let hasWorkshop = false, hasPriced = false;

  if (apiColors && Array.isArray(apiColors.colors) && apiColors.colors.length) {
    const bFold = brands.map(fc);
    const sFold = surfaces.map(([c, l]) => `${fc(c)} ${fc(l)}`);
    for (const r of apiColors.colors) {
      const id = String(r[0] || '');
      if (!id) continue;
      const sku = String(r[1] || '');
      const name = String(r[2] || '');
      const bi = Number(r[3]) || 0;
      const si = Number(r[4]) || 0;
      const brand = brands[bi] || 'Xưởng';
      const surfPair = surfaces[si] || ['khac', 'Khác'];
      const surf = surfPair[0] || 'khac';
      const surfLabel = surfPair[1] || 'Khác';
      const pat = String(r[5] || '');
      const hex = HEX_RE.test(r[6]) ? r[6] : '#e6dfd4';
      const fin = String(r[7] || '');
      const tex = TEX_RE.test(r[8]) ? r[8] : '';
      const asp = tex ? (Number(r[9]) || 0) : 0;
      const board = String(r[10] || '');
      const edge = String(r[11] || '');
      const price = Number(r[12]) || 0;
      const edge_price = Number(r[13]) || 0;
      const grainNum = Number(r[14]);
      const grain = grainNum === 1 ? true : grainNum === 0 ? false : null;
      const grp = String(r[15] || '');
      const sub = String(r[16] || '');
      const label = sku ? `${sku} · ${name}` : name;
      const display = brand && sku ? `${brand} ${sku} · ${name}` : brand ? `${brand} · ${name}` : label;
      const workshop = bi >= 4 || !VENDOR_SET.has(brand) || !(BUILTIN_ID_RE.test(id) || id === 'ml-202sh');
      if (workshop) hasWorkshop = true;
      if (price > 0 || edge_price > 0) hasPriced = true;
      const search = `${bFold[bi] || ''} ${fc(sku)} ${fc(name)} ${id.toLowerCase()} ${sFold[si] || ''} ${fc(sub)} ${fc(pat)} ${patKeywords(pat)}${workshop ? ' xuong' : ''}`.replace(/\s+/g, ' ').trim();
      const tup = [id, label, hex, pat, grp, surf, fin, tex, asp];
      finishes.push(tup);
      hexes.set(id, tup);
      colorMeta[id] = { sku, brand, name, display, board, edge, price, edge_price, grain, surface: surf, surfLabel, subline: sub, finish: fin, tex, tex_aspect: asp, pattern: pat, group: grp, brandIdx: bi, surfIdx: si, workshop, search };
    }
  } else {
    const rawMeta = D.colorMeta || {};
    for (const f of D.finishes || []) {
      const id = String(f[0] || '');
      if (!id) continue;
      const label = String(f[1] || '');
      const hex = HEX_RE.test(f[2]) ? f[2] : '#e6dfd4';
      const pat = String(f[3] || '');
      const grp = String(f[4] || '');
      const surf = String(f[5] || 'khac') || 'khac';
      const fin = String(f[6] || '');
      const tex = TEX_RE.test(f[7]) ? f[7] : '';
      const asp = tex ? (Number(f[8]) || 0) : 0;
      const m = Object.hasOwn(rawMeta, id) ? rawMeta[id] : {};
      const brand = String(m.brand || '');
      const sku = String(m.sku || '');
      const display = String(m.display || label);
      const price = Number(m.price) || 0;
      const edge_price = Number(m.edge_price) || 0;
      const workshop = !brand || !VENDOR_SET.has(brand) || !(BUILTIN_ID_RE.test(id) || id === 'ml-202sh');
      if (workshop) hasWorkshop = true;
      if (price > 0 || edge_price > 0) hasPriced = true;
      const surfLabel = (surfaces.find(x => x[0] === surf) || ['khac', 'Khác'])[1];
      const search = `${fc(brand)} ${fc(sku)} ${fc(label)} ${id.toLowerCase()} ${fc(surf)} ${fc(surfLabel)} ${fc(pat)} ${patKeywords(pat)}${workshop ? ' xuong' : ''}`.replace(/\s+/g, ' ').trim();
      const tup = [id, label, hex, pat, grp, surf, fin, tex, asp];
      finishes.push(tup);
      hexes.set(id, tup);
      colorMeta[id] = { sku, brand, name: label, display, board: m.board || '', edge: m.edge || '', price, edge_price, grain: m.grain ?? null, surface: surf, surfLabel, subline: '', finish: fin, tex, tex_aspect: asp, pattern: pat, group: grp, brandIdx: VENDOR_BRANDS.indexOf(brand), surfIdx: surfaces.findIndex(x => x[0] === surf), workshop, search };
    }
  }
  return { finishes, hexes, colorMeta, colorAliases: aliases, defaultColor, defaultWhite, colorBrands: brands, colorSurfaces: surfaces, colorPatterns: patterns, hasWorkshopColors: hasWorkshop, hasPricedColors: hasPriced };
}
function applyCatalog(D, apiColors = null) {
  const col = hydrateColors(D, apiColors);
  Object.assign(C, {
    products: D.products, decors: D.decor, combos: D.combos || [], stylePresets: D.stylePresets || [],
    finishes: col.finishes, colorMeta: col.colorMeta, floors: D.floors,
    colorAliases: col.colorAliases, defaultColor: col.defaultColor, defaultWhite: col.defaultWhite,
    colorBrands: col.colorBrands, colorSurfaces: col.colorSurfaces, colorPatterns: col.colorPatterns,
    hasWorkshopColors: col.hasWorkshopColors, hasPricedColors: col.hasPricedColors,
    boards: D.boards, boardMeta: Object.assign(Object.create(null), D.boardMeta || {}), grains: new Set(D.grains), edges: D.edges || [], edgeMeta: Object.assign(Object.create(null), D.edgeMeta || {}),
    colorsUrl: D.colorsUrl || C.colorsUrl || '/api/colors',
    endFinishes: D.endFinishes || [['auto', 'Tự động theo mặt bằng'], ['trong', 'Hồi trong (dừng trên chân)'], ['san', 'Hồi chạm sàn (kín chân)'], ['op', 'Ốp hồi đồng màu cánh (ván đôi)']],
    hinges: D.hinges, slides: D.slides, handles: D.handles, legs: D.legs || [], sliders: D.sliders, tracks: D.tracks,
    extras: D.extras || [], bindings: D.bindings || {}, stoneProducts: D.stoneProducts || [], finishProducts: D.finishProducts || [],
    styles: D.styles, pulls: D.pulls, pullPositions: D.pullPositions || [['tu-dong', 'Tự động'], ['tren', 'Phía trên'], ['duoi', 'Phía dưới'], ['trai', 'Bên trái'], ['phai', 'Bên phải']], wallStyles: D.wallStyles || [], altarStyles: D.altarStyles || [], hoodStyles: D.hoodStyles || [], dishRacks: D.dishRacks || [], racks: D.racks, cuts: D.cuts, milled: D.milled, thick: D.thick,
    cornerHinge: D.cornerHinge, diagHinge: D.diagHinge, company: D.company,
    ai: D.ai || { configured: false, model: 'image-v3', resolution: '2K', output_format: 'webp', models: [] },
    product: new Map(D.products.map(p => [p.product.id, p])), decor: new Map(D.decor.map(p => [p.item.kind, p])),
    combo: new Map((D.combos || []).map(c => [c.combo.id, c])), stylePreset: new Map((D.stylePresets || []).map(p => [p.id, p])),
    board: new Map(D.boards), hexes: col.hexes,
    hwMap: new Map([...D.hinges, ...D.slides, ...D.handles, ...(D.legs || []), ...(D.extras || []).map(e => [e[0], e[1]])]),
  });
  if (!findFinish(lastColor.color)) lastColor.color = C.defaultColor || C.finishes[0]?.[0] || 'ac-388ev';
  if (!findFinish(lastColor.color2)) lastColor.color2 = C.defaultWhite || C.finishes[0]?.[0] || 'ac-101sh';
  libraryRev = D.library_rev || 0;
  const oldMats = S.mats;
  S.mats = new Materials(C.finishes, C.floors, {
    aliases: C.colorAliases,
    defaultWhite: C.defaultWhite || 'ac-101sh',
    defaultWood: C.defaultColor || 'ac-388ev',
    onUpdate: () => v3?.draw?.(),
  });
  S.aliases = C.colorAliases;
  S.defaultColor = C.defaultColor;
  S.defaultWhite = C.defaultWhite;
  S.resolveColor = resolveColor;
  S.colorHex = colorHex;
  if (oldMats && oldMats !== S.mats) {
    // Dựng lại các mesh 3D gắn với S.mats mới TRƯỚC khi giải phóng oldMats.
    if (v3) {
      if (v3.rooms instanceof Map) for (const b of v3.rooms.values()) b.key = '';
      if (v3.items instanceof Map) for (const it of v3.items.values()) it.key = '';
      v3.sync();
    }
    oldMats.disposeAll?.();
  }
}
const COATED_SURFACES = new Set(['melamine', 'laminate', 'acrylic', 'veneer']);
/** Chọn ván phủ mặc định phù hợp với bề mặt + vân của mã màu `cm` (melamine -> mdf17v/mdf17t, laminate -> lam18, acrylic -> acr18, veneer -> ven18). */
function defaultCoatedBoard(cm) {
  const want = String(cm?.surface || '').trim().toLowerCase();
  if (!COATED_SURFACES.has(want)) return null;
  const wood = cm.grain !== null && cm.grain !== undefined ? !!cm.grain : isWood(cm.pattern);
  const pref = want === 'melamine' ? (wood ? 'mdf17v' : 'mdf17t')
    : want === 'laminate' ? 'lam18'
    : want === 'acrylic' ? 'acr18'
    : want === 'veneer' ? 'ven18' : '';
  if (pref && C.board?.has(pref) && C.boardMeta?.[pref] && !C.boardMeta[pref].by_area && C.boardMeta[pref].surface === want) {
    return pref;
  }
  const match = (C.boards || []).find(([id]) => {
    const m = C.boardMeta?.[id];
    return m && !m.by_area && m.thickness >= 15 && m.surface === want && m.grain === wood;
  }) || (C.boards || []).find(([id]) => {
    const m = C.boardMeta?.[id];
    return m && !m.by_area && m.thickness >= 15 && m.surface === want;
  });
  return match ? match[0] : null;
}
/** Chọn loại ván tương ứng khi đổi mã màu `cm` trên ván hiện tại `curBoard` (khớp `PriceBook::board_for_color`). */
function resolveBoardForColor(cm, curBoard, style = '') {
  if (!cm || !curBoard) return null;
  const curMeta = C.boardMeta?.[curBoard];
  if (curMeta?.glass || curMeta?.by_area || /kính/i.test(C.board?.get(curBoard) || '')) return null;
  const keepMilledPaint = !!(style && C.milled?.includes(style) && curMeta?.surface === 'son');
  let next = null;
  if (cm.board && C.board?.has(cm.board)) {
    next = cm.board;
  } else {
    const want = String(cm.surface || '').trim().toLowerCase();
    const curSurf = curMeta?.surface || '';
    if (COATED_SURFACES.has(want) && COATED_SURFACES.has(curSurf) && curSurf !== want) {
      next = defaultCoatedBoard(cm);
    }
  }
  if (!next) return null;
  if (keepMilledPaint && C.boardMeta?.[next]?.coated) return null;
  return next;
}
function edgeForBoardColor(boardId, cm, curEdge) {
  const bSurf = C.boardMeta?.[boardId]?.surface || '';
  const cSurf = String(cm?.surface || '').trim().toLowerCase();
  const surfOk = !COATED_SURFACES.has(cSurf) || bSurf === cSurf;
  if (cm?.edge && (cm.board === boardId || (!cm.board && surfOk)) && C.edges?.some(e => e[0] === cm.edge)) return cm.edge;
  const def = C.boardMeta?.[boardId]?.default_edge || '';
  if (def && C.edges?.some(e => e[0] === def)) return def;
  return curEdge;
}
/** Đồng bộ loại ván & nẹp vào `o.spec` khi `o.color`/`o.color2` yêu cầu đổi bề mặt (khớp `design::item_of`). */
function syncSpecForColors(o) {
  if (!o || !isProduct(o) || !byParts(o)) return o;
  const s = specOf(o);
  if (!s) return o;
  const resolveSlot = (colId, curBoard, curEdge, style) => {
    if (!colId || !curBoard) return [null, null];
    const cm = C.colorMeta?.[resolveColor(colId)];
    if (!cm) return [null, null];
    const nb = resolveBoardForColor(cm, curBoard, style);
    if (nb) return [nb, edgeForBoardColor(nb, cm, curEdge)];
    const bMeta = C.boardMeta?.[curBoard];
    const cSurf = String(cm.surface || '').trim().toLowerCase();
    const surfOk = !COATED_SURFACES.has(cSurf) || (bMeta?.surface || '') === cSurf;
    const milledPaint = !!(style && C.milled?.includes(style) && bMeta?.surface === 'son');
    if (cm.edge && !isGlassBoard(curBoard) && !milledPaint && (cm.board === curBoard || (!cm.board && surfOk)) && C.edges?.some(e => e[0] === cm.edge)) {
      return [null, cm.edge];
    }
    return [null, null];
  };
  const [nextFront, nextFrontEdge] = resolveSlot(o.color, s.front, s.front_edge, s.style || '');
  const [nextCarcass, nextEdge] = resolveSlot(o.color2, s.carcass, s.edge, '');
  const chF = (nextFront && nextFront !== s.front) || (nextFrontEdge && nextFrontEdge !== s.front_edge);
  const chC = (nextCarcass && nextCarcass !== s.carcass) || (nextEdge && nextEdge !== s.edge);
  if (chF || chC) {
    const q = (o.spec ||= copy(s));
    if (nextFront) q.front = nextFront;
    if (nextFrontEdge) q.front_edge = nextFrontEdge;
    if (nextCarcass) q.carcass = nextCarcass;
    if (nextEdge) q.edge = nextEdge;
  }
  return o;
}
const TWO_TONE_WALL = new Set(['tv-da', 'dau-giuong', 'giat-cap', 'ngan-cnc', 'be-tong', 'vach-tho']);
function defColors(p) {
  if (!p) return [defWood(), defWhite()];
  const id = p.id || '', s = p.spec || {};
  if (s.shape === 'vach') {
    const map = {
      'tv-da': ['ac-440rl', 'mp-mel-0136'],
      'lam-inox': ['ac-440rl', 'ac-101sh'],
      'ron-am': ['ac-388ev', 'ac-mel-ms-230-sc05'],
      'dau-giuong': ['ac-440rl', 'mp-mel-pf425-stp3-egger'],
      'phao-chi': ['ac-mel-ms-245-ap', 'ac-101sh'],
      'bo-cong': ['mp-mel-mh202', 'ac-mel-ms-245-ap'],
      'kinh-nhom': ['ac-440rl', 'ac-mel-ms-230-sc05'],
      'giat-cap': ['ac-440rl', 'ac-mel-ms-245-ap'],
      'ngan-cnc': ['ac-440rl', 'ac-mel-ms-245-ap'],
      'be-tong': ['ac-388ev', 'ac-mel-ms-lux458-mtl'],
      'cua-an': ['ac-388ev', 'ac-mel-ms-230-sc05'],
      'vach-tho': ['ac-ven-m03-vnt82', 'ac-440rl'],
    };
    return map[s.wall_style] || [defWood(), defWhite()];
  }
  if (s.shape === 'bantho') return ['ac-ven-m03-vnt82', 'ac-440rl'];
  return [/bep|lavabo/.test(id) ? 'ac-mel-ms-216-zn' : defWood(), defWhite()];
}
function renderCardThumb(t, c) {
  if (c.combo) return t.makeCombo(c.preview);
  const z = c.product ? [c.product.w, c.product.d, c.product.h] : c.item.size;
  const [c1, c2] = c.product ? defColors(c.product) : [c.item.color, defWhite()];
  return t.make(c.prims, { kind: c.product ? 'sp' : c.item.kind, w: z[0], d: z[1], h: z[2], color: c1, color2: c2, stone: c.product?.spec.top_rails, corner: c.product?.spec.shape === 'goc' });
}
function activeColorIds() {
  const ids = new Set([C.defaultColor, C.defaultWhite].filter(Boolean));
  for (const o of S.d?.objects || []) {
    if (o.color) ids.add(o.color);
    if (o.color2) ids.add(o.color2);
    const s = specOf(o);
    for (const c of s?.cabins || []) {
      for (const z of [...(c.zones || []), ...(c.up || [])]) {
        if (z.front_color) ids.add(z.front_color);
        if (z.box_color) ids.add(z.box_color);
      }
    }
    for (const pe of Object.values(s?.panel_edits || {})) if (pe?.color) ids.add(pe.color);
    for (const ep of s?.extra_panels || []) if (ep?.color) ids.add(ep.color);
  }
  for (const r of hosts(S.d || { rooms: [], walls: [] })) {
    for (const op of r.openings || []) if (op.color) ids.add(op.color);
  }
  return [...ids];
}
function cardColorIds(cards) {
  const ids = new Set([C.defaultColor, C.defaultWhite].filter(Boolean));
  for (const c of cards) {
    if (c.combo) {
      for (const pc of c.preview || []) { if (pc.color) ids.add(pc.color); if (pc.color2) ids.add(pc.color2); }
    } else if (c.product) {
      const [c1, c2] = defColors(c.product); if (c1) ids.add(c1); if (c2) ids.add(c2);
    } else if (c.item?.color) {
      ids.add(c.item.color);
    }
  }
  return [...ids];
}
async function ensureSceneTextures() {
  await S.mats?.preload?.(activeColorIds())?.catch?.(() => {});
  await S.mats?.whenReady?.()?.catch?.(() => {});
}
async function reloadCatalog(quiet = false) {
  if (reloading || dirty || saving) return;
  reloading = true; lastLibCheck = Date.now();
  try {
    let colorsData = await fetchColors(true, C.colorsUrl || '/api/colors').catch(() => null);
    if (quiet && colorsData?.rev && colorsData.rev === libraryRev) return;
    const useSlim = !!(colorsData && Array.isArray(colorsData.colors) && colorsData.colors.length);
    const D = await (await api(`/thiet-ke/${id}/du-lieu${useSlim ? '?slim=1' : ''}`)).json();
    if (quiet && D.library_rev === libraryRev) return;
    if (colorsData && D.library_rev && colorsData.rev !== D.library_rev) {
      colorsData = await fetchColors(true, D.colorsUrl || '/api/colors').catch(() => colorsData);
    }
    closeColorPop();
    applyCatalog(D, colorsData);
    if (!dirty) S.info = D.info;
    shapes.clear();
    if (v3) {
      const missing = [...C.combos, ...C.products].filter(c => !thumbs.has(cardKey(c)));
      if (missing.length) {
        await S.mats?.preload?.(cardColorIds(missing))?.catch?.(() => {});
        await S.mats?.whenReady?.()?.catch?.(() => {});
        const t = new Thumbs(S.mats);
        try { for (const c of missing) { const u = renderCardThumb(t, c); if (u) thumbs.set(cardKey(c), u); } } finally { t.free(); }
      }
    }
    toolbar(); library(); panel(); paint();
    toast('Đã cập nhật Bảng giá & danh mục vật tư mới nhất', true);
  } catch { /* bỏ qua khi offline tạm thời */ } finally { reloading = false; }
}
/** `again`: tủ cần tính lại chỗ ghép dù chưa đổi gì. */
function commit(again) {
  for (const r of hosts(S.d)) for (const o of r.openings) { o.at = Math.round(o.at); o.w = Math.round(o.w); }
  joinUp(Array.isArray(again) ? again : []);
  const now = JSON.stringify(S.d);
  if (now === base) { panel(); paint(); return; }
  undo.push(base); if (undo.length > 150) undo.shift(); redo = []; base = now; changed();
}
function changed() { refreshFocus(); craft?.refresh(); dirty = true; saved('Đang lưu…'); clearTimeout(saveT); saveT = setTimeout(save, 450); panel(); paint(); toolbar(); }
function back(from, to) { if (!from.length) return; to.push(base); base = from.pop(); S.d = JSON.parse(base); if (S.sel && !exists(S.sel)) S.sel = null; S.bay = null; changed(); }
const exists = s => (s.type === 'object' ? S.d.objects.some(o => o.id === s.id) : s.type === 'opening' ? !!S.opening(s.id)[1] : s.type === 'free' ? S.d.walls.some(w => w.id === s.id) : S.d.rooms.some(r => r.id === s.id && (s.wall === undefined || s.wall < r.pts.length)));
async function save() {
  clearTimeout(saveT);
  if (saving) { await saving; if (dirty) return save(); return; }
  if (!dirty || stuck) return;
  dirty = false;
  let needReload = false;
  saving = (async () => {
    try {
      const r = await (await api(`/thiet-ke/${id}`, asJson('PUT', { rev, design: S.d }))).json();
      rev = r.rev; S.info = r.info; craft?.refresh();
      saved('Đã lưu ' + new Date().toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' })); panel(); paint();
      if (r.library_rev && r.library_rev !== libraryRev) needReload = true;
    } catch (e) {
      dirty = true;
      if (e.status === 409) { stuck = true; saved('Chưa lưu được'); banner(e.message); }
      else if (e.status) { saved('Chưa lưu được'); toast(e.message); }
      else { saved('Mất kết nối'); toast('Mất kết nối với phần mềm. Thay đổi vẫn còn trên màn hình và sẽ được lưu lại khi có kết nối.'); saveT = setTimeout(save, 5000); }
      return;
    }
  })();
  await saving; saving = null;
  if (needReload && !dirty && !stuck) reloadCatalog();
  if (dirty && !stuck) { clearTimeout(saveT); saveT = setTimeout(save, saveT ? 1500 : 450); }
}
/** Chờ lưu xong rồi mới rời trang. */
async function flush() { for (let i = 0; i < 6 && (dirty || saving); i++) { await save(); } if (dirty) throw new Error('Bản vẽ chưa lưu được nên chưa chuyển trang.'); }
window.xongViec = async () => { document.activeElement?.blur?.(); await flush(); };
function banner(msg) { root.prepend(h('div.tk-banner', {}, msg, h('button', { onclick: () => { dirty = false; location.reload(); } }, 'Tải lại trang'))); }
addEventListener('beforeunload', e => { if (dirty || saving) e.preventDefault(); });
document.addEventListener('click', e => { const a = e.target.closest('a[href]'); if (!a || a.target || a.download || !(dirty || saving)) return; e.preventDefault(); e.stopPropagation(); flush().then(() => { location = a.href; }).catch(x => toast(x.message)); }, true);

// ------------------------------------------------------------- Phòng
function addRoom(pts, place = false, name, more) {
  const last = S.d.rooms.at(-1);
  const r = { id: newId(), name: name || `Phòng ${S.d.rooms.length + 1}`, pts: pts.map(p => p.map(Math.round)), h: last?.h || 2700, thick: last?.thick || 100, wt: [], arc: [], floor: last?.floor || 'go-soi', wall: '#f2efe9', openings: [], finish: { floor: false, skirt: false, ceiling: false, paint: false }, finish_ids: { floor: '', skirt: '', ceiling: '', paint: '' }, ceil: { drop: 0, border: 450, led: false }, ...more };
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
function setTool(t) { if (t && v3?.openMode) setOpenMode(false); if (t && S.sel) S.pick(null); plan.tool = t; plan.mark = null; S.placing = null; if (t && (view === '3d' || view === 'md')) setView('2d'); if (t && innerWidth < 900) root.classList.remove('lib'); library(); hint(); paint(); }
function hint(t = plan.tool) {
  const openOn = !S.placing && !t && !!v3?.openMode;
  const text = S.placing?.combo ? 'Bấm vào phòng để đặt cả bộ combo · Phím R xoay 90° · Shift tự do · Esc thôi.' : S.placing ? 'Bấm vào chỗ muốn đặt. Esc để thôi.' : t?.kind === 'rect' ? 'Kéo chuột chéo từ góc này sang góc kia của phòng' : t?.kind === 'draw' ? (t.pts.length ? 'Bấm góc tiếp theo, hoặc gõ chiều dài rồi bấm về hướng muốn vẽ. Bấm lại điểm đầu để khép.' : 'Bấm góc đầu tiên của phòng') : t?.end ? 'Rê chuột để uốn cong rồi bấm, hoặc gõ bán kính và Enter.' : t?.kind === 'wall' ? (t.pts.length ? 'Bấm điểm cuối tường, hoặc gõ chiều dài rồi bấm về hướng muốn vẽ.' : 'Bấm điểm đầu của tường. Tường không cần khép kín.') : openOn ? 'Chế độ mở từng cánh: bấm trực tiếp vào từng tủ hoặc cửa trong 3D để mở / đóng riêng.' : '';
  const long = (t?.kind === 'draw' || t?.kind === 'wall') && t.pts.length ? h('input.num', { placeholder: t.end ? 'Bán kính' : 'Dài mm', inputMode: 'decimal', 'aria-label': t.end ? 'Bán kính tường cong' : 'Chiều dài đoạn đang vẽ', 'data-f': 'dai', onkeydown: e => { e.stopPropagation(); if (e.key === 'Enter') { e.preventDefault(); byLength(readMm(e.target.value)); } if (e.key === 'Escape') { e.target.blur(); if (!e.target.value) setTool(null); else e.target.value = ''; } } }) : null;
  hintBar.replaceChildren(...(text ? [h('span', {}, text), long, S.placing?.combo && h('button', { type: 'button', onclick: rotatePlacing }, 'Xoay 90° (R)'), t?.kind === 'wall' && !t.end && h('div.tk-seg', { role: 'group', 'aria-label': 'Kiểu tường' }, [['Thẳng', false], ['Cong', true]].map(([n, v]) => h('button' + (!!t.curve === v ? '.on' : ''), { type: 'button', 'aria-pressed': String(!!t.curve === v), onclick: () => { t.curve = v; hint(); library(); } }, n))), t?.kind === 'wall' && t.ids.length > 0 && h('button', { onclick: () => setTool(null) }, 'Xong'), t?.kind === 'draw' && h('button', { onclick: finishDraw }, 'Khép phòng'), openOn && v3.openCount() > 0 && h('button', { type: 'button', onclick: () => { v3.setOpen(false); toolbar(); panel(); hint(); } }, `Đóng hết (${v3.openCount()})`), openOn ? h('button.primary', { type: 'button', onclick: () => setOpenMode(false) }, 'Xong') : h('button', { onclick: () => { cancelPlacing(); setTool(null); } }, 'Thôi')].filter(Boolean) : [])); hintBar.hidden = !text;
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
  if (!s) return h('div.tk-row', {}, h('button', { onclick: () => bend(r, i) }, 'Uốn cong tường này'));
  const k = arcInfo(a, b, s);
  return h('div.tk-thick', {}, h('div.tk-2', {}, mm('Bán kính', Math.round(Math.abs(k.r)), v => setRadius(r, i, v), { min: 1, max: 1000000 }), mm('Độ vồng', Math.abs(s), v => { setArc(r, i, Math.sign(s) * v); }, { min: 1, max: Math.floor(c) })),
    h('div.tk-row', {}, h('button', { onclick: () => put(-s) }, 'Đổi chiều cong'), h('button', { onclick: () => put(0) }, 'Nắn thẳng')), h('p.mute', {}, `Dài theo cung ${fmt(k.len)} mm. Kéo chấm giữa cung để chỉnh.`));
}
function bend(r, i) {
  const w = walls(r)[i], out = r.a ? 1 : -Math.sign(w.n[0] * -w.u[1] + w.n[1] * w.u[0]);
  if (!setArc(r, i, out * Math.round(w.len * 0.02) * 10)) { toast('Hãy dời hoặc xoá cửa trên tường này trước khi uốn cong'); return; } commit();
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
const rotate = (o, a) => { o.rot = (o.rot + a + 360) % 360; const r = roomFor(S.d, o); if (r) for (const w of walls(r)) { if (w.arc) continue; const m = Math.min(...corners(o).map(p => (p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1])); if (m < 0 && m > -3000) { o.x -= w.n[0] * m; o.y -= w.n[1] * m; } } commit(); };
function duplicate(o) { const c = copy(o); c.id = newId(); c.group = ''; const a = o.rot * Math.PI / 180, [, r] = gaps(S.d, o), k = r === null || r >= o.w ? o.w : -o.w; c.x += Math.cos(a) * k; c.y += Math.sin(a) * k; S.d.objects.push(c); S.sel = { type: 'object', id: c.id }; commit(); }
function duplicateRoom(r) {
  const c = copy(r), b = bounds(poly(r)), all = bounds(S.d.rooms.flatMap(poly)), dx = all[2] + Math.max(r.thick, ...(r.wt || [])) - b[0]; c.id = newId(); c.name = r.name + ' (2)'; c.openings.forEach(o => { o.id = newId(); }); c.pts = r.pts.map(p => [p[0] + dx, p[1]]);
  const g = cargo(S.d, r), doors = q => { q.openings.forEach(o => { o.id = newId(); }); return q; };
  for (const o of g.objects) S.d.objects.push({ ...copy(o), id: newId(), x: o.x + dx });
  for (const q of g.rooms) S.d.rooms.push(doors({ ...copy(q), id: newId(), pts: q.pts.map(p => [p[0] + dx, p[1]]) }));
  for (const w of g.walls) S.d.walls.push(doors({ ...copy(w), id: newId(), a: [w.a[0] + dx, w.a[1]], b: [w.b[0] + dx, w.b[1]] }));
  S.d.rooms.push(c); S.sel = { type: 'room', id: c.id }; commit(); fit();
}
async function remove(s = S.sel) {
  if (!s) return;
  if (s.type === 'object') S.d.objects = S.d.objects.filter(o => o.id !== s.id);
  else if (s.type === 'opening') { const [r, o] = S.opening(s.id); r.openings = r.openings.filter(q => q !== o); }
  else if (s.type === 'free') S.d.walls = S.d.walls.filter(w => w.id !== s.id);
  else if (s.type === 'room') { const r = S.d.rooms.find(q => q.id === s.id), inside = S.d.objects.filter(o => roomFor(S.d, o) === r); if (inside.length && !await hoi(`Xoá “${r.name}” cùng ${inside.length} đồ vật bên trong?`, { ok: 'Xoá' })) return; S.d.objects = S.d.objects.filter(o => !inside.includes(o)); S.d.rooms = S.d.rooms.filter(q => q !== r); }
  else return;
  S.sel = null; S.moveGroup = false; commit(); toast('Đã xoá. Bấm Hoàn tác nếu xoá nhầm.', true);
}

// ------------------------------------------------------------- Nhóm combo & Phong cách nhanh
const isGlassBoard = bid => { const m = C.boardMeta?.[bid]; return m ? !!m.glass : /kính/i.test(C.board?.get(bid) || ''); };
const styleable = o => isProduct(o) && byParts(o) && ['thung', 'goc', 'tamphang', 'vach'].includes(specOf(o)?.shape);
function applyStyleToObject(q, preset) {
  if (!preset || !styleable(q)) return false;
  const s = specOf(q), pid = q.product?.id || '';
  const syncWallSlot = (colId, bk, ek, st = '') => {
    const cur = specOf(q)[bk];
    if (!cur || isGlassBoard(cur) || !COATED_SURFACES.has(C.boardMeta?.[cur]?.surface || '')) return;
    const cm = C.colorMeta?.[resolveColor(colId)];
    const nb = resolveBoardForColor(cm, cur, st);
    if (nb) {
      const qs = (q.spec ||= copy(specOf(q)));
      qs[bk] = nb;
      qs[ek] = edgeForBoardColor(nb, cm, qs[ek]);
    }
  };
  if (s.shape === 'tamphang') {
    if (isGlassBoard(s.front)) return false;
    q.color = preset.color;
    syncWallSlot(q.color, 'front', 'front_edge', s.style || '');
    return true;
  }
  if (s.shape === 'vach') {
    if (s.wall_style === 'vach-tho') return false;
    q.color = preset.color;
    if (preset.id === 'tancodien' && s.wall_style === 'phao-chi') q.color = preset.upperColor;
    syncWallSlot(q.color, 'front', 'front_edge', s.style || '');
    if (['giat-cap', 'ngan-cnc'].includes(s.wall_style)) {
      q.color2 = preset.color2;
      syncWallSlot(q.color2, 'carcass', 'edge', '');
    }
    return true;
  }
  const qs = (q.spec ||= copy(s));
  const isUpper = q.z >= 1000, isTall = q.h >= 1800 && q.z < 500, isAccent = /dao-|ke-tv-lam|lavabo-lam/.test(pid);
  if (preset.carcassBoard && C.board.has(preset.carcassBoard)) qs.carcass = preset.carcassBoard;
  if (preset.carcassEdge && C.edges.some(e => e[0] === preset.carcassEdge)) qs.edge = preset.carcassEdge;
  q.color2 = preset.color2;
  if (!qs.front) {
    q.color = isUpper ? preset.upperColor : preset.color;
    return true;
  }
  const keepGlass = pid === 'tu-kinh' && isGlassBoard(qs.front);
  const useGlass = preset.id === 'luxury' && (isUpper || isTall || /kinh/.test(pid));
  let nextFront = isUpper ? preset.upperFrontBoard : preset.frontBoard;
  let nextEdge = isUpper ? preset.upperFrontEdge : preset.frontEdge;
  if (preset.id === 'luxury' && !useGlass) { nextFront = preset.carcassBoard; nextEdge = preset.carcassEdge; }
  const targetStyle = isAccent ? preset.accentStyle : preset.style;
  const candFront = nextFront || qs.front;
  if (!keepGlass && candFront && !isGlassBoard(candFront) && C.milled?.includes(targetStyle) && C.boardMeta?.[candFront]?.coated) {
    const paintId = (C.bindings?.paint_board && C.board.has(C.bindings.paint_board)) ? C.bindings.paint_board
      : C.board.has('son18') ? 'son18'
      : (C.boards || []).find(([id]) => { const m = C.boardMeta?.[id]; return m && !m.by_area && m.surface === 'son'; })?.[0];
    if (paintId) {
      nextFront = paintId;
      nextEdge = C.boardMeta?.[paintId]?.default_edge || nextEdge;
    }
  }
  if (!keepGlass) {
    if (nextFront && C.board.has(nextFront)) qs.front = nextFront;
    if (nextEdge && C.edges.some(e => e[0] === nextEdge)) qs.front_edge = nextEdge;
  }
  q.color = isUpper ? preset.upperColor : preset.color;
  const glassNow = isGlassBoard(qs.front);
  qs.style = glassNow ? 'phang' : targetStyle;
  qs.pull = isUpper ? preset.upperPull : isTall ? preset.tallPull : preset.pull;
  if (qs.cabins?.length) {
    for (const c of qs.cabins) for (const z of [...(c.zones || []), ...(c.up || [])]) {
      delete z.style; delete z.pull;
      if (qs.style === 'may' && z.kind === 'keo') z.style = 'khung';
      if (!keepGlass && z.front) z.front = '';
      if (z.leaves) z.leaves = z.leaves.map(l => { const nl = { ...l }; delete nl.style; delete nl.pull; return nl; });
      if (z.kind === 'canh' || z.kind === 'ho' || z.kind === 'nang') {
        if (preset.led && (glassNow || isTall || isUpper)) z.led = true;
        else if (!preset.led && !/kinh/.test(pid)) z.led = false;
      }
    }
  }
  if (qs.leaves) qs.leaves = qs.leaves.map(l => { const nl = { ...l }; delete nl.style; delete nl.pull; return nl; });
  return true;
}
function applyStylePreset(targets, preset, quiet = false) {
  if (!preset) return 0;
  let n = 0;
  for (const q of targets) if (applyStyleToObject(q, preset)) n++;
  if (!n) return 0;
  lastColor.color = preset.color; lastColor.color2 = preset.color2;
  if (!quiet) { commit(); toast(`Đã áp phong cách “${preset.name}” cho ${n} tủ`, true); }
  return n;
}
function rotateGroup(o, deg) {
  const peers = S.groupPeers(o); if (peers.length < 2) { rotate(o, deg); return; }
  const b = bounds(peers.flatMap(q => corners(q))), cx = (b[0] + b[2]) / 2, cy = (b[1] + b[3]) / 2;
  const a = deg * Math.PI / 180, cs = Math.cos(a), sn = Math.sin(a);
  for (const q of peers) {
    const dx = q.x - cx, dy = q.y - cy;
    q.x = Math.round((cx + dx * cs - dy * sn) * 100) / 100;
    q.y = Math.round((cy + dx * sn + dy * cs) * 100) / 100;
    q.rot = (q.rot + deg + 360) % 360;
  }
  const r = roomFor(S.d, o);
  if (r) for (const w of walls(r)) {
    if (w.arc) continue;
    const m = Math.min(...peers.flatMap(q => corners(q)).map(p => (p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1]));
    if (m < 0 && m > -3000) for (const q of peers) { q.x = Math.round((q.x - w.n[0] * m) * 100) / 100; q.y = Math.round((q.y - w.n[1] * m) * 100) / 100; }
  }
  commit(peers.filter(isProduct).map(q => q.id));
}
function duplicateGroup(o) {
  const peers = S.groupPeers(o); if (peers.length < 2) { duplicate(o); return; }
  const gid = 'cb-' + (S.d.next_id + 1), clones = peers.map(q => ({ ...copy(q), id: newId(), group: gid, x: q.x + 250, y: q.y + 250 }));
  S.d.objects.push(...clones);
  const first = clones.find(isProduct) || clones[0];
  S.sel = { type: 'object', id: first.id }; commit(clones.filter(isProduct).map(q => q.id));
  toast(`Đã nhân bản bộ combo (${clones.length} món)`, true);
}
function detachFromGroup(o) {
  if (!o?.group) return;
  o.group = ''; S.moveGroup = false; commit();
  toast('Đã tách tủ khỏi nhóm combo để chỉnh độc lập', true);
}
async function removeGroup(o) {
  const peers = S.groupPeers(o); if (peers.length < 2) { remove(); return; }
  if (!await hoi(`Xoá cả bộ combo gồm ${peers.length} món?`, { ok: 'Xoá cả bộ' })) return;
  const ids = new Set(peers.map(q => q.id));
  S.d.objects = S.d.objects.filter(q => !ids.has(q.id));
  S.sel = null; S.moveGroup = false; commit();
  toast(`Đã xoá bộ combo (${peers.length} món). Bấm Hoàn tác nếu xoá nhầm.`, true);
}
async function keepAsCombo(list, defaultName) {
  const wood = list.filter(isProduct);
  if (!wood.length) { toast('Cần ít nhất 1 tủ đồ gỗ để lưu thành Combo xưởng'); return; }
  const name = (await hoi('Tên bộ combo lưu cho xưởng (dùng lại ở mọi công trình):', { ok: 'Lưu combo', value: defaultName || `${nameOf(wood[0])} (bộ)` }))?.trim();
  if (!name) return;
  const payload = {
    id: '', group: 'Combo của xưởng', name, desc: `${wood.length} tủ gỗ · ${list.length} thành phần`, style: '', custom: true,
    pieces: list.map(q => ({
      kind: q.kind, product: isProduct(q) ? q.product.id : '', name: q.name || '',
      dx: q.x, dy: q.y, z: q.z, rot: q.rot, w: q.w, d: q.d, h: q.h,
      color: q.color || defWood(), color2: q.color2 || '', spec: q.spec ? copy(q.spec) : null, stone: !!q.stone,
    })),
  };
  try {
    const c = await (await api('/thiet-ke/combo', asJson('POST', payload))).json();
    const i = C.combos.findIndex(x => x.combo.id === c.combo.id);
    if (i < 0) C.combos.push(c); else C.combos[i] = c;
    C.combo.set(c.combo.id, c);
    if (v3) {
      await S.mats?.preload?.(cardColorIds([c]))?.catch?.(() => {});
      await S.mats?.whenReady?.()?.catch?.(() => {});
      const t = new Thumbs(S.mats);
      try { const u = renderCardThumb(t, c); if (u) thumbs.set(cardKey(c), u); } finally { t.free(); }
    }
    library(); toast(`Đã lưu bộ “${name}” vào tab Combo bộ tủ`, true);
  } catch (e) { toast(e.message); }
}
async function deleteCustomCombo(c) {
  if (!await hoi(`Xoá bộ combo “${c.combo.name}” khỏi thư viện xưởng?`, { ok: 'Xoá' })) return;
  try {
    await api('/thiet-ke/combo/xoa', asJson('POST', { id: c.combo.id }));
    C.combos = C.combos.filter(x => x.combo.id !== c.combo.id);
    C.combo.delete(c.combo.id);
    thumbs.delete(cardKey(c));
    library(); toast(`Đã xoá bộ combo “${c.combo.name}”`, true);
  } catch (e) { toast(e.message); }
}

// ------------------------------------------------------------- Đặt đồ từ thư viện
let comboPreStyle = '';
function makeObject(card) {
  if (card.product) {
    const p = card.product, sp = p.spec || {};
    const customDef = sp.shape === 'vach' || sp.shape === 'bantho';
    const [c1, c2] = customDef ? defColors(p) : [lastColor.color, lastColor.color2];
    const o = { id: 0, kind: 'sp', name: '', group: '', x: 0, y: 0, z: p.elev, rot: 0, w: p.w, d: p.d, h: p.h, color: c1, color2: c2, product: copy(p), spec: null, stone: p.cost_mode === 'boctach' && p.spec.top_rails, stone_id: '', skip: false };
    return syncSpecForColors(o);
  }
  const e = card.item; return { id: 0, kind: e.kind, name: '', group: '', x: 0, y: 0, z: e.z, rot: 0, w: e.size[0], d: e.size[1], h: e.size[2], color: e.color, color2: '', product: null, spec: null, stone: false, stone_id: '', skip: false };
}
function makeComboObjects(card) {
  const pre = comboPreStyle ? C.stylePreset.get(comboPreStyle) : null;
  const items = [];
  for (const pc of card.combo.pieces) {
    let o = null;
    if (pc.kind === 'sp') {
      const pCard = C.product.get(pc.product); if (!pCard) continue;
      o = makeObject(pCard);
      Object.assign(o, { id: newId(), name: pc.name || '', w: pc.w, d: pc.d, h: pc.h, z: pc.z, color: pc.color || lastColor.color, color2: pc.color2 || lastColor.color2, stone: !!pc.stone, spec: pc.spec ? copy(pc.spec) : null });
      if (!pc.spec) syncSpecForColors(o);
      if (pre) applyStyleToObject(o, pre);
    } else {
      const dCard = C.decor.get(pc.kind); if (!dCard) continue;
      o = makeObject(dCard);
      Object.assign(o, { id: newId(), name: pc.name || '', w: pc.w, d: pc.d, h: pc.h, z: pc.z, color: pc.color || dCard.item.color });
    }
    shape(o);
    items.push({ o, dx: pc.dx, dy: pc.dy, rot0: pc.rot || 0 });
  }
  const bw = Math.max(200, card.size?.[0] || 1200), bd = Math.max(200, card.size?.[1] || 600);
  return { items, bw, bd, ids: new Set(items.map(it => it.o.id)) };
}
function placeComboAt(P, px, py, free) {
  P.lastPos = [px, py, free];
  const fakeD = { ...S.d, objects: S.d.objects.filter(q => !P.ids.has(q.id)) };
  const box = { id: -999, kind: 'combo', w: P.bw, d: P.bd, h: 2000, z: 0, x: px, y: py, rot: P.rot };
  const sn = snap(fakeD, box, px, py, { tol: snapTol(), free, wall: !P.manualRot });
  const rot = P.manualRot ? P.rot : sn.rot;
  P.rot = rot;
  let sx = sn.x, sy = sn.y;
  if (!free) {
    const rc = roomAt(fakeD, px, py);
    if (rc) {
      const placed = { id: -999, kind: 'combo', w: P.bw, d: P.bd, h: 2000, z: 0, x: sx, y: sy, rot };
      for (const w of walls(rc)) {
        if (w.arc) continue;
        const m = Math.min(...corners(placed).map(pt => (pt[0] - w.a[0]) * w.n[0] + (pt[1] - w.a[1]) * w.n[1]));
        if (m < 0 && m > -Math.max(P.bw, P.bd)) { sx -= w.n[0] * m; sy -= w.n[1] * m; placed.x = sx; placed.y = sy; }
      }
    }
  }
  const a = rot * Math.PI / 180, cs = Math.cos(a), snA = Math.sin(a);
  for (const it of P.combo) {
    it.o.x = Math.round((sx + it.dx * cs - it.dy * snA) * 100) / 100;
    it.o.y = Math.round((sy + it.dx * snA + it.dy * cs) * 100) / 100;
    it.o.rot = (it.rot0 + rot + 360) % 360;
  }
  if (!P.on) { S.d.objects.push(...P.combo.map(it => it.o)); P.on = true; }
}
function rotatePlacing() {
  const P = S.placing; if (!P?.combo) return;
  P.manualRot = true; P.rot = (P.rot + 90) % 360;
  if (P.lastPos) placeComboAt(P, P.lastPos[0], P.lastPos[1], P.lastPos[2]);
  paint();
}
const lastColor = { color: 'ac-388ev', color2: 'ac-101sh' };
const round2 = v => Math.round(v * 100) / 100;
const sameFacing = (a, b) => { const dr = ((a.rot - b.rot) % 360 + 360) % 360; return Math.min(dr, 360 - dr) < 15; };
const COUNTER_FIT = new Set(['bep-tu', 'chau', 'chau-don', 'lavabo', 'lavabo-tron', 'lavabo-am', 'lavabo-doi']);

/** Tìm khoang tủ thích hợp nhất gần thiết bị (khoang trống `void`, ô thiết bị `tb`, hoặc khoang có thể khoét trống). */
function findCabinetMatch(o, { allowCarve = false } = {}) {
  const dec = C.decor.get(o.kind)?.item;
  if (!dec || (dec.mount !== 'khoang' && dec.mount !== 'lo')) return null;
  let best = null;
  const pick = (cand, score) => { if (!best || score < best.score) best = { ...cand, score }; };
  for (const q of S.d.objects) {
    if (q === o || q.id === o.id || !boxed(q)) continue;
    const [lx, lz] = toLocal(q, o.x, o.y);
    if (Math.abs(lx) > q.w / 2 + 140 || Math.abs(lz) > depth(q) / 2 + 280) continue;
    const L = layOf(q);
    const lay = L?.lay, s = specOf(q);
    if (!lay?.bays?.length || !s) continue;
    if (dec.mount === 'khoang') {
      const clearH = s.plinth + (lay.tiers[0] || 0);
      lay.bays.forEach((b, i) => {
        const bayCx = b.x + b.w / 2 - q.w / 2;
        const dx = Math.abs(lx - bayCx);
        if (dx > Math.max(b.w / 2 + 120, 280)) return;
        if (b.cabin.void && o.h <= clearH + 60 && o.w <= b.w + 90) {
          pick({ kind: 'void', q, s, lay, i, b, bayCx, clearH }, dx + Math.abs(lz) * 0.25);
        } else if (allowCarve && !b.cabin.void && !(s.sliding > 0) && q.z <= 120 && clearH >= o.h - 40) {
          pick({ kind: 'carve', q, s, lay, i, b, bayCx, clearH }, 10000 + dx + Math.abs(lz) * 0.25);
        }
      });
    } else if (dec.mount === 'lo') {
      lay.bays.forEach((b, i) => {
        const bayCx = b.x + b.w / 2 - q.w / 2;
        const dx = Math.abs(lx - bayCx);
        if (dx > Math.max(b.w / 2 + 140, 300)) return;
        b.tiers.forEach((slots, ti) => {
          slots.forEach((slot, zi) => {
            if (slot.zone.kind !== 'tb') return;
            const score = dx + Math.abs(slot.h - o.h) * 0.45 + Math.abs(lz) * 0.2;
            pick({ kind: 'device', q, s, lay, i, ti, zi, b, slot, bayCx }, score);
          });
        });
      });
    }
  }
  return best;
}

/** Đưa thiết bị vào đúng vị trí trong khoang tủ / ô thiết bị đã tìm được. */
function seatInMatch(o, m, { resize = false } = {}) {
  const q = m.q, s = m.s, t = m.lay.t || C.thick[s.carcass] || 17;
  if (m.kind === 'void') {
    if (resize) {
      o.w = clamp(m.b.w - 16, 200, Math.max(200, m.b.w - 6));
      if (o.h > m.clearH) o.h = Math.max(200, m.clearH - 10);
    }
    const maxLz = depth(q) / 2 - depth(o) / 2;
    const minLz = -depth(q) / 2 + depth(o) / 2;
    const lz = minLz <= maxLz ? clamp(maxLz - 10, minLz, maxLz) : maxLz;
    const [nx, ny] = toPlan(q, m.bayCx, lz);
    o.x = round2(nx); o.y = round2(ny); o.rot = q.rot; o.z = q.z;
    return true;
  }
  if (m.kind === 'device') {
    if (resize) {
      o.w = clamp(m.b.w - 2 * t, 280, Math.max(280, m.b.w - 6));
      o.h = clamp(m.slot.h - 2 * t, 240, Math.max(240, m.slot.h - 6));
    }
    const lz = depth(q) / 2 - depth(o) / 2;
    const [nx, ny] = toPlan(q, m.bayCx, lz);
    o.x = round2(nx); o.y = round2(ny); o.rot = q.rot;
    o.z = Math.max(0, Math.round(q.z + s.plinth + m.slot.y + Math.max(0, (m.slot.h - o.h) / 2)));
    return true;
  }
  return false;
}

/** Khoét khoang tủ đang chọn thành khoang trống (`void`) để đặt máy rửa bát / máy giặt / tủ lạnh, rồi khớp thiết bị vào. */
function carveBayFor(o, m) {
  const q = m.q, c = own(q);
  if (!c || !c[m.i]) return false;
  c[m.i].void = true;
  if (m.b.w < o.w + 16 && c.length > 1) {
    const need = o.w + 20, total = m.lay.bays.reduce((a, x) => a + x.w, 0);
    if (need <= total - (c.length - 1) * MIN_CABIN) {
      c[m.i].w = need;
      if (c.every(x => x.w)) {
        const other = c.findIndex((_, idx) => idx !== m.i);
        if (other >= 0) c[other].w = 0;
      }
    }
  }
  const fresh = layOf(q)?.lay;
  const bay = fresh?.bays?.[m.i] || m.b;
  const bayCx = bay.x + bay.w / 2 - q.w / 2;
  const clearH = specOf(q).plinth + (fresh?.tiers?.[0] || m.lay.tiers[0] || 0);
  seatInMatch(o, { ...m, kind: 'void', b: bay, bayCx, clearH }, { resize: o.w > bay.w - 6 });
  commit([q.id, o.id]);
  toast(`Đã tạo khoang trống trong ${nameOf(q)} và khớp ${nameOf(o)} vào gọn gàng.`, true);
  return true;
}

/** Tìm bề mặt tủ / bàn phía dưới để đặt thiết bị lên trên (`bep-tu`, `chau`, `lavabo*`, `may-tinh`…). */
function findSurfaceUnder(o) {
  const list = S.d.objects.filter(q => {
    if (q === o || q.id === o.id || q.kind === 'tham' || POINTS.has(q.kind)) return false;
    const dm = C.decor.get(q.kind)?.item?.mount;
    if (dm && ['mat', 'tuong', 'guong-lavabo', 'tren-bep', 'tran'].includes(dm)) return false;
    if (q.z >= 520 || q.h < 300 || q.h > 1100) return false;
    const [lx, lz] = toLocal(q, o.x, o.y);
    return Math.abs(lx) <= q.w / 2 + 50 && Math.abs(lz) <= depth(q) / 2 + 120;
  });
  return list.sort((a, b) => top(b) - top(a))[0] || null;
}

/** Đặt thích ứng vào tủ, mặt bàn, khoang trống, ô thiết bị, tường và trần (giữ Shift để đặt tự do). */
function adaptPlacement(o, { free = false } = {}) {
  if (free || isProduct(o)) return;
  const dec = C.decor.get(o.kind)?.item;
  if (!dec) return;
  const mount = dec.mount || 'san';

  if (mount === 'tran') {
    const r = roomFor(S.d, o);
    if (r) o.z = Math.max(0, Math.round(ceilingOver(r, o) - o.h));
    return;
  }

  if (mount === 'khoang') {
    // Máy sấy kéo lại gần máy giặt -> tự xếp chồng gọn gàng lên trên máy giặt.
    if (o.kind === 'may-say') {
      const washer = S.d.objects.find(q => q !== o && q.id !== o.id && q.kind === 'may-giat' && q.z < 200 && Math.hypot(o.x - q.x, o.y - q.y) < 320);
      if (washer) {
        o.x = washer.x; o.y = washer.y; o.rot = washer.rot; o.z = washer.z + washer.h;
        return;
      }
    }
    const m = findCabinetMatch(o, { allowCarve: false });
    if (m) { seatInMatch(o, m); return; }
    o.z = dec.z;
    return;
  }

  if (mount === 'lo') {
    const m = findCabinetMatch(o, { allowCarve: false });
    if (m) { seatInMatch(o, m); return; }
    const under = findSurfaceUnder(o);
    if (under) {
      const [lx, lz] = toLocal(under, o.x, o.y);
      const maxLz = Math.max(0, depth(under) / 2 - depth(o) / 2);
      const [nx, ny] = toPlan(under, clamp(lx, -under.w / 2 + o.w / 2, under.w / 2 - o.w / 2), clamp(lz, -maxLz, maxLz));
      o.x = round2(nx); o.y = round2(ny); o.rot = under.rot; o.z = top(under);
      return;
    }
    o.z = dec.z;
    return;
  }

  if (mount === 'mat') {
    const under = findSurfaceUnder(o);
    if (!under) { o.z = dec.z; return; }
    let [lx, lz] = toLocal(under, o.x, o.y);
    const maxLx = Math.max(0, under.w / 2 - o.w / 2);
    lx = maxLx > 0 ? clamp(lx, -maxLx, maxLx) : 0;
    if (COUNTER_FIT.has(o.kind)) {
      // Căn giữa theo tâm tủ hoặc tâm khoang gần nhất trên mặt đá.
      const cands = [0];
      const lay = boxed(under) ? layOf(under)?.lay : null;
      if (lay?.bays?.length) for (const b of lay.bays) cands.push(b.x + b.w / 2 - under.w / 2);
      let nearC = null, bestD = 110;
      for (const c of cands) { const d = Math.abs(lx - c); if (d < bestD && Math.abs(c) <= maxLx + 20) { bestD = d; nearC = c; } }
      if (nearC !== null) lx = clamp(nearC, -maxLx, maxLx);
      const targetLz = under.stone ? Math.min(10, Math.max(0, depth(under) / 2 - depth(o) / 2)) : 0;
      lz = targetLz;
    } else {
      const limZ = Math.max(0, depth(under) / 2 - depth(o) / 2);
      lz = clamp(lz, -limZ, limZ);
    }
    const [nx, ny] = toPlan(under, lx, lz);
    o.x = round2(nx); o.y = round2(ny); o.rot = under.rot; o.z = top(under);
    return;
  }

  if (mount === 'guong-lavabo') {
    // Gương LED phòng tắm: tự căn giữa ngang theo tủ lavabo hoặc chậu lavabo bên dưới và giữ cao độ thoáng trên vòi.
    let best = null;
    for (const q of S.d.objects) {
      if (q === o || q.id === o.id || !sameFacing(q, o)) continue;
      const isVanity = (isProduct(q) && (q.product?.id || '').startsWith('tu-lavabo')) || q.kind.startsWith('lavabo');
      if (!isVanity) continue;
      const [lx, lz] = toLocal(q, o.x, o.y);
      if (Math.abs(lx) < 260 && Math.abs(lz) < depth(q) / 2 + 260) {
        const sc = Math.abs(lx) + (isProduct(q) ? 0 : 40);
        if (!best || sc < best.sc) best = { q, sc };
      }
    }
    if (best) {
      const q = best.q;
      const [, lz] = toLocal(q, o.x, o.y);
      const [nx, ny] = toPlan(q, 0, lz);
      o.x = round2(nx); o.y = round2(ny); o.rot = q.rot;
      const minZ = isProduct(q) ? top(q) + 400 : Math.max(dec.z, top(q) + 100);
      o.z = Math.max(dec.z, Math.round(minZ / 10) * 10);
    }
    return;
  }

  if (mount === 'tren-bep') {
    // Hút mùi áp tường / âm tủ: căn thẳng tâm bếp từ bên dưới và khớp cao độ tủ bếp trên.
    const hob = S.d.objects.find(q => q !== o && q.id !== o.id && q.kind === 'bep-tu' && sameFacing(q, o) && Math.abs(toLocal(q, o.x, o.y)[0]) < 260 && Math.abs(toLocal(q, o.x, o.y)[1]) < 450);
    if (hob) {
      const [, lz] = toLocal(hob, o.x, o.y);
      const [nx, ny] = toPlan(hob, 0, lz);
      o.x = round2(nx); o.y = round2(ny); o.rot = hob.rot;
    }
    const upper = S.d.objects.find(q => q !== o && q.id !== o.id && isProduct(q) && q.z >= 1200 && q.z <= 1750 && sameFacing(q, o) && Math.abs(toLocal(q, o.x, o.y)[0]) <= q.w / 2 + 40 && Math.abs(toLocal(q, o.x, o.y)[1]) <= depth(q) / 2 + 220);
    if (upper) {
      if (o.kind === 'hut-mui-am') {
        const [lx] = toLocal(upper, o.x, o.y);
        const [nx, ny] = toPlan(upper, lx, -depth(upper) / 2 + depth(o) / 2);
        o.x = round2(nx); o.y = round2(ny); o.rot = upper.rot; o.z = upper.z;
      } else {
        o.z = Math.max(hob ? top(hob) + 650 : dec.z, upper.z);
      }
    } else if (hob) {
      o.z = Math.max(dec.z, top(hob) + 650);
    }
    return;
  }

  if (o.kind === 'tv') {
    const under = findSurfaceUnder(o);
    if (under && top(under) >= 600) o.z = top(under);
    else if (under) {
      // Kệ tivi thấp: căn giữa tivi treo tường phía trên kệ.
      const [, lz] = toLocal(under, o.x, o.y);
      if (sameFacing(under, o) && Math.abs(toLocal(under, o.x, o.y)[0]) < 220) {
        const [nx, ny] = toPlan(under, 0, lz);
        o.x = round2(nx); o.y = round2(ny);
      }
    }
  }
}

function placeAt(e) {
  const P = S.placing, over = document.elementFromPoint(e.clientX, e.clientY); let p = null;
  if (over === plan.el) p = plan.at(e); else if (v3 && over === v3.el) p = v3.floor(e);
  if (!p) { if (P.on) unplace(); paint(); return; }
  if (P.door) {
    let best = null;
    for (const r of hosts(S.d)) for (const w of walls(r)) { if (w.arc) continue; const s = (p[0] - w.a[0]) * w.u[0] + (p[1] - w.a[1]) * w.u[1], k = Math.abs((p[0] - w.a[0]) * w.n[0] + (p[1] - w.a[1]) * w.n[1]); if (s > 0 && s < w.len && k < 900 && (!best || k < best.k) && w.len >= 300) best = { r, w, s, k }; }
    unplace(); if (best) { const o = P.door; o.w = Math.min(P.width, Math.round(best.w.len)); o.wall = best.w.i; o.h = Math.min(o.h, best.r.h - o.sill); let at = Math.round((best.s - o.w / 2) / 10) * 10; const [, , mid] = wallMidFor(best.r, best.w, best.s, o.w); if (Math.abs(at - mid) < 80) at = mid; o.at = Math.round(clamp(at, 0, best.w.len - o.w)); best.r.openings.push(o); P.on = true; }
  } else if (P.combo) {
    placeComboAt(P, p[0], p[1], !!e.shiftKey);
  } else {
    const o = P.o;
    const sn = snap(S.d, o, p[0], p[1], { tol: snapTol(), free: !!e.shiftKey, wall: P.wall });
    Object.assign(o, pos(sn));
    adaptPlacement(o, { free: !!e.shiftKey, wall: sn.wall || null });
    if (!P.on) { S.d.objects.push(o); P.on = true; }
  }
  paint();
}
function unplace() {
  const P = S.placing; if (!P) return;
  if (P.combo) S.d.objects = S.d.objects.filter(o => !P.ids.has(o.id));
  else S.d.objects = S.d.objects.filter(o => o !== P.o);
  if (P.door) for (const r of hosts(S.d)) r.openings = r.openings.filter(o => o !== P.door);
  P.on = false;
}
function cancelPlacing() { if (!S.placing) return; unplace(); S.placing = null; hint(); drawPill(); library(); paint(); }
function drop() {
  const P = S.placing; S.placing = null; hint();
  if (P.on) {
    if (P.combo) {
      const gid = P.combo.length > 1 ? 'cb-' + P.combo[0].o.id : '';
      for (const it of P.combo) it.o.group = gid;
      const first = P.combo.find(it => isProduct(it.o))?.o || P.combo[0].o;
      S.sel = { type: 'object', id: first.id };
      commit(P.combo.filter(it => isProduct(it.o)).map(it => it.o.id));
      toast(`Đã đặt bộ “${P.card.combo.name}” (${P.combo.length} món). Bấm từng tủ để tuỳ chỉnh riêng hoặc chỉnh cả bộ.`, true);
    } else {
      S.sel = P.door ? { type: 'opening', id: P.door.id } : { type: 'object', id: P.o.id };
      commit();
    }
  }
  library();
}
function startPlacing(card) {
  if (!hosts(S.d).length) { toast('Hãy dựng phòng hoặc vẽ tường trước, rồi đặt đồ vào.'); return false; }
  if (v3?.openMode) setOpenMode(false);
  plan.tool = null; S.sel = null; S.moveGroup = false; if (view === 'md') setView(small() ? '2d' : 'both');
  if (card.door) { const k = DOORS[card.door]; S.placing = { card, width: k.w, door: { id: newId(), kind: card.door, wall: 0, at: 0, w: k.w, h: k.h, sill: k.sill, flip: false, out: false, leaves: 0, color: '' } }; }
  else if (card.combo) {
    const made = makeComboObjects(card);
    if (!made.items.length) { toast('Bộ combo này không còn mẫu tủ phù hợp trong Bảng giá.'); return false; }
    S.placing = { card, combo: made.items, bw: made.bw, bd: made.bd, ids: made.ids, rot: 0, manualRot: false, on: false, lastPos: null };
  } else { const o = makeObject(card); o.id = newId(); S.placing = { card, o, wall: card.product ? true : card.item.wall }; shape(o); }
  drawPill(); hint(); return true;
}
/** Kéo thả từ thẻ; chạm nhẹ thì chuyển sang chế độ "bấm để đặt". */
function dragCard(el, card) {
  el.addEventListener('pointerdown', e => {
    if (e.button) return; const x = e.clientX, y = e.clientY; let on = false;
    const mv = q => { if (!on) { const dx = q.clientX - x, dy = q.clientY - y; if (Math.hypot(dx, dy) < 8 || (q.pointerType === 'touch' && Math.abs(dy) > Math.abs(dx))) return; if (!startPlacing(card)) { stop(); return; } on = true; try { el.releasePointerCapture(q.pointerId); } catch { /* chưa giữ */ } document.body.classList.add('tk-drag'); } q.preventDefault(); placeAt(q); };
    const stop = () => { removeEventListener('pointermove', mv); removeEventListener('pointerup', up); removeEventListener('pointercancel', no); document.body.classList.remove('tk-drag'); };
    const up = q => { stop(); if (on) { placeAt(q); if (S.placing?.on) { drop(); if (small()) root.classList.remove('lib'); } else cancelPlacing(); } };
    const no = () => { stop(); if (on) cancelPlacing(); };
    addEventListener('pointermove', mv, { passive: false }); addEventListener('pointerup', up); addEventListener('pointercancel', no);
  });
  el.addEventListener('dragstart', e => e.preventDefault());
  el.addEventListener('click', () => { const same = S.placing?.card === card; if (S.placing) cancelPlacing(); if (same) return; if (startPlacing(card)) { if (small()) root.classList.remove('lib'); library(); } });
}

// ------------------------------------------------------------- Mở cánh riêng từng tủ / cửa & Chế độ tập trung phòng
function canOpenObj(o) {
  if (!o) return false;
  if (v3?.hasItem(o.id)) return v3.canOpenObject(o.id);
  return !!shape(o)?.prims?.some(p => p.v);
}
function ensure3DVisible(fn) {
  if (!v3) { toast('Máy này chưa bật được đồ hoạ 3D (WebGL).'); return; }
  if (flat()) {
    setView('both');
    requestAnimationFrame(() => requestAnimationFrame(() => { v3.sync(); fn(); }));
  } else {
    v3.sync();
    fn();
  }
}
function toggleOpenObj(o) {
  if (!o || !v3) return;
  ensure3DVisible(() => {
    const on = v3.toggleObject(o.id);
    toolbar(); panel(); drawPill(); hint();
    if (menu.isOpen) menu.refresh();
    toast(on ? `Đã mở cánh: ${nameOf(o)}` : `Đã đóng cánh: ${nameOf(o)}`, true);
  });
}
function toggleOpenDoor(op) {
  if (!op || !v3 || op.kind === 'trong') return;
  ensure3DVisible(() => {
    const on = v3.toggleOpening(op.id);
    toolbar(); panel(); drawPill(); hint();
    if (menu.isOpen) menu.refresh();
    toast(on ? `Đã mở ${DOORS[op.kind].name.toLowerCase()}` : `Đã đóng ${DOORS[op.kind].name.toLowerCase()}`, true);
  });
}
function setOpenMode(on) {
  if (!v3) return;
  v3.setOpenMode(!!on);
  if (on && flat()) setView('both');
  toolbar(); hint();
}

let roomMapPop = null;
function closeRoomMap() {
  if (!roomMapPop) return;
  const { el, down, key, rez, btn } = roomMapPop;
  el.remove();
  removeEventListener('pointerdown', down, true);
  removeEventListener('keydown', key, true);
  removeEventListener('resize', rez);
  btn?.setAttribute('aria-expanded', 'false');
  roomMapPop = null;
}
function refreshFocus() {
  if (!S.focus) return;
  const list = roomZones(S.d);
  const hit = list.find(z => z.key === S.focus.key) || list.find(z => z.kind === 'room' && z.roomId === S.focus.roomId);
  S.focus = hit || null;
  v3?.setFocus(S.focus);
  renderFocusBadge();
}
function setFocusRoom(entry, { fitView = true } = {}) {
  S.focus = entry || null;
  if (S.focus && S.sel?.type === 'object') {
    const o = S.picked();
    if (o && !S.inFocus(o)) { S.sel = null; S.bay = null; S.part = null; }
  }
  v3?.setFocus(S.focus);
  renderFocusBadge();
  toolbar(); panel(); paint();
  if (view === 'md') md?.follow();
  if (fitView) requestAnimationFrame(() => { plan?.fit(); v3?.fit(); });
  toast(S.focus ? `Đang tập trung thiết kế: ${S.focus.name}` : 'Đã trở lại xem toàn bộ mặt bằng', true);
}
function splitZoneToRoom(z) {
  if (!z || z.kind !== 'zone') return;
  const baseR = S.d.rooms.find(r => r.id === z.roomId);
  const n = S.d.rooms.length + 1;
  const nr = addRoom(z.poly.map(p => [Math.round(p[0]), Math.round(p[1])]), true, `Phòng ${n}`, { thick: 100, h: baseR?.h || 2700, floor: baseR?.floor, wall: baseR?.wall });
  const fresh = roomZones(S.d).find(x => x.kind === 'room' && x.roomId === nr.id);
  if (fresh) setFocusRoom(fresh);
}
const RM_TINTS = ['#efe5d8', '#e3eee7', '#e3ebf4', '#f2e5e2', '#eceee0', '#eae4f2', '#f3ecd8', '#e1eeef'];
function openRoomMap(anchor) {
  const sameBtn = roomMapPop?.btn === anchor;
  closeRoomMap();
  if (sameBtn) return;
  const list = roomZones(S.d);
  if (!list.length) { toast('Chưa có phòng nào trên mặt bằng.'); return; }
  const countIn = z => S.d.objects.filter(o => z.kind === 'room' ? roomFor(S.d, o)?.id === z.roomId : inPoly(z.poly, o.x, o.y) || edgeDist(z.poly, [o.x, o.y]) <= 80).length;
  const mapEntries = list.filter(z => !(z.kind === 'room' && z.hasZones));
  const allPts = [...S.d.rooms.flatMap(r => outer(r)), ...S.d.walls.flatMap(w => freePoly(S.d, w))];
  const b = allPts.length ? bounds(allPts) : [0, 0, 5000, 4000];
  const W = 360, H = 228, pad = 16, k = Math.min((W - 2 * pad) / Math.max(500, b[2] - b[0]), (H - 2 * pad) / Math.max(500, b[3] - b[1]));
  const ox = W / 2 - (b[0] + b[2]) / 2 * k, oy = H / 2 - (b[1] + b[3]) / 2 * k;
  const X = v => ox + v * k, Y = v => oy + v * k;
  const NS = 'http://www.w3.org/2000/svg';
  const se = (tag, at = {}, ...kids) => { const n = document.createElementNS(NS, tag); for (const [ak, av] of Object.entries(at)) if (av !== undefined && av !== null) n.setAttribute(ak, String(av)); n.append(...kids.filter(Boolean)); return n; };
  const svg = se('svg', { viewBox: `0 0 ${W} ${H}`, width: W, height: H, class: 'tk-rmap-svg', role: 'group', 'aria-label': 'Sơ đồ phòng, bấm vào phòng để tập trung thiết kế' });
  // Nền tường bao các phòng
  for (const r of S.d.rooms) {
    svg.append(se('polygon', { points: outer(r).map(p => `${X(p[0]).toFixed(1)},${Y(p[1]).toFixed(1)}`).join(' '), class: 'rm-wall' }));
  }
  // Từng phòng / khu bấm chọn được trên sơ đồ
  mapEntries.forEach((z, idx) => {
    const active = S.focus?.key === z.key || (S.focus?.kind === 'room' && S.focus.roomId === z.roomId && z.kind === 'zone');
    const c = labelPoint({ pts: z.poly }), cnt = countIn(z);
    const polyEl = se('polygon', {
      points: z.poly.map(p => `${X(p[0]).toFixed(1)},${Y(p[1]).toFixed(1)}`).join(' '),
      fill: RM_TINTS[idx % RM_TINTS.length],
      class: 'rm-zone' + (active ? ' on' : ''),
    });
    const tip = se('title'); tip.textContent = `${z.name} (${z.area} m²${cnt ? ` · ${cnt} món` : ''}) — Bấm để tập trung thiết kế`;
    polyEl.append(tip);
    polyEl.addEventListener('click', () => { closeRoomMap(); setFocusRoom(z); });
    svg.append(polyEl);
    const zw = (z.bounds[2] - z.bounds[0]) * k, zh = (z.bounds[3] - z.bounds[1]) * k;
    if (zw > 34 && zh > 22) {
      const showSub = zw > 46 && zh > 38;
      const maxCh = Math.max(4, Math.floor((zw - 10) / 6.1));
      const lbl = se('text', { x: X(c[0]).toFixed(1), y: (Y(c[1]) - (showSub ? 5 : 0)).toFixed(1), class: 'rm-lbl' + (active ? ' on' : '') });
      lbl.textContent = z.name.length > maxCh ? z.name.slice(0, maxCh - 1).trimEnd() + '…' : z.name;
      svg.append(lbl);
      if (showSub) {
        const sub = se('text', { x: X(c[0]).toFixed(1), y: (Y(c[1]) + 9).toFixed(1), class: 'rm-sub' });
        sub.textContent = `${z.area} m²` + (cnt && zw > 88 ? ` · ${cnt} món` : '');
        svg.append(sub);
      }
    }
  });
  // Vẽ các tường tự do lên trên để thấy rõ vách ngăn
  for (const w of S.d.walls) {
    svg.append(se('polygon', { points: freePoly(S.d, w).map(p => `${X(p[0]).toFixed(1)},${Y(p[1]).toFixed(1)}`).join(' '), class: 'rm-free' }));
  }

  const popEl = h('div.tk-rmap-pop', { role: 'dialog', 'aria-label': 'Sơ đồ phòng' },
    h('div.tk-rmap-hd', {},
      h('div', {}, h('b', {}, 'Chế độ thiết kế riêng từng phòng'), h('small', {}, 'Bấm trực tiếp một phòng trên sơ đồ để tập trung thiết kế')),
      h('button.link.tk-x', { type: 'button', 'aria-label': 'Đóng', onclick: closeRoomMap }, icon('x'))
    ),
    h('div.tk-rmap-canvas', {}, svg),
    h('div.tk-rmap-list', {},
      h('button.tk-rmap-chip' + (!S.focus ? '.on' : ''), { type: 'button', onclick: () => { closeRoomMap(); setFocusRoom(null); } },
        h('b', {}, 'Toàn bộ mặt bằng'), h('small', {}, `${S.d.rooms.length} phòng · ${S.d.objects.length} món`)),
      list.map(z => {
        const on = S.focus?.key === z.key, cnt = countIn(z);
        return h('button.tk-rmap-chip' + (on ? '.on' : ''), { type: 'button', onclick: () => { closeRoomMap(); setFocusRoom(z); } },
          h('b', {}, z.kind === 'room' && z.hasZones ? `Cả ${z.name}` : z.name),
          h('small', {}, `${z.area} m²${cnt ? ` · ${cnt} món` : ''}`));
      })
    ),
    S.focus?.kind === 'zone' && h('div.tk-rmap-foot', {},
      h('button', { type: 'button', onclick: () => { const z = S.focus; closeRoomMap(); splitZoneToRoom(z); } }, 'Tách khu này thành phòng riêng (tính sàn / sơn riêng)')
    )
  );
  document.body.append(popEl);
  const place = () => {
    const r = anchor.getBoundingClientRect(), pw = popEl.offsetWidth || 396;
    const left = clamp(r.left + r.width / 2 - pw / 2, 10, Math.max(10, innerWidth - pw - 10));
    popEl.style.left = left + 'px';
    popEl.style.top = Math.min(r.bottom + 8, innerHeight - 120) + 'px';
  };
  place();
  anchor.setAttribute('aria-expanded', 'true');
  const down = e => { if (!popEl.contains(e.target) && !anchor.contains(e.target)) closeRoomMap(); };
  const key = e => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); closeRoomMap(); } };
  const rez = () => place();
  addEventListener('pointerdown', down, true);
  addEventListener('keydown', key, true);
  addEventListener('resize', rez);
  roomMapPop = { el: popEl, down, key, rez, btn: anchor };
}

// ------------------------------------------------------------- Khung trang
let craft = null, renderAI = null;
const menu = new Menu(h), savedBox = document.getElementById('saved');
let view = 'both', plan, v3 = null, tab = 'phong', find = '';
const small = () => innerWidth < 900, compact = () => innerWidth <= 1440;
const remember = (k, v) => { try { localStorage.setItem(k, v ? '1' : '0'); } catch { /* bỏ qua */ } }, recall = k => { try { return localStorage.getItem(k); } catch { return null; } };
const libBox = h('aside.tk-lib', { 'aria-label': 'Thư viện' }), panBox = h('aside.tk-pan', { 'aria-label': 'Thông số' }), stage = h('div.tk-stage'), hintBar = h('div.tk-hint', { hidden: true }), pop = h('div.tk-pop', { hidden: true }), bar = h('div.tk-bar'), aid2 = h('div.tk-aid'), aid3 = h('div.tk-aid'), focusBadge = h('div.tk-focus-badge', { hidden: true }), pill = h('div.tk-pill', { hidden: true }), views = h('div.tk-views'), sheet = h('div.tk-print');
const P2 = h('div.tk-2d', {}, h('canvas', { 'aria-label': 'Mặt bằng' }), pop), P3 = h('div.tk-3d', {}, h('canvas', { 'aria-label': 'Phối cảnh 3D' })), walkPad = h('div.tk-walk', { hidden: true });
function renderFocusBadge() {
  const F = S.focus;
  focusBadge.hidden = !F;
  if (!F) return;
  focusBadge.replaceChildren(
    icon('map'),
    h('span', {}, 'Đang tập trung: ', h('b', {}, F.name)),
    h('button', { type: 'button', onclick: e => openRoomMap(e.currentTarget) }, 'Đổi phòng'),
    h('button.tk-fb-exit', { type: 'button', title: 'Trở lại xem toàn bộ mặt bằng', onclick: () => setFocusRoom(null) }, 'Xem tất cả')
  );
}
let wait3 = false, md = null;
function paint() { plan?.draw(); if (view === 'md') md?.redraw(); if (v3 && !wait3) { wait3 = true; requestAnimationFrame(() => { wait3 = false; if (flat()) return; v3.sync(); }); } }
/** Đang ở kiểu xem không có hình 3D. */
const flat = () => view === '2d' || view === 'md';
function fit() { plan.fit(); v3?.fit(); }
function setView(v) { view = v; stage.dataset.view = v; try { localStorage.setItem('tk-view', v); } catch { /* bỏ qua */ } toolbar(); if (v === 'md') { md.follow(); drawPill(); } requestAnimationFrame(() => { plan.size(); v3?.size(); fit(); paint(); }); }
const btn = (ic, text, onclick, o = {}) => h('button' + (o.on ? '.on' : '') + (o.cls ? '.' + o.cls : ''), { onclick, title: o.title || text, disabled: o.off, 'aria-pressed': o.on === undefined ? undefined : String(!!o.on), 'aria-label': text }, icon(ic), o.wide && h('span', {}, text));
/** Mở, đóng thư viện (`lib`) và bảng thông số (`pan`). Trên màn hình <= 1440px tự thu ngăn đối diện để giữ vùng 2D/3D rộng rãi. */
function toggle(k, on = !root.classList.contains(k)) {
  root.classList.toggle(k, on);
  if (!on && k === 'pan') closeColorPop();
  if (on && compact()) {
    const other = k === 'lib' ? 'pan' : 'lib';
    if (root.classList.contains(other)) {
      root.classList.remove(other);
      if (other === 'pan') closeColorPop();
      if (!small()) remember('tk-' + other, false);
    }
  }
  if (!small()) remember('tk-' + k, on);
  toolbar(); library(); panel();
}
function toolbar() {
  const seg = (v, t) => h('button' + (view === v ? '.on' : ''), { onclick: () => setView(v), 'aria-pressed': String(view === v) }, t), open = k => root.classList.contains(k), i = S.info, q = i.quote, bad = i.warnings.length;
  if (bar.contains(document.activeElement) && typing(document.activeElement)) return;
  const zones = S.d.rooms.length ? roomZones(S.d) : [];
  const roomMapBtn = S.d.rooms.length > 0 && h('div.tk-rmap-wrap', {},
    h('button.tk-rmap-btn' + (S.focus ? '.on' : ''), {
      type: 'button', 'aria-haspopup': 'dialog', 'aria-expanded': String(!!roomMapPop),
      title: 'Chọn phòng trên sơ đồ để tập trung thiết kế riêng phòng đó',
      onclick: e => openRoomMap(e.currentTarget)
    }, icon('map'), h('span', {}, S.focus ? S.focus.name : `Sơ đồ phòng${zones.length > 1 ? ` (${zones.filter(z => !(z.kind === 'room' && z.hasZones)).length})` : ''}`), h('i', { 'aria-hidden': 'true' }, '▾')),
    S.focus && h('button.tk-rmap-x', { type: 'button', title: 'Thoát chế độ riêng phòng (xem tất cả)', 'aria-label': 'Xem tất cả phòng', onclick: () => setFocusRoom(null) }, icon('x'))
  );
  bar.replaceChildren(...[
    h('button.tk-only', { onclick: () => toggle('lib') }, 'Thư viện'),
    h('input.tk-name', { value: S.d.name, 'aria-label': 'Tên công trình', placeholder: 'Tên công trình', onchange: e => { S.d.name = e.target.value; commit(); } }),
    btn('undo', 'Hoàn tác', () => back(undo, redo), { off: !undo.length, title: 'Hoàn tác (Ctrl+Z)' }), btn('redo', 'Làm lại', () => back(redo, undo), { off: !redo.length, title: 'Làm lại (Ctrl+Y)' }), savedBox,
    h('div.tk-seg.tk-mid', { role: 'group', 'aria-label': 'Kiểu xem' }, seg('2d', 'Mặt bằng'), innerWidth > 560 && seg('both', 'Cả hai'), seg('3d', '3D'), seg('md', 'Mặt đứng')),
    roomMapBtn,
    h('div.tk-sum', {},
      h('button.tk-pan-btn' + (open('pan') ? '.on' : ''), { onclick: () => toggle('pan'), 'aria-expanded': String(open('pan')), title: open('pan') ? 'Đóng bảng thông số' : 'Mở bảng thông số, khối lượng và giá', 'aria-label': `Bảng thông số, tạm tính ${i.subtotal} đồng` + (bad ? `, ${bad} chỗ cần xem lại` : '') },
        icon('side'), h('span', {}, 'Thông số'), h('b', {}, i.subtotal + ' đ'), bad > 0 && h('i.tk-bad', { title: `${bad} chỗ cần xem lại` }, String(bad))),
      h('button.primary', { disabled: !i.lines.length, onclick: toQuote, title: q ? `Báo giá ${q.code}: ${q.total} đ` : undefined }, quoteText(q))),
    btn('more', 'Thêm', e => extras(e.currentTarget))].filter(Boolean));
  const tick = (ic, name, k, title, note) => btn(ic, name, () => { plan[k] = !plan[k]; toolbar(); paint(); if (note) toast(note[plan[k] ? 0 : 1], true); }, { on: plan[k], title, wide: true });
  aid2.replaceChildren(tick('dims', 'Số đo', 'dims', 'Hiện số đo'),
    tick('magnet', 'Bắt điểm', 'magnet', 'Bắt điểm vào góc, trung điểm, giao điểm, cạnh tường (F3)', ['Đã bật bắt điểm: góc, trung điểm, giao điểm, cạnh tường', 'Đã tắt bắt điểm']),
    tick('keep', 'Giữ góc', 'keep', 'Giữ nguyên góc giữa các tường khi kéo chấm tròn. Giữ Alt để tạm đổi.', ['Kéo góc phòng, đầu tường: các tường giữ nguyên hướng', 'Kéo góc phòng, đầu tường: tường được phép xiên']), btn('fit', 'Vừa màn hình', () => plan.fit()));
  if (v3) {
    const selObj = S.picked(), selDoor = S.sel?.type === 'opening' ? S.opening(S.sel.id)[1] : null;
    const cnt = v3.openCount();
    let openBtn, showCloseAll = cnt > 0;
    if (v3.openMode) {
      openBtn = btn('open', 'Đang mở từng cánh', () => setOpenMode(false), { on: true, wide: true, title: 'Đang ở chế độ bấm trực tiếp vào từng tủ / cửa để mở đóng · Bấm để thoát' });
    } else if (selObj && canOpenObj(selObj)) {
      const isOn = v3.isObjectOpen(selObj.id);
      openBtn = btn('open', isOn ? 'Đóng cánh tủ' : 'Mở cánh tủ', () => toggleOpenObj(selObj), { on: isOn, wide: true, title: `${isOn ? 'Đóng' : 'Mở'} riêng cánh/ngăn kéo của ${nameOf(selObj)} (phím O)` });
      if (isOn && cnt === 1) showCloseAll = false;
    } else if (selDoor && selDoor.kind !== 'trong') {
      const isOn = v3.isOpeningOpen(selDoor.id);
      openBtn = btn('open', isOn ? 'Đóng cửa' : 'Mở cửa', () => toggleOpenDoor(selDoor), { on: isOn, wide: true, title: `${isOn ? 'Đóng' : 'Mở'} riêng ${DOORS[selDoor.kind].name.toLowerCase()} đang chọn (phím O)` });
      if (isOn && cnt === 1) showCloseAll = false;
    } else {
      openBtn = btn('open', 'Mở từng cánh', () => setOpenMode(true), { on: false, wide: true, title: 'Bật chế độ bấm vào từng tủ hoặc cửa trong 3D để mở / đóng riêng (không mở tất cả cùng lúc)' });
    }
    aid3.replaceChildren(...[
      btn('sparkle', 'Render AI', openRenderAI, { wide: true, cls: 'tk-ai-btn', title: 'Render phối cảnh siêu thực bằng Imagen v3 (api.ai33.pro)' }),
      openBtn,
      showCloseAll && h('button.tk-close-all', { type: 'button', title: 'Đóng tất cả cánh tủ và cửa đang mở', onclick: () => { v3.setOpen(false); toolbar(); panel(); hint(); drawPill(); } }, `Đóng hết (${cnt})`),
      btn('walk', 'Đi trong phòng', walk, { on: !!v3.walk, wide: true }),
      btn('cam', 'Lưu ảnh 3D', photo),
      btn('home', 'Toàn cảnh', () => v3.fit())].filter(Boolean));
  }
  aid3.hidden = !!v3?.walk;
}
const quoteText = q => (!q ? 'Tạo báo giá' : !q.stale ? 'Mở báo giá' : q.locked ? 'Lập bản điều chỉnh' : 'Cập nhật báo giá');
/** Menu thả xuống từ một nút; bấm lại nút khi đang mở thì đóng. */
const under = (el, build, label) => { if (menu.from === el) { menu.from = null; return; } const r = el.getBoundingClientRect(); menu.open(r.left, r.bottom + 6, build, label); };
const goTo = url => flush().then(() => { location = url; }).catch(e => toast(e.message));
const extras = el => under(el, () => [menu.item(icon('part'), 'Vật tư & cắt ván', () => goTo(`/thiet-ke/${id}/vat-tu`), { off: !S.info.lines.length }), menu.item(icon('dung'), 'Bản vẽ sản xuất, lỗ khoan, tem', () => goTo(`/thiet-ke/${id}/ban-ve`), { off: !S.info.lines.length }), menu.item(icon('print'), 'In bản vẽ', printSheet), menu.item(icon('dung'), 'In mặt đứng, chi tiết tủ', () => printPages(md.allPages)), v3 && menu.item(icon('sparkle'), 'Render ảnh AI (Imagen v3)', openRenderAI), v3 && menu.item(icon('cam'), 'Lưu ảnh 3D', photo), menu.sep(),
  menu.item(icon('text'), 'Khách hàng, ghi chú khảo sát', () => { S.pick(null); toggle('pan', true); setTimeout(() => { const d = panBox.querySelector('[data-k=khach]'); if (d) { d.open = true; d.scrollIntoView({ block: 'nearest' }); } }, 30); }), menu.sub('phim', icon('gear'), 'Phím tắt', '', () => h('dl.mi-keys', {}, [['Chuột phải', 'chỉnh vật dưới con trỏ'], ['Bấm đúp', 'mở bảng thông số'], ['O', 'mở / đóng cánh tủ, cửa đang chọn'], ['R', 'xoay 90°'], ['Ctrl D', 'nhân bản'], ['Delete', 'xoá'], ['← ↑ → ↓', 'nhích 10 mm'], ['Ctrl Z', 'hoàn tác'], ['F3', 'bắt điểm'], ['Shift', 'kéo tự do'], ['Esc', 'thôi, bỏ chọn']].map(([k, t]) => [h('dt', {}, h('kbd', {}, k)), h('dd', {}, t)])))], 'Thêm');
function walk() {
  if (v3.walk) { v3.stopWalk(); return; }
  if (!S.d.rooms.length) { toast('Hãy dựng phòng trước.'); return; }
  const o = S.picked(), r = (S.focus && S.d.rooms.find(q => q.id === S.focus.roomId)) || S.d.rooms.find(q => q.id === S.sel?.id) || (o && roomFor(S.d, o)) || S.d.rooms[0];
  if (flat()) setView('3d'); S.sel = null; v3.startWalk(r); walkPad.hidden = false; panel(); toolbar(); v3.sync();
}
const fileName = () => (S.d.name || 'thiet-ke').normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/đ/g, 'd').replace(/Đ/g, 'D').replace(/[^\w-]+/g, '-').replace(/^-+|-+$/g, '').toLowerCase() || 'thiet-ke';
async function photo() {
  if (!v3) { toast('Máy này chưa bật được đồ hoạ 3D (WebGL).'); return; }
  if (flat()) {
    setView('both');
    await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  }
  v3.sync();
  await ensureSceneTextures();
  v3.sync();
  const a = h('a', { href: v3.shot(), download: `${fileName()}-3d.png` });
  a.click();
  toast('Đã lưu ảnh 3D vào thư mục tải xuống', true);
}
async function openRenderAI() {
  if (!v3) { toast('Máy này chưa bật được đồ hoạ 3D (WebGL) nên chưa chụp được góc 3D.'); return; }
  if (flat()) {
    setView('both');
    await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  }
  v3.sync();
  await ensureSceneTextures();
  v3.sync();
  renderAI?.open();
}
/** In các tờ do `build` dựng, sau khi mọi hình khối đã về từ lõi. */
async function printPages(build) {
  for (let i = 0; i < 80 && S.d.objects.some(o => shape(o).stale); i++) await new Promise(f => setTimeout(f, 60));
  const list = build(); if (!list.length) { toast('Chưa có tường hay tủ nào để in mặt đứng'); return; }
  sheet.replaceChildren(...list); const old = document.title; document.title = `${S.d.name || 'Thiết kế'} · Mặt đứng`; print(); document.title = old;
}
async function printSheet() {
  try { await flush(); } catch (e) { toast(e.message); return; }
  if (v3) { v3.sync(); await ensureSceneTextures(); v3.sync(); }
  const imgs = [plan.shot(), v3 && v3.shot(1800, 1050)].filter(Boolean).map(src => h('img', { src, alt: '' }));
  await Promise.all(imgs.map(i => i.decode().catch(() => { })));
  const c = S.d.customer;
  sheet.replaceChildren(h('header', {}, h('b', {}, C.company), h('h1', {}, S.d.name || 'Bản vẽ bố trí nội thất'), h('p', {}, [c.name, c.phone, c.address].filter(Boolean).join(' · '))), h('h2', {}, 'Mặt bằng bố trí (mm)'), imgs[0], imgs[1] ? h('section', {}, h('h2', {}, 'Phối cảnh'), imgs[1]) : '',
    h('h2', {}, 'Danh mục nội thất'), h('table', {}, h('thead', {}, h('tr', {}, ...['Vị trí', 'Hạng mục', 'Số lượng', 'Khối lượng'].map(t => h('th', {}, t)))), h('tbody', {}, S.info.lines.flatMap(l => l.rows.map((r, i) => h('tr', {}, h('td', {}, i ? '' : l.room), h('td', {}, r.name), h('td', {}, String(r.count)), h('td', {}, `${r.qty} ${r.unit}`)))))));
  document.title = `${S.d.name || 'Thiết kế'} · Bản vẽ`; print();
}

// ------------------------------------------------------------- Thư viện (trái)
let thumbs = new Map();
const cardKey = c => (c.door ? 'd:' + c.door : c.combo ? 'cb:' + c.combo.id : c.product ? 'p:' + c.product.id : 'k:' + c.item.kind);
const swatch2 = sw => h('span.tk-sw2', { 'aria-hidden': 'true' }, h('i', { color: sw?.[0] || '#f5f4f0' }), h('i', { color: sw?.[1] || '#8a6240' }));
function card(c) {
  if (c.combo) {
    const cb = c.combo, z = (c.size || []).slice(0, 2).filter(Boolean).map(fmt).join(' × ');
    const pic = h('img', { alt: '', width: 176, height: 132, src: thumbs.get(cardKey(c)) || undefined });
    const el = h('button.tk-card' + (S.placing?.card === c ? '.on' : ''), { type: 'button', title: `${cb.name}${cb.desc ? ` — ${cb.desc}` : ''}. Kéo hoặc bấm để đặt cả bộ, rồi sửa riêng từng tủ.` },
      pic, h('b', {}, cb.name), h('small', {}, `${z} · ${c.count || cb.pieces.length} tủ`), c.price && h('small.tk-price', {}, c.price));
    el.dataset.thumb = cardKey(c);
    dragCard(el, c);
    if (cb.custom) {
      return h('div.tk-card-wrap', {}, el, h('button.tk-card-del', { type: 'button', title: 'Xoá combo này', 'aria-label': `Xoá combo ${cb.name}`, onpointerdown: e => e.stopPropagation(), onclick: e => { e.stopPropagation(); deleteCustomCombo(c); } }, '×'));
    }
    return el;
  }
  const name = c.door ? DOORS[c.door].name : c.product ? c.product.name : c.item.name, z = c.door ? [DOORS[c.door].w, DOORS[c.door].h] : c.product ? [c.product.w, c.product.d, c.product.h] : c.item.size;
  const pic = c.door ? h('span.tk-ic', {}, icon(c.door)) : h('img', { alt: '', width: 176, height: 132, src: thumbs.get(cardKey(c)) || undefined, 'data-k': undefined });
  const el = h('button.tk-card' + (S.placing?.card === c ? '.on' : ''), { type: 'button', title: `Kéo “${name}” vào phòng` }, pic, h('b', {}, name), h('small', {}, z.map(fmt).join(' × ')), c.product && h('small.tk-price', {}, c.price));
  if (!c.door) el.dataset.thumb = cardKey(c);
  dragCard(el, c); return el;
}
const doorCards = Object.keys(DOORS).map(door => ({ door }));
function comboTabBody() {
  const presets = C.stylePresets || [];
  const bar = presets.length > 0 && h('div.tk-prestyle', {},
    h('span', {}, 'Phong cách khi kéo đặt combo:'),
    h('div.tk-style-pills', { role: 'group', 'aria-label': 'Phong cách mặc định khi đặt combo' },
      h('button.tk-style-pill' + (!comboPreStyle ? '.on' : ''), { type: 'button', 'aria-pressed': String(!comboPreStyle), onclick: () => { comboPreStyle = ''; library(); } }, 'Mặc định mẫu'),
      presets.map(p => h('button.tk-style-pill' + (comboPreStyle === p.id ? '.on' : ''), { type: 'button', title: p.sub, 'aria-pressed': String(comboPreStyle === p.id), onclick: () => { comboPreStyle = comboPreStyle === p.id ? '' : p.id; library(); } }, swatch2(p.swatches), p.name.split('·')[0].trim()))
    )
  );
  const custom = (C.combos || []).filter(c => c.combo.custom), built = (C.combos || []).filter(c => !c.combo.custom);
  const m = new Map();
  for (const c of [...custom, ...built]) { const k = c.combo.group; if (!m.has(k)) m.set(k, []); m.get(k).push(c); }
  const groups = [...m].flatMap(([k, l]) => [h('h4', {}, k), h('div.tk-cards', {}, l.map(card))]);
  return [bar, h('p.mute', {}, 'Kéo hoặc bấm để đặt cả bộ, bấm R để xoay 90°. Đặt xong vẫn bấm sửa từng tủ độc lập.'), ...groups].filter(Boolean);
}
function library() {
  const keepY = libBox.querySelector('.tk-list')?.scrollTop || 0, t = plan.tool;
  const tabs = [['phong', 'Phòng & cửa', 'home'], ['combo', 'Combo bộ tủ', 'box'], ['go', 'Tủ, đồ gỗ', 'front'], ['khac', 'Đồ trang trí', 'decor']];
  const groups = (list, g) => { const m = new Map(); for (const c of list) { const k = g(c); if (!m.has(k)) m.set(k, []); m.get(k).push(c); } return [...m].flatMap(([k, l]) => [h('h4', {}, k), h('div.tk-cards', {}, l.map(card))]); };
  let body;
  const q = fold(find.trim()), hit = c => fold(c.combo ? `${c.combo.name} ${c.combo.group} ${c.combo.desc}` : c.product ? c.product.name + ' ' + c.product.group : c.item.name + ' ' + c.item.group).includes(q);
  if (q) { const l = [...(C.combos || []), ...C.products, ...C.decors].filter(hit); body = l.length ? groups(l, c => (c.combo ? 'Combo bộ tủ' : c.product ? 'Tủ, đồ gỗ' : 'Đồ trang trí')) : [h('p.mute', {}, 'Không có mẫu nào khớp.')]; }
  else if (tab === 'phong') body = t?.kind === 'survey' ? survey() : roomTools();
  else if (tab === 'combo') body = comboTabBody();
  else if (tab === 'go') body = [...groups(C.products, c => c.product.group)];
  else body = groups(C.decors, c => c.item.group);
  const shown = root.classList.contains('lib');
  libBox.replaceChildren(h('div.tk-tabs', { role: 'tablist', 'aria-orientation': 'vertical', 'aria-label': 'Danh mục thư viện' }, tabs.map(([k, n, ic]) => h('button' + (shown && tab === k && !q ? '.on' : ''), { type: 'button', role: 'tab', 'aria-selected': String(shown && tab === k && !q), onclick: () => { if (shown && tab === k && !q && !small()) { toggle('lib', false); return; } tab = k; find = ''; if (t?.kind === 'survey' && k !== 'phong') plan.tool = null; if (!shown) toggle('lib', true); else library(); libBox.querySelector('.tk-list').scrollTop = 0; } }, icon(ic), h('span', {}, n)))),
    h('div.tk-side', {}, h('input.tk-find', { type: 'search', placeholder: 'Tìm mẫu, combo…', 'aria-label': 'Tìm mẫu', value: find, oninput: e => { find = e.target.value; const at = e.target.selectionStart; library(); const f = libBox.querySelector('.tk-find'); f.focus(); f.setSelectionRange(at, at); } }),
    h('div.tk-list', {}, body)));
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
let panT, wide = false, objTab = 'chung', cpPop = null;
function closeColorPop(restoreFocus = false) {
  if (!cpPop) return;
  const { el, down, key, rez, btn, cleanup } = cpPop;
  cleanup?.();
  removeEventListener('pointerdown', down, true);
  removeEventListener('keydown', key, true);
  removeEventListener('resize', rez);
  el.remove();
  cpPop = null;
  if (btn?.isConnected) {
    btn.setAttribute('aria-expanded', 'false');
    if (restoreFocus) btn.focus({ preventScroll: true });
  }
}
function makeSwatch(f, cls = 'tk-cp-chip') {
  const code = f?.[0] || '', name = f?.[1] || '', rawHex = f?.[2] || '#f5f4f0', pat = f?.[3] || '', surf = f?.[5] || '', fin = f?.[6] || '', tex = f?.[7] || '';
  const sw = h('span.' + cls, { color: HEX_RE.test(rawHex) ? rawHex : '#f5f4f0' });
  if (tex && TEX_RE.test(tex)) {
    sw.append(h('img', { src: `/static/tex/${tex}.webp`, loading: 'lazy', decoding: 'async', alt: '' }));
  } else if (!tex && !pat) {
    if (surf === 'acrylic' || fin === 'gloss') sw.classList.add('surf-acrylic');
    else if (fin === 'supermatte') sw.classList.add('surf-supermatte');
    else if (fin === 'metallic' || fin === 'pearl') sw.classList.add('surf-metal');
  } else if (!tex && pat && pat.length > 1) {
    const pic = chip([code, name, rawHex, pat]);
    if (pic) sw.style.backgroundImage = `url(${pic})`;
  }
  return sw;
}
function matchesPattern3D(pat, want) {
  if (want === 'all') return true;
  if (want === 'go') return pat === 'go' || pat === 'goth';
  if (want === 'tr') return !pat;
  if (want === 'da') return pat === 'da' || pat === 'tra';
  if (want === 'vai') return pat === 'vai';
  if (want === 'kl') return pat === 'kl';
  return pat !== '' && !['go', 'goth', 'da', 'tra', 'vai', 'kl'].includes(pat);
}
function openColorPop(btn, label, list, cur, set, opts = {}) {
  if (btn && cpPop?.btn === btn) { closeColorPop(true); return; }
  let anchorRect = opts.rect || null;
  if (btn?.closest?.('.tk-menu')) {
    anchorRect = btn.getBoundingClientRect();
    menu.close();
    btn = null;
  }
  closeColorPop();

  const curId = cur ? resolveColor(cur) : '';
  let q = '', brand = '', surf = '', pat = 'all', onlyPriced = false;
  let filtered = [], rendered = 0, io = null, moreEl = null, moreBtn = null, sentinelEl = null, ioRaf = 0, ioTimer = null, sentinelVisible = false, ioPauseUntil = 0;

  const hasWorkshop = list.some(f => C.colorMeta?.[f[0]]?.workshop);
  const hasPriced = list.some(f => { const m = C.colorMeta?.[f[0]]; return m && (m.price > 0 || m.edge_price > 0); });
  const surfaces = C.colorSurfaces?.length ? C.colorSurfaces : DEF_SURFACES;

  const popEl = h('div.tk-cp-pop', { role: 'dialog', 'aria-label': label });
  const countEl = h('span.tk-cp-count', {}, `${fmtNum(list.length)} mã`);
  const search = h('input.tk-cp-search', {
    type: 'search',
    placeholder: 'Tìm mã màu, tên, hãng (vd: 388, sồi, acrylic)…',
    'aria-label': 'Tìm màu',
    autocomplete: 'off',
  });
  const brandBox = h('div.tk-cp-pills', { role: 'group', 'aria-label': 'Hãng ván' });
  const surfBox = h('div.tk-cp-pills', { role: 'group', 'aria-label': 'Bề mặt' });
  const patBox = h('div.tk-cp-pills', { role: 'group', 'aria-label': 'Kiểu vân' });
  const gridBox = h('div.tk-cp-grid');

  const cancelPendingIO = () => {
    if (ioRaf) { cancelAnimationFrame(ioRaf); ioRaf = 0; }
    if (ioTimer) { clearTimeout(ioTimer); ioTimer = null; }
  };
  const disconnectIO = () => {
    cancelPendingIO();
    sentinelVisible = false;
    if (io) { io.disconnect(); io = null; }
  };
  const scheduleIO = () => {
    if (ioRaf || ioTimer) return;
    let frames = 0;
    const tick = () => {
      ioRaf = 0;
      if (!sentinelVisible) return;
      if (++frames < 3) { ioRaf = requestAnimationFrame(tick); return; }
      const delay = Math.max(220, ioPauseUntil - performance.now());
      ioTimer = setTimeout(() => {
        ioTimer = null;
        if (!sentinelVisible || rendered >= filtered.length) return;
        if (!sentinelEl?.isConnected || !gridBox?.isConnected) { sentinelVisible = false; return; }
        const rr = gridBox.getBoundingClientRect();
        const sr = sentinelEl.getBoundingClientRect();
        if (rr.height <= 0 || sr.top > rr.bottom + 12) { sentinelVisible = false; return; }
        renderMore();
      }, delay);
    };
    ioRaf = requestAnimationFrame(tick);
  };
  const choose = code => {
    if (code) pushRecentColor(code);
    closeColorPop(true);
    set(code);
    if (!opts.noCommit) { renderPanel(); commit(); }
  };

  const makeItemBtn = (f, compact = false) => {
    const code = f[0], name = f[1], surfCode = f[5] || '';
    const cm = C.colorMeta?.[code];
    const active = code === curId;
    const sw = makeSwatch(f, 'tk-cp-chip');
    const badge = !compact && surfCode && SURF_BADGE[surfCode]
      ? h(`i.tk-cp-surf.surf-${surfCode}`, { title: cm?.surfLabel || surfCode }, SURF_BADGE[surfCode])
      : null;
    const subParts = [
      cm?.brand,
      !compact && cm?.subline && cm.subline.toLowerCase() !== (cm.surfLabel || '').toLowerCase() ? cm.subline : '',
      cm?.price ? `${fmt(cm.price)} đ` : '',
    ].filter(Boolean);
    return h('button.tk-cp-item' + (active ? '.on' : ''), {
      type: 'button', 'aria-pressed': String(active),
      title: cm ? `${cm.display}${cm.price ? ` · ${fmt(cm.price)} đ` : ''}` : name,
      onclick: () => choose(code),
    }, sw, h('span', {},
      h('span.tk-cp-item-top', {}, h('b', {}, name), badge),
      subParts.length > 0 && h('small', {}, subParts.join(' · '))
    ));
  };

  const renderMore = () => {
    const end = Math.min(filtered.length, rendered + CP_BATCH);
    const frag = document.createDocumentFragment();
    for (let i = rendered; i < end; i++) frag.append(makeItemBtn(filtered[i], false));
    rendered = end;
    if (moreEl && moreEl.parentNode === gridBox) gridBox.insertBefore(frag, moreEl);
    else gridBox.append(frag);

    const rem = filtered.length - rendered;
    if (rem > 0) {
      const btnLabel = `Xem thêm (còn ${fmtNum(rem)} mã)`;
      if (!moreEl || moreEl.parentNode !== gridBox) {
        const pauseIO = (reschedule = false) => {
          cancelPendingIO();
          ioPauseUntil = performance.now() + 300;
          if (reschedule && sentinelVisible) scheduleIO();
        };
        moreBtn = h('button.tk-cp-more-btn', {
          type: 'button',
          onpointerenter: () => pauseIO(true),
          onpointerdown: () => pauseIO(),
          onfocus: () => pauseIO(),
          onclick: () => { pauseIO(); sentinelVisible = false; renderMore(); },
        }, btnLabel);
        moreEl = h('div.tk-cp-more', {}, moreBtn);
        sentinelEl = h('div.tk-cp-sentinel', { 'aria-hidden': 'true' });
        gridBox.append(moreEl, sentinelEl);
        if (typeof IntersectionObserver !== 'undefined') {
          io = new IntersectionObserver(entries => {
            const last = entries[entries.length - 1];
            sentinelVisible = !!last && last.isIntersecting;
            if (!sentinelVisible) { cancelPendingIO(); return; }
            scheduleIO();
          }, { root: gridBox, rootMargin: '0px' });
          io.observe(sentinelEl);
        }
      } else if (moreBtn) {
        moreBtn.textContent = btnLabel;
      }
    } else {
      disconnectIO();
      if (moreEl) { moreEl.remove(); moreEl = null; moreBtn = null; }
      if (sentinelEl) { sentinelEl.remove(); sentinelEl = null; }
    }
  };

  const drawFilters = () => {
    const pill = (text, on, fn, extra = '') => h(`button.tk-cp-cat${extra}${on ? '.on' : ''}`, {
      type: 'button', 'aria-pressed': String(on), onclick: fn,
    }, text);

    const bItems = [
      pill('Tất cả', !brand, () => { brand = ''; drawFilters(); drawGrid(); }),
      ...VENDOR_BRANDS.map(b => pill(b, brand === b, () => { brand = brand === b ? '' : b; drawFilters(); drawGrid(); })),
    ];
    if (hasWorkshop) {
      bItems.push(pill('Xưởng', brand === '__xuong__', () => { brand = brand === '__xuong__' ? '' : '__xuong__'; drawFilters(); drawGrid(); }));
    }
    if (hasPriced) {
      bItems.push(pill('Có giá riêng', onlyPriced, () => { onlyPriced = !onlyPriced; drawFilters(); drawGrid(); }, '.tk-cp-tog'));
    }
    brandBox.replaceChildren(...bItems);

    surfBox.replaceChildren(
      pill('Tất cả', !surf, () => { surf = ''; drawFilters(); drawGrid(); }),
      ...surfaces.map(([sc, sl]) => pill(sl, surf === sc, () => { surf = surf === sc ? '' : sc; drawFilters(); drawGrid(); }))
    );

    patBox.replaceChildren(
      ...CP_PATTERNS.map(([pc, pl]) => pill(pl, pat === pc, () => { pat = (pat === pc && pc !== 'all') ? 'all' : pc; drawFilters(); drawGrid(); }))
    );
  };

  const drawGrid = () => {
    disconnectIO();
    const subset = list.filter(f => {
      const cm = C.colorMeta?.[f[0]];
      if (brand === '__xuong__') { if (!cm?.workshop) return false; }
      else if (brand && cm?.brand !== brand) return false;
      if (surf) {
        const s = f[5] || cm?.surface || 'khac';
        if (surf === 'khac') {
          if (['melamine', 'laminate', 'acrylic', 'veneer'].includes(s)) return false;
        } else if (s !== surf) {
          return false;
        }
      }
      if (!matchesPattern3D(f[3] || '', pat)) return false;
      if (onlyPriced && !(cm && (cm.price > 0 || cm.edge_price > 0))) return false;
      return true;
    });

    const qNorm = fold(q.trim()).replace(/\s+/g, ' ');
    if (!qNorm) {
      filtered = subset;
    } else {
      const tokens = qNorm.split(' ');
      const hayOf = f => {
        const cm = C.colorMeta?.[f[0]];
        return cm?.search || fold(`${f[0]} ${f[1]} ${f[3] || ''} ${patKeywords(f[3] || '')}`).replace(/\s+/g, ' ');
      };
      let hits = subset.filter(f => hayOf(f).includes(qNorm));
      if (!hits.length && tokens.length > 1) {
        hits = subset.filter(f => matchesMultiTokens(hayOf(f), tokens));
      }
      filtered = hits;
    }

    countEl.textContent = `${fmtNum(filtered.length)} mã`;
    rendered = 0;
    moreEl = null;
    moreBtn = null;
    sentinelEl = null;
    ioPauseUntil = 0;
    gridBox.replaceChildren();
    gridBox.scrollTop = 0;

    if (opts.emptyLabel) {
      const clearSw = h('span.tk-cp-chip', { color: opts.emptyHex || '#e6dfd4' });
      gridBox.append(h('button.tk-cp-clear' + (!curId ? '.on' : ''), {
        type: 'button', 'aria-pressed': String(!curId), onclick: () => choose(''),
      }, clearSw, h('span', {}, opts.emptyLabel)));
    }

    const unfiltered = !qNorm && !brand && !surf && pat === 'all' && !onlyPriced;
    if (unfiltered) {
      const seen = new Set();
      const recentList = [];
      for (const id of readRecentColors()) {
        const f = findFinish(id);
        if (f && !seen.has(f[0])) { seen.add(f[0]); recentList.push(f); }
      }
      if (recentList.length) {
        gridBox.append(h('div.tk-cp-recent', {},
          h('span.tk-cp-recent-hd', {}, 'Gần đây'),
          h('div.tk-cp-recent-row', {}, recentList.map(f => makeItemBtn(f, true)))
        ));
      }
    }

    if (!filtered.length) {
      gridBox.append(h('div.tk-cp-empty', {}, 'Không tìm thấy mã màu khớp.'));
      return;
    }
    renderMore();
  };

  search.addEventListener('input', e => { q = e.target.value; drawGrid(); });
  popEl.append(
    h('div.tk-cp-pop-hd', {},
      h('div.tk-cp-pop-top', {},
        h('span.tk-cp-pop-title', {}, h('b', {}, label), countEl),
        h('button.link.tk-x', { type: 'button', 'aria-label': 'Đóng', onclick: () => closeColorPop(true) }, icon('x'))
      ),
      search,
      brandBox,
      surfBox,
      patBox
    ),
    gridBox
  );
  drawFilters();
  drawGrid();
  document.body.append(popEl);

  const place = () => {
    const r = btn?.isConnected ? btn.getBoundingClientRect() : (anchorRect || { left: innerWidth / 2, right: innerWidth / 2, top: innerHeight / 3, bottom: innerHeight / 3 });
    const pw = popEl.offsetWidth || 496, ph = Math.min(620, popEl.offsetHeight || 520);
    let left = r.left - pw - 10;
    if (left < 12) left = r.right + 10;
    left = clamp(left, 12, Math.max(12, innerWidth - pw - 12));
    const top = clamp(r.top - 12, 12, Math.max(12, innerHeight - ph - 12));
    popEl.style.left = left + 'px';
    popEl.style.top = top + 'px';
  };
  place();
  btn?.setAttribute?.('aria-expanded', 'true');
  const down = e => {
    if (!popEl.contains(e.target) && !(btn?.isConnected && btn.contains(e.target))) {
      closeColorPop();
      if (e.target?.classList?.contains('kh-nen')) e.stopPropagation();
    }
  };
  const key = e => {
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); closeColorPop(true); }
  };
  const rez = () => place();
  addEventListener('pointerdown', down, true);
  addEventListener('keydown', key, true);
  addEventListener('resize', rez);
  cpPop = { el: popEl, down, key, rez, btn, cleanup: disconnectIO };
  setTimeout(() => search.focus({ preventScroll: true }), 10);
}
function colorPicker(label, list, cur, set, opts = {}) {
  const isEmpty = !cur && !!opts.emptyLabel;
  const now = isEmpty ? null : (findFinish(cur) || (opts.emptyLabel ? null : list[0]));
  const cm = now && C.colorMeta?.[now[0]];
  const sw = now
    ? makeSwatch(now, 'tk-cp-chip')
    : h('span.tk-cp-chip', { color: opts.emptyHex || '#e6dfd4' });
  const titleText = now ? now[1] : (opts.emptyLabel || 'Chọn màu');
  const subParts = now
    ? [cm?.brand, cm?.surfLabel, cm?.price ? `${fmt(cm.price)} đ` : ''].filter(Boolean)
    : (opts.emptyLabel ? ['Bấm để chọn mã màu riêng'] : []);
  return h('div.tk-cp', {},
    h('span', {}, label),
    h('button.tk-cp-btn', {
      type: 'button', 'aria-haspopup': 'dialog', 'aria-expanded': 'false',
      'data-f': opts.focusKey || ('cp-' + label),
      onclick: e => openColorPop(e.currentTarget, label, list, cur, set, opts),
    }, sw, h('span.tk-cp-meta', {}, h('b', {}, titleText), subParts.length > 0 && h('small', {}, subParts.join(' · '))), h('span.tk-cp-chev', { 'aria-hidden': 'true' }, '▾'))
  );
}

function panel() { clearTimeout(panT); panT = setTimeout(renderPanel); }
function renderPanel() {
  const act = panBox.contains(document.activeElement) ? document.activeElement : null, key = act?.dataset?.f, y = panBox.querySelector('.tk-list')?.scrollTop || 0, open = new Set([...panBox.querySelectorAll('details[open]')].map(d => d.dataset.k)), was = panBox.dataset.of, wasTab = panBox.dataset.tab || '', of = JSON.stringify(S.sel);
  const s = S.sel; let body; drawPill();
  if (menu.isOpen) menu.refresh();
  // Đang gõ dở trong bảng thì để yên, tránh mất chữ khi kết quả lưu trả về.
  if (act && was === of && typing(act)) return;
  if (was !== of) closeColorPop();
  const fw = s?.type === 'free' && S.d.walls.find(w => w.id === s.id);
  if (fw) body = freePanel(fw); else if (s?.type === 'object' && S.picked()) body = objectPanel(S.picked()); else if (s?.type === 'opening' && S.opening(s.id)[1]) body = openingPanel(...S.opening(s.id)); else if (s && S.d.rooms.some(r => r.id === s.id)) body = roomPanel(S.d.rooms.find(r => r.id === s.id), s.wall); else body = projectPanel();
  const isStruct = body && !Array.isArray(body) && body.structured;
  const curTab = isStruct ? body.tab : '';
  root.classList.toggle('rong', wide && root.classList.contains('pan') && s?.type === 'object' && cabinet(S.picked()) && curTab === 'khoang');
  panBox.dataset.of = of; panBox.dataset.tab = curTab;
  const list = h('div.tk-list', isStruct ? { role: 'tabpanel', 'aria-labelledby': 'tk-ptab-' + curTab } : {}, isStruct ? body.body : body);
  if (isStruct) panBox.replaceChildren(...[body.head, body.tabs, list, body.foot].filter(Boolean));
  else panBox.replaceChildren(list);
  for (const d of panBox.querySelectorAll('details')) if (open.has(d.dataset.k)) d.open = true;
  if (was === of && wasTab === curTab) list.scrollTop = y;
  if (key) { const n = panBox.querySelector(`[data-f="${CSS.escape(key)}"]`); if (n) { n.focus({ preventScroll: true }); n.select?.(); } }
}
const head = (title, sub) => h('div.tk-head', {}, h('div', {}, h('h3', {}, title), sub && h('small', {}, sub)), h('button.link.tk-x', { onclick: () => toggle('pan', false), 'aria-label': 'Đóng bảng thông số', title: 'Đóng bảng thông số' }, icon('x')));
const swatches = (label, list, cur, set) => {
  const one = ([code, name, hex, kind]) => {
    const cm = C.colorMeta?.[code], tip = cm ? `${cm.display}${cm.price ? ` · ${fmt(cm.price)} đ` : ''}` : name;
    const pic = kind && kind.length > 1 && chip([code, name, hex, kind]), b = h('button' + (code === cur ? '.on' : ''), { type: 'button', title: tip, 'aria-label': tip, 'aria-pressed': String(code === cur), color: hex, onclick: () => { set(code); commit(); } });
    if (pic) b.style.backgroundImage = `url(${pic})`;
    return b;
  };
  const groups = new Map(); for (const f of list) { const g = f[4] || ''; if (!groups.has(g)) groups.set(g, []); groups.get(g).push(f); } const now = list.find(f => f[0] === cur);
  const nowCm = now && C.colorMeta?.[now[0]];
  const badge = now ? (nowCm?.price ? `${now[1]} (${fmt(nowCm.price)} đ)` : now[1]) : '';
  return h('div.tk-sw', { role: 'group', 'aria-label': label }, h('span', {}, label, groups.size > 1 && badge && h('b', {}, badge)), [...groups].map(([g, l]) => [groups.size > 1 && g && h('small', {}, g), h('div', {}, l.map(one))]));
};
const select = (label, list, cur, set, none) => h('label.f', {}, h('span', {}, label), h('select', { 'data-f': label, onchange: e => { set(e.target.value); commit(); } }, none && h('option', { value: '', selected: !cur }, none), list.map(([v, n]) => h('option', { value: v, selected: v === cur }, n))));
const check = (label, on, set) => h('label.chk', {}, h('input', { type: 'checkbox', checked: on, onchange: e => { set(e.target.checked); commit(); } }), label);
const count = (label, v, max, set, zero) => h('div.tk-count', {}, h('span', {}, label), h('div', {}, h('button', { type: 'button', 'aria-label': `Bớt ${label}`, disabled: v <= 0, onclick: () => { set(v - 1); commit(); } }, '−'), h('b', {}, v === 0 && zero ? zero : String(v)), h('button', { type: 'button', 'aria-label': `Thêm ${label}`, disabled: v >= max, onclick: () => { set(v + 1); commit(); } }, '+')));

const sizes = (o, p) => h('div.tk-3', {}, mm('Dài', o.w, v => { const [l, q] = gaps(S.d, o); resize(o, l !== null && l < 5 ? 'r' : q !== null && q < 5 ? 'l' : 'r', v); }, { k: 'w' }), mm('Sâu', o.d, v => resize(o, 'f', v), { min: p ? 0 : 1 }), mm('Cao', o.h, v => { o.h = v; }));
const nameField = (o, p) => h('label.f', {}, h('span', {}, 'Tên hiển thị'), h('input', { value: o.name, placeholder: p ? p.name : C.decor.get(o.kind)?.item.name, 'data-f': 'name', onchange: e => { o.name = e.target.value; commit(); } }));
let styleScope = 'combo';
function comboGroupBox(o) {
  const peers = S.groupPeers(o);
  if (peers.length < 2) return null;
  const r = roomFor(S.d, o);
  return h('div.tk-combo-box', {},
    h('div.tk-combo-head', {}, h('b', {}, 'Nhóm bộ combo'), h('span.tk-combo-badge', {}, `${peers.length} món`)),
    h('small', {}, 'Đang chỉnh riêng tủ này. Bật “Dời cả bộ” (hoặc giữ Alt khi kéo) để di chuyển đồng bộ.'),
    h('div.tk-row', {},
      h('button' + (S.moveGroup ? '.on' : ''), { type: 'button', 'aria-pressed': String(S.moveGroup), title: 'Kéo hoặc bấm phím mũi tên để dời cả bộ combo cùng lúc', onclick: () => { S.moveGroup = !S.moveGroup; panel(); toast(S.moveGroup ? 'Đang bật Dời cả bộ: kéo tủ này sẽ dời cả bộ combo' : 'Đã tắt Dời cả bộ: kéo tủ này sẽ dời riêng tủ này', true); } }, 'Dời cả bộ'),
      h('button', { type: 'button', onclick: () => rotateGroup(o, 90) }, 'Xoay cả bộ'),
      h('button', { type: 'button', onclick: () => duplicateGroup(o) }, 'Nhân bản bộ'),
      h('button', { type: 'button', onclick: () => detachFromGroup(o) }, 'Tách tủ này'),
      h('button', { type: 'button', onclick: () => keepAsCombo(peers, r ? `Combo ${r.name}` : undefined) }, 'Lưu combo xưởng'),
      h('button.danger', { type: 'button', onclick: () => removeGroup(o) }, 'Xoá cả bộ')
    )
  );
}
function stylePresetBox(o) {
  if (!styleable(o) || !C.stylePresets?.length) return null;
  const peers = S.groupPeers(o), inCombo = peers.filter(styleable).length > 1;
  const r = roomFor(S.d, o), inRoom = r ? S.d.objects.filter(q => styleable(q) && roomFor(S.d, q) === r) : [];
  const opts = [['one', 'Tủ này']];
  if (inCombo) opts.push(['combo', `Cả combo (${peers.filter(styleable).length})`]);
  if (inRoom.length > 1 && (!inCombo || inRoom.length !== peers.filter(styleable).length)) opts.push(['room', `Cả phòng (${inRoom.length})`]);
  const curScope = opts.some(x => x[0] === styleScope) ? styleScope : (inCombo ? 'combo' : 'one');
  styleScope = curScope;
  const targets = () => (curScope === 'combo' ? peers : curScope === 'room' ? inRoom : [o]);
  return h('div.tk-style-box', {},
    h('div.tk-style-hd', {}, h('h4', {}, 'Đổi phong cách nhanh'), opts.length > 1 && h('div.tk-seg', { role: 'group', 'aria-label': 'Phạm vi đổi phong cách' }, opts.map(([v, t]) => h('button' + (curScope === v ? '.on' : ''), { type: 'button', 'aria-pressed': String(curScope === v), onclick: () => { styleScope = v; panel(); } }, t)))),
    h('div.tk-style-grid', { role: 'group', 'aria-label': '6 phong cách nội thất' }, C.stylePresets.map(p =>
      h('button.tk-style-btn', { type: 'button', title: p.sub, onclick: () => applyStylePreset(targets(), p) }, swatch2(p.swatches), h('span', {}, p.name.split('·')[0].trim()))
    ))
  );
}
const MOUNT_LABEL = {
  khoang: 'Tự khớp vào khoang trống tủ (tủ lạnh, máy rửa bát, máy giặt…)',
  lo: 'Tự khớp vào ô thiết bị trên tủ cột hoặc đặt trên mặt bàn',
  mat: 'Tự đặt lên mặt tủ / mặt đá và căn giữa khoang',
  'guong-lavabo': 'Tự áp tường và căn giữa phía trên tủ lavabo',
  'tren-bep': 'Tự căn thẳng tâm bếp từ và khớp đáy tủ bếp trên',
  tuong: 'Tự áp lưng sát tường / vách ngăn',
  tran: 'Tự áp sát cao độ trần phòng',
};
/** Thẻ gợi ý & nút khớp nhanh 1 chạm cho thiết bị / đồ vệ sinh vào tủ hoặc tường. */
function adaptCard(o) {
  const dec = C.decor.get(o.kind)?.item;
  if (!dec || POINTS.has(o.kind)) return null;
  const mount = dec.mount || 'san', acts = [];
  const match = (mount === 'khoang' || mount === 'lo') ? findCabinetMatch(o, { allowCarve: true }) : null;
  if (match?.kind === 'carve') {
    acts.push(h('button.primary', { type: 'button', onclick: () => carveBayFor(o, match) }, `Khoét khoang trống trong ${nameOf(match.q)} & khớp vào`));
  } else if (match?.kind === 'void' || match?.kind === 'device') {
    acts.push(h('button.primary', { type: 'button', onclick: () => { seatInMatch(o, match, { resize: true }); commit([o.id]); toast(`Đã khớp vừa khoang của ${nameOf(match.q)}.`, true); } }, `Khớp vừa kích thước khoang ${nameOf(match.q)}`));
  }
  if (o.kind === 'may-say') {
    const washer = S.d.objects.find(q => q !== o && q.id !== o.id && q.kind === 'may-giat' && q.z < 200 && Math.hypot(o.x - q.x, o.y - q.y) < 1600);
    if (washer && Math.abs(o.z - (washer.z + washer.h)) > 5) {
      acts.push(h('button', { type: 'button', onclick: () => { o.x = washer.x; o.y = washer.y; o.rot = washer.rot; o.z = washer.z + washer.h; commit([o.id]); toast('Đã xếp chồng máy sấy lên trên máy giặt.', true); } }, 'Xếp chồng lên máy giặt'));
    }
  }
  if (mount === 'tran') {
    acts.push(h('button', { type: 'button', onclick: () => { adaptPlacement(o); commit([o.id]); } }, 'Áp sát trần'));
  } else if (dec.wall || mount !== 'san') {
    acts.push(h('button', { type: 'button', onclick: () => { const sn = snap(S.d, o, o.x, o.y, { tol: 600, wall: !!dec.wall }); Object.assign(o, pos(sn)); adaptPlacement(o, { wall: sn.wall || null }); commit([o.id]); } }, 'Khớp vào tủ / tường'));
  }
  const desc = MOUNT_LABEL[mount];
  if (!desc && !acts.length) return null;
  return h('div.tk-wall', {},
    h('h4', {}, 'Đặt thích ứng'),
    desc && h('small.mute', {}, desc + ' · Giữ Shift khi kéo để đặt tự do.'),
    acts.length > 0 && h('div.tk-row', {}, acts)
  );
}
function objectPanel(o) {
  const p = isProduct(o) ? (C.product.get(o.product.id)?.product || o.product) : null, row = S.info?.objects[o.id], [gl, gr] = gaps(S.d, o), r = roomFor(S.d, o);
  const warns = (S.info?.warnings || []).filter(w => w.ids.includes(o.id)).map(w => w.text).concat(row?.notes || []);
  const quickBar = h('div.tk-pan-acts', {},
    h('button', { type: 'button', onclick: () => rotate(o, 90), title: 'Xoay 90° (R)' }, icon('turn'), 'Xoay'),
    h('button', { type: 'button', onclick: () => duplicate(o), title: 'Nhân bản (Ctrl+D)' }, icon('copy'), 'Nhân bản'),
    p && h('button', { type: 'button', onclick: () => fillWall(o), title: 'Kéo dài tới tường hoặc tủ hai bên' }, icon('wide'), 'Kín tường'),
    v3 && canOpenObj(o) && h('button' + (v3.isObjectOpen(o.id) ? '.on' : ''), { type: 'button', onclick: () => toggleOpenObj(o), title: 'Mở / đóng riêng cánh và ngăn kéo của tủ này (O)' }, icon('open'), v3.isObjectOpen(o.id) ? 'Đóng cánh' : 'Mở cánh'),
    v3 && h('button', { type: 'button', onclick: () => { if (flat()) setView('both'); v3.faceObject(o); }, title: 'Phóng cận cảnh 3D' }, icon('eye'), 'Cận cảnh'),
    h('button.danger', { type: 'button', onclick: () => remove(), title: 'Xoá (Delete)' }, icon('trash'), 'Xoá'));
  if (!p) {
    return [
      head(nameOf(o), [r?.name, S.sizable(o) && sizeText(o)].filter(Boolean).join(' · ')),
      warns.map(w => h('p.tk-warn', {}, w)),
      comboGroupBox(o),
      quickBar,
      adaptCard(o),
      S.sizable(o) && sizes(o, null),
      h('div.tk-3', {}, mm('Cách trái', gl, v => setGap(o, 0, v), { min: 0 }), mm('Cách phải', gr, v => setGap(o, 1, v), { min: 0 }), mm('Cách sàn', o.z, v => { o.z = v; }, { min: 0 })),
      !POINTS.has(o.kind) && colorPicker('Màu', C.finishes, o.color, v => { o.color = v; }),
      nameField(o, null),
    ];
  }
  const P = parts(o, p), hasCab = cabinet(o), hasBuild = !!(P.ends || P.build || craft.styled(o) || cornerPart(o));
  const tabsDef = [
    ['chung', 'Chung'],
    hasCab && ['khoang', 'Khoang'],
    hasBuild && ['cautao', 'Cấu tạo'],
    P.by && ['vattu', 'Vật tư'],
  ].filter(Boolean);
  if (!tabsDef.some(t => t[0] === objTab)) objTab = 'chung';
  const topEl = h('div.tk-pan-hd', {},
    head(nameOf(o), [r?.name, S.sizable(o) && sizeText(o)].filter(Boolean).join(' · ')),
    quickBar,
    warns.map(w => h('p.tk-warn', {}, w)),
    P.notes.map(n => h('div.tk-warn', {}, n.text, n.fix && h('button', { type: 'button', onclick: () => { n.fix(); commit(); } }, n.fixLabel)))
  );
  const tabStrip = h('div.tk-ptabs', { role: 'tablist', 'aria-label': 'Mục thông số tủ' }, tabsDef.map(([k, lbl]) =>
    h('button', {
      type: 'button', role: 'tab', id: 'tk-ptab-' + k, 'aria-selected': String(objTab === k),
      onclick: () => { objTab = k; closeColorPop(); panel(); }
    }, lbl, k === 'khoang' && S.bayOf(o) && h('i.tk-dot', { 'aria-hidden': 'true' }))
  ));
  let tabBody;
  if (objTab === 'khoang') {
    tabBody = [cabinPanel(o)];
  } else if (objTab === 'cautao') {
    tabBody = [
      P.ends && h('div.tk-wall', {}, h('h4', {}, P.ends.sum), P.ends.body()),
      craft.styleSection(o),
      P.build && h('details', { 'data-k': 'chia', open: true }, h('summary', {}, P.title), P.build()),
      cornerPanel(o),
    ];
  } else if (objTab === 'vattu') {
    tabBody = [
      craft.panelButton(o),
      P.mats?.(),
      h('div.tk-row', {},
        P.box && h('button', { type: 'button', onclick: () => keepAsProduct(o) }, 'Lưu tủ này thành mẫu'),
        P.reset && h('button.link', { type: 'button', onclick: P.reset }, 'Trả về mẫu gốc'))
    ];
  } else {
    tabBody = [
      comboGroupBox(o),
      S.sizable(o) && sizes(o, p),
      h('div.tk-3', {}, mm('Cách trái', gl, v => setGap(o, 0, v), { min: 0 }), mm('Cách phải', gr, v => setGap(o, 1, v), { min: 0 }), mm('Cách sàn', o.z, v => { o.z = v; }, { min: 0 })),
      P.frontPicker?.(),
      P.bodyPicker?.(),
      hoodQuickBox(o),
      dishQuickBox(o),
      stylePresetBox(o),
      h('div.tk-checks', {},
        P.box && check('Có mặt đá phía trên', o.stone, v => { o.stone = v; }),
        P.box && o.stone && C.stoneProducts.length > 1 && select('Loại mặt đá', C.stoneProducts.map(x => [x[0], `${x[1]} (${fmt(x[2])} đ/md)`]), o.stone_id || '', v => { o.stone_id = v; }, 'Mặc định theo bảng giá'),
        check('Khách tự lo, không báo giá', o.skip, v => { o.skip = v; })),
      nameField(o, p),
    ];
  }
  const footEl = row && !o.skip ? h('div.tk-pan-foot', {},
    h('div.tk-cost', {},
      h('span', {}, `${row.qty} ${row.unit} × ${row.price} đ`), h('b', {}, row.amount + ' đ'),
      row.from_cost && h('small', {}, 'Tự tính từ giá vốn + lợi nhuận'),
      row.unit_cost && h('small.noibo' + (row.low ? '.lo' : ''), {}, `Giá vốn ${row.unit_cost} đ/${row.unit}${row.margin ? ` · Lãi ${row.margin}%` : ''}`),
      row.missing_cost && h('small.lo', {}, '⚠ Thiếu giá nhập vật tư nên chưa tính được giá vốn')),
    row.bom && bomDrawer(row.bom)
  ) : null;
  return { structured: true, tab: objTab, head: topEl, tabs: tabStrip, body: tabBody, foot: footEl };
}
/** Phụ kiện gắn thêm trực tiếp vào cấu tạo sản phẩm trong 3D. */
function extrasUI(o, s) {
  const list = s.extras || [], editEx = fn => { const q = (o.spec ||= copy(s)); q.extras = copy(q.extras || []); fn(q.extras); commit(); };
  return h('div.tk-ex', {},
    h('span', {}, 'Phụ kiện gắn thêm'),
    list.map((ex, i) => {
      const info = C.extras.find(e => e[0] === ex.hw), name = info ? info[1] : `⚠ ${ex.hw}`, unit = info ? info[2] : '';
      return h('div.tk-ex-row', {},
        h('span', {}, name, unit && h('small.mute', {}, ` (${unit})`)),
        h('button', { type: 'button', 'aria-label': 'Giảm', onclick: () => editEx(l => { if (l[i].qty > 1) l[i].qty--; else l.splice(i, 1); }) }, '−'),
        h('b', {}, String(ex.qty)),
        h('button', { type: 'button', 'aria-label': 'Tăng', onclick: () => editEx(l => { l[i].qty++; }) }, '+'),
        h('button.link', { type: 'button', 'aria-label': 'Xoá phụ kiện', onclick: () => editEx(l => { l.splice(i, 1); }) }, '×')
      );
    }),
    h('select', { 'aria-label': 'Thêm phụ kiện', onchange: e => { const hw = e.target.value; e.target.value = ''; if (!hw) return; editEx(l => { const cur = l.find(x => x.hw === hw); if (cur) cur.qty++; else l.push({ hw, qty: 1 }); }); } },
      h('option', { value: '' }, '+ Thêm phụ kiện gắn thêm…'),
      C.extras.map(([code, name, unit, price]) => h('option', { value: code }, `${name} — ${fmt(price)} đ/${unit}`)))
  );
}
const END_SHORT = { auto: 'Tự động', trong: 'Hồi trong', san: 'Chạm sàn', op: 'Ốp ván đôi' };
/** Quy cách hồi kết thúc trái / phải & nẹp lớn 45mm (ván đôi) cho tủ thùng. */
function endsUI(o, s) {
  const ends = endsOf(s), res = shape(o).lay?.ends || null;
  const frontEdge = s.front ? s.front_edge : s.edge;
  const wideId = C.edgeMeta?.[frontEdge]?.wide_id || '';
  const wideName = (wideId && C.edges.find(x => x[0] === wideId)?.[1]) || 'nẹp lớn 45mm (ván đôi)';
  const resolveSide = k => {
    const e = ends[k], cur = e.finish || 'auto';
    if (res?.[k]) return res[k];
    const eff = cur !== 'auto' ? cur : e.covered ? 'trong' : (s.top_rails && s.plinth > 0 ? 'san' : 'trong');
    return { finish: eff, label: C.endFinishes.find(x => x[0] === eff)?.[1] || END_SHORT[eff] || eff, wide: eff === 'op' && e.wide_edge !== false };
  };
  const r0 = resolveSide(0), r1 = resolveSide(1);
  const editEnd = (k, fn) => {
    const q = (o.spec ||= copy(s));
    if (q.ends?.length !== 2) q.ends = endsOf(q).map(copy);
    fn(q.ends[k]);
    commit();
  };
  const sideCard = k => {
    const e = ends[k], r = k ? r1 : r0, cur = e.finish || 'auto';
    const isRound = !(s.sliding > 0) && (k === 0 ? s.cabins?.[0]?.tip?.side === 1 : s.cabins?.at(-1)?.tip?.side === 2);
    const isJoined = !!(e.blind || e.butt);
    const exposed = !isRound && !isJoined && !e.covered;
    const tag = isRound ? 'Đầu kệ bo' : isJoined ? 'Ghép góc' : e.covered ? 'Giáp tường / tủ' : 'Lộ ra ngoài';
    const wideOn = e.wide_edge !== false;
    return h('div.tk-end-card', {},
      h('div.tk-end-head', {}, h('b', {}, k ? 'Đầu phải' : 'Đầu trái'), h('span.tk-end-tag' + (exposed ? '.open' : ''), {}, tag)),
      (isRound || isJoined)
        ? h('small.mute', {}, isRound ? 'Đầu này đang dùng kệ bo/vát góc.' : 'Đầu này đang ghép vuông góc với tủ khác.')
        : [
          h('select', { 'aria-label': k ? 'Hồi đầu phải' : 'Hồi đầu trái', 'data-f': 'end' + k, onchange: ev => editEnd(k, q => { q.finish = ev.target.value; }) },
            C.endFinishes.map(([v, t]) => h('option', { value: v, selected: v === cur }, t))),
          cur === 'auto' && h('small.mute', {}, `Thực tế: ${r.label}${r.finish === 'op' && r.wide ? ' · nẹp 45mm' : ''}`),
          (cur === 'op' || r.finish === 'op') && check(`Chập ván đôi dùng ${wideName}`, wideOn, v => editEnd(k, q => { q.wide_edge = v; })),
        ]);
  };
  const sum = `Hồi kết thúc: Trái ${END_SHORT[r0.finish] || r0.finish} · Phải ${END_SHORT[r1.finish] || r1.finish}`;
  const openDef = ends.some(e => e.finish && e.finish !== 'auto') || (s.top_rails && s.plinth > 0 && ends.some(e => !e.covered && !e.blind && !e.butt));
  return { sum, openDef, body: () => h('div.tk-ends', {}, sideCard(0), sideCard(1)) };
}
/** Các phần chỉnh được của một sản phẩm, dùng chung cho bảng thông số và menu chuột phải. */
function parts(o, p) {
  const s = specOf(o), by = p.cost_mode === 'boctach', edit = f => v => { if (!o.spec) o.spec = copy(s); f(o.spec, v); };
  const corner = by && s.shape === 'goc', box = by && (s.shape === 'thung' || corner), wall = by && s.shape === 'vach', altar = by && s.shape === 'bantho';
  const lua = box && !corner && s.sliding > 0, mine = box && !corner && s.cabins?.length > 0;
  const ws = s.wall_style || 'tv-da', as = s.altar_style || 'dung';
  const twoTone = wall && TWO_TONE_WALL.has(ws);
  const slide = edit((q, v) => { q.sliding = v === 1 ? (s.sliding > 1 ? 0 : 2) : v; if (q.sliding) { q.slider ||= C.sliders[0]?.[0] || ''; q.track ||= C.tracks[0]?.[0] || ''; } });
  const set = k => edit((q, v) => { q[k] = v; });
  const setBoard = (bk, ek) => edit((q, v) => {
    const prevDef = C.boardMeta?.[q[bk]]?.default_edge || '';
    q[bk] = v;
    const nextDef = C.boardMeta?.[v]?.default_edge || '';
    if (nextDef && (!q[ek] || q[ek] === prevDef) && C.edges.some(e => e[0] === nextDef)) q[ek] = nextDef;
  });
  const setPlan = edit((q, v) => {
    q.plan = v;
    const ch = C.bindings?.corner_hinge || C.cornerHinge || 'bl-goc', dh = C.bindings?.diag_hinge || C.diagHinge || 'bl-45';
    if (v === 'cheo' && q.hinge === ch && C.hinges.some(x => x[0] === dh)) q.hinge = dh;
    else if (v !== 'cheo' && q.hinge === dh && C.hinges.some(x => x[0] === ch)) q.hinge = ch;
  });
  const pickColor = (slot, v) => {
    const rid = resolveColor(v);
    if (slot === 0) { o.color = rid; lastColor.color = rid; } else { o.color2 = rid; lastColor.color2 = rid; }
    const cm = C.colorMeta?.[rid];
    if (!cm) return;
    const bk = slot === 0 ? 'front' : 'carcass', ek = slot === 0 ? 'front_edge' : 'edge';
    const curBoard = s[bk];
    const nextBoard = resolveBoardForColor(cm, curBoard, slot === 0 ? s.style : '');
    if (nextBoard) {
      const q = (o.spec ||= copy(s));
      q[bk] = nextBoard;
      q[ek] = edgeForBoardColor(nextBoard, cm, q[ek]);
      if (cm.board || nextBoard !== curBoard) {
        toast(`Đã chọn ${cm.display}${cm.price ? ` (${fmt(cm.price)} đ)` : ''}`, true);
      }
    } else if (cm.edge && curBoard && !C.boardMeta?.[curBoard]?.glass && !(slot === 0 && C.milled?.includes(s.style) && C.boardMeta?.[curBoard]?.surface === 'son') && (cm.board === curBoard || (!cm.board && (!COATED_SURFACES.has(String(cm.surface || '').trim().toLowerCase()) || C.boardMeta?.[curBoard]?.surface === String(cm.surface || '').trim().toLowerCase()))) && C.edges.some(e => e[0] === cm.edge)) {
      const q = (o.spec ||= copy(s));
      q[ek] = cm.edge;
    }
  };
  const frontLbl = box ? 'Màu cánh / mặt ngoài' : altar ? 'Màu gỗ bàn thờ / tủ thờ' : wall ? 'Màu gỗ / mặt chính' : 'Màu mặt ngoài';
  const bodyLbl = wall ? (ws === 'tv-da' ? 'Màu đá vân mây' : ws === 'dau-giuong' ? 'Màu nỉ / da bọc' : ws === 'be-tong' ? 'Màu bê tông / đá xám' : 'Màu mảng nhấn / hốc kệ') : 'Màu thùng';
  const room = roomFor(S.d, o);
  const loban = as === 'treo' ? [[610, '610'], [810, '810'], [890, '890'], [1070, '1070']] : [[890, '890'], [1070, '1070'], [1270, '1270'], [1530, '1530']];
  const wallBuild = () => [
    C.wallStyles?.length > 0 && select('Kiểu vách ốp / ngăn', C.wallStyles, ws, edit((q, v) => {
      q.wall_style = v;
      if (v === 'ngan-cnc' && !q.plinth) q.plinth = 480;
      if (v === 'dau-giuong' && q.plinth < 500) q.plinth = 1150;
      if (v === 'phao-chi' && q.plinth < 400) q.plinth = 900;
      const [c1, c2] = defColors({ id: o.product?.id, spec: { shape: 'vach', wall_style: v } });
      if (TWO_TONE_WALL.has(v)) o.color2 = c2;
      if (!o.color) o.color = c1;
      syncSpecForColors(o);
    })),
    count('Số ô / nhịp / tầng đợt', s.modules, 10, set('modules'), 'tự chia'),
    ['dau-giuong', 'phao-chi', 'ngan-cnc'].includes(ws) && mm(
      ws === 'dau-giuong' ? 'Cao mảng bọc nỉ' : ws === 'phao-chi' ? 'Cao phào phân tầng' : 'Cao bệ tủ (0 = kịch sàn)',
      s.plinth, set('plinth'), { min: 0, max: 1600 }
    ),
    h('div.tk-checks', {}, check('Đèn LED hắt sáng vách', !!s.led, set('led'))),
    room && h('div.tk-row', {},
      h('button', { type: 'button', onclick: () => { o.z = 0; o.h = room.h; commit([o.id]); toast(`Đã kéo vách cao kịch trần ${fmt(room.h)} mm`, true); } }, `Cao kịch trần (${fmt(room.h)} mm)`),
      ws === 'cua-an' && v3 && h('button' + (v3.isObjectOpen(o.id) ? '.on' : ''), { type: 'button', onclick: () => toggleOpenObj(o) }, v3.isObjectOpen(o.id) ? 'Đóng cửa ẩn' : 'Thử mở cửa ẩn 3D')
    ),
  ];
  const altarBuild = () => [
    C.altarStyles?.length > 0 && select('Kiểu bàn thờ / tủ thờ', C.altarStyles, as, edit((q, v) => {
      q.altar_style = v;
      if (v === 'treo') { o.w = 890; o.d = 480; o.h = 340; o.z = 1950; q.wall_mount = true; q.led = true; }
      else if (v === 'dung') { o.w = 1270; o.d = 610; o.h = 1270; o.z = 0; q.wall_mount = false; }
      else { o.w = 1270; o.d = 610; o.h = 1270; o.z = 0; q.plinth = 100; q.wall_mount = false; }
    })),
    labelled('Bề rộng chuẩn thước Lỗ Ban (mm)', chips('Thước Lỗ Ban', loban, o.w, v => { o.w = Number(v); })),
    as === 'tu-tho' && mm('Chân đế cao', s.plinth || 100, set('plinth'), { min: 60, max: 220 }),
    as === 'tu-tho' && C.styles?.length > 0 && select('Kiểu cánh tủ thờ', C.styles, s.style || 'khung', set('style')),
    as === 'tu-tho' && C.pulls?.length > 0 && select('Kiểu tay nắm', C.pulls, s.pull || 'num', set('pull')),
    as === 'tu-tho' && C.pullPositions?.length > 0 && !['khong', 'nhan'].includes(s.pull || 'num') && select('Vị trí đặt tay nắm', C.pullPositions, s.pull_pos || 'tu-dong', set('pull_pos')),
    h('div.tk-checks', {}, check('Kèm tấm chống ám khói trần CNC', !!s.led, set('led'))),
    v3 && h('div.tk-row', {},
      h('button' + (v3.isObjectOpen(o.id) ? '.on' : ''), { type: 'button', onclick: () => toggleOpenObj(o) }, v3.isObjectOpen(o.id) ? 'Đóng ngăn kéo / bàn cơm' : as === 'dung' ? 'Kéo bàn cơm ra 3D' : 'Mở khay & cánh 3D')
    ),
  ];
  return {
    by, box, s, notes: mismatch(o, s, by),
    openFront: by && s.front ? rect => openColorPop(null, frontLbl, C.finishes, o.color, v => pickColor(0, v), { rect }) : null,
    openBody: (box || twoTone) ? rect => openColorPop(null, bodyLbl, C.finishes, o.color2, v => pickColor(1, v), { rect }) : null,
    frontPicker: by && s.front ? () => colorPicker(frontLbl, C.finishes, o.color, v => pickColor(0, v)) : null,
    bodyPicker: (box || twoTone) ? () => colorPicker(bodyLbl, C.finishes, o.color2, v => pickColor(1, v)) : null,
    ends: box && !corner ? endsUI(o, s) : null,
    title: wall ? 'Cấu tạo vách ốp / ngăn' : altar ? 'Cấu tạo bàn thờ / tủ thờ' : corner ? 'Cấu tạo tủ góc' : mine ? 'Phào chân, đèn LED, tầng kịch trần' : 'Chia nhanh theo số lượng',
    build: wall ? wallBuild : altar ? altarBuild : box ? () => [corner ? mm('Sâu thân tủ (cả cánh)', arm(o), set('arm'), { min: 200, max: Math.min(o.w, o.d) - 150 }) : [count('Cánh lùa', s.sliding, 8, slide, 'không, cánh mở'), !mine && count('Số khoang', s.modules, 12, set('modules'), 'tự chia'),
        !lua && !mine && [count('Khoang ngăn kéo', s.drawer_modules, 12, set('drawer_modules')), count('Ngăn kéo mỗi khoang', s.drawers_per_module, 8, set('drawers_per_module')), count('Khoang hở', s.open_modules, 12, set('open_modules'))], !mine && count('Ngăn kéo âm', s.inner_drawers, 20, set('inner_drawers'))],
      !mine && count('Số đợt' + (corner ? '' : ' mỗi khoang'), s.shelves, 12, set('shelves')), !corner && !lua && !mine && count('Cánh mỗi khoang', s.doors_per_module, 2, set('doors_per_module'), 'tự chọn'),
      corner && count('Tấm che hồi', s.end_panels, 2, set('end_panels')),
      h('div.tk-2', {}, mm('Phào chân', s.plinth, set('plinth'), { min: 0, max: 500 }), mm('Tầng kịch trần', s.upper_h, set('upper_h'), { min: 0, max: 2400 })),
      corner && labelled('Mặt bằng tủ góc', chips('Mặt bằng tủ góc', [['l', 'Chữ L'], ['cheo', 'Vát chéo']], s.plan || 'l', setPlan)),
      h('div.tk-checks', {},
        check('Nóc dùng thanh giằng (có mặt đá)', !!s.top_rails, set('top_rails')),
        !corner && check('Dán cạnh 4 mặt cả thùng', !!s.band_all, set('band_all')),
        check('Tủ treo tường (tự tính bát treo)', !!s.wall_mount, set('wall_mount')),
        check('Đèn LED thanh trong tủ', !!s.led, set('led'))),
      !corner && check('Tủ âm tường, có nẹp viền quanh hốc', s.recess > 0, v => { set('recess')(v ? 40 : 0); if (v) Object.assign(o, pos(snap(S.d, o, o.x, o.y, { tol: 1, wall: true }))); }), !corner && s.recess > 0 && mm('Bề rộng nẹp viền', s.recess, set('recess'), { min: 15, max: 300 })] : null,
    mats: by ? () => [
      (box || wall || altar) && select(wall ? 'Ván cốt / hốc kệ' : 'Ván thùng', C.boards, s.carcass, setBoard('carcass', 'edge')),
      s.shape !== 'tudo' && select(box ? 'Ván cánh' : altar ? 'Ván chính / mặt bàn thờ' : 'Ván ốp chính', C.boards, s.front, setBoard('front', 'front_edge'), box ? 'Không có cánh' : undefined),
      (box || altar || (wall && ['giat-cap', 'ngan-cnc'].includes(ws))) && select('Ván hậu', C.boards, s.back, set('back'), 'Không có hậu'),
      s.shape !== 'tamphang' && C.edges.length > 0 && select(box ? 'Nẹp thùng' : 'Nẹp ván phụ', C.edges, s.edge, set('edge')),
      s.shape !== 'tudo' && s.front && C.edges.length > 0 && select(box ? 'Nẹp cánh' : 'Nẹp dán cạnh chính', C.edges, s.front_edge, set('front_edge')),
      lua && select('Bộ cánh lùa', C.sliders, s.slider, set('slider'), 'Không'),
      lua && select('Ray cánh lùa', C.tracks, s.track, set('track'), 'Không'),
      (box && !lua || (altar && as === 'tu-tho')) && select(corner ? 'Bản lề góc' : 'Bản lề', C.hinges, s.hinge, set('hinge'), 'Không'),
      ((box && !corner) || (altar && as !== 'dung') || (wall && ws === 'ngan-cnc' && s.plinth >= 180)) && select('Ray ngăn kéo', C.slides, s.slide, set('slide'), 'Không'),
      (box || (altar && as === 'tu-tho') || (wall && ws === 'ngan-cnc' && s.plinth >= 180)) && select('Tay nắm', C.handles, s.handle, set('handle'), 'Không'),
      box && C.legs?.length > 0 && select('Chân tủ', C.legs, s.leg || '', set('leg'), 'Không'),
      extrasUI(o, s),
    ] : null,
    reset: o.spec ? () => { o.spec = null; syncSpecForColors(o); S.bay = null; commit([o.id]); } : null,
  };
}
function bomDrawer(bom) {
  return h('details.tk-bom', { 'data-k': 'bom' },
    h('summary', {}, `Bóc tách vật tư (${bom.parts} tấm)`),
    h('div.tk-bom-list', {},
      bom.groups.map(([g, sum]) => h('div.tk-bom-g', {},
        h('div.tk-bom-gh', {}, h('span', {}, g), h('b.noibo', {}, sum + ' đ')),
        bom.lines.filter(l => l.group === g).map(l => h('div.tk-bom-l', {},
          h('span', {}, h('b', {}, l.label), l.detail && h('small', {}, l.detail)),
          h('span.noibo', {}, l.amount)
        ))
      )),
      h('div.tk-bom-tot.noibo', {}, h('span', {}, 'Giá vốn 1 chiếc'), h('b', {}, bom.total + ' đ'))
    )
  );
}
// ------------------------------------------------------------- Ghép góc, chia khoang
function cornerPart(o) {
  const list = boxed(o) ? J.joints(S.d, o).filter((r, i, l) => l.findIndex(q => q.other === r.other) === i) : [], redo = (...q) => commit([o.id, ...q.map(x => x.id)]); if (!list.length) return null;
  const done = (ok, r, msg) => { if (!ok) { toast(msg); return; } redo(r.other); };
  const good = !o.solo && list.every(r => r.ok && !r.other.solo && (r.type !== 'run' || r.fits));
  return { good, title: good ? `Đã ghép góc với ${list.map(r => nameOf(r.other)).join(', ')}` : 'Góc giao với tủ khác', body: () => [
    list.map(r => {
      const off = o.solo || r.other.solo, name = nameOf(r.other), lack = r.type === 'run' && !r.fits;
      return h('div.tk-goc', {}, h('p' + (r.ok && !off ? '.mute' : '.tk-warn'), {}, off ? `Đang tắt ghép góc với ${name}.` : r.type === 'tall' ? `${nameOf(r.a)} cao hơn hẳn nên cánh bị ${nameOf(r.b)} chắn phần dưới. Hãy cho dãy thấp chạy suốt vào góc.` : lack ? `${r.runs ? 'Tủ này' : name} chạy vào góc nhưng chỉ dài ${fmt(r.a.w)} mm, cần ít nhất ${fmt(r.need)} mm để có cánh lấy đồ trong góc.` : !r.ok ? `Chưa ghép góc với ${name}: cánh có thể vướng nhau.` : r.type === 'corner' ? `Chạm góc với ${name}, hai bên đã có nẹp bù.` : r.runs ? `Chạy suốt vào góc, khuất ${fmt(r.cover)} mm sau ${name}.` : `Đâm vào mặt trước ${name}, có nẹp bù.`),
        h('div.tk-row', {}, !off && !r.ok && !lack && r.type !== 'tall' && h('button.primary', { onclick: () => redo(r.other) }, 'Ghép góc'),
          !off && lack && h('button.primary', { onclick: () => done(J.widen(S.d, r), r, 'Không còn chỗ để nới; hãy đổi dãy chạy suốt hoặc dùng tủ góc liền khối') }, `Nới tới ${fmt(r.need)} mm`),
          !off && r.type !== 'corner' && h('button' + (r.type === 'tall' ? '.primary' : ''), { onclick: () => done(J.swap(S.d, r), r, 'Dãy đang chạy suốt quá ngắn để đổi') }, 'Đổi dãy chạy suốt'),
          !off && r.type === 'run' && cornerCard(r.a) && h('button', { onclick: () => useCorner(r) }, 'Dùng tủ góc chữ L')));
    }),
    !o.solo && h('div.tk-2', {}, mm('Nẹp bù ở góc', o.trim || TRIM, v => { o.trim = v === TRIM ? 0 : v; }, { min: 15, max: 300 })),
    check('Tự ghép góc với tủ vuông góc', !o.solo, v => { o.solo = !v; })] };
}
function cornerPanel(o) { const c = cornerPart(o); return c && h('details.tk-ghep', { 'data-k': 'goc' + c.good, open: !c.good }, h('summary', {}, c.title), c.body()); }
/** Mẫu tủ góc liền khối hợp với tủ `a`: cùng loại treo hoặc đặt sàn, cao gần nhất. */
const cornerCard = a => (specOf(a).front ? C.products.filter(c => c.product.spec.shape === 'goc' && c.product.spec.plan !== 'cheo' && c.product.cost_mode === 'boctach' && (c.product.elev > 1000) === (a.z > 1000) && Math.abs(c.product.h - a.h) < 500).sort((p, q) => Math.abs(p.product.h - a.h) - Math.abs(q.product.h - a.h))[0] : null);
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
const editBays = o => f => () => { const c = own(o); if (!c) return; if (f(c) === false) return; commit(); };
/** Khoang đang chọn không được vượt quá số khoang, số ô hiện có. */
const fixBay = (lay, sel) => { sel.i = Math.min(sel.i, lay.bays.length - 1); sel.t = Math.min(sel.t, lay.tiers.length - 1); sel.z = Math.max(0, Math.min(sel.z, lay.bays[sel.i].tiers[sel.t].length - 1)); };
/** Tìm khoang phù hợp nhất để đặt máy hút mùi: ưu tiên khoang đang là hút mùi, sau đó khoang thẳng tâm bếp từ bên dưới, cuối cùng khoang giữa. */
function defaultHoodBay(o, lay) {
  if (!lay?.bays?.length) return 0;
  const cur = lay.bays.findIndex(b => b.cabin.hood && b.cabin.hood !== 'khong');
  if (cur >= 0) return cur;
  const hob = S.d.objects.find(q => q !== o && q.id !== o.id && q.kind === 'bep-tu' && sameFacing(q, o) && Math.abs(toLocal(q, o.x, o.y)[1]) < 550);
  if (hob) {
    const lx = toLocal(o, hob.x, hob.y)[0] + o.w / 2;
    const hit = lay.bays.findIndex(b => lx >= b.x - 40 && lx <= b.x + b.w + 40);
    if (hit >= 0) return hit;
  }
  return Math.floor(lay.bays.length / 2);
}
/** Chuyển 1 khoang bất kỳ của tủ bếp trên thành khoang lắp máy hút mùi (01–06) hoặc trả về khoang thường. */
function setBayHood(o, idx, code, wantWidth = 0) {
  const r = own(o);
  if (!r || !r[idx]) return false;
  const hs = code || 'khong';
  r[idx].hood = hs;
  if (hs !== 'khong') {
    r[idx].dish = 'khong';
    r[idx].void = false;
    r[idx].repeat = false;
    const liftStyle = hs === 'chu-t' || hs === 'kinh-vat';
    if (!r[idx].zones?.length) r[idx].zones = [zone(liftStyle ? 'nang' : 'canh', { n: liftStyle ? 1 : 2 })];
    else if (liftStyle && r[idx].zones[0].kind !== 'nang') r[idx].zones[0] = { ...r[idx].zones[0], kind: 'nang', n: 1 };
    else if (!liftStyle && r[idx].zones[0].kind === 'nang') r[idx].zones[0] = { ...r[idx].zones[0], kind: 'canh', n: 2 };
    if (hs === 'ke-led') o.spec.led = true;
    if (wantWidth > 0) {
      if (r.length === 1) { r[0].w = 0; resize(o, 'r', wantWidth); }
      else {
        const sum = layOf(o)?.lay?.bays?.reduce((a, x) => a + x.w, 0) || o.w;
        if (wantWidth <= sum - (r.length - 1) * MIN_CABIN) {
          r[idx].w = wantWidth;
          if (r.every(x => x.w)) r[idx + 1 < r.length ? idx + 1 : idx - 1].w = 0;
        }
      }
    }
    S.bay = { id: o.id, i: idx, t: 0, z: 0 };
  }
  return true;
}
/** Tìm khoang phù hợp nhất để đặt giá bát 2 tầng nâng hạ: ưu tiên khoang đang là giá bát, sau đó khoang thẳng tâm chậu rửa bên dưới, cuối cùng khoang không phải hút mùi. */
function defaultDishBay(o, lay) {
  if (!lay?.bays?.length) return 0;
  const cur = lay.bays.findIndex(b => b.cabin.dish && b.cabin.dish !== 'khong');
  if (cur >= 0) return cur;
  const sink = S.d.objects.find(q => q !== o && q.id !== o.id && (q.kind === 'chau' || q.kind === 'chau-don') && sameFacing(q, o) && Math.abs(toLocal(q, o.x, o.y)[1]) < 550);
  if (sink) {
    const lx = toLocal(o, sink.x, sink.y)[0] + o.w / 2;
    const hit = lay.bays.findIndex(b => lx >= b.x - 40 && lx <= b.x + b.w + 40);
    if (hit >= 0) return hit;
  }
  const free = lay.bays.findIndex(b => !b.cabin.hood || b.cabin.hood === 'khong');
  return free >= 0 ? free : 0;
}
/** Chuyển 1 khoang bất kỳ của tủ bếp trên thành khoang giá bát đũa 2 tầng nâng hạ (kèm tay nâng Blum / thủy lực) hoặc trả về khoang thường. */
function setBayDish(o, idx, code, wantWidth = 0) {
  const r = own(o);
  if (!r || !r[idx]) return false;
  const ds = code || 'khong';
  r[idx].dish = ds;
  if (ds !== 'khong') {
    r[idx].hood = 'khong';
    r[idx].void = false;
    r[idx].repeat = false;
    const isSwing = ds === 'nh-canh-mo';
    const zk = isSwing ? 'canh' : 'nang', zn = isSwing ? 2 : 1;
    if (!r[idx].zones?.length) r[idx].zones = [zone(zk, { n: zn })];
    else r[idx].zones[0] = { ...r[idx].zones[0], kind: zk, n: zn, shelves: 0 };
    if (wantWidth > 0) {
      if (r.length === 1) { r[0].w = 0; resize(o, 'r', wantWidth); }
      else {
        const sum = layOf(o)?.lay?.bays?.reduce((a, x) => a + x.w, 0) || o.w;
        if (wantWidth <= sum - (r.length - 1) * MIN_CABIN) {
          r[idx].w = wantWidth;
          if (r.every(x => x.w)) r[idx + 1 < r.length ? idx + 1 : idx - 1].w = 0;
        }
      }
    }
    S.bay = { id: o.id, i: idx, t: 0, z: 0 };
  }
  return true;
}
/** Tóm tắt phụ kiện đi kèm đã tự cộng vào báo giá của khoang giá bát 2 tầng. */
function dishHwNote(code) {
  if (!code || code === 'khong') return '';
  const rackId = code === 'cd-blum-hf' ? 'gia-bat' : 'gia-bat-nh';
  const liftId = (code === 'nh-blum-hf' || code === 'cd-blum-hf') ? 'tay-nang-blum'
    : code === 'nh-blum-hk' ? 'tay-nang-blum-hk'
    : code === 'nh-thuy-luc' ? (C.bindings?.lift || 'tay-nang') : '';
  const items = [rackId, liftId].filter(Boolean).map(id => {
    const ex = C.extras.find(e => e[0] === id);
    return ex ? `${ex[1]} (${fmt(ex[3])} đ)` : C.hwMap?.get(id) || id;
  });
  return items.length ? `Đã gồm sẵn trong báo giá: ${items.join(' + ')}` : '';
}
/** Khối chuyển đổi nhanh tủ bếp trên / khoang tủ sang kiểu khoang máy hút mùi (01–06) ngay trên tab Chung. */
function hoodQuickBox(o) {
  const s = specOf(o), p = o.product;
  if (!p || p.cost_mode !== 'boctach' || s.shape !== 'thung' || s.sliding > 0 || !C.hoodStyles?.length) return null;
  const hasHood = (s.cabins || []).some(c => c.hood && c.hood !== 'khong');
  const isUpper = !!(s.wall_mount || o.z >= 1000 || (p.group === 'Tủ bếp' && o.d <= 460));
  if (!isUpper && !hasHood) return null;
  const L = layOf(o), lay = L?.lay;
  if (!lay?.bays?.length) return null;
  const sel = S.bayOf(o);
  const idx = sel ? Math.min(sel.i, lay.bays.length - 1) : defaultHoodBay(o, lay);
  const bay = lay.bays[idx], cur = bay.cabin.hood || 'khong', active = cur !== 'khong';
  const setW = w => {
    const r = own(o);
    if (!r) return false;
    if (r.length === 1) { r[0].w = 0; resize(o, 'r', w); }
    else {
      const sum = lay.bays.reduce((a, x) => a + x.w, 0);
      if (w > sum - (r.length - 1) * MIN_CABIN) { toast(`Khoang hút mùi rộng nhất ${fmt(sum - (r.length - 1) * MIN_CABIN)} mm`); return false; }
      r[idx].w = w;
      if (r.every(x => x.w)) r[idx + 1 < r.length ? idx + 1 : idx - 1].w = 0;
    }
  };
  return h('div.tk-wall', { 'data-k': 'hood-quick' },
    h('h4', {}, active ? 'Khoang máy hút mùi (đang bật)' : 'Đổi sang tủ khoang máy hút mùi'),
    lay.bays.length > 1 && h('label.f', {}, h('span', {}, 'Áp dụng cho khoang'), h('select', {
      'data-f': 'hood-bay-pick',
      onchange: e => { S.bay = { id: o.id, i: Number(e.target.value), t: 0, z: 0 }; panel(); paint(); }
    }, lay.bays.map((b, i) => h('option', { value: String(i), selected: i === idx }, `Khoang ${i + 1} (${fmt(b.w)} mm)${b.cabin.hood && b.cabin.hood !== 'khong' ? ' · Hút mùi' : ''}`)))),
    select('Kiểu tủ máy hút mùi', C.hoodStyles, cur, v => {
      if (setBayHood(o, idx, v)) {
        const lbl = C.hoodStyles.find(x => x[0] === v)?.[1] || v;
        toast(v === 'khong' ? `Đã trả khoang ${idx + 1} về khoang tủ thường` : `Đã chuyển khoang ${idx + 1} sang ${lbl}`, true);
      }
    }),
    active && [
      labelled('Rộng khoang hút mùi chuẩn (mm)', chips('Rộng khoang hút mùi', [[700, '700'], [800, '800'], [900, '900']], bay.w, v => setW(Number(v)))),
      check('Hiện mô hình máy hút mùi 3D minh hoạ', !bay.cabin.hide_hood, v => { const r = own(o); if (r && r[idx]) r[idx].hide_hood = !v; }),
    ]);
}
/** Khối chuyển đổi nhanh khoang tủ bếp trên sang khoang giá bát đũa 2 tầng nâng hạ (kèm sẵn tay nâng Blum / giá bát inox 304). */
function dishQuickBox(o) {
  const s = specOf(o), p = o.product;
  if (!p || p.cost_mode !== 'boctach' || s.shape !== 'thung' || s.sliding > 0 || !C.dishRacks?.length) return null;
  const hasDish = (s.cabins || []).some(c => c.dish && c.dish !== 'khong');
  const isUpper = !!(s.wall_mount || o.z >= 1000 || (p.group === 'Tủ bếp' && o.d <= 460));
  if (!isUpper && !hasDish) return null;
  const L = layOf(o), lay = L?.lay;
  if (!lay?.bays?.length) return null;
  const sel = S.bayOf(o);
  const idx = sel ? Math.min(sel.i, lay.bays.length - 1) : defaultDishBay(o, lay);
  const bay = lay.bays[idx], cur = bay.cabin.dish || 'khong', active = cur !== 'khong';
  const setW = w => {
    const r = own(o);
    if (!r) return false;
    if (r.length === 1) { r[0].w = 0; resize(o, 'r', w); }
    else {
      const sum = lay.bays.reduce((a, x) => a + x.w, 0);
      if (w > sum - (r.length - 1) * MIN_CABIN) { toast(`Khoang giá bát rộng nhất ${fmt(sum - (r.length - 1) * MIN_CABIN)} mm`); return false; }
      r[idx].w = w;
      if (r.every(x => x.w)) r[idx + 1 < r.length ? idx + 1 : idx - 1].w = 0;
    }
  };
  return h('div.tk-wall', { 'data-k': 'dish-quick' },
    h('h4', {}, active ? 'Khoang giá bát 2 tầng nâng hạ (đang bật)' : 'Đổi khoang sang giá bát 2 tầng nâng hạ'),
    lay.bays.length > 1 && h('label.f', {}, h('span', {}, 'Áp dụng cho khoang'), h('select', {
      'data-f': 'dish-bay-pick',
      onchange: e => { S.bay = { id: o.id, i: Number(e.target.value), t: 0, z: 0 }; panel(); paint(); }
    }, lay.bays.map((b, i) => h('option', { value: String(i), selected: i === idx }, `Khoang ${i + 1} (${fmt(b.w)} mm)${b.cabin.dish && b.cabin.dish !== 'khong' ? ' · Giá bát' : ''}`)))),
    select('Kiểu khoang giá bát & tay nâng', C.dishRacks, cur, v => {
      if (setBayDish(o, idx, v)) {
        const lbl = C.dishRacks.find(x => x[0] === v)?.[1] || v;
        toast(v === 'khong' ? `Đã trả khoang ${idx + 1} về khoang tủ thường` : `Đã chuyển khoang ${idx + 1} sang ${lbl}`, true);
      }
    }),
    active && [
      labelled('Rộng chuẩn khoang giá bát (mm)', chips('Rộng khoang giá bát', [[600, '600'], [700, '700'], [800, '800'], [900, '900']], bay.w, v => setW(Number(v)))),
      h('p.mute', {}, dishHwNote(cur)),
      v3 && h('div.tk-row', {}, h('button' + (v3.isObjectOpen(o.id) ? '.on' : ''), { type: 'button', onclick: () => toggleOpenObj(o) }, v3.isObjectOpen(o.id) ? 'Đóng cánh & thu giá bát' : 'Thử nâng cánh & hạ giá bát 3D')),
    ]);
}
function normalizeFixed(o, c) {
  const curLay = layOf(o)?.lay;
  if (!curLay || curLay.bays.length !== c.length || c.some(q => !q.w)) return;
  const fixedSum = c.reduce((a, q) => a + q.w, 0), laySum = curLay.bays.reduce((a, b) => a + b.w, 0);
  if (Math.abs(fixedSum - laySum) > 1) curLay.bays.forEach((b, k) => { c[k].w = b.w; });
}
function bayAct(o) {
  const act = {
    pick: (i, t, z) => { S.bay = { id: o.id, i, t, z }; panel(); paint(); }, drag,
    dim: i => { act.pick(i, 0, 0); setTimeout(() => { const f = panBox.querySelector('[data-f=rongkhoang]'); f?.focus(); f?.select(); }, 30); },
    width: (i, w, sum, v, e) => {
      const c = own(o); if (!c || !c[i] || !c[i + 1]) return;
      normalizeFixed(o, c);
      let x = clamp(step(w + v, e), MIN_CABIN, sum - MIN_CABIN);
      if (!e.shiftKey && Math.abs(x - sum / 2) < 12) x = Math.round(sum / 2);
      c[i].w = x; c[i + 1].w = sum - x;
    },
    moveBay: (origIdx, dx, e, st = {}) => {
      const c = own(o); if (!c || c.length < 2) return;
      if (!st.init) {
        const lay = layOf(o)?.lay;
        if (!lay || lay.bays.length !== c.length) return;
        normalizeFixed(o, c);
        st.init = true;
        st.cur = clamp(origIdx, 0, c.length - 1);
        st.ws = lay.bays.map(b => b.w);
        st.originDx = 0;
      }
      const n = c.length, cur = st.cur, rel = dx - st.originDx;
      const swapWith = targetIdx => {
        const [item] = c.splice(cur, 1);
        c.splice(targetIdx, 0, item);
        st.cur = targetIdx;
        st.originDx = dx;
        const layNow = layOf(o)?.lay;
        st.ws = layNow && layNow.bays.length === c.length ? layNow.bays.map(b => b.w) : c.map(q => q.w || MIN_CABIN);
        S.bay = { id: o.id, i: targetIdx, t: S.bay?.id === o.id ? S.bay.t : 0, z: S.bay?.id === o.id ? S.bay.z : 0 };
      };
      if (cur > 0 && cur < n - 1) {
        const L = cur - 1, R = cur + 1, wL = st.ws[L], wM = st.ws[cur], wR = st.ws[R], pair = wL + wR;
        const rawL = wL + rel;
        if (rawL < MIN_CABIN - 75) { c[L].w = MIN_CABIN; c[cur].w = wM; c[R].w = pair - MIN_CABIN; swapWith(L); return; }
        if (rawL > pair - MIN_CABIN + 75) { c[L].w = pair - MIN_CABIN; c[cur].w = wM; c[R].w = MIN_CABIN; swapWith(R); return; }
        let nextL = clamp(step(rawL, e), MIN_CABIN, pair - MIN_CABIN);
        if (!e.shiftKey && Math.abs(nextL - pair / 2) < 15) nextL = Math.round(pair / 2);
        c[L].w = nextL; c[cur].w = wM; c[R].w = pair - nextL;
        S.bay = { id: o.id, i: cur, t: S.bay?.id === o.id ? S.bay.t : 0, z: S.bay?.id === o.id ? S.bay.z : 0 };
      } else if (cur === 0 && rel > 70) {
        c[0].w = st.ws[0]; c[1].w = st.ws[1];
        swapWith(1);
      } else if (cur === n - 1 && rel < -70) {
        c[n - 2].w = st.ws[n - 2]; c[n - 1].w = st.ws[n - 1];
        swapWith(n - 2);
      }
    },
    height: (i, t, z, q, sum, v, e) => { const c = own(o); if (!c) return; const zs = c[i][t ? 'up' : 'zones'], x = clamp(step(q + v, e), MIN_ZONE, sum - MIN_ZONE); zs[z].h = x; if (zs[z + 1].h > 0 || !zs.some((r, k) => k !== z && !r.h)) zs[z + 1].h = sum - x; },
    shelf: (i, t, z, si, startY, dy, zoneH, e, st = {}) => {
      const c = own(o); if (!c || !c[i]) return;
      const list = c[i][t ? 'up' : 'zones'];
      if (!list.length) {
        const baseSlot = layOf(o)?.lay?.bays[i]?.tiers?.[t]?.[z];
        list.push(baseSlot ? copy(baseSlot.zone) : zone(specOf(o).front ? 'canh' : 'ho'));
      }
      const qz = list[z]; if (!qz) return;
      if (!st.ys) st.ys = shelfYsOf(qz, zoneH).slice();
      if (si < 0 || si >= st.ys.length) return;
      const minGap = 45;
      const lo = si > 0 ? st.ys[si - 1] + minGap : 40;
      const hi = si + 1 < st.ys.length ? st.ys[si + 1] - minGap : zoneH - 40;
      let ny = step(startY + dy, e);
      const evenY = Math.round(zoneH * (si + 1) / (st.ys.length + 1));
      if (!e.shiftKey && Math.abs(ny - evenY) < 12) ny = evenY;
      ny = lo <= hi ? clamp(ny, lo, hi) : clamp(ny, 25, Math.max(25, zoneH - 25));
      qz.shelf_ys = st.ys.map((v, k) => (k === si ? Math.round(ny) : Math.round(v)));
      qz.shelves = qz.shelf_ys.length;
    },
  };
  return act;
}
let bayPopEl = null;
function editBayWidth(o, idx, cx, cy) {
  bayPopEl?.remove(); bayPopEl = null;
  const lay = layOf(o)?.lay, b = lay?.bays[idx], n = lay?.bays.length || 0;
  if (!b) return;
  S.sel = { type: 'object', id: o.id }; S.bay = { id: o.id, i: idx, t: 0, z: 0 };
  panel(); paint();
  const inp = h('input', { type: 'text', inputmode: 'numeric', value: String(b.w), 'aria-label': `Bề rộng khoang ${idx + 1} (mm)` });
  const box = h('div.tk-pop.tk-bay-pop', {}, h('small', {}, `Khoang ${idx + 1}:`), inp, h('span', {}, 'mm'));
  document.body.append(box); bayPopEl = box;
  const bw = box.offsetWidth || 180;
  box.style.left = clamp(cx - bw / 2, 10, Math.max(10, innerWidth - bw - 10)) + 'px';
  box.style.top = clamp(cy - 44, 10, Math.max(10, innerHeight - 54)) + 'px';
  inp.focus(); inp.select();
  let done = false;
  const close = () => { if (done) return; done = true; box.remove(); if (bayPopEl === box) bayPopEl = null; };
  const apply = () => {
    if (done) return;
    const v = readMm(inp.value);
    close();
    if (!(v >= MIN_CABIN && v <= 12000)) { toast(`Bề rộng khoang phải từ ${MIN_CABIN} đến 12.000 mm`); return; }
    const r = own(o); if (!r || !r[idx]) return;
    if (n === 1) { r[0].w = 0; resize(o, 'r', o.w + v - b.w); commit(); return; }
    const sum = lay.bays.reduce((a, x) => a + x.w, 0), maxW = sum - (n - 1) * MIN_CABIN;
    if (v > maxW) { toast(`Rộng nhất ${fmt(maxW)} mm khi các khoang khác còn ${MIN_CABIN} mm`); return; }
    normalizeFixed(o, r);
    const adj = idx + 1 < n ? idx + 1 : idx - 1, delta = v - b.w;
    if (lay.bays[adj].w - delta >= MIN_CABIN) {
      r[idx].w = v;
      r[adj].w = lay.bays[adj].w - delta;
    } else {
      r[idx].w = v;
      if (r.every(x => x.w)) r[adj].w = 0;
    }
    commit();
  };
  inp.addEventListener('keydown', ev => { if (ev.key === 'Enter') { ev.preventDefault(); apply(); } else if (ev.key === 'Escape') { ev.preventDefault(); close(); } });
  inp.addEventListener('blur', apply);
}
function cabinPanel(o) {
  const L = layOf(o), s = specOf(o); if (!L) return h('p.mute', {}, 'Đang tính khoang tủ…'); const lay = L.lay; if (!lay.bays.length) return null;
  const n = lay.bays.length, sel = S.bayOf(o), lua = s.sliding > 0; if (sel) fixBay(lay, sel);
  const act = bayAct(o);
  const edit = editBays(o), W = root.classList.contains('rong') && innerWidth > 900 ? 508 : innerWidth > 1180 || innerWidth <= 900 ? 290 : 260;
  const near = merging(o), front = svg => { svg.addEventListener('contextmenu', e => { const z = e.target.dataset?.z; if (!z) return; e.preventDefault(); act.pick(...z.split('.').map(Number)); showMenu(e.clientX, e.clientY, null, 'khoang'); }); return svg; };
  return h('div.tk-tu', {},
    h('div.tk-head', {}, h('h4', {}, lua ? `Khoang trong (${s.sliding} cánh lùa), ${n} khoang` : `Mặt đứng, ${n} khoang`), innerWidth > 900 && h('button', { 'aria-pressed': String(wide), onclick: () => { wide = !wide; panel(); } }, wide ? 'Thu nhỏ' : 'Phóng to')),
    front(elevation(o, s, lay, sel, W, act)),
    sel ? bayTools(o, lay, sel, edit) : h('p.mute', {}, lua ? 'Bấm một khoang để chỉnh đợt, suốt treo, ngăn kéo âm và kéo tay nắm ↔ để dời khoang.' : 'Bấm một khoang để chỉnh. Kéo vạch hồi để đổi rộng · kéo tay nắm ↔ để dời cả khoang · kéo đợt lên/xuống trực tiếp.'),
    h('div.tk-row', {}, h('button', { onclick: edit(c => { const i = sel ? sel.i + 1 : c.length; if (c.length >= 40 || lay.bays.reduce((a, b) => a + b.w, 0) < (c.length + 1) * 200) { toast('Tủ không còn chỗ cho khoang mới, hãy kéo dài tủ trước'); return false; } c.splice(i, 0, sel ? copy(c[sel.i]) : cabin([zone('canh', { shelves: 1 })])); c[i].w = 0; if (c.every((q, k) => k === i || q.w)) c.forEach(q => { q.w = 0; }); S.bay = { id: o.id, i, t: 0, z: 0 }; }) }, '+ Khoang'),
      s.cabins?.some(c => c.w) && h('button', { onclick: edit(c => { c.forEach(q => { q.w = 0; }); }) }, 'Chia đều'),
      near && h('button', { title: `Gộp với ${nameOf(near.q)} thành một dãy`, onclick: () => merge(o, near) }, 'Gộp với tủ kề'),
      sel && n > 1 && !lua && h('button', { onclick: () => splitOff(o, lay, sel.i) }, 'Tách thành tủ rời')));
}
const SLIDE_PRESETS = [
  ['Treo áo', () => [zone('canh', { shelves: 1, rod: true })]],
  ['Treo + 2 ngăn âm', () => [zone('canh', { shelves: 1, rod: true, inner: 2 })]],
  ['Đợt gấp đồ', () => [zone('canh', { shelves: 5 })]],
  ['2 tầng treo', () => [zone('canh', { rod: true }), zone('canh', { rod: true })]],
  ['Hở / Trang trí', () => [zone('ho', { shelves: 3 })]],
];
const SLIDE_KINDS = [['canh', 'Khoang kín'], ['ho', 'Hở'], ['tb', 'Ô thiết bị']];
const parseNums = str => String(str || '').split(/[,;\s]+/).map(v => parseInt(v.trim(), 10)).filter(v => Number.isFinite(v) && v > 0);
function bayTools(o, lay, sel, edit) {
  const b = lay.bays[sel.i], c = b.cabin, n = lay.bays.length, slots = b.tiers[sel.t], q = slots[sel.z], z = q.zone, list = r => r[sel.i][sel.t ? 'up' : 'zones'], gone = c.void && !sel.t;
  const hoodCode = !sel.t && c.hood && c.hood !== 'khong' ? c.hood : '';
  const dishCode = !sel.t && !hoodCode && c.dish && c.dish !== 'khong' ? c.dish : '';
  const special = !!(hoodCode || dishCode);
  const s = specOf(o), lua = s.sliding > 0, tall = lay.tiers[sel.t] > 1500, t = lay.t || C.thick[s.carcass] || 17;
  const modZone = fn => { const r = own(o); if (!r) return; const l = list(r); if (!l.length) l.push(copy(z)); fn(l[sel.z]); };
  const set = (k, v) => edit(r => { const l = list(r); if (!l.length) l.push(copy(z)); l[sel.z][k] = v; })();
  const num = (label, k, max, zero) => count(label, z[k], max, v => modZone(qz => { qz[k] = v; }), zero), wide1 = z.n === 1 || (!z.n && b.w <= 600), rods = z.kind === 'canh' || z.kind === 'ho';
  const inW = Math.max(0, b.w - (lua ? t : 2 * t)), effD = c.depth > 0 ? c.depth : o.d;
  const presets = lua ? SLIDE_PRESETS : PRESETS.filter(p => !p[2] || tall).filter(p => p[0] !== '3 ngăn kéo' || !tall);
  const kinds = lua ? SLIDE_KINDS : hoodCode ? [['canh', 'Cánh mở'], ['nang', 'Cánh nâng']] : KINDS;
  const zExtras = z.extras || [];
  const hasAdv = !!(z.front_color || z.box_color || z.pull_pos || (z.shelf_ys || []).length || z.shelf_inset > 0 || (z.drawer_hs || []).length || z.slide || z.hinge || zExtras.length);
  const isMid = sel.i > 0 && sel.i < n - 1;
  const xFromLeft = Math.round(b.x - lay.bays[0].x);
  const wPrev = isMid ? lay.bays[sel.i - 1].w : 0, wNext = isMid ? lay.bays[sel.i + 1].w : 0, pairLR = wPrev + wNext;
  const setBayW = w => {
    const r = own(o); if (!r) return false;
    if (n === 1) { r[0].w = 0; resize(o, 'r', w); } else {
      const sum = lay.bays.reduce((a, x) => a + x.w, 0);
      if (w > sum - (n - 1) * MIN_CABIN) { toast(`Rộng nhất ${fmt(sum - (n - 1) * MIN_CABIN)} mm`); return false; }
      r[sel.i].w = w; if (r.every(x => x.w)) r[sel.i + 1 < n ? sel.i + 1 : sel.i - 1].w = 0;
    }
  };
  return h('div.tk-wall', { 'data-k': 'khoang' },
    h('div.tk-bay-hd', {}, h('h4', {}, `Khoang ${sel.i + 1}/${n}`), h('div.tk-row', {},
      h('button', { disabled: !sel.i, title: 'Đổi chỗ sang trái', 'aria-label': 'Đổi chỗ sang trái', onclick: edit(r => { r.splice(sel.i - 1, 0, ...r.splice(sel.i, 1)); S.bay.i--; }) }, '←'),
      h('button', { disabled: sel.i === n - 1, title: 'Đổi chỗ sang phải', 'aria-label': 'Đổi chỗ sang phải', onclick: edit(r => { r.splice(sel.i + 1, 0, ...r.splice(sel.i, 1)); S.bay.i++; }) }, '→'),
      h('button', { disabled: b.w < 2 * MIN_CABIN + 100, onclick: edit(r => { const half = Math.floor(b.w / 2), p = copy(r[sel.i]); r[sel.i].w = half; p.w = b.w - half; r.splice(sel.i + 1, 0, p); }) }, 'Chia đôi'),
      h('button.danger', { disabled: n < 2, onclick: edit(r => { r.splice(sel.i, 1); S.bay = null; }) }, 'Xoá'))),
    h('div.tk-zone-meta', {}, `Lọt lòng ~ ${fmt(inW)} × cao ${fmt(q.h)} × sâu ${fmt(effD)} mm`),
    h('div.tk-2', {}, mm('Bề rộng', b.w, v => { const r = own(o); if (!r) return false; const others = lay.bays.filter((_, i) => i !== sel.i), sum = lay.bays.reduce((a, x) => a + x.w, 0); if (n > 1 && v > sum - (n - 1) * MIN_CABIN) { toast(`Rộng nhất ${fmt(sum - (n - 1) * MIN_CABIN)} mm khi các khoang khác còn ${MIN_CABIN} mm`); return false; }
      r[sel.i].w = v; if (n === 1) { r[0].w = 0; resize(o, 'r', o.w + v - b.w); } else if (r.every(x => x.w)) { const k = others.length && r.findIndex((x, i) => i === (sel.i + 1 < n ? sel.i + 1 : sel.i - 1)); r[k].w = 0; } }, { min: MIN_CABIN, max: 12000, k: 'rongkhoang' }),
      s.cabins?.[sel.i]?.w > 0 ? h('button', { onclick: edit(r => { r[sel.i].w = 0; }) }, 'Để tự chia') : h('p.mute', {}, 'Đang tự chia')),
    isMid && h('div.tk-2', {},
      mm('Cách mép trái', xFromLeft, v => {
        const r = own(o); if (!r) return false;
        normalizeFixed(o, r);
        const minL = xFromLeft - (wPrev - MIN_CABIN), maxL = xFromLeft + (wNext - MIN_CABIN);
        const clamped = clamp(v, minL, maxL), nextPrev = wPrev + (clamped - xFromLeft);
        r[sel.i - 1].w = nextPrev; r[sel.i].w = b.w; r[sel.i + 1].w = pairLR - nextPrev;
      }, { min: Math.max(0, xFromLeft - (wPrev - MIN_CABIN)), max: xFromLeft + (wNext - MIN_CABIN), k: 'vitrikhoang' }),
      h('button', { type: 'button', title: 'Trượt khoang này ra giữa 2 khoang kề, tự co giãn đều 2 bên', onclick: edit(r => { normalizeFixed(o, r); const half = Math.round(pairLR / 2); r[sel.i - 1].w = half; r[sel.i].w = b.w; r[sel.i + 1].w = pairLR - half; }) }, 'Căn giữa 2 bên')),
    !lua && h('div.tk-2', {}, mm('Sâu khoang', effD, v => { const r = own(o); if (!r) return false; r[sel.i].depth = v === o.d ? 0 : v; }, { min: 150, max: o.d, k: 'saukhoang' }),
      c.depth > 0 ? h('button', { onclick: edit(r => { r[sel.i].depth = 0; }) }, 'Bằng tủ') : h('p.mute', {}, 'Theo chiều sâu tủ')),
    !special && check('Tự thêm/bớt khoang này khi kéo dài tủ', !!c.repeat, v => { const r = own(o); if (r) r[sel.i].repeat = v; }),
    !sel.t && !lua && !special && check('Khoang trống, không làm thùng (máy rửa bát, máy giặt…)', c.void, v => { const r = own(o); if (r) r[sel.i].void = v; }),
    !sel.t && !lua && !gone && !dishCode && C.hoodStyles?.length > 0 && [
      select('Kiểu khoang máy hút mùi', C.hoodStyles, hoodCode || 'khong', v => { setBayHood(o, sel.i, v); }),
      hoodCode && labelled('Rộng chuẩn máy hút mùi (mm)', chips('Rộng hút mùi', [[700, '700'], [800, '800'], [900, '900']], b.w, v => setBayW(Number(v)))),
      hoodCode && check('Hiện mô hình máy hút mùi 3D minh hoạ', !c.hide_hood, v => { const r = own(o); if (r && r[sel.i]) r[sel.i].hide_hood = !v; }),
    ],
    !sel.t && !lua && !gone && !hoodCode && C.dishRacks?.length > 0 && [
      select('Khoang giá bát 2 tầng nâng hạ', C.dishRacks, dishCode || 'khong', v => { setBayDish(o, sel.i, v); }),
      dishCode && labelled('Rộng chuẩn giá bát 2 tầng (mm)', chips('Rộng giá bát', [[600, '600'], [700, '700'], [800, '800'], [900, '900']], b.w, v => setBayW(Number(v)))),
      dishCode && h('p.mute', {}, dishHwNote(dishCode)),
      dishCode && v3 && h('div.tk-row', {}, h('button' + (v3.isObjectOpen(o.id) ? '.on' : ''), { type: 'button', onclick: () => toggleOpenObj(o) }, v3.isObjectOpen(o.id) ? 'Đóng cánh & thu giá bát' : 'Thử nâng cánh & hạ giá bát 3D')),
    ],
    !gone && [!special && h('div.tk-mau', { role: 'group', 'aria-label': 'Mẫu khoang' }, presets.map(([name, f]) => h('button', { type: 'button', title: name, onclick: edit(r => { r[sel.i][sel.t ? 'up' : 'zones'] = f(); S.bay.z = 0; }) }, mini(f()), h('span', {}, name)))),
      !dishCode && h('h4', {}, hoodCode ? 'Kiểu cánh khoang hút mùi' : slots.length > 1 ? `Ô ${sel.z + 1} trên ${slots.length}, tính từ trên xuống` : lua ? 'Cấu tạo bên trong khoang' : 'Mặt trước của khoang'),
      !dishCode && h('div.tk-kieu', { role: 'group', 'aria-label': 'Kiểu ô' }, kinds.map(([k, name]) => h('button' + (z.kind === k ? '.on' : ''), { type: 'button', 'aria-pressed': String(z.kind === k), onclick: () => edit(r => { const l = list(r); if (!l.length) l.push(copy(z)); Object.assign(l[sel.z], { kind: k, n: k === 'keo' ? Math.max(2, z.kind === 'keo' ? z.n : Math.round(q.h / 260)) : 0 }); })() }, name))),
      !lua && (!dishCode || dishCode === 'nh-canh-mo') && z.kind === 'canh' && [num('Số cánh', 'n', 3, 'tự chọn'), wide1 && h('div.tk-count', {}, h('span', {}, 'Bản lề'), h('div.tk-seg', {}, [[0, 'Tự chọn'], [1, 'Trái'], [2, 'Phải']].map(([v, t]) => h('button' + (z.side === v ? '.on' : ''), { type: 'button', 'aria-pressed': String(z.side === v), onclick: () => set('side', v) }, t))))],
      !special && !lua && z.kind === 'keo' && num('Số ngăn kéo', 'n', 8), !special && (rods || z.kind === 'nang') && num('Số đợt', 'shelves', 12), !special && rods && num('Ngăn kéo âm', 'inner', 8), !special && rods && q.h > 900 && check('Suốt treo áo', z.rod, v => modZone(qz => { qz.rod = v; })),
      !special && rods && !c.tip?.side && craft.rackPart(z, q, (k, v) => modZone(qz => { qz[k] = v; })),
      dishCode && check('Đèn LED dưới nóc khoang giá bát', !!z.led, v => modZone(qz => { qz.led = v; })),
      !lua && !['ho', 'tb'].includes(z.kind) && s.front && select('Ván cánh của ô này', C.boards.filter(x => x[0] !== s.front), z.front === s.front ? '' : z.front, v => modZone(qz => { qz.front = v; }), 'Giống cả tủ'),
      !special && slots.length > 1 && h('div.tk-2', {}, mm('Chiều cao ô', q.h, v => { const r = own(o); if (!r) return false; const l = list(r), most = lay.tiers[sel.t] - (slots.length - 1) * MIN_ZONE; if (v > most) { toast(`Cao nhất ${fmt(most)} mm`); return false; } l[sel.z].h = v; if (l.every(x => x.h)) l[sel.z + 1 < l.length ? sel.z + 1 : sel.z - 1].h = 0; }, { min: MIN_ZONE, k: 'caoo' }), z.h > 0 ? h('button', { onclick: () => set('h', 0) }, 'Để tự chia') : h('p.mute', {}, 'Đang tự chia')),
      h('details.tk-zone-adv', { 'data-k': 'oz', open: hasAdv },
        h('summary', {}, 'Tuỳ chỉnh sâu ô này (Màu · Tay nắm · Đợt · Phụ kiện)'),
        !lua && !['ho', 'tb'].includes(z.kind) && s.front && colorPicker('Màu cánh riêng ô này', C.finishes, z.front_color || '', v => modZone(qz => { qz.front_color = v; }), { emptyLabel: 'Giống màu cánh cả tủ', emptyHex: colorHex(o.color, '#c8a06c'), focusKey: 'bay-front-color' }),
        colorPicker('Màu thùng / đợt ô này', C.finishes, z.box_color || '', v => modZone(qz => { qz.box_color = v; }), { emptyLabel: 'Giống màu thùng cả tủ', emptyHex: colorHex(o.color2, '#f5f4f0'), focusKey: 'bay-box-color' }),
        !lua && !['ho', 'tb', 'gia'].includes(z.kind) && s.front && C.pullPositions?.length > 0 && select('Vị trí đặt tay nắm ô này', C.pullPositions, z.pull_pos || '', v => modZone(qz => { if (v) qz.pull_pos = v; else delete qz.pull_pos; }), 'Theo cả tủ'),
        !special && z.shelves > 0 && [
          h('label.f', {}, h('span', {}, 'Cao độ từng đợt từ đáy ô (mm · có thể kéo trực tiếp trên hình)'),
            h('input', { value: (z.shelf_ys || []).join(', '), placeholder: 'Để trống = chia đều (vd: 320, 680)', 'data-f': 'shelf-ys', onchange: ev => { const arr = parseNums(ev.target.value).filter(v => v < q.h); modZone(qz => { qz.shelf_ys = arr; }); commit(); } })),
          (z.shelf_ys || []).length > 0 && h('div.tk-row', {}, h('button', { type: 'button', onclick: () => { modZone(qz => { qz.shelf_ys = []; }); commit(); } }, 'Chia đều lại các đợt')),
          mm('Thụt lùi mặt trước đợt', z.shelf_inset || 0, v => modZone(qz => { qz.shelf_inset = v; }), { min: 0, max: 300, k: 'shelf-in' }),
        ],
        !special && (z.kind === 'keo' || z.inner > 0) && [
          h('label.f', {}, h('span', {}, 'Cao từng ngăn kéo từ dưới lên (mm)'),
            h('input', { value: (z.drawer_hs || []).join(', '), placeholder: 'Để trống = chia đều (vd: 240, 180, 140)', 'data-f': 'drawer-hs', onchange: ev => { const arr = parseNums(ev.target.value); modZone(qz => { qz.drawer_hs = arr; }); commit(); } })),
          select('Ray ngăn kéo riêng ô này', C.slides, z.slide || '', v => modZone(qz => { qz.slide = v; }), 'Giống ray cả tủ'),
        ],
        !lua && (z.kind === 'canh' || dishCode === 'nh-blum-hf' || dishCode === 'cd-blum-hf' || dishCode === 'nh-thuy-luc') && select('Bản lề riêng ô này', C.hinges, z.hinge || '', v => modZone(qz => { qz.hinge = v; }), 'Giống bản lề cả tủ'),
        h('div.tk-ex', {},
          h('span', {}, 'Phụ kiện gắn riêng ô này (giá bát, xoong nồi, mâm xoay…)'),
          zExtras.map((ex, ei) => {
            const info = C.extras.find(e => e[0] === ex.hw), nm = info ? info[1] : `⚠ ${ex.hw}`, unit = info ? info[2] : '';
            const modEx = fn => { modZone(qz => { qz.extras = copy(qz.extras || []); fn(qz.extras); }); commit(); };
            return h('div.tk-ex-row', {},
              h('span', {}, nm, unit && h('small.mute', {}, ` (${unit})`)),
              h('button', { type: 'button', 'aria-label': 'Giảm', onclick: () => modEx(l => { if (l[ei].qty > 1) l[ei].qty--; else l.splice(ei, 1); }) }, '−'),
              h('b', {}, String(ex.qty)),
              h('button', { type: 'button', 'aria-label': 'Tăng', onclick: () => modEx(l => { l[ei].qty++; }) }, '+'),
              h('button.link', { type: 'button', 'aria-label': 'Xoá phụ kiện', onclick: () => modEx(l => { l.splice(ei, 1); }) }, '×'));
          }),
          h('select', { 'aria-label': 'Thêm phụ kiện cho ô', onchange: ev => { const hw = ev.target.value; ev.target.value = ''; if (!hw) return; modZone(qz => { qz.extras = copy(qz.extras || []); const cur = qz.extras.find(x => x.hw === hw); if (cur) cur.qty++; else qz.extras.push({ hw, qty: 1 }); }); commit(); } },
            h('option', { value: '' }, '+ Thêm phụ kiện riêng ô này…'),
            C.extras.map(([code, name, unit, price]) => h('option', { value: code }, `${name} — ${fmt(price)} đ/${unit}`))))),
      !special && h('div.tk-row', {}, [['+ Ô phía trên', 0], ['+ Ô phía dưới', 1]].map(([t, k]) => h('button', { disabled: slots.length >= 8 || q.h < 2 * MIN_ZONE, onclick: edit(r => { const l = list(r); if (!l.length) l.push(copy(z)); if (l.every(x => x.h)) l[sel.z].h = 0; l.splice(sel.z + k, 0, zone(k && !lua ? 'keo' : 'canh', k && !lua ? { n: 1 } : {})); S.bay.z += k; }) }, t)),
        slots.length > 1 && h('button.danger', { onclick: edit(r => { const l = list(r); l.splice(sel.z, 1); if (l.every(x => x.h)) l[0].h = 0; S.bay.z = 0; }) }, 'Bỏ ô'))]);
}
/** Tủ nằm khít bên cạnh, cùng cỡ và vật liệu nên gộp được thành một dãy. */
function merging(o) {
  const s = specOf(o), same = ['carcass', 'front', 'back', 'edge', 'front_edge', 'hinge', 'slide', 'handle', 'leg', 'plinth', 'upper_h', 'top_rails', 'recess', 'style', 'pull', 'pull_pos', 'sliding'];
  if (s.sliding > 0) return null;
  for (const q of S.d.objects) {
    if (q === o || !cabinet(q) || q.skip !== o.skip || q.stone !== o.stone || q.d !== o.d || q.h !== o.h || q.z !== o.z || q.color !== o.color || q.color2 !== o.color2 || Math.abs(q.rot - o.rot) > 0.5) continue;
    const [x, y] = toLocal(o, q.x, q.y), r = specOf(q); if (r.sliding > 0 || Math.abs(y) > 2 || Math.abs(Math.abs(x) - (o.w + q.w) / 2) > 2 || same.some(k => (s[k] || '') !== (r[k] || '')) || s.cuts?.length || r.cuts?.length || craft.tipOf(o, x > 0 ? 1 : 0) || craft.tipOf(q, x > 0 ? 0 : 1)) continue; return { q, right: x > 0 };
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
    if (from >= to) return null; const p = copy(o), l = lay.bays[from], r = lay.bays[to - 1], x0 = from ? l.bx : 0, x1 = to < c.length ? lay.bays[to].bx : o.w; p.w = x1 - x0; p.spec.cabins = copy(c.slice(from, to)); p.link = [0, 0]; p.spec.ends = [0, 1].map(k => ((k ? to === c.length : !from) ? copy(endsOf(o.spec)[k]) : { blind: 0, filler: 0, butt: false, finish: 'auto', covered: false }));
    const a = o.rot * Math.PI / 180, m = (x0 + x1 - o.w) / 2; p.x = Math.round((o.x + Math.cos(a) * m) * 100) / 100; p.y = Math.round((o.y + Math.sin(a) * m) * 100) / 100; if (r) p.spec.cabins.forEach(x => { if (to - from === 1) x.w = 0; }); return p;
  };
  const [L, M, R] = [part(0, i), part(i, i + 1), part(i + 1, c.length)]; M.id = L ? newId() : o.id; if (R) R.id = newId();
  S.d.objects.splice(S.d.objects.indexOf(o), 1, ...[L, M, R].filter(Boolean)); S.sel = { type: 'object', id: M.id }; S.bay = null; commit([M.id, ...(R ? [R.id] : []), ...(L ? [L.id] : [])]);
}
/** Lưu tủ đã chỉnh thành mẫu trong Bảng giá. */
async function keepAsProduct(o) {
  const name = (await hoi('Tên mẫu trong thư viện:', { ok: 'Lưu mẫu', value: o.name || nameOf(o) + ' (riêng)' }))?.trim(); if (!name) return;
  try { const c = await (await api('/thiet-ke/mau', asJson('POST', { ...o, name }))).json(), i = C.products.findIndex(p => p.product.id === c.product.id); if (i < 0) C.products.push(c); else C.products[i] = c; C.product.set(c.product.id, c);
    if (v3) {
      const c1 = o.color || defWood(), c2 = o.color2 || defWhite();
      await S.mats?.preload?.([c1, c2])?.catch?.(() => {});
      await S.mats?.whenReady?.()?.catch?.(() => {});
      const t = new Thumbs(S.mats), z = c.product;
      try { thumbs.set(cardKey(c), t.make(c.prims, { kind: 'sp', w: z.w, d: z.d, h: z.h, color: c1, color2: c2, stone: o.stone })); } finally { t.free(); }
    }
    library(); toast(`Đã lưu “${name}” vào thư viện, nhóm ${c.product.group}`, true);
  } catch (e) { toast(e.message); }
}
function mismatch(o, s, by) {
  if (!by) return [];
  const out = [];
  const checkOne = (slotName, colorCode, boardKey, edgeKey) => {
    const bid = s[boardKey];
    if (!bid || C.boardMeta?.[bid]?.glass || /kính/i.test(C.board.get(bid) || '')) return;
    const rid = resolveColor(colorCode);
    const cm = C.colorMeta?.[rid];
    // Mã màu hãng đã gắn đích danh giá hoặc chiều vân riêng thì tôn trọng mã màu.
    if (cm && (cm.board === bid || cm.grain !== null)) return;
    const kind = C.hexes?.get(rid)?.[3];
    const wood = isWood(kind);
    if (kind && !wood) return;
    const grain = C.grains.has(bid);
    if (wood === grain) return;
    const cur = C.boardMeta?.[bid], alt = C.boards.find(([id]) => {
      const m = C.boardMeta?.[id];
      return m && !m.by_area && !m.glass && m.grain === wood && (!cur || m.thickness === cur.thickness) && (!cur || m.surface === cur.surface);
    }) || C.boards.find(([id]) => {
      const m = C.boardMeta?.[id];
      return m && !m.by_area && !m.glass && m.grain === wood && (!cur || m.thickness === cur.thickness);
    });
    const text = !wood && grain
      ? `Đang chọn màu trơn nhưng ${slotName} là loại vân gỗ.`
      : `Đang chọn màu vân gỗ nhưng ${slotName} là loại trơn (dễ lệch chiều vân khi cắt).`;
    out.push({
      text: alt ? `${text} Đổi sang ${alt[1]} để tính đúng giá và chiều cắt?` : `${text} Hãy đổi ván trong “Vật liệu, phụ kiện”.`,
      fixLabel: alt ? `Đổi sang ${alt[1]}` : null,
      fix: alt ? () => {
        const q = (o.spec ||= copy(s));
        q[boardKey] = alt[0];
        const ed = C.boardMeta?.[alt[0]]?.default_edge;
        if (ed && C.edges.some(e => e[0] === ed)) q[edgeKey] = ed;
      } : null,
    });
  };
  if (s.front) checkOne(s.shape === 'tamphang' || s.shape === 'vach' ? 'ván ốp chính' : s.shape === 'bantho' ? 'ván bàn thờ' : 'ván cánh', o.color, 'front', 'front_edge');
  if (s.shape === 'thung' || s.shape === 'goc') checkOne('ván thùng', o.color2, 'carcass', 'edge');
  return out;
}
// ------------------------------------------------------------- Cửa
const LEAVES = { di: [1, 2], lua: [0, 2, 3, 4, 6], so: [0, 1, 2, 3, 4], trong: [] }, SIZES = { di: [700, 800, 900, 1200, 1600], lua: [1600, 2000, 2400, 3000], so: [800, 1200, 1400, 1800], trong: [800, 900, 1000, 1200] };
/** Hình nhỏ của cửa đi trên mặt bằng: bên bản lề và chiều mở. */
function doorSign(flip, out, two) {
  const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'), p = document.createElementNS(s.namespaceURI, 'path'), k = out ? -1 : 1; s.setAttribute('viewBox', '0 0 48 36'); s.setAttribute('aria-hidden', 'true');
  // Hai mảng tường hai bên, cánh mở và cung quét; dưới là trong phòng.
  const leaf = (x, L, to) => `M${x} 18v${k * L}M${x} ${18 + k * L}A${L} ${L} 0 0 ${(to > 0) === (k > 0) ? 0 : 1} ${x + to * L} 18`;
  p.setAttribute('d', 'M2 18h8M38 18h8M10 15v6M38 15v6' + (two ? leaf(10, 14, 1) + leaf(38, 14, -1) : flip ? leaf(38, 16, -1) : leaf(10, 16, 1))); s.append(p); return s;
}
const tiles = (label, list) => h('div.tk-tiles', { role: 'group', 'aria-label': label }, list.map(([name, pic, on, fn]) => h('button' + (on ? '.on' : ''), { type: 'button', title: name, 'aria-label': name, 'aria-pressed': String(on), onclick: () => { fn(); commit(); } }, pic, h('span', {}, name))));
const chips = (label, list, cur, set) => h('div.tk-seg', { role: 'group', 'aria-label': label }, list.map(([v, t]) => h('button' + (v === cur ? '.on' : ''), { type: 'button', 'aria-pressed': String(v === cur), onclick: () => { if (set(v) !== false) commit(); } }, t)));
const labelled = (t, el) => h('div.tk-lab', {}, h('span', {}, t), el);
/** Các phần chỉnh được của một cửa. */
function doorParts(r, o) {
  const w = walls(r)[o.wall], len = Math.round(w.len), was = DOORS[o.kind], sets = LEAVES[o.kind], cur = o.leaves > 0 ? o.leaves : o.kind === 'di' ? 1 : 0;
  const width = v => { const mid = o.at + o.w / 2; o.w = Math.min(v, len); o.at = Math.round(clamp(mid - o.w / 2, 0, len - o.w)); };
  const [spanLo, spanHi, spanMid] = wallMidFor(r, w, o.at + o.w / 2, o.w);
  const split = spanLo > 2 || spanHi < len - 2;
  return {
    kind: () => tiles('Loại cửa', Object.entries(DOORS).map(([k, v]) => [v.name.replace(' / ban công', ''), icon(k), o.kind === k, () => { if (o.kind === k) return; if (o.h === was.h) o.h = v.h; if (o.sill === was.sill) o.sill = v.sill; o.h = Math.min(o.h, Math.max(300, r.h - o.sill)); o.kind = k; o.leaves = 0; }])),
    way: o.kind === 'di' ? () => tiles('Hướng mở', cur > 1 ? [['Vào trong', doorSign(false, false, true), !o.out, () => { o.out = false; }], ['Ra ngoài', doorSign(false, true, true), o.out, () => { o.out = true; }]] : [['Trong, trái', false, false], ['Trong, phải', true, false], ['Ngoài, trái', false, true], ['Ngoài, phải', true, true]].map(([t, f, u]) => [t, doorSign(f, u), o.flip === f && o.out === u, () => { o.flip = f; o.out = u; }])) : null,
    leaves: sets.length ? () => labelled('Số cánh', chips('Số cánh', sets.map(n => [n, n ? String(n) : 'Tự chọn']), cur, v => { o.leaves = v; })) : null,
    size: () => [h('div.tk-3', {}, mm('Rộng', o.w, v => { o.w = Math.min(v, len); o.at = clamp(o.at, 0, len - o.w); }, { min: 100 }), mm('Cao', o.h, v => { o.h = v; }, { min: 100 }), mm('Cách sàn', o.sill, v => { o.sill = v; }, { min: 0 })), chips('Bề rộng hay dùng', SIZES[o.kind].filter(v => v <= len).map(v => [v, fmt(v)]), o.w, width)],
    place: () => [h('div.tk-2', {}, mm('Tới góc đầu tường', o.at, v => { o.at = clamp(v, 0, len - o.w); }, { min: 0 }), mm('Tới góc cuối tường', len - o.at - o.w, v => { o.at = clamp(len - o.w - v, 0, len - o.w); }, { min: 0 })), chips('Vị trí trên tường', [[Math.round(spanLo), split ? 'Sát vách đầu' : 'Sát đầu'], [Math.round(clamp(spanMid, 0, Math.max(0, len - o.w))), split ? 'Giữa đoạn' : 'Giữa tường'], [Math.round(clamp(spanHi - o.w, 0, Math.max(0, len - o.w))), split ? 'Sát vách cuối' : 'Sát cuối']], o.at, v => { o.at = v; })],
    openColor: o.kind === 'trong' ? null : rect => openColorPop(null, o.kind === 'di' ? 'Màu cánh' : 'Màu khung', C.finishes, o.color || '', v => { o.color = v; }, { rect, emptyLabel: 'Mặc định', emptyHex: o.kind === 'di' ? '#c8a06c' : '#3a3a3c' }),
    colorPicker: o.kind === 'trong' ? null : () => colorPicker(o.kind === 'di' ? 'Màu cánh' : 'Màu khung', C.finishes, o.color || '', v => { o.color = v; }, { emptyLabel: 'Mặc định', emptyHex: o.kind === 'di' ? '#c8a06c' : '#3a3a3c', focusKey: 'door-color' }),
  };
}
/** Thêm một cửa cùng loại ngay bên cạnh trên cùng bức tường. */
function twinDoor(r, o) {
  const len = Math.round(walls(r)[o.wall].len), free = at => at >= 0 && at + o.w <= len && !r.openings.some(q => q.wall === o.wall && at < q.at + q.w && at + o.w > q.at), at = [o.at + o.w + 300, o.at - o.w - 300, len - o.w, 0].find(free);
  if (at === undefined) { toast('Tường này không còn chỗ cho thêm một cửa như vậy'); return; } const c = { ...copy(o), id: newId(), at }; r.openings.push(c); S.sel = { type: 'opening', id: c.id }; commit();
}
function addDoor(kind, r, i, s) {
  const w = walls(r)[i], k = DOORS[kind], len = Math.round(w.len); if (w.arc) { toast('Chưa đặt được cửa trên tường cong'); return; }
  const own = r.openings.filter(q => q.wall === i).sort((a, b) => a.at - b.at); let a = 0, b = len; for (const q of own) { if (q.at + q.w <= s) a = q.at + q.w; else if (q.at > s) { b = Math.min(b, q.at); } else { toast('Chỗ này đã có cửa'); return; } }
  if (b - a < 400) { toast('Chỗ này quá hẹp để đặt cửa'); return; } const W = Math.min(k.w, b - a), o = { id: newId(), kind, wall: i, w: W, h: Math.min(k.h, r.h - k.sill), at: Math.round(clamp(Math.round((s - W / 2) / 10) * 10, a, b - W)), sill: k.sill, flip: false, out: false, leaves: 0, color: '' };
  r.openings.push(o); S.sel = { type: 'opening', id: o.id }; commit();
}
function openingPanel(r, o) {
  const P = doorParts(r, o);
  return [head(DOORS[o.kind].name, r.a ? 'Tường tự do' : r.name), P.kind(), P.way?.(), P.leaves?.(), P.size(), P.place(), P.colorPicker?.(),
    h('div.tk-row', {},
      v3 && o.kind !== 'trong' && h('button' + (v3.isOpeningOpen(o.id) ? '.on' : ''), { type: 'button', onclick: () => toggleOpenDoor(o), title: 'Mở / đóng riêng cửa này trong 3D (O)' }, v3.isOpeningOpen(o.id) ? 'Đóng cửa 3D' : 'Mở cửa 3D'),
      h('button', { onclick: () => twinDoor(r, o) }, 'Nhân bản'),
      h('button.danger', { onclick: () => remove() }, 'Xoá'))];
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
function ceilPart(r, i) {
  const c = r.ceil, on = c.drop > 0;
  return [
    h('div.tk-seg', {}, h('button' + (on ? '' : '.on'), { type: 'button', onclick: () => { c.drop = 0; commit(); } }, 'Phẳng'), h('button' + (on ? '.on' : ''), { type: 'button', onclick: () => { if (on) return; const b = bounds(r.pts); Object.assign(c, { drop: 150, border: Math.round(clamp(Math.min(b[2] - b[0], b[3] - b[1]) * 0.15, 200, 500) / 50) * 50, led: true }); commit(); } }, 'Giật cấp')),
    on && [h('div.tk-2', {}, mm('Hạ xuống', c.drop, v => { c.drop = v; }, { min: 20, max: Math.min(1000, r.h - 1000) }), mm('Rộng viền', c.border, v => { c.border = v; }, { min: 150, max: 5000 })), check(`Đèn LED hắt trần${i && c.led ? ` (${i.led} md)` : ''}`, c.led, v => { c.led = v; }),
      tray(r) ? h('p.mute', {}, `Dưới viền còn cao ${fmt(r.h - c.drop)} mm. Bấm “Đi trong phòng” để nhìn trần.`) : h('p.tk-warn', {}, 'Viền rộng quá nửa phòng, hãy giảm bớt.')]];
}
const ceilText = r => (r.ceil.drop > 0 ? `Trần giật cấp, hạ ${fmt(r.ceil.drop)} mm` : 'Trần phẳng');
const ceilPanel = (r, i) => h('details', { 'data-k': 'tran', open: r.ceil.drop > 0 }, h('summary', {}, ceilText(r)), ceilPart(r, i));
function finishes(r, i) {
  const isTile = (r.floor || '').startsWith('gach-');
  const pick = (k, label, units) => {
    const opts = C.finishProducts.filter(p => !units || units.includes(p[2])).map(p => [p[0], `${p[1]}${p[3] ? ` (${fmt(p[3])} đ)` : ''}`]);
    if (opts.length < 2) return null;
    r.finish_ids = r.finish_ids || { floor: '', skirt: '', ceiling: '', paint: '' };
    return select(label, opts, r.finish_ids[k] || '', v => { r.finish_ids[k] = v; }, 'Tự chọn theo bảng giá');
  };
  return h('div.tk-checks', {},
    check(`Lát sàn (${isTile ? 'gạch' : 'sàn gỗ'}${i ? `, ${i.area} m²` : ''})`, r.finish.floor, v => { r.finish.floor = v; }),
    r.finish.floor && pick('floor', 'Vật tư lát sàn', ['m2san', 'm2']),
    check(`Len chân tường${i ? ` (${i.skirt} md)` : ''}`, r.finish.skirt, v => { r.finish.skirt = v; }),
    r.finish.skirt && pick('skirt', 'Vật tư len chân tường', ['md']),
    check(`Trần${i ? ` (${i.ceiling} m²)` : ''}`, r.finish.ceiling, v => { r.finish.ceiling = v; }),
    r.finish.ceiling && pick('ceiling', 'Vật tư trần', ['m2san', 'm2']),
    check(`Sơn tường${i ? ` (${i.wall} m²)` : ''}`, r.finish.paint, v => { r.finish.paint = v; }),
    r.finish.paint && pick('paint', 'Vật tư sơn tường', ['m2', 'm2san']));
}
function roomPanel(r, wall) {
  const i = S.info?.rooms[r.id], w = walls(r), inside = S.d.objects.filter(o => roomFor(S.d, o) === r), woodCount = inside.filter(isProduct).length;
  const isFocused = S.focus?.kind === 'room' && S.focus.roomId === r.id;
  return [head(r.name || 'Phòng', i && `${i.area} m² sàn · ${i.wall} m² tường`),
    h('div.tk-row', {},
      h('button' + (isFocused ? '.on' : ''), { type: 'button', title: 'Ẩn các phòng khác để tập trung thiết kế riêng phòng này', onclick: () => { if (isFocused) setFocusRoom(null); else { const z = roomZones(S.d).find(x => x.kind === 'room' && x.roomId === r.id); if (z) setFocusRoom(z); } } }, isFocused ? 'Thoát tập trung' : 'Tập trung phòng'),
      h('button', { onclick: () => duplicateRoom(r) }, 'Nhân bản'),
      woodCount > 0 && h('button', { onclick: () => keepAsCombo(inside, `Combo ${r.name || 'phòng'}`) }, 'Lưu thành Combo xưởng'),
      v3 && h('button', { onclick: () => { if (flat()) setView('both'); v3.fit(bounds(poly(r))); } }, 'Nhìn gần'),
      h('button.danger', { onclick: () => remove({ type: 'room', id: r.id }) }, 'Xoá phòng')),
    h('label.f', {}, h('span', {}, 'Tên phòng'), h('input', { value: r.name, 'data-f': 'rname', onchange: e => { r.name = e.target.value; commit(); } })),
    wall !== undefined && h('div.tk-wall', {}, h('h4', {}, `Tường ${wall + 1} đang chọn`), thickTools(r, wall, w[wall].thick, 'Dày tường này'), clearTools(r, wall), arcTools(r, wall)),
    mm('Cao trần', r.h, v => { r.h = v; }, { min: 1000, max: 12000 }), thickTools(r, null, r.wt?.some(Boolean) ? null : r.thick, 'Dày mọi tường của phòng'),
    h('details', { 'data-k': 'tuong', open: wall !== undefined }, h('summary', {}, `Chiều dài ${w.length} tường`), h('div.tk-2', {}, w.map(q => mm(`Tường ${q.i + 1}`, Math.round(q.len), v => { if (!setWallLength(S.d, r, q.i, v)) { toast('Không đặt được vì tường kề quá ngắn'); return false; } }, { min: 100, max: 50000, cls: q.i === wall ? 'hot' : '' })))),
    wall !== undefined && h('div.tk-row', {}, h('button', { onclick: () => { splitWall(r, wall); } }, 'Thêm góc giữa tường này'), r.pts.length > 3 && h('button', { onclick: () => { dropCorner(r, wall); } }, 'Bỏ góc đầu tường')),
    swatches('Sàn', C.floors, r.floor, v => { r.floor = v; }), paints(r.wall, v => { r.wall = v; }), ceilPanel(r, i),
    h('h4', {}, 'Đưa vào báo giá'), finishes(r, i)];
}
function splitWall(r, i, at) { const old = walls(r)[i], f = at && !old.arc ? clamp(at / old.len, 0.02, 0.98) : 0.5, [m, s] = old.arc ? halfArc(old.a, old.b, old.arc) : [[Math.round(old.a[0] + (old.b[0] - old.a[0]) * f), Math.round(old.a[1] + (old.b[1] - old.a[1]) * f)], 0], half = Math.hypot(m[0] - old.a[0], m[1] - old.a[1]); const n = r.pts.length; r.wt = Array.from({ length: n }, (_, k) => r.wt?.[k] || 0); r.arc = Array.from({ length: n }, (_, k) => arcOf(r, k)); r.wt.splice(i, 0, r.wt[i]); r.arc.splice(i, 1, s, s); r.pts.splice(i + 1, 0, m); for (const o of r.openings) { if (o.wall > i) o.wall++; else if (o.wall === i && o.at + o.w / 2 > half) { o.wall++; o.at = Math.max(0, Math.round(o.at - half)); } } commit(); toast('Đã thêm góc. Kéo nửa tường để tạo bậc, hoặc tắt “Giữ góc” rồi kéo chấm tròn để tường xiên.', true); }
function dropCorner(r, i) { if (r.openings.some(o => o.wall === i || o.wall === (i + r.pts.length - 1) % r.pts.length)) { toast('Hãy dời cửa khỏi hai tường kề góc này trước'); return; } const n = r.pts.length; r.wt = Array.from({ length: n }, (_, k) => r.wt?.[k] || 0); r.arc = Array.from({ length: n }, (_, k) => arcOf(r, k)); r.arc[(i + n - 1) % n] = 0; r.wt.splice(i, 1); r.arc.splice(i, 1); r.pts.splice(i, 1); for (const o of r.openings) if (o.wall > i) o.wall--; S.sel = { type: 'room', id: r.id }; commit(); }
function projectPanel() {
  const c = S.d.customer, i = S.info, inp = (label, k) => h('label.f', {}, h('span', {}, label), h('input', { value: c[k], 'data-f': 'c' + k, onchange: e => { c[k] = e.target.value; commit(); } }));
  const q = i.quote;
  return [head('Khối lượng và giá', q && `Báo giá ${q.code}: ${q.total} đ${q.stale ? ' (chưa khớp bản vẽ)' : ' (khớp bản vẽ)'}`),
    q?.price_stale && h('p.tk-warn', {}, `Bảng giá xưởng đã thay đổi so với báo giá ${q.code} (${q.subtotal} đ chưa thuế). Mở báo giá để cập nhật giá mới nếu cần.`),
    h('div.tk-total', {},
      h('span', {}, 'Giá báo tạm tính, chưa thuế'), h('b', {}, i.subtotal + ' đ'),
      i.cost && i.lines.length > 0 && h('small.noibo', {}, `Giá vốn ${i.cost} đ${i.profit ? ` · Lãi ${i.profit} đ (${i.margin}%)` : ''}`),
      i.without_cost > 0 && h('small.noibo.lo', {}, `⚠ ${i.without_cost} hạng mục chưa có giá vốn`),
      i.lines.length > 0 && h('a', { href: `/thiet-ke/${id}/vat-tu` }, 'Vật tư & cắt ván'),
      i.lines.length > 0 && h('a', { href: `/thiet-ke/${id}/ban-ve` }, 'Bản vẽ sản xuất')),
    i.warnings.length ? h('div', {}, h('h4', {}, `Cần xem lại (${i.warnings.length})`), i.warnings.map(w => h('button.tk-warn', { onclick: () => { const t = w.ids[0]; if (t === undefined) return; S.pick(S.d.objects.some(o => o.id === t) ? { type: 'object', id: t } : S.opening(t)[1] ? { type: 'opening', id: t } : S.d.walls.some(w => w.id === t) ? { type: 'free', id: t } : { type: 'room', id: t }); } }, w.text))) : null,
    i.lines.length ? h('div', {}, i.lines.map(l => h('div.tk-lines', {}, h('div', {}, h('b', {}, l.room), h('b', {}, l.sum)), l.rows.map(r => h('button', { type: 'button', disabled: !r.ids.length, onclick: () => S.pick({ type: 'object', id: r.ids[0] }) }, h('span', {}, r.name, r.count > 1 ? ` ×${r.count}` : ''), h('small', {}, `${r.qty} ${r.unit}`), h('span', {}, r.amount), r.notes.map(n => h('small.lo', {}, n))))))) : S.d.rooms.length ? h('p.mute', {}, 'Kéo tủ, kệ, giường từ thư viện vào phòng. Khối lượng và giá sẽ hiện ở đây.') : h('p.mute', {}, 'Bắt đầu bằng cách nhập kích thước phòng trong thư viện bên trái.'),
    h('details', { 'data-k': 'khach' }, h('summary', {}, c.name ? `Khách hàng: ${c.name}` : 'Thông tin khách hàng'), inp('Tên khách', 'name'), inp('Điện thoại', 'phone'), inp('Địa chỉ công trình', 'address')),
    h('label.f', {}, h('span', {}, 'Ghi chú khảo sát'), h('textarea', { rows: 3, 'data-f': 'note', value: S.d.note, onchange: e => { S.d.note = e.target.value; commit(); } }))];
}
async function toQuote() {
  try {
    await flush(); const q = S.info.quote;
    if (q && !q.stale) { location = `/bao-gia/${q.id}`; return; }
    if (q?.locked) {
      if (!await hoi(`Báo giá ${q.code} đã khoá (${q.status}). Lập bản điều chỉnh mới theo bản vẽ hiện tại?`, { ok: 'Lập bản điều chỉnh' })) return;
    } else if (q?.stale) {
      const p = await (await api(`/thiet-ke/${id}/xem-dong-bo`)).json();
      if (p) {
        const lines = [];
        if (p.added?.length) lines.push(`+ Thêm (${p.added.length}): ${p.added.slice(0, 4).join(', ')}${p.added.length > 4 ? '…' : ''}`);
        if (p.updated?.length) lines.push(`~ Sửa (${p.updated.length}): ${p.updated.slice(0, 4).join(', ')}${p.updated.length > 4 ? '…' : ''}`);
        if (p.removed?.length) lines.push(`− Bỏ (${p.removed.length}): ${p.removed.slice(0, 4).join(', ')}${p.removed.length > 4 ? '…' : ''}`);
        const sum = `Tổng chưa thuế: ${p.before_subtotal} đ → ${p.after_subtotal} đ (${p.delta} đ).`;
        const msg = `Cập nhật báo giá ${q.code} theo bản vẽ 3D?\n${lines.join('\n')}\n${sum}\nCác dòng và đơn giá sửa tay trên báo giá vẫn được giữ lại.`;
        if (!await hoi(msg, { ok: 'Cập nhật báo giá' })) return;
      }
    }
    const r = await api(`/thiet-ke/${id}/bao-gia`, { method: 'POST' }); location = r.headers.get('x-goto');
  } catch (e) { toast(e.message); }
}

// ------------------------------------------------------------- Menu chuột phải
const sizeText = o => [o.w, o.d, o.h].filter(Boolean).map(fmt).join(' × ') + ' mm';
const dot = hex => h('i.mi-dot', { color: hex });
const picName = s => (s?.type === 'object' ? 'Đồ vật' : s?.type === 'opening' ? 'Cửa' : s?.type === 'room' ? 'Phòng' : s ? 'Tường' : 'Bản vẽ');
const quick = (...list) => h('div.mi-quick', {}, list.filter(Boolean).map(([ic, t, fn, o = {}]) => h('button' + (o.danger ? '.danger' : ''), { type: 'button', title: o.key ? `${t} (${o.key})` : t, 'aria-label': t, disabled: o.off, onclick: () => { if (!o.stay) menu.close(); fn(); } }, icon(ic), h('span', {}, o.short || t))));
const block = (...kids) => h('div.mi-block', {}, kids);
const allProps = () => [menu.sep(), menu.item(icon('side'), 'Mở bảng thông số', () => toggle('pan', true), { key: 'Bấm đúp' })];
/** Sang khung Mặt đứng, mở đúng món hoặc đúng bức tường. */
const toDetail = o => { if (small()) root.classList.remove('lib', 'pan'); setView('md'); md.showObject(o); }, toWall = (r, i) => { setView('md'); md.showWall(r, i); };
const faceTo = f => { if (flat()) setView('both'); f(); };
/** Chuột phải (hoặc giữ ngón tay) tại `at` trên bản vẽ; `up` là cao độ khi bấm trong 3D. */
function openMenuAt(e, sel, at, up, panelAt) {
  const x = e.clientX, y = e.clientY;
  if (S.placing) { cancelPlacing(); return; }
  if (plan.tool && plan.tool.kind !== 'survey') { menu.open(x, y, drawMenu, 'Đang vẽ'); return; }
  if (sel) { const cur = S.sel, same = cur && cur.type === sel.type && cur.id === sel.id && cur.wall === sel.wall; if (!same) S.pick({ ...sel }); const o = S.picked(); S.part = null; craft.reset(); if (o && at && byParts(o)) pickAt(o, at[0], at[1], up, true, panelAt); paint(); } else S.pick(null);
  showMenu(x, y, at);
}
function showMenu(x, y, at, sub) {
  const type = S.sel?.type; menu.open(x, y, () => (S.sel?.type === type ? menuBody(at) : null), picName(S.sel)); if (sub) menu.openSub(sub, true);
}
/** Mở menu của vật đang chọn khi không có con trỏ: phím Menu, nút ⋯. */
function menuForSel(el) {
  if (el) { const r = el.getBoundingClientRect(); showMenu(r.left, r.top - 8, null); return; }
  const o = S.picked(), b = (view === 'md' ? md.box : view === '3d' ? P3 : P2).getBoundingClientRect(); if (o && view !== '3d' && view !== 'md') showMenu(clamp(b.left + plan.X(o.x), b.left, b.right), clamp(b.top + plan.Y(o.y), b.top, b.bottom), [o.x, o.y]); else showMenu(b.left + b.width / 2, b.top + b.height / 3, null);
}
function menuBody(at) {
  const s = S.sel; if (!s) return emptyMenu(at);
  if (s.type === 'object') { const o = S.picked(); return o && objectMenu(o); }
  if (s.type === 'opening') { const [r, o] = S.opening(s.id); return o && doorMenu(r, o); }
  if (s.type === 'free') { const w = S.d.walls.find(q => q.id === s.id); return w && wallMenu(w, 0, at); }
  const r = S.d.rooms.find(q => q.id === s.id); return r && (s.wall === undefined ? roomMenu(r, at) : wallMenu(r, s.wall, at));
}
const warnsOf = i => (S.info?.warnings || []).filter(w => w.ids.includes(i)).map(w => w.text);
const warnBox = l => l.map(t => h('p.tk-warn', {}, t));
function makeDot(f, fallbackHex = '#e6dfd4') {
  const hex = f?.[2] && HEX_RE.test(f[2]) ? f[2] : fallbackHex;
  const d = dot(hex);
  const tex = f?.[7] || '';
  if (tex && TEX_RE.test(tex)) {
    d.append(h('img', { src: `/static/tex/${tex}.webp`, loading: 'lazy', decoding: 'async', alt: '' }));
  } else if (f?.[3] && f[3].length > 1) {
    const pic = chip(f);
    if (pic) d.style.backgroundImage = `url(${pic})`;
  }
  return d;
}
function colorMenuItem(ic, label, valNode, onOpen) {
  const b = h('button.mi', {
    type: 'button', role: 'menuitem', 'aria-haspopup': 'dialog',
    onclick: () => { const rect = b.getBoundingClientRect(); menu.close(); onOpen(rect); },
  }, ic || h('i'), h('span', {}, label), valNode);
  b.addEventListener('pointerenter', e => {
    if (e.pointerType === 'mouse') menu.later(() => {
      if (!menu.cur?.sub?.el.contains(document.activeElement) || !document.activeElement.matches('input, select')) menu.closeSub();
    }, 220);
  });
  return b;
}
function doorMenu(r, o) {
  const P = doorParts(r, o), w = walls(r)[o.wall], len = Math.round(w.len), fin = o.color && findFinish(o.color);
  const [sLo, sHi, sMid] = wallMidFor(r, w, o.at + o.w / 2, o.w);
  const split = sLo > 2 || sHi < len - 2;
  return [menu.head(DOORS[o.kind].name, `${fmt(o.w)} × ${fmt(o.h)} mm`), warnBox(warnsOf(o.id)),
    quick(
      v3 && o.kind !== 'trong' && ['open', v3.isOpeningOpen(o.id) ? 'Đóng cửa' : 'Mở cửa', () => { toggleOpenDoor(o); menu.refresh(); }, { stay: true, key: 'O' }],
      ['copy', 'Nhân bản', () => twinDoor(r, o), { key: 'Ctrl D' }],
      ['wide', split ? 'Vào giữa đoạn tường' : 'Vào giữa tường', () => { o.at = Math.round(clamp(sMid, 0, Math.max(0, len - o.w))); commit(); }, { short: split ? 'Giữa đoạn' : 'Giữa tường', stay: true }],
      ['trash', 'Xoá', () => remove(), { danger: true, key: 'Delete' }]),
    block(P.kind(), P.way && [h('h5', {}, 'Hướng mở'), P.way()], P.leaves?.(), P.size()), menu.sep(),
    P.openColor && colorMenuItem(icon('color'), o.kind === 'di' ? 'Màu cánh' : 'Màu khung', h('span.mi-val', {}, h('small', {}, fin ? fin[1] : 'Mặc định'), makeDot(fin, o.kind === 'di' ? '#c8a06c' : '#3a3a3c')), rect => P.openColor(rect)),
    menu.sub('vitri', icon('dims'), 'Vị trí trên tường', `cách góc ${fmt(o.at)}`, () => block(P.place())), allProps()];
}
const colorVal = code => { const f = findFinish(code); return f ? h('span.mi-val', {}, h('small', {}, f[1]), makeDot(f)) : ''; };
function objectMenu(o) {
  const p = isProduct(o) ? (C.product.get(o.product.id)?.product || o.product) : null, row = S.info?.objects[o.id], [gl, gr] = gaps(S.d, o), L = cabinet(o) && layOf(o)?.lay, sel = L && S.bayOf(o), P = p && parts(o, p), corner = p && cornerPart(o), near = L && merging(o), list = sameKind(o), peers = S.groupPeers(o), inCombo = peers.length > 1;
  if (sel) fixBay(L, sel);
  const place = () => block(h('div.tk-3', {}, mm('Cách trái', gl, v => setGap(o, 0, v), { min: 0 }), mm('Cách phải', gr, v => setGap(o, 1, v), { min: 0 }), mm('Cách sàn', o.z, v => { o.z = v; }, { min: 0 })), nameField(o, p));
  return [menu.head(nameOf(o), [S.sizable(o) && sizeText(o), inCombo && `Bộ ${peers.length} món`, row && !o.skip && row.amount + ' đ'].filter(Boolean).join(' · ')), warnBox(warnsOf(o.id).concat(row?.notes || [])),
    quick(
      ['turn', 'Xoay 90°', () => rotate(o, 90), { key: 'R', stay: true, short: 'Xoay' }],
      ['copy', 'Nhân bản', () => duplicate(o), { key: 'Ctrl D' }],
      v3 && canOpenObj(o) && ['open', v3.isObjectOpen(o.id) ? 'Đóng cánh' : 'Mở cánh', () => { toggleOpenObj(o); menu.refresh(); }, { stay: true, key: 'O' }],
      p && ['wide', 'Kéo kín tường', () => fillWall(o), { stay: true, short: 'Kín tường' }],
      v3 && ['eye', 'Nhìn gần', () => faceTo(() => v3.faceObject(o))],
      ['trash', 'Xoá', () => remove(), { danger: true, key: 'Delete' }]),
    S.sizable(o) && block(sizes(o, p)), menu.sep(),
    inCombo && [menu.sub('combo', icon('box'), 'Nhóm bộ combo', `${peers.length} món`, () => [
      menu.item(null, 'Dời cả bộ cùng lúc', () => { S.moveGroup = !S.moveGroup; panel(); menu.refresh(); }, { on: S.moveGroup }),
      menu.item(icon('turn'), 'Xoay cả bộ 90°', () => rotateGroup(o, 90), { stay: true }),
      menu.item(icon('copy'), 'Nhân bản cả bộ', () => duplicateGroup(o)),
      menu.item(icon('swap'), 'Tách tủ này khỏi bộ', () => detachFromGroup(o)),
      menu.item(icon('save'), 'Lưu thành Combo xưởng', () => keepAsCombo(peers)),
      menu.sep(),
      C.stylePresets?.length > 0 && block(h('h5', {}, 'Đổi phong cách cả bộ'), h('div.tk-style-grid', {}, C.stylePresets.map(pr => h('button.tk-style-btn', { type: 'button', title: pr.sub, onclick: () => applyStylePreset(peers, pr) }, swatch2(pr.swatches), h('span', {}, pr.name.split('·')[0].trim()))))),
      menu.sep(),
      menu.item(icon('trash'), 'Xoá cả bộ combo', () => removeGroup(o), { danger: true }),
    ], { wide: true }), menu.sep()],
    craft.items(o),
    sel && L.bays.length > 0 && menu.sub('khoang', icon('front'), `Khoang ${sel.i + 1}`, `trên ${L.bays.length} khoang`, () => block(bayTools(o, L, sel, editBays(o))), { wide: true, bare: true }),
    S.sizable(o) && menu.item(icon('dung'), p ? 'Mặt đứng, mặt cắt chi tiết' : 'Mặt đứng chi tiết', () => toDetail(o)),
    byParts(o) && !o.skip && menu.item(icon('print'), 'Bản vẽ sản xuất, lỗ khoan', () => goTo(`/thiet-ke/${id}/ban-ve?vat=${o.id}`)),
    L && menu.item(icon('part'), 'Kéo chia khoang trên mặt đứng', () => { objTab = 'khoang'; wide = innerWidth > 900; toggle('pan', true); }),
    corner && menu.sub('goc', icon('corner'), 'Góc giao', corner.good ? 'đã ghép' : 'cần xem', () => block(corner.body()), { bad: !corner.good }),
    P?.openFront && colorMenuItem(icon('color'), 'Màu cánh', colorVal(o.color), rect => P.openFront(rect)),
    P?.openBody && colorMenuItem(icon('box'), 'Màu thùng', colorVal(o.color2), rect => P.openBody(rect)),
    P?.ends && menu.sub('hoi', icon('side'), 'Hồi kết thúc', P.ends.sum.replace(/^Hồi kết thúc:\s*/, ''), () => block(P.ends.body()), { wide: true }),
    P?.build && menu.sub('chia', icon('gear'), P.title.startsWith('Phào') ? 'Phào chân, đèn LED' : 'Cấu tạo', '', () => block(P.build())),
    P?.mats && menu.sub('vattu', icon('part'), 'Vật liệu, phụ kiện', '', () => block(P.mats())),
    !p && !POINTS.has(o.kind) && colorMenuItem(icon('color'), 'Màu', colorVal(o.color), rect => openColorPop(null, 'Màu', C.finishes, o.color, v => { o.color = v; }, { rect })),
    menu.sub('vitri', icon('dims'), 'Vị trí, tên', '', place),
    (list.length > 0 || P?.box) && menu.sub('thay', icon('swap'), p ? 'Đổi mẫu, lưu mẫu' : 'Đổi sang mẫu khác', '', () => [list.map(c => pickRow(c, () => { menu.close(); swapFor(o, c); })), P?.box && [list.length > 0 && menu.sep(), menu.item(icon('save'), 'Lưu tủ này thành mẫu', () => keepAsProduct(o)), P.reset && menu.item(icon('reset'), 'Trả cấu tạo về mẫu', P.reset)]]),
    near && menu.item(icon('wide'), 'Gộp với tủ kề', () => merge(o, near), { note: nameOf(near.q) }),
    p && menu.sep(), P?.box && menu.item(null, 'Có mặt đá phía trên', () => { o.stone = !o.stone; commit(); }, { on: o.stone }), p && menu.item(null, 'Khách tự lo, không báo giá', () => { o.skip = !o.skip; commit(); }, { on: o.skip }), allProps()];
}
/** Một dòng mẫu có hình nhỏ. */
const pickRow = (c, fn) => h('button.mi.mi-pick', { type: 'button', role: 'menuitem', onclick: fn }, h('img', { alt: '', src: thumbs.get(cardKey(c)) || undefined }), h('span', {}, c.product ? c.product.name : c.item.name), c.product && h('small', {}, c.price));
/** Các mẫu cùng nhóm, cùng kiểu đặt sàn hoặc treo, có thể thay cho vật này. */
function sameKind(o) {
  if (!isProduct(o)) { const g = C.decor.get(o.kind)?.item.group; return C.decors.filter(c => c.item.group === g && c.item.kind !== o.kind); }
  const p = C.product.get(o.product.id)?.product || o.product, form = q => (q.spec?.shape || '') + (q.spec?.recess > 0) + (q.spec?.shape === 'goc' ? q.spec.plan : ''); return C.products.filter(c => c.product.id !== p.id && c.product.group === p.group && form(c.product) === form(p) && (c.product.elev > 1000) === (p.elev > 1000)).sort((a, b) => Math.abs(a.product.h - p.h) - Math.abs(b.product.h - p.h));
}
/** Thay mẫu tại chỗ: số đo đã sửa tay được giữ, số đo theo mẫu cũ đổi theo mẫu mới; lưng vẫn tựa tường. */
function swapFor(o, c) {
  const from = isProduct(o) ? o.product : C.decor.get(o.kind).item, to = c.product || c.item, dims = q => (q.size ? { w: q.size[0], d: q.size[1], h: q.size[2], z: q.z } : { w: q.w, d: q.d, h: q.h, z: q.elev }), a = dims(from), b = dims(to), keepW = c.product && a.d === b.d && a.h === b.h;
  if (c.product) { o.product = copy(c.product); o.spec = null; syncSpecForColors(o); o.stone = c.product.cost_mode === 'boctach' && c.product.spec.top_rails; S.bay = S.part = null; } else { if (o.color === from.color) o.color = to.color; o.kind = to.kind; }
  if (o.w === a.w && !keepW) resize(o, 'r', b.w); if (o.d === a.d) resize(o, 'f', b.d); if (o.h === a.h) o.h = b.h; if (o.z === a.z) o.z = b.z; commit([o.id]);
}
const addTiles = (r, i, s) => block(h('h5', {}, 'Thêm cửa vào tường này'), h('div.tk-tiles', { role: 'group', 'aria-label': 'Thêm cửa' }, Object.entries(DOORS).map(([k, v]) => h('button', { type: 'button', 'aria-label': `Thêm ${v.name}`, title: `Thêm ${v.name}`, onclick: () => { menu.close(); addDoor(k, r, i, s); } }, icon(k), h('span', {}, v.name.replace(' / ban công', ''))))));
function wallMenu(r, i, at) {
  const w = walls(r)[i], free = !!r.a, len = Math.round(free ? Math.hypot(w.b[0] - w.a[0], w.b[1] - w.a[1]) : w.len), s = at && !w.arc ? clamp((at[0] - w.a[0]) * w.u[0] + (at[1] - w.a[1]) * w.u[1], 0, w.len) : w.len / 2, room = free ? roomAt(S.d, (r.a[0] + r.b[0]) / 2, (r.a[1] + r.b[1]) / 2) : r, n = r.pts?.length;
  return [menu.head(free ? 'Tường tự do' : `Tường ${i + 1}`, [`dài ${fmt(len)} mm`, room?.name].filter(Boolean).join(' · ')), warnBox(free ? warnsOf(r.id) : []),
    !w.arc && addTiles(r, i, s), menu.item(icon('dung'), 'Xem mặt đứng tường này', () => toWall(r, i), { off: view === 'md' && !free }),
    block(h('div.tk-2', {}, mm(w.arc ? 'Hai đầu cách' : 'Dài', len, v => { if (free) return setFree(r, v); if (!setWallLength(S.d, r, i, v)) { toast('Không đặt được vì tường kề quá ngắn'); return false; } }, { min: free ? 50 : 100, max: 50000, k: 'Dài' }), free ? mm('Cao', r.h, v => { r.h = v; }, { min: 50, max: 12000 }) : mm('Cao trần', r.h, v => { r.h = v; }, { min: 1000, max: 12000 })), thickTools(r, i, w.thick, 'Dày'), clearTools(r, i)), menu.sep(),
    w.arc ? menu.sub('cong', icon('arc'), 'Độ cong', `bán kính ${fmt(Math.abs(arcInfo(...ends(r, i), arcOf(r, i)).r))}`, () => block(arcTools(r, i))) : menu.item(icon('arc'), 'Uốn cong tường này', () => bend(r, i), { stay: true }),
    free ? menu.item(icon('pen'), 'Vẽ nối tiếp', () => { draftWall.thick = r.thick; setTool(newWall(false, r.b)); }) : [menu.item(icon('plus'), 'Thêm góc tại đây', () => splitWall(r, i, s)), n > 3 && menu.item(icon('reset'), 'Bỏ góc đầu tường', () => dropCorner(r, i))],
    free && room && r.h !== room.h && menu.item(icon('ceil'), 'Cao tới trần', () => { r.h = room.h; commit(); }, { stay: true }),
    menu.sub('mau', icon('color'), free ? 'Màu tường' : 'Màu tường cả phòng', h('span.mi-val', {}, dot(r.wall)), () => block(paints(r.wall, v => { r.wall = v; }))),
    !free && menu.item(icon('home'), `Chỉnh cả ${r.name || 'phòng'}`, () => { S.pick({ type: 'room', id: r.id }); const c = menuAt; showMenu(c[0], c[1], at); }),
    free && [menu.sep(), menu.item(icon('trash'), 'Xoá tường', () => remove(), { danger: true, key: 'Delete' })], allProps()];
}
let menuAt = [0, 0]; addEventListener('contextmenu', e => { menuAt = [e.clientX, e.clientY]; }, true);
function roomMenu(r, at) {
  const i = S.info?.rooms[r.id], fl = C.floors.find(f => f[0] === r.floor), n = Object.values(r.finish).filter(Boolean).length;
  const isFocused = S.focus?.kind === 'room' && S.focus.roomId === r.id;
  return [menu.head(r.name || 'Phòng', i && `${i.area} m² sàn · cao ${fmt(r.h)} mm`), warnBox(warnsOf(r.id)),
    quick(v3 && ['eye', 'Nhìn gần', () => faceTo(() => v3.fit(bounds(poly(r))))], v3 && ['walk', 'Đi trong phòng', walk, { short: 'Đi trong' }], ['copy', 'Nhân bản', () => duplicateRoom(r)], ['trash', 'Xoá phòng', () => remove({ type: 'room', id: r.id }), { danger: true, key: 'Delete', short: 'Xoá' }]),
    block(h('div.tk-ten', {}, h('label.f', {}, h('span', {}, 'Tên phòng'), h('input', { value: r.name, 'data-f': 'rname', onchange: e => { r.name = e.target.value; commit(); } })), mm('Cao trần', r.h, v => { r.h = v; }, { min: 1000, max: 12000 }))), menu.sep(),
    menu.item(icon('map'), isFocused ? 'Thoát tập trung (xem tất cả phòng)' : 'Tập trung thiết kế phòng này', () => { if (isFocused) setFocusRoom(null); else { const z = roomZones(S.d).find(x => x.kind === 'room' && x.roomId === r.id); if (z) setFocusRoom(z); } }, { on: isFocused }),
    menu.item(icon('dung'), 'Xem mặt đứng các tường', () => toWall(r)), menu.sub('them', icon('plus'), 'Thêm đồ tại đây', '', () => adder(at || centerOf(r)), { wide: true }),
    menu.sub('san', icon('floor'), 'Sàn', h('span.mi-val', {}, h('small', {}, fl?.[1]), dot(fl?.[2])), () => block(swatches('Sàn', C.floors, r.floor, v => { r.floor = v; }))),
    menu.sub('mau', icon('color'), 'Màu tường', h('span.mi-val', {}, dot(r.wall)), () => block(paints(r.wall, v => { r.wall = v; }))),
    menu.sub('tran', icon('ceil'), 'Trần', r.ceil.drop > 0 ? `giật cấp ${fmt(r.ceil.drop)}` : 'phẳng', () => block(ceilPart(r, i))),
    menu.sub('day', icon('wall'), 'Dày tường', r.wt?.some(Boolean) ? 'nhiều cỡ' : `${r.thick} mm`, () => block(thickTools(r, null, r.wt?.some(Boolean) ? null : r.thick, 'Dày mọi tường của phòng'))),
    menu.sub('gia', icon('bill'), 'Đưa vào báo giá', n ? `${n} việc` : 'chưa có', () => block(finishes(r, i))), menu.sep(),
    at && menu.item(icon('pen'), 'Vẽ tường từ điểm này', () => wallFrom(at)), allProps()];
}
const centerOf = r => { const b = bounds(poly(r)); return [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2]; };
const wallFrom = at => setTool(newWall(false, at.map(v => Math.round(v / 10) * 10)));
/** Danh sách mẫu để đặt ngay tại điểm vừa bấm. */
function adder(at) {
  const groups = new Map(); for (const c of [...C.products, ...C.decors]) { const g = c.product ? c.product.group : c.item.group; if (!groups.has(g)) groups.set(g, []); groups.get(g).push(c); }
  return [...groups].map(([g, l]) => [h('h5.mi-group', {}, g), l.map(c => pickRow(c, () => { menu.close(); addAt(c, at); }))]);
}
function addAt(c, at) {
  const o = makeObject(c); o.id = newId();
  const sn = snap(S.d, o, at[0], at[1], { tol: 600, wall: c.product ? true : c.item.wall });
  Object.assign(o, pos(sn));
  adaptPlacement(o, { wall: sn.wall || null });
  S.d.objects.push(o); S.sel = { type: 'object', id: o.id }; S.bay = null; commit();
}
function emptyMenu(at) {
  const draw = (ic, t, tool) => menu.item(icon(ic), t, () => setTool(tool)), in2 = view !== '3d' && view !== 'md';
  return [menu.head('Bản vẽ'), at && menu.item(icon('wall'), 'Vẽ tường từ điểm này', () => wallFrom(at)), draw('arc', 'Vẽ tường cong', newWall(true)), draw('rect', 'Kéo khung phòng chữ nhật', { kind: 'rect' }), draw('pen', 'Vẽ phòng từng góc', { kind: 'draw', pts: [] }), menu.item(icon('home'), 'Nhập kích thước phòng', () => { tab = 'phong'; find = ''; toggle('lib', true); libBox.querySelector('[data-f=Ngang]')?.focus(); }), menu.sep(),
    S.d.rooms.length > 0 && menu.item(icon('map'), S.focus ? `Đổi phòng tập trung (${S.focus.name})` : 'Sơ đồ phòng (thiết kế riêng từng phòng)', () => { const b = bar.querySelector('.tk-rmap-btn'); if (b) openRoomMap(b); }),
    S.focus && menu.item(icon('fit'), 'Thoát tập trung (xem tất cả phòng)', () => setFocusRoom(null)),
    in2 && [menu.item(null, 'Hiện số đo', () => { plan.dims = !plan.dims; paint(); toolbar(); menu.refresh(); }, { on: plan.dims }), menu.item(null, 'Bắt điểm', () => { plan.magnet = !plan.magnet; toolbar(); menu.refresh(); }, { on: plan.magnet, key: 'F3' }), menu.item(null, 'Giữ góc khi kéo', () => { plan.keep = !plan.keep; toolbar(); menu.refresh(); }, { on: plan.keep })],
    v3 && !flat() && [
      menu.item(null, 'Bấm mở từng tủ, cửa', () => { setOpenMode(!v3.openMode); menu.refresh(); }, { on: v3.openMode }),
      v3.openCount() > 0 && menu.item(icon('open'), `Đóng tất cả cánh (${v3.openCount()})`, () => { v3.setOpen(false); toolbar(); panel(); hint(); drawPill(); menu.refresh(); }),
      menu.item(icon('open'), 'Mở tất cả tủ, cửa', () => { v3.setOpen(true); toolbar(); panel(); hint(); drawPill(); menu.refresh(); }),
    ], menu.sep(),
    menu.item(icon('fit'), 'Vừa màn hình', fit), v3 && S.d.rooms.length > 0 && menu.item(icon('walk'), 'Đi trong phòng', walk), v3 && menu.item(icon('cam'), 'Lưu ảnh 3D', photo), menu.item(icon('bill'), 'Khối lượng và giá', () => toggle('pan', true))];
}
function drawMenu() {
  const t = plan.tool; if (!t) return null; const n = t.pts?.length || 0;
  return [menu.head(t.kind === 'rect' ? 'Kéo khung chữ nhật' : t.kind === 'draw' ? 'Đang vẽ phòng' : 'Đang vẽ tường', n > 1 ? `${n} điểm` : ''),
    t.kind === 'wall' && t.ids.length > 0 && menu.item(icon('check'), 'Xong', () => setTool(null), { key: 'Enter' }), t.kind === 'draw' && menu.item(icon('check'), 'Khép phòng', finishDraw, { off: n < 3 }),
    n > 0 && menu.item(icon('undo'), 'Bỏ điểm vừa bấm', stepBack), t.kind === 'wall' && [menu.item(null, 'Tường cong', () => { t.curve = !t.curve; t.end = null; hint(); library(); menu.refresh(); }, { on: !!t.curve })], menu.sep(), menu.item(icon('x'), 'Thôi, không vẽ nữa', () => setTool(null), { key: 'Esc' })];
}
/** Bỏ điểm vừa bấm khi đang vẽ; với tường tự do thì bỏ luôn đoạn cuối. */
function stepBack() {
  const t = plan.tool; if (t.end) t.end = null; else { t.pts.pop(); if (t.kind === 'wall' && t.ids.length) { const last = t.ids.pop(); t.arcs.pop(); S.d.walls = S.d.walls.filter(w => w.id !== last); commit(); } }
  t.next = null; hint(); paint();
}
/** Nhãn nổi của vật đang chọn khi bảng thông số đang đóng. */
function drawPill() {
  const s = S.sel, o = S.picked(); let t = '', n = '';
  if (s && !root.classList.contains('pan') && !plan?.tool && !S.placing) {
    if (o) { t = nameOf(o); n = S.sizable(o) ? sizeText(o) : ''; } else if (s.type === 'opening') { const [, q] = S.opening(s.id); if (q) { t = DOORS[q.kind].name; n = `${fmt(q.w)} × ${fmt(q.h)} mm`; } }
    else { const r = (s.type === 'free' ? S.d.walls : S.d.rooms).find(q => q.id === s.id); if (r) { const w = s.type === 'room' ? null : walls(r)[s.wall || 0]; t = s.type === 'free' ? 'Tường tự do' : s.type === 'wall' ? `Tường ${s.wall + 1}, ${r.name}` : r.name || 'Phòng'; n = w ? `dài ${fmt(w.len)}, dày ${fmt(w.thick)} mm` : `cao ${fmt(r.h)} mm`; } }
  }
  pill.hidden = !t; if (!t) return;
  if (view === 'md' && o) { pill.hidden = true; return; }
  const toFace = view !== 'md' && (o ? S.sizable(o) && (() => toDetail(o)) : (s.type === 'wall' || s.type === 'free') && (() => toWall((s.type === 'free' ? S.d.walls : S.d.rooms).find(q => q.id === s.id), s.wall || 0)));
  const openDoor = !o && s?.type === 'opening' ? S.opening(s.id)[1] : null;
  const openAct = v3 && !flat() && (o && canOpenObj(o)
    ? [v3.isObjectOpen(o.id) ? 'Đóng cánh' : 'Mở cánh', () => toggleOpenObj(o)]
    : openDoor && openDoor.kind !== 'trong'
      ? [v3.isOpeningOpen(openDoor.id) ? 'Đóng cửa' : 'Mở cửa', () => toggleOpenDoor(openDoor)]
      : null);
  pill.replaceChildren(...[h('span', {}, h('b', {}, t), h('small', {}, n)), openAct && h('button', { type: 'button', onclick: openAct[1] }, openAct[0]), toFace && h('button', { type: 'button', onclick: toFace }, 'Mặt đứng'), h('button', { type: 'button', onclick: e => menuForSel(e.currentTarget), 'aria-haspopup': 'menu' }, 'Tuỳ chỉnh'), btn('side', 'Mở bảng thông số', () => toggle('pan', true))].filter(Boolean));
}

// ------------------------------------------------------------- Phím tắt
addEventListener('keydown', e => {
  if (cpPop || craft?.isOpen || renderAI?.isOpen) return;
  if (e.target.matches('input, textarea, select')) { if (e.key === 'Enter' && e.target.matches('.tk-pan input, .tk-name')) e.target.blur(); return; }
  const o = S.picked(), k = e.key.toLowerCase(), cmd = e.ctrlKey || e.metaKey, arrow = { arrowleft: [-1, 0], arrowright: [1, 0], arrowup: [0, -1], arrowdown: [0, 1] }[k];
  if (e.key === 'Escape') { if (S.placing) cancelPlacing(); else if (plan.tool) setTool(null); else if (v3?.walk) v3.stopWalk(); else if (v3?.openMode) setOpenMode(false); else S.pick(null); }
  else if (cmd && k === 'z') { e.preventDefault(); if (e.shiftKey) back(redo, undo); else back(undo, redo); } else if (cmd && k === 'y') { e.preventDefault(); back(redo, undo); }
  else if (k === 'contextmenu' || (e.key === 'F10' && e.shiftKey)) { if (S.sel) { e.preventDefault(); menuForSel(); } }
  else if (cmd && k === 'd' && S.sel?.type === 'opening') { e.preventDefault(); twinDoor(...S.opening(S.sel.id)); }
  else if (cmd && k === 'd' && o) { e.preventDefault(); duplicate(o); }
  else if (e.key === 'F3') { e.preventDefault(); plan.magnet = !plan.magnet; toolbar(); }
  else if (!cmd && /^\d$/.test(e.key) && plan.tool?.pts?.length) { const f = hintBar.querySelector('input'); if (f) { e.preventDefault(); f.focus(); f.value = e.key; } }
  else if (e.key === 'Enter' && plan.tool?.kind === 'wall') setTool(null);
  else if (cmd) { /* phím tắt của trình duyệt */ }
  else if (v3?.walk && arrow) { e.preventDefault(); if (arrow[0]) { v3.walk.yaw -= arrow[0] * 0.12; v3.look(); } else v3.step(-arrow[1] * 0.2, 0); }
  else if (e.key === 'Delete' || e.key === 'Backspace') { if (S.sel && S.sel.type !== 'wall') { e.preventDefault(); remove(); } }
  else if (k === 'o' && v3) {
    if (o && canOpenObj(o)) { e.preventDefault(); toggleOpenObj(o); }
    else if (S.sel?.type === 'opening') { const [, op] = S.opening(S.sel.id); if (op && op.kind !== 'trong') { e.preventDefault(); toggleOpenDoor(op); } }
  }
  else if (k === 'r' && S.placing?.combo) { e.preventDefault(); rotatePlacing(); }
  else if (k === 'r' && o) rotate(o, 90);
  else if (arrow && o) {
    e.preventDefault(); const n = e.shiftKey ? 100 : e.altKey ? 1 : 10;
    const targets = S.moveGroup && o.group ? S.groupPeers(o) : [o];
    for (const q of targets) { q.x += arrow[0] * n; q.y += arrow[1] * n; }
    commit();
  }
  else if (arrow && (S.sel?.type === 'free' || S.sel?.type === 'wall')) {
    // Nhích tường đang chọn theo phương vuông góc với nó; tường rời đi được cả dọc.
    const s = S.sel, r = s.type === 'free' ? S.d.walls.find(w => w.id === s.id) : S.d.rooms.find(q => q.id === s.id), i = s.wall || 0, w = walls(r)[i], n = e.shiftKey ? 100 : e.altKey ? 1 : 10, k = arrow[0] * w.n[0] + arrow[1] * w.n[1]; e.preventDefault();
    if (Math.abs(k) > 0.3) { const to = pushWall(S.d, r, i, Math.sign(k) * n); if (!to) { toast('Không dời thêm được vì tường nối vào quá ngắn'); return; } if (!r.a) S.sel = { ...s, wall: to(i) }; commit(); }
    else if (r.a && !attached(S.d, r)) { slideWall(S.d, r, Math.sign(arrow[0] * w.u[0] + arrow[1] * w.u[1]) * n); commit(); }
  }
});

// ------------------------------------------------------------- Khởi động
(async () => {
  let D, colorsData;
  try {
    [D, colorsData] = await Promise.all([
      api(`/thiet-ke/${id}/du-lieu?slim=1`).then(r => r.json()),
      fetchColors(false).catch(() => null),
    ]);
    if (colorsData && D.library_rev && colorsData.rev !== D.library_rev) {
      colorsData = await fetchColors(true, D.colorsUrl || '/api/colors').catch(() => colorsData);
    }
    if (!colorsData || !Array.isArray(colorsData.colors) || !colorsData.colors.length) {
      D = await api(`/thiet-ke/${id}/du-lieu`).then(r => r.json());
    }
  } catch (e) { root.replaceChildren(h('p.empty', {}, 'Không mở được bản vẽ: ' + e.message)); return; }
  applyCatalog(D, colorsData);
  S.d = D.design; S.info = D.info; rev = D.rev; base = JSON.stringify(S.d);
  try { view = localStorage.getItem('tk-view') || (innerWidth < 900 ? '2d' : 'both'); } catch { /* bỏ qua */ }
  if (innerWidth < 900 && view === 'both') view = '2d';
  walkPad.append(...[['↑', .35, 0, 0], ['↺', 0, 0, .3], ['↻', 0, 0, -.3], ['↓', -.35, 0, 0]].map(([t, f, s, a]) => h('button', { 'aria-label': { '↑': 'Tiến', '↓': 'Lùi', '↺': 'Quay trái', '↻': 'Quay phải' }[t], onclick: () => { if (a) { v3.walk.yaw += a; v3.look(); } else v3.step(f, s); } }, t)), h('button.primary', { onclick: () => v3.stopWalk() }, 'Thoát'));
  P2.append(aid2); P3.append(walkPad, aid3);
  craft = crafts({
    h, S, C, icon, menu, block, chips, mm, count, check, toast, commit, own,
    spec: specOf, byParts, cabinet, name: nameOf, lay: o => layOf(o)?.lay || null, bay: o => S.bayOf(o),
    hex: c => colorHex(c, '#f3f1ec'), resolveColor, resolveBoardForColor, defaultCoatedBoard, edgeForBoardColor,
    colorPicker: (label, cur, set, emptyLabel) => colorPicker(label, C.finishes, cur, set, { emptyLabel, noCommit: true, focusKey: 'pe-color' }),
    closeColorPop, isColorPopOpen: () => !!cpPop,
    panel, paint, roomOf: o => roomFor(S.d, o), undo: again => (again ? back(redo, undo) : back(undo, redo)),
    handles: o => { const s = specOf(o); return select('Mẫu tay nắm thanh', C.handles, s.handle, v => { if (!o.spec) o.spec = copy(s); o.spec.handle = v; }, 'Không'); },
  });
  renderAI = createRenderAI({
    h, icon, api, toast,
    getDesignId: () => id,
    getDesign: () => S.d,
    getSel: () => S.sel,
    isWalkMode: () => !!v3?.walk,
    getCurrentCam: () => (v3 ? v3.currentCamera() : null),
    captureShot: (camSpec, w, hPx) => (v3 ? (v3.sync(), v3.shotWith(camSpec, w, hPx)) : ''),
    applyCamera3D: camSpec => { if (v3) { if (flat()) setView('both'); v3.applyShot(camSpec); } },
    flushDesign: flush,
    getAiMeta: () => C.ai,
    fileName,
  });
  md = elevations({
    h, icon, btn, S, menu, under, points: POINTS, name: nameOf, spec: specOf, byParts,
    lay: o => layOf(o)?.lay || null, bayBox, bayAct, editBayWidth, shelfYsOf,
    focusRoomId: () => S.focus?.roomId || null,
    get aliases() { return C.colorAliases || {}; },
    get defaultWhite() { return C.defaultWhite || 'ac-101sh'; },
    resolveColor,
    hex: c => colorHex(Array.isArray(c) ? c[0] : c, '#d8d2c8'),
    finish: c => colorLabel(Array.isArray(c) ? c[0] : c),
    board: c => C.board.get(c), hardware: c => C.hwMap.get(c), company: () => C.company, print: printPages,
    setBay: (oid, i, t, z) => { S.bay = { id: oid, i, t, z }; objTab = 'khoang'; panel(); paint(); },
    openPanel: () => toggle('pan', true), showMenu,
    opening: o => {
      const [r, q] = S.opening(o.id), w = walls(r)[q.wall], s = q.at + (q.flip ? q.w : 0);
      return {
        kind: q.kind, name: DOORS[q.kind].name.replace(' / ban công', ''),
        leaves: q.kind === 'trong' ? 1 : q.leaves || (q.kind === 'lua' ? Math.max(2, Math.round(q.w / 1100)) : q.kind === 'so' ? Math.max(1, Math.round(q.w / 750)) : 1),
        leaf: colorHex(q.color || defWood(), '#c8a06c'),
        frame: q.kind === 'di' ? '#f1ede5' : (q.color ? colorHex(q.color, '#55555a') : '#55555a'),
        hinge: [w.a[0] + w.u[0] * s, w.a[1] + w.u[1] * s],
      };
    },
  });
  views.append(P2, P3, md.box); stage.append(views, focusBadge, hintBar, pill); stage.dataset.view = view; root.replaceChildren(bar, libBox, stage, panBox, sheet); document.body.classList.add('tk-page');
  if (!small()) {
    const wantPan = recall('tk-pan') === '1';
    const wantLib = (recall('tk-lib') ?? (S.d.rooms.length ? '0' : '1')) === '1';
    if (wantPan) root.classList.add('pan');
    if (wantLib && !(compact() && wantPan)) root.classList.add('lib');
  }
  // Khi đang đặt đồ, vùng vẽ nhận thao tác trước cả hai khung nhìn.
  for (const t of ['pointerdown', 'pointermove', 'pointerup']) views.addEventListener(t, e => { if (!S.placing || document.body.classList.contains('tk-drag')) return; e.stopPropagation(); if (e.button === 2) { if (t === 'pointerup') cancelPlacing(); return; } if (t !== 'pointerup' || e.pointerType === 'touch') placeAt(e); if (t === 'pointerup' && S.placing?.on) drop(); }, true);
  // Chạm vào bản vẽ thì đóng ngăn kéo trên màn hình nhỏ.
  views.addEventListener('pointerdown', () => { if (!small()) return; const was = root.classList.contains('pan'); root.classList.remove('lib', 'pan'); if (was) panel(); });
  views.addEventListener('contextmenu', e => e.preventDefault());
  views.addEventListener('dblclick', e => {
    if (S.sel && !plan.tool && !v3?.walk && e.target.matches('canvas')) {
      if (S.bay) objTab = 'khoang';
      toggle('pan', true);
      if (S.bay) setTimeout(() => panBox.querySelector('[data-k=khoang]')?.scrollIntoView({ behavior: 'smooth', block: 'nearest' }), 40);
    }
  });
  const checkLib = () => { if (!document.hidden && Date.now() - lastLibCheck > 3000) reloadCatalog(true); };
  addEventListener('focus', checkLib);
  document.addEventListener('visibilitychange', checkLib);
  plan = new Plan(P2.querySelector('canvas'), S);
  try { v3 = new View3D(P3.querySelector('canvas'), S); S.onWalk = () => { walkPad.hidden = true; toolbar(); }; }
  catch (e) { console.warn(e); P3.replaceChildren(h('p.empty', {}, 'Máy này chưa bật được đồ hoạ 3D (WebGL). Mặt bằng, khối lượng và báo giá vẫn dùng bình thường.')); }
  toolbar(); library(); renderPanel(); plan.size(); if (view === 'md') md.follow(); if (v3) { v3.size(); v3.sync(); v3.fit(); }
  root.dataset.ready = '1';
  if (v3) {
    const todo = [...(C.combos || []), ...C.products, ...C.decors];
    setTimeout(async () => {
      await S.mats?.preload?.(cardColorIds(todo))?.catch?.(() => {});
      await S.mats?.whenReady?.()?.catch?.(() => {});
      const t = new Thumbs(S.mats);
      const next = () => {
        const end = performance.now() + 14;
        while (todo.length && performance.now() < end) {
          const c = todo.shift();
          try { const u = renderCardThumb(t, c); if (u) { thumbs.set(cardKey(c), u); const im = libBox.querySelector(`[data-thumb="${CSS.escape(cardKey(c))}"] img`); if (im) im.src = u; } } catch (e) { console.warn(cardKey(c), e); }
        }
        if (todo.length) setTimeout(next, 8); else { t.free(); root.dataset.thumbs = '1'; }
      };
      next();
    }, 60);
  }
})();

// Tuỳ biến tấm ván: kiểu cánh, tay nắm, bo đầu tủ, bộ phong cách, và cửa sổ khoét lỗ, bo góc từng tấm.
// Ở đây chỉ ghi lựa chọn vào cấu tạo tủ; đường cắt, tiền công, lỗ khoan đều do lõi Rust tính lại.
import { svgPath, rectPath } from './panel.js';
import { clamp, fmt, readMm } from './geom.js';
import { zone, cabin, endsOf } from './cabin.js';

const NS = 'http://www.w3.org/2000/svg', copy = v => structuredClone(v);
const E = (tag, at = {}, ...kids) => { const n = document.createElementNS(NS, tag); for (const [k, v] of Object.entries(at)) if (v !== undefined && v !== null) n.setAttribute(k, v); n.append(...kids); return n; };
const range = (n, f) => Array.from({ length: n }, (_, i) => f(i));

// ------------------------------------------------------------- Hình nhỏ của kiểu cánh, tay nắm
const DOOR = {
  phang: () => [], khung: () => [['rect', { x: 6, y: 6, width: 18, height: 30 }]],
  phao: () => [['rect', { x: 4, y: 4, width: 22, height: 34 }], ['rect', { x: 8, y: 8, width: 14, height: 26, rx: 1 }], ['rect', { x: 10, y: 10, width: 10, height: 22 }]],
  soi: () => range(5, i => ['path', { d: `M${5 + i * 5} 1V41` }]), lam: () => range(6, i => ['rect', { x: 3.5 + i * 4, y: 3, width: 3, height: 36, rx: 1.5, class: 'dam' }]),
  lasach: () => [['rect', { x: 5, y: 5, width: 20, height: 32 }], ...range(7, i => ['path', { d: `M5 ${9 + i * 4}H25` }])],
  kinh: () => [['rect', { x: 5, y: 5, width: 20, height: 32, class: 'kinh' }], ['path', { d: 'M9 24 19 10M13 27 21 16', class: 'sang' }]],
  vom: () => [['path', { d: 'M5 37V15a10 10 0 0 1 20 0V37Z', class: 'kinh' }]],
  may: () => [['rect', { x: 5, y: 5, width: 20, height: 32, class: 'may' }], ...range(5, i => ['path', { d: `M${5 + i * 4} 5V37` }]), ...range(8, i => ['path', { d: `M5 ${5 + i * 4}H25` }])],
  guong: () => [['rect', { x: 2, y: 2, width: 26, height: 38, class: 'guong' }], ['path', { d: 'M6 30 22 8M12 34 25 17', class: 'sang' }]],
};
const PULL = {
  thanh: () => [['rect', { x: 22, y: 14, width: 2.2, height: 14, rx: 1, class: 'nam' }]], num: () => [['circle', { cx: 23, cy: 21, r: 2.6, class: 'nam' }]],
  dai: () => [['rect', { x: 22.5, y: 4, width: 2, height: 34, rx: 1, class: 'nam' }]], am: () => [['rect', { x: 19, y: 13, width: 6, height: 16, rx: 1.5, class: 'nam' }], ['rect', { x: 20.5, y: 15, width: 3, height: 12, class: 'lo' }]],
  mep: () => [['rect', { x: 26, y: 1, width: 3, height: 40, class: 'nam' }]], gola: () => [['rect', { x: 1, y: 1, width: 28, height: 5, class: 'nam' }]],
  khoet: () => [['path', { d: 'M29 14a7 7 0 0 0 0 14Z', class: 'lo' }]], mang: () => [['rect', { x: 24, y: 9, width: 6, height: 24, rx: 2.5, class: 'lo' }]],
  vat: () => [['path', { d: 'M24 1h5v40h-5z', class: 'dam' }], ['path', { d: 'M24 1V41' }]], lo: () => [['circle', { cx: 23, cy: 21, r: 3, class: 'lo' }]],
  khe: () => [['rect', { x: 21, y: 13, width: 4.5, height: 16, rx: 2.2, class: 'lo' }]], nhan: () => [['circle', { cx: 24, cy: 21, r: 4 }], ['circle', { cx: 24, cy: 21, r: 1.4, class: 'nam' }]], khong: () => [['path', { d: 'M20 17l8 8M28 17l-8 8' }]],
};
const PULL_POS = {
  'tu-dong': () => [['rect', { x: 20, y: 10, width: 2.2, height: 10, rx: 1, class: 'nam' }], ['path', { d: 'M8 15h8M12 11v8', stroke: '#8f8475', 'stroke-width': 1.2 }]],
  tren: () => [['rect', { x: 7, y: 4.5, width: 12, height: 2.4, rx: 1, class: 'nam' }]],
  duoi: () => [['rect', { x: 7, y: 23.1, width: 12, height: 2.4, rx: 1, class: 'nam' }]],
  trai: () => [['rect', { x: 4.5, y: 9, width: 2.4, height: 12, rx: 1, class: 'nam' }]],
  phai: () => [['rect', { x: 19.1, y: 9, width: 2.4, height: 12, rx: 1, class: 'nam' }]],
};
const posPic = (c, tone) => E('svg', { viewBox: '0 0 26 30', class: 'ck pos', 'aria-hidden': 'true' }, E('rect', { x: 1.5, y: 1.5, width: 23, height: 27, rx: 1.5, class: 'nen', fill: tone }), ...(PULL_POS[c] ? PULL_POS[c]() : []).map(([t, a]) => E(t, a)));
const POS_SHORT = { 'tu-dong': 'Tự động', tren: 'Trên', duoi: 'Dưới', trai: 'Trái', phai: 'Phải' };
const pic = (list, tone) => E('svg', { viewBox: '0 0 30 42', class: 'ck', 'aria-hidden': 'true' }, E('rect', { x: 1, y: 1, width: 28, height: 40, class: 'nen', fill: tone }), ...list.map(([t, a]) => E(t, a)));
const TIP = [['', 'Vuông', 'M3 3H37V23H3Z'], ['bo', 'Bo tròn', 'M3 3H37V6A17 17 0 0 1 20 23H3Z'], ['vat', 'Vát góc', 'M3 3H37V10L24 23H3Z']];

/** Bộ phong cách: một lần bấm đổi kiểu cánh, tay nắm, màu. `son` = cánh phải sơn vì có phay mặt. */
const SETS = [
  ['Tối giản', 'phang', 'gola', 'ac-mel-ms-269-sh', 'ac-mel-ms-lq240'], ['Hiện đại vân gỗ', 'phang', 'vat', 'ac-440rl', 'ac-mel-ms-lq240'], ['Bắc Âu', 'khung', 'num', 'ac-mel-ms-9205-s', 'ac-388ev', 1], ['Nhật Bản', 'soi', 'lo', 'ac-388ev', 'ac-mel-ms-9205-s', 1],
  ['Japandi', 'lam', 'khoet', 'mp-mel-mh202', 'ac-mel-ms-245-ap', 1], ['Tân cổ điển', 'phao', 'num', 'ac-101sh', 'ac-101sh', 1], ['Đông Dương', 'may', 'num', 'bt-mel-bt-07', 'ac-mel-ms-245-ap', 1], ['Đồng quê', 'khung', 'am', 'ac-mel-ms-216-zn', 'ac-mel-ms-245-ap', 1],
  ['Sang trọng', 'phang', 'dai', 'ac-lam-lf-7403-hg', 'ac-mel-ms-230-sc05'], ['Công nghiệp', 'phang', 'mep', 'ac-mel-ms-lux458-mtl', 'ac-mel-ms-230-sc05'], ['Vòm Địa Trung Hải', 'vom', 'num', 'ac-mel-ms-9205-s', 'ac-mel-ms-220-1-mm', 1], ['Pastel', 'phang', 'khoet', 'gml-mel-ml-217', 'ac-101sh'],
];

const NAMES = { 0: ['trái', 'phải'], 1: ['dưới', 'trên'], 2: ['sau', 'trước'] }, LONG = { 0: 'Ngang', 1: 'Cao', 2: 'Sâu' };
const FRONTS = {
  'Cánh tủ': 'Cánh', 'Mặt ngăn kéo': 'Ngăn kéo', 'Cánh nâng': 'Cánh nâng', 'Mặt giả': 'Mặt giả', 'Cánh lùa': 'Cánh lùa', 'Cánh chéo': 'Cánh',
  'Cánh trên gập đôi': 'Cánh trên', 'Cánh dưới gập đôi': 'Cánh dưới', 'Cánh nâng khoang giá bát': 'Cánh nâng', 'Cánh khoang giá bát': 'Cánh',
  'Cánh nâng khoang hút mùi': 'Cánh nâng', 'Cánh khoang hút mùi': 'Cánh',
};
/** Khoá tấm: nơi chứa (khoang, ô), tên và số thứ tự. */
export function readKey(key) {
  const m = /^(?:(s|ex)|c(\d+)\.(\d+)|z(\d+)\.(\d+)\.(\d+))\/(.*)#(\d+)$/.exec(key || ''); if (!m) return null; const n = m.slice(2, 7).map(v => (v === undefined ? null : +v));
  return { at: n[2] !== null ? 'z' : n[0] !== null ? 'c' : m[1], i: n[2] ?? n[0], t: n[3] ?? n[1], z: n[4], name: m[7], n: +m[8], on: `${m[7]}#${m[8]}` };
}

/** `x`: các hàm và trạng thái của trang thiết kế. */
export function crafts(x) {
  const { h, S, C, menu, block, chips, mm, count, check, toast, commit, own } = x;
  const spec = o => x.spec(o), lua = o => spec(o).sliding > 0 && spec(o).shape === 'thung', split = o => spec(o).shape === 'thung' && !lua(o);
  const styled = o => x.byParts(o) && ['thung', 'goc'].includes(spec(o)?.shape) && !!spec(o).front;
  const labelOf = (list, c) => list.find(q => q[0] === c)?.[1] || '';
  const panels = o => S.shape(o).panels || [];
  const part = o => (S.part?.id === o.id ? panels(o).find(p => p.key === S.part.key) || null : null);
  const nice = p => { const k = readKey(p.key), f = k && FRONTS[k.name]; return (f || p.name).replace(/ \(.*/, ''); };
  /** Danh sách ô của khoang `i`, thùng `t`; ghi thì tạo ô nếu khoang còn để mặc định. */
  const slots = (o, i, t, make) => { const c = make ? own(o) : spec(o).cabins; if (!c?.[i]) return null; const l = c[i][t ? 'up' : 'zones']; if (!l.length && make) l.push(...(x.lay(o)?.bays[i]?.tiers[t] || []).map(q => copy(q.zone))); return l; };

  // ---- Kiểu cánh, tay nắm
  const leaf = o => { const p = part(o), k = p && readKey(p.key); return k && FRONTS[k.name] && (k.at === 'z' || k.name === 'Cánh lùa') ? { ...k, p } : null; };
  const defField = f => (f === 'pull_pos' ? 'tu-dong' : undefined);
  /** Kiểu đang dùng ở phạm vi `at`. */
  function now(o, at, f) {
    const s = spec(o), k = leaf(o), b = x.bay(o), base = s[f] ?? defField(f);
    if (at === 'tu' || (!split(o) && at !== 'canh')) return base;
    if (lua(o)) return s.leaves?.[k?.n]?.[f] || base; const q = at === 'canh' || (k && at === 'o') ? k : b, z = q && slots(o, q.i, q.t)?.[q.z]; return (at === 'canh' && z?.leaves?.[k.n]?.[f]) || z?.[f] || base;
  }
  const trim = l => { while (l.length && !Object.keys(l.at(-1)).length) l.pop(); return l; };
  const strip = (z, f) => { delete z[f]; if (z.leaves) z.leaves = trim(z.leaves.map(l => { const q = { ...l }; delete q[f]; return q; })); };
  function put(o, at, f, v) {
    if (at !== 'tu' && split(o) && !own(o)) return; const s = o.spec || (o.spec = copy(spec(o))), k = leaf(o), b = k || x.bay(o), base = s[f] ?? defField(f);
    if (at === 'tu') { strip(s, f); s[f] = v; for (const c of s.cabins || []) for (const z of [...c.zones, ...c.up]) strip(z, f); return; }
    const one = (z, j, up) => { z.leaves = z.leaves || []; while (z.leaves.length <= j) z.leaves.push({}); if (v === up) delete z.leaves[j][f]; else z.leaves[j][f] = v; trim(z.leaves); };
    if (lua(o)) { one(s, k.n, base); return; }
    const each = z => { strip(z, f); if (v !== base) z[f] = v; };
    if (at === 'canh') { const z = slots(o, k.i, k.t, true)[k.z]; one(z, k.n, z[f] || base); } else if (at === 'o') each(slots(o, b.i, b.t, true)[b.z]); else for (const t of (x.lay(o)?.tiers || [0]).keys()) slots(o, b.i, t, true).forEach(each);
  }
  let scope = 'tu', seenKey = '';
  function scopes(o) {
    const k = leaf(o), b = split(o) && (k || x.bay(o)), list = [k && ['canh', k.name === 'Mặt ngăn kéo' ? 'Ngăn này' : 'Cánh này'], b && ['o', 'Cả ô'], b && ['khoang', 'Cả khoang'], ['tu', 'Cả tủ']].filter(Boolean), key = o.id + '|' + (k ? S.part.key : b ? 'b' : '');
    if (seenKey !== key) { seenKey = key; scope = list[0][0]; } if (!list.some(q => q[0] === scope)) scope = list[0][0]; return list;
  }
  const redraw = () => { menu.refresh(); x.panel(); };
  const pickScope = o => { const l = scopes(o); return l.length > 1 && h('div.tk-seg', { role: 'group', 'aria-label': 'Áp dụng cho' }, l.map(([v, t]) => h('button' + (v === scope ? '.on' : ''), { type: 'button', 'aria-pressed': String(v === scope), onclick: () => { scope = v; redraw(); } }, t))); };
  const grid = (o, f, list, draw) => { const cur = now(o, scope, f); return h('div.ck-luoi', { role: 'group', 'aria-label': f === 'style' ? 'Kiểu cánh' : 'Kiểu tay nắm' }, list.map(([c, name]) => h('button' + (c === cur ? '.on' : ''), { type: 'button', title: name, 'aria-pressed': String(c === cur), onclick: () => { put(o, scope, f, c); commit(); } }, draw(c), h('span', {}, name)))); };
  const coated = o => { const m = C.boardMeta?.[spec(o).front]; return m ? !!m.coated : /melamine|acrylic|laminate/i.test(C.board.get(spec(o).front) || ''); };
  const paintId = () => C.bindings?.paint_board || 'son18';
  const isGlass = id => { const m = C.boardMeta?.[id]; return m ? !!m.glass : /kính/i.test(C.board.get(id) || ''); };
  function paintNote(o) {
    const cur = now(o, scope, 'style'); if (!C.milled.includes(cur) || !coated(o)) return null;
    const pid = paintId(), pname = C.board.get(pid);
    return h('div.tk-warn', {}, `Kiểu này phay vào mặt ván. ${C.board.get(spec(o).front)} đã phủ sẵn nên phay sẽ lộ lõi. `, pname && h('button', { type: 'button', onclick: () => { const q = (o.spec ||= copy(spec(o))); q.front = pid; const ed = C.boardMeta?.[pid]?.default_edge; if (ed) q.front_edge = ed; commit(); } }, `Đổi sang ${pname}`));
  }
  const stylePart = o => { scopes(o); return [pickScope(o), grid(o, 'style', C.styles, c => pic(DOOR[c](), x.hex(o.color))), paintNote(o)]; };
  const posPart = o => {
    const curPull = now(o, scope, 'pull') || 'thanh';
    if (curPull === 'khong' || curPull === 'nhan') return null;
    const cur = now(o, scope, 'pull_pos') || 'tu-dong';
    const list = C.pullPositions?.length ? C.pullPositions : [['tu-dong', 'Tự động'], ['tren', 'Phía trên'], ['duoi', 'Phía dưới'], ['trai', 'Bên trái'], ['phai', 'Bên phải']];
    return [
      h('h5', {}, 'Vị trí đặt tay nắm'),
      h('div.ck-pos', { role: 'group', 'aria-label': 'Vị trí đặt tay nắm' }, list.map(([c, name]) =>
        h('button' + (c === cur ? '.on' : ''), {
          type: 'button', title: `${name} — đặt lùi mép chuẩn kỹ thuật`, 'aria-pressed': String(c === cur),
          onclick: () => { put(o, scope, 'pull_pos', c); commit(); }
        }, posPic(c, x.hex(o.color)), h('span', {}, POS_SHORT[c] || name))
      )),
      h('small.mute', {}, 'Căn lùi mép chuẩn 39 mm · tự xoay ngang/đứng · cảnh báo nếu trùng cạnh bản lề.'),
    ];
  };
  const pullPart = o => { scopes(o); return [pickScope(o), grid(o, 'pull', C.pulls, c => pic(PULL[c](), x.hex(o.color))), posPart(o), now(o, scope, 'pull') === 'thanh' && x.handles(o)]; };
  const lookText = (o, f) => {
    scopes(o);
    const main = labelOf(f === 'style' ? C.styles : C.pulls, now(o, scope, f)).replace(/ \(.*/, '');
    if (f !== 'pull') return main;
    const pos = now(o, scope, 'pull_pos') || 'tu-dong';
    return pos !== 'tu-dong' && POS_SHORT[pos] ? `${main} · ${POS_SHORT[pos]}` : main;
  };

  // ---- Bộ phong cách
  let wideSet = false;
  function applySet([, style, pull, color, color2, son]) {
    const o = S.picked(), room = wideSet && x.roomOf(o), list = wideSet ? S.d.objects.filter(q => styled(q) && (x.roomOf(q) || null) === (room || null)) : [o];
    const pid = paintId();
    const res = c => (x.resolveColor ? x.resolveColor(c) : c);
    for (const q of list) {
      put(q, 'tu', 'style', style); put(q, 'tu', 'pull', pull);
      const c1 = res(color), c2 = res(color2);
      q.color = c1; q.color2 = c2;
      const s = q.spec, base = C.product.get(q.product.id)?.product.spec || q.product.spec;
      if (s.carcass) {
        const cm2 = C.colorMeta?.[c2];
        const nextC = x.resolveBoardForColor?.(cm2, s.carcass, '');
        if (nextC) { s.carcass = nextC; s.edge = x.edgeForBoardColor(nextC, cm2, s.edge); }
      }
      if (isGlass(s.front)) continue;
      if (son && C.board.has(pid)) {
        s.front = pid;
        const ed = C.boardMeta?.[pid]?.default_edge;
        if (ed) s.front_edge = ed;
      } else if (!son) {
        if (s.front === pid) { s.front = base.front; s.front_edge = base.front_edge; }
        const cm1 = C.colorMeta?.[c1];
        let nextF = x.resolveBoardForColor?.(cm1, s.front, style);
        if (!nextF && (s.front === pid || C.boardMeta?.[s.front]?.surface === 'son')) {
          nextF = x.defaultCoatedBoard?.(cm1) || null;
        }
        if (nextF) { s.front = nextF; s.front_edge = x.edgeForBoardColor(nextF, cm1, s.front_edge); }
      }
    }
    commit(); if (list.length > 1) toast(`Đã đổi phong cách ${list.length} tủ trong phòng`, true);
  }
  const setPart = o => {
    const res = c => (x.resolveColor ? x.resolveColor(c) : c);
    const curCol = res(o.color);
    return [chips('Áp dụng cho', [[false, 'Tủ này'], [true, 'Mọi tủ trong phòng']], wideSet, v => { wideSet = v; redraw(); return false; }),
      h('div.ck-luoi.bo', { role: 'group', 'aria-label': 'Bộ phong cách' }, SETS.map(q => h('button' + (spec(o).style === q[1] && spec(o).pull === q[2] && curCol === res(q[3]) ? '.on' : ''), { type: 'button', title: `${labelOf(C.styles, q[1])}, ${labelOf(C.pulls, q[2])}`, onclick: () => applySet(q) }, pic([...DOOR[q[1]](), ...PULL[q[2]]()], x.hex(q[3])), h('span', {}, q[0])))),
      h('p.mute', {}, 'Đổi kiểu cánh, tay nắm và màu cùng lúc. Kiểu có phay mặt sẽ chuyển ván cánh sang MDF sơn.')];
  };

  // ---- Bo đầu tủ hở
  const tipOf = (o, k) => { const c = spec(o).cabins, b = c?.length ? c[k ? c.length - 1 : 0].tip : null; return b?.side === k + 1 ? b : null; };
  function setTip(o, k, kind) {
    const L = x.lay(o), c = own(o); if (!c || !L) return; const i = k ? c.length - 1 : 0, b = L.bays[i], cur = c[i];
    if (!kind) { if (cur.tip?.side === k + 1) cur.tip = { side: 0, r: 0, flat: false }; commit(); return; }
    if (endsOf(o.spec)[k].blind || endsOf(o.spec)[k].butt) { toast('Đầu này đang ghép góc với tủ khác nên không bo được'); return; }
    const open = b.tiers.every(t => t.every(q => q.zone.kind === 'ho')), tip = { side: k + 1, r: 0, flat: kind === 'vat' };
    if (cur.tip?.side === k + 1) cur.tip = { ...tip, r: cur.tip.r };
    else if (open && !cur.void && !cur.tip?.side) cur.tip = tip;
    else {
      const w = Math.min(o.d, 350), n = o.h > 1500 ? 5 : o.h > 600 ? 2 : 1; if (o.w - w < c.length * 300) { toast('Tủ quá ngắn để thêm khoang bo góc, hãy kéo dài thêm khoảng ' + fmt(w) + ' mm'); return; }
      c.forEach((q, j) => { if (q.w) q.w = Math.max(100, Math.round(L.bays[j].w * (o.w - w) / o.w)); }); if (c.every(q => q.w)) c[k ? 0 : c.length - 1].w = 0;
      const add = { ...cabin([zone('ho', { shelves: n })]), w, tip }; if (L.tiers.length > 1) add.up = [zone('ho')]; if (k) c.push(add); else c.unshift(add); S.bay = null; toast(`Đã thêm khoang hở ${fmt(w)} mm ở đầu ${k ? 'phải' : 'trái'} để bo góc`, true);
    }
    commit();
  }
  const tipPart = o => [0, 1].map(k => { const t = tipOf(o, k), cur = t ? (t.flat ? 'vat' : 'bo') : '', c = o.spec?.cabins; return [h('h5', {}, k ? 'Đầu phải' : 'Đầu trái'),
    h('div.tk-tiles', { role: 'group', 'aria-label': k ? 'Đầu phải' : 'Đầu trái' }, TIP.map(([v, name, d]) => h('button' + (v === cur ? '.on' : ''), { type: 'button', 'aria-pressed': String(v === cur), onclick: () => setTip(o, k, v) }, E('svg', { viewBox: '0 0 40 26', class: 'ck dau', 'aria-hidden': 'true' }, E('path', { d, class: 'nen', transform: k ? undefined : 'translate(40 0) scale(-1 1)' })), h('span', {}, name)))),
    t && c && mm(t.flat ? 'Cạnh vát' : 'Bán kính', t.r || null, v => { c[k ? c.length - 1 : 0].tip.r = v; }, { min: 0, max: 2000, k: 'tip' + k }), t && !t.r && h('small.mute', {}, 'Để trống = hết chiều sâu tủ')]; });

  // ---- Ô rượu, đèn
  const rackPart = (z, q, put1) => [h('h5', {}, 'Đựng rượu, ly'), h('div.tk-kieu', { role: 'group', 'aria-label': 'Đựng rượu, ly' }, C.racks.map(([v, t]) => h('button' + ((z.rack || 'khong') === v ? '.on' : ''), { type: 'button', 'aria-pressed': String((z.rack || 'khong') === v), onclick: () => { put1('rack', v); commit(); } }, t))),
    ['o', 'cheo'].includes(z.rack) && q.h > 700 && mm('Cao phần ô chai', z.rack_h || null, v => { put1('rack_h', v); }, { min: 0, max: q.h, k: 'ruou' }), check('Đèn LED dưới nóc ô', !!z.led, v => { put1('led', v); })];

  // ------------------------------------------------------------- Cửa sổ chỉnh sửa & khoét từng tấm ván
  let dlg = null; // { id, key, tab: 'sua' | 'khoet' | 'them', sel, drag }
  const editablePanels = o => panels(o).filter(p => p.key && p.d[0]);
  const cuttable = o => panels(o).filter(p => p.key && !p.out && p.d[0] && !/ô chai|ô chéo|Vách chéo/.test(p.name));
  const panelEditsOf = o => spec(o).panel_edits || {};
  const extraPanelsOf = o => spec(o).extra_panels || [];
  const editedCount = o => Object.keys(panelEditsOf(o)).length + extraPanelsOf(o).length;
  const isEmptyEdit = e => !e || (!e.board && !e.color && !e.edge && !e.band && !(e.pad || []).some(Boolean) && !(e.shift || []).some(Boolean) && !e.flip_grain && !e.omit && !e.note);
  function mutatePanelEdit(o, key, fn) {
    const s = (o.spec ||= copy(spec(o)));
    s.panel_edits = s.panel_edits || {};
    const cur = copy(s.panel_edits[key] || { board: '', color: '', edge: '', pad: [0, 0, 0, 0], shift: [0, 0, 0], flip_grain: false, omit: false, note: '' });
    if (!cur.pad || cur.pad.length !== 4) cur.pad = [0, 0, 0, 0];
    if (!cur.shift || cur.shift.length !== 3) cur.shift = [0, 0, 0];
    fn(cur);
    if (isEmptyEdit(cur)) delete s.panel_edits[key]; else s.panel_edits[key] = cur;
    commit(); render();
  }
  function resetPanelEdit(o, key) {
    if (!o.spec?.panel_edits?.[key]) return;
    delete o.spec.panel_edits[key];
    commit(); render();
  }

  function holder(o, key, make) {
    const k = readKey(key); if (!k) return null; if (k.at === 's' || k.at === 'ex') return { list: make ? ((o.spec ||= copy(spec(o))).cuts ||= []) : spec(o).cuts || [], on: k.on, put: l => { o.spec.cuts = l; } };
    const box = k.at === 'c' ? (make ? own(o) : spec(o).cabins)?.[k.i] : slots(o, k.i, k.t, make)?.[k.z]; if (!box) return { list: [], on: k.on, put: () => { } };
    return { list: box.cuts || [], on: k.at === 'c' ? `${k.t}/${k.on}` : k.on, put: l => { box.cuts = l; } };
  }
  const cutsOf = (o, key) => { const b = holder(o, key); return b ? b.list.filter(c => c.on === b.on) : []; };
  function write(o, key, list) { const b = holder(o, key, true); b.put([...b.list.filter(c => c.on !== b.on), ...list.map(c => ({ ...c, on: b.on }))]); }
  const place = p => {
    const k = readKey(p.key); if (!k) return p.name;
    const n = nice(p), all = editablePanels(dlgObj()), same = all.filter(q => q.name === p.name && readKey(q.key)?.at === k.at && readKey(q.key)?.i === k.i && readKey(q.key)?.t === k.t && readKey(q.key)?.z === k.z).length;
    const w = k.at === 'ex' ? ' (thêm mới)' : k.at === 's' ? '' : `, khoang ${k.i + 1}${k.t ? ' tầng trên' : ''}${k.at === 'z' && (slots(dlgObj(), k.i, k.t)?.length || 0) > 1 ? ` ô ${k.z + 1}` : ''}`;
    return `${n}${same > 1 ? ' ' + (k.n + 1) : ''}${w}`;
  };
  const dlgObj = () => S.d.objects.find(q => q.id === dlg?.id);
  const dlgPiece = () => { const o = dlgObj(); return o && (editablePanels(o).find(p => p.key === dlg.key) || editablePanels(o)[0] || null); };
  const inside = k => ['tron', 'chunhat', 'bau'].includes(k), biting = k => ['cung', 'mang'].includes(k), corner = k => ['bo', 'vat'].includes(k);
  const edgeName = (p, e) => 'cạnh ' + NAMES[p.ax[e < 2 ? 1 : 0]][e & 1], cornerName = (p, c) => { const a = NAMES[p.ax[0]][c & 1], b = NAMES[p.ax[1]][c >> 1]; return 'góc ' + (p.ax[0] === 0 ? `${b} ${a}` : p.ax[1] === 0 ? `${a} ${b}` : `${a} ${b}`); };
  const spot = (p, c, k) => { const s = p.size[k]; return c.from[k] < 0 ? c.pos[k] : c.from[k] > 0 ? s - c.pos[k] : s / 2 + c.pos[k]; };
  const along = e => (e < 2 ? 0 : 1);
  const face = p => (p.ax[1] === 2 ? 1 : p.ax[0] === 2 ? 3 : p.ax[0] === 1 ? 3 : 1);
  function fresh(p, kind, more = {}) {
    const [l, w] = p.size, m = Math.min(l, w), r5 = v => Math.max(5, Math.round(v / 5) * 5), e = face(p), run = p.size[along(e)], base = { on: '', kind, at: 0, from: [0, 0], pos: [0, 0], a: 60, b: 0, r: 0 };
    const own1 = { tron: { a: Math.min(60, r5(m / 3)) }, chunhat: { a: r5(Math.min(l / 2, 300)), b: r5(Math.min(w / 2, 200)), r: 10 }, bau: { a: r5(Math.min(l / 3, 200)), b: r5(Math.min(w / 4, 80)) }, cung: { at: e, a: r5(Math.min(run * 0.6, p.size[1 - along(e)] * 1.1)), b: 0 }, mang: { at: e, a: r5(Math.min(run / 3, 300)), b: r5(Math.min(p.size[1 - along(e)] / 4, 60)), r: 20 }, bo: { at: e === 1 ? 3 : 1, a: r5(FRONTS[readKey(p.key)?.name] ? Math.min(m / 3, 80) : m / 2) }, vat: { at: e === 1 ? 3 : 1, a: r5(m / 3), b: r5(m / 3) }, vong: { at: e, b: r5(Math.min(run / 8, p.size[1 - along(e)] / 4)) } }[kind];
    const c = { ...base, ...own1, ...more }; if (kind === 'cung' && !c.b) c.b = Math.round(c.a / 2); return c;
  }
  const ADD = [['tron', 'Lỗ tròn', 'M12 12m-6 0a6 6 0 1 0 12 0a6 6 0 1 0 -12 0'], ['chunhat', 'Lỗ chữ nhật', 'M6 8h12v8H6z'], ['bau', 'Lỗ bầu dục', 'M8.5 8h7a4 4 0 0 1 0 8h-7a4 4 0 0 1 0-8z'], ['cung', 'Bán nguyệt ở mép', 'M3 5v14h3a6 6 0 0 1 12 0h3V5z'], ['mang', 'Khoét máng ở mép', 'M3 5v14h4v-5h10v5h4V5z'], ['bo', 'Bo tròn góc', 'M4 5v14h7a9 9 0 0 0 9-9V5z'], ['vat', 'Vát góc', 'M4 5v14h9l7-7V5z'], ['vong', 'Cong cả cạnh', 'M4 5v9q8 9 16 0V5z']];

  function openCut(o, key, tab = 'sua') {
    const list = editablePanels(o); if (!list.length) { toast('Đang dựng tủ, thử lại sau giây lát'); return; } closeCut();
    dlg = { id: o.id, key: list.some(p => p.key === key) ? key : (list.find(p => p.name === 'Hồi tủ' || p.name === 'Đợt') || list[0]).key, tab, sel: -1, back: document.activeElement };
    dlg.el = h('div.kh-nen', { role: 'dialog', 'aria-modal': 'true', 'aria-label': 'Chỉnh sửa & khoét tấm ván' }); dlg.el.addEventListener('pointerdown', e => { if (e.target === dlg.el) closeCut(); });
    dlg.key1 = e => { if (x.isColorPopOpen?.()) return; e.stopPropagation(); if (e.key === 'Escape') { e.preventDefault(); closeCut(); } else if ((e.key === 'Delete' || e.key === 'Backspace') && !e.target.matches('input, select, textarea') && dlg.tab === 'khoet' && dlg.sel >= 0) { e.preventDefault(); drop(); } else if ((e.ctrlKey || e.metaKey) && !(e.target.matches('input') && e.target.value !== e.target.dataset.v) && /^[zy]$/i.test(e.key)) { e.preventDefault(); x.undo(e.key.toLowerCase() === 'y' || e.shiftKey); }
      else if (e.key === 'Tab') { const f = [...dlg.el.querySelectorAll('button:not(:disabled), input, select')], a = document.activeElement; if (!dlg.el.contains(a) || (e.shiftKey ? a === f[0] : a === f.at(-1))) { e.preventDefault(); (e.shiftKey ? f.at(-1) : f[0]).focus(); } } }; addEventListener('keydown', dlg.key1, true);
    document.body.append(dlg.el); S.part = { id: o.id, key: dlg.key }; render(); dlg.el.querySelector('select')?.focus(); x.paint();
  }
  function closeCut() { x.closeColorPop?.(); if (!dlg) return; const b = dlg.back; removeEventListener('keydown', dlg.key1, true); dlg.el.remove(); dlg = null; b?.focus?.({ preventScroll: true }); }
  const save = list => { write(dlgObj(), dlg.key, list); commit(); render(); };
  const drop = () => { const l = cutsOf(dlgObj(), dlg.key); l.splice(dlg.sel, 1); dlg.sel = Math.min(dlg.sel, l.length - 1); save(l); };
  const change = f => { const l = copy(cutsOf(dlgObj(), dlg.key)), c = l[dlg.sel]; if (!c || f(c) === false) return; save(l); };
  const num = (label, v, set, o = {}) => h('label.f', {}, h('span', {}, label), h('span.box', {}, h('input.num', { value: fmt(v), 'data-v': fmt(v), inputMode: 'decimal', 'data-f': 'kh-' + label, onchange: e => { const n = readMm(e.target.value); if (n === null || n < (o.min ?? 1) || n > (o.max ?? 5000)) { toast(`${label}: nhập số từ ${fmt(o.min ?? 1)} đến ${fmt(o.max ?? 5000)} mm`); e.target.value = fmt(v); return; } change(c => set(c, n)); }, onkeydown: e => { if (e.key === 'Enter') e.target.blur(); } }), h('i', {}, 'mm')));
  const signedNum = (label, v, onSet, k, min = -2000, max = 2000) => h('label.f', {}, h('span', {}, label), h('span.box', {}, h('input.num', { value: String(v || 0), 'data-v': String(v || 0), 'data-f': k, onchange: e => { const n = Math.round(Number(e.target.value.replace(',', '.'))); if (!Number.isFinite(n) || n < min || n > max) { toast(`${label}: nhập số từ ${min} đến ${max} mm`); e.target.value = String(v || 0); return; } onSet(n); }, onkeydown: e => { if (e.key === 'Enter') e.target.blur(); } }), h('i', {}, 'mm')));
  const seg = (label, list, cur, set) => h('div.tk-lab', {}, h('span', {}, label), h('div.tk-seg', { role: 'group', 'aria-label': label }, list.map(([v, t]) => h('button' + (v === cur ? '.on' : ''), { type: 'button', 'aria-pressed': String(v === cur), onclick: () => change(c => set(c, v)) }, t))));
  const cap = t => t[0].toUpperCase() + t.slice(1);
  const from = (p, c, k) => [seg(`${LONG[p.ax[k]]}: đo từ`, [[-1, cap(NAMES[p.ax[k]][0])], [0, 'Giữa'], [1, cap(NAMES[p.ax[k]][1])]], c.from[k], (q, v) => { const at = spot(p, q, k), s = p.size[k]; q.from[k] = v; q.pos[k] = Math.round(v < 0 ? at : v > 0 ? s - at : at - s / 2); }), num(`Tâm cách mốc ${LONG[p.ax[k]].toLowerCase()}`, c.pos[k], (q, v) => { q.pos[k] = v; }, { min: c.from[k] ? 0 : -p.size[k] / 2, max: p.size[k] })];
  function fields(p, c) {
    const [L, W] = [LONG[p.ax[0]], LONG[p.ax[1]]], [l, w] = p.size, e = along(c.at), run = p.size[e], deep = p.size[1 - e];
    const edges = biting(c.kind) || c.kind === 'vong' ? seg('Ở cạnh', [0, 1, 2, 3].map(v => [v, cap(NAMES[p.ax[v < 2 ? 1 : 0]][v & 1])]), c.at, (q, v) => { if (along(q.at) !== along(v)) { q.a = Math.min(q.a, Math.round(p.size[along(v)] * 0.8)); q.b = Math.min(q.b, Math.round(p.size[1 - along(v)] / 2)); q.pos = [0, 0]; q.from = [0, 0]; } q.at = v; }) : null;
    const corners = corner(c.kind) ? seg('Ở góc', [0, 1, 2, 3].map(v => [v, cap(cornerName(p, v).slice(4))]), c.at, (q, v) => { q.at = v; }) : null;
    if (c.kind === 'tron') return [num('Đường kính', c.a, (q, v) => { q.a = v; }, { min: 5, max: Math.min(l, w) }), from(p, c, 0), from(p, c, 1)];
    if (inside(c.kind)) return [h('div.tk-2', {}, num(L, c.a, (q, v) => { q.a = v; }, { min: 5, max: l }), num(W, c.b, (q, v) => { q.b = v; }, { min: 5, max: w })), c.kind === 'chunhat' && num('Bo góc trong', c.r, (q, v) => { q.r = v; }, { min: 0, max: 500 }), from(p, c, 0), from(p, c, 1)];
    if (c.kind === 'cung') return [edges, h('div.tk-2', {}, num('Rộng miệng', c.a, (q, v) => { const half = q.b * 2 >= q.a - 1; q.a = v; if (half || q.b * 2 > v) q.b = Math.round(v / 2); }, { min: 20, max: run }), num('Sâu vào', c.b, (q, v) => { q.b = Math.min(v, Math.round(q.a / 2)); }, { min: 5, max: deep })), c.b * 2 < c.a - 1 && h('button', { type: 'button', onclick: () => change(q => { q.b = Math.round(q.a / 2); }) }, 'Thành đúng nửa vòng tròn'), slide(p, c, e)];
    if (c.kind === 'mang') return [edges, h('div.tk-2', {}, num('Rộng miệng', c.a, (q, v) => { q.a = v; }, { min: 10, max: run }), num('Sâu vào', c.b, (q, v) => { q.b = v; }, { min: 5, max: deep - 20 })), num('Bo góc trong', c.r, (q, v) => { q.r = v; }, { min: 0, max: 500 }), slide(p, c, e)];
    if (c.kind === 'bo') return [corners, num('Bán kính', c.a, (q, v) => { q.a = v; }, { min: 5, max: Math.min(l, w) }), h('button', { type: 'button', onclick: () => change(q => { q.a = Math.min(l, w); }) }, `Bo hết cỡ, bán kính ${fmt(Math.min(l, w))}`)];
    if (c.kind === 'vat') return [corners, h('div.tk-2', {}, num(L, c.a, (q, v) => { q.a = v; }, { min: 5, max: l }), num(W, c.b, (q, v) => { q.b = v; }, { min: 5, max: w }))];
    return [edges, num('Độ cong', c.b, (q, v) => { q.b = v; }, { min: 5, max: Math.min(deep - 20, Math.floor(run / 2)) }), h('small.mute', {}, 'Hai đầu cạnh thụt vào bấy nhiêu, giữa cạnh giữ nguyên.')];
  }
  const slide = (p, c, e) => { const s = p.size[e], q = p.ax[e], at = d => (d.from[0] < 0 ? d.pos[0] : d.from[0] > 0 ? s - d.pos[0] : s / 2 + d.pos[0]); return [seg(`${LONG[q]}: đo từ`, [[-1, cap(NAMES[q][0])], [0, 'Giữa'], [1, cap(NAMES[q][1])]], c.from[0], (d, v) => { const m = at(d); d.from[0] = v; d.pos[0] = Math.round(v < 0 ? m : v > 0 ? s - m : m - s / 2); }), num(`Tâm cách mốc ${LONG[q].toLowerCase()}`, c.pos[0], (d, v) => { d.pos[0] = v; }, { min: c.from[0] ? 0 : -s / 2, max: s })]; };
  const sizeOf = c => (c.kind === 'tron' ? `Ø${fmt(c.a)}` : c.kind === 'bo' ? `R${fmt(c.a)}` : c.kind === 'vong' ? `cong ${fmt(c.b)}` : `${fmt(c.a)} × ${fmt(c.b)}`);

  function frame(p) {
    const across = p.ax[0] === 0 || (p.ax[0] === 2 && p.ax[1] === 1) ? 0 : 1, up = 1 - across, sw = p.size[across], sh = p.size[up], room = Math.min(innerWidth < 760 ? innerWidth - 56 : Math.min(innerWidth - 480, 680), 680), k = Math.min((room - 108) / sw, (Math.min(innerHeight - (innerWidth < 760 ? 420 : 250), 540) - 76) / sh, 1), pad = [54, 32], flip = p.ax[up] === 1;
    const P = (a, b) => { const v = [a, b], u = v[across] / 10, t = v[up] / 10; return [pad[0] + u * k, pad[1] + (flip ? sh - t : t) * k]; };
    const back = (X, Y) => { const v = [0, 0]; v[across] = (X - pad[0]) / k; const t = (Y - pad[1]) / k; v[up] = flip ? sh - t : t; return v; }; return { k, P, back, across, up, sw, sh, pad, W: sw * k + pad[0] * 2, H: sh * k + pad[1] * 2 };
  }
  function edgeInfo(p) {
    const lblL = NAMES[p.ax[0]] || ['đầu', 'cuối'], lblW = NAMES[p.ax[1]] || ['sau', 'trước'];
    return [
      { idx: 0, name: cap(lblW[0]), len: p.size[0] },
      { idx: 1, name: cap(lblW[1]), len: p.size[0] },
      { idx: 2, name: cap(lblL[0]), len: p.size[1] },
      { idx: 3, name: cap(lblL[1]), len: p.size[1] },
    ];
  }
  function ghost(p, c, F) {
    const [l, w] = p.size, e = along(c.at), q = (a, b) => F.P(a * 10, b * 10), box = (a, b, r) => { const [x0, y0] = q(a[0], a[1]), [x1, y1] = q(b[0], b[1]); return E('rect', { x: Math.min(x0, x1), y: Math.min(y0, y1), width: Math.abs(x1 - x0), height: Math.abs(y1 - y0), rx: r * F.k }); };
    if (inside(c.kind)) { const [a, b] = [spot(p, c, 0), spot(p, c, 1)], A = c.a / 2, B = (c.kind === 'tron' || !c.b ? c.a : c.b) / 2; return box([a - A, b - B], [a + A, b + B], c.kind === 'chunhat' ? c.r : Math.min(A, B)); }
    const far = c.at & 1, put2 = (s, d) => (e === 0 ? q(s, far ? w - d : d) : q(far ? l - d : d, s)), path = pts => E('path', { d: 'M' + pts.map(v => v.map(n => n.toFixed(1)).join(' ')).join('L') + 'Z' });
    if (biting(c.kind)) {
      const s = p.size[e], m = c.from[0] < 0 ? c.pos[0] : c.from[0] > 0 ? s - c.pos[0] : s / 2 + c.pos[0]; if (c.kind === 'mang') return path([put2(m - c.a / 2, 0), put2(m - c.a / 2, c.b), put2(m + c.a / 2, c.b), put2(m + c.a / 2, 0)]);
      const d = Math.min(c.b, c.a / 2), R = (c.a * c.a / 4 + d * d) / (2 * d), a0 = Math.asin(Math.min(1, c.a / 2 / R)); return path(range(25, i => { const t = -a0 + 2 * a0 * i / 24; return put2(m + R * Math.sin(t), R * Math.cos(t) - (R - d)); }));
    }
    if (corner(c.kind)) {
      const [a, b] = c.kind === 'bo' ? [Math.min(c.a, l, w), Math.min(c.a, l, w)] : [c.a, c.b || c.a], X = v => (c.at & 1 ? l - v : v), Y = v => (c.at & 2 ? w - v : v);
      return path(c.kind === 'vat' ? [q(X(0), Y(0)), q(X(a), Y(0)), q(X(0), Y(b))] : [q(X(0), Y(0)), ...range(13, i => { const t = Math.PI / 2 * i / 12; return q(X(a - a * Math.sin(t)), Y(b - b * Math.cos(t))); })]);
    }
    const s = p.size[e], R = (s * s / 4 + c.b * c.b) / (2 * c.b); return path([put2(0, 0), ...range(25, i => { const u = s * i / 24; return put2(u, c.b - (Math.sqrt(R * R - (u - s / 2) ** 2) - (R - c.b))); }), put2(s, 0)]);
  }
  function board(p, list) {
    const F = frame(p), svg = E('svg', { viewBox: `0 0 ${F.W} ${F.H}`, width: F.W, height: F.H, class: 'kh-tam', role: 'group', 'aria-label': `Hình tấm ${p.name}` }), form = p.form || {}, solid = form.o?.length ? form.o : p.ell?.[0] ? [[0, 0, 0], [p.size[0] * 10, 0, 0], [p.size[0] * 10, (p.size[1] - p.ell[1]) * 10, 0], [(p.size[0] - p.ell[0]) * 10, (p.size[1] - p.ell[1]) * 10, 0], [(p.size[0] - p.ell[0]) * 10, p.size[1] * 10, 0], [0, p.size[1] * 10, 0]] : rectPath(p.size.map(v => v * 10));
    const fillHex = x.hex(p.color || (p.role === 'canh' ? dlgObj().color : (dlgObj().color2 || C.defaultWhite || 'ac-101sh')));
    svg.append(E('rect', { x: F.pad[0], y: F.pad[1], width: F.sw * F.k, height: F.sh * F.k, class: 'kho' }), E('path', { d: [solid, ...(form.h || [])].map(q => svgPath(q, F.P, F.k / 10)).join(''), 'fill-rule': 'evenodd', class: 'van', fill: fillHex }));
    // Vẽ đường cam đậm và nhãn đồng bộ cả 4 cạnh khớp 1-1 với 4 nút dán cạnh.
    const [L10, W10] = [p.size[0] * 10, p.size[1] * 10];
    const segs = [
      [F.P(0, 0), F.P(L10, 0)],
      [F.P(0, W10), F.P(L10, W10)],
      [F.P(0, 0), F.P(0, W10)],
      [F.P(L10, 0), F.P(L10, W10)],
    ];
    const cx = F.pad[0] + F.sw * F.k / 2, cy = F.pad[1] + F.sh * F.k / 2, y1 = F.pad[1] + F.sh * F.k, x1 = F.pad[0] + F.sw * F.k;
    const T = (X, Y, t, turn, cls) => E('text', { x: X, y: Y, class: cls, transform: turn ? `rotate(-90 ${X} ${Y})` : undefined }, t);
    const edges = edgeInfo(p), band = p.band || [];
    segs.forEach(([[ax, ay], [bx, by]], idx) => {
      const on = !!band[idx], e = edges[idx];
      if (on) svg.append(E('line', { x1: ax, y1: ay, x2: bx, y2: by, class: 'kh-nep' }));
      const horiz = Math.abs(ay - by) < 1, mx = (ax + bx) / 2, my = (ay + by) / 2;
      const lbl = `${e.name} · ${fmt(e.len)}`;
      if (horiz) {
        svg.append(T(cx, my < cy ? F.pad[1] - 12 : y1 + 19, lbl, false, on ? 'on' : undefined));
      } else {
        svg.append(T(mx < cx ? F.pad[0] - 16 : x1 + 19, cy, lbl, true, on ? 'on' : undefined));
      }
    });
    for (const m of form.c || []) for (const r of [m[0], m[1]]) if (r) { const [a, b] = [F.P(r[0], r[1]), F.P(r[2], r[3])]; svg.append(E('rect', { x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]), width: Math.abs(a[0] - b[0]), height: Math.abs(a[1] - b[1]), class: 'phay' })); }
    list.forEach((c, i) => {
      const g = ghost(p, c, F); g.setAttribute('class', 'net' + (i === dlg.sel ? ' on' : '')); g.setAttribute('tabindex', '0'); g.setAttribute('role', 'button'); g.setAttribute('aria-label', `${labelOf(C.cuts, c.kind)} ${sizeOf(c)}`); g.addEventListener('focus', () => { if (dlg.sel !== i && !dlg.drag) { dlg.sel = i; render(); } });
      g.addEventListener('pointerdown', e => grab(e, i, p, F, svg)); svg.append(g);
      if (i === dlg.sel && inside(c.kind)) { const [a, b] = [spot(p, c, 0), spot(p, c, 1)], [X, Y] = F.P(a * 10, b * 10), v = [a, b], s = v[F.across], t = v[F.up]; svg.append(E('path', { d: `M${F.pad[0]} ${Y}H${X}V${y1}`, class: 'do' }), T((F.pad[0] + X) / 2, Y - 5, fmt(s)), T(X - 6, (Y + y1) / 2, fmt(p.ax[F.up] === 1 ? t : F.sh - t), true)); }
    });
    return svg;
  }
  function grab(e, i, p, F, svg) {
    if (e.button) return; e.preventDefault(); const o = dlgObj(), at = q => { const r = (svg.isConnected ? svg : dlg.el.querySelector('.kh-tam')).getBoundingClientRect(), z = F.W / r.width; return F.back((q.clientX - r.left) * z, (q.clientY - r.top) * z); }, list = copy(cutsOf(o, dlg.key)), c = list[i], p0 = at(e), was = copy(c); dlg.sel = i; dlg.drag = true; render(list);
    const near = (v, s) => (Math.abs(v - s / 2) < 8 / F.k ? s / 2 : Math.round(v / 5) * 5), put2 = (k, idx, v) => { const s = p.size[k]; v = clamp(near(v, s), 0, s); if (Math.abs(v - s / 2) < 0.6) { c.from[idx] = 0; c.pos[idx] = 0; } else { if (!c.from[idx]) c.from[idx] = v < s / 2 ? -1 : 1; c.pos[idx] = Math.round(c.from[idx] < 0 ? v : s - v); } };
    const move = q => {
      const m = at(q), d = [m[0] - p0[0], m[1] - p0[1]], k = along(c.at); if (inside(c.kind)) [0, 1].forEach(n => put2(n, n, spot(p, was, n) + d[n]));
      else if (biting(c.kind)) { const s = p.size[k]; put2(k, 0, (was.from[0] < 0 ? was.pos[0] : was.from[0] > 0 ? s - was.pos[0] : s / 2 + was.pos[0]) + d[k]); }
      else if (corner(c.kind)) { const v = [c.at & 1 ? -d[0] : d[0], c.at & 2 ? -d[1] : d[1]], r = n => Math.max(5, Math.round(n / 5) * 5); if (c.kind === 'bo') c.a = Math.min(r(was.a + (v[0] + v[1]) / 2), ...p.size.slice(0, 2)); else { c.a = Math.min(r(was.a + v[0]), p.size[0]); c.b = Math.min(r((was.b || was.a) + v[1]), p.size[1]); } }
      else c.b = clamp(Math.round((was.b + (c.at & 1 ? -1 : 1) * d[1 - k]) / 5) * 5, 5, Math.floor(p.size[1 - k] / 2)); render(list);
    };
    const up = () => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); dlg.drag = false; if (JSON.stringify(c) !== JSON.stringify(was)) save(list); else render(); }; addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  }
  function spread() { const o = dlgObj(), p = dlgPiece(), l = copy(cutsOf(o, dlg.key)), to = cuttable(o).filter(q => q.key !== p.key && q.name === p.name && q.ax.join() === p.ax.join()); to.forEach(q => write(o, q.key, l)); commit(); render(); toast(`Đã chép sang ${to.length} tấm ${nice(p).toLowerCase()} khác`, true); }

  function editTabBody(o, p) {
    const ed = panelEditsOf(o)[p.key] || {};
    const pad = ed.pad || [0, 0, 0, 0], sh = ed.shift || [0, 0, 0], curBand = ed.band || p.band || [false, false, false, false];
    const lblL = NAMES[p.ax[0]] || ['đầu', 'cuối'], lblW = NAMES[p.ax[1]] || ['sau', 'trước'];
    const edges = edgeInfo(p);
    const selBox = (label, list, val, onSet, emptyLabel) => h('label.f', {}, h('span', {}, label),
      h('select', { onchange: e => onSet(e.target.value) },
        emptyLabel !== undefined && h('option', { value: '', selected: !val }, emptyLabel),
        list.map(([id, name]) => h('option', { value: id, selected: val === id }, name))));
    const omittedKeys = Object.entries(panelEditsOf(o)).filter(([, v]) => v.omit).map(([k]) => k);
    return [
      h('h4', {}, 'Vật liệu & Màu sắc riêng'),
      selBox('Loại ván', C.boards, ed.board || '', v => mutatePanelEdit(o, p.key, q => { q.board = v; }), `Mặc định (${C.board.get(p.board) || p.board})`),
      x.colorPicker('Mã màu ván', ed.color || '', v => mutatePanelEdit(o, p.key, q => { q.color = v; }), 'Theo màu tủ / ô'),
      h('div.kh-nep-hd', {},
        h('h4', {}, 'Dán cạnh 4 mép (đường cam)'),
        h('div.tk-row', {},
          h('button', { type: 'button', onclick: () => mutatePanelEdit(o, p.key, q => { q.band = [true, true, true, true]; }) }, '4 cạnh'),
          h('button', { type: 'button', onclick: () => mutatePanelEdit(o, p.key, q => { q.band = [false, false, false, false]; }) }, 'Bỏ hết'))),
      selBox('Loại nẹp', C.edges, ed.edge || '', v => mutatePanelEdit(o, p.key, q => { q.edge = v; }), `Mặc định (${labelOf(C.edges, p.edge) || p.edge || 'không'})`),
      h('div.kh-nep-grid', {}, edges.map(e => h('button' + (curBand[e.idx] ? '.on' : ''), {
        type: 'button', 'aria-pressed': String(!!curBand[e.idx]),
        onclick: () => mutatePanelEdit(o, p.key, q => { const b = [...(q.band || p.band || [false, false, false, false])]; b[e.idx] = !b[e.idx]; q.band = b; })
      }, `${curBand[e.idx] ? '✓ ' : ''}${e.name} (${fmt(e.len)})`))),
      h('h4', {}, 'Nới rộng / Cắt bớt 4 mép (±mm)'),
      h('div.tk-2', {},
        signedNum(`Mép ${lblL[0]}`, pad[0], v => mutatePanelEdit(o, p.key, q => { q.pad[0] = v; }), 'pe-p0'),
        signedNum(`Mép ${lblL[1]}`, pad[1], v => mutatePanelEdit(o, p.key, q => { q.pad[1] = v; }), 'pe-p1'),
        signedNum(`Mép ${lblW[0]}`, pad[2], v => mutatePanelEdit(o, p.key, q => { q.pad[2] = v; }), 'pe-p2'),
        signedNum(`Mép ${lblW[1]}`, pad[3], v => mutatePanelEdit(o, p.key, q => { q.pad[3] = v; }), 'pe-p3')),
      h('h4', {}, 'Dịch vị trí tấm trong tủ (±mm)'),
      h('div.tk-3', {},
        signedNum('Ngang X', sh[0], v => mutatePanelEdit(o, p.key, q => { q.shift[0] = v; }), 'pe-sx'),
        signedNum('Cao Y', sh[1], v => mutatePanelEdit(o, p.key, q => { q.shift[1] = v; }), 'pe-sy'),
        signedNum('Sâu Z', sh[2], v => mutatePanelEdit(o, p.key, q => { q.shift[2] = v; }), 'pe-sz')),
      check('Đảo chiều vân gỗ 90°', !!ed.flip_grain, v => mutatePanelEdit(o, p.key, q => { q.flip_grain = v; })),
      h('label.f', {}, h('span', {}, 'Ghi chú cho thợ (in bản vẽ)'),
        h('input', { value: ed.note || '', placeholder: 'Vd: cắt chéo tại công trình, dán nẹp 45mm…', 'data-f': 'pe-note', onchange: e => mutatePanelEdit(o, p.key, q => { q.note = e.target.value.trim(); }) })),
      h('div.tk-row', {},
        h('button.danger', { type: 'button', onclick: () => { mutatePanelEdit(o, p.key, q => { q.omit = true; }); toast(`Đã ẩn tấm ${place(p)} khỏi tủ & bảng cắt`, true); } }, 'Ẩn / Bỏ tấm này')),
      omittedKeys.length > 0 && h('div.kh-so', {},
        h('h4', {}, `Tấm đã ẩn (${omittedKeys.length})`),
        omittedKeys.map(ok => h('div.tk-row', {}, h('small', {}, ok), h('button', { type: 'button', onclick: () => { mutatePanelEdit(o, ok, q => { q.omit = false; }); dlg.key = ok; } }, 'Hiện lại')))),
    ];
  }

  function extraTabBody(o) {
    const list = extraPanelsOf(o), s = spec(o);
    const AX_MODES = [
      ['1,2', 'Đứng như hồi (Cao × Sâu)'],
      ['0,2', 'Nằm ngang như đợt (Ngang × Sâu)'],
      ['1,0', 'Đứng mặt trước (Cao × Ngang)'],
    ];
    const addExtra = () => {
      const q = (o.spec ||= copy(s));
      q.extra_panels = q.extra_panels || [];
      q.extra_panels.push({
        name: `Tấm phụ ${q.extra_panels.length + 1}`,
        board: s.carcass || C.boards[0]?.[0] || '',
        color: '',
        edge: s.edge || C.edges[0]?.[0] || '',
        band: [false, true, false, false],
        o: [0, s.plinth || 0, 0],
        size: [Math.min(o.h - (s.plinth || 0), 700), Math.min(o.d, 550)],
        ax: [1, 2],
        front: false,
        note: '',
      });
      commit(); render();
      toast('Đã thêm tấm ván rời vào 3D & bảng cắt', true);
    };
    const mod = (idx, fn) => {
      const q = (o.spec ||= copy(s));
      q.extra_panels = copy(q.extra_panels || []);
      if (!q.extra_panels[idx]) return;
      fn(q.extra_panels[idx]);
      commit(); render();
    };
    const rm = idx => {
      const q = (o.spec ||= copy(s));
      q.extra_panels = copy(q.extra_panels || []);
      q.extra_panels.splice(idx, 1);
      commit(); render();
    };
    return [
      h('p.mute', {}, 'Thêm tấm ván rời có toạ độ 3D thật (nẹp che khe tường, vách chia thêm, tấm ốp phụ…). Tự đồng bộ 3D, báo giá & sơ đồ cắt ván.'),
      h('button.primary', { type: 'button', onclick: addExtra }, '+ Thêm tấm ván rời 3D'),
      !list.length && h('p.mute', {}, 'Chưa có tấm ván rời nào.'),
      list.map((ep, idx) => h('div.kh-so', {},
        h('div.tk-head', {},
          h('input', { value: ep.name, 'data-f': `ep-n-${idx}`, onchange: e => mod(idx, q => { q.name = e.target.value.trim() || 'Tấm thêm'; }) }),
          h('button.danger', { type: 'button', onclick: () => rm(idx) }, 'Xoá')),
        h('label.f', {}, h('span', {}, 'Hướng đặt'),
          h('select', { onchange: e => mod(idx, q => { q.ax = e.target.value.split(',').map(Number); }) },
            AX_MODES.map(([v, t]) => h('option', { value: v, selected: (ep.ax || [1, 2]).join(',') === v }, t)))),
        h('div.tk-2', {},
          h('label.f', {}, h('span', {}, 'Loại ván'), h('select', { onchange: e => mod(idx, q => { q.board = e.target.value; }) }, C.boards.map(([id, nm]) => h('option', { value: id, selected: ep.board === id }, nm)))),
          h('label.f', {}, h('span', {}, 'Loại nẹp'), h('select', { onchange: e => mod(idx, q => { q.edge = e.target.value; }) }, C.edges.map(([id, nm]) => h('option', { value: id, selected: ep.edge === id }, nm))))),
        h('div.tk-2', {},
          signedNum('Dài (vân)', ep.size?.[0] || 600, v => mod(idx, q => { q.size[0] = Math.max(20, v); }), `ep-l-${idx}`, 20, 4000),
          signedNum('Rộng', ep.size?.[1] || 400, v => mod(idx, q => { q.size[1] = Math.max(20, v); }), `ep-w-${idx}`, 20, 4000)),
        h('div.tk-3', {},
          signedNum('X', ep.o?.[0] || 0, v => mod(idx, q => { q.o[0] = v; }), `ep-x-${idx}`),
          signedNum('Y (cao)', ep.o?.[1] || 0, v => mod(idx, q => { q.o[1] = v; }), `ep-y-${idx}`),
          signedNum('Z (sâu)', ep.o?.[2] || 0, v => mod(idx, q => { q.o[2] = v; }), `ep-z-${idx}`)),
        check('Màu đồng bộ mặt cánh', !!ep.front, v => mod(idx, q => { q.front = v; })),
      )),
    ];
  }

  function render(live) {
    if (!dlg) return; const o = dlgObj(), p = o && dlgPiece(); if (!p) { closeCut(); return; } if (dlg.drag && !live) return;
    if (dlg.key !== p.key) dlg.key = p.key;
    const act = document.activeElement, key = dlg.el.contains(act) ? act.dataset?.f : null, list = live || cutsOf(o, dlg.key), c = list[dlg.sel], ell = !!p.ell?.[0], all = editablePanels(o), same = cuttable(o).filter(q => q.key !== p.key && q.name === p.name && q.ax.join() === p.ax.join()).length;
    if (live) { const old = dlg.el.querySelector('.kh-tam'); if (old) { old.replaceWith(board(p, list)); return; } }
    const lost = [...(S.info?.objects[o.id]?.notes || [])].filter(t => t.startsWith(p.name) && t.includes('đã bỏ')), groups = new Map();
    for (const q of all) { const k = readKey(q.key), g = !k || k.at === 's' ? 'Chung & hồi kết thúc' : k.at === 'ex' ? 'Tấm rời thêm mới' : `Khoang ${k.i + 1}`; if (!groups.has(g)) groups.set(g, []); groups.get(g).push(q); }
    const roll = ['.kh-than', '.kh-ben-scroll'].map(q => dlg.el.querySelector(q)?.scrollTop || 0);
    const edits = panelEditsOf(o), hasEdit = !isEmptyEdit(edits[p.key]);
    const canCut = !p.out && !/ô chai|ô chéo|Vách chéo/.test(p.name);
    const tabBar = h('div.tk-seg', { role: 'tablist', 'aria-label': 'Chế độ sửa tấm' }, [
      ['sua', 'Sửa tấm'],
      ['khoet', 'Khoét / Bo CNC'],
      ['them', `Thêm tấm (${extraPanelsOf(o).length})`],
    ].map(([t, label]) => h('button' + (dlg.tab === t ? '.on' : ''), { type: 'button', role: 'tab', 'aria-selected': String(dlg.tab === t), onclick: () => { x.closeColorPop?.(); dlg.tab = t; render(); } }, label)));

    const rightBody = dlg.tab === 'sua'
      ? editTabBody(o, p)
      : dlg.tab === 'them'
        ? extraTabBody(o)
        : [
          !canCut && h('p.mute', {}, 'Tấm này đặt gia công theo m² hoặc dạng lưới nên không khoét CNC tại xưởng.'),
          canCut && [
            h('h4', {}, 'Thêm nét khoét'),
            h('div.kh-them', {}, ADD.map(([k, t, d]) => h('button', { type: 'button', disabled: ell && !inside(k), title: t, onclick: () => { const l = copy(cutsOf(o, dlg.key)), n = fresh(p, k); if (corner(k)) { const used = l.filter(q => corner(q.kind)).map(q => q.at), free = [n.at, n.at ^ (face(p) < 2 ? 1 : 2), 0, 1, 2, 3].find(v => !used.includes(v)); if (free === undefined) { toast('Cả bốn góc đã bo hoặc vát'); return; } n.at = free; } l.push(n); dlg.sel = l.length - 1; save(l); } }, E('svg', { viewBox: '0 0 24 24', 'aria-hidden': 'true' }, E('path', { d })), h('span', {}, t)))),
            list.length > 0 && h('div.kh-ds', { role: 'group', 'aria-label': 'Các nét trên tấm' }, list.map((q, i) => h('button' + (i === dlg.sel ? '.on' : ''), { type: 'button', 'aria-pressed': String(i === dlg.sel), onclick: () => { dlg.sel = i; render(); } }, h('span', {}, labelOf(C.cuts, q.kind)), h('small', {}, sizeOf(q))))),
            c ? h('div.kh-so', {}, fields(p, c), h('button.danger', { type: 'button', onclick: drop }, 'Xoá nét này')) : h('p.mute', {}, list.length ? 'Bấm một nét để sửa số đo, hoặc kéo ngay trên hình.' : 'Chọn một kiểu khoét ở trên. Nét đo theo mốc nên khi đổi cỡ tủ, nét tự dời theo.'),
            list.length > 0 && same > 0 && h('button', { type: 'button', onclick: spread }, `Chép sang ${same} tấm ${nice(p).toLowerCase()} khác`),
          ],
        ];

    dlg.el.replaceChildren(h('div.kh-hop', {},
      h('header', {},
        h('div', {}, h('h3', {}, 'Chỉnh sửa & khoét tấm ván'), h('small', {}, `${x.name(o)} · ${place(p)} · ${fmt(p.size[0])} × ${fmt(p.size[1])} × ${p.size[2]} mm`)),
        h('button.link', { type: 'button', 'aria-label': 'Đóng', onclick: closeCut }, x.icon('x'))),
      h('div.kh-than', {},
        h('div.kh-ve', {},
          h('select', { 'aria-label': 'Chọn tấm', 'data-f': 'kh-tam', onchange: e => { x.closeColorPop?.(); dlg.key = e.target.value; dlg.sel = -1; S.part = { id: o.id, key: dlg.key }; render(); x.paint(); } },
            [...groups].map(([g, l]) => h('optgroup', { label: g }, l.map(q => {
              const mark = (cutsOf(o, q.key).length || edits[q.key]) ? ' •' : '';
              return h('option', { value: q.key, selected: q.key === p.key }, place(q) + mark);
            })))),
          h('div.kh-khung', {}, board(p, list)),
          h('small.mute', {}, `Ván: ${C.board.get(p.board) || p.board} · Nẹp: ${labelOf(C.edges, p.edge) || 'Không'} · Dán ${(p.band || []).filter(Boolean).length}/4 cạnh`),
          lost.map(t => h('p.tk-warn', {}, t))),
        h('div.kh-ben', {},
          h('div.kh-ben-top', {}, tabBar),
          h('div.kh-ben-scroll', {}, rightBody),
          h('div.kh-ben-foot', {},
            h('div.kh-ben-foot-l', {},
              hasEdit && h('button', { type: 'button', onclick: () => { resetPanelEdit(o, p.key); toast('Đã khôi phục tấm về mặc định', true); } }, 'Khôi phục tấm')),
            h('button.primary', { type: 'button', onclick: closeCut }, 'Xong'))))));
    ['.kh-than', '.kh-ben-scroll'].forEach((q, i) => { const el = dlg.el.querySelector(q); if (el) el.scrollTop = roll[i]; });
    if (key) { const n = dlg.el.querySelector(`[data-f="${CSS.escape(key)}"]`); n?.focus({ preventScroll: true }); if (n?.matches('input')) n.select(); }
  }

  /** Các mục thêm vào menu chuột phải của tủ. */
  function items(o) {
    if (!x.byParts(o)) return []; const p = part(o), k = p && readKey(p.key), front = k && FRONTS[k.name], st = styled(o);
    return [p && h('h5.mi-group.ck-tam', {}, front ? `${front} đang trỏ, ${fmt(p.size[1])} × ${fmt(p.size[0])} mm` : `${p.name}, ${fmt(p.size[0])} × ${fmt(p.size[1])} mm`),
      editablePanels(o).length > 0 && menu.item(x.icon('sua'), p ? `Chỉnh tấm ${nice(p).toLowerCase()} (ván, màu, nẹp, cỡ)` : 'Chỉnh sửa từng tấm ván', () => openCut(o, p?.key, 'sua')),
      cuttable(o).length > 0 && menu.item(x.icon('khoet'), p && !p.out ? `Khoét, bo CNC tấm ${nice(p).toLowerCase()}` : 'Khoét lỗ, bo góc tấm ván', () => openCut(o, p?.key, 'khoet')),
      st && menu.sub('kieu', x.icon('canh'), 'Kiểu cánh', lookText(o, 'style'), () => block(stylePart(o)), { wide: true }), st && menu.sub('nam', x.icon('nam'), 'Tay nắm', lookText(o, 'pull'), () => block(pullPart(o)), { wide: true }),
      split(o) && menu.sub('dau', x.icon('bo'), 'Bo đầu tủ', [0, 1].some(k => tipOf(o, k)) ? 'có bo' : '', () => block(tipPart(o))), st && menu.sub('bo', x.icon('decor'), 'Bộ phong cách', '', () => block(setPart(o)), { wide: true }), menu.sep()];
  }
  /** Các phần dùng trong tab Cấu tạo & Vật tư của bảng thông số 4 tab. */
  function panelButton(o) {
    if (!x.byParts(o) || !editablePanels(o).length) return null;
    const cnt = editedCount(o);
    return h('button.tk-cta-panel', { type: 'button', onclick: () => openCut(o, part(o)?.key, 'sua') }, x.icon('khoet'), cnt > 0 ? `Chỉnh từng tấm ván & CNC (${cnt} đã sửa)` : 'Chỉnh từng tấm ván & Khoét CNC');
  }
  function styleSection(o) {
    if (!x.byParts(o)) return null; const st = styled(o);
    return [
      st && h('details', { 'data-k': 'kieu' }, h('summary', {}, `Kiểu cánh: ${labelOf(C.styles, spec(o).style)}`), stylePart(o)),
      st && h('details', { 'data-k': 'nam' }, h('summary', {}, `Tay nắm: ${labelOf(C.pulls, spec(o).pull).replace(/ \(.*/, '')}${spec(o).pull_pos && spec(o).pull_pos !== 'tu-dong' && POS_SHORT[spec(o).pull_pos] ? ' · ' + POS_SHORT[spec(o).pull_pos] : ''}`), pullPart(o)),
      split(o) && h('details', { 'data-k': 'dau' }, h('summary', {}, 'Bo đầu tủ'), tipPart(o)),
      st && h('details', { 'data-k': 'bo' }, h('summary', {}, 'Bộ phong cách chi tiết (12 mẫu)'), setPart(o)),
    ];
  }
  function section(o) {
    return [panelButton(o), styleSection(o)].filter(Boolean);
  }
  return { reset: () => { seenKey = ''; }, items, section, panelButton, styleSection, part, rackPart, openCut, refresh: () => render(), get isOpen() { return !!dlg; }, styled, tipOf };
}

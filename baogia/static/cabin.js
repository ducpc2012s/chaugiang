// Tủ chia khoang: ghép góc giữa các dãy tủ, sửa khoang và ô, vẽ mặt đứng để bấm chọn và kéo.
// Bóc tách ván, phụ kiện và giá do lõi Rust làm (src/cabin.rs, src/calc.rs); `fitSizes`, `layout` ở đây phải khớp với bên đó.
import { toLocal, toPlan, corners, depth, top, gaps, resize, clamp, fmt } from './geom.js';

export const TRIM = 50, FACE = 450, MIN_CABIN = 100, MIN_ZONE = 80, MAX_MODULE = 900;
export const KINDS = [['canh', 'Cánh mở'], ['keo', 'Ngăn kéo'], ['ho', 'Hở'], ['nang', 'Cánh nâng'], ['tb', 'Ô thiết bị'], ['gia', 'Mặt giả']];
export const zone = (kind = 'canh', more = {}) => ({ kind, h: 0, n: 0, side: 0, shelves: 0, inner: 0, rod: false, front: '', ...more });
export const cabin = (zones, more = {}) => ({ w: 0, void: false, zones, up: [], ...more });
const END = { blind: 0, filler: 0, butt: false, finish: 'auto', covered: false }, copy = v => structuredClone(v);
export const lead = e => (e ? e.blind + e.filler : 0);
export const endsOf = s => (s?.ends?.length === 2 ? s.ends : [END, END]);

// ------------------------------------------------------------- Chia khoang
const splitEven = (t, n) => Array.from({ length: n }, (_, i) => Math.trunc(t / n) + (i < t % n ? 1 : 0));
export function fitSizes(total, want, min) {
  const fixed = want.reduce((a, b) => a + b, 0), autos = want.filter(v => v <= 0).length, out = [...want];
  if (autos && (total - fixed >= autos * min || !fixed)) { const p = splitEven(total - fixed, autos); return [out.map(v => (v <= 0 ? p.shift() : v)), false]; }
  if (!autos) {
    const k = want.indexOf(Math.max(...want));
    if (!want.length || want[k] + total - fixed >= min) { if (want.length) out[k] += total - fixed; return [out, false]; }
  }
  const weight = want.map(v => (v > 0 ? v : min)), sum = weight.reduce((a, b) => a + b, 0); let used = 0, acc = 0;
  return [weight.map(k => { acc += k; const edge = Math.trunc(total * acc / sum), v = edge - used; used = edge; return v; }), true];
}
/** Tự thêm/bớt khoang đàn hồi (`repeat: true`) khi co kéo chiều dài, khớp `scale_cabins` trong `src/cabin.rs`. */
export function scaleCabins(cabins, usable) {
  const templates = cabins.map((c, i) => (c.repeat ? i : -1)).filter(i => i >= 0);
  if (!templates.length || !cabins.length) return cabins;
  const out = cabins.map(c => copy(c));
  let nextTpl = 0;
  while (out.length < 12) {
    const fixed = out.filter(c => c.w > 0).reduce((a, c) => a + c.w, 0), autos = out.filter(c => !c.w || c.w <= 0).length;
    if (autos <= 0 || usable - fixed <= autos * MAX_MODULE) break;
    const tplIdx = templates[nextTpl++ % templates.length];
    let insertAt = out.length;
    for (let i = out.length - 1; i >= 0; i--) if (out[i].repeat) { insertAt = i + 1; break; }
    out.splice(insertAt, 0, copy(cabins[tplIdx]));
  }
  while (out.length > 1) {
    const fixed = out.filter(c => c.w > 0).reduce((a, c) => a + c.w, 0), autos = out.filter(c => !c.w || c.w <= 0).length;
    const reps = out.filter(c => c.repeat).length;
    if (autos <= 0 || reps <= 1 || usable - fixed >= autos * 420) break;
    let pos = -1;
    for (let i = out.length - 1; i >= 0; i--) if (out[i].repeat) { pos = i; break; }
    if (pos >= 0) out.splice(pos, 1); else break;
  }
  return out;
}
/** Vị trí khoang và ô của tủ đã tự chia; dùng ngay trong lúc kéo, chưa cần hỏi lõi Rust. */
export function layout(s, w, tiers) {
  const e = endsOf(s), usable = w - lead(e[0]) - lead(e[1]); if (usable < MIN_CABIN) return { tiers, bays: [] };
  const cabins = scaleCabins(s.cabins || [], usable);
  const [ws] = fitSizes(usable, cabins.map(c => c.w), MIN_CABIN), last = cabins.length - 1; let x = lead(e[0]);
  return { tiers, bays: cabins.map((c, i) => {
    const l = i === 0 && e[0].blind ? lead(e[0]) : 0, r = i === last && e[1].blind ? lead(e[1]) : 0; let y0 = 0;
    const slots = tiers.map((th, t) => {
      const zs = t ? c.up : c.zones, z = zs.length ? zs : [zone(s.front ? 'canh' : 'ho')], [hs] = fitSizes(th, z.map(q => q.h), MIN_ZONE); y0 += th; let y = y0;
      return z.map((q, k) => { y -= hs[k]; return { y, h: hs[k], zone: q }; });
    });
    const b = { x, w: ws[i], bx: x - l, bw: ws[i] + l + r, cabin: c, tiers: slots }; x += ws[i]; return b;
  }) };
}
export function tiersOf(s, h) { const hc = h - s.plinth, up = s.upper_h > 0 && s.upper_h < hc ? s.upper_h : hc > 2400 ? Math.max(hc - 2400, 400) : 0; return up > 0 ? [hc - up, up] : [hc]; }

/** Mẫu nhanh cho một khoang. `tall` = chỉ hợp tủ cao. */
export const PRESETS = [
  ['Một cánh', () => [zone('canh', { n: 1, shelves: 1 })]], ['Hai cánh', () => [zone('canh', { n: 2, shelves: 1 })]],
  ['3 ngăn kéo', () => [zone('keo', { h: 160, n: 1 }), zone('keo', { n: 2 })]], ['2 ngăn kéo lớn', () => [zone('keo', { n: 2 })]],
  ['Ngăn kéo + cánh', () => [zone('keo', { h: 160, n: 1 }), zone('canh', { shelves: 1 })]], ['Hở', () => [zone('ho', { shelves: 1 })]],
  ['Hai cánh nâng', () => [zone('nang'), zone('nang')]],
  ['Treo áo', () => [zone('canh', { shelves: 1, rod: true })], true], ['Treo áo + ngăn kéo', () => [zone('canh', { rod: true, shelves: 1 }), zone('keo', { h: 400, n: 2 })], true],
  ['Đợt gấp đồ', () => [zone('canh', { shelves: 5 })], true], ['Ô chai vuông', () => [zone('ho', { rack: 'o' })]], ['Ô chai chéo', () => [zone('ho', { rack: 'cheo' })]], ['Ly + chai rượu', () => [zone('ho', { h: 420, shelves: 1, rack: 'ly', led: true }), zone('ho', { rack: 'o' })], true], ['Lò + vi sóng', () => [zone('canh', { shelves: 1 }), zone('tb', { h: 400 }), zone('tb', { h: 600 }), zone('keo', { h: 500, n: 2 })], true],
];

// ------------------------------------------------------------- Ghép góc
const facing = (a, b) => { const t = (((b.rot - a.rot) % 360) + 360) % 360; return Math.abs(t - 270) < 1 ? 0 : Math.abs(t - 90) < 1 ? 1 : null; };
/** Tủ `b` nằm vuông góc trước mặt `a`, ở đầu nào của `a` (0 trái, 1 phải) và che bao nhiêu. */
function meet(a, b) {
  const k = facing(a, b); if (k === null) return null;
  const c = corners(b).map(p => toLocal(a, ...p)), xs = c.map(p => p[0]), z0 = Math.min(...c.map(p => p[1])), x0 = Math.min(...xs), x1 = Math.max(...xs), W = a.w / 2;
  return { k, bk: 1 - k, off: Math.round(k ? W - x1 : x0 + W), cover: Math.round(k ? W - x0 : x1 + W), gap: Math.round(z0 - depth(a) / 2) };
}
const shared = (a, b) => Math.min(top(a), top(b)) - Math.max(a.z, b.z);
const CLOSE = 30;
/** Quan hệ của cặp tủ: `run` = b đâm vào mặt trước a; `corner` = hai dãy chạm nhau ở góc, để trống ô góc;
 *  `tall` = b thấp hơn hẳn a nên không thể bỏ khuất cả chiều cao của a, phải cho b chạy suốt. */
function relation(a, b) {
  if (shared(a, b) < 0.6 * Math.min(a.h, b.h)) return null;
  const m = meet(a, b); if (!m || m.off > 250 || m.off < -depth(b)) return null;
  if (m.cover > CLOSE && m.gap <= CLOSE && m.gap >= -depth(a) - 60) return { ...m, a, b, type: shared(a, b) < 0.6 * a.h ? 'tall' : 'run' };
  if (Math.abs(m.cover) <= CLOSE && Math.abs(m.gap) <= CLOSE) return { ...m, a, b, type: 'corner' };
  return null;
}
const trimOf = o => o.trim || TRIM;

/** `spec(o)`: cấu tạo đang dùng; `can(o)`: tủ thùng bóc tách được. */
export function joiner({ spec, can, plain }) {
  const swings = o => !!spec(o).front && !(spec(o).sliding > 0);
  const need = r => r.cover + trimOf(r.a) + FACE;
  const fits = r => r.a.w - r.cover - trimOf(r.a) - lead(endsOf(spec(r.a))[1 - r.k]) >= 250;
  const own = o => { if (!o.spec) o.spec = copy(spec(o)); if (o.spec.ends?.length !== 2) o.spec.ends = [copy(END), copy(END)]; o.link = o.link?.length === 2 ? o.link : [0, 0]; return o.spec; };
  const put = (o, k, e, id) => {
    const prev = own(o).ends[k] || END;
    own(o).ends[k] = { ...END, finish: prev.finish || 'auto', ...(prev.wide_edge !== undefined ? { wide_edge: prev.wide_edge } : {}), covered: !!prev.covered, ...e };
    o.link[k] = id;
  };
  const usable = o => can(o) && !o.solo;
  const cut = (o, k, by) => resize(o, k ? 'r' : 'l', o.w - by);
  const shift = (o, k, by) => { [o.x, o.y] = toPlan(o, k ? -by : by, 0).map(v => Math.round(v * 100) / 100); };
  /** Đẩy đầu tủ b ra khỏi tủ a: dời nếu còn chỗ, không thì cắt ngắn. */
  function yieldTo(d, r, sized) {
    const by = -r.gap, { b, bk } = r, g = gaps(d, b)[1 - bk]; if (by <= 0) return true;
    if (!sized.has(b.id) && (g === null || g >= by)) { shift(b, bk, by); return true; }
    if (b.w - by >= 300) { cut(b, bk, by); return true; }
    return false;
  }
  /** Dãy đâm vào góc mà dài quá chỗ trống phía xa (tường, tủ khác) thì cắt cho vừa. */
  function trimFar(d, r) {
    const { b, bk } = r, q = { ...b }; if (b.w <= 300) return; resize(q, bk ? 'l' : 'r', 300);
    const g = gaps(d, q)[1 - bk]; if (g !== null && 300 + g < b.w - 1 && 300 + g >= 300) cut(b, 1 - bk, b.w - 300 - g);
  }
  /** Tính lại chỗ ghép của những tủ vừa đổi (`ids`); trả về các cặp mới ghép. */
  function join(d, ids, sized = new Set()) {
    const before = new Map(d.objects.map(o => [o.id, [...(o.link || [])]])), hot = new Set(ids), list = d.objects.filter(usable), fresh = [];
    const pairs = f => { for (const [i, a] of list.entries()) for (const b of list.slice(i + 1)) if (hot.has(a.id) || hot.has(b.id)) f(a, b); };
    // 1. Hai dãy cùng chui vào góc: một dãy chạy suốt, dãy kia lùi ra trước mặt nó. Dãy vừa đặt là dãy lùi.
    pairs((p, q) => {
      const [x, y] = hot.has(p.id) && !hot.has(q.id) ? [q, p] : [p, q], both = [relation(x, y), relation(y, x)].filter(r => r?.type === 'run' && r.gap < -2);
      both.sort((m, n) => fits(n) - fits(m)); // sắp ổn định: cùng vừa thì giữ dãy có trước chạy suốt
      for (const r of both) if (yieldTo(d, r, sized)) { hot.add(r.b.id); break; }
      for (const r of [relation(p, q), relation(q, p)]) if (r?.type === 'run' && r.gap >= -2 && hot.has(r.b.id) && !sized.has(r.b.id)) trimFar(d, r);
    });
    // 2. Bỏ chỗ ghép cũ có dính tới tủ vừa đổi, rồi tính lại.
    for (const o of d.objects) for (const k of [0, 1]) if (o.link?.[k] && (hot.has(o.id) || hot.has(o.link[k]) || o.solo)) put(o, k, {}, 0);
    const near = (o, k, f) => { if (o.link?.[k] !== undefined && endsOf(spec(o))[k].butt) return; f(); };
    pairs((p, q) => {
      for (const [a, b] of [[p, q], [q, p]]) {
        const r = relation(a, b); if (!r) continue; const fa = swings(a) ? trimOf(a) : 0, fb = swings(b) ? trimOf(b) : 0;
        if (r.type === 'run' && r.gap >= -2) {
          put(b, r.bk, { filler: fb, butt: true }, a.id);
          if (fits(r) && !(spec(a).sliding > 0) && r.cover > endsOf(spec(a))[r.k].blind) put(a, r.k, { blind: r.cover, filler: fa }, b.id);
        } else if (r.type === 'corner' && a === p) { near(a, r.k, () => { if (!endsOf(spec(a))[r.k].blind && fa) put(a, r.k, { filler: fa }, b.id); }); near(b, r.bk, () => { if (fb) put(b, r.bk, { filler: fb }, a.id); }); }
      }
    });
    // 3. Tự nhận diện đầu hồi nào đang áp tường / giáp tủ kế bên (`covered`) để đầu kết thúc lộ ra ngoài tự đóng chạm sàn / ốp ván đôi.
    for (const o of d.objects.filter(can)) {
      const g = gaps(d, o), e = endsOf(spec(o));
      const cov = [0, 1].map(k => !!(e[k].blind || e[k].butt || (g[k] !== null && g[k] <= 25)));
      if (cov.some((v, k) => !!e[k].covered !== v)) {
        own(o);
        for (const k of [0, 1]) o.spec.ends[k].covered = cov[k];
      }
    }
    const plainEnd = e => !lead(e) && !e.butt && (!e.finish || e.finish === 'auto') && e.wide_edge === undefined && !e.covered;
    for (const o of d.objects) {
      if (o.link?.some((v, k) => v && v !== before.get(o.id)[k])) fresh.push(o);
      if (o.spec && can(o) && endsOf(o.spec).every(plainEnd) && JSON.stringify({ ...o.spec, ends: 0 }) === JSON.stringify({ ...plain(o), ends: 0 })) o.spec = null;
    }
    return fresh;
  }
  /** Các chỗ giao vuông góc của một tủ, để hiện ở khung thông số. */
  function joints(d, o) {
    if (!can(o)) return [];
    return d.objects.filter(q => q !== o && can(q)).flatMap(q => [relation(o, q), relation(q, o)].filter(Boolean).filter((r, i, l) => r.type !== 'corner' || !i || l.length < 2).map(r => ({ ...r, other: q, runs: r.a === o, ok: r.type === 'tall' ? false : r.type === 'corner' ? !!(o.link?.[r.a === o ? r.k : r.bk]) : endsOf(spec(r.a))[r.k].blind > 0 && endsOf(spec(r.b))[r.bk].butt, fits: r.type !== 'run' || fits(r), need: need(r) })));
  }
  /** Đổi dãy chạy suốt vào góc. */
  function swap(d, r) {
    const { a, b, k, bk } = r; if (a.w - r.cover < 300) return false;
    cut(a, k, r.cover); resize(b, bk ? 'r' : 'l', b.w + depth(a) + r.gap); return true;
  }
  /** Nới tủ chạy suốt cho đủ khoang góc, lấy chỗ trống hoặc bớt của tủ kế bên. */
  function widen(d, r) {
    const { a, k } = r, by = r.need - a.w, far = 1 - k, g = gaps(d, a)[far]; if (by <= 0) return true;
    if (g === null || g >= by) { cut(a, far, -by); return true; }
    const at = toPlan(a, (far ? 1 : -1) * (a.w / 2 + g + 5), 0), n = d.objects.find(q => q !== a && can(q) && Math.abs(q.rot - a.rot) < 1 && shared(a, q) > 0 && Math.abs(toLocal(q, ...at)[0]) < q.w / 2 && Math.abs(toLocal(q, ...at)[1]) < depth(q) / 2);
    if (!n || n.w - (by - g) < 300) return false;
    cut(n, k, by - g); cut(a, far, -by); return true;
  }
  /** Thay chỗ giao bằng tủ góc chữ L liền khối; `o` là tủ góc mới chưa có vị trí. */
  function corner(d, r, o) {
    const { a, b, k, bk } = r, ca = o.w - r.off, cb = o.d - depth(a) - r.gap; if (a.w - ca < 300 || b.w - cb < 300) return false;
    const P = toPlan(a, k ? a.w / 2 - r.off : r.off - a.w / 2, -depth(a) / 2); o.rot = k ? b.rot : a.rot; Object.assign(o, { x: 0, y: 0 });
    const [dx, dy] = toPlan(o, o.w / 2, o.d / 2); o.x = Math.round((P[0] + dx) * 100) / 100; o.y = Math.round((P[1] + dy) * 100) / 100;
    cut(a, k, ca); cut(b, bk, cb); d.objects.push(o); return true;
  }
  return { join, joints, swap, widen, corner };
}

// ------------------------------------------------------------- Mặt đứng
const NS = 'http://www.w3.org/2000/svg';
const el = (tag, at = {}, ...kids) => { const n = document.createElementNS(NS, tag); for (const [k, v] of Object.entries(at)) if (v !== undefined && v !== null && v !== false) n.setAttribute(k, v); n.append(...kids.filter(Boolean)); return n; };
/** Cao độ từng đợt (mm từ đáy ô) của một ô `z` cao `tall` mm, khớp với lõi Rust `calc.rs`. */
export function shelfYsOf(z, tall) {
  if (!z || tall <= 40) return [];
  if (z.shelf_ys?.length) return z.shelf_ys.map(dy => clamp(Math.round(dy), 20, Math.max(20, tall - 20)));
  if (z.shelves > 0) return Array.from({ length: z.shelves }, (_, i) => Math.round(tall * (i + 1) / (z.shelves + 1)));
  return [];
}
/** Ký hiệu một ô trong khung x, y, w, h (y từ trên xuống, điểm ảnh). */
function symbol(z, x, y, w, h, near = [false, false], mm = 1000, tall = 0, s = {}, up = true) {
  const out = [], line = (a, b, c, d, cls) => out.push(el('line', { x1: a, y1: b, x2: c, y2: d, class: cls })), box = (a, b, c, d, cls) => out.push(el('rect', { x: a, y: b, width: Math.max(0.5, c), height: Math.max(0.5, d), class: cls }));
  const inside = () => {
    const ys = tall > 40 ? shelfYsOf(z, tall) : Array.from({ length: z.shelves || 0 }, (_, i) => (i + 1) / ((z.shelves || 0) + 1));
    for (const dy of ys) {
      const py = tall > 40 ? y + h - h * dy / tall : y + h * dy;
      line(x + 2, py, x + w - 2, py, 'dot');
    }
    if (z.rod) line(x + 4, y + h * 0.12, x + w - 4, y + h * 0.12, 'rod');
    for (let i = 1; i <= z.inner; i++) { const g = Math.min(h * 0.12, 16); box(x + 4, y + h - g * i - 1, w - 8, g - 2, 'in'); }
  };
  // Ô chai: lưới ô vuông hoặc chữ X ở phần đáy; giá ly: hàng ly treo ngược dưới nóc.
  const rack = () => {
    if (!z.rack || z.rack === 'khong') return; if (z.rack === 'ly') { const n = Math.max(3, Math.min(8, Math.round(w / 14))); for (let i = 0; i < n; i++) { const c = x + w * (i + 0.5) / n, r = Math.min(4, w / n * 0.35); line(c, y + 1, c, y + 7, 'ly'); out.push(el('path', { d: `M${c - r} ${y + 13}q0 -6 ${r} -6q${r} 0 ${r} 6Z`, class: 'ly' })); } return; }
    const g = z.rack_h ? Math.min(h, h * z.rack_h / Math.max(1, tall)) : h, t = y + h - g; if (z.rack === 'cheo') { const n = Math.max(1, Math.round(g / w)); for (let i = 0; i < n; i++) { const a = t + g * i / n, b = t + g * (i + 1) / n; line(x, a, x + w, b, 'ly'); line(x + w, a, x, b, 'ly'); if (i) line(x, a, x + w, a, 'ly'); } }
    else { const c = Math.max(2, Math.round(mm / 105)), k = Math.max(1, Math.round(g / (w / c))); for (let i = 1; i < c; i++) line(x + w * i / c, t, x + w * i / c, y + h, 'ly'); for (let i = 0; i < k; i++) line(x, t + g * i / k, x + w, t + g * i / k, 'ly'); }
  };
  const k = w / mm, look = (j, f) => z.leaves?.[j]?.[f] || z[f] || s[f];
  /** Kiểu cánh `j` vẽ trong khung a, b, c × d. */
  const face = (j, a, b, c, d) => {
    const st = look(j, 'style'), g = Math.min(70 * k, c / 4, d / 4), [l, t, iw, ih] = [a + g, b + g, c - 2 * g, d - 2 * g]; if (g < 1.5) return;
    if (['khung', 'phao', 'may', 'kinh', 'lasach'].includes(st)) box(l, t, iw, ih, st === 'kinh' ? 'kieu kinh' : st === 'may' ? 'kieu dan' : 'kieu'); if (st === 'phao' && iw > 12) box(l + 2.5, t + 2.5, iw - 5, ih - 5, 'kieu');
    if (st === 'vom') { const r = Math.min(iw / 2, ih); out.push(el('path', { d: `M${l} ${t + ih}V${t + r}A${iw / 2} ${r} 0 0 1 ${l + iw} ${t + r}V${t + ih}Z`, class: 'kieu kinh' })); }
    if (st === 'soi' || st === 'lam') { const [p, q, n] = st === 'soi' ? [a, c, Math.max(2, Math.round(c / k / 100))] : [l, iw, Math.max(2, Math.min(14, Math.round(iw / 4)))]; for (let i = st === 'soi' ? 1 : 0; i < n + (st === 'lam'); i++) line(p + q * i / n, st === 'soi' ? b : t, p + q * i / n, st === 'soi' ? b + d : t + ih, 'kieu'); }
    if (st === 'lasach') { const n = Math.max(2, Math.min(40, Math.round(ih / 5))); for (let i = 1; i < n; i++) line(l, t + ih * i / n, l + iw, t + ih * i / n, 'kieu'); }
    if (st === 'guong') { line(a + c * 0.2, b + d * 0.55, a + c * 0.7, b + d * 0.2, 'kieu'); line(a + c * 0.35, b + d * 0.62, a + c * 0.8, b + d * 0.32, 'kieu'); }
  };
  /** Tay nắm cánh `j`. `side`: cạnh nắm (0 trái, 1 phải, 2 trên, 3 dưới); `edge`: cạnh của kiểu nắm chạy suốt; `at`: vị trí dọc cạnh; `hingeLeft`: cánh mở bản lề trái (null nếu không phải cánh quay). */
  const pull = (j, a, b, c, d, side, edge, at, hingeLeft = null) => {
    const v = look(j, 'pull') || 'thanh', pos = look(j, 'pull_pos') || 'tu-dong';
    const mapPos = { trai: 0, phai: 1, tren: 2, duoi: 3 };
    const over = mapPos[pos];
    const effSide = over !== undefined ? over : side;
    const effEdge = over !== undefined ? over : edge;
    const all = ['mep', 'gola', 'mang', 'vat'].includes(v), e = all ? effEdge : effSide, ver = e < 2;
    const isPoint = v === 'num' || v === 'lo';
    let m;
    if (all) m = ver ? b + d / 2 : a + c / 2;
    else if (ver) m = over !== undefined ? (hingeLeft !== null ? at : b + d / 2) : at;
    else if (isPoint && hingeLeft !== null) m = hingeLeft ? a + c - 5 : a + 5;
    else m = a + c / 2;
    const far = e % 2, in1 = q => (ver ? (far ? a + c - q : a + q) : far ? b + d - q : b + q);
    const bar = (len, dist, cls) => (ver ? line(in1(dist), m - len / 2, in1(dist), m + len / 2, cls) : line(m - len / 2, in1(dist), m + len / 2, in1(dist), cls)), run = ver ? d : c, dot = (r, dist, cls) => out.push(el('circle', { cx: ver ? in1(dist) : m, cy: ver ? m : in1(dist), r, class: cls })), strip = (len, wide, cls) => (ver ? box(far ? a + c - wide : a, m - len / 2, wide, len, cls) : box(m - len / 2, far ? b + d - wide : b, len, wide, cls));
    if (v === 'khong' || v === 'nhan') { if (v === 'nhan') dot(1.8, 5, 'nut'); return; }
    if (v === 'num') dot(2.2, 5, 'nut-day'); else if (v === 'lo') dot(2.6, 5, 'khoet'); else if (v === 'khe') bar(Math.min(12, run * 0.4), 5, 'khe'); else if (v === 'am') { const q = Math.min(12, run * 0.4); ver ? box(in1(5) - 2, m - q / 2, 4, q, 'khoet') : box(m - q / 2, in1(5) - 2, q, 4, 'khoet'); }
    else if (v === 'dai') bar(run * 0.7, 4, 'tay'); else if (v === 'mep' || v === 'gola') strip(run, 2.5, 'nam'); else if (v === 'vat') strip(run, 4, 'vat'); else if (v === 'mang') strip(Math.min(run * 0.5, Math.max(12, 160 * k)), 4, 'khoet');
    else if (v === 'khoet') { const r = Math.min(6, run / 4), p = in1(0), q = far ? -r : r; out.push(el('path', { d: ver ? `M${p} ${m - r}Q${p + q * 2} ${m} ${p} ${m + r}Z` : `M${m - r} ${p}Q${m} ${p + q * 2} ${m + r} ${p}Z`, class: 'khoet' })); }
    else bar(Math.min(ver ? 20 : c * 0.3, run * 0.4), 4, 'tay');
  };
  if (z.kind === 'ho') { box(x, y, w, h, 'ho'); inside(); rack(); }
  else if (z.kind === 'tb') { box(x, y, w, h, 'tb'); box(x + w * 0.12, y + h * 0.2, w * 0.76, h * 0.62, 'may'); }
  else if (z.kind === 'gia') { box(x + 1, y + 1, w - 2, h - 2, 'mat'); face(0, x + 1, y + 1, w - 2, h - 2); line(x + 2, y + h - 2, x + w - 2, y + 2, 'mo'); }
  else if (z.kind === 'keo') {
    const n = Math.max(1, z.n || 0, z.drawer_hs?.length || 0);
    const hs = z.drawer_hs?.length && tall > 40 ? fitSizes(tall, Array.from({ length: n }, (_, idx) => z.drawer_hs[idx] || 0), 60)[0] : splitEven(tall || 1000, n);
    const sumH = hs.reduce((a, b) => a + b, 0) || 1;
    let cy = y + h;
    for (let j = 0; j < n; j++) {
      const dh = h * hs[j] / sumH; cy -= dh;
      const q = [x + 1, cy + 1, w - 2, Math.max(2, dh - 2)];
      box(...q, 'mat'); face(j, ...q); pull(j, ...q, 2, 2, x + w / 2, null);
    }
  }
  else if (z.kind === 'nang') { const q = [x + 1, y + 1, w - 2, h - 2]; box(...q, 'mat'); face(0, ...q); inside(); out.push(el('polyline', { points: `${x + 2},${y + 2} ${x + w / 2},${y + h - 3} ${x + w - 2},${y + 2}`, class: 'mo' })); pull(0, ...q, 3, 3, x + w / 2, null); }
  else {
    const n = z.n || (mm > 600 ? 2 : 1), dw = w / n, high = tall > 1300, len = Math.min(10, h / 5);
    for (let i = 0; i < n; i++) { const q = [x + dw * i + 1, y + 1, dw - 2, h - 2]; box(...q, 'mat'); face(i, ...q); }
    inside();
    for (let i = 0; i < n; i++) { const left = n > 1 ? i % 2 === 0 : z.side ? z.side === 1 : !near[0], a = x + dw * i + 2, b = a + dw - 4, [hx, tx] = left ? [a, b] : [b, a], side = left ? 1 : 0; out.push(el('polyline', { points: `${hx},${y + 2} ${tx},${y + h / 2} ${hx},${y + h - 2}`, class: 'mo' }));
      pull(i, x + dw * i + 1, y + 1, dw - 2, h - 2, side, high ? side : up ? 2 : 3, !tall || high ? y + h / 2 : up ? y + 5 + len : y + h - 5 - len, left); }
  }
  return out;
}
/** Hình nhỏ của một mẫu khoang. */
export const mini = zones => { const [hs] = fitSizes(700, zones.map(z => z.h * 0.75), 60); let y = 0; return el('svg', { viewBox: '0 0 34 40', class: 'tk-mini', 'aria-hidden': 'true' }, ...zones.flatMap((z, i) => { const h = hs[i] / 700 * 38, r = symbol(z, 1, 1 + y, 32, h, undefined, z.rack === 'o' ? 500 : 1000); y += h; return r; })); };

/** Vẽ mặt đứng tủ. `act.pick(i, t, z)`, `act.drag(ev, move)`, `act.width`, `act.moveBay`, `act.height`, `act.shelf`, `act.dim(i)`. */
export function elevation(o, s, lay, sel, W, act) {
  const M = [8, 28, 48, 24], maxH = W > 400 ? 380 : 260, k = Math.min((W - M[0] - M[2]) / o.w, maxH / o.h), H = o.h * k, x0 = M[0] + (W - M[0] - M[2] - o.w * k) / 2, y0 = M[1], X = v => x0 + v * k, Y = v => y0 + (o.h - s.plinth - v) * k, e = endsOf(s);
  const svg = el('svg', { viewBox: `0 0 ${W} ${H + M[1] + M[3]}`, width: W, height: H + M[1] + M[3], class: 'tk-front', role: 'group', 'aria-label': 'Mặt đứng tủ, bấm vào khoang để chỉnh hoặc kéo vách / khoang / đợt' });
  const text = (x, y, t, cls, more) => { const n = el('text', { x, y, class: cls, ...more }); n.textContent = t; svg.append(n); return n; };
  if (s.plinth > 0) svg.append(el('rect', { x: X(0), y: Y(0), width: o.w * k, height: s.plinth * k, class: 'chan' }));
  const total = lay.tiers.reduce((a, b) => a + b, 0);
  for (const j of [0, 1]) {
    const blind = e[j].blind * k, fil = e[j].filler * k, a = j ? X(o.w) - blind : X(0), f = j ? a - fil : a + blind;
    if (blind) { svg.append(el('rect', { x: a, y: Y(total), width: blind, height: total * k, class: 'khuat' })); if (blind > 16 && total * k > 74) text(a + blind / 2, Y(total / 2), 'Góc khuất', 'ghi', { transform: `rotate(-90 ${a + blind / 2} ${Y(total / 2)})` }); }
    if (fil) svg.append(el('rect', { x: f, y: Y(total), width: Math.max(2, fil), height: total * k, class: 'nep' }));
  }
  const HOOD_SHORT = { 'am-keo': 'Hút mùi 01', 'am-kin': 'Hút mùi 02', 'chu-t': 'Hút mùi 03', 'kinh-vat': 'Hút mùi 04', 'co-dien': 'Hút mùi 05', 'ke-led': 'Hút mùi 06' };
  const DISH_SHORT = { 'nh-blum-hf': 'Giá bát · HF', 'nh-blum-hk': 'Giá bát · HK', 'nh-thuy-luc': 'Giá bát · TL', 'nh-canh-mo': 'Giá bát 2T', 'cd-blum-hf': 'Giá bát CĐ' };
  const last = lay.bays.length - 1;
  lay.bays.forEach((b, i) => {
    const mine = sel?.i === i, near = [i === 0 && lead(e[0]) > 0, i === last && lead(e[1]) > 0], g = el('g', { class: 'khoang' + (mine ? ' on' : '') });
    const hood = b.cabin.hood && b.cabin.hood !== 'khong' ? b.cabin.hood : '';
    const dish = !hood && b.cabin.dish && b.cabin.dish !== 'khong' ? b.cabin.dish : '';
    if (b.cabin.void) { g.append(el('rect', { x: X(b.x), y: Y(lay.tiers[0]), width: b.w * k, height: lay.tiers[0] * k + s.plinth * k, class: 'trong' })); if (b.w * k > 40) { const t = el('text', { x: X(b.x + b.w / 2), y: Y(lay.tiers[0] / 2), class: 'ghi' }); t.textContent = 'Trống'; g.append(t); } }
    b.tiers.forEach((slots, t) => slots.forEach((q, z) => {
      if (b.cabin.void && !t) { if (!z) g.append(hot(X(b.x), Y(lay.tiers[0]), b.w * k, lay.tiers[0] * k, i, 0, 0, `Khoang ${i + 1}, trống`)); return; }
      if (hood && !t) {
        if (z > 0) return;
        const [x, y, w, h] = [X(b.x), Y(lay.tiers[0]), b.w * k, lay.tiers[0] * k];
        const hdr = hood === 'chu-t' ? h * 0.38 : hood === 'kinh-vat' ? h * 0.35 : hood === 'ke-led' ? h * 0.75 : hood === 'am-keo' ? h * 0.92 : h;
        if (hood === 'chu-t' || hood === 'kinh-vat') {
          g.append(el('rect', { x: x + 1, y: y + 1, width: Math.max(1, w - 2), height: Math.max(1, hdr - 2), class: 'mat' }));
          g.append(el('rect', { x: x + w * 0.33, y: y + hdr, width: Math.max(1, w * 0.34), height: Math.max(1, (h - hdr) * 0.7), class: 'may' }));
          if (hood === 'chu-t') g.append(el('rect', { x: x + 2, y: y + h - Math.max(6, h * 0.1), width: Math.max(1, w - 4), height: Math.max(5, h * 0.08), class: 'may' }));
          else g.append(el('path', { d: `M${x + 3} ${y + hdr + (h - hdr) * 0.35}H${x + w - 3}L${x + w - 6} ${y + h - 4}H${x + 6}Z`, class: 'may' }));
        } else if (hood === 'co-dien') {
          g.append(el('path', { d: `M${x + w * 0.14} ${y + 1}H${x + w * 0.86}V${y + h * 0.6}H${x + w - 1}V${y + h * 0.86}H${x + 1}V${y + h * 0.6}H${x + w * 0.14}Z`, class: 'mat' }));
          g.append(el('rect', { x: x + w * 0.2, y: y + h * 0.86, width: Math.max(1, w * 0.6), height: Math.max(3, h * 0.05), class: 'may' }));
        } else if (hood === 'ke-led') {
          g.append(el('rect', { x: x + 1, y: y + 1, width: Math.max(1, w - 2), height: Math.max(1, hdr - 2), class: 'mat' }));
          g.append(el('rect', { x: x + 1, y: y + hdr, width: Math.max(1, w - 2), height: Math.max(1, h - hdr - 1), class: 'ho' }));
          g.append(el('line', { x1: x + 4, y1: y + hdr + 3, x2: x + w - 4, y2: y + hdr + 3, class: 'rod' }));
        } else {
          g.append(...symbol(q.zone, x, y, w, hdr, near, b.w, lay.tiers[0], s, false));
          g.append(el('rect', { x: x + 2, y: y + h - Math.max(5, h * 0.08), width: Math.max(1, w - 4), height: Math.max(4, h * 0.07), class: 'may' }));
        }
        if (w > 46 && h > 26) {
          const lb = el('text', { x: x + w / 2, y: y + (hood === 'chu-t' || hood === 'kinh-vat' ? hdr / 2 : h * 0.48), class: 'ghi' });
          lb.textContent = HOOD_SHORT[hood] || 'Hút mùi';
          g.append(lb);
        }
        if (mine && sel.t === 0) g.append(el('rect', { x: x + 1, y: y + 1, width: Math.max(1, w - 2), height: Math.max(1, h - 2), class: 'chon' }));
        g.append(hot(x, y, w, h, i, 0, 0, `Khoang ${i + 1}: ${HOOD_SHORT[hood] || 'Hút mùi'}`));
        return;
      }
      if (dish && !t) {
        if (z > 0) return;
        const [x, y, w, h] = [X(b.x), Y(lay.tiers[0]), b.w * k, lay.tiers[0] * k];
        const bifold = dish === 'nh-blum-hf' || dish === 'cd-blum-hf';
        const singleLift = dish === 'nh-blum-hk' || dish === 'nh-thuy-luc';
        if (bifold) {
          const hh = h / 2;
          g.append(el('rect', { x: x + 1, y: y + 1, width: Math.max(1, w - 2), height: Math.max(1, hh - 2), class: 'mat' }));
          g.append(...symbol({ ...q.zone, kind: 'nang', shelves: 0, inner: 0, rod: false }, x, y + hh, w, hh, near, b.w, lay.tiers[0] / 2, s, false));
          g.append(el('polyline', { points: `${x + 2},${y + 2} ${x + w / 2},${y + hh - 2} ${x + w - 2},${y + 2}`, class: 'mo' }));
        } else if (singleLift) {
          g.append(...symbol({ ...q.zone, kind: 'nang', shelves: 0, inner: 0, rod: false }, x, y, w, h, near, b.w, lay.tiers[0], s, false));
        } else {
          g.append(...symbol({ ...q.zone, kind: 'canh', shelves: 0, inner: 0, rod: false }, x, y, w, h, near, b.w, lay.tiers[0], s, false));
        }
        // Ký hiệu 2 tầng giá bát đũa inox bên trong khoang
        for (const r of [0.34, 0.72]) g.append(el('line', { x1: x + 5, y1: y + h * r, x2: x + w - 5, y2: y + h * r, class: 'dot' }));
        if (dish !== 'cd-blum-hf' && w > 24 && h > 28) {
          g.append(el('path', { d: `M${x + w / 2} ${y + h * 0.72}v${Math.max(4, h * 0.12)}m-2.5-2.5l2.5 2.5 2.5-2.5`, class: 'ly' }));
        }
        if (w > 38 && h > 30) {
          const lb = el('text', { x: x + w / 2, y: y + h * 0.50, class: 'ghi' });
          lb.textContent = w > 72 ? (DISH_SHORT[dish] || 'Giá bát 2T') : 'Giá bát';
          g.append(lb);
        }
        if (mine && sel.t === 0) g.append(el('rect', { x: x + 1, y: y + 1, width: Math.max(1, w - 2), height: Math.max(1, h - 2), class: 'chon' }));
        g.append(hot(x, y, w, h, i, 0, 0, `Khoang ${i + 1}: ${DISH_SHORT[dish] || 'Giá bát 2 tầng'}`));
        return;
      }
      const [x, y, w, h] = [X(b.x), Y(q.y + q.h), b.w * k, q.h * k];
      g.append(...symbol(q.zone, x, y, w, h, near, b.w, q.h, s, !t && s.plinth > 0 && !(z + 1 < slots.length && q.y + s.plinth > 1100)));
      if (mine && sel.t === t && sel.z === z) g.append(el('rect', { x: x + 1, y: y + 1, width: w - 2, height: Math.max(1, h - 2), class: 'chon' }));
      g.append(hot(x, y, w, h, i, t, z, `Khoang ${i + 1}, ô ${z + 1}: ${KINDS.find(n => n[0] === q.zone.kind)[1]}`));
    }));
    svg.append(g);
    // Số đo bề rộng từng khoang; khoang đặt cứng in đậm.
    const px = b.w * k; svg.append(el('path', { d: `M${X(b.x)} 17v6M${X(b.x + b.w)} 17v6M${X(b.x)} 20h${px}`, class: 'dim' }));
    if (px > 24) { const t = text(X(b.x + b.w / 2), 11, fmt(b.w), 'so' + (b.cabin.w > 0 ? ' cung' : '') + (mine ? ' on' : ''), { 'data-w': i }); t.addEventListener('click', () => act.dim(i)); }
  });
  function hot(x, y, w, h, i, t, z, name) { const n = el('rect', { x, y, width: w, height: h, class: 'hot', tabindex: 0, role: 'button', 'aria-label': name, 'data-z': `${i}.${t}.${z}` }), go = () => act.pick(i, t, z); n.addEventListener('click', go); n.addEventListener('keydown', ev => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); go(); } }); return n; }
  // Vạch chia kéo được: dọc (hồi ngăn) giữa hai khoang, ngang giữa hai ô, đợt tủ bên trong ô, và tay nắm di chuyển cả khoang.
  const grip = (at, dir, name, move, tip) => {
    const n = el('rect', { ...at, class: 'keo ' + dir, 'data-g': name });
    if (tip) { const tt = el('title'); tt.textContent = tip; n.append(tt); }
    n.addEventListener('pointerdown', ev => {
      ev.preventDefault(); ev.stopPropagation();
      const from = [ev.clientX, ev.clientY], r = svg.getBoundingClientRect().width / W, st = {};
      act.drag(ev, q => move(dir === 'doc' || dir === 'bay' ? (q.clientX - from[0]) / k / r : (from[1] - q.clientY) / k / r, q, st));
    });
    svg.append(n);
    return n;
  };
  for (let i = 0; i < last; i++) {
    const b = lay.bays[i], c = lay.bays[i + 1], gx = X(c.x), midY = Y(total / 2);
    svg.append(el('rect', { x: gx - 2, y: midY - 12, width: 4, height: 24, rx: 2, class: 'grip-pill' }));
    grip({ x: gx - 5, y: Y(total), width: 10, height: total * k }, 'doc', `v${i}`, (v, q) => act.width(i, b.w, b.w + c.w, v, q), 'Kéo ngang để chỉnh bề rộng 2 khoang kề');
  }
  const b = lay.bays[sel?.i];
  if (b) {
    // Tay nắm di chuyển cả khoang (giữ nguyên bề rộng khoang, 2 khoang và hồi/đợt bên cạnh tự co giãn theo).
    if (lay.bays.length >= 2 && act.moveBay) {
      const bwPx = b.w * k, pw = Math.min(Math.max(22, bwPx - 14), 46), mx = X(b.x + b.w / 2), my = Y(total) + 4;
      svg.append(el('rect', { x: mx - pw / 2, y: my, width: pw, height: 11, rx: 5, class: 'bay-pill' }));
      svg.append(el('path', { d: `M${mx - 6} ${my + 5.5}h12M${mx - 4} ${my + 3.3}l-2.5 2.2 2.5 2.2M${mx + 4} ${my + 3.3}l2.5 2.2-2.5 2.2`, class: 'bay-pill-ic' }));
      grip({ x: Math.max(X(b.x) + 5, mx - pw / 2 - 4), y: my - 2, width: Math.min(Math.max(12, bwPx - 10), pw + 8), height: 15 }, 'bay', `m${sel.i}`, (v, q, st) => act.moveBay(sel.i, v, q, st), 'Kéo ngang để di chuyển khoang này; hồi tủ, đợt và các khoang bên cạnh tự co giãn theo');
    }
    const slots = b.cabin.void && !sel.t ? [] : b.tiers[sel.t] || [], right = X(o.w) + 6;
    slots.slice(0, -1).forEach((q, z) => {
      const gy = Y(q.y);
      svg.append(el('rect', { x: X(b.x + b.w / 2) - 12, y: gy - 2, width: 24, height: 4, rx: 2, class: 'grip-pill' }));
      grip({ x: X(b.x) + 4, y: gy - 5, width: Math.max(8, b.w * k - 8), height: 10 }, 'ngang', `h${z}`, (v, ev) => act.height(sel.i, sel.t, z, q.h, q.h + slots[z + 1].h, -v, ev), 'Kéo dọc để chỉnh chiều cao 2 ô');
    });
    // Đợt tủ kéo lên/xuống trực tiếp trong ô đang chọn.
    const curSlot = slots[sel.z], hood = !sel.t && b.cabin.hood && b.cabin.hood !== 'khong', dish = !sel.t && b.cabin.dish && b.cabin.dish !== 'khong';
    if (curSlot && !hood && !dish && act.shelf) {
      const ys = shelfYsOf(curSlot.zone, curSlot.h);
      ys.forEach((dy, si) => {
        const sy = Y(curSlot.y + dy);
        svg.append(el('line', { x1: X(b.x) + 4, y1: sy, x2: X(b.x + b.w) - 4, y2: sy, class: 'dot-on' }));
        svg.append(el('rect', { x: X(b.x + b.w / 2) - 10, y: sy - 2, width: 20, height: 4, rx: 2, class: 'grip-pill shelf' }));
        grip({ x: X(b.x) + 5, y: sy - 5, width: Math.max(8, b.w * k - 10), height: 10 }, 'ngang', `s${si}`, (v, ev, st) => act.shelf(sel.i, sel.t, sel.z, si, dy, v, curSlot.h, ev, st), `Kéo dọc để dời đợt ${si + 1} (cách đáy ô ${fmt(dy)} mm)`);
      });
    }
    if (slots.length > 1) for (const q of slots) { svg.append(el('path', { d: `M${right} ${Y(q.y + q.h)}h6M${right} ${Y(q.y)}h6M${right + 3} ${Y(q.y + q.h)}V${Y(q.y)}`, class: 'dim' })); if (q.h * k > 11) text(right + 8, Y(q.y + q.h / 2), fmt(q.h), 'so cao' + (q.zone.h > 0 ? ' cung' : '')); }
  }
  text(X(o.w / 2), H + M[1] + 15, `Tổng ${fmt(o.w)} × cao ${fmt(o.h)} mm`, 'so tong');
  return svg;
}

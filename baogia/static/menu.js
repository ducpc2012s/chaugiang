// Menu chuột phải: danh sách lệnh, ô nhập nhanh và menu con. Nội dung do bên gọi dựng lại mỗi khi dữ liệu đổi.
const EDGE = 8, small = () => innerWidth < 700;
const svg = (tag, at, ...kids) => { const n = document.createElementNS('http://www.w3.org/2000/svg', tag); for (const [k, v] of Object.entries(at)) n.setAttribute(k, v); n.append(...kids); return n; };
const arrow = d => svg('svg', { viewBox: '0 0 24 24', 'aria-hidden': 'true', class: 'mi-arrow' }, svg('path', { d }));

export class Menu {
  /** `h`: hàm tạo phần tử của trang. */
  constructor(h) {
    this.h = h; this.cur = null; this.subs = new Map(); this.timer = 0; this.from = null;
    addEventListener('pointerdown', e => { this.from = null; if (!this.cur) return; if (this.inside(e.target)) this.down = true; else { this.from = e.target.closest?.('button'); this.close(); } }, true);
    // Không thay nội dung giữa lúc nhấn và thả chuột, kẻo mất cú bấm.
    for (const t of ['pointerup', 'pointercancel']) addEventListener(t, () => { this.down = false; if (this.late) { this.late = false; setTimeout(() => this.refresh()); } }, true);
    addEventListener('resize', () => this.close()); addEventListener('blur', () => { if (!document.hasFocus()) clearTimeout(this.timer); });
  }
  get isOpen() { return !!this.cur; }
  inside(t) { return !!this.cur && (this.cur.el.contains(t) || !!this.cur.sub?.el.contains(t)); }
  /** Mở tại điểm (x, y) trên màn hình. `build()` trả nội dung, hoặc null khi vật không còn. */
  open(x, y, build, label = 'Menu') {
    this.close(); const el = this.box(label); this.cur = { el, x, y, build, sub: null, back: document.activeElement };
    if (!this.fill()) return; this.place(el, x, y); el.focus({ preventScroll: true });
  }
  box(label) {
    const el = this.h('div.tk-menu', { role: 'menu', tabIndex: -1, 'aria-label': label }); el.addEventListener('contextmenu', e => { if (!e.target.matches('input, textarea')) e.preventDefault(); });
    el.addEventListener('keydown', e => this.key(e, el)); document.body.append(el); return el;
  }
  fill() {
    const c = this.cur; this.subs.clear(); const body = c.build();
    if (!body) { this.close(); return false; }
    c.el.replaceChildren(...body.flat(9).filter(Boolean)); if (c.sub) this.fillSub(); return true;
  }
  fillSub() {
    const c = this.cur, s = c.sub, d = this.subs.get(s.id); if (!d) { s.el.remove(); c.sub = null; return; }
    s.el.classList.toggle('wide', !!d.wide);
    s.el.replaceChildren(...[small() && this.h('button.mi.mi-back', { type: 'button', onclick: () => this.closeSub(true) }, arrow('M15 6l-6 6 6 6'), this.h('span', {}, d.label)), !small() && !d.bare && this.h('div.mi-title', {}, d.label), d.build()].flat(9).filter(Boolean));
    c.el.querySelector(`[data-sub="${s.id}"]`)?.classList.add('mo');
  }
  /** Dựng lại nội dung tại chỗ, giữ ô đang đứng và vị trí cuộn. Ô đang gõ dở thì để yên. */
  refresh() {
    const c = this.cur; if (!c) return; if (this.down) { this.late = true; return; } const act = document.activeElement, box = this.inside(act) ? (c.sub?.el.contains(act) ? 'sub' : 'main') : null;
    if (box && typing(act)) return;
    const list = el => [...el.querySelectorAll('button, input, select')], of = () => (box === 'sub' ? c.sub?.el : c.el), at = box ? list(of()).indexOf(act) : -1, key = box && act.dataset.f, y = [c.el.scrollTop, c.sub?.el.scrollTop || 0];
    if (!this.fill()) return; this.place(c.el, c.x, c.y); c.el.scrollTop = y[0]; if (c.sub) { this.placeSub(); c.sub.el.scrollTop = y[1]; }
    if (box) { const el = of() || c.el, n = (key && el.querySelector(`[data-f="${CSS.escape(key)}"]`)) || (at >= 0 && list(el)[at]) || null; (n || el).focus({ preventScroll: true }); if (n?.matches('input:not([type=checkbox])')) n.select(); }
  }
  place(el, x, y) {
    el.style.maxHeight = innerHeight - 2 * EDGE + 'px'; const w = el.offsetWidth, h = el.offsetHeight;
    // Menu dài phải dời lên thì lùi ngang một chút để không che vật đang chỉnh.
    if (y + h + EDGE > innerHeight && !small()) x += x + w + 40 < innerWidth ? 28 : 0;
    el.style.left = Math.max(EDGE, x + w + EDGE > innerWidth ? (x - w > EDGE ? x - w : innerWidth - w - EDGE) : x) + 'px'; el.style.top = Math.max(EDGE, Math.min(y, innerHeight - h - EDGE)) + 'px';
  }
  placeSub() {
    const { el, sub } = this.cur, from = el.querySelector(`[data-sub="${sub.id}"]`)?.getBoundingClientRect(), m = el.getBoundingClientRect(), s = sub.el; s.style.maxHeight = innerHeight - 2 * EDGE + 'px';
    if (small()) { Object.assign(s.style, { left: m.left + 'px', width: m.width + 'px', minHeight: m.height + 'px' }); s.style.top = Math.max(EDGE, Math.min(m.top, innerHeight - s.offsetHeight - EDGE)) + 'px'; return; }
    const w = s.offsetWidth, right = m.right + w + EDGE - 4 <= innerWidth; s.style.left = Math.max(EDGE, right ? m.right - 4 : m.left - w + 4) + 'px'; s.style.top = Math.max(EDGE, Math.min((from?.top ?? m.top) - 6, innerHeight - s.offsetHeight - EDGE)) + 'px';
  }
  openSub(id, focus) {
    clearTimeout(this.timer); const c = this.cur; if (!c) return; if (c.sub?.id === id) { if (focus) this.first(c.sub.el); return; }
    this.closeSub(); c.sub = { id, el: this.box(this.subs.get(id)?.label) }; this.fillSub(); if (c.sub) { this.placeSub(); if (focus) this.first(c.sub.el); }
  }
  closeSub(focus) {
    const c = this.cur; clearTimeout(this.timer); if (!c?.sub) return; const { id, el } = c.sub; if (el.contains(document.activeElement)) document.activeElement.blur();
    if (this.cur !== c || !c.sub) return; c.sub = null; el.remove(); const b = c.el.querySelector(`[data-sub="${id}"]`); b?.classList.remove('mo'); if (focus) (b || c.el).focus({ preventScroll: true });
  }
  close() {
    const c = this.cur; clearTimeout(this.timer); if (!c) return;
    // Ô đang gõ được ghi nhận trước khi menu biến mất.
    if (this.inside(document.activeElement)) document.activeElement.blur();
    this.cur = null; this.down = this.late = false; c.sub?.el.remove(); c.el.remove();
  }
  first(el) { (el.querySelector('.mi:not(:disabled):not(.mi-back), button:not(:disabled):not(.mi-back), input') || el).focus({ preventScroll: true }); }
  key(e, el) {
    const typed = e.target.matches('input:not([type=checkbox]), textarea'), sub = this.cur?.sub?.el === el;
    if (e.key === 'Escape') { e.stopPropagation(); e.preventDefault(); if (sub) this.closeSub(true); else this.close(); return; }
    if (e.key === 'Enter' && typed) { e.stopPropagation(); e.preventDefault(); e.target.blur(); el.focus({ preventScroll: true }); return; }
    if (typed || e.target.matches('select')) { e.stopPropagation(); return; }
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) { e.stopPropagation(); e.preventDefault(); const l = [...el.querySelectorAll('button:not(:disabled), input, select')], i = l.indexOf(document.activeElement); l.at(i < 0 ? (step > 0 ? 0 : -1) : (i + step) % l.length)?.focus(); }
    else if (e.key === 'ArrowRight') { e.stopPropagation(); if (e.target.dataset.sub) this.openSub(e.target.dataset.sub, true); }
    else if (e.key === 'ArrowLeft') { e.stopPropagation(); if (sub) this.closeSub(true); }
    else if (e.key === 'Tab' || e.key === ' ' || e.key === 'Enter') e.stopPropagation();
  }
  // ----------------------------------------------------------- Các loại dòng
  /** Một lệnh. `stay`: làm xong vẫn để menu mở; `on`: dòng bật/tắt có dấu chọn. */
  item(ic, label, fn, { key, danger, off, on, stay, note } = {}) {
    const { h } = this, box = on !== undefined;
    const b = h('button.mi' + (danger ? '.danger' : ''), { type: 'button', role: box ? 'menuitemcheckbox' : 'menuitem', 'aria-checked': box ? String(!!on) : undefined, disabled: off, onclick: () => { if (!stay && !box) this.close(); fn(); } }, box ? h('i.mi-check' + (on ? '.on' : ''), {}, on && arrow('M5 12.500l4.500 4.500L19 7.500')) : ic || h('i'), h('span', {}, label), note && h('small', {}, note), key && h('kbd', {}, key));
    b.addEventListener('pointerenter', e => { if (e.pointerType === 'mouse') this.later(() => { if (!this.cur?.sub?.el.contains(document.activeElement) || !document.activeElement.matches('input, select')) this.closeSub(); }, 220); });
    return b;
  }
  /** Dòng mở menu con. */
  sub(id, ic, label, value, build, { wide, bad, bare } = {}) {
    const { h } = this; this.subs.set(id, { label, build, wide, bare });
    const b = h('button.mi', { type: 'button', role: 'menuitem', 'aria-haspopup': 'menu', 'data-sub': id, onclick: () => this.openSub(id, small()) }, ic || h('i'), h('span', {}, label), value !== undefined && value !== null && value !== '' && (typeof value === 'string' ? h('small' + (bad ? '.lo' : ''), {}, value) : value), arrow('M9 6l6 6-6 6'));
    b.addEventListener('pointerenter', e => { if (e.pointerType === 'mouse') this.later(() => this.openSub(id), 110); }); return b;
  }
  later(f, ms) { clearTimeout(this.timer); this.timer = setTimeout(f, ms); }
  sep() { return this.h('hr'); }
  head(title, note) { return this.h('div.mi-head', {}, this.h('b', {}, title), note && this.h('small', {}, note)); }
}
/** Ô chữ, số đang gõ dở (chưa ghi nhận). */
export const typing = el => !!el?.matches?.('input:not([type=checkbox]):not([type=color]), textarea') && el._v !== undefined && el.value !== String(el._v);

// Lớp mỏng nối giao diện với phần lõi Rust: gửi ô vừa sửa, nhận trang đã tính
// lại và vá phần thay đổi. Không có phép tính nghiệp vụ nào ở đây.
'use strict';
const $ = (s, r = document) => r.querySelector(s);
let queue = Promise.resolve(), pending = 0, toastTimer, matKetNoi = false;
// Ô đang gõ dở và ô đã sửa nhưng chưa lưu xong: không để kết quả cũ ghi đè.
const typing = new WeakSet(), waiting = new Map(), dirtyControls = new Set();
const keep = el => (el === document.activeElement && typing.has(el)) || waiting.has(el.dataset.k);
const hasDirty = el => {
  for (const c of dirtyControls) {
    if (!c.isConnected) dirtyControls.delete(c);
    else if (el.contains(c)) return true;
  }
  return false;
};

function toast(msg, good) {
  const t = $('#toast');
  t.textContent = msg; t.className = good ? 'good' : ''; t.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { t.hidden = true; }, good ? 2500 : 7000);
}

// Hộp hỏi của chính phần mềm. Có `value`: hỏi một dòng chữ, trả về chữ hoặc null; không có: trả về true/false.
function hoi(msg, { ok = 'Đồng ý', value } = {}) {
  return new Promise(done => {
    const make = (tag, props, ...kids) => { const n = Object.assign(document.createElement(tag), props); n.append(...kids); return n; };
    const text = value !== undefined, field = text && make('input', { value, autocomplete: 'off' }), no = make('button', { type: 'button', textContent: 'Thôi' }), yes = make('button', { className: 'primary', textContent: ok });
    const d = make('dialog', { className: 'hoi' }, make('form', { method: 'dialog' }, make('p', { textContent: msg }), ...(text ? [field] : []), make('div', { className: 'actions' }, no, yes)));
    let agreed = false;
    no.onclick = () => d.close();
    d.firstChild.onsubmit = () => { agreed = true; };
    d.onclose = () => { d.remove(); done(text ? (agreed ? field.value : null) : agreed); };
    // Phím Delete, Esc… trong hộp không được chạm tới bản vẽ bên dưới.
    d.addEventListener('keydown', e => e.stopPropagation());
    document.body.append(d); d.showModal(); if (text) field.select(); else yes.focus();
  });
}

// Vá cây DOM tại chỗ để không mất con trỏ và nội dung đang gõ.
function morph(a, b) {
  if (a.nodeType !== b.nodeType || a.nodeName !== b.nodeName || (a.id || '') !== (b.id || '')) { a.replaceWith(b); return; }
  if (a.nodeType !== 1) { if (a.data !== b.data) a.data = b.data; return; }
  if (a.nodeName !== 'INPUT' && a.nodeName !== 'TEXTAREA' && a.nodeName !== 'SELECT' && !hasDirty(a) && a.isEqualNode(b)) return;
  const keepOpen = a.nodeName === 'DETAILS';
  for (const { name } of [...a.attributes]) if (!b.hasAttribute(name) && !(keepOpen && name === 'open')) a.removeAttribute(name);
  for (const { name, value } of [...b.attributes]) if (a.getAttribute(name) !== value) a.setAttribute(name, value);
  if (a.nodeName === 'INPUT') {
    if (keep(a)) return;
    if (a.type === 'checkbox') a.checked = b.checked; else a.value = b.value;
    dirtyControls.delete(a);
    return;
  }
  if (a.nodeName === 'TEXTAREA') {
    const kept = keep(a);
    const v = kept ? a.value : b.value;
    a.defaultValue = b.defaultValue;
    a.value = v;
    if (!kept) dirtyControls.delete(a);
    return;
  }
  const val = b.nodeName === 'SELECT' ? b.value : null;
  let byId = null;
  for (let c = a.firstElementChild; c; c = c.nextElementSibling) {
    if (c.id) {
      if (!byId) byId = new Map();
      byId.set(c.id, c);
    }
  }
  let cur = a.firstChild;
  for (const nb of [...b.childNodes]) {
    const match = nb.id && byId?.get(nb.id);
    if (match) {
      if (match !== cur) a.insertBefore(match, cur); else cur = cur.nextSibling;
      morph(match, nb);
    } else if (cur && !(cur.id && $('#' + CSS.escape(cur.id), b)) && cur.nodeName === nb.nodeName && !nb.id && !cur.id) {
      const next = cur.nextSibling; morph(cur, nb); cur = next;
    } else a.insertBefore(nb, cur);
  }
  while (cur) { const n = cur.nextSibling; cur.remove(); cur = n; }
  if (val !== null && !keep(a)) {
    if (a.value !== val) a.value = val;
    dirtyControls.delete(a);
  }
}

let bomTab = 'gia';
function syncBomSheet() {
  const sheet = $('#bom-sheet');
  if (!sheet) return;
  const tabs = [...sheet.querySelectorAll('[data-bom-tab]')];
  if (!tabs.length) return;
  if (!tabs.some(t => t.dataset.bomTab === bomTab)) bomTab = tabs[0].dataset.bomTab;
  for (const t of tabs) {
    const on = t.dataset.bomTab === bomTab;
    t.setAttribute('aria-selected', on ? 'true' : 'false');
    t.tabIndex = on ? 0 : -1;
  }
  for (const p of sheet.querySelectorAll('[data-bom-pane]')) {
    p.hidden = p.dataset.bomPane !== bomTab;
  }
}

function show(html) {
  const doc = new DOMParser().parseFromString(html, 'text/html');
  const next = $('#app', doc);
  if (next) { morph($('#app'), next); grow(); syncBomSheet(); veCapNhat(); } else location.reload();
}

function selUrl(id) {
  const u = new URL(location.href);
  if (id) u.searchParams.set('sel', id); else u.searchParams.delete('sel');
  history.replaceState(null, '', u);
}

async function call(url, opt, el, done) {
  let r;
  const settled = () => { const k = el?.dataset.k, n = waiting.get(k); if (n > 1) waiting.set(k, n - 1); else waiting.delete(k); };
  const flashBad = () => {
    if (!el || !el.isConnected || !el.dataset.k) return;
    const vis = el.type === 'hidden' ? el.nextElementSibling : el;
    if (!vis) return;
    vis.classList.add('bad');
    clearTimeout(vis._badT);
    vis._badT = setTimeout(() => vis.classList.remove('bad'), 2500);
  };
  try { r = await fetch(url, opt); matKetNoi = false; } catch {
    matKetNoi = true;
    toast('Mất kết nối với phần mềm. Kiểm tra cửa sổ Báo giá còn mở không; thay đổi vừa rồi chưa được lưu.');
    settled();
    flashBad();
    return false;
  }
  const text = await r.text();
  settled();
  if (r.redirected && r.url.endsWith('/dang-nhap')) { location = '/dang-nhap'; return false; }
  if (!r.ok) {
    toast(text || 'Có lỗi xảy ra.');
    if (el && el.isConnected && el.dataset.k) {
      if (el.nodeName === 'SELECT') { const d = $('option[selected]', el); if (d) el.value = d.value; }
      else if (el.type === 'checkbox') el.checked = el.defaultChecked;
      else if (el.type !== 'hidden') { el.value = el.defaultValue; }
      flashBad();
    }
    return false;
  }
  const to = r.headers.get('x-goto');
  if (to) { location = to; return true; }
  const sel = r.headers.get('x-sel');
  if (sel) selUrl(sel);
  show(text);
  if (sel) ($('#sua' + sel) || $('#i' + sel))?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  if (opt) $('#saved').textContent = 'Đã lưu ' + new Date().toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' });
  if (done) toast(done, true);
  return true;
}

// Xếp hàng để các thay đổi được ghi đúng thứ tự người dùng gõ.
function run(job) {
  pending++; document.body.classList.add('busy');
  queue = queue.then(job).catch(e => { toast(String(e)); return false; }).finally(() => { if (!--pending) document.body.classList.remove('busy'); });
  return queue;
}
const send = (op, k, v, el, done) => run(() => call(location.href, { method: 'POST', body: new URLSearchParams({ op, k, v: v ?? '' }), keepalive: true }, el, done));

document.addEventListener('input', e => {
  const t = e.target;
  if (t.nodeName === 'INPUT' || t.nodeName === 'TEXTAREA' || t.nodeName === 'SELECT') dirtyControls.add(t);
  if (t.dataset.k) typing.add(t);
  if (t.nodeName === 'TEXTAREA') fit(t);
});

document.addEventListener('change', e => {
  const t = e.target;
  if (t.nodeName === 'INPUT' || t.nodeName === 'TEXTAREA' || t.nodeName === 'SELECT') dirtyControls.add(t);
  if (t.dataset.k) {
    typing.delete(t);
    const k = t.dataset.k;
    waiting.set(k, (waiting.get(k) || 0) + 1);
    send('set', k, t.type === 'checkbox' ? (t.checked ? '1' : '0') : t.value, t);
  } else if (t.dataset.actSelect && t.value) {
    const v = t.value; t.value = '';
    send('act', t.dataset.actSelect + v);
  } else if (t.dataset.restore && t.files[0]) {
    const f = t.files[0]; t.value = '';
    hoi('Thay toàn bộ dữ liệu hiện tại bằng tệp “' + f.name + '”? Dữ liệu hiện tại sẽ được cất vào thư mục sao-luu trước.', { ok: 'Thay dữ liệu' })
      .then(ok => { if (ok) run(() => call('/phuc-hoi', { method: 'POST', body: f })); });
  }
});

document.addEventListener('click', e => {
  const cpBtn = e.target.closest('button[data-cp-open]');
  if (cpBtn) {
    if (cpBtn.disabled || cpBtn.matches(':disabled') || cpBtn.closest('fieldset:disabled')) return;
    openColorDialog(cpBtn);
    return;
  }
  const b = e.target.closest('button, a, [data-sel]');
  document.querySelectorAll('details.menu[open]').forEach(d => { if (!d.contains(e.target) || (b && b.dataset.act)) d.open = false; });
  if (!b) return;
  if (b.dataset.bomTab) {
    bomTab = b.dataset.bomTab;
    syncBomSheet();
  } else if (b.dataset.act === 'add:color') {
    const u = new URL(location.href);
    u.search = '?nhom=mau-van';
    run(async () => {
      const ok = await call(u.href, {
        method: 'POST',
        body: new URLSearchParams({ op: 'act', k: 'add:color', v: '' }),
        keepalive: true,
      }, null, b.dataset.done);
      if (ok) {
        markColorCatalogStale();
        history.replaceState(null, '', u.href);
        const first = $('table.xl.edit.mau tbody tr input.sku-in');
        if (first) {
          first.focus();
          first.select();
          first.closest('tr')?.scrollIntoView({ block: 'nearest' });
        }
      }
    });
  } else if (b.dataset.act) {
    const act = () => {
      const from = b.dataset.from ? document.getElementById(b.dataset.from) : null;
      if (/^(refresh|sync-drafts:|bulk:color:|del:color:)/.test(b.dataset.act)) markColorCatalogStale();
      send('act', b.dataset.act + (from ? from.value : ''), '', null, b.dataset.done);
      if (from) from.value = '';
    };
    if (b.dataset.confirm) hoi(b.dataset.confirm).then(ok => { if (ok) act(); }); else act();
  } else if (b.dataset.sel !== undefined) {
    selUrl(b.dataset.sel); run(() => call(location.href));
  } else if (b.dataset.toggle) {
    const on = document.documentElement.classList.toggle(b.dataset.toggle);
    try { localStorage.setItem(b.dataset.toggle, on ? '1' : '0'); } catch { /* bỏ qua */ }
    toast(on ? 'Đã ẩn giá vốn và lãi' : 'Đang hiện giá vốn và lãi', true);
  } else if (b.dataset.print) {
    window.print();
  } else if (b.nodeName === 'A' && pending && !b.target) {
    // Chờ thay đổi cuối cùng được lưu rồi mới rời trang.
    e.preventDefault(); const go = b.href; queue.then(() => { location = go; });
  }
});

// Chuột phải vào hạng mục hoặc khu vực: mở menu thao tác ngay tại con trỏ. Ô đang gõ vẫn dùng menu của trình duyệt (dán, chép).
const rowMenu = e => (e.target.closest?.('tr.xl-row, tr.xl-sec, .item:not(.head), .sechead') || null)?.querySelector('details.menu');
let editing = null;
document.addEventListener('mousedown', e => { if (e.button !== 2) return; editing = document.activeElement === e.target && e.target.matches('input, textarea, select') ? e.target : null; if (!editing && rowMenu(e)) e.preventDefault(); });
document.addEventListener('contextmenu', e => {
  const m = rowMenu(e); if (!m || editing === e.target || e.target.closest('.detail, tr.xl-detail, #bom-sheet, details.menu') || m.closest('fieldset:disabled')) return;
  e.preventDefault(); document.querySelectorAll('details.menu[open]').forEach(d => { d.open = false; });
  m.classList.add('tai-cho'); m.open = true; const b = m.querySelector('div');
  b.style.left = Math.max(8, Math.min(e.clientX, innerWidth - b.offsetWidth - 8)) + 'px'; b.style.top = Math.max(8, Math.min(e.clientY, innerHeight - b.offsetHeight - 8)) + 'px';
  m.addEventListener('toggle', function done() { if (m.open) return; m.classList.remove('tai-cho'); b.removeAttribute('style'); m.removeEventListener('toggle', done); });
});
for (const t of ['scroll', 'resize']) addEventListener(t, () => document.querySelectorAll('details.tai-cho[open]').forEach(d => { d.open = false; }), { passive: true });

document.addEventListener('submit', e => {
  if (e.target.dataset.lan) {
    e.preventDefault();
    const body = new URLSearchParams(new FormData(e.target, e.submitter));
    run(() => call('/cai-dat/mang', { method: 'POST', body }, null, body.get('lan') === '1' ? 'Đã lưu. Hãy tắt và mở lại phần mềm.' : 'Đã tắt. Có hiệu lực khi mở lại phần mềm.'));
  } else if (e.target.dataset.ai) {
    e.preventDefault();
    const body = new URLSearchParams(new FormData(e.target, e.submitter));
    const act = body.get('act') || 'save';
    const go = () => run(() => call('/cai-dat/ai', { method: 'POST', body }, null, act === 'clear' ? 'Đã xoá API Key OpenSpeaker / AI33 khỏi máy này.' : 'Đã lưu cài đặt Render AI.'));
    if (act === 'clear') hoi('Xoá API Key OpenSpeaker / AI33 đã lưu trên máy này?', { ok: 'Xoá khóa' }).then(ok => { if (ok) go(); });
    else go();
  }
});

document.addEventListener('click', async e => {
  const btn = e.target.closest('button[data-ai-test]');
  if (!btn) return;
  const form = btn.closest('form[data-ai]');
  const out = $('#ai-test-msg');
  if (!form || !out) return;
  btn.disabled = true;
  out.className = 'ai-test-msg pending';
  out.textContent = 'Đang kiểm tra kết nối & số dư credits tại api.ai33.pro…';
  try {
    const body = new URLSearchParams(new FormData(form));
    const r = await fetch('/cai-dat/ai-test', { method: 'POST', body });
    const txt = await r.text();
    if (!r.ok) {
      out.className = 'ai-test-msg err';
      out.textContent = txt || 'Không kiểm tra được API Key.';
      toast(txt || 'Kiểm tra kết nối thất bại.');
    } else {
      const data = JSON.parse(txt);
      out.className = 'ai-test-msg ok';
      out.textContent = data.message || 'Kết nối thành công!';
      toast('Kết nối api.ai33.pro thành công!', true);
    }
  } catch {
    out.className = 'ai-test-msg err';
    out.textContent = 'Không kết nối được với phần mềm. Hãy thử lại.';
  } finally {
    btn.disabled = false;
  }
});

// Điều hướng bảng tính kiểu Excel: ↑/↓ và Enter di chuyển theo cột giữa các dòng; Tab đi ngang; bấm ô số chọn sẵn cả ô.
function excelMove(t, dir) {
  const td = t.closest('td'), tr = td?.closest('tr'), tbl = tr?.closest('table.xl');
  if (!tbl || tr.classList.contains('xl-detail')) return false;
  const col = td.cellIndex;
  const rows = [...tbl.querySelectorAll('tbody tr')].filter(r => r.offsetParent && !r.classList.contains('xl-detail') && !r.classList.contains('xl-sec') && !r.classList.contains('nhom') && !r.classList.contains('sua'));
  let i = rows.indexOf(tr);
  if (i < 0) return false;
  for (i += dir; i >= 0 && i < rows.length; i += dir) {
    const cell = rows[i].cells[col];
    const target = cell?.querySelector('input[data-k]:not([type=hidden]):not(:disabled), select[data-k]:not(:disabled)');
    if (target && target.offsetParent) { target.focus(); return true; }
  }
  return false;
}

document.addEventListener('keydown', e => {
  const t = e.target;
  if (e.key === 'Escape') {
    if (document.querySelector('dialog[open]')) return;
    const openMenus = [...document.querySelectorAll('details.menu[open]')];
    if (openMenus.length) { openMenus.forEach(d => { d.open = false; }); return; }
    if (t.matches?.('table.xl input, table.xl select, table.xl textarea')) { t.blur(); return; }
    if ($('#bom-sheet')) { selUrl(''); run(() => call(location.href)); return; }
    return;
  }
  if (e.isComposing || !t.dataset?.k) return;
  if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && t.nodeName === 'INPUT' && t.type !== 'color' && t.closest('table.xl')) {
    if (excelMove(t, e.key === 'ArrowDown' ? 1 : -1)) e.preventDefault();
    return;
  }
  if (e.key !== 'Enter' || t.nodeName !== 'INPUT') return;
  e.preventDefault();
  if (t.closest('table.xl') && excelMove(t, e.shiftKey ? -1 : 1)) return;
  const all = [...document.querySelectorAll('#app input[data-k], #app select[data-k], #app textarea[data-k]')].filter(x => x.offsetParent && !x.matches(':disabled'));
  const n = all[all.indexOf(t) + (e.shiftKey ? -1 : 1)];
  if (n) n.focus(); else t.blur();
});
document.addEventListener('focusin', e => { if (e.target.matches('input.num')) e.target.select(); });

// Khung nhập nhiều dòng tự cao theo nội dung.
function fit(t) { t.style.height = 'auto'; t.style.height = Math.max(22, t.scrollHeight) + 'px'; }
function grow() { document.querySelectorAll('textarea').forEach(fit); }
grow(); syncBomSheet();

// ------------------------------------------------------------- Đóng cửa sổ và cập nhật
// Cửa sổ ứng dụng gọi trước khi đóng: ghi nốt ô đang gõ. Ném lỗi nếu chưa lưu được.
window.xongViec = async () => {
  document.activeElement?.blur?.();
  while (pending) await queue;
  if (matKetNoi) throw new Error('chưa lưu được');
};

let banMoi = null, hoiLaiT;
async function capNhat(viec) {
  clearTimeout(hoiLaiT);
  try {
    const r = await fetch('/cap-nhat', viec ? { method: 'POST', body: new URLSearchParams({ viec }) } : undefined);
    if (r.ok) banMoi = await r.json();
    else if (viec) toast(await r.text());
    else return; // máy khác trong mạng không cập nhật hộ được
  } catch { return; }
  veCapNhat();
  const dang = ['checking', 'downloading', 'installing'].includes(banMoi?.phase);
  hoiLaiT = setTimeout(capNhat, dang ? 500 : banMoi?.phase === 'idle' ? 4000 : 30 * 60000);
}
function veCapNhat() {
  if (!banMoi) return;
  const { phase, release: m, percent, error, installable, page } = banMoi, slot = $('#upd-slot'), top = $('.top nav'), box = $('#cap-nhat');
  if (m && !$('#ban-moi')) {
    const a = document.createElement('a'); a.id = 'ban-moi'; a.href = '/cai-dat?muc=he-thong#cap-nhat'; a.textContent = 'Có bản mới ' + m.version;
    if (slot) slot.replaceChildren(a);
    else if (top) top.after(a);
  }
  if (!box) return;
  const line = (t, c) => { const p = document.createElement('p'); p.textContent = t; if (c) p.className = c; return p; };
  const button = (t, f, c) => { const b = document.createElement('button'); b.type = 'button'; b.textContent = t; if (c) b.className = c; b.onclick = f; return b; };
  const row = document.createElement('div'), out = []; row.className = 'actions';
  const say = { checking: 'Đang kiểm tra bản mới…', latest: 'Đang dùng bản mới nhất.', downloading: `Đang tải bộ cài: ${percent}%`, installing: 'Đã tải xong. Phần mềm sẽ đóng, cài bản mới rồi tự mở lại.', failed: error || 'Không kiểm tra được bản cập nhật.' }[phase];
  if (m && !['downloading', 'installing'].includes(phase)) {
    out.push(line(`Có bản mới ${m.version} (${(m.size / 1048576).toLocaleString('vi-VN', { maximumFractionDigits: 1 })} MB).`, 'co-ban-moi'));
    if (m.notes) out.push(line(m.notes, 'ghi-chu'));
  }
  if (say) out.push(line(say, phase === 'failed' ? 'lo' : ''));
  if (['downloading', 'installing'].includes(phase)) { const g = document.createElement('progress'); g.max = 100; g.value = phase === 'installing' ? 100 : percent; out.push(g); }
  else if (phase !== 'checking') {
    if (m && installable) row.append(button('Cập nhật ngay', async () => { if (await hoi(`Cài bản ${m.version}? Phần mềm sẽ đóng rồi tự mở lại. Dữ liệu được sao lưu trước và giữ nguyên.`, { ok: 'Cập nhật' })) capNhat('cai'); }, 'primary'));
    else if (m) { const a = document.createElement('a'); a.className = 'btn primary'; a.href = page; a.target = '_blank'; a.rel = 'noopener'; a.textContent = 'Tải bộ cài mới'; row.append(a); }
    row.append(button('Kiểm tra bản mới', () => capNhat('kiem-tra')));
    out.push(row);
  }
  box.replaceChildren(...out);
}
if ($('.top') || $('#cap-nhat') || $('#upd-slot')) capNhat();

// ------------------------------------------------------------- Bàn làm việc Vật tư & cắt ván
(function initVatTu() {
  const root = $('.vt-page');
  if (!root) return;
  const NS = 'http://www.w3.org/2000/svg';
  const $$ = (s, r = root) => [...r.querySelectorAll(s)];
  const kpisEl = $('.vt-kpis', root);
  const tabs = $$('[data-vt-tab]');
  const panels = {
    overview: $('#vt-panel-overview', root),
    cut: $('#vt-panel-cut', root),
    supplies: $('#vt-panel-supplies', root),
  };
  const boardBtns = $$('[data-vt-board]');
  const boardPanes = $$('.vt-board-pane');
  const cabBtns = $$('[data-vt-cab]');
  const modeBtns = $$('[data-vt-mode]');
  const searchEl = $('#vt-search', root);
  const dlg = $('#vt-zoom-dlg', root);

  let curBoard = 0, curCab = 'all', curMode = 'split', curSel = '', zoomState = { board: 0, sheet: 0 };

  function setTab(name, focusTab = false) {
    if (!panels[name]) return;
    tabs.forEach(t => {
      const on = t.dataset.vtTab === name;
      t.setAttribute('aria-selected', on ? 'true' : 'false');
      t.tabIndex = on ? 0 : -1;
      if (on && focusTab) t.focus();
      if (on) t.scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
    });
    Object.entries(panels).forEach(([k, el]) => { if (el) el.hidden = k !== name; });
    kpisEl?.classList.toggle('vt-compact-kpi', name === 'cut');
  }

  function setBoard(idx) {
    if (idx < 0 || idx >= boardPanes.length) return;
    curBoard = idx;
    boardBtns.forEach((b, i) => {
      const on = i === idx;
      b.setAttribute('aria-selected', on ? 'true' : 'false');
      if (on) b.scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
    });
    boardPanes.forEach((p, i) => { p.hidden = i !== idx; });
    applyFilters();
    const firstRow = $('tr.vt-cut-row:not([hidden])', boardPanes[curBoard]);
    selectPiece(firstRow ? firstRow.dataset.code : '', false);
  }

  function applyFilters() {
    const pane = boardPanes[curBoard];
    if (!pane) return;
    const q = (searchEl?.value || '').trim().toLowerCase();
    const matchedCodes = new Set();
    $$('tr.vt-cut-row', pane).forEach(tr => {
      const okCab = curCab === 'all' || tr.dataset.unit === curCab;
      const okQ = !q || (tr.dataset.search || '').includes(q);
      const show = okCab && okQ;
      tr.hidden = !show;
      if (show) matchedCodes.add(tr.dataset.code);
    });
    const filtering = curCab !== 'all' || !!q;
    $$('g.pc-g', pane).forEach(g => {
      g.classList.toggle('dim', filtering && !matchedCodes.has(g.dataset.code));
    });
  }

  function setMode(mode) {
    curMode = mode;
    modeBtns.forEach(b => b.classList.toggle('active', b.dataset.vtMode === mode));
    $$('.vt-split', root).forEach(s => {
      s.classList.toggle('mode-cad', mode === 'cad');
      s.classList.toggle('mode-tbl', mode === 'tbl');
    });
  }

  function rowData(pane, code) {
    const tr = pane && code ? $(`tr.vt-cut-row[data-code="${CSS.escape(code)}"]`, pane) : null;
    if (!tr) return null;
    return {
      code: tr.dataset.code || '',
      name: tr.dataset.name || '',
      item: tr.dataset.item || '',
      fin: tr.dataset.fin || '',
      cut: tr.dataset.cut || '',
      qty: tr.dataset.qty || '',
      edge: tr.dataset.edge || '—',
      band: tr.dataset.band || '0000',
      cnc: tr.dataset.cnc || 'Cắt thẳng',
      tr,
    };
  }

  function scrollInside(box, el) {
    if (!box || !el) return;
    const br = box.getBoundingClientRect(), er = el.getBoundingClientRect();
    const visBottom = Math.min(br.bottom, window.innerHeight - 40);
    if (er.top < br.top + 36 || er.bottom > visBottom - 16) {
      box.scrollTop += (er.top - br.top) - Math.max(44, (visBottom - br.top) * 0.25);
    }
  }

  function selectPiece(code, scrollTarget) {
    const pane = boardPanes[curBoard];
    if (!pane) return;
    curSel = code || '';
    $$('tr.vt-cut-row.sel, g.pc-g.sel', pane).forEach(el => el.classList.remove('sel'));
    const info = rowData(pane, curSel);
    const bar = $('.vt-sel-bar', pane);
    if (!info) {
      if (bar) $('.vt-sel-txt', bar).textContent = 'Rê chuột hoặc bấm vào chi tiết trên sơ đồ hoặc bảng cắt để đối chiếu trực tiếp.';
      return;
    }
    info.tr.classList.add('sel');
    const pieces = $$(`g.pc-g[data-code="${CSS.escape(curSel)}"]`, pane);
    pieces.forEach(g => g.classList.add('sel'));
    if (scrollTarget === 'row') scrollInside($('.vt-cut-card .xl-wrap', pane), info.tr);
    if (scrollTarget === 'sheet' && pieces[0]) scrollInside($('.vt-cad-grid', pane), pieces[0].closest('figure.vt-sheet'));

    if (bar) {
      const sheetFig = pieces[0]?.closest('figure.vt-sheet');
      const sIdx = sheetFig ? Number(sheetFig.dataset.sheetIdx) : 0;
      const txt = $('.vt-sel-txt', bar);
      txt.replaceChildren();
      const mk = (t, cls, text) => { const n = document.createElement(t); if (cls) n.className = cls; n.textContent = text; return n; };
      txt.append(
        mk('span', '', 'Đang chọn: '),
        mk('span', 'vt-code-tag', info.code),
        mk('b', '', info.name),
        mk('span', '', ` · Cắt ${info.cut} mm · Dán cạnh: ${info.edge}`),
        sheetFig ? mk('span', 'pill pill-oak', `Sơ đồ ${sIdx + 1}`) : mk('span', '', '')
      );
      const zBtn = $('.vt-zoom-btn', bar);
      if (zBtn) zBtn.dataset.zoomSheet = String(sIdx);
    }
  }

  function hoverPiece(pane, code, on) {
    if (!pane || !code) return;
    const esc = CSS.escape(code);
    $$(`tr.vt-cut-row[data-code="${esc}"], g.pc-g[data-code="${esc}"]`, pane).forEach(el => el.classList.toggle('hov', on));
  }

  // --- Hộp thoại Phóng to sơ đồ xưởng (native <dialog> + thước mm + minh hoạ 4 cạnh) ---
  function renderMiniEdge(info) {
    const svg = $('#vt-mini-edge', root);
    if (!svg) return;
    svg.replaceChildren();
    const el = (t, a) => { const n = document.createElementNS(NS, t); Object.entries(a).forEach(([k, v]) => n.setAttribute(k, v)); return n; };
    svg.append(el('rect', { x: 26, y: 14, width: 168, height: 64, rx: 3, fill: '#fff', stroke: '#b8afa3', 'stroke-width': 1.5 }));
    const m = info ? info.band : '0000';
    if (m[0] === '1') svg.append(el('line', { x1: 26, y1: 14, x2: 194, y2: 14, stroke: '#d4551d', 'stroke-width': 4.5 }));
    if (m[1] === '1') svg.append(el('line', { x1: 194, y1: 14, x2: 194, y2: 78, stroke: '#d4551d', 'stroke-width': 4.5 }));
    if (m[2] === '1') svg.append(el('line', { x1: 26, y1: 78, x2: 194, y2: 78, stroke: '#d4551d', 'stroke-width': 4.5 }));
    if (m[3] === '1') svg.append(el('line', { x1: 26, y1: 14, x2: 26, y2: 78, stroke: '#d4551d', 'stroke-width': 4.5 }));
    const txt = el('text', { x: 110, y: 49, 'text-anchor': 'middle', 'font-size': 12.5, 'font-weight': 700, fill: '#1c1917' });
    txt.textContent = info ? `${info.cut} mm` : '—';
    svg.append(txt);
  }

  function updateInspector(pane, code) {
    const info = rowData(pane, code);
    const set = (id, v) => { const n = $(id, root); if (n) n.textContent = v; };
    if (!info) {
      set('#vt-in-code', '—'); set('#vt-in-name', 'Bấm một chi tiết trên sơ đồ');
      set('#vt-in-item', '—'); set('#vt-in-fin', '—'); set('#vt-in-cut', '—');
      set('#vt-in-qty', '—'); set('#vt-in-edge', '—'); set('#vt-in-cnc', '—');
      renderMiniEdge(null); return;
    }
    set('#vt-in-code', info.code);
    set('#vt-in-name', info.name);
    set('#vt-in-item', info.item);
    set('#vt-in-fin', `${info.fin} mm`);
    set('#vt-in-cut', `${info.cut} mm`);
    set('#vt-in-qty', `${info.qty} tấm`);
    set('#vt-in-edge', info.edge);
    set('#vt-in-cnc', info.cnc);
    renderMiniEdge(info);
    const host = $('#vt-zoom-svg', root);
    if (host) {
      $$('g.pc-g.sel', host).forEach(g => g.classList.remove('sel'));
      $$(`g.pc-g[data-code="${CSS.escape(code)}"]`, host).forEach(g => g.classList.add('sel'));
    }
  }

  function buildRulerSvg(srcSvg, sl, sw) {
    const padL = 138, padT = 76;
    const outer = document.createElementNS(NS, 'svg');
    outer.setAttribute('class', 'cad-svg');
    outer.setAttribute('viewBox', `0 0 ${sl + padL + 42} ${sw + padT + 30}`);
    const mk = (t, a, text) => { const n = document.createElementNS(NS, t); Object.entries(a).forEach(([k, v]) => n.setAttribute(k, v)); if (text !== undefined) n.textContent = text; return n; };
    const stepX = sl > 1800 ? 600 : 400;
    const ticksX = [];
    for (let x = 0; x < sl - stepX * 0.45; x += stepX) ticksX.push(x);
    ticksX.push(sl);
    ticksX.forEach(x => {
      outer.append(mk('line', { class: 'ruler-line', x1: padL + x, y1: padT - 18, x2: padL + x, y2: padT - 4 }));
      outer.append(mk('text', { class: 'ruler-txt', x: padL + x, y: padT - 26, 'text-anchor': x === 0 ? 'start' : x === sl ? 'end' : 'middle' }, String(x)));
    });
    const stepY = sw > 900 ? 600 : 400;
    const ticksY = [];
    for (let y = 0; y < sw - stepY * 0.45; y += stepY) ticksY.push(y);
    ticksY.push(sw);
    ticksY.forEach(y => {
      outer.append(mk('line', { class: 'ruler-line', x1: padL - 18, y1: padT + y, x2: padL - 4, y2: padT + y }));
      outer.append(mk('text', { class: 'ruler-txt', x: padL - 24, y: padT + y + 12, 'text-anchor': 'end' }, String(y)));
    });
    const inner = document.createElementNS(NS, 'g');
    inner.setAttribute('transform', `translate(${padL} ${padT})`);
    [...srcSvg.children].forEach(c => inner.append(c.cloneNode(true)));
    outer.append(inner);
    return outer;
  }

  function renderZoom() {
    if (!dlg) return;
    const pane = boardPanes[zoomState.board];
    if (!pane) return;
    const figs = $$('figure.vt-sheet', pane);
    if (!figs.length) return;
    zoomState.sheet = Math.max(0, Math.min(zoomState.sheet, figs.length - 1));
    const fig = figs[zoomState.sheet];
    const sl = Number(pane.dataset.sl) || 2440;
    const sw = Number(pane.dataset.sw) || 1220;
    const qty = Number(fig.dataset.sheetQty) || 1;
    const pct = fig.dataset.sheetPct || '0';

    $('#vt-zoom-title', dlg).textContent = `Sơ đồ ${zoomState.sheet + 1} · ${pane.dataset.boardTitle || ''}`;
    const qEl = $('#vt-zoom-qty', dlg);
    qEl.textContent = qty > 1 ? `× ${qty} tấm` : '1 tấm';
    $('#vt-zoom-dims', dlg).textContent = `${sl} × ${sw} mm · Dùng ${pct}%`;
    $('#vt-zoom-count', dlg).textContent = `${figs.length} mẫu cắt`;

    const host = $('#vt-zoom-svg', dlg);
    const srcSvg = $('svg.cad-svg', fig);
    host.replaceChildren(buildRulerSvg(srcSvg, sl, sw));
    $$('g.pc-g', host).forEach(g => {
      g.classList.remove('dim', 'hov');
      g.onclick = () => updateInspector(pane, g.dataset.code);
      g.onkeydown = e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); updateInspector(pane, g.dataset.code); } };
    });

    const thumbs = $('#vt-zoom-thumbs', dlg);
    thumbs.replaceChildren(...figs.map((f, i) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'vt-thumb' + (i === zoomState.sheet ? ' active' : '');
      const left = document.createElement('div');
      const title = document.createElement('b');
      const qn = Number(f.dataset.sheetQty) || 1;
      title.textContent = `Sơ đồ ${i + 1}` + (qn > 1 ? ` (× ${qn} tấm)` : '');
      const sub = document.createElement('small');
      sub.textContent = `${f.dataset.sheetPieces || 0} chi tiết`;
      left.append(title, sub);
      const pill = document.createElement('span');
      pill.className = 'pill pill-ok';
      pill.textContent = `${f.dataset.sheetPct || 0}%`;
      b.append(left, pill);
      b.onclick = () => { zoomState.sheet = i; renderZoom(); };
      return b;
    }));

    $('#vt-zoom-prev', dlg).disabled = zoomState.sheet <= 0;
    $('#vt-zoom-next', dlg).disabled = zoomState.sheet >= figs.length - 1;

    const firstCode = curSel && $(`g.pc-g[data-code="${CSS.escape(curSel)}"]`, host)
      ? curSel
      : $('g.pc-g', host)?.dataset.code || '';
    updateInspector(pane, firstCode);
  }

  function openZoom(bIdx, sIdx) {
    if (!dlg) return;
    zoomState = { board: bIdx, sheet: sIdx };
    renderZoom();
    if (!dlg.open) dlg.showModal();
  }

  // Fallback light-dismiss cho trình duyệt chưa hỗ trợ `closedby="any"` (Modern Web Guidance)
  if (dlg && !('closedBy' in HTMLDialogElement.prototype)) {
    const outside = (e) => {
      const r = dlg.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    let downOut = false;
    dlg.addEventListener('pointerdown', e => { downOut = outside(e); });
    dlg.addEventListener('pointerup', e => { if (downOut && outside(e)) dlg.close(); });
  }

  // Gắn sự kiện tab + điều hướng phím mũi tên chuẩn ARIA tablist
  tabs.forEach((t, i) => {
    t.addEventListener('click', () => setTab(t.dataset.vtTab));
    t.addEventListener('keydown', e => {
      if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key)) return;
      e.preventDefault();
      const next = e.key === 'Home' ? 0 : e.key === 'End' ? tabs.length - 1 : (i + (e.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length;
      setTab(tabs[next].dataset.vtTab, true);
    });
  });

  // Bấm dòng ván trên Tab 1 → mở thẳng sơ đồ cắt loại ván đó
  $$('[data-open-board]').forEach(el => {
    const go = () => { setTab('cut'); setBoard(Number(el.dataset.openBoard)); };
    el.addEventListener('click', e => { if (e.target.closest('button') && el.tagName === 'TR') return; go(); });
    if (el.tagName === 'TR') el.addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); go(); } });
  });
  $$('[data-go-tab]').forEach(b => b.addEventListener('click', () => setTab(b.dataset.goTab)));

  boardBtns.forEach(b => b.addEventListener('click', () => setBoard(Number(b.dataset.vtBoard))));
  cabBtns.forEach(b => b.addEventListener('click', () => {
    cabBtns.forEach(x => x.classList.remove('active'));
    b.classList.add('active');
    curCab = b.dataset.vtCab || 'all';
    applyFilters();
  }));
  modeBtns.forEach(b => b.addEventListener('click', () => setMode(b.dataset.vtMode)));
  searchEl?.addEventListener('input', applyFilters);

  // Đồng bộ hai chiều CAD SVG ↔ Bảng cắt Excel
  boardPanes.forEach(pane => {
    pane.addEventListener('pointerover', e => {
      const t = e.target.closest('tr.vt-cut-row, g.pc-g');
      if (t) hoverPiece(pane, t.dataset.code, true);
    });
    pane.addEventListener('pointerout', e => {
      const t = e.target.closest('tr.vt-cut-row, g.pc-g');
      if (t) hoverPiece(pane, t.dataset.code, false);
    });
    pane.addEventListener('click', e => {
      const z = e.target.closest('[data-zoom-board]');
      if (z) { openZoom(Number(z.dataset.zoomBoard), Number(z.dataset.zoomSheet || 0)); return; }
      const g = e.target.closest('g.pc-g');
      if (g) { selectPiece(g.dataset.code, 'row'); return; }
      const tr = e.target.closest('tr.vt-cut-row');
      if (tr) selectPiece(tr.dataset.code, 'sheet');
    });
    pane.addEventListener('keydown', e => {
      if (e.key !== 'Enter' && e.key !== ' ') return;
      const g = e.target.closest('g.pc-g');
      if (g) { e.preventDefault(); selectPiece(g.dataset.code, 'row'); return; }
      const tr = e.target.closest('tr.vt-cut-row');
      if (tr) { e.preventDefault(); selectPiece(tr.dataset.code, 'sheet'); }
    });
  });

  if (dlg) {
    $('[data-zoom-close]', dlg)?.addEventListener('click', () => dlg.close());
    $('#vt-zoom-prev', dlg)?.addEventListener('click', () => { zoomState.sheet--; renderZoom(); });
    $('#vt-zoom-next', dlg)?.addEventListener('click', () => { zoomState.sheet++; renderZoom(); });
    $$('[data-zoom-tog]', dlg).forEach(b => b.addEventListener('click', () => {
      b.classList.toggle('on');
      const host = $('#vt-zoom-svg', dlg);
      host.classList.toggle('hide-' + b.dataset.zoomTog, !b.classList.contains('on'));
    }));
    dlg.addEventListener('keydown', e => {
      if (e.key === 'ArrowLeft' && zoomState.sheet > 0) { e.preventDefault(); zoomState.sheet--; renderZoom(); }
      if (e.key === 'ArrowRight') {
        const total = $$('figure.vt-sheet', boardPanes[zoomState.board]).length;
        if (zoomState.sheet < total - 1) { e.preventDefault(); zoomState.sheet++; renderZoom(); }
      }
    });
  }

  // Tab 3: Lọc nhóm & lưu ô tích "Đã đặt" trên localStorage
  const supBtns = $$('[data-sup-cat]');
  supBtns.forEach(b => b.addEventListener('click', () => {
    supBtns.forEach(x => x.classList.remove('active'));
    b.classList.add('active');
    const cat = b.dataset.supCat;
    $$('tr[data-sup-row]', root).forEach(tr => { tr.hidden = cat !== 'all' && tr.dataset.supRow !== cat; });
  }));

  const storeKey = 'cg-vt-buy-' + (root.dataset.vtKey || '0');
  let bought = {};
  try { bought = JSON.parse(localStorage.getItem(storeKey) || '{}') || {}; } catch { bought = {}; }
  $$('input[data-buy-key]', root).forEach(cb => {
    const k = cb.dataset.buyKey;
    if (bought[k]) cb.checked = true;
    cb.closest('tr')?.classList.toggle('vt-bought', cb.checked);
    cb.addEventListener('change', () => {
      cb.closest('tr')?.classList.toggle('vt-bought', cb.checked);
      if (cb.checked) bought[k] = 1; else delete bought[k];
      try { localStorage.setItem(storeKey, JSON.stringify(bought)); } catch { /* bỏ qua */ }
    });
  });

  if (boardPanes.length) selectPiece($('tr.vt-cut-row', boardPanes[0])?.dataset.code || '', false);
})();

// ------------------------------------------------------------- Hộp thoại chọn mã màu hãng dùng chung (Báo giá BOM)
let openColorDialog = () => {};
let markColorCatalogStale = () => {};
(function initColorDialog() {
  const BATCH = 60;
  const RECENT_KEY = 'tk-recent-colors';
  const NON_ASCII = /[^\x00-\x7f]/;
  const HEX_RE = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i;
  const TEX_RE = /^[0-9a-f]{16}$/;
  const BUILTIN_ID_RE = /^(ac-|gml-|mp-|bt-)/;
  const SURF_BADGE = { melamine: 'MEL', laminate: 'LAM', acrylic: 'ACR', veneer: 'VEN', khac: 'KHÁC' };
  const PAT_CHIPS = [
    ['all', 'Tất cả'],
    ['go', 'Vân gỗ'],
    ['tr', 'Đơn sắc'],
    ['da', 'Vân đá'],
    ['vai', 'Vân vải'],
    ['kl', 'Kim loại'],
    ['khac', 'Trang trí'],
  ];

  const fmtNum = n => String(Math.trunc(Number(n) || 0)).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  const foldVi = s => {
    const str = String(s || '');
    if (!str) return '';
    return NON_ASCII.test(str)
      ? str.normalize('NFD').replace(/[\u0300-\u036f\u1ab0-\u1aff\u1dc0-\u1dff]/g, '').replace(/[đĐ]/g, 'd').toLowerCase()
      : str.toLowerCase();
  };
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

  function readRecent() {
    try {
      const arr = JSON.parse(localStorage.getItem(RECENT_KEY) || '[]');
      return Array.isArray(arr) ? arr.filter(x => typeof x === 'string' && x) : [];
    } catch { return []; }
  }
  function pushRecent(id) {
    const cid = resolveId(id);
    if (!cid) return;
    try {
      const seen = new Set([cid]);
      const rest = [];
      for (const x of readRecent()) {
        const r = resolveId(x);
        if (r && !seen.has(r)) { seen.add(r); rest.push(r); }
      }
      const next = [cid, ...rest].slice(0, 6);
      localStorage.setItem(RECENT_KEY, JSON.stringify(next));
    } catch { /* bỏ qua */ }
  }

  let cpCache = null, cpStale = true, cpInflight = null;
  let dlg = null, titleEl = null, countEl = null, searchEl = null, clearBtn = null;
  let brandRow = null, surfRow = null, patRow = null, bodyEl = null, gridEl = null, recentEl = null;
  let activeKey = '', currentId = '', state = { q: '', brand: '', surf: '', pat: 'all', priced: false };
  let filtered = [], rendered = 0, io = null, moreEl = null, moreBtn = null, sentinelEl = null, ioRaf = 0, ioTimer = null, sentinelVisible = false, ioPauseUntil = 0;

  markColorCatalogStale = () => { cpStale = true; };
  window.addEventListener('focus', () => { if (cpCache) cpStale = true; });
  document.addEventListener('visibilitychange', () => { if (!document.hidden && cpCache) cpStale = true; });
  window.addEventListener('pageshow', e => { if (e.persisted) cpStale = true; });

  function buildColorIndex(data) {
    const brands = Array.isArray(data.brands) ? data.brands : ['An Cường', 'Minh Long', 'Mộc Phát', 'Ba Thanh', 'Xưởng'];
    const surfaces = Array.isArray(data.surfaces) ? data.surfaces : [['melamine', 'Melamine'], ['laminate', 'Laminate'], ['acrylic', 'Acrylic'], ['veneer', 'Veneer'], ['khac', 'Khác']];
    const aliases = data.aliases || {};
    const fCache = new Map();
    const fc = s => {
      if (!s) return '';
      let v = fCache.get(s);
      if (v === undefined) { v = foldVi(s); fCache.set(s, v); }
      return v;
    };
    const bFold = brands.map(fc);
    const sFold = surfaces.map(([c, l]) => `${fc(c)} ${fc(l)}`);
    const byId = new Map();
    const items = [];
    let hasWorkshop = false, hasPriced = false;
    for (const t of data.colors || []) {
      const id = String(t[0] || '');
      if (!id) continue;
      const sku = String(t[1] || '');
      const name = String(t[2] || '');
      const bi = Number(t[3]) || 0;
      const si = Number(t[4]) || 0;
      const brand = brands[bi] || 'Xưởng';
      const surfPair = surfaces[si] || ['khac', 'Khác'];
      const surfCode = surfPair[0] || 'khac';
      const surfLabel = surfPair[1] || 'Khác';
      const pat = String(t[5] || '');
      const hex = HEX_RE.test(t[6]) ? t[6] : '#e6dfd4';
      const finish = String(t[7] || '');
      const tex = TEX_RE.test(t[8]) ? t[8] : '';
      const price = Number(t[12]) || 0;
      const edgePrice = Number(t[13]) || 0;
      const group = String(t[15] || '');
      const subline = String(t[16] || '');
      const workshop = bi >= 4 || !(BUILTIN_ID_RE.test(id) || id === 'ml-202sh');
      const hasPrice = price > 0 || edgePrice > 0;
      if (workshop) hasWorkshop = true;
      if (hasPrice) hasPriced = true;
      const label = sku ? `${sku} · ${name}` : name;
      const hay = `${bFold[bi] || ''} ${fc(sku)} ${fc(name)} ${id.toLowerCase()} ${sFold[si] || ''} ${fc(subline)} ${fc(pat)} ${patKeywords(pat)}${workshop ? ' xuong' : ''}`.replace(/\s+/g, ' ').trim();
      const item = { id, sku, name, label, brandIdx: bi, brand, surfCode, surfLabel, pat, hex, finish, tex, price, edgePrice, group, subline, workshop, hasPrice, hay };
      items.push(item);
      byId.set(id, item);
    }
    return { rev: data.rev || 0, brands, surfaces, aliases, items, byId, hasWorkshop, hasPriced };
  }

  async function loadColors() {
    if (cpCache && !cpStale) return cpCache;
    if (cpInflight) return cpInflight;
    cpInflight = (async () => {
      const r = await fetch('/api/colors', { cache: 'no-cache' });
      if (r.redirected && r.url.endsWith('/dang-nhap')) { location = '/dang-nhap'; return null; }
      if (!r.ok) throw new Error(await r.text() || 'Không tải được bảng màu.');
      const data = await r.json();
      cpStale = false;
      if (!cpCache || cpCache.rev !== data.rev) cpCache = buildColorIndex(data);
      return cpCache;
    })().finally(() => { cpInflight = null; });
    return cpInflight;
  }

  function resolveId(raw) {
    if (!raw || !cpCache) return raw || '';
    if (cpCache.byId.has(raw)) return raw;
    const al = Object.hasOwn(cpCache.aliases, raw) ? cpCache.aliases[raw] : '';
    return (al && cpCache.byId.has(al)) ? al : raw;
  }

  function matchesPat(pat, want) {
    if (want === 'all') return true;
    if (want === 'go') return pat === 'go' || pat === 'goth';
    if (want === 'tr') return !pat;
    if (want === 'da') return pat === 'da' || pat === 'tra';
    if (want === 'vai') return pat === 'vai';
    if (want === 'kl') return pat === 'kl';
    return pat !== '' && !['go', 'goth', 'da', 'tra', 'vai', 'kl'].includes(pat);
  }

  function mk(tag, cls, text) {
    const el = document.createElement(tag);
    if (cls) el.className = cls;
    if (text !== undefined) el.textContent = text;
    return el;
  }

  function makeCard(it, compact = false) {
    const active = it.id === currentId;
    const btn = mk('button', (compact ? 'cp-rec-item' : 'cp-item') + (active ? ' on' : ''));
    btn.type = 'button';
    btn.setAttribute('aria-pressed', String(active));
    btn.title = `${it.brand} ${it.label}${it.price > 0 ? ` · ${fmtNum(it.price)} đ` : ''}`;
    btn.addEventListener('click', () => chooseColor(it.id));

    const sw = mk('span', 'cp-chip');
    sw.style.backgroundColor = it.hex;
    if (it.tex) {
      const im = document.createElement('img');
      im.src = `/static/tex/${it.tex}.webp`;
      im.loading = 'lazy';
      im.decoding = 'async';
      im.width = 36;
      im.height = 36;
      im.alt = '';
      sw.append(im);
    } else if (!it.pat) {
      if (it.finish === 'gloss' || it.surfCode === 'acrylic') sw.classList.add('sheen-gloss');
      else if (it.finish === 'supermatte') sw.classList.add('sheen-supermatte');
      else if (it.finish === 'metallic') sw.classList.add('sheen-metal');
      else if (it.finish === 'pearl') sw.classList.add('sheen-pearl');
    }

    const meta = mk('span', 'cp-item-meta');
    const top = mk('span', 'cp-item-top');
    top.append(mk('b', '', it.label));
    if (!compact) {
      const badge = mk('span', `sbadge surf-${it.surfCode}`, SURF_BADGE[it.surfCode] || 'KHÁC');
      badge.title = it.surfLabel;
      top.append(badge);
    }
    meta.append(top);
    const subParts = [it.brand];
    if (!compact && it.subline && it.subline.toLowerCase() !== it.surfLabel.toLowerCase()) subParts.push(it.subline);
    if (it.price > 0) subParts.push(`${fmtNum(it.price)} đ`);
    meta.append(mk('small', '', subParts.join(' · ')));

    btn.append(sw, meta);
    return btn;
  }

  function cancelPendingIO() {
    if (ioRaf) { cancelAnimationFrame(ioRaf); ioRaf = 0; }
    if (ioTimer) { clearTimeout(ioTimer); ioTimer = null; }
  }

  function disconnectIO() {
    cancelPendingIO();
    sentinelVisible = false;
    if (io) { io.disconnect(); io = null; }
  }

  function scheduleIO() {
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
        if (!sentinelEl?.isConnected || !bodyEl?.isConnected) { sentinelVisible = false; return; }
        const rr = bodyEl.getBoundingClientRect();
        const sr = sentinelEl.getBoundingClientRect();
        if (rr.height <= 0 || sr.top > rr.bottom + 12) { sentinelVisible = false; return; }
        renderNextBatch();
      }, delay);
    };
    ioRaf = requestAnimationFrame(tick);
  }

  function renderNextBatch() {
    if (!gridEl) return;
    const end = Math.min(filtered.length, rendered + BATCH);
    const frag = document.createDocumentFragment();
    for (let i = rendered; i < end; i++) frag.append(makeCard(filtered[i], false));
    rendered = end;
    if (moreEl && moreEl.parentNode === gridEl) gridEl.insertBefore(frag, moreEl);
    else gridEl.append(frag);

    const rem = filtered.length - rendered;
    if (rem > 0) {
      const btnLabel = `Xem thêm (còn ${fmtNum(rem)} mã)`;
      if (!moreEl || moreEl.parentNode !== gridEl) {
        moreEl = mk('div', 'cp-more');
        moreBtn = mk('button', 'cp-more-btn', btnLabel);
        moreBtn.type = 'button';
        const pauseIO = (reschedule = false) => {
          cancelPendingIO();
          ioPauseUntil = performance.now() + 300;
          if (reschedule && sentinelVisible) scheduleIO();
        };
        moreBtn.addEventListener('pointerenter', () => pauseIO(true));
        moreBtn.addEventListener('pointerdown', () => pauseIO());
        moreBtn.addEventListener('focus', () => pauseIO());
        moreBtn.addEventListener('click', () => {
          pauseIO();
          sentinelVisible = false;
          renderNextBatch();
        });
        moreEl.append(moreBtn);
        sentinelEl = mk('div', 'cp-sentinel');
        sentinelEl.setAttribute('aria-hidden', 'true');
        gridEl.append(moreEl, sentinelEl);
        if (typeof IntersectionObserver !== 'undefined') {
          io = new IntersectionObserver(entries => {
            const last = entries[entries.length - 1];
            sentinelVisible = !!last && last.isIntersecting;
            if (!sentinelVisible) { cancelPendingIO(); return; }
            scheduleIO();
          }, { root: bodyEl, rootMargin: '0px' });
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
  }

  function renderPills() {
    if (!cpCache) return;
    const mkPill = (label, active, onclick, pressed = false) => {
      const b = mk('button', 'cp-pill' + (active ? ' on' : ''), label);
      b.type = 'button';
      b.setAttribute('aria-pressed', String(active));
      if (pressed) b.classList.add('cp-pill-tog');
      b.addEventListener('click', onclick);
      return b;
    };

    const brandBtns = [
      mkPill('Tất cả', !state.brand, () => { state.brand = ''; renderPills(); renderList(); }),
      ...['An Cường', 'Minh Long', 'Mộc Phát', 'Ba Thanh'].map(name =>
        mkPill(name, state.brand === name, () => { state.brand = state.brand === name ? '' : name; renderPills(); renderList(); })
      ),
    ];
    if (cpCache.hasWorkshop) {
      brandBtns.push(mkPill('Xưởng', state.brand === '__xuong__', () => { state.brand = state.brand === '__xuong__' ? '' : '__xuong__'; renderPills(); renderList(); }));
    }
    if (cpCache.hasPriced) {
      brandBtns.push(mkPill('Có giá riêng', state.priced, () => { state.priced = !state.priced; renderPills(); renderList(); }, true));
    }
    brandRow.replaceChildren(...brandBtns);

    surfRow.replaceChildren(
      mkPill('Tất cả', !state.surf, () => { state.surf = ''; renderPills(); renderList(); }),
      ...cpCache.surfaces.map(([code, label]) =>
        mkPill(label, state.surf === code, () => { state.surf = state.surf === code ? '' : code; renderPills(); renderList(); })
      )
    );

    patRow.replaceChildren(
      ...PAT_CHIPS.map(([code, label]) =>
        mkPill(label, state.pat === code, () => { state.pat = (state.pat === code && code !== 'all') ? 'all' : code; renderPills(); renderList(); })
      )
    );
  }

  function renderList() {
    if (!cpCache) return;
    disconnectIO();
    const subset = cpCache.items.filter(it => {
      if (state.brand === '__xuong__') { if (!it.workshop) return false; }
      else if (state.brand && it.brand !== state.brand) return false;
      if (state.surf && it.surfCode !== state.surf) return false;
      if (!matchesPat(it.pat, state.pat)) return false;
      if (state.priced && !it.hasPrice) return false;
      return true;
    });

    const qNorm = foldVi(state.q.trim()).replace(/\s+/g, ' ');
    if (!qNorm) {
      filtered = subset;
    } else {
      const tokens = qNorm.split(' ');
      let hits = subset.filter(it => it.hay.includes(qNorm));
      if (!hits.length && tokens.length > 1) {
        hits = subset.filter(it => matchesMultiTokens(it.hay, tokens));
      }
      filtered = hits;
    }

    countEl.textContent = `${fmtNum(filtered.length)} mã`;
    clearBtn.classList.toggle('on', !currentId);
    clearBtn.setAttribute('aria-pressed', String(!currentId));

    const unfiltered = !qNorm && !state.brand && !state.surf && state.pat === 'all' && !state.priced;
    const recentItems = [];
    if (unfiltered) {
      const seen = new Set();
      for (const id of readRecent()) {
        const cid = resolveId(id);
        if (!cid || seen.has(cid)) continue;
        const it = cpCache.byId.get(cid);
        if (it) { seen.add(cid); recentItems.push(it); }
      }
    }
    if (recentItems.length) {
      recentEl.hidden = false;
      const strip = mk('div', 'cp-recent-row');
      recentItems.forEach(it => strip.append(makeCard(it, true)));
      recentEl.replaceChildren(mk('span', 'cp-recent-lbl', 'Gần đây'), strip);
    } else {
      recentEl.hidden = true;
      recentEl.replaceChildren();
    }

    rendered = 0;
    moreEl = null;
    moreBtn = null;
    sentinelEl = null;
    ioPauseUntil = 0;
    gridEl.replaceChildren();
    bodyEl.scrollTop = 0;
    if (!filtered.length) {
      gridEl.append(mk('div', 'cp-empty', 'Không tìm thấy mã màu khớp.'));
      return;
    }
    renderNextBatch();
  }

  async function chooseColor(chosenId) {
    const k = activeKey;
    dlg?.close();
    const input = document.getElementById(k);
    if (!input || !input.dataset.k) return;
    if (input.value === chosenId) return;
    waiting.set(k, (waiting.get(k) || 0) + 1);
    const ok = await send('set', k, chosenId, input);
    if (ok && chosenId) pushRecent(chosenId);
  }

  function ensureDialog() {
    if (dlg) return dlg;
    dlg = mk('dialog', 'cp-dlg');
    dlg.id = 'cp-dlg';
    dlg.setAttribute('closedby', 'any');
    dlg.setAttribute('aria-labelledby', 'cp-dlg-title');

    const hd = mk('header', 'cp-hd');
    const titleWrap = mk('div', 'cp-hd-l');
    titleEl = mk('h2', '', 'Chọn mã màu ván');
    titleEl.id = 'cp-dlg-title';
    countEl = mk('span', 'cp-cnt', '');
    titleWrap.append(titleEl, countEl);
    const closeBtn = mk('button', 'icon-btn sm cp-x', '×');
    closeBtn.type = 'button';
    closeBtn.setAttribute('aria-label', 'Đóng');
    closeBtn.addEventListener('click', () => dlg.close());
    hd.append(titleWrap, closeBtn);

    const ctrl = mk('div', 'cp-controls');
    const topRow = mk('div', 'cp-search-row');
    searchEl = document.createElement('input');
    searchEl.type = 'search';
    searchEl.className = 'cp-find';
    searchEl.placeholder = 'Tìm mã màu, tên, hãng (vd: 388, PARC 01, sồi, trắng)…';
    searchEl.setAttribute('aria-label', 'Tìm mã màu');
    searchEl.autocomplete = 'off';
    searchEl.addEventListener('input', e => { state.q = e.target.value; renderList(); });

    clearBtn = mk('button', 'cp-clear', 'Theo ván mặc định');
    clearBtn.type = 'button';
    clearBtn.addEventListener('click', () => chooseColor(''));
    topRow.append(searchEl, clearBtn);

    brandRow = mk('div', 'cp-pills');
    brandRow.setAttribute('role', 'group');
    brandRow.setAttribute('aria-label', 'Hãng ván');
    surfRow = mk('div', 'cp-pills');
    surfRow.setAttribute('role', 'group');
    surfRow.setAttribute('aria-label', 'Bề mặt');
    patRow = mk('div', 'cp-pills');
    patRow.setAttribute('role', 'group');
    patRow.setAttribute('aria-label', 'Kiểu vân');
    ctrl.append(topRow, brandRow, surfRow, patRow);

    bodyEl = mk('div', 'cp-body');
    recentEl = mk('div', 'cp-recent');
    recentEl.hidden = true;
    gridEl = mk('div', 'cp-grid');
    bodyEl.append(recentEl, gridEl);

    dlg.append(hd, ctrl, bodyEl);
    // Đóng riêng hộp thoại màu bằng Esc mà không đóng #bom-sheet phía dưới.
    dlg.addEventListener('keydown', e => {
      e.stopPropagation();
      if (e.key === 'Escape') { e.preventDefault(); dlg.close(); }
    });
    // Fallback light-dismiss cho trình duyệt chưa hỗ trợ `closedby="any"` (Modern Web Guidance)
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      dlg.addEventListener('click', e => {
        if (e.target !== dlg) return;
        const r = dlg.getBoundingClientRect();
        if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) dlg.close();
      });
    }
    dlg.addEventListener('close', () => {
      disconnectIO();
      if (activeKey) {
        const btn = document.querySelector(`button[data-cp-open="${CSS.escape(activeKey)}"]`);
        btn?.focus({ preventScroll: true });
      }
    });
    document.body.append(dlg);
    return dlg;
  }

  openColorDialog = async btn => {
    const k = btn.dataset.cpOpen;
    if (!k) return;
    ensureDialog();
    activeKey = k;
    const input = document.getElementById(k);
    const rawCur = input ? input.value : '';
    titleEl.textContent = btn.dataset.cpLabel || 'Chọn mã màu ván';
    state = { q: '', brand: '', surf: '', pat: 'all', priced: false };
    searchEl.value = '';
    currentId = resolveId(rawCur);

    if (cpCache) {
      renderPills();
      renderList();
    } else {
      countEl.textContent = '';
      recentEl.hidden = true;
      gridEl.replaceChildren(mk('div', 'cp-empty', 'Đang tải bảng màu…'));
    }
    if (!dlg.open) dlg.showModal();
    searchEl.focus({ preventScroll: true });

    if (!cpCache || cpStale) {
      try {
        const loaded = await loadColors();
        if (loaded && dlg.open && activeKey === k) {
          currentId = resolveId(rawCur);
          renderPills();
          renderList();
        }
      } catch (err) {
        toast(err?.message || 'Không tải được bảng màu.');
        if (!cpCache && dlg.open) gridEl.replaceChildren(mk('div', 'cp-empty', 'Không tải được bảng màu.'));
      }
    }
  };
})();



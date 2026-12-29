// Lớp mỏng nối giao diện với phần lõi Rust: gửi ô vừa sửa, nhận trang đã tính
// lại và vá phần thay đổi. Không có phép tính nghiệp vụ nào ở đây.
'use strict';
const $ = (s, r = document) => r.querySelector(s);
let queue = Promise.resolve(), pending = 0, toastTimer, matKetNoi = false;
// Ô đang gõ dở và ô đã sửa nhưng chưa lưu xong: không để kết quả cũ ghi đè.
const typing = new WeakSet(), waiting = new Map();
const keep = el => (el === document.activeElement && typing.has(el)) || waiting.has(el.dataset.k);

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
  const keepOpen = a.nodeName === 'DETAILS';
  for (const { name } of [...a.attributes]) if (!b.hasAttribute(name) && !(keepOpen && name === 'open')) a.removeAttribute(name);
  for (const { name, value } of [...b.attributes]) if (a.getAttribute(name) !== value) a.setAttribute(name, value);
  if (a.nodeName === 'INPUT') {
    if (keep(a)) return;
    if (a.type === 'checkbox') a.checked = b.checked; else a.value = b.value;
    return;
  }
  if (a.nodeName === 'TEXTAREA') { const v = keep(a) ? a.value : b.value; a.defaultValue = b.defaultValue; a.value = v; return; }
  const val = b.nodeName === 'SELECT' ? b.value : null;
  const byId = new Map([...a.children].filter(c => c.id).map(c => [c.id, c]));
  let cur = a.firstChild;
  for (const nb of [...b.childNodes]) {
    const match = nb.id && byId.get(nb.id);
    if (match) {
      if (match !== cur) a.insertBefore(match, cur); else cur = cur.nextSibling;
      morph(match, nb);
    } else if (cur && !(cur.id && $('#' + CSS.escape(cur.id), b)) && cur.nodeName === nb.nodeName && !nb.id && !cur.id) {
      const next = cur.nextSibling; morph(cur, nb); cur = next;
    } else a.insertBefore(nb, cur);
  }
  while (cur) { const n = cur.nextSibling; cur.remove(); cur = n; }
  if (val !== null && a.value !== val && !keep(a)) a.value = val;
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
  try { r = await fetch(url, opt); matKetNoi = false; } catch { matKetNoi = true; toast('Mất kết nối với phần mềm. Kiểm tra cửa sổ Báo giá còn mở không; thay đổi vừa rồi chưa được lưu.'); settled(); return; }
  const text = await r.text();
  settled();
  if (r.redirected && r.url.endsWith('/dang-nhap')) { location = '/dang-nhap'; return; }
  if (!r.ok) {
    toast(text || 'Có lỗi xảy ra.');
    if (el && el.isConnected && el.dataset.k) {
      if (el.nodeName === 'SELECT') { const d = $('option[selected]', el); if (d) el.value = d.value; }
      else if (el.type === 'checkbox') el.checked = el.defaultChecked;
      else { el.value = el.defaultValue; }
      el.classList.add('bad'); setTimeout(() => el.classList.remove('bad'), 2500);
    }
    return;
  }
  const to = r.headers.get('x-goto');
  if (to) { location = to; return; }
  const sel = r.headers.get('x-sel');
  if (sel) selUrl(sel);
  show(text);
  if (sel) ($('#sua' + sel) || $('#i' + sel))?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  if (opt) $('#saved').textContent = 'Đã lưu ' + new Date().toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' });
  if (done) toast(done, true);
}

// Xếp hàng để các thay đổi được ghi đúng thứ tự người dùng gõ.
function run(job) {
  pending++; document.body.classList.add('busy');
  queue = queue.then(job).catch(e => toast(String(e))).finally(() => { if (!--pending) document.body.classList.remove('busy'); });
  return queue;
}
const send = (op, k, v, el, done) => run(() => call(location.href, { method: 'POST', body: new URLSearchParams({ op, k, v: v ?? '' }), keepalive: true }, el, done));

document.addEventListener('input', e => { if (e.target.dataset.k) typing.add(e.target); if (e.target.nodeName === 'TEXTAREA') fit(e.target); });

document.addEventListener('change', e => {
  const t = e.target;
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
  const b = e.target.closest('button, a, [data-sel]');
  document.querySelectorAll('details.menu[open]').forEach(d => { if (!d.contains(e.target) || (b && b.dataset.act)) d.open = false; });
  if (!b) return;
  if (b.dataset.bomTab) {
    bomTab = b.dataset.bomTab;
    syncBomSheet();
  } else if (b.dataset.act) {
    const act = () => {
      const from = b.dataset.from ? document.getElementById(b.dataset.from) : null;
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


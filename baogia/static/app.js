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

function show(html) {
  const doc = new DOMParser().parseFromString(html, 'text/html');
  const next = $('#app', doc);
  if (next) { morph($('#app'), next); grow(); veCapNhat(); } else location.reload();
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
  const b = e.target.closest('button, a');
  document.querySelectorAll('details.menu[open]').forEach(d => { if (!d.contains(e.target) || (b && b.dataset.act)) d.open = false; });
  if (!b) return;
  if (b.dataset.act) {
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
  const m = rowMenu(e); if (!m || editing === e.target || e.target.closest('.detail, tr.xl-detail, details.menu') || m.closest('fieldset:disabled')) return;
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
    document.querySelectorAll('details.menu[open]').forEach(d => { d.open = false; });
    if (t.matches?.('table.xl input, table.xl select, table.xl textarea')) t.blur();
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
grow();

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
    const a = document.createElement('a'); a.id = 'ban-moi'; a.href = '/cai-dat#cap-nhat'; a.textContent = 'Có bản mới ' + m.version;
    if (slot) slot.replaceChildren(a);
    else if (top) top.after(a);
  }
  if (!box) return;
  const line = (t, c) => { const p = document.createElement('p'); p.textContent = t; if (c) p.className = c; return p; };
  const button = (t, f, c) => { const b = document.createElement('button'); b.type = 'button'; b.textContent = t; if (c) b.className = c; b.onclick = f; return b; };
  const row = document.createElement('div'), out = []; row.className = 'actions';
  const say = { checking: 'Đang hỏi bản mới…', latest: 'Đây là bản mới nhất.', downloading: `Đang tải bộ cài: ${percent}%`, installing: 'Đã tải xong. Phần mềm sẽ đóng, cài bản mới rồi tự mở lại.', failed: 'Chưa xong: ' + error }[phase];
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
if ($('.top')) capNhat();

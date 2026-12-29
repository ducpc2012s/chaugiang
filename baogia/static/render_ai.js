// Hộp thoại Render AI (Nano Banana · Gemini API) tích hợp Đạo diễn góc máy tự động.
// Dùng phần tử <dialog> chuẩn theo Modern Web Guidance, tuân thủ CSP tuyệt đối.

import { pickDefaultRoom, suggestShots, applyShotTweaks } from './camera_director.js';

const LIGHTS = [
  ['daylight', 'Ban ngày'],
  ['warm_evening', 'Đèn ấm tối'],
  ['studio', 'Studio sạch'],
  ['golden_hour', 'Nắng chiều'],
];

const STYLES = [
  ['photoreal', 'Ảnh thực tế'],
  ['strict', 'Sát 100% 3D'],
  ['magazine', 'Tạp chí'],
];

const ASPECTS = [
  ['auto', 'Theo 3D'],
  ['16:9', '16:9'],
  ['4:3', '4:3'],
  ['1:1', '1:1'],
  ['3:4', '3:4'],
];

const SIZES = ['1K', '2K', '4K'];

const QUICK_PROMPTS = [
  'Thêm rèm voan trắng mềm mại ở cửa sổ',
  'Thêm chậu cây xanh nhỏ trang trí góc phòng',
  'Bật sáng rõ đèn LED hắt gầm tủ và hốc trang trí',
  'Ánh nắng tự nhiên chiếu nhẹ qua sàn gỗ, tạo chiều sâu',
];

const SHOT_DIMS = {
  auto: [1280, 800],
  '16:9': [1280, 720],
  '4:3': [1200, 900],
  '1:1': [1024, 1024],
  '3:4': [900, 1200],
};

function labelOf(list, id) {
  return list.find(x => x[0] === id)?.[1] || id;
}

export function createRenderAI({
  h, icon, api, toast, getDesignId, getDesign, getSel, isWalkMode,
  captureShot, applyCamera3D, flushDesign, getAiMeta, fileName,
}) {
  let dlg = null;
  let meta = null;
  let items = [];
  let sceneSummary = '';
  let snapUrl = '';
  let active = null; // RenderItem đang xem
  let refineItem = null; // nếu khác null: chỉnh sửa tiếp từ ảnh render này
  let stageMode = 'source'; // 'source' | 'compare' | 'result'
  let dockTab = 'shots'; // 'shots' | 'gallery'
  let splitPct = 50;
  let busy = false;
  let errMsg = '';
  let abortCtrl = null;
  let timerId = 0;
  let startedAt = 0;

  // Trạng thái Đạo diễn góc máy tự động
  let selectedRoomId = 'all'; // number | 'all'
  let shots = [];
  let selectedShotId = 'hero-corner';
  let shotThumbs = new Map(); // shot.id -> dataURL (256×160)
  let showTweaks = false;
  let tweaks = { lensMm: null, heightMm: null, yawDeg: 0, shift: null, virtualBack: null };
  let liveTimer = 0;

  // Cấu hình người dùng chọn trong phiên làm việc
  const cfg = {
    model: 'gemini-nano-banana-3',
    size: '2K',
    aspect: 'auto',
    lighting: 'daylight',
    style: 'photoreal',
    prompt: '',
  };

  function recallPrefs() {
    try {
      const raw = localStorage.getItem('tk-rai-prefs');
      if (!raw) return;
      const p = JSON.parse(raw);
      if (p.size && SIZES.includes(p.size)) cfg.size = p.size;
      if (p.aspect && ASPECTS.some(a => a[0] === p.aspect)) cfg.aspect = p.aspect;
      if (p.lighting && LIGHTS.some(l => l[0] === p.lighting)) cfg.lighting = p.lighting;
      if (p.style && STYLES.some(s => s[0] === p.style)) cfg.style = p.style;
    } catch { /* bỏ qua */ }
  }
  function savePrefs() {
    try {
      localStorage.setItem('tk-rai-prefs', JSON.stringify({
        size: cfg.size, aspect: cfg.aspect, lighting: cfg.lighting, style: cfg.style,
      }));
    } catch { /* bỏ qua */ }
  }
  recallPrefs();

  function shotDims() {
    return SHOT_DIMS[cfg.aspect] || SHOT_DIMS.auto;
  }

  function aspectNum() {
    const [w, hPx] = shotDims();
    return w / hPx;
  }

  function baseShot() {
    return shots.find(s => s.id === selectedShotId) || shots[0] || { id: 'current', name: 'Góc 3D hiện tại', mode: 'current', lensMm: 32, heightMm: 1250, shift: 0 };
  }

  function effectiveShot() {
    const s = baseShot();
    if (s.mode === 'current') return s;
    return applyShotTweaks(s, {
      lensMm: tweaks.lensMm ?? s.lensMm,
      heightMm: tweaks.heightMm ?? s.heightMm,
      yawDeg: tweaks.yawDeg || 0,
      shift: tweaks.shift ?? s.shift ?? 0,
      virtualBack: tweaks.virtualBack ?? s.virtualBack,
    });
  }

  function resetTweaks() {
    tweaks = { lensMm: null, heightMm: null, yawDeg: 0, shift: null, virtualBack: null };
  }

  function takeSnapshot(previewOnly = false) {
    const [w, hPx] = shotDims();
    const scale = previewOnly ? 0.65 : 1;
    const eff = effectiveShot();
    const url = captureShot(eff, Math.round(w * scale), Math.round(hPx * scale));
    if (url) snapUrl = url;
    return url;
  }

  function rebuildShots(preferId = null) {
    const d = getDesign();
    shots = suggestShots(d, selectedRoomId, aspectNum());
    shotThumbs.clear();
    const fallbackId = isWalkMode?.() ? 'current' : (shots.find(s => s.id === 'hero-corner')?.id || shots[1]?.id || 'current');
    if (preferId && shots.some(s => s.id === preferId)) selectedShotId = preferId;
    else if (!shots.some(s => s.id === selectedShotId)) selectedShotId = fallbackId;
    resetTweaks();
    // Chụp ngay ảnh thu nhỏ cho tất cả góc gợi ý (240×150px, siêu nhanh trên GPU cục bộ).
    for (const s of shots) {
      try {
        const u = captureShot(s, 240, 150);
        if (u) shotThumbs.set(s.id, u);
      } catch { /* bỏ qua góc lỗi */ }
    }
    takeSnapshot(false);
  }

  function scheduleLivePreview() {
    if (liveTimer) cancelAnimationFrame(liveTimer);
    liveTimer = requestAnimationFrame(() => {
      liveTimer = 0;
      const url = takeSnapshot(true);
      if (!url || !dlg) return;
      const img = dlg.querySelector('.rai-img-before, .rai-single .rai-img');
      if (img && !refineItem) img.src = url;
    });
  }

  function currentModelInfo() {
    const list = meta?.models || getAiMeta()?.models || [];
    return list.find(m => m.id === cfg.model) || list[0] || { id: cfg.model, label: cfg.model, note: '', supports_4k: true };
  }

  function stopTimer() {
    if (timerId) { clearInterval(timerId); timerId = 0; }
  }

  function updateElapsed() {
    const el = dlg?.querySelector('.rai-elapsed');
    if (!el || !busy) return;
    const s = Math.max(0, Math.floor((Date.now() - startedAt) / 1000));
    el.textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
  }

  function ensureDialog() {
    if (dlg) return dlg;
    dlg = h('dialog.rai-dlg', { closedby: 'any', 'aria-labelledby': 'rai-title' });
    // Fallback cho trình duyệt chưa hỗ trợ thuộc tính closedby="any" (Safari).
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      const outside = e => {
        const r = dlg.getBoundingClientRect();
        return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
      };
      let pressedOutside = false;
      dlg.addEventListener('pointerdown', e => { pressedOutside = outside(e); });
      dlg.addEventListener('pointerup', e => { if (pressedOutside && outside(e) && !busy) dlg.close(); });
    }
    dlg.addEventListener('cancel', e => {
      if (busy) {
        e.preventDefault();
        toast('Đang render ảnh, bấm “Huỷ chờ” nếu bạn muốn dừng.');
      }
    });
    dlg.addEventListener('close', () => {
      dlg.returnValue = '';
      stopTimer();
    });
    document.body.append(dlg);
    return dlg;
  }

  async function refreshState() {
    const id = getDesignId();
    const qs = typeof selectedRoomId === 'number' ? `?room=${selectedRoomId}` : '';
    const res = await (await api(`/thiet-ke/${id}/render${qs}`)).json();
    meta = res;
    items = res.items || [];
    sceneSummary = res.sceneSummary || '';
    const models = meta.models || [];
    if (!models.some(m => m.id === cfg.model)) cfg.model = meta.model || 'gemini-nano-banana-3';
    if (!currentModelInfo().supports_4k && cfg.size === '4K') cfg.size = '2K';
    if (active && !items.some(it => it.id === active.id)) active = items[0] || null;
    if (refineItem && !items.some(it => it.id === refineItem.id)) refineItem = null;
  }

  async function open() {
    const d = ensureDialog();
    errMsg = '';
    refineItem = null;
    showTweaks = false;
    dockTab = 'shots';
    stageMode = 'source';

    const des = getDesign();
    const defRoom = pickDefaultRoom(des, getSel?.());
    selectedRoomId = defRoom ? defRoom.id : 'all';
    rebuildShots(isWalkMode?.() ? 'current' : 'hero-corner');

    const initMeta = getAiMeta();
    if (!meta && initMeta) {
      meta = { ...initMeta };
      if (initMeta.model) cfg.model = initMeta.model;
    }
    render();
    if (!d.open) d.showModal();
    try {
      await flushDesign();
      await refreshState();
      render();
    } catch (e) {
      errMsg = e.message || 'Không tải được trạng thái Render AI.';
      render();
    }
  }

  function cameraPromptNote(eff) {
    if (!eff || eff.mode === 'current') return '';
    const bits = [];
    if (eff.promptHint) bits.push(eff.promptHint);
    if (eff.mode === 'interior') {
      bits.push(`Optical spec: ${eff.lensMm}mm full-frame lens, camera height ${(eff.heightMm / 1000).toFixed(2)}m, level 2-point architectural perspective (strict vertical edges).`);
    }
    return bits.join(' ');
  }

  async function runRender() {
    if (busy) return;
    if (!meta?.configured) {
      errMsg = 'Chưa cấu hình Gemini API Key. Hãy mở Cài đặt → Render AI để dán khóa trước.';
      render();
      return;
    }
    const eff = effectiveShot();
    if (!refineItem) {
      // Luôn chụp lại bản nét đầy đủ trước khi gửi lên Nano Banana.
      takeSnapshot(false);
      if (!snapUrl) {
        errMsg = 'Chưa chụp được góc nhìn 3D. Hãy bật khung nhìn 3D rồi thử lại.';
        render();
        return;
      }
    }
    busy = true;
    errMsg = '';
    startedAt = Date.now();
    abortCtrl = new AbortController();
    render();
    stopTimer();
    timerId = setInterval(updateElapsed, 500);

    try {
      await flushDesign();
      const id = getDesignId();
      const payload = {
        image: refineItem ? '' : snapUrl,
        source_render_id: refineItem ? refineItem.id : '',
        room_id: typeof selectedRoomId === 'number' ? selectedRoomId : null,
        camera_note: refineItem ? '' : cameraPromptNote(eff),
        model: cfg.model,
        size: cfg.size,
        aspect: cfg.aspect,
        lighting: cfg.lighting,
        style: cfg.style,
        prompt: cfg.prompt,
      };
      const r = await api(`/thiet-ke/${id}/render`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(payload),
        signal: abortCtrl.signal,
      });
      const data = await r.json();
      if (data.item) {
        items = [data.item, ...items.filter(x => x.id !== data.item.id)];
        active = data.item;
        stageMode = refineItem ? 'result' : 'compare';
        dockTab = 'gallery';
        splitPct = 52;
        refineItem = null;
        toast('Render phối cảnh AI thành công!', true);
      }
    } catch (e) {
      if (e?.name === 'AbortError') {
        errMsg = 'Đã huỷ chờ phản hồi từ Gemini API.';
      } else {
        errMsg = e?.message || 'Không tạo được ảnh render. Hãy thử lại.';
      }
    } finally {
      busy = false;
      abortCtrl = null;
      stopTimer();
      render();
    }
  }

  function cancelRun() {
    if (abortCtrl) abortCtrl.abort();
  }

  async function deleteItem(it) {
    if (busy) return;
    const ok = await window.hoi?.('Xoá ảnh render này khỏi thư viện của bản vẽ?', { ok: 'Xoá ảnh' }) ?? confirm('Xoá ảnh render này?');
    if (!ok) return;
    try {
      await api(`/thiet-ke/${getDesignId()}/render/${encodeURIComponent(it.id)}/xoa`, { method: 'POST' });
      items = items.filter(x => x.id !== it.id);
      if (active?.id === it.id) active = items[0] || null;
      if (refineItem?.id === it.id) refineItem = null;
      if (!active) { stageMode = 'source'; dockTab = 'shots'; }
      toast('Đã xoá ảnh render.', true);
      render();
    } catch (e) {
      toast(e.message || 'Không xoá được ảnh.');
    }
  }

  function downloadActive() {
    if (!active) return;
    const ext = active.mime === 'image/jpeg' ? 'jpg' : active.mime === 'image/webp' ? 'webp' : 'png';
    const a = h('a', { href: active.url, download: `${fileName()}-render-${active.id}.${ext}` });
    a.click();
  }

  function selectRoom(nextId) {
    selectedRoomId = nextId === 'all' ? 'all' : Number(nextId);
    refineItem = null;
    stageMode = 'source';
    dockTab = 'shots';
    rebuildShots('hero-corner');
    render();
    refreshState().then(() => render()).catch(() => { /* giữ tóm tắt cũ */ });
  }

  function selectShot(sid) {
    selectedShotId = sid;
    refineItem = null;
    resetTweaks();
    takeSnapshot(false);
    stageMode = 'source';
    render();
  }

  function buildTweakBar(eff) {
    if (!showTweaks || eff.mode === 'current') return null;
    const isInterior = eff.mode === 'interior';
    const base = baseShot();
    const slider = (lbl, valTxt, attrs) => h('label.rai-tw', {},
      h('span', {}, lbl, h('b', {}, valTxt)),
      h('input', { type: 'range', ...attrs })
    );
    return h('div.rai-tweaks', {},
      slider('Ống kính', `${eff.lensMm}mm`, {
        min: 18, max: 52, step: 1, value: String(eff.lensMm),
        oninput: e => {
          tweaks.lensMm = Number(e.target.value);
          e.target.previousSibling.lastChild.textContent = `${tweaks.lensMm}mm`;
          scheduleLivePreview();
        },
        onchange: () => { takeSnapshot(false); render(); },
      }),
      isInterior && slider('Độ cao máy', `${(eff.heightMm / 1000).toFixed(2)}m`, {
        min: 900, max: 1800, step: 20, value: String(eff.heightMm),
        oninput: e => {
          tweaks.heightMm = Number(e.target.value);
          e.target.previousSibling.lastChild.textContent = `${(tweaks.heightMm / 1000).toFixed(2)}m`;
          scheduleLivePreview();
        },
        onchange: () => { takeSnapshot(false); render(); },
      }),
      slider('Lia trái/phải', `${tweaks.yawDeg > 0 ? '+' : ''}${tweaks.yawDeg}°`, {
        min: -25, max: 25, step: 1, value: String(tweaks.yawDeg),
        oninput: e => {
          tweaks.yawDeg = Number(e.target.value);
          e.target.previousSibling.lastChild.textContent = `${tweaks.yawDeg > 0 ? '+' : ''}${tweaks.yawDeg}°`;
          scheduleLivePreview();
        },
        onchange: () => { takeSnapshot(false); render(); },
      }),
      isInterior && slider('Khung lên/xuống', `${Math.round((eff.shift || 0) * -100)}%`, {
        min: -15, max: 15, step: 1, value: String(Math.round((eff.shift || 0) * -100)),
        title: 'Dịch khung kiểu ống kính Tilt-Shift (giữ tường đứng thẳng tắp)',
        oninput: e => {
          const pct = Number(e.target.value);
          tweaks.shift = -pct / 100;
          e.target.previousSibling.lastChild.textContent = `${pct > 0 ? '+' : ''}${pct}%`;
          scheduleLivePreview();
        },
        onchange: () => { takeSnapshot(false); render(); },
      }),
      h('div.rai-tw-acts', {},
        isInterior && h('label.rai-tw-chk', {},
          h('input', {
            type: 'checkbox', checked: !!eff.virtualBack,
            onchange: e => { tweaks.virtualBack = e.target.checked; takeSnapshot(false); render(); },
          }),
          h('span', {}, 'Xuyên tường sau lưng')
        ),
        h('button', {
          type: 'button', title: 'Trở về thông số gợi ý chuẩn của góc máy này',
          onclick: () => { resetTweaks(); takeSnapshot(false); render(); },
        }, 'Mặc định'),
        base.pos && h('button', {
          type: 'button', title: 'Đưa góc máy này ra khung nhìn 3D chính',
          onclick: () => { applyCamera3D?.(effectiveShot()); toast('Đã áp dụng góc máy này ra khung 3D.', true); },
        }, 'Đưa ra 3D')
      )
    );
  }

  function buildStage() {
    const d = getDesign();
    const rooms = d?.rooms || [];
    const hasResult = !!active;
    const effMode = hasResult ? stageMode : 'source';
    const eff = effectiveShot();
    const srcImg = refineItem ? refineItem.url : snapUrl;
    const srcLabel = refineItem
      ? `Ảnh nguồn (${refineItem.created_label})`
      : eff.mode === 'current'
        ? 'Góc 3D hiện tại'
        : `${eff.name} · ${eff.lensMm}mm${eff.mode === 'interior' ? ' · 2 điểm tụ' : ''}`;

    const roomSel = rooms.length > 0 && h('select.rai-room-sel', {
      'aria-label': 'Chọn phòng để tự động gợi ý góc máy',
      disabled: busy,
      onchange: e => selectRoom(e.target.value),
    },
      rooms.map(r => h('option', { value: String(r.id), selected: selectedRoomId === r.id }, `Phòng: ${r.name || 'Không tên'}`)),
      h('option', { value: 'all', selected: selectedRoomId === 'all' }, 'Toàn bộ căn hộ')
    );

    const modeSeg = hasResult && h('div.tk-seg.rai-mode', { role: 'group', 'aria-label': 'Chế độ xem ảnh' },
      [['source', '3D gốc'], ['compare', 'So sánh'], ['result', 'Render AI']].map(([k, t]) =>
        h('button' + (effMode === k ? '.on' : ''), {
          type: 'button', 'aria-pressed': String(effMode === k),
          onclick: () => { stageMode = k; render(); },
        }, t)));

    const topTools = h('div.rai-stage-bar', {},
      h('div.rai-stage-left', {}, roomSel, modeSeg),
      h('div.rai-stage-acts', {},
        eff.mode !== 'current' && !refineItem && h('button' + (showTweaks ? '.on' : ''), {
          type: 'button', disabled: busy, 'aria-pressed': String(showTweaks),
          title: 'Tinh chỉnh tiêu cự ống kính, độ cao máy và dịch khung Tilt-Shift',
          onclick: () => { showTweaks = !showTweaks; render(); },
        }, icon('gear'), h('span', {}, 'Tinh chỉnh góc')),
        h('button', {
          type: 'button', disabled: busy, title: 'Chụp lại tất cả góc gợi ý theo bố cục 3D mới nhất',
          onclick: () => { refineItem = null; rebuildShots(selectedShotId); stageMode = 'source'; dockTab = 'shots'; render(); toast('Đã cập nhật các góc chụp 3D.', true); },
        }, icon('cam'), h('span', {}, 'Chụp lại')),
        hasResult && h('button' + (refineItem?.id === active.id ? '.on' : ''), {
          type: 'button', disabled: busy,
          title: 'Dùng ảnh Render AI này làm đầu vào để yêu cầu chỉnh sửa tiếp',
          onclick: () => {
            refineItem = refineItem?.id === active.id ? null : active;
            render();
            if (refineItem) dlg?.querySelector('.rai-prompt')?.focus();
          },
        }, icon('sparkle'), h('span', {}, refineItem?.id === active.id ? 'Đang chỉnh tiếp' : 'Chỉnh tiếp')),
        hasResult && h('button.primary', { type: 'button', onclick: downloadActive }, icon('save'), h('span', {}, 'Tải ảnh'))
      )
    );

    let canvas;
    if (effMode === 'compare' && hasResult && srcImg) {
      const cmp = h('div.rai-compare', {});
      cmp.style.setProperty('--split', `${splitPct}%`);
      const range = h('input.rai-slider', {
        type: 'range', min: 0, max: 100, value: String(splitPct),
        'aria-label': 'Kéo để so sánh giữa 3D gốc và ảnh Render AI',
        oninput: e => {
          splitPct = Number(e.target.value);
          cmp.style.setProperty('--split', `${splitPct}%`);
        },
      });
      cmp.append(
        h('img.rai-img.rai-img-after', { src: active.url, alt: 'Ảnh Render AI' }),
        h('div.rai-before-clip', {}, h('img.rai-img.rai-img-before', { src: srcImg, alt: 'Góc nhìn 3D gốc' })),
        h('div.rai-divider', { 'aria-hidden': 'true' }, h('span.rai-handle', {}, '↔')),
        h('span.rai-tag.left', {}, srcLabel),
        h('span.rai-tag.right', {}, 'Render AI'),
        range
      );
      canvas = cmp;
    } else if (effMode === 'result' && hasResult) {
      canvas = h('div.rai-single', {},
        h('img.rai-img', { src: active.url, alt: 'Ảnh Render AI' }),
        h('span.rai-tag.right', {}, `${active.model} · ${active.size} · ${active.created_label}`)
      );
    } else if (srcImg) {
      canvas = h('div.rai-single', {},
        h('img.rai-img', { src: srcImg, alt: 'Ảnh chụp góc nhìn 3D' }),
        h('span.rai-tag.left', {}, srcLabel)
      );
    } else {
      canvas = h('div.rai-empty', {}, 'Chưa có ảnh chụp góc nhìn 3D.');
    }

    const viewBox = h('div.rai-view', {},
      canvas,
      busy && h('div.rai-busy', { role: 'status', 'aria-live': 'polite' },
        h('div.rai-spinner', { 'aria-hidden': 'true' }),
        h('b', {}, refineItem ? 'Nano Banana đang chỉnh sửa ảnh…' : 'Nano Banana đang render phối cảnh…'),
        h('small', {}, 'Thời gian chạy: ', h('span.rai-elapsed', {}, '0:00'), ' · Thường mất 10–35 giây'),
        h('button', { type: 'button', onclick: cancelRun }, 'Huỷ chờ')
      )
    );

    const tweakBar = !refineItem && buildTweakBar(eff);
    const noteLine = !tweakBar && active?.note && effMode !== 'source' && h('p.rai-note', {}, active.note);

    // Dải chân 2 tab: Góc máy tự động (điện ảnh) ↔ Ảnh đã render
    const stripTabs = h('div.rai-strip-head', {},
      h('div.tk-seg.rai-dock-tabs', { role: 'tablist', 'aria-label': 'Chọn góc máy hoặc xem lịch sử ảnh' },
        h('button' + (dockTab === 'shots' ? '.on' : ''), {
          type: 'button', role: 'tab', 'aria-selected': String(dockTab === 'shots'),
          onclick: () => { dockTab = 'shots'; render(); },
        }, `Góc máy tự động (${shots.length})`),
        h('button' + (dockTab === 'gallery' ? '.on' : ''), {
          type: 'button', role: 'tab', 'aria-selected': String(dockTab === 'gallery'),
          onclick: () => { dockTab = 'gallery'; render(); },
        }, `Ảnh đã render (${items.length})`)
      ),
      h('small.mute', {}, dockTab === 'shots'
        ? 'Tự động căn thẳng tường 2 điểm tụ · Bấm để đổi góc ngay'
        : 'Bấm ảnh để so sánh, chỉnh tiếp hoặc tải về')
    );

    const stripBody = dockTab === 'shots'
      ? h('div.rai-thumbs.rai-shot-thumbs', {}, shots.map(s => {
        const isOn = !refineItem && selectedShotId === s.id;
        const thumb = shotThumbs.get(s.id);
        return h('div.rai-thumb-wrap.rai-shot-card' + (isOn ? '.on' : ''), {},
          h('button.rai-thumb', {
            type: 'button', disabled: busy,
            title: `${s.name} (${s.badge})${s.virtualBack ? ' · Tự ẩn tường sau lưng' : ''}`,
            onclick: () => selectShot(s.id),
          },
            thumb ? h('img', { src: thumb, alt: s.name }) : h('div.rai-shot-ph', {}, icon('cam')),
            h('strong', {}, s.name),
            h('span', {}, s.badge)
          )
        );
      }))
      : items.length
        ? h('div.rai-thumbs', {}, items.map(it =>
          h('div.rai-thumb-wrap' + (active?.id === it.id ? '.on' : ''), {},
            h('button.rai-thumb', {
              type: 'button',
              title: `${it.model} · ${it.size} · ${labelOf(LIGHTS, it.lighting)}${it.prompt ? ' — ' + it.prompt : ''}`,
              onclick: () => {
                active = it;
                if (stageMode === 'source') stageMode = 'compare';
                render();
              },
            },
              h('img', { src: it.url, alt: `Ảnh render ${it.created_label}`, loading: 'lazy' }),
              h('span', {}, `${it.size} · ${it.created_label}`)
            ),
            h('button.rai-thumb-del', {
              type: 'button', title: 'Xoá ảnh này', 'aria-label': `Xoá ảnh render ${it.created_label}`,
              onclick: e => { e.stopPropagation(); deleteItem(it); },
            }, '×')
          )))
        : h('p.mute.rai-strip-empty', {}, 'Chưa có ảnh render nào cho bản vẽ này. Chọn 1 góc máy ở tab “Góc máy tự động” rồi bấm “Tạo ảnh Render AI”.');

    const strip = h('div.rai-strip', {}, stripTabs, stripBody);

    return h('section.rai-stage', {}, topTools, viewBox, tweakBar || noteLine, strip);
  }

  function buildSide() {
    const models = meta?.models || getAiMeta()?.models || [];
    const curModel = currentModelInfo();
    const configured = !!meta?.configured;

    const missingKeyCard = !configured && h('div.rai-setup', {},
      h('b', {}, 'Chưa cấu hình Gemini API Key'),
      h('p', {}, 'Dán API Key từ Google AI Studio trong phần Cài đặt để bật tính năng Render phối cảnh Nano Banana.'),
      h('a.btn.primary', {
        href: '/cai-dat?muc=ai',
        onclick: async e => {
          e.preventDefault();
          try { await flushDesign(); } catch { /* vẫn chuyển trang nếu đã lưu */ }
          dlg?.close();
          location.href = '/cai-dat?muc=ai';
        },
      }, 'Mở Cài đặt → Render AI')
    );

    const refineBanner = refineItem && h('div.rai-refine-pill', {},
      h('span', {}, `Đang chỉnh tiếp ảnh render (${refineItem.created_label})`),
      h('button', { type: 'button', onclick: () => { refineItem = null; render(); } }, 'Về 3D gốc')
    );

    const modelBlock = h('div.rai-field', {},
      h('label', { htmlFor: 'rai-model' }, 'Model Nano Banana'),
      h('select', {
        id: 'rai-model', disabled: busy,
        onchange: e => {
          cfg.model = e.target.value;
          if (!currentModelInfo().supports_4k && cfg.size === '4K') cfg.size = '2K';
          savePrefs();
          render();
        },
      }, models.map(m => h('option', { value: m.id, selected: m.id === cfg.model }, m.label))),
      curModel.note && h('small.mute', {}, curModel.note)
    );

    const sizeBlock = h('div.rai-field', {},
      h('span.rai-lbl', {}, 'Độ phân giải ảnh'),
      h('div.tk-seg.rai-seg', { role: 'group', 'aria-label': 'Độ phân giải' }, SIZES.map(sz => {
        const disabled = busy || (sz === '4K' && !curModel.supports_4k);
        return h('button' + (cfg.size === sz ? '.on' : ''), {
          type: 'button', disabled,
          title: sz === '4K' && !curModel.supports_4k ? 'Model Lite chỉ hỗ trợ tối đa 2K' : `Xuất ảnh ${sz}`,
          'aria-pressed': String(cfg.size === sz),
          onclick: () => { cfg.size = sz; savePrefs(); render(); },
        }, sz);
      }))
    );

    const aspectBlock = h('div.rai-field', {},
      h('span.rai-lbl', {}, 'Tỷ lệ khung hình'),
      h('div.tk-seg.rai-seg', { role: 'group', 'aria-label': 'Tỷ lệ khung hình' }, ASPECTS.map(([k, t]) =>
        h('button' + (cfg.aspect === k ? '.on' : ''), {
          type: 'button', disabled: busy, 'aria-pressed': String(cfg.aspect === k),
          onclick: () => {
            cfg.aspect = k;
            savePrefs();
            if (!refineItem) takeSnapshot(false);
            render();
          },
        }, t)))
    );

    const lightBlock = h('div.rai-field', {},
      h('span.rai-lbl', {}, 'Ánh sáng & thời điểm'),
      h('div.rai-grid-2', { role: 'group', 'aria-label': 'Ánh sáng' }, LIGHTS.map(([k, t]) =>
        h('button.rai-chip' + (cfg.lighting === k ? '.on' : ''), {
          type: 'button', disabled: busy, 'aria-pressed': String(cfg.lighting === k),
          onclick: () => { cfg.lighting = k; savePrefs(); render(); },
        }, t)))
    );

    const styleBlock = h('div.rai-field', {},
      h('span.rai-lbl', {}, 'Mức độ trung thực'),
      h('div.tk-seg.rai-seg', { role: 'group', 'aria-label': 'Mức độ trung thực' }, STYLES.map(([k, t]) =>
        h('button' + (cfg.style === k ? '.on' : ''), {
          type: 'button', disabled: busy, 'aria-pressed': String(cfg.style === k),
          onclick: () => { cfg.style = k; savePrefs(); render(); },
        }, t)))
    );

    const promptInput = h('textarea.rai-prompt', {
      id: 'rai-prompt', rows: 3, disabled: busy,
      value: cfg.prompt,
      placeholder: refineItem
        ? 'VD: Đổi ánh sáng ấm hơn, thêm rèm voan trắng và lọ hoa nhỏ trên mặt đá…'
        : 'VD: Sàn gỗ sồi sáng ấm, rèm voan mỏng đón nắng, bật đèn LED hắt gầm tủ…',
      oninput: e => { cfg.prompt = e.target.value; },
    });

    const promptBlock = h('div.rai-field', {},
      h('label', { htmlFor: 'rai-prompt' }, refineItem ? 'Yêu cầu chỉnh sửa ảnh' : 'Yêu cầu thêm (tuỳ chọn)'),
      promptInput,
      h('div.rai-quick', {}, QUICK_PROMPTS.map(p =>
        h('button.rai-qchip', {
          type: 'button', disabled: busy,
          onclick: () => {
            cfg.prompt = cfg.prompt.trim() ? `${cfg.prompt.trim()}. ${p}` : p;
            render();
            dlg?.querySelector('.rai-prompt')?.focus();
          },
        }, '+ ' + p.split(',')[0])))
    );

    const ctxDetails = sceneSummary && h('details.rai-ctx', {},
      h('summary', {}, 'Vật liệu tự động đọc từ mô hình 3D'),
      h('pre', {}, sceneSummary)
    );

    const errBox = errMsg && h('div.rai-err', { role: 'alert' }, errMsg);

    const footer = h('div.rai-foot', {},
      errBox,
      h('button.primary.rai-go', {
        type: 'button', disabled: busy || !configured,
        onclick: runRender,
      }, icon('sparkle'), h('span', {}, busy ? 'Đang render…' : refineItem ? 'Chỉnh sửa ảnh Render' : 'Tạo ảnh Render AI'))
    );

    return h('aside.rai-side', {},
      h('div.rai-side-body', {},
        missingKeyCard,
        refineBanner,
        modelBlock,
        sizeBlock,
        aspectBlock,
        lightBlock,
        styleBlock,
        promptBlock,
        ctxDetails
      ),
      footer
    );
  }

  function render() {
    if (!dlg) return;
    const configured = !!meta?.configured;
    const head = h('header.rai-head', {},
      h('div.rai-title-wrap', {},
        icon('sparkle'),
        h('h1', { id: 'rai-title' }, 'Render phối cảnh AI · Nano Banana'),
        h('span.rai-status' + (configured ? '.ok' : '.off'), {}, configured ? 'Đã kết nối API' : 'Chưa có API Key')
      ),
      h('div.rai-head-acts', {},
        h('a.btn.rai-cfg-link', {
          href: '/cai-dat?muc=ai', title: 'Cài đặt Gemini API Key và model mặc định',
          onclick: async e => {
            e.preventDefault();
            try { await flushDesign(); } catch { /* bỏ qua */ }
            dlg.close();
            location.href = '/cai-dat?muc=ai';
          },
        }, icon('gear'), h('span', {}, 'API Key')),
        h('button.rai-close', {
          type: 'button', 'aria-label': 'Đóng hộp thoại Render AI', title: 'Đóng (Esc)',
          disabled: busy,
          onclick: () => dlg.close(),
        }, icon('x'))
      )
    );
    const body = h('div.rai-body', {}, buildStage(), buildSide());
    dlg.replaceChildren(head, body);
    updateElapsed();
  }

  return {
    open,
    get isOpen() { return !!dlg?.open; },
  };
}

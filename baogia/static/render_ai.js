// Hộp thoại Render AI (OpenSpeaker / AI33 · Imagen v3) tích hợp Đạo diễn góc máy tự động
// & Bộ công cụ tuỳ chỉnh Vị trí đặt camera (2D Mini-Map), Góc máy (Ống kính/2 điểm tụ/Pitch) và Góc cắt (Mặt cắt 3D).
// Dùng phần tử <dialog> chuẩn theo Modern Web Guidance, tuân thủ CSP tuyệt đối.

import { pickDefaultRoom, suggestShots, normalizeCameraSpec, applyShotTweaks } from './camera_director.js';
import { CameraPad } from './camera_pad.js';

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

const CUT_MODES = [
  ['auto_back', 'Xuyên tường', 'Tự động ẩn bức tường sau lưng phòng đang chọn'],
  ['section', 'Mặt cắt', 'Dùng mặt phẳng cắt 3D cắt gọn tường và đồ chắn trước ống kính'],
  ['cutaway', 'Cắt mái', 'Ẩn trần và cắt thấp tường chắn để nhìn tổng thể 3/4'],
  ['closed', 'Phòng kín', 'Giữ nguyên toàn bộ các bức tường bao quanh phòng'],
];

const LENS_CHIPS = [20, 24, 28, 35, 50];
const HEIGHT_CHIPS = [
  [900, '0.9m'],
  [1250, '1.25m'],
  [1600, '1.6m'],
  [2800, '2.8m'],
];

const SIZES = ['1K', '2K', '4K'];
const COUNTS = [1, 2, 3, 4];
const FORMATS = [
  ['webp', 'WebP'],
  ['png', 'PNG'],
];
const BASE_CREDITS = { '1K': 550, '2K': 1200, '4K': 2800 };

function estimateCredits(size, count) {
  return ((BASE_CREDITS[size] || 1200) + 200) * Math.max(1, Math.min(4, Number(count) || 1));
}

function fmtCredits(n) {
  return Number(n || 0).toLocaleString('vi-VN');
}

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

function emptyTweaks() {
  return {
    pos: null,
    target: null,
    lensMm: null,
    heightMm: null,
    yawDeg: 0,
    twoPoint: null,
    pitchDeg: null,
    shift: null,
    cutMode: null,
    cutDist: null,
    cutAngleDeg: null,
    cutCeiling: null,
  };
}

export function createRenderAI({
  h, icon, api, toast, getDesignId, getDesign, getSel, isWalkMode, getCurrentCam,
  captureShot, applyCamera3D, flushDesign, getAiMeta, fileName,
}) {
  let dlg = null;
  let meta = null;
  let items = [];
  let sceneSummary = '';
  let snapUrl = '';
  let remainCredits = null;
  let active = null; // RenderItem đang xem
  let refineItem = null; // nếu khác null: chỉnh sửa tiếp từ ảnh render này
  let stageMode = 'source'; // 'source' | 'compare' | 'result'
  let dockTab = 'shots'; // 'shots' | 'gallery'
  let sideTab = 'render'; // 'render' | 'camera'
  let splitPct = 50;
  let busy = false;
  let errMsg = '';
  let abortCtrl = null;
  let timerId = 0;
  let startedAt = 0;

  // Trạng thái Đạo diễn góc máy & Tuỳ chỉnh camera / mặt cắt
  let selectedRoomId = 'all'; // number | 'all'
  let shots = [];
  let selectedShotId = 'hero-corner';
  let shotThumbs = new Map(); // shot.id -> dataURL (240×150)
  let tweaks = emptyTweaks();
  let liveTimer = 0;
  let wheelCommitTimer = 0;

  // Instance persistent của 2D Mini-Map để kéo không bao giờ rớt pointer capture
  let padCanvas = null;
  let cameraPad = null;

  // Cấu hình người dùng chọn trong phiên làm việc (Imagen v3)
  let prefsLoaded = false;
  const cfg = {
    model: 'image-v3',
    size: '2K',
    aspect: 'auto',
    count: 1,
    output_format: 'webp',
    lighting: 'daylight',
    style: 'photoreal',
    prompt: '',
  };

  function recallPrefs() {
    try {
      const raw = localStorage.getItem('tk-rai-prefs-v3');
      if (!raw) return;
      const p = JSON.parse(raw);
      prefsLoaded = true;
      if (p.size && SIZES.includes(p.size)) cfg.size = p.size;
      if (p.aspect && ASPECTS.some(a => a[0] === p.aspect)) cfg.aspect = p.aspect;
      if (p.count && COUNTS.includes(Number(p.count))) cfg.count = Number(p.count);
      if (p.output_format && FORMATS.some(f => f[0] === p.output_format)) cfg.output_format = p.output_format;
      if (p.lighting && LIGHTS.some(l => l[0] === p.lighting)) cfg.lighting = p.lighting;
      if (p.style && STYLES.some(s => s[0] === p.style)) cfg.style = p.style;
    } catch { /* bỏ qua */ }
  }
  function savePrefs() {
    try {
      localStorage.setItem('tk-rai-prefs-v3', JSON.stringify({
        size: cfg.size, aspect: cfg.aspect, count: cfg.count, output_format: cfg.output_format,
        lighting: cfg.lighting, style: cfg.style,
      }));
    } catch { /* bỏ qua */ }
  }
  recallPrefs();

  function customShotsKey() {
    return `tk-rai-custom-shots-${getDesignId() || '0'}`;
  }
  function loadCustomShots() {
    try {
      const raw = localStorage.getItem(customShotsKey());
      const arr = raw ? JSON.parse(raw) : [];
      return Array.isArray(arr) ? arr.filter(s => s && s.id && Array.isArray(s.pos) && Array.isArray(s.target)) : [];
    } catch {
      return [];
    }
  }
  function saveCustomShots(list) {
    try {
      localStorage.setItem(customShotsKey(), JSON.stringify(list));
    } catch { /* bỏ qua */ }
  }

  function shotDims() {
    return SHOT_DIMS[cfg.aspect] || SHOT_DIMS.auto;
  }

  function aspectNum() {
    const [w, hPx] = shotDims();
    return w / hPx;
  }

  function baseShot() {
    return shots.find(s => s.id === selectedShotId) || shots[0] || {
      id: 'current', name: 'Góc 3D hiện tại', mode: 'current', lensMm: 32, heightMm: 1250, shift: 0,
    };
  }

  function effectiveShot() {
    return applyShotTweaks(baseShot(), tweaks, getCurrentCam?.());
  }

  /** Bản thông số camera luôn có toạ độ đầy đủ (kể cả khi đang ở “Góc 3D hiện tại”) cho 2D Mini-Map và bảng điều khiển. */
  function editableCam() {
    const eff = effectiveShot();
    return eff.mode === 'current' ? normalizeCameraSpec(eff, getCurrentCam?.()) : eff;
  }

  function resetTweaks() {
    tweaks = emptyTweaks();
  }

  function formatShotBadge(eff) {
    if (eff.cutDist > 0.05) return `${eff.lensMm}mm · Cắt ${eff.cutDist.toFixed(1)}m`;
    if (eff.cutMode === 'cutaway') return `${eff.lensMm}mm · Cắt mái`;
    return `${eff.lensMm}mm · ${eff.twoPoint ? '2 điểm tụ' : `${eff.pitchDeg}°`}`;
  }

  function formatSrcLabel(eff) {
    if (refineItem) return `Ảnh nguồn (${refineItem.created_label})`;
    if (eff.mode === 'current') return 'Góc 3D hiện tại';
    const bits = [eff.name, `${eff.lensMm}mm`];
    if (eff.cutMode === 'cutaway') bits.push('Cắt mái');
    else if (eff.twoPoint) bits.push('2 điểm tụ');
    else bits.push(`Nghiêng ${eff.pitchDeg > 0 ? '+' : ''}${eff.pitchDeg}°`);
    if (eff.cutDist > 0.05) bits.push(`Cắt ${eff.cutDist.toFixed(2)}m`);
    else if (eff.cutCeiling && eff.cutMode !== 'cutaway') bits.push('Ẩn trần');
    return bits.join(' · ');
  }

  function updateStageTag() {
    const tag = dlg?.querySelector('.rai-tag.left');
    if (tag) tag.textContent = formatSrcLabel(effectiveShot());
  }

  /** Cập nhật số liệu và vị trí thanh trượt trong tab “Đặt máy & Cắt” mà không phá DOM đang kéo. */
  function syncCameraControlsInPlace() {
    if (!dlg || sideTab !== 'camera') return;
    const cam = editableCam();
    const setTxt = (k, v) => {
      const el = dlg.querySelector(`[data-cam-val="${k}"]`);
      if (el) el.textContent = v;
    };
    const setInput = (k, v) => {
      const el = dlg.querySelector(`[data-cam-in="${k}"]`);
      if (el && document.activeElement !== el) el.value = String(v);
    };
    setTxt('lens', `${cam.lensMm}mm`);
    setInput('lens', cam.lensMm);
    setTxt('height', `${(cam.heightMm / 1000).toFixed(2)}m`);
    setInput('height', cam.heightMm);
    const shiftPct = Math.round((cam.shift || 0) * -100);
    setTxt('shift', `${shiftPct > 0 ? '+' : ''}${shiftPct}%`);
    setInput('shift', shiftPct);
    setTxt('pitch', `${cam.pitchDeg > 0 ? '+' : ''}${cam.pitchDeg}°`);
    setInput('pitch', cam.pitchDeg);
    setTxt('cutDist', cam.cutDist >= 0.05 ? `${cam.cutDist.toFixed(2)}m` : 'Tắt');
    setInput('cutDist', cam.cutDist.toFixed(2));
    setTxt('cutAngle', `${cam.cutAngleDeg > 0 ? '+' : ''}${cam.cutAngleDeg}°`);
    setInput('cutAngle', cam.cutAngleDeg);
    const angEl = dlg.querySelector('[data-cam-in="cutAngle"]');
    if (angEl) angEl.disabled = busy || (cam.cutDist < 0.05 && cam.cutMode !== 'section');
    updateStageTag();
  }

  function ensurePad() {
    if (cameraPad) return padCanvas;
    padCanvas = h('canvas.rai-pad', { 'aria-label': 'Sơ đồ mặt bằng 2D đặt vị trí camera, điểm ngắm và mặt phẳng cắt' });
    cameraPad = new CameraPad(padCanvas, {
      getDesign,
      getCam: () => editableCam(),
      getAspect: aspectNum,
      getRoomId: () => selectedRoomId,
      onChange: patch => {
        if (busy) return;
        const cur = editableCam();
        if (patch.pos) {
          tweaks.pos = patch.pos;
          if (tweaks.target === null) tweaks.target = [...cur.target];
          tweaks.yawDeg = 0;
        }
        if (patch.target) {
          tweaks.target = patch.target;
          if (tweaks.pos === null) tweaks.pos = [...cur.pos];
          tweaks.yawDeg = 0;
        }
        if (patch.cutDist !== undefined) {
          tweaks.cutDist = patch.cutDist;
        }
        if (stageMode !== 'source') {
          stageMode = 'source';
          render();
        }
        syncCameraControlsInPlace();
        scheduleLivePreview();
      },
      onCommit: () => {
        if (busy) return;
        takeSnapshot(false);
        const img = dlg?.querySelector('.rai-img-before, .rai-single .rai-img');
        if (img && snapUrl && !refineItem) img.src = snapUrl;
        syncCameraControlsInPlace();
      },
    });
    return padCanvas;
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
    const autoShots = suggestShots(d, selectedRoomId, aspectNum());
    const saved = loadCustomShots().filter(s => selectedRoomId === 'all' || s.roomId === null || s.roomId === selectedRoomId);
    shots = [...autoShots, ...saved];
    shotThumbs.clear();
    const fallbackId = isWalkMode?.() ? 'current' : (shots.find(s => s.id === 'hero-corner')?.id || shots[1]?.id || 'current');
    if (preferId && shots.some(s => s.id === preferId)) selectedShotId = preferId;
    else if (!shots.some(s => s.id === selectedShotId)) selectedShotId = fallbackId;
    resetTweaks();
    // Chụp ngay ảnh thu nhỏ cho tất cả góc gợi ý & góc tuỳ chỉnh (240×150px, siêu nhanh trên GPU cục bộ).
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
      cameraPad?.draw();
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
    cfg.model = meta.model || 'image-v3';
    if (!prefsLoaded) {
      if (meta.resolution && SIZES.includes(meta.resolution)) cfg.size = meta.resolution;
      if (meta.output_format && FORMATS.some(f => f[0] === meta.output_format)) cfg.output_format = meta.output_format;
    }
    if (active && !items.some(it => it.id === active.id)) active = items[0] || null;
    if (refineItem && !items.some(it => it.id === refineItem.id)) refineItem = null;
  }

  async function open() {
    const d = ensureDialog();
    errMsg = '';
    refineItem = null;
    dockTab = 'shots';
    stageMode = 'source';

    const des = getDesign();
    const defRoom = pickDefaultRoom(des, getSel?.());
    selectedRoomId = defRoom ? defRoom.id : 'all';
    rebuildShots(isWalkMode?.() ? 'current' : 'hero-corner');

    const initMeta = getAiMeta();
    if (!meta && initMeta) {
      meta = { ...initMeta };
      cfg.model = initMeta.model || 'image-v3';
      if (!prefsLoaded) {
        if (initMeta.resolution && SIZES.includes(initMeta.resolution)) cfg.size = initMeta.resolution;
        if (initMeta.output_format && FORMATS.some(f => f[0] === initMeta.output_format)) cfg.output_format = initMeta.output_format;
      }
    }
    render();
    if (!d.open) d.showModal();
    if (sideTab === 'camera') requestAnimationFrame(() => cameraPad?.draw());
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
    const hM = (eff.heightMm / 1000).toFixed(2);
    if (eff.cutMode === 'cutaway') {
      bits.push(`Architectural 3/4 cutaway overview, ${eff.lensMm}mm lens, elevated camera height ${hM}m.`);
    } else if (eff.twoPoint) {
      bits.push(`Optical spec: ${eff.lensMm}mm full-frame tilt-shift lens, camera height ${hM}m, strictly level 2-point architectural perspective with perfectly straight vertical edges.`);
    } else {
      const dir = eff.pitchDeg < -5 ? 'high-angle looking downward' : eff.pitchDeg > 5 ? 'low-angle looking upward' : 'natural eye-level';
      bits.push(`Optical spec: ${eff.lensMm}mm full-frame lens, camera height ${hM}m, ${dir} perspective (${eff.pitchDeg}° pitch).`);
    }
    if (eff.cutCeiling && eff.cutMode !== 'cutaway') {
      bits.push('Ceiling is intentionally opened/cut away for visibility; render clean architectural light from above without floating artifacts.');
    }
    if (eff.cutDist > 0.05) {
      bits.push(`A foreground section clipping plane at ${eff.cutDist.toFixed(2)}m removes obstructing foreground wall/geometry; treat the foreground cleanly as an unobstructed open camera vantage point rather than rendering raw hollow sliced wall cross-sections.`);
    }
    return bits.join(' ');
  }

  async function runRender() {
    if (busy) return;
    if (!meta?.configured) {
      errMsg = 'Chưa cấu hình API Key OpenSpeaker / AI33. Hãy mở Cài đặt → Render AI để dán khóa trước.';
      sideTab = 'render';
      render();
      return;
    }
    const eff = effectiveShot();
    if (!refineItem) {
      // Luôn chụp lại bản nét đầy đủ trước khi gửi lên Imagen v3 (@img1).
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
        count: cfg.count,
        output_format: cfg.output_format,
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
      if (data.remain_credits !== undefined && data.remain_credits !== null) {
        remainCredits = Number(data.remain_credits);
      }
      const added = Array.isArray(data.items) && data.items.length ? data.items : (data.item ? [data.item] : []);
      if (added.length) {
        const addedIds = new Set(added.map(x => x.id));
        items = [...added, ...items.filter(x => !addedIds.has(x.id))];
        active = added[0];
        stageMode = refineItem ? 'result' : 'compare';
        dockTab = 'gallery';
        splitPct = 52;
        refineItem = null;
        const creditNote = remainCredits !== null ? ` (còn ${fmtCredits(remainCredits)} credits)` : '';
        toast(added.length > 1
          ? `Render thành công ${added.length} phương án Imagen v3!${creditNote}`
          : `Render phối cảnh Imagen v3 thành công!${creditNote}`, true);
      }
    } catch (e) {
      if (e?.name === 'AbortError') {
        errMsg = 'Đã huỷ chờ kết quả từ api.ai33.pro.';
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

  async function saveCurrentAngle() {
    const cam = editableCam();
    const existing = loadCustomShots();
    const defName = `Góc tuỳ chỉnh ${existing.length + 1}`;
    const name = await window.hoi?.('Đặt tên cho góc máy tuỳ chỉnh này:', { ok: 'Lưu góc', value: defName });
    if (!name || !name.trim()) return;
    const saved = {
      ...cam,
      id: `custom-${Date.now().toString(36)}`,
      name: name.trim().slice(0, 36),
      badge: formatShotBadge(cam),
      roomId: typeof selectedRoomId === 'number' ? selectedRoomId : null,
      custom: true,
      promptHint: '',
    };
    const next = [...existing, saved];
    saveCustomShots(next);
    shots.push(saved);
    try {
      const thumb = captureShot(saved, 240, 150);
      if (thumb) shotThumbs.set(saved.id, thumb);
    } catch { /* bỏ qua */ }
    selectedShotId = saved.id;
    resetTweaks();
    takeSnapshot(false);
    dockTab = 'shots';
    stageMode = 'source';
    toast(`Đã lưu góc “${saved.name}”.`, true);
    render();
  }

  function deleteCustomShot(sid) {
    const next = loadCustomShots().filter(s => s.id !== sid);
    saveCustomShots(next);
    shots = shots.filter(s => s.id !== sid);
    shotThumbs.delete(sid);
    if (selectedShotId === sid) {
      selectedShotId = shots.find(s => s.id === 'hero-corner')?.id || shots[0]?.id || 'current';
      resetTweaks();
      takeSnapshot(false);
    }
    toast('Đã xoá góc máy tuỳ chỉnh.', true);
    render();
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

  /** Gắn thao tác kéo trực tiếp (xoay góc, dịch máy, lăn chuột tiến/lùi) ngay trên ảnh 3D gốc. */
  function attachStagePointer(el) {
    let drag = null;
    el.addEventListener('contextmenu', e => e.preventDefault());
    el.addEventListener('pointerdown', e => {
      if (busy || refineItem || (e.button !== 0 && e.button !== 2)) return;
      const cam = editableCam();
      const dx = cam.target[0] - cam.pos[0], dz = cam.target[2] - cam.pos[2];
      const len = Math.max(0.25, Math.hypot(dx, dz));
      drag = {
        mode: (e.shiftKey || e.button === 2) ? 'truck' : 'look',
        sx: e.clientX, sy: e.clientY,
        pos: [...cam.pos],
        target: [...cam.target],
        dx, dz, len,
        rx: -dz / len, rz: dx / len,
        heightMm: cam.heightMm,
        twoPoint: cam.twoPoint,
        pitchDeg: cam.pitchDeg,
        shift: cam.shift || 0,
      };
      el.classList.add('dragging');
      el.setPointerCapture(e.pointerId);
      e.preventDefault();
    });

    el.addEventListener('pointermove', e => {
      if (!drag) return;
      const mx = e.clientX - drag.sx;
      const my = e.clientY - drag.sy;
      if (drag.mode === 'look') {
        // Kéo ngang: lia góc nhìn quanh vị trí đứng của camera
        const ang = mx * 0.0052;
        const c = Math.cos(ang), s = Math.sin(ang);
        const ndx = drag.dx * c - drag.dz * s;
        const ndz = drag.dx * s + drag.dz * c;
        tweaks.pos = [...drag.pos];
        tweaks.target = [drag.pos[0] + ndx, drag.target[1], drag.pos[2] + ndz];
        tweaks.yawDeg = 0;
        if (drag.twoPoint) {
          tweaks.shift = Math.max(-0.22, Math.min(0.22, drag.shift + my * 0.0012));
        } else {
          tweaks.pitchDeg = Math.max(-55, Math.min(35, Math.round(drag.pitchDeg - my * 0.2)));
        }
      } else {
        // Giữ Shift kéo (hoặc chuột phải): dịch thân máy ngang và nâng/hạ độ cao máy
        const stepSide = -mx * 0.007;
        tweaks.pos = [drag.pos[0] + drag.rx * stepSide, drag.pos[1], drag.pos[2] + drag.rz * stepSide];
        tweaks.target = [drag.target[0] + drag.rx * stepSide, drag.target[1], drag.target[2] + drag.rz * stepSide];
        tweaks.heightMm = Math.round(Math.max(400, Math.min(4000, drag.heightMm + my * 4.5)));
        tweaks.yawDeg = 0;
      }
      syncCameraControlsInPlace();
      scheduleLivePreview();
    });

    const end = e => {
      if (!drag) return;
      drag = null;
      el.classList.remove('dragging');
      try { el.releasePointerCapture(e.pointerId); } catch { /* bỏ qua */ }
      takeSnapshot(false);
      const img = el.querySelector('.rai-img');
      if (img && snapUrl) img.src = snapUrl;
      syncCameraControlsInPlace();
      cameraPad?.draw();
    };
    el.addEventListener('pointerup', end);
    el.addEventListener('pointercancel', end);

    el.addEventListener('wheel', e => {
      if (busy || refineItem) return;
      e.preventDefault();
      const cam = editableCam();
      const dx = cam.target[0] - cam.pos[0], dz = cam.target[2] - cam.pos[2];
      const len = Math.max(0.25, Math.hypot(dx, dz));
      const ux = dx / len, uz = dz / len;
      const step = -Math.sign(e.deltaY) * 0.28;
      const nextPos = [cam.pos[0] + ux * step, cam.pos[1], cam.pos[2] + uz * step];
      const nextTgt = [...cam.target];
      // Nếu tiến quá gần điểm ngắm (< 0.75m), đẩy điểm ngắm tiến theo để không lật ngược góc nhìn.
      if (len - step < 0.75) {
        nextTgt[0] = nextPos[0] + ux * 0.75;
        nextTgt[2] = nextPos[2] + uz * 0.75;
      }
      tweaks.pos = nextPos;
      tweaks.target = nextTgt;
      tweaks.yawDeg = 0;
      syncCameraControlsInPlace();
      scheduleLivePreview();
      clearTimeout(wheelCommitTimer);
      wheelCommitTimer = setTimeout(() => {
        takeSnapshot(false);
        const img = el.querySelector('.rai-img');
        if (img && snapUrl) img.src = snapUrl;
      }, 170);
    }, { passive: false });
  }

  function buildStage() {
    const d = getDesign();
    const rooms = d?.rooms || [];
    const hasResult = !!active;
    const effMode = hasResult ? stageMode : 'source';
    const eff = effectiveShot();
    const srcImg = refineItem ? refineItem.url : snapUrl;
    const srcLabel = formatSrcLabel(eff);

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
        !refineItem && h('button' + (sideTab === 'camera' ? '.on' : ''), {
          type: 'button', disabled: busy, 'aria-pressed': String(sideTab === 'camera'),
          title: 'Mở sơ đồ 2D đặt vị trí camera, chỉnh ống kính, góc máy và mặt phẳng cắt 3D',
          onclick: () => {
            sideTab = sideTab === 'camera' ? 'render' : 'camera';
            if (sideTab === 'camera') stageMode = 'source';
            render();
          },
        }, icon('cam'), h('span', {}, 'Đặt máy & Cắt')),
        h('button', {
          type: 'button', disabled: busy, title: 'Chụp lại tất cả góc gợi ý theo bố cục 3D mới nhất',
          onclick: () => { refineItem = null; rebuildShots(selectedShotId); stageMode = 'source'; dockTab = 'shots'; render(); toast('Đã cập nhật các góc chụp 3D.', true); },
        }, icon('reset'), h('span', {}, 'Chụp lại')),
        hasResult && h('button' + (refineItem?.id === active.id ? '.on' : ''), {
          type: 'button', disabled: busy,
          title: 'Dùng ảnh Render AI này làm đầu vào để yêu cầu chỉnh sửa tiếp',
          onclick: () => {
            refineItem = refineItem?.id === active.id ? null : active;
            if (refineItem) sideTab = 'render';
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
      const canDrag = !refineItem;
      canvas = h('div.rai-single' + (canDrag ? '.can-drag' : ''), {},
        h('img.rai-img', { src: srcImg, alt: 'Ảnh chụp góc nhìn 3D' }),
        h('span.rai-tag.left', {}, srcLabel),
        canDrag && h('span.rai-drag-tip', {}, 'Kéo: xoay góc · Lăn: tiến/lùi · Shift+kéo: dịch máy')
      );
      if (canDrag) attachStagePointer(canvas);
    } else {
      canvas = h('div.rai-empty', {}, 'Chưa có ảnh chụp góc nhìn 3D.');
    }

    const viewBox = h('div.rai-view', {},
      canvas,
      busy && h('div.rai-busy', { role: 'status', 'aria-live': 'polite' },
        h('div.rai-spinner', { 'aria-hidden': 'true' }),
        h('b', {}, refineItem ? 'Imagen v3 đang chỉnh sửa ảnh…' : 'Imagen v3 đang render phối cảnh…'),
        h('small', {}, 'Thời gian chạy: ', h('span.rai-elapsed', {}, '0:00'), ' · Tác vụ bất đồng bộ tại api.ai33.pro'),
        h('button', { type: 'button', onclick: cancelRun }, 'Huỷ chờ')
      )
    );

    const noteLine = active?.note && effMode !== 'source' && h('p.rai-note', {}, active.note);

    // Dải chân 2 tab: Góc máy tự động (kèm góc đã lưu) ↔ Ảnh đã render
    const stripTabs = h('div.rai-strip-head', {},
      h('div.tk-seg.rai-dock-tabs', { role: 'tablist', 'aria-label': 'Chọn góc máy hoặc xem lịch sử ảnh' },
        h('button' + (dockTab === 'shots' ? '.on' : ''), {
          type: 'button', role: 'tab', 'aria-selected': String(dockTab === 'shots'),
          onclick: () => { dockTab = 'shots'; render(); },
        }, `Góc máy (${shots.length})`),
        h('button' + (dockTab === 'gallery' ? '.on' : ''), {
          type: 'button', role: 'tab', 'aria-selected': String(dockTab === 'gallery'),
          onclick: () => { dockTab = 'gallery'; render(); },
        }, `Ảnh đã render (${items.length})`)
      ),
      h('small.mute', {}, dockTab === 'shots'
        ? 'Bấm chọn góc gợi ý hoặc tuỳ chỉnh tự do ở tab “Đặt máy & Cắt”'
        : 'Bấm ảnh để so sánh, chỉnh tiếp hoặc tải về')
    );

    const stripBody = dockTab === 'shots'
      ? h('div.rai-thumbs.rai-shot-thumbs', {}, shots.map(s => {
        const isOn = !refineItem && selectedShotId === s.id;
        const thumb = shotThumbs.get(s.id);
        return h('div.rai-thumb-wrap.rai-shot-card' + (isOn ? '.on' : '') + (s.custom ? '.custom' : ''), {},
          h('button.rai-thumb', {
            type: 'button', disabled: busy,
            title: `${s.name} (${s.badge})${s.virtualBack ? ' · Tự ẩn tường sau lưng' : ''}`,
            onclick: () => selectShot(s.id),
          },
            thumb ? h('img', { src: thumb, alt: s.name }) : h('div.rai-shot-ph', {}, icon('cam')),
            h('strong', {}, s.custom ? `★ ${s.name}` : s.name),
            h('span', {}, s.badge)
          ),
          s.custom && h('button.rai-thumb-del', {
            type: 'button', title: 'Xoá góc máy tuỳ chỉnh này', 'aria-label': `Xoá góc ${s.name}`,
            onclick: e => { e.stopPropagation(); deleteCustomShot(s.id); },
          }, '×')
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
        : h('p.mute.rai-strip-empty', {}, 'Chưa có ảnh render nào cho bản vẽ này. Chọn 1 góc máy ở tab “Góc máy” rồi bấm “Tạo ảnh Render AI”.');

    const strip = h('div.rai-strip', {}, stripTabs, stripBody);

    return h('section.rai-stage', {}, topTools, viewBox, noteLine, strip);
  }

  function buildCameraPane() {
    const cam = editableCam();
    const padEl = ensurePad();
    const shiftPct = Math.round((cam.shift || 0) * -100);
    const cutEnabled = cam.cutDist >= 0.05 || cam.cutMode === 'section';

    const slider = (label, key, valTxt, attrs) => h('label.rai-cam-slider', {},
      h('span', {}, label, h('b', { 'data-cam-val': key }, valTxt)),
      h('input', { type: 'range', 'data-cam-in': key, disabled: busy, ...attrs })
    );

    const commitSlider = () => {
      takeSnapshot(false);
      const img = dlg?.querySelector('.rai-img-before, .rai-single .rai-img');
      if (img && snapUrl && !refineItem) img.src = snapUrl;
      syncCameraControlsInPlace();
      cameraPad?.draw();
    };

    const padSection = h('div.rai-cam-sec', {},
      h('div.rai-sec-h', {}, h('strong', {}, '1. Vị trí đặt camera'), h('small.mute', {}, 'Mặt bằng 2D')),
      h('div.rai-pad-box', {}, padEl),
      h('div.rai-pad-legend', {},
        h('span', {}, h('i.dot-cam'), 'Đặt máy'),
        h('span', {}, h('i.dot-tgt'), 'Điểm ngắm'),
        h('span', {}, h('i.dot-cut'), 'Mặt cắt')
      ),
      h('small.mute.rai-pad-hint', {}, 'Kéo chấm trên sơ đồ · Bấm khoảng trống để dời máy (giữ Shift: dời điểm ngắm).')
    );

    const opticsSection = h('div.rai-cam-sec', {},
      h('div.rai-sec-h', {}, h('strong', {}, '2. Góc máy & Ống kính')),
      slider('Tiêu cự ống kính', 'lens', `${cam.lensMm}mm`, {
        min: 16, max: 70, step: 1, value: String(cam.lensMm),
        oninput: e => {
          tweaks.lensMm = Number(e.target.value);
          syncCameraControlsInPlace();
          scheduleLivePreview();
        },
        onchange: commitSlider,
      }),
      h('div.rai-lens-chips', {}, LENS_CHIPS.map(mm =>
        h('button.rai-mchip' + (cam.lensMm === mm ? '.on' : ''), {
          type: 'button', disabled: busy,
          onclick: () => {
            tweaks.lensMm = mm;
            stageMode = 'source';
            takeSnapshot(false);
            render();
          },
        }, `${mm}mm`)
      )),
      slider('Độ cao đặt máy', 'height', `${(cam.heightMm / 1000).toFixed(2)}m`, {
        min: 400, max: 3600, step: 20, value: String(cam.heightMm),
        oninput: e => {
          tweaks.heightMm = Number(e.target.value);
          syncCameraControlsInPlace();
          scheduleLivePreview();
        },
        onchange: commitSlider,
      }),
      h('div.rai-lens-chips', {}, HEIGHT_CHIPS.map(([mm, txt]) =>
        h('button.rai-mchip' + (Math.abs(cam.heightMm - mm) <= 30 ? '.on' : ''), {
          type: 'button', disabled: busy,
          onclick: () => {
            tweaks.heightMm = mm;
            stageMode = 'source';
            takeSnapshot(false);
            render();
          },
        }, txt)
      )),
      h('label.rai-chk-row', {},
        h('input', {
          type: 'checkbox', checked: !!cam.twoPoint, disabled: busy,
          onchange: e => {
            tweaks.twoPoint = e.target.checked;
            if (!e.target.checked && tweaks.pitchDeg === null) tweaks.pitchDeg = cam.pitchDeg || -10;
            stageMode = 'source';
            takeSnapshot(false);
            render();
          },
        }),
        h('span', {}, 'Giữ tường đứng thẳng (2 điểm tụ kiến trúc)')
      ),
      cam.twoPoint
        ? slider('Dịch khung lên/xuống (Tilt-Shift)', 'shift', `${shiftPct > 0 ? '+' : ''}${shiftPct}%`, {
          min: -20, max: 20, step: 1, value: String(shiftPct),
          title: 'Dịch khung hình lên hoặc xuống kiểu ống kính kiến trúc mà không làm nghiêng tường',
          oninput: e => {
            const pct = Number(e.target.value);
            tweaks.shift = -pct / 100;
            syncCameraControlsInPlace();
            scheduleLivePreview();
          },
          onchange: commitSlider,
        })
        : slider('Góc ngẩng / cúi (Pitch)', 'pitch', `${cam.pitchDeg > 0 ? '+' : ''}${cam.pitchDeg}°`, {
          min: -50, max: 30, step: 1, value: String(cam.pitchDeg),
          title: 'Âm: cúi xuống nhìn tổng thể · Dương: ngẩng lên nhìn trần cao',
          oninput: e => {
            tweaks.pitchDeg = Number(e.target.value);
            syncCameraControlsInPlace();
            scheduleLivePreview();
          },
          onchange: commitSlider,
        })
    );

    const cutSection = h('div.rai-cam-sec', {},
      h('div.rai-sec-h', {}, h('strong', {}, '3. Góc cắt & Mặt cắt 3D')),
      h('div.rai-grid-2.rai-cut-grid', { role: 'group', 'aria-label': 'Chế độ cắt tường' }, CUT_MODES.map(([k, lbl, tip]) =>
        h('button.rai-chip' + (cam.cutMode === k ? '.on' : ''), {
          type: 'button', disabled: busy, title: tip, 'aria-pressed': String(cam.cutMode === k),
          onclick: () => {
            const prevMode = cam.cutMode;
            tweaks.cutMode = k;
            if (k === 'section') {
              if (cam.cutDist < 0.1) tweaks.cutDist = 1.2;
            } else if (prevMode === 'section') {
              tweaks.cutDist = 0;
            }
            if (k === 'cutaway') {
              tweaks.cutCeiling = true;
              if (cam.twoPoint) { tweaks.twoPoint = false; tweaks.pitchDeg = -22; }
            } else if (prevMode === 'cutaway') {
              tweaks.cutCeiling = false;
              tweaks.twoPoint = true;
            }
            stageMode = 'source';
            takeSnapshot(false);
            render();
          },
        }, lbl)
      )),
      slider('Mặt cắt gần (trước ống kính)', 'cutDist', cam.cutDist >= 0.05 ? `${cam.cutDist.toFixed(2)}m` : 'Tắt', {
        min: 0, max: 5, step: 0.05, value: cam.cutDist.toFixed(2),
        title: 'Kéo để cắt phẳng toàn bộ tường/đồ chắn nằm trước mặt phẳng cắt 3D (0 = tắt)',
        oninput: e => {
          tweaks.cutDist = Number(e.target.value);
          syncCameraControlsInPlace();
          scheduleLivePreview();
        },
        onchange: commitSlider,
      }),
      slider('Góc xoay mặt cắt', 'cutAngle', `${cam.cutAngleDeg > 0 ? '+' : ''}${cam.cutAngleDeg}°`, {
        min: -45, max: 45, step: 1, value: String(cam.cutAngleDeg),
        disabled: busy || !cutEnabled,
        title: 'Xoay chéo mặt phẳng cắt 3D quanh trục đứng',
        oninput: e => {
          tweaks.cutAngleDeg = Number(e.target.value);
          syncCameraControlsInPlace();
          scheduleLivePreview();
        },
        onchange: commitSlider,
      }),
      h('label.rai-chk-row', {},
        h('input', {
          type: 'checkbox', checked: !!cam.cutCeiling, disabled: busy,
          onchange: e => {
            tweaks.cutCeiling = e.target.checked;
            stageMode = 'source';
            takeSnapshot(false);
            render();
          },
        }),
        h('span', {}, 'Ẩn trần nhà (cắt trần)')
      )
    );

    const actionsRow = h('div.rai-cam-acts', {},
      h('button.rai-save-cam', {
        type: 'button', disabled: busy,
        title: 'Lưu vị trí đặt máy, góc máy và mặt cắt hiện tại thành góc riêng của bản vẽ này',
        onclick: saveCurrentAngle,
      }, icon('save'), h('span', {}, 'Lưu góc này')),
      h('button', {
        type: 'button', disabled: busy,
        title: 'Áp dụng góc máy này ra khung nhìn 3D chính của trình thiết kế',
        onclick: () => { applyCamera3D?.(editableCam()); toast('Đã đưa góc máy này ra khung nhìn 3D.', true); },
      }, icon('eye'), h('span', {}, 'Ra 3D')),
      h('button', {
        type: 'button', disabled: busy,
        title: 'Đặt lại thông số gốc của góc máy đang chọn',
        onclick: () => { resetTweaks(); stageMode = 'source'; takeSnapshot(false); render(); },
      }, icon('reset'), h('span', {}, 'Mặc định'))
    );

    return [padSection, opticsSection, cutSection, actionsRow];
  }

  function buildRenderPane() {
    const configured = !!meta?.configured;

    const missingKeyCard = !configured && h('div.rai-setup', {},
      h('b', {}, 'Chưa cấu hình API Key OpenSpeaker / AI33'),
      h('p', {}, 'Dán API Key (xi-api-key) trong phần Cài đặt để bật tính năng Render phối cảnh Imagen v3 tại api.ai33.pro.'),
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

    const sizeBlock = h('div.rai-field', {},
      h('span.rai-lbl', {}, `Độ phân giải Imagen v3 · ${fmtCredits(estimateCredits(cfg.size, 1))} cr/ảnh`),
      h('div.tk-seg.rai-seg', { role: 'group', 'aria-label': 'Độ phân giải' }, SIZES.map(sz =>
        h('button' + (cfg.size === sz ? '.on' : ''), {
          type: 'button', disabled: busy,
          title: `Xuất ảnh ${sz} (${fmtCredits(estimateCredits(sz, 1))} credits/ảnh đã gồm ảnh tham chiếu 3D)`,
          'aria-pressed': String(cfg.size === sz),
          onclick: () => { cfg.size = sz; savePrefs(); render(); },
        }, sz)))
    );

    const countAndFmtBlock = h('div.rai-row-2', {},
      h('div.rai-field', {},
        h('span.rai-lbl', {}, 'Số phương án'),
        h('div.tk-seg.rai-seg', { role: 'group', 'aria-label': 'Số lượng ảnh tạo' }, COUNTS.map(n =>
          h('button' + (cfg.count === n ? '.on' : ''), {
            type: 'button', disabled: busy, 'aria-pressed': String(cfg.count === n),
            title: `Tạo ${n} phương án cùng lúc (${fmtCredits(estimateCredits(cfg.size, n))} credits)`,
            onclick: () => { cfg.count = n; savePrefs(); render(); },
          }, String(n))))
      ),
      h('div.rai-field', {},
        h('span.rai-lbl', {}, 'Định dạng'),
        h('div.tk-seg.rai-seg', { role: 'group', 'aria-label': 'Định dạng ảnh xuất' }, FORMATS.map(([k, t]) =>
          h('button' + (cfg.output_format === k ? '.on' : ''), {
            type: 'button', disabled: busy, 'aria-pressed': String(cfg.output_format === k),
            title: k === 'webp' ? 'WebP nhẹ, dễ chỉnh tiếp ảnh 4K dưới 5 MB' : 'PNG không nén',
            onclick: () => { cfg.output_format = k; savePrefs(); render(); },
          }, t)))
      )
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

    return [missingKeyCard, refineBanner, sizeBlock, countAndFmtBlock, aspectBlock, lightBlock, styleBlock, promptBlock, ctxDetails];
  }

  function buildSide() {
    const configured = !!meta?.configured;
    const estCr = estimateCredits(cfg.size, cfg.count);

    const tabBar = h('div.rai-side-tabs', {},
      h('div.tk-seg.rai-seg', { role: 'tablist', 'aria-label': 'Chọn bảng điều khiển Camera hoặc Render AI' },
        h('button' + (sideTab === 'camera' ? '.on' : ''), {
          type: 'button', role: 'tab', 'aria-selected': String(sideTab === 'camera'),
          disabled: busy || !!refineItem,
          title: refineItem ? 'Đang chỉnh tiếp từ ảnh render, bấm “Về 3D gốc” để đổi góc máy' : 'Đặt vị trí camera trên mặt bằng 2D, chỉnh góc máy và mặt phẳng cắt 3D',
          onclick: () => { sideTab = 'camera'; stageMode = 'source'; render(); },
        }, icon('cam'), h('span', {}, 'Đặt máy & Cắt')),
        h('button' + (sideTab === 'render' ? '.on' : ''), {
          type: 'button', role: 'tab', 'aria-selected': String(sideTab === 'render'),
          disabled: busy,
          onclick: () => { sideTab = 'render'; render(); },
        }, icon('sparkle'), h('span', {}, 'Render AI'))
      )
    );

    const errBox = errMsg && h('div.rai-err', { role: 'alert' }, errMsg);

    const ctaText = busy
      ? 'Đang render…'
      : refineItem
        ? `Chỉnh sửa ảnh (~${fmtCredits(estCr)} cr)`
        : `Tạo ảnh Render AI (~${fmtCredits(estCr)} cr)`;

    const footer = h('div.rai-foot', {},
      errBox,
      h('button.primary.rai-go', {
        type: 'button', disabled: busy || !configured,
        onclick: runRender,
      }, icon('sparkle'), h('span', {}, ctaText))
    );

    const bodyKids = sideTab === 'camera' && !refineItem ? buildCameraPane() : buildRenderPane();

    return h('aside.rai-side', {},
      tabBar,
      h('div.rai-side-body', {}, ...bodyKids),
      footer
    );
  }

  function render() {
    if (!dlg) return;
    const configured = !!meta?.configured;
    const head = h('header.rai-head', {},
      h('div.rai-title-wrap', {},
        icon('sparkle'),
        h('h1', { id: 'rai-title' }, 'Render phối cảnh AI · Imagen v3'),
        h('span.rai-status' + (configured ? '.ok' : '.off'), {}, configured ? 'Đã kết nối API' : 'Chưa có API Key'),
        remainCredits !== null && h('span.rai-credit-pill', {}, `Còn ${fmtCredits(remainCredits)} cr`)
      ),
      h('div.rai-head-acts', {},
        h('a.btn.rai-cfg-link', {
          href: '/cai-dat?muc=ai', title: 'Cài đặt API Key OpenSpeaker / AI33 và cấu hình mặc định',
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
    if (sideTab === 'camera' && !refineItem && dlg.open) {
      requestAnimationFrame(() => cameraPad?.draw());
    }
  }

  return {
    open,
    get isOpen() { return !!dlg?.open; },
  };
}

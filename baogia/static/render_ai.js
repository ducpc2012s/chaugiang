// Hộp thoại Render AI (Nano Banana · Gemini API) trong trang Thiết kế 3D.
// Dùng phần tử <dialog> chuẩn theo Modern Web Guidance, tuân thủ CSP tuyệt đối.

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

export function createRenderAI({ h, icon, api, toast, getDesignId, capture3D, flushDesign, getAiMeta, fileName }) {
  let dlg = null;
  let meta = null;
  let items = [];
  let sceneSummary = '';
  let snapUrl = '';
  let active = null; // RenderItem đang xem
  let refineItem = null; // nếu khác null: chỉnh sửa tiếp từ ảnh render này
  let stageMode = 'compare'; // 'source' | 'compare' | 'result'
  let splitPct = 50;
  let busy = false;
  let errMsg = '';
  let abortCtrl = null;
  let timerId = 0;
  let startedAt = 0;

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

  function takeSnapshot() {
    const [w, hPx] = shotDims();
    const url = capture3D(w, hPx);
    if (url) snapUrl = url;
    return url;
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
    const res = await (await api(`/thiet-ke/${id}/render`)).json();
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
    takeSnapshot();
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
      if (!active && items.length && stageMode === 'result') stageMode = 'source';
      render();
    } catch (e) {
      errMsg = e.message || 'Không tải được trạng thái Render AI.';
      render();
    }
  }

  async function runRender() {
    if (busy) return;
    if (!meta?.configured) {
      errMsg = 'Chưa cấu hình Gemini API Key. Hãy mở Cài đặt → Render AI để dán khóa trước.';
      render();
      return;
    }
    if (!refineItem && !snapUrl) {
      takeSnapshot();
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
      if (!active) stageMode = 'source';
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

  function buildStage() {
    const hasResult = !!active;
    const effMode = hasResult ? stageMode : 'source';
    const srcImg = refineItem ? refineItem.url : snapUrl;
    const srcLabel = refineItem ? `Ảnh nguồn (${refineItem.created_label})` : '3D gốc';

    const modeSeg = hasResult && h('div.tk-seg.rai-mode', { role: 'group', 'aria-label': 'Chế độ xem ảnh' },
      [['source', '3D gốc'], ['compare', 'So sánh'], ['result', 'Render AI']].map(([k, t]) =>
        h('button' + (effMode === k ? '.on' : ''), {
          type: 'button', 'aria-pressed': String(effMode === k),
          onclick: () => { stageMode = k; render(); },
        }, t)));

    const topTools = h('div.rai-stage-bar', {},
      modeSeg || h('span.rai-pill-src', {}, srcLabel),
      h('div.rai-stage-acts', {},
        h('button', {
          type: 'button', disabled: busy, title: 'Chụp lại khung nhìn 3D hiện tại theo đúng tỷ lệ đã chọn',
          onclick: () => { refineItem = null; takeSnapshot(); stageMode = active ? stageMode : 'source'; render(); toast('Đã cập nhật ảnh chụp góc 3D hiện tại.', true); },
        }, icon('cam'), h('span', {}, 'Chụp lại 3D')),
        hasResult && h('button' + (refineItem?.id === active.id ? '.on' : ''), {
          type: 'button', disabled: busy,
          title: 'Dùng ảnh Render AI này làm đầu vào để yêu cầu chỉnh sửa tiếp (đổi ánh sáng, thêm đồ decor…)',
          onclick: () => {
            refineItem = refineItem?.id === active.id ? null : active;
            render();
            if (refineItem) dlg?.querySelector('.rai-prompt')?.focus();
          },
        }, icon('sparkle'), h('span', {}, refineItem?.id === active.id ? 'Đang chỉnh tiếp' : 'Chỉnh tiếp ảnh này')),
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

    const noteLine = active?.note && effMode !== 'source' && h('p.rai-note', {}, active.note);

    const strip = h('div.rai-strip', {},
      h('div.rai-strip-head', {},
        h('b', {}, `Ảnh đã render (${items.length})`),
        items.length > 0 && h('small.mute', {}, 'Bấm để so sánh, chỉnh tiếp hoặc tải về')
      ),
      items.length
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
        : h('p.mute.rai-strip-empty', {}, 'Chưa có ảnh render nào cho bản vẽ này. Chọn ánh sáng bên phải rồi bấm “Tạo ảnh Render AI”.')
    );

    return h('section.rai-stage', {}, topTools, viewBox, noteLine, strip);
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
            if (!refineItem) takeSnapshot();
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

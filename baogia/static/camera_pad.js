// Sơ đồ mặt bằng 2D tương tác để đặt vị trí Camera, kéo điểm ngắm và kéo mặt phẳng cắt 3D.
// Không dùng inline style; vẽ thuần bằng Canvas 2D độ nét cao (HiDPI).

import { poly, walls, bounds, corners, rad } from './geom.js';
import { lensToFov } from './camera_director.js';

const M = 0.001;

export class CameraPad {
  constructor(canvas, { getDesign, getCam, getAspect, getRoomId, onChange, onCommit }) {
    this.el = canvas;
    this.ctx = canvas.getContext('2d');
    this.getDesign = getDesign;
    this.getCam = getCam;
    this.getAspect = getAspect;
    this.getRoomId = getRoomId;
    this.onChange = onChange;
    this.onCommit = onCommit;
    this.tf = { ox: 0, oy: 0, s: 0.05 };
    this.drag = null; // { kind: 'cam' | 'target' | 'cut', ... }
    this._bind();
  }

  _fit() {
    const rect = this.el.getBoundingClientRect();
    const cw = Math.max(220, rect.width || 306), ch = Math.max(150, rect.height || 186);
    const dpr = Math.min(devicePixelRatio || 1, 2);
    const resized = this.el.width !== Math.round(cw * dpr) || this.el.height !== Math.round(ch * dpr);
    if (resized) {
      this.el.width = Math.round(cw * dpr);
      this.el.height = Math.round(ch * dpr);
    }
    if (this.drag && !resized && this.tf.s > 0) return;

    const d = this.getDesign();
    const cam = this.getCam();
    const pts = [];
    for (const r of d?.rooms || []) pts.push(...poly(r));
    for (const w of d?.walls || []) pts.push(w.a, w.b);
    if (cam?.pos) pts.push([cam.pos[0] / M, cam.pos[2] / M]);
    if (cam?.target) pts.push([cam.target[0] / M, cam.target[2] / M]);
    const b = pts.length ? bounds(pts) : [0, 0, 5000, 4000];
    // Thêm lề rộng rãi quanh căn hộ để kéo camera lùi ra ngoài tường thoải mái mà không giật khung.
    const padMm = Math.max(1500, Math.max(b[2] - b[0], b[3] - b[1]) * 0.24);
    const minX = b[0] - padMm, minY = b[1] - padMm;
    const wMm = Math.max(2200, b[2] - b[0] + padMm * 2);
    const hMm = Math.max(2200, b[3] - b[1] + padMm * 2);
    const s = Math.min((cw - 16) / wMm, (ch - 16) / hMm);
    const ox = (cw - wMm * s) / 2 - minX * s;
    const oy = (ch - hMm * s) / 2 - minY * s;
    this.tf = { ox, oy, s, cw, ch, dpr };
  }

  toPx(mmX, mmY) {
    return [this.tf.ox + mmX * this.tf.s, this.tf.oy + mmY * this.tf.s];
  }

  toMm(px, py) {
    return [(px - this.tf.ox) / this.tf.s, (py - this.tf.oy) / this.tf.s];
  }

  _handles(cam) {
    const camMm = [cam.pos[0] / M, cam.pos[2] / M];
    const tgtMm = [cam.target[0] / M, cam.target[2] / M];
    const camPx = this.toPx(camMm[0], camMm[1]);
    const tgtPx = this.toPx(tgtMm[0], tgtMm[1]);
    const dx = tgtMm[0] - camMm[0], dy = tgtMm[1] - camMm[1];
    const len = Math.hypot(dx, dy) || 1;
    const ux = dx / len, uy = dy / len;
    const cutMmDist = Math.max(0, Number(cam.cutDist || 0)) / M;
    const cutMm = [camMm[0] + ux * cutMmDist, camMm[1] + uy * cutMmDist];
    const cutPx = this.toPx(cutMm[0], cutMm[1]);
    return { camMm, tgtMm, camPx, tgtPx, ux, uy, len, cutMmDist, cutMm, cutPx };
  }

  draw() {
    this._fit();
    const { ctx } = this;
    const { cw, ch, dpr, s } = this.tf;
    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.clearRect(0, 0, cw, ch);

    // Nền lưới nhẹ kiểu bản vẽ kiến trúc
    ctx.fillStyle = '#faf8f4';
    ctx.fillRect(0, 0, cw, ch);

    const d = this.getDesign();
    const activeRoom = this.getRoomId();

    // 1. Vẽ từng phòng
    for (const r of d?.rooms || []) {
      const pts = poly(r);
      if (pts.length < 3) continue;
      ctx.beginPath();
      pts.forEach((p, i) => {
        const [x, y] = this.toPx(p[0], p[1]);
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      });
      ctx.closePath();
      const isActive = typeof activeRoom === 'number' && r.id === activeRoom;
      ctx.fillStyle = isActive ? '#efe5d7' : '#f3efe8';
      ctx.fill();
      ctx.lineWidth = isActive ? 2.2 : 1.4;
      ctx.strokeStyle = isActive ? '#6f4628' : '#9c9286';
      ctx.stroke();

      // Vẽ cửa sổ / cửa đi trên tường
      const ws = walls(r);
      for (const op of r.openings || []) {
        const w = ws[op.wall];
        if (!w) continue;
        const p0 = this.toPx(w.a[0] + w.u[0] * op.at, w.a[1] + w.u[1] * op.at);
        const p1 = this.toPx(w.a[0] + w.u[0] * (op.at + op.w), w.a[1] + w.u[1] * (op.at + op.w));
        ctx.beginPath();
        ctx.moveTo(p0[0], p0[1]);
        ctx.lineTo(p1[0], p1[1]);
        ctx.lineWidth = 3;
        ctx.strokeStyle = op.kind === 'so' || op.kind === 'lua' ? '#3b82b6' : '#c8a07a';
        ctx.stroke();
      }
    }

    // 2. Tường tự do
    for (const w of d?.walls || []) {
      const p0 = this.toPx(w.a[0], w.a[1]), p1 = this.toPx(w.b[0], w.b[1]);
      ctx.beginPath(); ctx.moveTo(p0[0], p0[1]); ctx.lineTo(p1[0], p1[1]);
      ctx.lineWidth = 2; ctx.strokeStyle = '#7d7368'; ctx.stroke();
    }

    // 3. Hình chiếu đồ nội thất
    for (const o of d?.objects || []) {
      if (['o-dien', 'cong-tac', 'tu-dien', 'cap-nuoc', 'thoat-nuoc', 'ong-gas'].includes(o.kind)) continue;
      const cs = corners(o);
      if (!cs?.length) continue;
      ctx.beginPath();
      cs.forEach((p, i) => {
        const [x, y] = this.toPx(p[0], p[1]);
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      });
      ctx.closePath();
      ctx.fillStyle = o.kind === 'sp' ? '#c9a88288' : '#b7c2c870';
      ctx.fill();
      ctx.lineWidth = 0.9;
      ctx.strokeStyle = o.kind === 'sp' ? '#855c37aa' : '#6c7a8288';
      ctx.stroke();
    }

    // 4. Vẽ Camera, nón góc nhìn (FOV) và Mặt phẳng cắt (Cut Plane)
    const cam = this.getCam();
    if (cam?.pos && cam?.target) {
      const hd = this._handles(cam);
      const fovV = rad(lensToFov(cam.lensMm));
      const aspect = Math.max(0.5, Math.min(2.4, this.getAspect?.() || 1.6));
      const halfFovH = Math.atan(Math.tan(fovV / 2) * aspect);
      const baseAng = Math.atan2(hd.uy, hd.ux);
      const coneLen = Math.max(1200, Math.min(5500, hd.len * 1.15)) * s;

      // Vùng nón góc nhìn
      ctx.beginPath();
      ctx.moveTo(hd.camPx[0], hd.camPx[1]);
      ctx.arc(hd.camPx[0], hd.camPx[1], coneLen, baseAng - halfFovH, baseAng + halfFovH);
      ctx.closePath();
      ctx.fillStyle = '#c4622d22';
      ctx.fill();
      ctx.lineWidth = 1.1;
      ctx.strokeStyle = '#c4622d77';
      ctx.stroke();

      // Tia ngắm chính
      ctx.beginPath();
      ctx.setLineDash([4, 3]);
      ctx.moveTo(hd.camPx[0], hd.camPx[1]);
      ctx.lineTo(hd.tgtPx[0], hd.tgtPx[1]);
      ctx.lineWidth = 1.3;
      ctx.strokeStyle = '#1d6fa5b8';
      ctx.stroke();
      ctx.setLineDash([]);

      // Mặt phẳng cắt (nếu cutDist > 0.05m hoặc đang chọn chế độ Mặt cắt tự do)
      const cutActive = hd.cutMmDist > 50 || cam.cutMode === 'section';
      if (cutActive) {
        const cutAng = rad(Number(cam.cutAngleDeg || 0));
        const ca = Math.cos(cutAng), sa = Math.sin(cutAng);
        const nx = hd.ux * ca - hd.uy * sa, ny = hd.ux * sa + hd.uy * ca;
        // Phương đường cắt vuông góc pháp tuyến cắt
        const tx = -ny, ty = nx;
        const halfBar = Math.max(60, Math.min(130, coneLen * 0.72));
        ctx.beginPath();
        ctx.setLineDash([5, 3]);
        ctx.moveTo(hd.cutPx[0] - tx * halfBar, hd.cutPx[1] - ty * halfBar);
        ctx.lineTo(hd.cutPx[0] + tx * halfBar, hd.cutPx[1] + ty * halfBar);
        ctx.lineWidth = 2.2;
        ctx.strokeStyle = '#d9481f';
        ctx.stroke();
        ctx.setLineDash([]);

        // Nút kéo mặt cắt (hình thoi cam)
        ctx.save();
        ctx.translate(hd.cutPx[0], hd.cutPx[1]);
        ctx.rotate(Math.PI / 4);
        ctx.fillStyle = '#d9481f';
        ctx.strokeStyle = '#fff';
        ctx.lineWidth = 1.6;
        ctx.fillRect(-5, -5, 10, 10);
        ctx.strokeRect(-5, -5, 10, 10);
        ctx.restore();
      }

      // Điểm ngắm (Target)
      ctx.beginPath();
      ctx.arc(hd.tgtPx[0], hd.tgtPx[1], 6.5, 0, Math.PI * 2);
      ctx.fillStyle = '#1d6fa5';
      ctx.fill();
      ctx.lineWidth = 2;
      ctx.strokeStyle = '#fff';
      ctx.stroke();

      // Điểm đặt máy (Camera)
      ctx.beginPath();
      ctx.arc(hd.camPx[0], hd.camPx[1], 8.5, 0, Math.PI * 2);
      ctx.fillStyle = '#5a351c';
      ctx.fill();
      ctx.lineWidth = 2.2;
      ctx.strokeStyle = '#fff';
      ctx.stroke();
      // Mũi tên hướng ống kính nhỏ trên thân máy
      ctx.beginPath();
      ctx.moveTo(hd.camPx[0] + hd.ux * 4, hd.camPx[1] + hd.uy * 4);
      ctx.lineTo(hd.camPx[0] + hd.ux * 14, hd.camPx[1] + hd.uy * 14);
      ctx.lineWidth = 2.4;
      ctx.strokeStyle = '#f6c978';
      ctx.stroke();

      // Nhãn gọn góc trên
      ctx.font = '600 10.5px system-ui, -apple-system, sans-serif';
      ctx.fillStyle = '#5c544b';
      const distTxt = `Ngắm: ${(hd.len * M).toFixed(1)}m` + (hd.cutMmDist > 50 ? ` · Cắt: ${(hd.cutMmDist * M).toFixed(2)}m` : '');
      ctx.fillText(distTxt, 8, 15);
    }

    ctx.restore();
  }

  _posOf(e) {
    const r = this.el.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top];
  }

  _pick(px, py) {
    const cam = this.getCam();
    if (!cam?.pos || !cam?.target) return null;
    const hd = this._handles(cam);
    const dCam = Math.hypot(px - hd.camPx[0], py - hd.camPx[1]);
    const dTgt = Math.hypot(px - hd.tgtPx[0], py - hd.tgtPx[1]);
    const cutActive = hd.cutMmDist > 50 || cam.cutMode === 'section';
    const dCut = cutActive ? Math.hypot(px - hd.cutPx[0], py - hd.cutPx[1]) : Infinity;
    if (dCut <= 14 && dCut < dCam && dCut < dTgt) return 'cut';
    if (dCam <= 16 && dCam <= dTgt) return 'cam';
    if (dTgt <= 16) return 'target';
    return null;
  }

  _bind() {
    const el = this.el;
    el.addEventListener('pointerdown', e => {
      if (e.button) return;
      const [px, py] = this._posOf(e);
      const hit = this._pick(px, py);
      const cam = this.getCam();
      if (!cam?.pos || !cam?.target) return;
      if (hit) {
        this.drag = { kind: hit };
      } else {
        // Bấm vào vùng trống: đặt nhanh camera tại điểm đó (giữ Shift để dời điểm ngắm).
        const [mx, my] = this.toMm(px, py);
        this.drag = { kind: e.shiftKey ? 'target' : 'cam' };
        this._applyDrag(this.drag.kind, mx, my);
      }
      el.setPointerCapture(e.pointerId);
      e.preventDefault();
    });

    el.addEventListener('pointermove', e => {
      const [px, py] = this._posOf(e);
      if (!this.drag) {
        const hit = this._pick(px, py);
        el.style.cursor = hit ? 'grab' : 'crosshair';
        return;
      }
      el.style.cursor = 'grabbing';
      const [mx, my] = this.toMm(px, py);
      this._applyDrag(this.drag.kind, mx, my);
    });

    const end = e => {
      if (!this.drag) return;
      this.drag = null;
      el.style.cursor = 'crosshair';
      try { el.releasePointerCapture(e.pointerId); } catch { /* bỏ qua */ }
      this.onCommit?.();
    };
    el.addEventListener('pointerup', end);
    el.addEventListener('pointercancel', end);
  }

  _applyDrag(kind, mx, my) {
    const cam = this.getCam();
    if (!cam?.pos || !cam?.target) return;
    if (kind === 'cam') {
      const pos = [mx * M, cam.pos[1], my * M];
      this.onChange?.({ pos });
    } else if (kind === 'target') {
      const target = [mx * M, cam.target[1], my * M];
      this.onChange?.({ target });
    } else if (kind === 'cut') {
      const hd = this._handles(cam);
      const projMm = (mx - hd.camMm[0]) * hd.ux + (my - hd.camMm[1]) * hd.uy;
      const cutDist = Math.round(Math.max(0, Math.min(6, projMm * M)) * 20) / 20;
      this.onChange?.({ cutDist });
    }
    this.draw();
  }
}

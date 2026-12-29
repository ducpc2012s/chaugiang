// Đạo diễn góc máy kiến trúc tự động (Auto Camera Director).
// Phân tích đa giác phòng, hướng cửa sổ/cửa đi và cụm nội thất để sinh các góc chụp
// điện ảnh chuẩn nhiếp ảnh nội thất (phối cảnh 2 điểm tụ, độ cao 1.15–1.35m, tránh vật cản).

import { poly, walls, bounds, roomAt, roomFor, depth, top, rad, labelPoint, blocks, corners, toPlan } from './geom.js';

const M = 0.001;
const SKIP_KINDS = new Set(['o-dien', 'cong-tac', 'tu-dien', 'cap-nuoc', 'thoat-nuoc', 'ong-gas', 'tham']);
const DETAIL_PRIORITY = new Set([
  'bep-tu', 'chau', 'lavabo', 'lavabo-noi', 'lavabo-am', 'lavabo-doi', 'guong-led',
  'sen-cay', 'sen-am', 'bon-tam-oval', 'bon-cau', 'sofa', 'sofa-goc', 'ban-an', 'giuong', 'may-rua-bat',
]);

/** Đổi tiêu cự full-frame (mm, cảm biến cao 24mm) sang FOV dọc (độ) của Three.js. */
export function lensToFov(lensMm) {
  const f = Math.max(16, Math.min(70, Number(lensMm) || 28));
  return 2 * Math.atan(12 / f) * 180 / Math.PI;
}

function hypot2(a, b) {
  return Math.hypot(b[0] - a[0], b[1] - a[1]);
}

function norm2(vx, vy) {
  const l = Math.hypot(vx, vy) || 1;
  return [vx / l, vy / l];
}

function dot2(a, b) {
  return a[0] * b[0] + a[1] * b[1];
}

/** Trọng số "điểm nhấn" của một vật thể nội thất trong khung hình. */
function heroWeight(o) {
  if (!o || SKIP_KINDS.has(o.kind)) return 0;
  const area = Math.max(0.15, (o.w * M) * (o.h * M));
  if (o.kind === 'sp') {
    let w = area * 2.4;
    if (o.stone) w *= 1.35; // tủ bếp / đảo bếp / bàn lavabo mặt đá
    if (o.spec?.led || o.spec?.cabins?.some(c => c.tiers?.some(t => t.some(z => z.led)))) w *= 1.25;
    return w;
  }
  if (DETAIL_PRIORITY.has(o.kind)) return area * 1.9 + 0.8;
  return area * 1.0 + 0.2;
}

/** Kiểm tra điểm 2D (mm) có nằm trong hình hộp ngang của vật thể `o` (kèm lề `pad` mm) không. */
function nearObj2D(o, x, y, pad = 220) {
  const a = rad(o.rot || 0), c = Math.cos(a), s = Math.sin(a);
  const dx = x - o.x, dy = y - o.y;
  const lx = dx * c + dy * s;
  const ly = -dx * s + dy * c;
  return Math.abs(lx) <= o.w / 2 + pad && Math.abs(ly) <= depth(o) / 2 + pad;
}

/** Kiểm tra đoạn thẳng 2D từ `p0` tới `p1` có đi xuyên qua vật cản cao (`top > minH`) không. */
function segmentBlocked(objs, p0, p1, minH = 1280, ignoreIds = null) {
  const dist = hypot2(p0, p1);
  if (dist < 200) return false;
  const steps = Math.max(6, Math.min(28, Math.ceil(dist / 180)));
  for (let i = 1; i < steps - 1; i++) {
    const t = i / steps;
    const x = p0[0] + (p1[0] - p0[0]) * t;
    const y = p0[1] + (p1[1] - p0[1]) * t;
    for (const o of objs) {
      if (ignoreIds?.has(o.id) || SKIP_KINDS.has(o.kind)) continue;
      if (top(o) < minH || o.z > 1850) continue; // đồ thấp (bàn trà, ghế, bồn tắm) hoặc đèn trần không che mắt máy
      if (nearObj2D(o, x, y, 80)) return true;
    }
  }
  return false;
}

/** Đếm tổng trọng số đồ nội thất nằm trong góc nhìn ngang từ `camXY` hướng `dir`. */
function visibleHeroScore(objs, camXY, dir, fovH) {
  const halfCos = Math.cos((fovH * 0.48) * Math.PI / 180);
  let score = 0;
  for (const o of objs) {
    const w = heroWeight(o);
    if (!w) continue;
    const vx = o.x - camXY[0], vy = o.y - camXY[1];
    const dist = Math.hypot(vx, vy);
    if (dist < 420) continue;
    const d = [vx / dist, vy / dist];
    if (dot2(d, dir) < halfCos) continue;
    // Ưu tiên vật quay mặt về phía camera hơn là quay lưng.
    const fwd = [-Math.sin(rad(o.rot || 0)), Math.cos(rad(o.rot || 0))];
    const faceBonus = o.kind === 'sp' ? (dot2(fwd, [-d[0], -d[1]]) > -0.15 ? 1.25 : 0.45) : 1.0;
    const distFactor = Math.min(1.2, Math.max(0.35, 3200 / Math.max(1200, dist)));
    score += w * faceBonus * distFactor;
  }
  return score;
}

/** Tính điểm tâm nội thất có trọng số trong phòng. */
function focalPoint(room, objs) {
  let sx = 0, sy = 0, sz = 0, sw = 0;
  for (const o of objs) {
    const w = heroWeight(o);
    if (!w) continue;
    sx += o.x * w;
    sy += o.y * w;
    sz += (o.z + o.h * 0.52) * w;
    sw += w;
  }
  if (sw > 0) return [sx / sw, sy / sw, Math.min(room.h * 0.55, Math.max(950, sz / sw))];
  const p = labelPoint(room, blocks({ rooms: [room], walls: [], objects: [] }, room));
  return [p[0], p[1], Math.min(1300, room.h * 0.45)];
}

/** Tìm bức tường chính mang nhiều hệ tủ / đồ nội thất nhất của phòng. */
function findHeroWall(room, objs) {
  const ws = walls(room).filter(w => !w.arc && w.len >= 900);
  if (!ws.length) return null;
  let best = null;
  for (const w of ws) {
    let score = 0;
    const matched = [];
    for (const o of objs) {
      const hw = heroWeight(o);
      if (!hw) continue;
      // Khoảng cách từ tâm vật tới mặt trong tường (dương = nằm trong phòng).
      const dist = (o.x - w.a[0]) * w.n[0] + (o.y - w.a[1]) * w.n[1];
      const along = (o.x - w.a[0]) * w.u[0] + (o.y - w.a[1]) * w.u[1];
      if (along < -250 || along > w.len + 250) continue;
      const halfD = depth(o) / 2;
      if (dist > -120 && dist < halfD + 420) {
        const fwd = [-Math.sin(rad(o.rot || 0)), Math.cos(rad(o.rot || 0))];
        const aligned = dot2(fwd, w.n) > 0.55;
        score += hw * (aligned ? 1.5 : 0.7);
        matched.push(o);
      }
    }
    // Tránh chọn bức tường quá trống khi có bức khác giàu nội thất hơn; nếu phòng trống thì lấy tường dài nhất.
    const total = score > 0 ? score + w.len * 0.0001 : w.len * 0.00005;
    if (!best || total > best.total) best = { wall: w, score, total, matched };
  }
  return best;
}

/** Tìm danh sách cửa sổ / cửa ban công (nguồn sáng tự nhiên) và cửa đi vào phòng. */
function findOpenings(room) {
  const ws = walls(room);
  const lights = [];
  const entries = [];
  for (const op of room.openings || []) {
    const w = ws[op.wall];
    if (!w) continue;
    const mid = op.at + op.w / 2;
    const pos = [w.a[0] + w.u[0] * mid, w.a[1] + w.u[1] * mid];
    const item = { op, wall: w, pos };
    if (op.kind === 'so' || op.kind === 'lua') lights.push(item);
    else if (op.kind === 'di' || op.kind === 'trong') entries.push(item);
  }
  return { lights, entries };
}

/** Tìm vật / cụm điểm nhấn đẹp nhất để chụp góc cận cảnh 45–50mm. */
function findDetailTarget(objs) {
  let best = null;
  for (const o of objs) {
    if (SKIP_KINDS.has(o.kind)) continue;
    let sc = heroWeight(o);
    if (o.stone) sc += 3.5; // đảo bếp / tủ bếp mặt đá / tủ lavabo mặt đá
    if (o.kind === 'sp' && (o.spec?.led || o.spec?.cabins?.some(c => c.tiers?.some(t => t.some(z => z.led))))) sc += 2.5;
    if (['bon-tam-oval', 'lavabo-noi', 'lavabo-doi', 'guong-led', 'sen-cay', 'bep-tu', 'sofa', 'sofa-goc', 'ban-an', 'giuong'].includes(o.kind)) sc += 2.2;
    // Không ưu tiên góc cận chỉ có 1 tủ lạnh hay máy giặt lẻ khi có bếp/lavabo/sofa.
    if (['tu-lanh', 'tu-lanh-2', 'may-giat', 'may-say'].includes(o.kind)) sc *= 0.6;
    if (!best || sc > best.sc) best = { o, sc };
  }
  return best?.o || null;
}

/** Tạo ứng viên các góc đặt máy quanh các góc phòng (cả bên trong và lùi sau tường khi phòng hẹp). */
function cornerCandidates(d, room, objs, focus, lights) {
  const pts = poly(room);
  const ws = walls(room);
  const b = bounds(pts);
  const roomW = b[2] - b[0], roomD = b[3] - b[1];
  const minSpan = Math.min(roomW, roomD);
  const out = [];

  for (let i = 0; i < pts.length; i++) {
    const p = pts[i];
    const wPrev = ws[(i + ws.length - 1) % ws.length];
    const wNext = ws[i];
    if (!wPrev || !wNext) continue;
    const bis = norm2(wPrev.n[0] + wNext.n[0], wPrev.n[1] + wNext.n[1]);

    // 1. Đặt máy bên trong góc phòng (lùi vào 340mm khỏi hai mặt tường).
    const inside = [p[0] + bis[0] * 360, p[1] + bis[1] * 360];
    if (roomAt(d, inside[0], inside[1])?.id === room.id) {
      const insideBlocked = objs.some(o => !SKIP_KINDS.has(o.kind) && top(o) > 950 && nearObj2D(o, inside[0], inside[1], 240));
      if (!insideBlocked) {
        out.push({ xy: inside, virtualBack: false, cornerIdx: i });
      }
    }

    // 2. Với phòng nhỏ / hẹp (chiều ngắn < 3.4m) hoặc khi góc trong bị tủ chiếm: lùi nhẹ ra sau góc tường vừa đủ tránh mép rỗng bên ngoài.
    const backDist = minSpan < 2600 ? 540 : minSpan < 3400 ? 640 : 480;
    const backed = [p[0] - bis[0] * backDist, p[1] - bis[1] * backDist];
    // Đảm bảo vẫn hướng vào tâm phòng.
    if (hypot2(backed, focus) > hypot2(p, focus) + 150) {
      out.push({ xy: backed, virtualBack: true, cornerIdx: i });
    }
  }

  // Chấm điểm từng ứng viên góc máy.
  const scored = [];
  for (const c of out) {
    const dist = hypot2(c.xy, focus);
    if (dist < 1100) continue;
    const dir = norm2(focus[0] - c.xy[0], focus[1] - c.xy[1]);
    const blocked = segmentBlocked(objs, c.xy, focus, 1320);
    let score = visibleHeroScore(objs, c.xy, dir, 68);
    // Ưu tiên khoảng cách nhìn thoáng 2.4m – 5.8m.
    score += Math.min(3.5, dist / 1400);
    // Ưu tiên góc đứng thật trong phòng nếu đủ thoáng; phòng hẹp (< 2.8m) ưu tiên lùi xuyên tường để không bị méo.
    if (c.virtualBack) {
      score += minSpan < 2800 ? 1.4 : -0.6;
    } else {
      score += minSpan >= 2800 ? 0.9 : -0.4;
    }
    if (blocked) score -= 5.0;

    // Thưởng lớn khi ánh sáng cửa sổ đi ngang 40°–115° (cross-light điện ảnh), phạt nếu nhìn thẳng ngược nắng chói.
    let crossLight = 0;
    for (const l of lights) {
      const ld = norm2(l.pos[0] - focus[0], l.pos[1] - focus[1]);
      const cosA = Math.abs(dot2(dir, ld)); // 0 = vuông góc 90°, 1 = cùng/ngược trục
      const side = 1 - Math.abs(cosA - 0.35);
      crossLight = Math.max(crossLight, side);
    }
    score += crossLight * 1.4;
    scored.push({ ...c, dir, dist, score, crossLight, blocked });
  }
  scored.sort((a, b) => b.score - a.score);
  return scored;
}

/** Tính khoảng cách chuẩn để toàn bộ tường rộng `spanMm` chiếm ~84% chiều ngang khung ảnh. */
function distanceForWidth(spanMm, lensMm, aspect = 16 / 10) {
  const fovV = lensToFov(lensMm) * Math.PI / 180;
  const tanH = Math.tan(fovV / 2) * aspect;
  return (spanMm * 0.5) / Math.max(0.25, tanH * 0.84);
}

/** Chọn phòng mặc định thông minh (phòng đang chọn, phòng chứa vật đang chọn, hoặc phòng giàu nội thất nhất). */
export function pickDefaultRoom(d, sel) {
  if (!d?.rooms?.length) return null;
  if (sel?.type === 'room' || sel?.type === 'wall') {
    const r = d.rooms.find(q => q.id === sel.id);
    if (r) return r;
  }
  if (sel?.type === 'object') {
    const o = d.objects.find(q => q.id === sel.id);
    const r = o && roomFor(d, o);
    if (r) return r;
  }
  let best = d.rooms[0], bestScore = -1;
  for (const r of d.rooms) {
    const objs = d.objects.filter(o => roomFor(d, o)?.id === r.id);
    const sc = objs.reduce((a, o) => a + heroWeight(o), 0) + (r.pts?.length ? 0.01 : 0);
    if (sc > bestScore) { best = r; bestScore = sc; }
  }
  return best;
}

/**
 * Sinh danh sách góc chụp kiến trúc tự động cho một phòng (hoặc toàn căn hộ nếu `roomId === 'all'`).
 * Mỗi góc trả về sẵn `{ id, name, badge, roomId, mode, pos, target, lensMm, heightMm, shift, virtualBack, promptHint }`.
 */
export function suggestShots(d, roomId, aspect = 16 / 10) {
  const shots = [
    {
      id: 'current',
      name: 'Góc 3D hiện tại',
      badge: 'Đang mở',
      roomId: roomId === 'all' ? null : roomId,
      mode: 'current',
      lensMm: 32,
      heightMm: 1250,
      shift: 0,
      virtualBack: false,
      promptHint: '',
    },
  ];

  if (!d?.rooms?.length) return shots;

  if (roomId === 'all') {
    const b = bounds(d.rooms.flatMap(poly));
    const cx = (b[0] + b[2]) / 2, cy = (b[1] + b[3]) / 2;
    const span = Math.max(b[2] - b[0], b[3] - b[1], 3000);
    const rDist = span * 0.92;
    shots.push(
      {
        id: 'all-iso-1',
        name: 'Toàn cảnh 3/4 chính',
        badge: 'Cắt mái',
        roomId: null,
        mode: 'cutaway',
        cutMode: 'cutaway',
        cutDist: 0,
        cutAngleDeg: 0,
        cutCeiling: true,
        twoPoint: false,
        pitchDeg: -32,
        pos: [cx - rDist * 0.48, span * 0.62, cy + rDist * 0.88].map(v => v * M),
        target: [cx * M, 0.85, cy * M],
        lensMm: 34,
        heightMm: Math.round(span * 0.62),
        shift: 0,
        virtualBack: false,
        promptHint: 'Clean architectural 3/4 isometric cutaway overview of the complete apartment interior layout, 35mm architectural lens',
      },
      {
        id: 'all-iso-2',
        name: 'Toàn cảnh góc đối diện',
        badge: 'Cắt mái',
        roomId: null,
        mode: 'cutaway',
        cutMode: 'cutaway',
        cutDist: 0,
        cutAngleDeg: 0,
        cutCeiling: true,
        twoPoint: false,
        pitchDeg: -32,
        pos: [cx + rDist * 0.56, span * 0.62, cy - rDist * 0.82].map(v => v * M),
        target: [cx * M, 0.85, cy * M],
        lensMm: 34,
        heightMm: Math.round(span * 0.62),
        shift: 0,
        virtualBack: false,
        promptHint: 'Elevated 3/4 cutaway overview from the opposite angle showing spatial flow across rooms, 35mm architectural lens',
      },
    );
    return shots;
  }

  const room = d.rooms.find(r => r.id === roomId) || d.rooms[0];
  const objs = d.objects.filter(o => roomFor(d, o)?.id === room.id);
  const pts = poly(room);
  const b = bounds(pts);
  const roomW = b[2] - b[0], roomD = b[3] - b[1];
  const minSpan = Math.min(roomW, roomD);
  const maxSpan = Math.max(roomW, roomD);
  const H = room.h || 2700;
  const focus = focalPoint(room, objs);
  const { lights, entries } = findOpenings(room);
  const cornersRanked = cornerCandidates(d, room, objs, focus, lights);
  const heroWallInfo = findHeroWall(room, objs);
  const detailObj = findDetailTarget(objs);

  const eyeH = Math.round(Math.min(1300, Math.max(1150, H * 0.44)));

  // 1. Góc chéo toàn cảnh phòng (Hero Corner · 24mm–26mm · 2 điểm tụ)
  const heroCorner = cornersRanked[0];
  if (heroCorner) {
    const lens = minSpan < 2600 ? 26 : maxSpan > 5000 ? 26 : 24;
    shots.push({
      id: 'hero-corner',
      name: 'Góc chéo toàn cảnh',
      badge: `${lens}mm · 2 điểm tụ`,
      roomId: room.id,
      mode: 'interior',
      cutMode: heroCorner.virtualBack ? 'auto_back' : 'closed',
      cutDist: 0,
      cutAngleDeg: 0,
      cutCeiling: false,
      twoPoint: true,
      pitchDeg: 0,
      pos: [heroCorner.xy[0] * M, eyeH * M, heroCorner.xy[1] * M],
      target: [focus[0] * M, eyeH * M, focus[1] * M],
      lensMm: lens,
      heightMm: eyeH,
      shift: 0,
      virtualBack: heroCorner.virtualBack,
      promptHint: `Hero architectural corner diagonal interior shot, ${lens}mm tilt-shift wide lens, strictly straight vertical lines, balanced floor-to-ceiling depth`,
    });
  }

  // 2. Chính diện đối xứng hệ tủ (1-Point Architectural Symmetry · 28–32mm)
  if (heroWallInfo) {
    const w = heroWallInfo.wall;
    // Tâm ngang ưu tiên nhóm đồ trên tường chính; nếu tường trống lấy trung điểm tường.
    let midAlong = w.len / 2;
    let span = w.len;
    if (heroWallInfo.matched.length) {
      let sMin = Infinity, sMax = -Infinity;
      for (const o of heroWallInfo.matched) {
        for (const c of corners(o)) {
          const s = (c[0] - w.a[0]) * w.u[0] + (c[1] - w.a[1]) * w.u[1];
          sMin = Math.min(sMin, s);
          sMax = Math.max(sMax, s);
        }
      }
      if (Number.isFinite(sMin) && sMax > sMin + 300) {
        midAlong = Math.max(w.len * 0.25, Math.min(w.len * 0.75, (sMin + sMax) / 2));
        span = Math.max(1800, Math.min(w.len, (sMax - sMin) + 700));
      }
    }
    const lens = span > 4000 ? 26 : 30;
    const wantDist = Math.max(2100, Math.min(5400, distanceForWidth(span, lens, aspect) + 450));
    const tx = w.a[0] + w.u[0] * midAlong;
    const ty = w.a[1] + w.u[1] * midAlong;
    const cx = tx + w.n[0] * wantDist;
    const cy = ty + w.n[1] * wantDist;
    const inside = roomAt(d, cx, cy)?.id === room.id;
    // Nếu vị trí cách tường > chiều sâu phòng -> lùi xuyên tường sau lưng một cách mượt mà.
    const virtualBack = !inside;
    const symH = Math.round(Math.min(1260, Math.max(1120, H * 0.43)));
    shots.push({
      id: 'front-sym',
      name: 'Chính diện hệ tủ',
      badge: `${lens}mm · Đối xứng`,
      roomId: room.id,
      mode: 'interior',
      cutMode: virtualBack ? 'auto_back' : 'closed',
      cutDist: 0,
      cutAngleDeg: 0,
      cutCeiling: false,
      twoPoint: true,
      pitchDeg: 0,
      pos: [cx * M, symH * M, cy * M],
      target: [tx * M, symH * M, ty * M],
      lensMm: lens,
      heightMm: symH,
      shift: -0.04,
      virtualBack,
      promptHint: `Symmetrical one-point architectural interior elevation photo facing the main cabinetry wall, ${lens}mm tilt-shift lens, dead-level horizon, perfectly straight vertical joints`,
    });
  }

  // 3. Góc 3/4 đón nắng / Góc chéo bổ sung (khác góc #1 ít nhất 55°)
  const secondCorner = cornersRanked.find(c => {
    if (!heroCorner) return true;
    const sameAxis = dot2(c.dir, heroCorner.dir);
    return sameAxis < 0.55 && hypot2(c.xy, heroCorner.xy) > 900;
  });
  if (secondCorner) {
    const lens = minSpan < 2600 ? 26 : 32;
    const hasLight = lights.length > 0 && secondCorner.crossLight > 0.55;
    shots.push({
      id: 'cross-light',
      name: hasLight ? 'Góc 3/4 đón nắng' : 'Góc chéo chiều sâu',
      badge: `${lens}mm · Điện ảnh`,
      roomId: room.id,
      mode: 'interior',
      cutMode: secondCorner.virtualBack ? 'auto_back' : 'closed',
      cutDist: 0,
      cutAngleDeg: 0,
      cutCeiling: false,
      twoPoint: true,
      pitchDeg: 0,
      pos: [secondCorner.xy[0] * M, (eyeH + 40) * M, secondCorner.xy[1] * M],
      target: [focus[0] * M, (eyeH + 40) * M, focus[1] * M],
      lensMm: lens,
      heightMm: eyeH + 40,
      shift: -0.02,
      virtualBack: secondCorner.virtualBack,
      promptHint: hasLight
        ? `Cinematic 3/4 interior perspective with soft natural side cross-lighting from windows raking across wood grain and stone, ${lens}mm full-frame architectural lens, straight verticals`
        : `Cinematic 3/4 interior perspective highlighting cabinetry depth and layered materials, ${lens}mm full-frame architectural lens, straight verticals`,
    });
  }

  // 4. Cận cảnh điểm nhấn (Editorial Detail · 45–50mm)
  if (detailObj) {
    const fwd = [-Math.sin(rad(detailObj.rot || 0)), Math.cos(rad(detailObj.rot || 0))];
    const right = [Math.cos(rad(detailObj.rot || 0)), Math.sin(rad(detailObj.rot || 0))];
    const span = Math.max(1200, Math.min(2800, detailObj.w * 1.45));
    const lens = 45;
    const dist = Math.max(1750, Math.min(3400, distanceForWidth(span, lens, aspect) + depth(detailObj) * 0.6));
    // Chọn nghiêng trái hoặc phải ~24° tuỳ bên nào thoáng hơn.
    let bestSide = null;
    for (const sgn of [1, -1]) {
      const ang = norm2(fwd[0] * 0.91 + right[0] * 0.41 * sgn, fwd[1] * 0.91 + right[1] * 0.41 * sgn);
      const cx = detailObj.x + ang[0] * dist;
      const cy = detailObj.y + ang[1] * dist;
      const inRoom = roomAt(d, cx, cy)?.id === room.id;
      const blk = segmentBlocked(objs, [cx, cy], [detailObj.x, detailObj.y], 1250, new Set([detailObj.id]));
      const sc = (inRoom ? 2 : 0.4) - (blk ? 4 : 0);
      if (!bestSide || sc > bestSide.sc) bestSide = { cx, cy, inRoom, sc };
    }
    const detailH = Math.round(Math.min(1320, Math.max(1050, detailObj.z + detailObj.h * 0.56)));
    shots.push({
      id: 'detail',
      name: 'Cận cảnh điểm nhấn',
      badge: `${lens}mm · Tạp chí`,
      roomId: room.id,
      mode: 'interior',
      cutMode: bestSide.inRoom ? 'closed' : 'auto_back',
      cutDist: 0,
      cutAngleDeg: 0,
      cutCeiling: false,
      twoPoint: true,
      pitchDeg: 0,
      pos: [bestSide.cx * M, detailH * M, bestSide.cy * M],
      target: [detailObj.x * M, detailH * M, detailObj.y * M],
      lensMm: lens,
      heightMm: detailH,
      shift: 0,
      virtualBack: !bestSide.inRoom,
      promptHint: `Editorial luxury interior detail vignette close-up, ${lens}mm f/2.8 full-frame lens, crisp tactile wood grain, stone and hardware textures, subtle natural depth of field, straight verticals`,
    });
  }

  // 5. Góc bước từ cửa vào phòng (First-Impression Walk-in)
  const entry = entries[0];
  if (entry) {
    const start = [entry.pos[0] + entry.wall.n[0] * 360, entry.pos[1] + entry.wall.n[1] * 360];
    if (hypot2(start, focus) > 1200) {
      const walkH = 1420;
      const lens = 26;
      shots.push({
        id: 'walk-in',
        name: 'Từ cửa bước vào',
        badge: `${lens}mm · Tầm mắt`,
        roomId: room.id,
        mode: 'interior',
        cutMode: 'closed',
        cutDist: 0,
        cutAngleDeg: 0,
        cutCeiling: false,
        twoPoint: true,
        pitchDeg: 0,
        pos: [start[0] * M, walkH * M, start[1] * M],
        target: [focus[0] * M, walkH * M, focus[1] * M],
        lensMm: lens,
        heightMm: walkH,
        shift: 0.03,
        virtualBack: false,
        promptHint: `Natural human eye-level welcoming perspective entering through the doorway, ${lens}mm architectural wide lens, balanced natural interior depth, straight vertical lines`,
      });
    }
  }

  // 6. Toàn cảnh cắt mái riêng phòng này
  const rcx = (b[0] + b[2]) / 2, rcy = (b[1] + b[3]) / 2;
  const rSpan = Math.max(roomW, roomD, 2400);
  const cDist = rSpan * 0.98;
  shots.push({
    id: 'room-cutaway',
    name: 'Tổng thể phòng 3/4',
    badge: 'Cắt mái',
    roomId: room.id,
    mode: 'cutaway',
    cutMode: 'cutaway',
    cutDist: 0,
    cutAngleDeg: 0,
    cutCeiling: true,
    twoPoint: false,
    pitchDeg: -34,
    pos: [rcx - cDist * 0.45, Math.max(2900, rSpan * 0.68), rcy + cDist * 0.88].map(v => v * M),
    target: [rcx * M, 0.85, rcy * M],
    lensMm: 34,
    heightMm: Math.round(Math.max(2900, rSpan * 0.68)),
    shift: 0,
    virtualBack: false,
    promptHint: 'Elevated 3/4 cutaway overview of the room clearly showing furniture layout and circulation, 35mm architectural lens',
  });

  return shots;
}

/** Chuyển 1 góc (kể cả góc đang có của khung 3D) thành bản chỉnh sửa đầy đủ thông số đặt máy, góc máy và góc cắt. */
export function normalizeCameraSpec(shot, fallbackCam = null) {
  if (!shot || shot.mode === 'current') {
    const pos = fallbackCam?.pos ? [...fallbackCam.pos] : [2.5, 1.35, 4.5];
    const target = fallbackCam?.target ? [...fallbackCam.target] : [2.5, 1.0, 2.0];
    const dx = target[0] - pos[0], dy = target[1] - pos[1], dz = target[2] - pos[2];
    const hDist = Math.max(0.2, Math.hypot(dx, dz));
    const pitchDeg = Math.round(Math.atan2(dy, hDist) * 180 / Math.PI);
    return {
      id: shot?.id || 'current',
      name: shot?.name || 'Góc 3D hiện tại',
      badge: 'Tuỳ chỉnh',
      roomId: shot?.roomId ?? null,
      mode: 'interior',
      cutMode: pos[1] > 2.6 ? 'cutaway' : 'auto_back',
      cutDist: 0,
      cutAngleDeg: 0,
      cutCeiling: pos[1] > 2.6,
      twoPoint: Math.abs(pitchDeg) <= 4,
      pitchDeg: Math.max(-55, Math.min(35, pitchDeg)),
      pos,
      target,
      lensMm: Math.max(16, Math.min(70, Math.round(fallbackCam?.lensMm || 32))),
      heightMm: Math.round(Math.max(300, Math.min(5000, pos[1] * 1000))),
      shift: 0,
      virtualBack: pos[1] <= 2.6,
      promptHint: shot?.promptHint || '',
    };
  }
  const pos = [...shot.pos];
  const target = [...shot.target];
  const dx = target[0] - pos[0], dy = target[1] - pos[1], dz = target[2] - pos[2];
  const hDist = Math.max(0.2, Math.hypot(dx, dz));
  const defPitch = Math.round(Math.atan2(dy, hDist) * 180 / Math.PI);
  const cutMode = shot.cutMode || (shot.mode === 'cutaway' ? 'cutaway' : shot.virtualBack ? 'auto_back' : 'closed');
  return {
    ...shot,
    pos,
    target,
    cutMode,
    cutDist: Number(shot.cutDist || 0),
    cutAngleDeg: Number(shot.cutAngleDeg || 0),
    cutCeiling: shot.cutCeiling !== undefined ? !!shot.cutCeiling : cutMode === 'cutaway',
    twoPoint: shot.twoPoint !== undefined ? !!shot.twoPoint : shot.mode === 'interior',
    pitchDeg: shot.pitchDeg !== undefined ? Number(shot.pitchDeg) : defPitch,
    lensMm: Math.max(16, Math.min(70, Number(shot.lensMm) || 28)),
    heightMm: Math.round(Math.max(300, Math.min(5000, Number(shot.heightMm ?? pos[1] * 1000)))),
    shift: Number(shot.shift || 0),
    virtualBack: cutMode === 'auto_back',
  };
}

/** Áp dụng toàn bộ tuỳ chỉnh vị trí đặt máy (X/Y/cao), góc ngắm (target X/Y, pitch, 2 điểm tụ, ống kính, Tilt-Shift) và góc cắt (cutMode, cutDist, cutAngleDeg, cutCeiling). */
export function applyShotTweaks(shot, tweaks = {}, fallbackCam = null) {
  const hasCustom = tweaks && Object.entries(tweaks).some(([k, v]) => v !== null && v !== undefined && (k !== 'yawDeg' || Math.abs(Number(v)) > 0.05));
  if (!shot || (shot.mode === 'current' && !hasCustom)) return shot;

  const base = normalizeCameraSpec(shot, fallbackCam);
  const lensMm = Math.max(16, Math.min(70, Number(tweaks.lensMm ?? base.lensMm) || 28));
  const cutMode = ['auto_back', 'section', 'cutaway', 'closed'].includes(tweaks.cutMode) ? tweaks.cutMode : base.cutMode;
  const cutDist = Math.max(0, Math.min(6, Number(tweaks.cutDist ?? base.cutDist) || 0));
  const cutAngleDeg = Math.max(-60, Math.min(60, Number(tweaks.cutAngleDeg ?? base.cutAngleDeg) || 0));
  const cutCeiling = tweaks.cutCeiling !== undefined && tweaks.cutCeiling !== null
    ? !!tweaks.cutCeiling
    : (cutMode === 'cutaway' ? true : base.cutCeiling);
  const twoPoint = tweaks.twoPoint !== undefined && tweaks.twoPoint !== null ? !!tweaks.twoPoint : base.twoPoint;
  const pitchDeg = Math.max(-55, Math.min(35, Number(tweaks.pitchDeg ?? base.pitchDeg) || 0));
  const shift = twoPoint ? Math.max(-0.22, Math.min(0.22, Number(tweaks.shift ?? base.shift ?? 0))) : 0;

  const pos = tweaks.pos ? [...tweaks.pos] : [...base.pos];
  const target = tweaks.target ? [...tweaks.target] : [...base.target];

  const heightMm = Math.round(Math.max(400, Math.min(4500, Number(tweaks.heightMm ?? pos[1] * 1000) || 1220)));
  pos[1] = heightMm * M;

  const yawDeg = Number(tweaks.yawDeg || 0);
  if (Math.abs(yawDeg) > 0.05) {
    const dx = target[0] - pos[0], dz = target[2] - pos[2];
    const a = rad(yawDeg), c = Math.cos(a), s = Math.sin(a);
    target[0] = pos[0] + dx * c - dz * s;
    target[2] = pos[2] + dx * s + dz * c;
  }

  const hDist = Math.max(0.25, Math.hypot(target[0] - pos[0], target[2] - pos[2]));
  if (twoPoint) {
    target[1] = pos[1]; // giữ trục quang nằm ngang tuyệt đối -> 2 điểm tụ chuẩn kiến trúc
  } else {
    target[1] = pos[1] + hDist * Math.tan(rad(pitchDeg));
  }

  return {
    ...base,
    mode: cutMode === 'cutaway' ? 'cutaway' : 'interior',
    pos,
    target,
    lensMm,
    heightMm,
    twoPoint,
    pitchDeg: twoPoint ? 0 : pitchDeg,
    shift,
    cutMode,
    cutDist,
    cutAngleDeg,
    cutCeiling,
    virtualBack: cutMode === 'auto_back',
  };
}


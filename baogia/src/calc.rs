//! Bóc tách chi tiết, tính giá vốn, đơn giá bán và tổng hợp báo giá.
//!
//! Nguyên tắc: mỗi con số in ra đều là số đã làm tròn và là số được dùng cho
//! bước tính kế tiếp, nên khách bấm máy tính từ các số trên giấy sẽ ra đúng
//! thành tiền và tổng cộng.

use crate::model::*;
use crate::money::*;
use rust_decimal::Decimal;
use std::collections::BTreeMap;

/// Khe hở quanh cánh / mặt ngăn kéo.
const GAP: i64 = 3;
/// Bề rộng khoang tối đa khi tự chia.
const MAX_MODULE: i64 = 900;
/// Chiều cao thùng tối đa trước khi tách thùng kịch trần (tấm dài 2440).
const MAX_BOX_H: i64 = 2400;
const DRAWER_BOX_H: i64 = 150;
const INNER_FRONT_H: i64 = 180;
/// Hai bên ray bi chiếm khoảng 13 mm mỗi bên.
const SLIDE_CLEARANCE: i64 = 26;

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub board: String,
    pub l: i64,
    pub w: i64,
    pub qty: i64,
    pub edge: String,
    pub edge_l: i64,
    pub edge_w: i64,
    /// Mặt ngoài (cánh, hồi…) lấy màu cánh; còn lại lấy màu thùng.
    pub front: bool,
}

impl Part {
    pub fn area_mm2(&self) -> i64 {
        self.l * self.w * self.qty
    }
    pub fn edge_mm(&self) -> i64 {
        (self.l * self.edge_l + self.w * self.edge_w) * self.qty
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Axis {
    X,
    Y,
    Z,
}

/// Chuyển động khi "mở cánh" trong hình 3D.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Fixed,
    /// Cánh quay quanh trục đứng tại x; `true` = bản lề bên trái.
    Swing(i64, bool),
    /// Ngăn kéo trượt ra phía trước.
    Slide(i64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    Carcass,
    Front,
    Back,
    Handle,
    Rod,
    Mattress,
    Pillow,
}

/// Vị trí của một tấm trong hình 3D. Gốc ở góc trái – sau – dưới, x sang phải,
/// y lên trên, z ra phía trước (mm). Kích thước lấy từ chính tấm sẽ cắt, nên
/// hình vẽ và bảng cắt không thể lệch nhau.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub role: Role,
    pub board: String,
    pub o: [i64; 3],
    pub d: [i64; 3],
    /// Chiều vân gỗ (chiều dài của tấm khi cắt).
    pub grain: Axis,
    pub motion: Motion,
}

/// Chỗ đặt tấm: góc gốc, trục của chiều dài và chiều rộng.
#[derive(Clone, Copy)]
struct At {
    o: [i64; 3],
    l: Axis,
    w: Axis,
    role: Role,
    motion: Motion,
}

fn at(o: [i64; 3], l: Axis, w: Axis, role: Role) -> At {
    At { o, l, w, role, motion: Motion::Fixed }
}

/// Kết quả bóc tách cho MỘT chiếc.
#[derive(Clone, Debug, Default)]
pub struct Exploded {
    pub parts: Vec<Part>,
    pub placed: Vec<Placed>,
    pub hardware: Vec<(String, i64)>,
    pub warnings: Vec<String>,
}

impl Exploded {
    #[allow(clippy::too_many_arguments)]
    fn part(&mut self, name: &str, board: &str, l: i64, w: i64, qty: i64, edge: &str, edge_l: i64, edge_w: i64, front: bool) {
        if qty <= 0 {
            return;
        }
        if l <= 0 || w <= 0 {
            self.warn(format!("{name}: kích thước tính ra {l}×{w} mm, hãy xem lại kích thước và số khoang"));
            return;
        }
        let p = Part { name: name.into(), board: board.into(), l, w, qty, edge: edge.into(), edge_l, edge_w, front };
        match self.parts.iter_mut().find(|q| {
            (q.l, q.w, q.edge_l, q.edge_w, q.front) == (l, w, edge_l, edge_w, front) && q.name == name && q.board == board && q.edge == edge
        }) {
            Some(q) => q.qty += qty,
            None => self.parts.push(p),
        }
    }
    /// Thêm một tấm vào bảng cắt và đồng thời đặt nó vào hình 3D.
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, name: &str, board: &str, t: i64, l: i64, w: i64, edge: &str, (el, ew): (i64, i64), a: At) {
        self.part(name, board, l, w, 1, edge, el, ew, a.role == Role::Front);
        if l <= 0 || w <= 0 {
            return;
        }
        let size = |x: Axis| if a.l == x { l } else if a.w == x { w } else { t.max(1) };
        self.placed.push(Placed { role: a.role, board: board.into(), o: a.o, d: [size(Axis::X), size(Axis::Y), size(Axis::Z)], grain: a.l, motion: a.motion });
    }
    /// Vật chỉ để nhìn (tay nắm, nệm…), không vào bảng cắt.
    fn show(&mut self, role: Role, o: [i64; 3], d: [i64; 3], motion: Motion) {
        self.placed.push(Placed { role, board: String::new(), o, d, grain: Axis::X, motion });
    }
    fn hw(&mut self, id: &str, qty: i64) {
        if id.is_empty() || qty <= 0 {
            return;
        }
        match self.hardware.iter_mut().find(|(h, _)| h == id) {
            Some((_, q)) => *q += qty,
            None => self.hardware.push((id.into(), qty)),
        }
    }
    fn warn(&mut self, s: impl Into<String>) {
        let s = s.into();
        if !self.warnings.contains(&s) {
            self.warnings.push(s);
        }
    }
}

/// Số bản lề mỗi cánh theo chiều cao cánh.
pub fn hinges_for(h: i64) -> i64 {
    match h {
        ..=900 => 2,
        901..=1600 => 3,
        1601..=2000 => 4,
        2001..=2400 => 5,
        _ => 6,
    }
}

/// Chia `total` thành `n` phần nguyên, tổng luôn khớp.
fn split_even(total: i64, n: i64) -> Vec<i64> {
    (0..n).map(|i| total / n + i64::from(i < total % n)).collect()
}

fn div_ceil(a: i64, b: i64) -> i64 {
    (a + b - 1) / b
}

pub fn explode(s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) -> Exploded {
    let mut x = Exploded::default();
    match s.shape {
        Shape::Box => explode_box(&mut x, s, w, d, h, book),
        Shape::Flat => explode_flat(&mut x, s, w, h, book),
        Shape::Bed => explode_bed(&mut x, s, w, d, h, book),
        Shape::Desk => explode_desk(&mut x, s, w, d, h, book),
        Shape::Free => {}
    }
    for p in &s.parts {
        x.part(&p.name, &p.board, p.l, p.w, p.qty, &s.edge, p.edge_l, p.edge_w, p.board == s.front);
    }
    for e in &s.extras {
        x.hw(&e.hw, e.qty);
    }
    if x.parts.is_empty() && x.hardware.is_empty() && x.warnings.is_empty() {
        x.warn("Cấu tạo chưa có chi tiết nào");
    }
    // Vật tư bị thiếu và chi tiết lớn hơn khổ tấm.
    let mut notes = Vec::new();
    for p in &x.parts {
        match book.board(&p.board) {
            None => notes.push(format!("{}: chưa chọn ván", p.name)),
            Some(b) if !b.by_area => {
                let (sl, sw) = (b.sheet_l - 2 * book.rates.trim, b.sheet_w - 2 * book.rates.trim);
                let fits = (p.l <= sl && p.w <= sw) || (!b.grain && p.w <= sl && p.l <= sw);
                if !fits {
                    notes.push(format!("{} {}×{} lớn hơn khổ tấm {}×{}", p.name, p.l, p.w, b.sheet_l, b.sheet_w));
                }
                if p.edge_mm() > 0 && book.edge(&p.edge).is_none() {
                    notes.push("Chưa chọn nẹp dán cạnh".into());
                }
            }
            _ => {}
        }
    }
    for (id, _) in &x.hardware {
        if book.hw(id).is_none() {
            notes.push("Có phụ kiện không còn trong bảng giá".into());
        }
    }
    notes.into_iter().for_each(|n| x.warn(n));
    x
}

fn explode_flat(x: &mut Exploded, s: &Spec, w: i64, h: i64, book: &PriceBook) {
    if w <= 0 || h <= 0 {
        x.warn("Tấm phẳng cần nhập Dài và Cao");
        return;
    }
    let (max_l, max_w) = match book.board(&s.front) {
        Some(b) if !b.by_area => (b.sheet_l - 2 * book.rates.trim, b.sheet_w - 2 * book.rates.trim),
        _ => (i64::MAX / 4, i64::MAX / 4),
    };
    let cols = if s.modules > 0 { s.modules } else { div_ceil(w, max_w) };
    let rows = div_ceil(h, max_l);
    let t = book.board(&s.front).map_or(0, |b| b.thickness);
    let mut y = 0;
    for ph in split_even(h, rows) {
        let mut px = 0;
        for pw in split_even(w, cols) {
            x.put("Tấm ốp", &s.front, t, ph, pw, &s.front_edge, (2, 2), at([px, y, 0], Axis::Y, Axis::X, Role::Front));
            px += pw;
        }
        y += ph;
    }
}

const RAIL_H: i64 = 300;

/// Giường: đầu giường cao `h`, vai và đuôi cao 300, giát phản hai tấm có thanh đỡ giữa.
fn explode_bed(x: &mut Exploded, s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) {
    let thick = |id: &str| book.board(id).map_or(0, |b| b.thickness);
    let (t, tf) = (thick(&s.carcass), thick(&s.front));
    if w < 600 || d < 1000 || h < RAIL_H {
        x.warn("Giường cần Dài (ngang giường) ≥ 600, Sâu (dọc giường) ≥ 1000 và Cao (đầu giường) ≥ 300");
        return;
    }
    let (f, fe, e) = (s.front.as_str(), s.front_edge.as_str(), s.edge.as_str());
    let inner = d - 2 * tf;
    x.put("Đầu giường", f, tf, w, h, fe, (2, 2), at([0, 0, 0], Axis::X, Axis::Y, Role::Front));
    for px in [0, w - tf] {
        x.put("Vai giường", f, tf, inner, RAIL_H, fe, (2, 2), at([px, 0, tf], Axis::Z, Axis::Y, Role::Front));
    }
    x.put("Đuôi giường", f, tf, w, RAIL_H, fe, (2, 2), at([0, 0, d - tf], Axis::X, Axis::Y, Role::Front));
    x.put("Thanh đỡ giữa", &s.carcass, t, inner, RAIL_H - 50, e, (1, 0), at([(w - t) / 2, 0, tf], Axis::Z, Axis::Y, Role::Carcass));
    let half = (w - 2 * tf) / 2;
    for px in [tf, tf + half] {
        x.put("Giát phản", &s.carcass, t, inner, half, "", (0, 0), at([px, RAIL_H - 50, tf], Axis::Z, Axis::X, Role::Carcass));
    }
    let top = RAIL_H - 50 + t;
    x.show(Role::Mattress, [tf + 5, top, tf + 5], [w - 2 * tf - 10, 210, inner - 10], Motion::Fixed);
    let n = if w >= 1300 { 2 } else { 1 };
    let pw = ((w - 2 * tf - 60) / n).min(700);
    for k in 0..n {
        x.show(Role::Pillow, [w / 2 - n * pw / 2 + k * pw + 20, top + 200, tf + 60], [pw - 40, 130, 400], Motion::Fixed);
    }
}

/// Bàn: mặt hai lớp, hai chân hồi suốt chiều sâu, yếm phía sau.
fn explode_desk(x: &mut Exploded, s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) {
    let t = book.board(&s.front).map_or(0, |b| b.thickness);
    if w < 300 || d < 200 || h < 300 {
        x.warn("Bàn cần Dài ≥ 300, Sâu ≥ 200 và Cao ≥ 300");
        return;
    }
    let (f, fe) = (s.front.as_str(), s.front_edge.as_str());
    let leg = h - 2 * t;
    for k in 1..=2 {
        x.put("Mặt bàn (2 lớp)", f, t, w, d, fe, (2, 2), at([0, h - k * t, 0], Axis::X, Axis::Z, Role::Front));
    }
    for px in [0, w - t] {
        x.put("Chân hồi", f, t, leg, d, fe, (2, 2), at([px, 0, 0], Axis::Y, Axis::Z, Role::Front));
    }
    let apron = 350.min(leg);
    x.put("Yếm bàn", f, t, w - 2 * t, apron, fe, (2, 2), at([t, leg - apron, 40.min(d - t)], Axis::X, Axis::Y, Role::Front));
    if w - 2 * t > 1600 {
        x.warn(format!("Mặt bàn dài {w} mm dễ võng, nên thêm chân giữa"));
    }
}

fn explode_box(x: &mut Exploded, s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) {
    use Axis::*;
    if w <= 0 || d <= 0 || h <= 0 {
        x.warn("Thùng tủ cần nhập đủ Dài, Sâu, Cao");
        return;
    }
    let thick = |id: &str| book.board(id).map_or(0, |b| b.thickness);
    let n = if s.modules > 0 { s.modules } else { div_ceil(w, MAX_MODULE) };
    let drawers_m = s.drawer_modules.min(n);
    // Không chọn ván cánh nghĩa là tủ/kệ hở toàn bộ.
    let open_m = if s.front.is_empty() { n - drawers_m } else { s.open_modules.min(n - drawers_m) };
    if s.drawer_modules + s.open_modules > n {
        x.warn(format!("Tủ chỉ có {n} khoang, ít hơn số khoang ngăn kéo + khoang hở đã khai"));
    }
    let has_front = n > open_m;
    let t = thick(&s.carcass);
    let tf = if has_front { thick(&s.front) } else { 0 };
    let tb = thick(&s.back);
    let depth = d - tf - tb; // chiều sâu lọt của hồi: trừ cánh phía trước và hậu ốp phía sau
    if depth < 80 {
        x.warn(format!("Chiều sâu {d} mm quá nhỏ cho thùng tủ"));
        return;
    }

    let hc = h - s.plinth;
    let upper = if s.upper_h > 0 && s.upper_h < hc {
        s.upper_h
    } else if hc > MAX_BOX_H {
        (hc - MAX_BOX_H).max(400)
    } else {
        0
    };
    let tiers: Vec<i64> = if upper > 0 { vec![hc - upper, upper] } else { vec![hc] };
    let widths = split_even(w, n);
    let starts: Vec<i64> = widths.iter().scan(0, |a, m| { let x = *a; *a += m; Some(x) }).collect();
    let (c, f, e, fe) = (s.carcass.as_str(), s.front.as_str(), s.edge.as_str(), s.front_edge.as_str());
    let band = if s.band_all { (2, 2) } else { (1, 0) };
    let zf = tb + depth; // mặt trước của thùng
    let level = |n: i64| n * (INNER_FRONT_H + GAP);

    let mut y0 = s.plinth;
    for (ti, &th) in tiers.iter().enumerate() {
        let (lower, last) = (ti == 0, ti + 1 == tiers.len());
        for (i, (&mw, &x0)) in widths.iter().zip(&starts).enumerate() {
            let i = i as i64;
            let wi = mw - 2 * t;
            let is_drawer = lower && i < drawers_m;
            let is_open = i >= drawers_m && i < drawers_m + open_m;

            for px in [x0, x0 + mw - t] {
                x.put("Hồi tủ", c, t, th, depth, e, band, at([px, y0, tb], Y, Z, Role::Carcass));
            }
            if last && s.top_rails {
                x.put("Đáy tủ", c, t, wi, depth, e, band, at([x0 + t, y0, tb], X, Z, Role::Carcass));
                for z in [tb, zf - 100] {
                    x.put("Giằng nóc", c, t, wi, 100, e, band, at([x0 + t, y0 + th - t, z], X, Z, Role::Carcass));
                }
            } else {
                for y in [y0, y0 + th - t] {
                    x.put("Đáy / nóc tủ", c, t, wi, depth, e, band, at([x0 + t, y, tb], X, Z, Role::Carcass));
                }
            }
            if !s.back.is_empty() {
                x.put("Hậu tủ", &s.back, tb, th, mw, "", (0, 0), at([x0, y0, 0], Y, X, Role::Back));
            }
            if lower && !is_drawer {
                // Ngăn kéo âm nằm dưới cùng của khoang; đợt chia phần còn lại.
                let (hosts, host) = (n - drawers_m, i - drawers_m);
                let in_drawers = (s.inner_drawers + hosts - 1 - host).max(0) / hosts;
                let base = y0 + t + level(in_drawers);
                let room = y0 + th - t - base;
                if room < 0 {
                    x.warn(format!("Khoang cao {th} mm không đủ chỗ cho {in_drawers} ngăn kéo âm"));
                }
                let hanging = th > 1700 && s.shelves <= 3 && !is_open;
                for k in 0..s.shelves {
                    let y = match (hanging, k) {
                        (true, 0) => y0 + th - t - 350,
                        (true, 1) => base + 4,
                        (true, _) => base + 304,
                        _ => base + room * (k + 1) / (s.shelves + 1),
                    };
                    x.put("Đợt", c, t, wi, depth - 20, e, band, at([x0 + t, y, tb], X, Z, Role::Carcass));
                }
                if hanging {
                    x.show(Role::Rod, [x0 + t, y0 + th - t - if s.shelves > 0 { 420 } else { 70 }, tb + depth / 2 - 12], [wi, 25, 25], Motion::Fixed);
                }
                if s.shelves > 0 && wi > 900 {
                    x.warn(format!("Đợt dài {wi} mm dễ võng, nên chia thêm khoang"));
                }
            }
            if is_drawer {
                let nd = s.drawers_per_module.max(1);
                let fh = th / nd - GAP;
                let slide = Motion::Slide((depth * 7 / 10).min(420));
                for k in 0..nd {
                    let y = y0 + k * (th / nd) + 1;
                    x.put("Mặt ngăn kéo", f, tf, fh, mw - GAP, fe, (2, 2), At { motion: slide, ..at([x0 + 1, y, zf], Y, X, Role::Front) });
                    if !s.handle.is_empty() {
                        let hl = 160.min(mw / 2);
                        x.show(Role::Handle, [x0 + (mw - hl) / 2, y + fh - 45.min(fh / 2), zf + tf], [hl, 12, 24], slide);
                    }
                    drawer_box(x, s, wi, depth, (fh - 40).clamp(60, DRAWER_BOX_H), t, tb, [x0 + t, y + 22, tb], slide);
                }
                x.hw(&s.handle, nd);
            } else if !is_open {
                let nd = if s.doors_per_module > 0 { s.doors_per_module } else { 1 + i64::from(mw > 600) };
                let (dw, dh) = ((mw - GAP * nd) / nd, th - GAP);
                for k in 0..nd {
                    let left = k % 2 == 0;
                    let px = x0 + 1 + k * (dw + GAP);
                    let swing = Motion::Swing(if left { px } else { px + dw }, left);
                    x.put("Cánh tủ", f, tf, dh, dw, fe, (2, 2), At { motion: swing, ..at([px, y0 + 1, zf], Y, X, Role::Front) });
                    if !s.handle.is_empty() {
                        let hl = 160.min(dh / 2);
                        // Tủ cao: tay nắm ngang tầm tay; tủ dưới: gần mép trên; tủ treo và thùng kịch trần: gần mép dưới.
                        let hy = if !lower { y0 + 50 } else if th > 1300 { (1000 - hl / 2).max(y0 + 50) } else if s.plinth > 0 { y0 + dh - hl - 50 } else { y0 + 50 };
                        x.show(Role::Handle, [if left { px + dw - 45 } else { px + 33 }, hy, zf + tf], [12, hl, 24], swing);
                    }
                }
                x.hw(&s.hinge, nd * hinges_for(dh));
                x.hw(&s.handle, nd);
                if dw > 600 {
                    x.warn(format!("Cánh rộng {dw} mm dễ xệ/cong, nên ≤ 600 mm"));
                }
            }
        }
        // Hồi che dày thêm mặt ngoài, phủ cả phần chân ở thùng dưới.
        let foot = if lower { s.plinth } else { 0 };
        // Kệ hở không có ván cánh thì che bằng ván thùng.
        let (pb, pe) = if f.is_empty() { (c, e) } else { (f, fe) };
        let tp = thick(pb);
        for k in 0..s.end_panels {
            let px = if k % 2 == 0 { -tp * (k / 2 + 1) } else { w + tp * (k / 2) };
            x.put("Tấm che hồi", pb, tp, th + foot, d, pe, (2, 2), at([px, y0 - foot, 0], Y, Z, Role::Front));
        }
        y0 += th;
    }

    // Ngăn kéo âm: chia lần lượt vào các khoang có cánh / hở.
    let hosts = &widths[drawers_m as usize..];
    if s.inner_drawers > 0 && hosts.is_empty() {
        x.warn("Không còn khoang nào để đặt ngăn kéo âm");
    } else {
        for i in 0..s.inner_drawers as usize {
            let h = i % hosts.len();
            let wi = hosts[h] - 2 * t;
            let (px, y) = (starts[drawers_m as usize + h] + t, s.plinth + t + level((i / hosts.len()) as i64) + 2);
            x.put("Mặt ngăn kéo âm", c, t, wi - 2 * GAP, INNER_FRONT_H, e, (2, 2), at([px + GAP, y, zf - t], X, Y, Role::Carcass));
            drawer_box(x, s, wi, depth - t, DRAWER_BOX_H, t, tb, [px, y + 12, tb], Motion::Fixed);
        }
    }
    if s.plinth > 0 {
        for (&mw, &x0) in widths.iter().zip(&starts) {
            x.put("Len chân", c, t, mw, s.plinth, e, (1, 0), at([x0, 0, (zf - 60).max(tb)], X, Y, Role::Carcass));
        }
    }
    x.hw(&s.leg, 4 * n);
}

/// Hộp ngăn kéo trong lòng rộng `inside`; `o` là góc trái – sau – dưới của lòng khoang.
#[allow(clippy::too_many_arguments)]
fn drawer_box(x: &mut Exploded, s: &Spec, inside: i64, depth: i64, bh: i64, t: i64, tb: i64, o: [i64; 3], motion: Motion) {
    use Axis::*;
    let l = ((depth - 10) / 50 * 50).clamp(250, 600);
    if depth < 260 {
        x.warn(format!("Lòng tủ sâu {depth} mm không đủ cho ray ngăn kéo 250 mm"));
    }
    let bw = inside - SLIDE_CLEARANCE;
    let (bottom, tbot) = if s.back.is_empty() { (&s.carcass, t) } else { (&s.back, tb) };
    let (px, y, z) = (o[0] + SLIDE_CLEARANCE / 2, o[1], o[2] + depth - l);
    let place = |o, l, w| At { motion, ..at(o, l, w, Role::Carcass) };
    for sx in [px, px + bw - t] {
        x.put("Thành ngăn kéo", &s.carcass, t, l, bh, &s.edge, (1, 0), place([sx, y, z], Z, Y));
    }
    for sz in [z, z + l - t] {
        x.put("Đầu ngăn kéo", &s.carcass, t, bw - 2 * t, bh, &s.edge, (1, 0), place([px + t, y, sz], X, Y));
    }
    x.put("Đáy ngăn kéo", bottom, tbot, l, bw, "", (0, 0), place([px, y - tbot, z], Z, X));
    x.hw(&s.slide, 1);
}

#[derive(Clone, Debug)]
pub struct CostLine {
    pub group: &'static str,
    pub label: String,
    pub detail: String,
    pub amount: i64,
}

/// Giá vốn của MỘT chiếc.
#[derive(Clone, Debug, Default)]
pub struct Cost {
    pub lines: Vec<CostLine>,
    pub direct: i64,
    pub overhead: i64,
    pub total: i64,
}

const M2: i64 = 1_000_000;

fn pct(p: Decimal) -> Decimal {
    p / Decimal::ONE_HUNDRED
}

pub fn m2(area_mm2: i64) -> Decimal {
    Decimal::from(area_mm2) / Decimal::from(M2)
}

pub fn cost_of(x: &Exploded, book: &PriceBook) -> Cost {
    let r = &book.rates;
    let mut c = Cost::default();
    let mut add = |group, label: String, detail: String, v: Decimal| {
        let amount = to_vnd(v);
        if amount != 0 {
            c.lines.push(CostLine { group, label, detail, amount });
        }
    };

    let mut area: BTreeMap<&str, i64> = BTreeMap::new();
    let mut edges: BTreeMap<&str, i64> = BTreeMap::new();
    for p in &x.parts {
        *area.entry(&p.board).or_default() += p.area_mm2();
        if p.edge_mm() > 0 && book.board(&p.board).is_some_and(|b| !b.by_area) {
            *edges.entry(&p.edge).or_default() += p.edge_mm();
        }
    }
    let (mut cut_area, mut all_area) = (0, 0);
    for b in &book.boards {
        let Some(&a) = area.get(b.id.as_str()) else { continue };
        all_area += a;
        if b.by_area {
            add("Vật liệu", b.name.clone(), format!("{} m²", fmt_fixed(m2(a), 2)), m2(a) * Decimal::from(b.price));
        } else {
            cut_area += a;
            let sheet = Decimal::from((b.sheet_l * b.sheet_w).max(1));
            let sheets = Decimal::from(a) * (Decimal::ONE + pct(r.waste_pct)) / sheet;
            let detail = format!("{} m² + {}% hao hụt = {} tấm", fmt_fixed(m2(a), 2), fmt_dec(r.waste_pct), fmt_fixed(sheets, 2));
            add("Vật liệu", b.name.clone(), detail, sheets * Decimal::from(b.price));
        }
    }
    let mut edge_mm = 0;
    for e in &book.edges {
        let Some(&mm) = edges.get(e.id.as_str()) else { continue };
        edge_mm += mm;
        let m = Decimal::from(mm) / Decimal::ONE_THOUSAND * (Decimal::ONE + pct(r.edge_waste_pct));
        add("Vật liệu", e.name.clone(), format!("{} m (gồm {}% hao hụt)", fmt_fixed(m, 1), fmt_dec(r.edge_waste_pct)), m * Decimal::from(e.price));
    }
    for (id, q) in &x.hardware {
        if let Some(h) = book.hw(id) {
            add("Phụ kiện", h.name.clone(), format!("{q} {} × {}", h.unit, fmt_money(h.price)), Decimal::from(q * h.price));
        }
    }
    let (cut, all) = (m2(cut_area), m2(all_area));
    let per = |m: Decimal, u: &str, rate: i64| format!("{} {u} × {}", fmt_fixed(m, 2), fmt_money(rate));
    add("Phụ kiện", "Vật tư phụ (ốc, vít, keo)".into(), per(cut, "m²", r.aux_per_m2), cut * Decimal::from(r.aux_per_m2));
    let em = Decimal::from(edge_mm) / Decimal::ONE_THOUSAND;
    add("Nhân công", "Cắt, khoan, lắp ráp tại xưởng".into(), per(cut, "m²", r.labor_per_m2), cut * Decimal::from(r.labor_per_m2));
    add("Nhân công", "Chạy máy dán cạnh".into(), per(em, "m", r.edging_per_m), em * Decimal::from(r.edging_per_m));
    add("Nhân công", "Lắp đặt tại công trình".into(), per(all, "m²", r.install_per_m2), all * Decimal::from(r.install_per_m2));

    c.direct = c.lines.iter().map(|l| l.amount).sum();
    c.overhead = to_vnd(Decimal::from(c.direct) * pct(r.overhead_pct));
    c.total = c.direct + c.overhead;
    c
}

/// Giá bán từ giá thành theo cách tính lợi nhuận đã chọn (chưa làm tròn).
pub fn sell_price(cost: Decimal, profit: Decimal, mode: ProfitMode) -> Decimal {
    match mode {
        ProfitMode::Margin => cost / (Decimal::ONE - pct(profit.min(Decimal::from(90)))),
        ProfitMode::Markup => cost * (Decimal::ONE + pct(profit)),
    }
}

/// Khối lượng tính tiền của cả dòng (đã nhân số lượng, đã làm tròn).
pub fn quantity(i: &Item, dp: u32) -> Decimal {
    if let Some(q) = i.qty {
        return round_half_up(q * Decimal::from(i.count), dp);
    }
    let each = match i.unit {
        Unit::Md => Decimal::from(i.w) / Decimal::ONE_THOUSAND,
        Unit::M2 => m2(i.w * i.h),
        Unit::M2Plan => m2(i.w * i.d),
        _ => Decimal::ONE,
    };
    let each = if i.unit.is_measured() && !each.is_zero() { each.max(i.min_qty) } else { each };
    round_half_up(each * Decimal::from(i.count), dp)
}

#[derive(Clone, Debug)]
pub struct ItemCalc {
    pub qty: Decimal,
    pub unit_price: i64,
    pub amount: i64,
    /// Giá vốn cả dòng; `None` khi chưa đủ dữ liệu để tính.
    pub cost_total: Option<i64>,
    /// Đơn giá nên bán để đạt % lợi nhuận mục tiêu.
    pub suggested: Option<i64>,
    pub exploded: Option<Exploded>,
    pub cost: Option<Cost>,
    pub warnings: Vec<String>,
}

impl ItemCalc {
    pub fn profit(&self) -> Option<i64> {
        self.cost_total.map(|c| self.amount - c)
    }
    pub fn margin(&self) -> Option<Decimal> {
        margin_pct(self.amount, self.cost_total?)
    }
}

/// Tỷ suất lãi trên giá bán, %, 1 chữ số lẻ.
pub fn margin_pct(revenue: i64, cost: i64) -> Option<Decimal> {
    (revenue > 0).then(|| round_half_up(Decimal::from(revenue - cost) * Decimal::ONE_HUNDRED / Decimal::from(revenue), 1))
}

pub fn calc_item(i: &Item, book: &PriceBook) -> ItemCalc {
    let r = &book.rates;
    let qty = quantity(i, r.qty_dp);
    let mut warnings = Vec::new();
    if i.unit.is_measured() && qty.is_zero() {
        warnings.push(match i.unit {
            Unit::Md => "Chưa nhập chiều dài".to_string(),
            Unit::M2 => "Cần nhập Dài và Cao để tính m²".to_string(),
            _ => "Cần nhập Dài và Sâu để tính m²".to_string(),
        });
    }

    let (mut exploded, mut cost) = (None, None);
    let cost_total = match i.cost_mode {
        CostMode::None => None,
        CostMode::Manual => (i.manual_cost > 0 && !qty.is_zero()).then(|| to_vnd(qty * Decimal::from(i.manual_cost))),
        CostMode::Spec => {
            let x = explode(&i.spec, i.w, i.d, i.h, book);
            let c = cost_of(&x, book);
            // Thiếu ván hoặc thiếu kích thước thì giá vốn chưa đáng tin: không đưa ra số.
            let complete = !x.parts.is_empty() || !x.hardware.is_empty();
            let missing = x.parts.iter().any(|p| book.board(&p.board).is_none());
            warnings.extend(x.warnings.iter().cloned());
            let total = (complete && !missing && c.total > 0).then_some(c.total * i.count);
            (exploded, cost) = (Some(x), Some(c));
            total
        }
    };
    let profit = i.profit_pct.unwrap_or(r.profit_pct);
    let suggested = cost_total.filter(|_| !qty.is_zero()).map(|c| {
        ceil_to(sell_price(Decimal::from(c) / qty, profit, r.profit_mode), r.price_round)
    });
    let unit_price = match i.price_mode {
        PriceMode::List => i.unit_price,
        PriceMode::Cost => suggested.unwrap_or(0),
    };
    if unit_price == 0 {
        warnings.push(match i.price_mode {
            PriceMode::List => "Chưa có đơn giá".into(),
            PriceMode::Cost => "Chưa có giá vốn nên chưa tính được đơn giá".into(),
        });
    }
    let amount = to_vnd(qty * Decimal::from(unit_price));
    if let Some(m) = cost_total.and_then(|c| margin_pct(amount, c))
        && m < r.min_margin_pct
    {
        warnings.push(if m < Decimal::ZERO { format!("Đang lỗ {}%", fmt_dec(-m)) } else { format!("Lãi {}% thấp hơn mức tối thiểu {}%", fmt_dec(m), fmt_dec(r.min_margin_pct)) });
    }
    ItemCalc { qty, unit_price, amount, cost_total, suggested, exploded, cost, warnings }
}

#[derive(Clone, Debug)]
pub struct QuoteCalc {
    pub items: BTreeMap<u32, ItemCalc>,
    pub sections: BTreeMap<u32, i64>,
    pub subtotal: i64,
    pub discount: i64,
    pub before_vat: i64,
    pub vat: i64,
    pub total: i64,
    pub payments: Vec<i64>,
    /// Tổng giá vốn các dòng đã có giá vốn.
    pub cost: i64,
    /// Số dòng có tiền nhưng chưa có giá vốn (khi > 0 thì chưa kết luận được lãi).
    pub without_cost: usize,
}

impl QuoteCalc {
    /// Lãi sau giảm giá; chỉ có khi mọi dòng đều có giá vốn.
    pub fn profit(&self) -> Option<i64> {
        (self.without_cost == 0 && self.before_vat > 0).then(|| self.before_vat - self.cost)
    }
    pub fn margin(&self) -> Option<Decimal> {
        self.profit()?;
        margin_pct(self.before_vat, self.cost)
    }
}

pub fn calc_quote(q: &Quote) -> QuoteCalc {
    let mut items = BTreeMap::new();
    let mut sections = BTreeMap::new();
    let (mut subtotal, mut cost, mut without_cost) = (0, 0, 0);
    for s in &q.sections {
        let mut sum = 0;
        for i in &s.items {
            let c = calc_item(i, &q.book);
            sum += c.amount;
            cost += c.cost_total.unwrap_or(0);
            without_cost += usize::from(c.cost_total.is_none() && c.amount > 0);
            items.insert(i.id, c);
        }
        sections.insert(s.id, sum);
        subtotal += sum;
    }
    let discount = match q.discount {
        Discount::Percent(p) => to_vnd(Decimal::from(subtotal) * pct(p)),
        Discount::Amount(a) => a,
    }
    .min(subtotal);
    let before_vat = subtotal - discount;
    let vat = q.vat.map_or(0, |r| to_vnd(Decimal::from(before_vat) * pct(r)));
    let total = before_vat + vat;
    QuoteCalc { items, sections, subtotal, discount, before_vat, vat, total, payments: split_payments(total, &q.payments), cost, without_cost }
}

/// Chia tiền theo đợt; đợt cuối nhận phần dư làm tròn để tổng luôn khớp.
/// Nếu tổng tỷ lệ khác 100% thì tính đúng theo tỷ lệ, không tự ép cho khớp.
pub fn split_payments(total: i64, plan: &[Payment]) -> Vec<i64> {
    let mut out: Vec<i64> = plan.iter().map(|p| to_vnd(Decimal::from(total) * pct(p.pct))).collect();
    if plan.iter().map(|p| p.pct).sum::<Decimal>() == Decimal::ONE_HUNDRED {
        let sum: i64 = out.iter().sum();
        if let Some(last) = out.last_mut() {
            *last += total - sum;
        }
    }
    out
}

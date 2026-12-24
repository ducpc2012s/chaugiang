//! Bóc tách chi tiết, tính giá vốn, đơn giá bán và tổng hợp báo giá.
//!
//! Nguyên tắc: mỗi con số in ra đều là số đã làm tròn và là số được dùng cho
//! bước tính kế tiếp, nên khách bấm máy tính từ các số trên giấy sẽ ra đúng
//! thành tiền và tổng cộng.

use crate::cabin::*;
use crate::model::*;
use crate::money::*;
use rust_decimal::Decimal;
use std::collections::BTreeMap;

/// Khe hở quanh cánh / mặt ngăn kéo.
const GAP: i64 = 3;
const DRAWER_BOX_H: i64 = 150;
const INNER_FRONT_H: i64 = 180;
/// Hai bên ray bi chiếm khoảng 13 mm mỗi bên.
const SLIDE_CLEARANCE: i64 = 26;
/// Cánh lùa: hai cánh kề nhau chồng mép bấy nhiêu khi đóng.
const LUA_OVERLAP: i64 = 40;
/// Vùng ray phía trước = hai lớp cánh + khe: 10 mặt trước, 16 giữa hai cánh, 20 tới đồ bên trong.
const LUA_GAPS: [i64; 3] = [10, 16, 20];
/// Ray trên, ray dưới và khe nâng cánh chiếm chiều cao lọt lòng.
const LUA_TRACK: i64 = 40;

/// Suốt treo áo và tay nâng cánh trong bảng giá mẫu.
pub const ROD: &str = "treo-ao";
pub const LIFT: &str = "tay-nang";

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
    /// Tấm chữ L: phần khoét ở một góc, đo theo chiều dài và chiều rộng. Hai cạnh khoét được dán nẹp.
    pub notch: [i64; 2],
}

impl Part {
    pub fn area_mm2(&self) -> i64 {
        self.l * self.w * self.qty
    }
    pub fn edge_mm(&self) -> i64 {
        (self.l * self.edge_l + self.w * self.edge_w + self.notch[0] + self.notch[1]) * self.qty
    }
    /// Cạnh dán nẹp, ghi cho thợ.
    pub fn edge_note(&self) -> String {
        match (self.edge_mm(), self.notch) {
            (0, _) => "—".into(),
            (_, [0, 0]) => format!("{} dài, {} ngắn", self.edge_l, self.edge_w),
            _ => "2 cạnh khoét".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    pub const ALL: [Axis; 3] = [Axis::X, Axis::Y, Axis::Z];
}

/// Một tấm ván thật kèm chỗ đứng trong tủ: hệ liên kết, lỗ khoan và bản vẽ sản xuất dựng từ đây.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub name: String,
    pub board: String,
    pub edge: String,
    /// Dài (theo vân), rộng, dày thành phẩm.
    pub size: [i64; 3],
    /// Góc gốc và trục của chiều dài, chiều rộng; `None` = chi tiết tự khai, không có chỗ trong hình.
    pub place: Option<([i64; 3], Axis, Axis)>,
    pub role: Role,
    pub motion: Motion,
    /// Cạnh dán nẹp: hai cạnh dài (phía gốc, phía xa theo chiều rộng), hai cạnh ngắn (gốc, xa theo chiều dài).
    pub band: [bool; 4],
    /// Khoét góc phía xa của cả hai chiều.
    pub notch: [i64; 2],
    pub qty: i64,
    /// Thùng thứ mấy: chỉ các tấm cùng một thùng mới ghép với nhau.
    pub unit: usize,
}

impl Panel {
    /// Hộp bao trong tủ: góc gốc và ba cạnh.
    pub fn frame(&self) -> Option<([i64; 3], [i64; 3])> {
        let (o, l, w) = self.place?;
        Some((o, Axis::ALL.map(|a| if a == l { self.size[0] } else if a == w { self.size[1] } else { self.size[2] })))
    }
}

/// Chuyển động khi "mở cánh" trong hình 3D.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Fixed,
    /// Cánh quay quanh trục đứng tại x; `true` thứ nhất = bản lề bên trái, thứ hai = chỉ mở tới 90°.
    Swing(i64, bool, bool),
    /// Ngăn kéo trượt ra phía trước.
    Slide(i64),
    /// Cánh lùa trượt ngang.
    Shift(i64),
    /// Cánh thứ hai của tủ góc: gập tại `1` vào cánh thứ nhất có bản lề ở `0`.
    Fold(i64, i64),
    /// Cánh nâng: lật lên quanh cạnh trên ở cao độ `0`, mặt sau cánh ở `1`.
    Lift(i64, i64),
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
    pub panels: Vec<Panel>,
    unit: usize,
    units: usize,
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
        self.add(Part { name: name.into(), board: board.into(), l, w, qty, edge: edge.into(), edge_l, edge_w, front, notch: [0, 0] });
    }
    fn open_unit(&mut self) {
        self.units += 1;
        self.unit = self.units;
    }
    /// Chi tiết giống hệt nhau thì cộng dồn số lượng.
    fn add(&mut self, p: Part) {
        match self.parts.iter_mut().find(|q| Part { qty: p.qty, ..(**q).clone() } == p) {
            Some(q) => q.qty += p.qty,
            None => self.parts.push(p),
        }
    }
    /// Tấm nằm ngang hình chữ L: phủ `0..x` × `0..z` tính từ `o`, khoét góc phía trước từ `cx`, `cz`.
    /// Vừa khổ tấm thì cắt liền một tấm rồi khoét, lớn quá thì ghép hai tấm.
    #[allow(clippy::too_many_arguments)]
    fn put_l(&mut self, name: &str, board: &str, t: i64, [x, z]: [i64; 2], [cx, cz]: [i64; 2], edge: &str, o: [i64; 3], book: &PriceBook) {
        use Axis::*;
        let along_x = x >= z;
        let (l, w) = if along_x { (x, z) } else { (z, x) };
        let max_w = book.board(board).filter(|b| !b.by_area).map_or(i64::MAX, |b| b.sheet_w - 2 * book.rates.trim);
        let a = if along_x { X } else { Z };
        let front = [o[0], o[1], o[2] + cz];
        if w > max_w {
            self.warn(format!("Tủ góc có cả hai cạnh lớn hơn khổ tấm {max_w} mm nên {} phải ghép hai tấm, cần đố đỡ dưới mối ghép", name.to_lowercase()));
            self.put(&format!("{name} (tấm chính)"), board, t, x, cz, edge, (0, 0), at(o, X, Z, Role::Carcass));
            self.put(&format!("{name} (tấm nối)"), board, t, z - cz, cx, edge, (1, 0), at(front, Z, X, Role::Carcass));
            return;
        }
        let notch = if along_x { [x - cx, z - cz] } else { [z - cz, x - cx] };
        self.add(Part { name: format!("{name}, khoét góc {}×{}", notch[0], notch[1]), board: board.into(), l, w, qty: 1, edge: edge.into(), edge_l: 0, edge_w: 0, front: false, notch });
        self.panels.push(Panel {
            name: name.into(), board: board.into(), edge: edge.into(), size: [l, w, t.max(1)], place: Some((o, a, if along_x { Z } else { X })),
            role: Role::Carcass, motion: Motion::Fixed, band: [false; 4], notch, qty: 1, unit: self.unit,
        });
        for (o, d) in [(o, [x, t.max(1), cz]), (front, [cx, t.max(1), z - cz])] {
            self.placed.push(Placed { role: Role::Carcass, board: board.into(), o, d, grain: a, motion: Motion::Fixed });
        }
    }
    /// Thêm một tấm vào bảng cắt và đồng thời đặt nó vào hình 3D.
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, name: &str, board: &str, t: i64, l: i64, w: i64, edge: &str, (el, ew): (i64, i64), a: At) {
        self.part(name, board, l, w, 1, edge, el, ew, a.role == Role::Front);
        if l <= 0 || w <= 0 {
            return;
        }
        // Dán một cạnh dài thì dán cạnh nhìn thấy: phía trước, phía trên; len chân dán cạnh sát sàn.
        let low = name == "Len chân";
        self.panels.push(Panel {
            name: name.into(), board: board.into(), edge: edge.into(), size: [l, w, t.max(1)], place: Some((a.o, a.l, a.w)),
            role: a.role, motion: a.motion, band: [el > 1 || (el == 1 && low), el > 1 || (el == 1 && !low), ew > 0, ew > 1], notch: [0, 0], qty: 1, unit: self.unit,
        });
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

fn div_ceil(a: i64, b: i64) -> i64 {
    (a + b - 1) / b
}

pub fn explode(s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) -> Exploded {
    let mut x = Exploded::default();
    match s.shape {
        Shape::Box => explode_box(&mut x, s, w, d, h, book),
        Shape::Corner => explode_corner(&mut x, s, w, d, h, book),
        Shape::Flat => explode_flat(&mut x, s, w, h, book),
        Shape::Bed => explode_bed(&mut x, s, w, d, h, book),
        Shape::Desk => explode_desk(&mut x, s, w, d, h, book),
        Shape::Free => {}
    }
    for p in &s.parts {
        let front = p.board == s.front;
        x.part(&p.name, &p.board, p.l, p.w, p.qty, &s.edge, p.edge_l, p.edge_w, front);
        if p.l > 0 && p.w > 0 && p.qty > 0 {
            x.panels.push(Panel {
                name: p.name.clone(), board: p.board.clone(), edge: s.edge.clone(), size: [p.l, p.w, book.board(&p.board).map_or(0, |b| b.thickness).max(1)], place: None,
                role: if front { Role::Front } else { Role::Carcass }, motion: Motion::Fixed, band: [p.edge_l > 1, p.edge_l > 0, p.edge_w > 0, p.edge_w > 1], notch: [0, 0], qty: p.qty, unit: 0,
            });
        }
    }
    // Khoang tự chia đếm suốt treo áo theo từng ô nên bỏ số khai chung của mẫu.
    let rods = s.shape == Shape::Box && !s.slides() && !s.cabins.is_empty();
    for e in s.extras.iter().filter(|e| !(rods && e.hw == ROD)) {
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
    if w <= 0 || d <= 0 || h <= 0 {
        x.warn("Thùng tủ cần nhập đủ Dài, Sâu, Cao");
        return;
    }
    let thick = |id: &str| book.board(id).map_or(0, |b| b.thickness);
    // Số cánh lùa; 0 = cánh mở. Hai ray thì phải từ hai cánh trở lên.
    let lua = if s.slides() && !s.front.is_empty() { s.sliding.max(2) } else { 0 };
    let lay = if lua > 0 {
        if s.drawer_modules + s.open_modules > 0 {
            x.warn("Tủ cánh lùa không có khoang ngăn kéo ngoài hay khoang hở; muốn có ngăn kéo thì dùng ngăn kéo âm");
        }
        // Mỗi cánh che trọn một hoặc vài khoang, để vách ngăn nằm sau chỗ hai cánh chồng nhau.
        let n = if s.modules > 0 { s.modules } else { lua * div_ceil(w, lua * (MAX_MODULE + 20)) };
        layout(&Spec { modules: n, drawer_modules: 0, open_modules: 0, inner_drawers: 0, cabins: vec![], ends: Default::default(), ..s.clone() }, w, h)
    } else {
        layout(s, w, h)
    };
    lay.notes.iter().for_each(|n| x.warn(n.clone()));
    if lay.bays.is_empty() {
        return;
    }
    // Đầu tủ giáp dãy vuông góc: nẹp bù và mặt góc khuất nằm cùng mặt phẳng với cánh.
    let ends = if lua > 0 { Default::default() } else { s.ends };
    // Kệ hở không có ván cánh thì mặt ngoài làm bằng ván thùng.
    let (pb, pe) = if s.front.is_empty() { (s.carcass.as_str(), s.edge.as_str()) } else { (s.front.as_str(), s.front_edge.as_str()) };
    let tp = thick(pb);
    let fronts = lay.bays.iter().filter(|b| !b.cabin.void || b.tiers.len() > 1).flat_map(|b| b.tiers.iter().flatten()).filter(|z| z.zone.kind.has_front());
    let tf = fronts.map(|z| thick(if z.zone.front.is_empty() { &s.front } else { &z.zone.front })).chain(ends.iter().filter(|e| e.lead() > 0).map(|_| tp)).max().unwrap_or(0);
    let (t, tb) = (thick(&s.carcass), thick(&s.back));
    let groove = groove(book, s, tb);
    let zb = groove.map_or(tb, |g| g.0 + tb); // mặt trong của hậu
    let depth = d - tf - zb; // chiều sâu lòng: trừ cánh phía trước, hậu và phần sau rãnh
    if depth < 80 {
        x.warn(format!("Chiều sâu {d} mm quá nhỏ cho thùng tủ"));
        return;
    }
    let (c, e) = (s.carcass.as_str(), s.edge.as_str());
    let zf = zb + depth; // mặt trước của thùng

    // Các khoang nhận được ngăn kéo âm sau cánh lùa, và mặt trước của đồ bên trong.
    let (mut hosts, mut inner) = (vec![], depth);
    let mut y0 = s.plinth;
    for (ti, &th) in lay.tiers.iter().enumerate() {
        let (lower, last) = (ti == 0, ti + 1 == lay.tiers.len());
        if lower && lua > 0 {
            (hosts, inner) = sliding_body(x, s, [w, d, th], y0, lay.bays.len() as i64, lua, book);
        } else {
            for (i, b) in lay.bays.iter().enumerate().filter(|(_, b)| !(lower && b.cabin.void)) {
                let end = |f: fn(&End) -> bool| [i == 0 && f(&ends[0]), i + 1 == lay.bays.len() && f(&ends[1])];
                cabin_box(x, s, b, &CabinBox { ti, th, y0, depth, tb, zb, groove, zf, rails: last && s.top_rails, blind: end(|e| e.blind > 0), near: end(|e| e.lead() > 0), book });
            }
            x.unit = 0;
            for (k, end) in ends.iter().enumerate() {
                let place = |at_x: i64| at([if k == 0 { at_x } else { w - at_x }, y0, zf], Axis::Y, Axis::X, Role::Front);
                if end.blind > 0 {
                    let a = place(if k == 0 { 0 } else { end.blind });
                    x.put("Mặt góc khuất", c, t, th, end.blind, e, (0, 1), At { role: Role::Carcass, ..a });
                }
                if end.filler > 0 {
                    x.put("Nẹp bù", pb, tp, th, end.filler, pe, (2, 2), place(if k == 0 { end.blind } else { end.lead() }));
                }
            }
        }
        x.unit = 0;
        // Hồi che dày thêm mặt ngoài, phủ cả phần chân ở thùng dưới. Đầu giáp dãy vuông góc thì không cần.
        let foot = if lower { s.plinth } else { 0 };
        let sides: Vec<i64> = (0..2).filter(|k| !ends[*k as usize].joined()).collect();
        for k in 0..if sides.is_empty() { 0 } else { s.end_panels } {
            let (side, nth) = (sides[k as usize % sides.len()], k / sides.len() as i64);
            let px = if side == 0 { -tp * (nth + 1) } else { w + tp * nth };
            x.put("Tấm che hồi", pb, tp, th + foot, d, pe, (2, 2), at([px, y0 - foot, 0], Axis::Y, Axis::Z, Role::Front));
        }
        y0 += th;
    }

    // Ngăn kéo âm sau cánh lùa: chia lần lượt vào các khoang mở thông.
    if lua > 0 && s.inner_drawers > 0 {
        if hosts.is_empty() {
            x.warn("Không khoang nào mở thông sau cánh lùa nên ngăn kéo âm không kéo ra được; hãy đặt số khoang bằng số cánh");
        }
        for (k, host) in hosts.iter().enumerate() {
            x.unit = 1;
            let count = (s.inner_drawers + hosts.len() as i64 - 1 - k as i64) / hosts.len() as i64;
            inner_drawers(x, s, *host, s.plinth + t, count, inner, t, (tb, zb));
        }
    }
    x.unit = 0;
    if s.plinth > 0 {
        let front = if lua > 0 { d } else { zf };
        let z = (front - 60).max(tb);
        let mut toe = |x0: i64, len: i64| x.put("Len chân", c, t, len, s.plinth, e, (1, 0), at([x0, 0, z], Axis::X, Axis::Y, Role::Carcass));
        if lua > 0 {
            // Thùng cánh lùa liền một khối thì len chân cũng để dài hết khổ tấm.
            let mut x0 = 0;
            for len in split_even(w, div_ceil(w, book.board(c).map_or(i64::MAX, |b| b.sheet_l - 2 * book.rates.trim).max(1))) {
                toe(x0, len);
                x0 += len;
            }
        } else {
            // Đầu đâm vào dãy vuông góc: len chân chạy tới tận len chân của dãy kia.
            let past = |k: usize| if ends[k].butt { d - z } else { 0 };
            for (i, b) in lay.bays.iter().enumerate().filter(|(_, b)| !b.cabin.void) {
                let a = if i == 0 { -past(0) } else { b.bx };
                let z = if i + 1 == lay.bays.len() { w + past(1) } else { b.bx + b.bw };
                toe(a, z - a);
            }
        }
    }
    x.hw(&s.leg, lay.bays.iter().filter(|b| !b.cabin.void).map(|b| if b.bw > b.w && b.bw > 1000 { 6 } else { 4 }).sum());
}

/// Thông số chung khi đóng một thùng của một khoang.
struct CabinBox<'a> {
    ti: usize,
    th: i64,
    y0: i64,
    /// Chiều sâu lòng, tính từ mặt trong của hậu `zb` tới mặt trước thùng `zf`.
    depth: i64,
    tb: i64,
    zb: i64,
    groove: Option<(i64, i64)>,
    zf: i64,
    rails: bool,
    /// Góc khuất nằm bên trái, bên phải của khoang.
    blind: [bool; 2],
    /// Cạnh trái, cạnh phải của khoang giáp dãy tủ vuông góc.
    near: [bool; 2],
    book: &'a PriceBook,
}

/// Một thùng của một khoang: hồi, đáy, nóc, hậu, rồi từng ô mặt trước.
fn cabin_box(x: &mut Exploded, s: &Spec, b: &Bay, k: &CabinBox) {
    use Axis::*;
    let thick = |id: &str| k.book.board(id).map_or(0, |b| b.thickness);
    let (t, c, e, fe) = (thick(&s.carcass), s.carcass.as_str(), s.edge.as_str(), s.front_edge.as_str());
    x.open_unit();
    let CabinBox { th, y0, depth, tb, zb, zf, .. } = *k;
    // Hồi, đáy, nóc: hậu ốp thì bắt đầu sau hậu, hậu lùa rãnh thì chạy hết chiều sâu.
    let zo = if k.groove.is_some() { 0 } else { tb };
    let full = zf - zo;
    let band = if s.band_all { (2, 2) } else { (1, 0) };
    let (x0, mw, wi) = (b.x, b.w, b.bw - 2 * t);
    let lower = k.ti == 0;
    for px in [b.bx, b.bx + b.bw - t] {
        x.put("Hồi tủ", c, t, th, full, e, band, at([px, y0, zo], Y, Z, Role::Carcass));
    }
    if k.rails {
        x.put("Đáy tủ", c, t, wi, full, e, band, at([b.bx + t, y0, zo], X, Z, Role::Carcass));
        for z in [zb, zf - 100] {
            x.put("Giằng nóc", c, t, wi, 100, e, band, at([b.bx + t, y0 + th - t, z], X, Z, Role::Carcass));
        }
    } else {
        for y in [y0, y0 + th - t] {
            x.put("Đáy / nóc tủ", c, t, wi, full, e, band, at([b.bx + t, y, zo], X, Z, Role::Carcass));
        }
    }
    if let Some((gz, gd)) = k.groove {
        // Nóc là thanh giằng thì hậu luồn từ trên xuống, chạy tới mép trên thùng.
        let hi = if k.rails { th } else { th - t + gd };
        x.put("Hậu tủ", &s.back, tb, hi - t + gd, wi + 2 * gd, "", (0, 0), at([b.bx + t - gd, y0 + t - gd, gz], Y, X, Role::Back));
    } else if !s.back.is_empty() {
        x.put("Hậu tủ", &s.back, tb, th, b.bw, "", (0, 0), at([b.bx, y0, 0], Y, X, Role::Back));
    }
    let slots = &b.tiers[k.ti];
    let swing = |px: i64, dw: i64, left: bool| {
        // Cánh có bản lề sát dãy vuông góc chỉ mở tới 90° để không đập vào dãy kia.
        let near = if left { k.near[0] && px <= x0 + 1 } else { k.near[1] && px + dw + GAP >= x0 + mw };
        Motion::Swing(if left { px } else { px + dw }, left, near)
    };
    for (n, slot) in slots.iter().enumerate() {
        let (z, zh, zy) = (&slot.zone, slot.h, s.plinth + slot.y);
        // Lòng ô: giữa hai vách ngang, hoặc đáy / nóc thùng.
        let split = |a: &Slot, b: &Slot| !(a.zone.kind == ZoneKind::Drawer && b.zone.kind == ZoneKind::Drawer);
        let top = if n == 0 { y0 + th - t } else { zy + zh - t / 2 };
        let base = if n + 1 == slots.len() { y0 + t } else { zy - t / 2 + t };
        if n + 1 < slots.len() && split(slot, &slots[n + 1]) {
            x.put("Vách ngang", c, t, wi, depth, e, band, at([b.bx + t, zy - t / 2, zb], X, Z, Role::Carcass));
        }
        // Ngăn kéo cạnh góc khuất cần một vách đứng ở mép cánh để bắt ray.
        let walls = k.blind[0] || k.blind[1];
        let ix = if k.blind[0] { x0 } else { b.bx } + t;
        let iw = if k.blind[1] { x0 + mw } else { b.bx + b.bw } - t - ix;
        let guard = |x: &mut Exploded, hi: i64| {
            for px in [(k.blind[0], x0), (k.blind[1], x0 + mw - t)].into_iter().filter(|p| p.0).map(|p| p.1) {
                x.put("Vách ngăn góc", c, t, hi, depth, e, band, at([px, base, zb], Y, Z, Role::Carcass));
            }
        };
        if matches!(z.kind, ZoneKind::Door | ZoneKind::Open | ZoneKind::Lift) {
            // Ngăn kéo âm nằm dưới cùng của ô; đợt chia phần còn lại.
            let floor = base + level(z.inner);
            if top - floor < 0 {
                x.warn(format!("Khoang cao {th} mm không đủ chỗ cho {} ngăn kéo âm", z.inner));
            }
            if z.inner > 0 {
                if walls {
                    guard(x, level(z.inner));
                }
                inner_drawers(x, s, (ix, iw), base, z.inner, depth, t, (tb, zb));
            }
            let shelves = if z.rod && top - floor < 900 { 0 } else { z.shelves };
            for y in shelf_levels(shelves, z.rod, z.inner > 0, floor, top) {
                x.put("Đợt", c, t, wi, depth - 20, e, band, at([b.bx + t, y, zb], X, Z, Role::Carcass));
            }
            if z.rod {
                x.show(Role::Rod, [b.bx + t, top - if shelves > 0 { 420 } else { 70 }, zb + depth / 2 - 12], [wi, 25, 25], Motion::Fixed);
                if !s.cabins.is_empty() && k.book.hw(ROD).is_some() {
                    x.hw(ROD, 1);
                }
            }
            if shelves > 0 && wi > if walls { 1250 } else { 900 } {
                x.warn(format!("Đợt dài {wi} mm dễ võng, nên chia thêm khoang"));
            }
        }
        let f = if z.front.is_empty() { s.front.as_str() } else { z.front.as_str() };
        let tf = thick(f);
        let handle = !s.handle.is_empty();
        match z.kind {
            ZoneKind::Open | ZoneKind::Device => {}
            ZoneKind::Fixed => x.put("Mặt giả", f, tf, zh - GAP, mw - GAP, fe, (2, 2), at([x0 + 1, zy + 1, zf], Y, X, Role::Front)),
            ZoneKind::Drawer => {
                let nd = z.n.max(1);
                let fh = zh / nd - GAP;
                if fh < 90 {
                    x.warn(format!("Mặt ngăn kéo chỉ cao {fh} mm, nên bớt số ngăn"));
                }
                if walls {
                    guard(x, top - base);
                }
                let slide = Motion::Slide((depth * 7 / 10).min(420));
                for j in 0..nd {
                    let y = zy + j * (zh / nd) + 1;
                    x.put("Mặt ngăn kéo", f, tf, fh, mw - GAP, fe, (2, 2), At { motion: slide, ..at([x0 + 1, y, zf], Y, X, Role::Front) });
                    if handle {
                        let hl = 160.min(mw / 2);
                        x.show(Role::Handle, [x0 + (mw - hl) / 2, y + fh - 45.min(fh / 2), zf + tf], [hl, 12, 24], slide);
                    }
                    // Hộp ngăn kéo nằm trên đáy tủ và dưới nóc hoặc giằng nóc.
                    let oy = (y + 22).max(base + tb + 4);
                    let mut bh = (fh - 40).clamp(60, DRAWER_BOX_H);
                    if !s.cabins.is_empty() {
                        bh = bh.min((top - oy - 4).max(60));
                    }
                    drawer_box(x, s, iw, depth, bh, t, tb, [ix, oy, zb], slide);
                }
                x.hw(&s.handle, nd);
            }
            ZoneKind::Lift => {
                let (dw, dh) = (mw - GAP, zh - GAP);
                let lift = Motion::Lift(zy + 1 + dh, zf);
                x.put("Cánh nâng", f, tf, dh, dw, fe, (2, 2), At { motion: lift, ..at([x0 + 1, zy + 1, zf], Y, X, Role::Front) });
                if handle {
                    let hl = 160.min(mw / 2);
                    x.show(Role::Handle, [x0 + (mw - hl) / 2, zy + 33.min(dh / 2), zf + tf], [hl, 12, 24], lift);
                }
                x.hw(&s.hinge, hinges_for(dw));
                x.hw(LIFT, 1);
                x.hw(&s.handle, 1);
                if dw > 1200 || dh > 600 {
                    x.warn(format!("Cánh nâng {dw}×{dh} mm quá lớn, nên rộng ≤ 1.200 và cao ≤ 600 mm"));
                }
            }
            ZoneKind::Door => {
                let nd = if z.n > 0 { z.n } else { 1 + i64::from(mw > 600) };
                let (dw, dh) = ((mw - GAP * nd) / nd, zh - GAP);
                for j in 0..nd {
                    // Cánh đơn cạnh góc thì bản lề nằm phía xa góc, để thò tay vào góc và không vướng dãy kia.
                    let left = match (nd, z.side) {
                        (1, 1) => true,
                        (1, 2) => false,
                        (1, _) => !k.near[0],
                        _ => j % 2 == 0,
                    };
                    let px = x0 + 1 + j * (dw + GAP);
                    let motion = swing(px, dw, left);
                    x.put("Cánh tủ", f, tf, dh, dw, fe, (2, 2), At { motion, ..at([px, zy + 1, zf], Y, X, Role::Front) });
                    if handle {
                        let hl = 160.min(dh / 2);
                        // Tủ cao: tay nắm ngang tầm tay; tủ dưới: gần mép trên; tủ treo, ô trên cao: gần mép dưới.
                        let hy = if !lower || (n + 1 < slots.len() && zy > 1100) { zy + 50 } else if zh > 1300 { (1000 - hl / 2).max(zy + 50) } else if s.plinth > 0 { zy + dh - hl - 50 } else { zy + 50 };
                        x.show(Role::Handle, [if left { px + dw - 45 } else { px + 33 }, hy, zf + tf], [12, hl, 24], motion);
                    }
                }
                x.hw(&s.hinge, nd * hinges_for(dh));
                x.hw(&s.handle, nd);
                if dw > 600 {
                    x.warn(format!("Cánh rộng {dw} mm dễ xệ/cong, nên ≤ 600 mm"));
                }
            }
        }
    }
}

/// Các ngăn kéo âm xếp từ `base` lên, trong lòng `(mép trái, bề rộng)`.
#[allow(clippy::too_many_arguments)]
fn inner_drawers(x: &mut Exploded, s: &Spec, (px, wi): (i64, i64), base: i64, count: i64, inner: i64, t: i64, (tb, zb): (i64, i64)) {
    for k in 0..count {
        let y = base + level(k) + 2;
        x.put("Mặt ngăn kéo âm", &s.carcass, t, wi - 2 * GAP, INNER_FRONT_H, &s.edge, (2, 2), at([px + GAP, y, zb + inner - t], Axis::X, Axis::Y, Role::Carcass));
        drawer_box(x, s, wi, inner - t, DRAWER_BOX_H, t, tb, [px, y + 12, zb], Motion::Fixed);
    }
}

/// Chiều cao `n` tầng ngăn kéo âm.
fn level(n: i64) -> i64 {
    n * (INNER_FRONT_H + GAP)
}

/// Cao độ các đợt giữa `base` và mặt dưới nóc. Khoang treo áo: một đợt trên cùng, còn lại dồn xuống dưới:
/// đậy ngay trên ngăn kéo âm nếu có, không thì cách đáy một ngăn để đồ.
fn shelf_levels(n: i64, hanging: bool, drawers: bool, base: i64, top: i64) -> Vec<i64> {
    let low = base + if drawers || top - base < 1300 { 4 } else { 304 };
    (0..n).map(|k| match (hanging, k) {
        (true, 0) => top - 350,
        (true, 1) => low,
        (true, _) => low + 300,
        _ => base + (top - base) * (k + 1) / (n + 1),
    }).collect()
}

/// Thùng cánh lùa: một thùng liền có vách ngăn lùi vào, hai lớp cánh chạy lọt lòng trên hai ray.
/// Trả về các khoang đặt được ngăn kéo âm (đã trừ vách đệm) và chiều sâu lòng phía sau cánh.
fn sliding_body(x: &mut Exploded, s: &Spec, [w, d, th]: [i64; 3], y0: i64, n: i64, m: i64, book: &PriceBook) -> (Vec<(i64, i64)>, i64) {
    use Axis::*;
    let thick = |id: &str| book.board(id).map_or(0, |b| b.thickness);
    let (t, tf, tb) = (thick(&s.carcass), thick(&s.front), thick(&s.back));
    let (c, e) = (s.carcass.as_str(), s.edge.as_str());
    let band = if s.band_all { (2, 2) } else { (1, 0) };
    let groove = groove(book, s, tb);
    let (zb, zo) = groove.map_or((tb, tb), |g| (g.0 + tb, 0));
    let body = d - zo;
    let inner = d - zb - 2 * tf - LUA_GAPS.iter().sum::<i64>();
    let (wi, hi) = (w - 2 * t, th - 2 * t);
    let bays = split_even(wi - (n - 1) * t, n);
    if inner < 80 || hi < 300 || bays.iter().any(|b| *b < 100) {
        x.warn(format!("Kích thước {w}×{d}×{th} mm quá nhỏ cho tủ cánh lùa {n} khoang"));
        return (vec![], inner);
    }
    let xs: Vec<i64> = bays.iter().scan(t, |a, b| { let x = *a; *a += b + t; Some(x) }).collect();
    x.open_unit();
    // Mép chia đáy, nóc và hậu nằm giữa vách ngăn.
    let cut = |k: usize, lo: i64, hi: i64| if k == 0 { lo } else if k == bays.len() { hi } else { xs[k] - t + t / 2 };

    for px in [0, w - t] {
        x.put("Hồi tủ", c, t, th, body, e, band, at([px, y0, zo], Y, Z, Role::Carcass));
    }
    let max_l = book.board(c).map_or(i64::MAX, |b| b.sheet_l - 2 * book.rates.trim);
    let mut k = 0;
    for run in split_even(n, div_ceil(wi, max_l).clamp(1, n)) {
        let (a, b) = (cut(k, t, w - t), cut(k + run as usize, t, w - t));
        for y in [y0, y0 + th - t] {
            x.put("Đáy / nóc tủ", c, t, b - a, body, e, band, at([a, y, zo], X, Z, Role::Carcass));
        }
        k += run as usize;
    }
    for px in &xs[1..] {
        x.put("Vách ngăn", c, t, hi, inner, e, band, at([px - t, y0 + t, zb], Y, Z, Role::Carcass));
    }
    if let Some((gz, gd)) = groove {
        for k in 0..bays.len() {
            let (a, b) = (cut(k, t - gd, w - t + gd), cut(k + 1, t - gd, w - t + gd));
            x.put("Hậu tủ", &s.back, tb, hi + 2 * gd, b - a, "", (0, 0), at([a, y0 + t - gd, gz], Y, X, Role::Back));
        }
    } else if !s.back.is_empty() {
        for k in 0..bays.len() {
            let (a, b) = (cut(k, 0, w), cut(k + 1, 0, w));
            x.put("Hậu tủ", &s.back, tb, th, b - a, "", (0, 0), at([a, y0, 0], Y, X, Role::Back));
        }
    }

    // Cánh: `k` cánh chồng mép nhau phủ kín lòng tủ, cánh chẵn chạy ray ngoài.
    let (dw, dh) = ((wi + (m - 1) * LUA_OVERLAP) / m, hi - LUA_TRACK);
    let left = |k: i64| if k + 1 == m { wi - dw } else { k * (dw - LUA_OVERLAP) };
    for k in 0..m {
        let shift = match k {
            1 => left(0) - left(1),
            k if m > 3 && k == m - 2 => left(m - 1) - left(k),
            _ => 0,
        };
        let motion = if shift == 0 { Motion::Fixed } else { Motion::Shift(shift) };
        let z = d - LUA_GAPS[0] - tf - if k % 2 == 0 { 0 } else { LUA_GAPS[1] + tf };
        let px = t + left(k);
        x.put("Cánh lùa", &s.front, tf, dh, dw, &s.front_edge, (2, 2), At { motion, ..at([px, y0 + t + 15, z], Y, X, Role::Front) });
        if !s.handle.is_empty() {
            // Tay nắm âm ở mép ngoài cánh, không vướng khi hai cánh lướt qua nhau.
            let hx = if k * 2 < m { px + 25 } else { px + dw - 50 };
            x.show(Role::Handle, [hx, y0 + (950 - y0).clamp(60, (dh - 200).max(60)), z + tf], [25, 160.min(dh / 2), 6], motion);
        }
    }
    x.hw(&s.slider, m);
    x.hw(&s.track, div_ceil(2 * wi, 1000));
    x.hw(&s.handle, m);
    if dw > 1200 {
        x.warn(format!("Cánh lùa rộng {dw} mm vượt khổ tấm và quá nặng, nên tăng số cánh"));
    } else if dw < 450 {
        x.warn(format!("Cánh lùa rộng {dw} mm quá hẹp, dễ lật khỏi ray, nên giảm số cánh"));
    }
    if s.slider.is_empty() || s.track.is_empty() {
        x.warn("Chưa chọn bộ cánh lùa và ray cánh lùa nên giá vốn còn thiếu");
    }

    // Phần lòng tủ lộ ra khi đẩy một cánh (hoặc hai cánh giữa) sang bên.
    let clear: Vec<(i64, i64)> = (0..m).map(|k| (k, k)).chain((1..m - 2).map(|k| (k, k + 1)))
        .map(|(a, b)| (if a == 0 { 0 } else { left(a - 1) + dw }, if b + 1 == m { wi } else { left(b + 1) }))
        .map(|(a, b)| (a + t, b + t)).collect();
    // Mép cánh lấn vào khoang vài mm: hai vách đệm đẩy ngăn kéo vào trong để kéo ra không chạm cánh.
    let hosts: Vec<(i64, i64, usize)> = bays.iter().zip(&xs).enumerate()
        .map(|(k, (b, px))| (px + t, b - 2 * t, k))
        .filter(|(px, b, _)| clear.iter().any(|(lo, hi)| px >= lo && px + b <= *hi)).collect();
    let hanging = th > 1700 && s.shelves <= 3;
    for (k, (&b, &px)) in bays.iter().zip(&xs).enumerate() {
        let host = hosts.iter().position(|h| h.2 == k).map_or(0, |at| (s.inner_drawers + hosts.len() as i64 - 1 - at as i64).max(0) / hosts.len() as i64);
        let base = y0 + t + level(host);
        if y0 + th - t < base {
            x.warn(format!("Khoang cao {th} mm không đủ chỗ cho {host} ngăn kéo âm"));
        }
        if host > 0 {
            for sx in [px, px + b - t] {
                x.put("Vách đệm ngăn kéo", c, t, inner, level(host), e, band, at([sx, y0 + t, zb], Z, Y, Role::Carcass));
            }
        }
        for y in shelf_levels(s.shelves, hanging, host > 0, base, y0 + th - t) {
            x.put("Đợt", c, t, b, inner - 20, e, band, at([px, y, zb], X, Z, Role::Carcass));
        }
        if hanging {
            x.show(Role::Rod, [px, y0 + th - t - if s.shelves > 0 { 420 } else { 70 }, zb + inner / 2 - 12], [b, 25, 25], Motion::Fixed);
        }
        if s.shelves > 0 && b > 900 {
            x.warn(format!("Đợt dài {b} mm dễ võng, nên chia thêm khoang"));
        }
    }
    if hanging && inner < 500 {
        x.warn(format!("Lòng tủ sau cánh lùa còn sâu {inner} mm, móc áo dễ cấn cánh, nên làm tủ sâu từ 600 mm"));
    }
    (hosts.into_iter().map(|(a, b, _)| (a, b)).collect(), inner)
}

/// Hậu lùa rãnh: (mặt sau của hậu cách lưng tủ, độ sâu rãnh); `None` = hậu ốp hoặc không có hậu.
fn groove(book: &PriceBook, s: &Spec, tb: i64) -> Option<(i64, i64)> {
    (book.join.back == BackMode::Groove && !s.back.is_empty() && tb > 0).then_some((book.join.groove_in, book.join.groove_d))
}

/// Tủ góc liền khối: chữ L ôm góc tường, lưng ở z = 0 và x = 0, hai nhánh sâu `arm`,
/// hai cánh gập đôi ở góc trong.
fn explode_corner(x: &mut Exploded, s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) {
    use Axis::*;
    let thick = |id: &str| book.board(id).map_or(0, |b| b.thickness);
    let has_front = !s.front.is_empty();
    let (t, tf, tb) = (thick(&s.carcass), if has_front { thick(&s.front) } else { 0 }, thick(&s.back));
    let arm = s.arm_in(w, d).unwrap_or(0);
    let body = arm - tf; // mặt trước thùng của mỗi nhánh
    if h <= 0 || body - tb < 80 || w - arm < 150 || d - arm < 150 {
        x.warn(format!("Tủ góc {w}×{d} mm với thân sâu {arm} mm không đủ chỗ cho cánh, mỗi cạnh phải dài hơn thân tủ ít nhất 150 mm"));
        return;
    }
    if s.drawer_modules + s.inner_drawers + s.sliding > 0 {
        x.warn("Tủ góc liền khối không có ngăn kéo hay cánh lùa");
    }
    let (c, f, e, fe) = (s.carcass.as_str(), s.front.as_str(), s.edge.as_str(), s.front_edge.as_str());
    let band = if s.band_all { (2, 2) } else { (1, 0) };
    // Lòng tủ: từ mặt trong hậu tới mặt trong hai hồi.
    let (lx, lz) = (w - t - tb, d - t - tb);
    let tiers = tiers(s, h);
    let mut y0 = s.plinth;
    for (ti, &th) in tiers.iter().enumerate() {
        let (lower, last) = (ti == 0, ti + 1 == tiers.len());
        x.open_unit();
        x.put("Hồi tủ", c, t, th, body - tb, e, band, at([w - t, y0, tb], Y, Z, Role::Carcass));
        x.put("Hồi tủ", c, t, th, body - tb, e, band, at([tb, y0, d - t], Y, X, Role::Carcass));
        if !s.back.is_empty() {
            x.put("Hậu tủ", &s.back, tb, th, w, "", (0, 0), at([0, y0, 0], Y, X, Role::Back));
            x.put("Hậu tủ", &s.back, tb, th, d - tb, "", (0, 0), at([0, y0, tb], Y, Z, Role::Back));
        }
        let inner = body - tb;
        x.put_l("Đáy góc", c, t, [lx, lz], [inner, inner], e, [tb, y0, tb], book);
        let top = y0 + th - t;
        if last && s.top_rails {
            let mut rail = |l, o, along| x.put("Giằng nóc", c, t, l, 100, e, band, at(o, along, if along == X { Z } else { X }, Role::Carcass));
            rail(lx, [tb, top, tb], X);
            rail(lz - 100, [tb, top, tb + 100], Z);
            rail(lx - 100, [tb + 100, top, body - 100], X);
            rail(d - t - body, [body - 100, top, body], Z);
        } else {
            x.put_l("Nóc góc", c, t, [lx, lz], [inner, inner], e, [tb, top, tb], book);
        }
        if lower {
            let hanging = th > 1700 && s.shelves <= 3 && has_front;
            for y in shelf_levels(s.shelves, hanging, false, y0 + t, top) {
                x.put_l("Đợt góc", c, t, [lx, lz], [inner - 20, inner - 20], e, [tb, y, tb], book);
            }
            if hanging {
                let y = top - if s.shelves > 0 { 420 } else { 70 };
                x.show(Role::Rod, [body, y, tb + inner / 2 - 12], [w - t - body, 25, 25], Motion::Fixed);
                x.show(Role::Rod, [tb + inner / 2 - 12, y, body], [25, 25, d - t - body], Motion::Fixed);
            }
        }
        if has_front {
            // Cánh thứ nhất che luôn góc trong; cánh thứ hai gập vào cánh thứ nhất.
            let (dh, w1, w2) = (th - GAP, w - body - GAP, d - arm - GAP);
            let hinge = w - 2;
            x.put("Cánh góc 1", f, tf, dh, w1, fe, (2, 2), At { motion: Motion::Swing(hinge, false, false), ..at([hinge - w1, y0 + 1, body], Y, X, Role::Front) });
            let fold = Motion::Fold(hinge, arm);
            x.put("Cánh góc 2", f, tf, dh, w2, fe, (2, 2), At { motion: fold, ..at([body, y0 + 1, arm + 1], Y, Z, Role::Front) });
            if !s.handle.is_empty() {
                let hl = 160.min(dh / 2);
                let hy = if !lower { y0 + 50 } else if th > 1300 { (1000 - hl / 2).max(y0 + 50) } else if s.plinth > 0 { y0 + dh - hl - 50 } else { y0 + 50 };
                x.show(Role::Handle, [arm, hy, arm + 1 + w2 - 45], [24, hl, 12], fold);
            }
            x.hw(&s.hinge, hinges_for(dh));
            x.hw(&s.handle, 1);
            for dw in [w1, w2] {
                if dw > 600 {
                    x.warn(format!("Cánh rộng {dw} mm dễ xệ/cong, nên ≤ 600 mm"));
                }
            }
        }
        let foot = if lower { s.plinth } else { 0 };
        let (pb, pe) = if f.is_empty() { (c, e) } else { (f, fe) };
        let tp = thick(pb);
        for k in 0..s.end_panels {
            if k % 2 == 0 {
                x.put("Tấm che hồi", pb, tp, th + foot, arm, pe, (2, 2), at([w + tp * (k / 2), y0 - foot, 0], Y, Z, Role::Front));
            } else {
                x.put("Tấm che hồi", pb, tp, th + foot, arm, pe, (2, 2), at([0, y0 - foot, d + tp * (k / 2)], Y, X, Role::Front));
            }
        }
        y0 += th;
    }
    x.unit = 0;
    if s.plinth > 0 {
        let z = (body - 60).max(tb);
        x.put("Len chân", c, t, w - z, s.plinth, e, (1, 0), at([z, 0, z], X, Y, Role::Carcass));
        x.put("Len chân", c, t, d - z - t, s.plinth, e, (1, 0), at([z, 0, z + t], Z, Y, Role::Carcass));
    }
    x.hw(&s.leg, 5);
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
    // Tủ góc: dài = hai cạnh tường, phần góc chung chỉ tính một lần.
    let run = i.spec.arm_in(i.w, i.d).filter(|_| i.cost_mode == CostMode::Spec).map_or(i.w, |a| i.w + i.d - a);
    let each = match i.unit {
        Unit::Md => Decimal::from(run) / Decimal::ONE_THOUSAND,
        Unit::M2 => m2(run * i.h),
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
            let mut x = explode(&i.spec, i.w, i.d, i.h, book);
            if book.join.count {
                for (id, n) in crate::joinery::drill(&x, book).hardware {
                    x.hw(id, n);
                    if book.hw(id).is_none() {
                        x.warn("Bảng giá thiếu ốc, chốt liên kết nên giá vốn chưa gồm khoản này");
                    }
                }
            }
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

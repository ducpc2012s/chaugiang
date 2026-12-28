//! Bóc tách chi tiết, tính giá vốn, đơn giá bán và tổng hợp báo giá.
//!
//! Nguyên tắc: mỗi con số in ra đều là số đã làm tròn và là số được dùng cho
//! bước tính kế tiếp, nên khách bấm máy tính từ các số trên giấy sẽ ra đúng
//! thành tiền và tổng cộng.

use crate::cabin::*;
use crate::form::*;
use crate::style::*;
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
    /// Mã màu riêng của tấm/ô (rỗng = kế thừa màu cánh/thùng của hạng mục).
    pub color: String,
    /// Tấm chữ L: phần khoét ở một góc, đo theo chiều dài và chiều rộng. Hai cạnh khoét được dán nẹp.
    pub notch: [i64; 2],
    /// Tấm có bo góc, khoét mép: chiều dài nẹp thật của một tấm, mm. `None` = tính theo cạnh thẳng.
    pub trim: Option<i64>,
    /// Đường dao phay khoét của một tấm, mm.
    pub cnc: i64,
    pub style: DoorStyle,
}

impl Part {
    pub fn area_mm2(&self) -> i64 {
        self.l * self.w * self.qty
    }
    pub fn edge_mm(&self) -> i64 {
        self.trim.unwrap_or(self.l * self.edge_l + self.w * self.edge_w + self.notch[0] + self.notch[1]) * self.qty
    }
    /// Cạnh dán nẹp, ghi cho thợ.
    pub fn edge_note(&self) -> String {
        match (self.edge_mm(), self.notch) {
            (0, _) => "—".into(),
            _ if self.trim.is_some() => format!("{} mm, theo bản vẽ", self.edge_mm() / self.qty.max(1)),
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
    pub fn from_u8(v: u8) -> Axis {
        match v {
            0 => Axis::X,
            1 => Axis::Y,
            _ => Axis::Z,
        }
    }
}

/// Một tấm ván thật kèm chỗ đứng trong tủ: hệ liên kết, lỗ khoan và bản vẽ sản xuất dựng từ đây.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub name: String,
    pub board: String,
    pub edge: String,
    /// Mã màu riêng của tấm (rỗng = kế thừa màu cánh/thùng của tủ).
    pub color: String,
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
    pub form: Form,
    pub style: DoorStyle,
    /// Khoá để gắn nét khoét và chỉnh sửa riêng: nơi chứa / tên # số thứ tự.
    pub key: String,
    /// Tấm đặt xiên trong tủ.
    pub tilt: Option<Tilt>,
    /// Ghi chú riêng của tấm cho thợ.
    pub note: String,
}

/// Quay quanh một trục đi qua điểm `at` (hai toạ độ còn lại, theo thứ tự x, y, z), phần trăm độ, chiều thuận theo trục.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tilt {
    pub axis: Axis,
    pub at: [i64; 2],
    pub deg: i64,
}

impl Panel {
    /// Hộp bao trong tủ: góc gốc và ba cạnh. Tấm đặt xiên không có hộp bao vuông góc.
    pub fn frame(&self) -> Option<([i64; 3], [i64; 3])> {
        if self.tilt.is_some() { None } else { self.own_frame() }
    }
    /// Như `frame`, nhưng tấm xiên thì tính trong hệ trục trước khi quay.
    pub fn own_frame(&self) -> Option<([i64; 3], [i64; 3])> {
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
    Knob,
    /// Kính, mây, gương lắp trong khung cánh.
    Insert,
    Led,
    Bottle,
    /// Thanh treo ly.
    Rail,
}

/// Vị trí của một tấm trong hình 3D. Gốc ở góc trái – sau – dưới, x sang phải,
/// y lên trên, z ra phía trước (mm). Kích thước lấy từ chính tấm sẽ cắt, nên
/// hình vẽ và bảng cắt không thể lệch nhau.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub role: Role,
    pub board: String,
    pub color: String,
    pub o: [i64; 3],
    pub d: [i64; 3],
    /// Chiều vân gỗ (chiều dài của tấm khi cắt).
    pub grain: Axis,
    pub motion: Motion,
    /// Tấm thứ mấy trong `panels`; `None` = vật chỉ để nhìn.
    pub panel: Option<usize>,
    pub tilt: Option<Tilt>,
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
    /// Nét khoét khách đặt, theo khoá tấm.
    cuts: BTreeMap<String, Vec<Cut>>,
    /// Chỉnh sửa riêng theo từng tấm (`Panel.key` -> `PanelEdit`).
    panel_edits: BTreeMap<String, PanelEdit>,
    /// Bảng độ dày ván tra nhanh khi tấm đổi loại ván riêng.
    board_thick: BTreeMap<String, i64>,
    /// Màu riêng của ô hiện tại: [màu cánh, màu thùng].
    zone_colors: [String; 2],
    /// Ghi đè tạm cho tấm kế tiếp (dùng cho ExtraPanel).
    next_band: Option<[bool; 4]>,
    next_color: Option<String>,
    next_note: Option<String>,
    /// Khoang, ô đang dựng; và số tấm cùng tên đã dựng trong đó.
    scope: String,
    seen: BTreeMap<String, usize>,
    /// Biên dạng, kiểu cánh, độ nghiêng của tấm sắp đặt.
    next: (Form, DoorStyle, Option<Tilt>),
    /// Tấm sắp đặt dán nẹp đầu xa thay cho đầu gần.
    far: bool,
    /// Tay nắm đã gặp, chờ cộng vào phụ kiện.
    pulls: Vec<String>,
    /// Phụ kiện tính theo mét, cộng dồn mm.
    runs: BTreeMap<String, i64>,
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
        self.add(Part { name: name.into(), board: board.into(), l, w, qty, edge: edge.into(), edge_l, edge_w, front, color: String::new(), notch: [0, 0], trim: None, cnc: 0, style: DoorStyle::Flat });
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
        let (key, cuts) = self.key(name);
        let edit = self.panel_edits.get(&key).cloned();
        if edit.as_ref().is_some_and(|e| e.omit) {
            return;
        }
        let board_s = edit.as_ref().filter(|e| !e.board.is_empty()).map_or(board, |e| e.board.as_str()).to_string();
        let t = if board_s != board { self.board_thick.get(&board_s).copied().unwrap_or(t) } else { t };
        let edge_s = edit.as_ref().filter(|e| !e.edge.is_empty()).map_or(edge, |e| e.edge.as_str()).to_string();
        let color = edit.as_ref().filter(|e| !e.color.is_empty()).map(|e| e.color.clone()).unwrap_or_default();
        let note = edit.as_ref().map(|e| e.note.clone()).unwrap_or_default();
        let shift = edit.as_ref().map_or([0; 3], |e| e.shift);
        let o = [o[0] + shift[0], o[1] + shift[1], o[2] + shift[2]];
        let front = [o[0], o[1], o[2] + cz];
        // Tấm chữ L chỉ nhận lỗ khoét trong lòng, không bo thêm góc.
        let form = self.form(name, l, w, cuts.iter().filter(|c| c.kind.inside()).cloned().collect());
        let form = if form.hits([l * 10, w * 10], [(l - notch[0]) * 10, (w - notch[1]) * 10], [l * 10, w * 10], 0) { Form::default() } else { form };
        let cnc = form.cnc;
        self.add(Part { name: format!("{name}, khoét góc {}×{}", notch[0], notch[1]), board: board_s.clone(), l, w, qty: 1, edge: edge_s.clone(), edge_l: 0, edge_w: 0, front: false, color: color.clone(), notch, trim: None, cnc, style: DoorStyle::Flat });
        self.panels.push(Panel {
            name: name.into(), board: board_s.clone(), edge: edge_s, color: color.clone(), size: [l, w, t.max(1)], place: Some((o, a, if along_x { Z } else { X })),
            role: Role::Carcass, motion: Motion::Fixed, band: [false; 4], notch, qty: 1, unit: self.unit,
            form, style: DoorStyle::Flat, key, tilt: None, note,
        });
        let panel = Some(self.panels.len() - 1);
        for (o, d) in [(o, [x, t.max(1), cz]), (front, [cx, t.max(1), z - cz])] {
            self.placed.push(Placed { role: Role::Carcass, board: board_s.clone(), color: color.clone(), o, d, grain: a, motion: Motion::Fixed, panel, tilt: None });
        }
    }
    /// Thêm một tấm vào bảng cắt và đồng thời đặt nó vào hình 3D.
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, name: &str, board: &str, mut t: i64, mut l: i64, mut w: i64, edge: &str, (el, ew): (i64, i64), a: At) {
        let (mut form, style, tilt) = std::mem::take(&mut self.next);
        let far = std::mem::take(&mut self.far);
        let next_band = std::mem::take(&mut self.next_band);
        let next_color = std::mem::take(&mut self.next_color);
        let next_note = std::mem::take(&mut self.next_note);
        let (key, cuts) = self.key(name);
        let edit = self.panel_edits.get(&key).cloned();
        if edit.as_ref().is_some_and(|e| e.omit) {
            return;
        }
        let mut o = a.o;
        let (mut al, mut aw) = (a.l, a.w);
        // Dán một cạnh dài thì dán cạnh nhìn thấy: phía trước, phía trên; len chân dán cạnh sát sàn.
        let low = name == "Len chân";
        let mut band = next_band.unwrap_or([
            el > 1 || (el == 1 && low),
            el > 1 || (el == 1 && !low),
            if far { ew > 1 } else { ew > 0 },
            if far { ew > 0 } else { ew > 1 },
        ]);
        let mut board_s = board.to_string();
        let mut edge_s = edge.to_string();
        let mut color = next_color.unwrap_or_else(|| match a.role {
            Role::Front => self.zone_colors[0].clone(),
            Role::Carcass => self.zone_colors[1].clone(),
            _ => String::new(),
        });
        let mut note = next_note.unwrap_or_default();
        if let Some(ed) = edit {
            if !ed.board.is_empty() {
                board_s = ed.board;
                if let Some(&nt) = self.board_thick.get(&board_s) {
                    t = nt;
                }
            }
            if !ed.edge.is_empty() {
                edge_s = ed.edge;
            }
            if !ed.color.is_empty() {
                color = ed.color;
            }
            if let Some(b) = ed.band {
                band = b;
            }
            if ed.pad != [0; 4] {
                l += ed.pad[0] + ed.pad[1];
                w += ed.pad[2] + ed.pad[3];
                o[al as usize] -= ed.pad[0];
                o[aw as usize] -= ed.pad[2];
            }
            if ed.shift != [0; 3] {
                o[0] += ed.shift[0];
                o[1] += ed.shift[1];
                o[2] += ed.shift[2];
            }
            if ed.flip_grain {
                std::mem::swap(&mut l, &mut w);
                std::mem::swap(&mut al, &mut aw);
                band = [band[2], band[3], band[0], band[1]];
            }
            if !ed.note.is_empty() {
                note = ed.note;
            }
        }
        let (el, ew) = (i64::from(band[0]) + i64::from(band[1]), i64::from(band[2]) + i64::from(band[3]));
        if l <= 0 || w <= 0 {
            self.part(name, &board_s, l, w, 1, &edge_s, el, ew, a.role == Role::Front);
            return;
        }
        if !cuts.is_empty() {
            form = Form { mills: form.mills, ..self.form(name, l, w, cuts) };
            form.split_mills();
        }
        self.add(Part {
            name: name.into(), board: board_s.clone(), l, w, qty: 1, edge: edge_s.clone(), edge_l: el, edge_w: ew, front: a.role == Role::Front, color: color.clone(), notch: [0, 0],
            trim: form.edge_mm(band), cnc: form.cnc, style,
        });
        self.panels.push(Panel {
            name: name.into(), board: board_s.clone(), edge: edge_s, color: color.clone(), size: [l, w, t.max(1)], place: Some((o, al, aw)),
            role: a.role, motion: a.motion, band, notch: [0, 0], qty: 1, unit: self.unit,
            form, style, key, tilt, note,
        });
        let size = |x: Axis| if al == x { l } else if aw == x { w } else { t.max(1) };
        self.placed.push(Placed { role: a.role, board: board_s, color, o, d: [size(Axis::X), size(Axis::Y), size(Axis::Z)], grain: al, motion: a.motion, panel: Some(self.panels.len() - 1), tilt });
    }
    /// Khoá của tấm kế tiếp tên `name`, và nét khoét khách đã đặt cho nó.
    fn key(&mut self, name: &str) -> (String, Vec<Cut>) {
        let base = format!("{}/{name}", self.scope);
        let n = self.seen.entry(base.clone()).or_default();
        let key = format!("{base}#{n}");
        *n += 1;
        let cuts = self.cuts.get(&key).cloned().unwrap_or_default();
        (key, cuts)
    }
    /// Biên dạng của tấm sắp đặt: phần khoét có sẵn theo mẫu cộng nét khách đặt.
    fn form(&mut self, name: &str, l: i64, w: i64, cuts: Vec<Cut>) -> Form {
        let mut notes = vec![];
        let f = Form::build(l, w, &cuts, &mut notes);
        notes.into_iter().for_each(|n| self.warn(format!("{name}: {n}")));
        f
    }
    /// Đặt biên dạng cho tấm sắp dựng tên `name`, gộp với nét khách đặt thêm cho tấm đó.
    fn shape(&mut self, name: &str, l: i64, w: i64, own: Vec<Cut>, style: DoorStyle) {
        let base = format!("{}/{name}", self.scope);
        let key = format!("{base}#{}", self.seen.get(&base).copied().unwrap_or(0));
        let cuts = own.into_iter().chain(self.cuts.remove(&key).unwrap_or_default()).collect();
        if l > 0 && w > 0 {
            let f = self.form(name, l, w, cuts);
            self.next = (f, style, self.next.2);
        }
    }
    /// Cộng các tay nắm vừa dựng vào phụ kiện.
    fn grips(&mut self) {
        for id in std::mem::take(&mut self.pulls) {
            self.hw(&id, 1);
        }
    }
    fn tilt(&mut self, t: Tilt) {
        self.next.2 = Some(t);
    }
    /// Vật chỉ để nhìn (tay nắm, nệm…), không vào bảng cắt.
    fn show(&mut self, role: Role, o: [i64; 3], d: [i64; 3], motion: Motion) {
        self.placed.push(Placed { role, board: String::new(), color: String::new(), o, d, grain: Axis::X, motion, panel: None, tilt: None });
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

fn thick_glass(book: &PriceBook, id: &str) -> bool {
    book.board(id).is_some_and(|b| b.by_area)
}

/// Bề cao khe nắm của rãnh nhôm gola.
const GOLA: i64 = 28;

/// Một mặt cánh hoặc mặt ngăn kéo sắp đặt vào tủ; nằm đứng, quay ra phía trước.
struct Face<'a> {
    name: &'a str,
    board: &'a str,
    edge: &'a str,
    t: i64,
    o: [i64; 3],
    w: i64,
    h: i64,
    motion: Motion,
    look: (DoorStyle, Pull),
    /// Chỗ của tay nắm thanh; các kiểu khác lấy tâm của nó.
    bar: Option<([i64; 3], [i64; 3])>,
    /// Cạnh mở: 0 trái, 1 phải, 2 dưới, 3 trên. `end` = cạnh nắm khi tay nắm chạy hết cạnh.
    side: u8,
    end: u8,
}

/// Dựng một cánh theo kiểu cánh, kiểu tay nắm: tấm cắt, phần phay, kính lắp trong, tay nắm và phụ kiện.
fn front(x: &mut Exploded, s: &Spec, book: &PriceBook, f: Face) {
    use Axis::*;
    let outside = thick_glass(book, f.board);
    let (style, mut pull) = (if outside { DoorStyle::Flat } else { fitted(f.look.0, f.h, f.w) }, f.look.1);
    if outside && matches!(pull, Pull::Moon | Pull::Bay | Pull::Slope | Pull::Finger | Pull::Slit | Pull::Cup) {
        x.warn("Cánh kính khung nhôm đặt ngoài nên không khoét tay nắm được, đang dùng tay nắm thanh");
        pull = Pull::Bar;
    }
    if !outside && style != f.look.0 && f.name == "Cánh tủ" {
        x.warn(format!("Cánh {}×{} mm quá nhỏ cho kiểu {}, đang làm {}", f.w, f.h, f.look.0.label().to_lowercase(), style.label().to_lowercase()));
    }
    if style.milled() && book.board(f.board).is_some_and(Board::coated_cannot_mill) {
        x.warn(format!("Cánh {} phay vào mặt ván phủ sẵn sẽ lộ lõi: nên đổi ván cánh sang loại sơn hoặc hút PVC", style.label().to_lowercase()));
    }
    let (mut o, mut w, mut h) = (f.o, f.w, f.h);
    if pull == Pull::Gola {
        match f.end {
            0 => (o[0], w) = (o[0] + GOLA, w - GOLA),
            1 => w -= GOLA,
            2 => (o[1], h) = (o[1] + GOLA, h - GOLA),
            _ => h -= GOLA,
        }
    }
    let z = o[2] + f.t;
    let hand = f.bar.map_or([o[0] + w / 2, o[1] + h / 2], |(a, d)| [a[0] + d[0] / 2, a[1] + d[1] / 2]);
    let edge = if pull.whole_edge() { f.end } else { f.side };
    let mid = if edge < 2 { if pull.whole_edge() { h / 2 } else { (hand[1] - o[1]).clamp(h.min(140) / 2, h - h.min(140) / 2) } } else { w / 2 };
    x.shape(f.name, h, w, grip(pull, edge, mid, h, w).into_iter().collect(), style);
    let inner = dress(&mut x.next.0, style, h, w);
    match pull {
        Pull::Slope => x.next.0.mills.push(slope(f.end, h, w)),
        Pull::Cup => {
            let (a, b) = if f.side < 2 { (130.min(h / 2), 36) } else { (36, 130.min(w / 2)) };
            let c = [(hand[1] - o[1]) * 10, (hand[0] - o[0]) * 10];
            x.next.0.mills.push(Mill { rect: [c[0] - a * 5, c[1] - b * 5, c[0] + a * 5, c[1] + b * 5], isle: None, depth: 120, kind: MillKind::Flat });
        }
        _ => {}
    }
    x.put(f.name, f.board, f.t, h, w, f.edge, (2, 2), At { motion: f.motion, ..at(o, Y, X, Role::Front) });
    if let (Some([a, b, l, iw]), Some((id, name))) = (inner, book.bindings.insert_for(style)) {
        let ti = book.board(id).map_or(5, |b| b.thickness);
        if id.is_empty() || book.board(id).is_none() {
            x.warn(format!("Bảng giá không có vật tư mã “{id}” cho cánh {}", style.label().to_lowercase()));
        }
        x.put(name, id, ti, l, iw, "", (0, 0), At { motion: f.motion, ..at([o[0] + b, o[1] + a, if style == DoorStyle::Mirror { z } else { o[2] + 2 }], Y, X, Role::Insert) });
    }
    // Tay nắm nhìn thấy.
    let mut show = |role, c: [i64; 2], d: [i64; 3], z| x.show(role, [c[0] - d[0] / 2, c[1] - d[1] / 2, z], d, f.motion);
    let upright = f.side < 2;
    match pull {
        Pull::Bar => if let (Some((a, d)), false) = (f.bar, s.handle.is_empty()) {
            x.show(Role::Handle, a, d, f.motion);
        },
        Pull::Knob => show(Role::Knob, hand, [30, 30, 28], z),
        Pull::Long if upright => { let l = (h * 6 / 10).clamp(h.min(160), 1400); show(Role::Handle, [hand[0], o[1] + h / 2], [12, l, 28], z) }
        Pull::Long => show(Role::Handle, hand, [w * 6 / 10, 12, 28], z),
        Pull::Cup if upright => show(Role::Handle, hand, [36, 130.min(h / 2), 3], z - 2),
        Pull::Cup => show(Role::Handle, hand, [130.min(w / 2), 36, 3], z - 2),
        Pull::Lip | Pull::Gola => {
            let (g, a, b) = if pull == Pull::Lip { (14, z, 4) } else { (GOLA, o[2], 3) };
            let k = if pull == Pull::Lip { g } else { 0 };
            let (p, d) = match f.end {
                0 => ([o[0] - g + k, o[1], a], [g, h, b]),
                1 => ([o[0] + w - k, o[1], a], [g, h, b]),
                2 => ([o[0], o[1] - g + k, a], [w, g, b]),
                _ => ([o[0], o[1] + h - k, a], [w, g, b]),
            };
            x.show(Role::Handle, p, d, if pull == Pull::Gola { Motion::Fixed } else { f.motion });
        }
        _ => {}
    }
    // Phụ kiện.
    match book.bindings.pull_hw(pull) {
        None if pull == Pull::Bar => x.pulls.push(s.handle.clone()),
        None => {}
        Some((id, by_run)) if !id.is_empty() && book.hw(id).is_some() => {
            if by_run {
                *x.runs.entry(id.into()).or_default() += if f.end < 2 { h } else { w };
            } else {
                x.pulls.push(id.into());
            }
        }
        Some((id, _)) => {
            x.warn(format!("Bảng giá không có phụ kiện mã “{id}” cho kiểu tay nắm “{}”, đang tính bằng tay nắm chung của tủ", pull.label()));
            x.pulls.push(s.handle.clone());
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

/// Ghi nhận suốt treo áo cho một thanh treo vừa dựng; giữ tương thích với báo giá cũ đã khai tay trong `extras`.
fn count_rod(x: &mut Exploded, s: &Spec, book: &PriceBook, n: i64) {
    let rod_id = &book.bindings.rod;
    let legacy_manual = s.cabins.is_empty() && s.extras.iter().any(|e| e.hw == *rod_id && e.qty > 0);
    if legacy_manual || rod_id.is_empty() || n <= 0 {
        return;
    }
    if book.hw(rod_id).is_some() {
        x.hw(rod_id, n);
    } else {
        x.warn(format!("Bảng giá không có phụ kiện mã “{rod_id}” nên suốt treo áo chưa được tính tiền"));
    }
}

/// Ghi nhận bát treo tường khi tủ bật chế độ treo tường.
fn count_wall_brackets(x: &mut Exploded, book: &PriceBook, n: i64) {
    let wb = &book.bindings.wall_bracket;
    if wb.is_empty() || n <= 0 {
        return;
    }
    if book.hw(wb).is_some() {
        x.hw(wb, n);
    } else {
        x.warn(format!("Bảng giá không có phụ kiện mã “{wb}” nên bát treo tủ chưa được tính tiền"));
    }
}

pub fn explode(s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) -> Exploded {
    let mut x = Exploded {
        scope: "s".into(),
        panel_edits: s.panel_edits.clone(),
        board_thick: book.boards.iter().map(|b| (b.id.clone(), b.thickness)).collect(),
        ..Exploded::default()
    };
    let mut file = |at: String, cuts: &[Cut]| for c in cuts { x.cuts.entry(format!("{at}{}", c.on)).or_default().push(c.clone()) };
    file("s/".into(), &s.cuts);
    for (i, c) in s.cabins.iter().enumerate() {
        file(format!("c{i}."), &c.cuts);
        for (t, zones) in [&c.zones, &c.up].into_iter().enumerate() {
            zones.iter().enumerate().for_each(|(n, z)| file(format!("z{i}.{t}.{n}/"), &z.cuts));
        }
    }
    match s.shape {
        Shape::Box => explode_box(&mut x, s, w, d, h, book),
        Shape::Corner if s.plan == CornerPlan::Cut => explode_diagonal(&mut x, s, w, d, h, book),
        Shape::Corner => explode_corner(&mut x, s, w, d, h, book),
        Shape::Flat => explode_flat(&mut x, s, w, h, book),
        Shape::Bed => explode_bed(&mut x, s, w, d, h, book),
        Shape::Desk => explode_desk(&mut x, s, w, d, h, book),
        Shape::Free => {}
    }
    // Tấm ván rời đặt thêm trực tiếp trong không gian 3D của tủ.
    if !s.extra_panels.is_empty() {
        x.unit = 0;
        x.scope = "ex".into();
        for ep in &s.extra_panels {
            let al = Axis::from_u8(ep.ax[0]);
            let aw = if ep.ax[1] == ep.ax[0] { if al == Axis::Y { Axis::Z } else { Axis::Y } } else { Axis::from_u8(ep.ax[1]) };
            let board_id = if ep.board.is_empty() { if ep.front && !s.front.is_empty() { &s.front } else { &s.carcass } } else { &ep.board };
            let edge_id = if ep.edge.is_empty() { if ep.front { &s.front_edge } else { &s.edge } } else { &ep.edge };
            let t = book.board(board_id).map_or(17, |b| b.thickness);
            let name = if ep.name.trim().is_empty() { "Tấm thêm" } else { ep.name.trim() };
            x.next_band = Some(ep.band);
            if !ep.color.is_empty() {
                x.next_color = Some(ep.color.clone());
            }
            if !ep.note.is_empty() {
                x.next_note = Some(ep.note.clone());
            }
            x.put(name, board_id, t, ep.size[0], ep.size[1], edge_id, (0, 0), at(ep.o, al, aw, if ep.front { Role::Front } else { Role::Carcass }));
        }
    }
    for p in &s.parts {
        let front = p.board == s.front;
        x.part(&p.name, &p.board, p.l, p.w, p.qty, &s.edge, p.edge_l, p.edge_w, front);
        if p.l > 0 && p.w > 0 && p.qty > 0 {
            x.panels.push(Panel {
                name: p.name.clone(), board: p.board.clone(), edge: s.edge.clone(), color: String::new(), size: [p.l, p.w, book.board(&p.board).map_or(0, |b| b.thickness).max(1)], place: None,
                role: if front { Role::Front } else { Role::Carcass }, motion: Motion::Fixed, band: [p.edge_l > 1, p.edge_l > 0, p.edge_w > 0, p.edge_w > 1], notch: [0, 0], qty: p.qty, unit: 0,
                form: Form::default(), style: DoorStyle::Flat, key: String::new(), tilt: None, note: String::new(),
            });
        }
    }
    // Khoang tự chia đếm suốt treo áo theo từng ô; tủ treo tường tự đếm bát treo theo số thùng.
    let rods_by_zone = s.shape == Shape::Box && !s.cabins.is_empty();
    let auto_brackets = s.wall_mount && s.is_cabinet();
    for e in s.extras.iter().filter(|e| !(rods_by_zone && e.hw == book.bindings.rod) && !(auto_brackets && e.hw == book.bindings.wall_bracket)) {
        x.hw(&e.hw, e.qty);
    }
    for (id, mm) in std::mem::take(&mut x.runs) {
        x.hw(&id, div_ceil(mm, 1000));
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
                    notes.push(format!("{}: chưa chọn nẹp dán cạnh", p.name));
                }
            }
            _ => {}
        }
    }
    for (id, _) in &x.hardware {
        if book.hw(id).is_none() {
            notes.push(format!("Phụ kiện mã “{id}” không còn trong bảng giá"));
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
            let style = if s.style.insert().is_some() || s.style == DoorStyle::Louver { DoorStyle::Flat } else { s.style };
            front(x, s, book, Face { name: "Tấm ốp", board: &s.front, edge: &s.front_edge, t, o: [px, y, 0], w: pw, h: ph, motion: Motion::Fixed, look: (style, Pull::None), bar: None, side: 1, end: 3 });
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
    // Kệ hở không có ván cánh thì mặt ngoài làm bằng ván thùng.
    let (pb, pe) = if s.front.is_empty() { (s.carcass.as_str(), s.edge.as_str()) } else { (s.front.as_str(), s.front_edge.as_str()) };
    let tp = thick(pb);
    let round = [
        lua == 0 && s.cabins.first().is_some_and(|c| c.tip.side == 1),
        lua == 0 && s.cabins.last().is_some_and(|c| c.tip.side == 2),
    ];
    let end_cfg = if lua > 0 {
        let mut s_lua = s.clone();
        s_lua.ends.iter_mut().for_each(|e| { e.blind = 0; e.filler = 0; e.butt = false; });
        resolve_ends(&s_lua, [false, false])
    } else {
        resolve_ends(s, round)
    };
    let clad_t = [0, 1].map(|k| if end_cfg[k].0 == EndFinish::Clad && tp > 0 { tp } else { 0 });
    let w_body = w - clad_t[0] - clad_t[1];
    if w_body < MIN_CABIN {
        x.warn(format!("Tủ dài {w} mm quá nhỏ sau khi trừ ốp hồi kết thúc"));
        return;
    }
    let mut lay = if lua > 0 {
        if s.cabins.is_empty() && s.drawer_modules + s.open_modules > 0 {
            x.warn("Tủ cánh lùa không có khoang ngăn kéo ngoài hay khoang hở; muốn có ngăn kéo thì dùng ngăn kéo âm");
        }
        if s.cabins.is_empty() {
            // Mỗi cánh che trọn một hoặc vài khoang, để vách ngăn nằm sau chỗ hai cánh chồng nhau.
            let n = if s.modules > 0 { s.modules } else { lua * div_ceil(w_body, lua * (MAX_MODULE + 20)) };
            layout(&Spec { modules: n, drawer_modules: 0, open_modules: 0, inner_drawers: 0, cabins: vec![], ends: Default::default(), ..s.clone() }, w_body, h)
        } else {
            layout(&Spec { ends: Default::default(), ..s.clone() }, w_body, h)
        }
    } else {
        layout(s, w_body, h)
    };
    lay.notes.iter().for_each(|n| x.warn(n.clone()));
    if lay.bays.is_empty() {
        return;
    }
    for b in &mut lay.bays {
        b.x += clad_t[0];
        b.bx += clad_t[0];
    }
    // Đầu tủ giáp dãy vuông góc: nẹp bù và mặt góc khuất nằm cùng mặt phẳng với cánh.
    let ends = if lua > 0 { Default::default() } else { s.ends };
    let fronts = lay.bays.iter().filter(|b| !b.cabin.void || b.tiers.len() > 1).flat_map(|b| b.tiers.iter().flatten()).filter(|z| z.zone.kind.has_front());
    let tf = fronts.map(|z| thick(if z.zone.front.is_empty() { &s.front } else { &z.zone.front })).chain(ends.iter().filter(|e| e.lead() > 0).map(|_| tp)).chain((s.recess > 0 && lua == 0).then_some(tp)).max().unwrap_or(0);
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
    let last_bay = lay.bays.len() - 1;
    for (ti, &th) in lay.tiers.iter().enumerate() {
        let (lower, last) = (ti == 0, ti + 1 == lay.tiers.len());
        if lower && lua > 0 {
            (hosts, inner) = sliding_body(x, s, clad_t[0], [w_body, d, th], y0, &lay.bays, lua, end_cfg, book);
        } else {
            for (i, b) in lay.bays.iter().enumerate().filter(|(_, b)| !(lower && b.cabin.void)) {
                let end = |f: fn(&End) -> bool| [i == 0 && f(&ends[0]), i == last_bay && f(&ends[1])];
                let outer = [(i == 0).then_some(end_cfg[0]), (i == last_bay).then_some(end_cfg[1])];
                x.scope = format!("c{i}.{ti}");
                // Đầu tủ hở không có cánh nên đợt chạy ra bằng mặt cánh của các khoang bên.
                let bay_d = if b.cabin.depth > 0 { b.cabin.depth.clamp(120 + tf + zb, d) } else { d };
                let bay_depth = (bay_d - tf - zb).max(80);
                let bay_zf = zb + bay_depth;
                let (deep, face, tip) = if b.cabin.tip.side > 0 { (bay_d - zb, bay_d, true) } else { (bay_depth, bay_zf, false) };
                cabin_box(x, s, b, &CabinBox { i, ti, th, y0, depth: deep, tb, zb, groove, zf: face, rails: last && s.top_rails && !tip, blind: end(|e| e.blind > 0), near: end(|e| e.lead() > 0), outer, book });
            }
            x.unit = 0;
            x.scope = "s".into();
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
        x.scope = "s".into();
        // Ốp hồi kết thúc đồng màu cánh chạy xuống sàn (nằm gọn trong phủ bì w), ván đôi có thể dùng nẹp lớn 45mm.
        let foot = if lower { s.plinth } else { 0 };
        for k in 0..2 {
            let (fin, wide) = end_cfg[k];
            if fin == EndFinish::Clad && tp > 0 {
                let px = if k == 0 { 0 } else { w - tp };
                let clad_edge = if wide { book.wide_edge_for(pe) } else { pe.to_string() };
                let clad_name = if wide { "Ốp hồi kết thúc (ván đôi)" } else { "Tấm che hồi" };
                let clad_band = if wide { if s.band_all || s.end_panels >= 2 { (2, 2) } else { (1, 2) } } else { (2, 2) };
                x.put(clad_name, pb, tp, th + foot, d, &clad_edge, clad_band, at([px, y0 - foot, 0], Axis::Y, Axis::Z, Role::Front));
            }
        }
        y0 += th;
    }

    // Ngăn kéo âm sau cánh lùa (chế độ tự chia khoang): chia lần lượt vào các khoang mở thông.
    if lua > 0 && s.cabins.is_empty() && s.inner_drawers > 0 {
        if hosts.is_empty() {
            x.warn("Không khoang nào mở thông sau cánh lùa nên ngăn kéo âm không kéo ra được; hãy đặt số khoang bằng số cánh");
        }
        for (k, host) in hosts.iter().enumerate() {
            x.unit = 1;
            let count = (s.inner_drawers + hosts.len() as i64 - 1 - k as i64) / hosts.len() as i64;
            inner_drawers(x, s, &s.slide, *host, s.plinth + t, count, inner, t, (tb, zb));
        }
    }
    x.unit = 0;
    x.scope = "s".into();
    if s.plinth > 0 {
        let front = if lua > 0 { d } else { zf };
        let z = (front - 60).max(tb);
        let toe = |x: &mut Exploded, x0: i64, len: i64, z_pos: i64| {
            if len > 0 {
                x.put("Len chân", c, t, len, s.plinth, e, (1, 0), at([x0, 0, z_pos], Axis::X, Axis::Y, Role::Carcass));
            }
        };
        let side_inset = |k: usize| match end_cfg[k] {
            (EndFinish::Floor, _) => t,
            (EndFinish::Clad, true) => t,
            _ => 0,
        };
        if lua > 0 {
            let x_lo = clad_t[0] + side_inset(0);
            let x_hi = w - clad_t[1] - side_inset(1);
            let run_w = x_hi - x_lo;
            if run_w > 0 {
                let mut x0 = x_lo;
                for len in split_even(run_w, div_ceil(run_w, book.board(c).map_or(i64::MAX, |b| b.sheet_l - 2 * book.rates.trim).max(1))) {
                    toe(x, x0, len, z);
                    x0 += len;
                }
            }
        } else {
            // Đầu đâm vào dãy vuông góc: len chân chạy tới tận len chân của dãy kia.
            let past = |k: usize| if ends[k].butt { d - z } else { 0 };
            for (i, b) in lay.bays.iter().enumerate().filter(|(_, b)| !b.cabin.void) {
                let bay_d = if b.cabin.depth > 0 { b.cabin.depth.clamp(120 + tf + zb, d) } else { d };
                let bay_zf = zb + (bay_d - tf - zb).max(80);
                let z_bay = (bay_zf - 60).max(tb);
                let a = if i == 0 {
                    if end_cfg[0].0 == EndFinish::Inner { b.bx - past(0) } else { b.bx + side_inset(0) }
                } else {
                    b.bx
                };
                let z1 = if i == last_bay {
                    if end_cfg[1].0 == EndFinish::Inner { b.bx + b.bw + past(1) } else { b.bx + b.bw - side_inset(1) }
                } else {
                    b.bx + b.bw
                };
                let tip = b.cabin.tip;
                if tip.side == 0 {
                    toe(x, a, z1 - a, z_bay);
                    continue;
                }
                // Dưới đầu tủ bo: len chân lùi vào trong cung và quay một đoạn vào tường.
                let r = tip_leg(&tip, b.bw - t, bay_d - tb) as f64;
                let front_tip = bay_d - 60;
                let gone = if tip.flat { r - 60.0 + 20.0 } else if r > 80.0 { r - ((r - 20.0).powi(2) - (r - 60.0).powi(2)).max(0.0).sqrt() } else { 40.0 };
                let gone = (gone.round() as i64).min(b.bw - t - 60).max(40);
                if z1 - a - gone < 60 {
                    continue;
                }
                let (x0, x1, side) = if tip.side == 1 { (a + gone, z1, a + gone) } else { (a, z1 - gone, z1 - gone - t) };
                x.put("Len chân", c, t, x1 - x0, s.plinth, e, (1, 0), at([x0, 0, front_tip], Axis::X, Axis::Y, Role::Carcass));
                x.put("Len chân", c, t, front_tip - tb, s.plinth, e, (1, 0), at([side, 0, tb], Axis::Z, Axis::Y, Role::Carcass));
            }
        }
    }
    if s.recess > 0 {
        // Nẹp viền áp lên mặt tường, che khe quanh tủ âm tường. Tủ đứng trên sàn thì không có nẹp dưới.
        let (g, z) = (s.recess, d - tp);
        x.put("Nẹp viền", pb, tp, w + 2 * g, g, pe, (2, 2), at([-g, h, z], Axis::X, Axis::Y, Role::Front));
        if s.plinth == 0 {
            x.put("Nẹp viền", pb, tp, w + 2 * g, g, pe, (2, 2), at([-g, -g, z], Axis::X, Axis::Y, Role::Front));
        }
        for px in [-g, w] {
            x.put("Nẹp viền", pb, tp, h, g, pe, (2, 2), at([px, 0, z], Axis::Y, Axis::X, Role::Front));
        }
    }
    x.hw(&s.leg, lay.bays.iter().filter(|b| !b.cabin.void).map(|b| if b.bw > b.w && b.bw > 1000 { 6 } else { 4 }).sum());
    if s.wall_mount {
        let boxes = lay.bays.iter().filter(|b| !b.cabin.void).count() as i64 * lay.tiers.len() as i64;
        count_wall_brackets(x, book, boxes);
    }
}

/// Thông số chung khi đóng một thùng của một khoang.
struct CabinBox<'a> {
    i: usize,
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
    /// Quy cách hồi kết thúc nếu cạnh trái/phải của khoang này là đầu ngoài cùng của dãy tủ.
    outer: [Option<(EndFinish, bool)>; 2],
    book: &'a PriceBook,
}

/// Cạnh góc bị cắt ở đầu tủ hở, cho tấm dài `len` sâu `depth`.
fn tip_leg(tip: &Tip, len: i64, depth: i64) -> i64 {
    let most = len.min(depth);
    if tip.r > 0 { tip.r.min(most) } else if tip.flat { most * 2 / 3 } else { most }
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
    // Đầu tủ hở: bỏ hồi phía ngoài, các tấm ngang chạy ra tới mép và cắt góc.
    let tip = b.cabin.tip;
    let bare = [tip.side == 1, tip.side == 2];
    let (x0, mw) = (b.x, b.w);
    let hx = b.bx + if bare[0] { 0 } else { t };
    let wi = b.bx + b.bw - if bare[1] { 0 } else { t } - hx;
    let level_board = |x: &mut Exploded, name: &str, w: i64, o: [i64; 3]| {
        let mut band = band;
        if tip.side > 0 {
            let cut = Cut { kind: if tip.flat { CutKind::Bevel } else { CutKind::Fillet }, at: if tip.side == 1 { 2 } else { 3 }, a: tip_leg(&tip, wi, w), ..Cut::default() };
            x.shape(name, wi, w, vec![cut], DoorStyle::Flat);
            x.far = tip.side == 2 && band.1 == 0;
            band.1 = band.1.max(1);
        }
        x.put(name, c, t, wi, w, e, band, at(o, X, Z, Role::Carcass));
    };
    let lower = k.ti == 0;
    for (side_k, opt_px) in [(0usize, (!bare[0]).then_some(b.bx)), (1usize, (!bare[1]).then_some(b.bx + b.bw - t))] {
        if let Some(px) = opt_px {
            let (fin, wide) = k.outer[side_k].unwrap_or((EndFinish::Inner, false));
            let ext = if lower && (fin == EndFinish::Floor || (fin == EndFinish::Clad && wide)) { s.plinth } else { 0 };
            let side_band = if fin == EndFinish::Clad && wide {
                (0, 0)
            } else if ext > 0 {
                (band.0.max(1), band.1.max(1))
            } else {
                band
            };
            x.put("Hồi tủ", c, t, th + ext, full, e, side_band, at([px, y0 - ext, zo], Y, Z, Role::Carcass));
        }
    }
    if k.rails {
        x.put("Đáy tủ", c, t, wi, full, e, band, at([hx, y0, zo], X, Z, Role::Carcass));
        for z in [zb, zf - 100] {
            x.put("Giằng nóc", c, t, wi, 100, e, band, at([hx, y0 + th - t, z], X, Z, Role::Carcass));
        }
    } else {
        for y in [y0, y0 + th - t] {
            level_board(x, "Đáy / nóc tủ", full, [hx, y, zo]);
        }
    }
    if let Some((gz, gd)) = k.groove {
        // Nóc là thanh giằng thì hậu luồn từ trên xuống, chạy tới mép trên thùng.
        let hi = if k.rails { th } else { th - t + gd };
        let (gl, gr) = (if bare[0] { 0 } else { gd }, if bare[1] { 0 } else { gd });
        x.put("Hậu tủ", &s.back, tb, hi - t + gd, wi + gl + gr, "", (0, 0), at([hx - gl, y0 + t - gd, gz], Y, X, Role::Back));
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
        x.scope = format!("z{}.{}.{n}", k.i, k.ti);
        let (z, zh, zy) = (&slot.zone, slot.h, s.plinth + slot.y);
        x.zone_colors = [z.front_color.clone(), z.box_color.clone()];
        let z_slide = if z.slide.is_empty() { s.slide.as_str() } else { z.slide.as_str() };
        let z_hinge = if z.hinge.is_empty() { s.hinge.as_str() } else { z.hinge.as_str() };
        for ex in &z.extras {
            x.hw(&ex.hw, ex.qty);
        }
        // Lòng ô: giữa hai vách ngang, hoặc đáy / nóc thùng.
        let split = |a: &Slot, b: &Slot| !(a.zone.kind == ZoneKind::Drawer && b.zone.kind == ZoneKind::Drawer);
        let top = if n == 0 { y0 + th - t } else { zy + zh - t / 2 };
        let base = if n + 1 == slots.len() { y0 + t } else { zy - t / 2 + t };
        if n + 1 < slots.len() && split(slot, &slots[n + 1]) {
            level_board(x, "Vách ngang", depth, [hx, zy - t / 2, zb]);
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
                inner_drawers(x, s, z_slide, (ix, iw), base, z.inner, depth, t, (tb, zb));
            }
            let (mut floor, mut shelves) = (floor, if z.rod && top - floor < 900 { 0 } else { z.shelves });
            if z.rack != Rack::None && tip.side == 0 {
                let used = rack(x, s, z, [hx, floor, zb], [wi, top - floor, depth], (t, tb), k.book);
                if used >= top - floor { shelves = 0 } else { floor += used }
            }
            if z.led {
                x.show(Role::Led, [hx + 10, top - 8, zb + depth - 45], [wi - 20, 8, 14], Motion::Fixed);
                let led_id = &k.book.bindings.led;
                if !led_id.is_empty() && k.book.hw(led_id).is_some() {
                    *x.runs.entry(led_id.clone()).or_default() += wi;
                } else {
                    x.warn(format!("Bảng giá không có phụ kiện mã “{led_id}” nên đèn trong tủ chưa được tính tiền"));
                }
            }
            let shelf_d = (depth - 20 - z.shelf_inset.max(0)).max(80);
            let ys: Vec<i64> = if !z.shelf_ys.is_empty() {
                z.shelf_ys.iter().map(|&dy| (floor + dy).clamp(floor + 20, (top - t - 20).max(floor + 20))).collect()
            } else {
                shelf_levels(shelves, z.rod, z.inner > 0, floor, top)
            };
            for y in ys {
                // Đợt ở đầu bo chỉ tựa một hồi nên phải ghép cứng.
                level_board(x, if tip.side > 0 { "Đợt bo" } else { "Đợt" }, shelf_d, [hx, y, zb]);
            }
            if z.rod {
                x.show(Role::Rod, [hx, top - if shelves > 0 || !z.shelf_ys.is_empty() { 420 } else { 70 }, zb + depth / 2 - 12], [wi, 25, 25], Motion::Fixed);
                count_rod(x, s, k.book, 1);
            }
            if (shelves > 0 || !z.shelf_ys.is_empty()) && wi > if walls { 1250 } else { 900 } {
                x.warn(format!("Đợt dài {wi} mm dễ võng, nên chia thêm khoang"));
            }
        }
        let f = if z.front.is_empty() { s.front.as_str() } else { z.front.as_str() };
        let z_fe = if z.front.is_empty() { fe.to_string() } else { k.book.edge_for_board(f, &z.front_color, fe) };
        let fe = z_fe.as_str();
        let tf = thick(f);
        match z.kind {
            ZoneKind::Open | ZoneKind::Device => {}
            ZoneKind::Fixed => front(x, s, k.book, Face { name: "Mặt giả", board: f, edge: fe, t: tf, o: [x0 + 1, zy + 1, zf], w: mw - GAP, h: zh - GAP, motion: Motion::Fixed, look: (z.look(s, 0).0, Pull::None), bar: None, side: 3, end: 3 }),
            ZoneKind::Drawer => {
                let nd = z.n.max(z.drawer_hs.len() as i64).max(1);
                let dhs: Vec<i64> = if z.drawer_hs.is_empty() {
                    vec![zh / nd; nd as usize]
                } else {
                    let mut want = vec![0i64; nd as usize];
                    for (idx, &dh) in z.drawer_hs.iter().take(nd as usize).enumerate() {
                        want[idx] = dh.max(0);
                    }
                    fit_sizes(zh, &want, 90).0
                };
                if walls {
                    guard(x, top - base);
                }
                let slide = Motion::Slide((depth * 7 / 10).min(420));
                let mut cur_y = zy;
                for (j, slot_h) in dhs.into_iter().enumerate() {
                    let fh = slot_h - GAP;
                    if fh < 90 {
                        x.warn(format!("Mặt ngăn kéo chỉ cao {fh} mm, nên bớt số ngăn"));
                    }
                    let y = cur_y + 1;
                    cur_y += slot_h;
                    let hl = 160.min(mw / 2);
                    let bar = Some(([x0 + (mw - hl) / 2, y + fh - 45.min(fh / 2), zf + tf], [hl, 12, 24]));
                    front(x, s, k.book, Face { name: "Mặt ngăn kéo", board: f, edge: fe, t: tf, o: [x0 + 1, y, zf], w: mw - GAP, h: fh, motion: slide, look: z.look(s, j), bar, side: 3, end: 3 });
                    // Hộp ngăn kéo nằm trên đáy tủ và dưới nóc hoặc giằng nóc.
                    let oy = (y + 22).max(base + tb + 4);
                    let mut bh = (fh - 40).clamp(60, DRAWER_BOX_H);
                    if !s.cabins.is_empty() {
                        bh = bh.min((top - oy - 4).max(60));
                    }
                    drawer_box(x, s, z_slide, iw, depth, bh, t, tb, [ix, oy, zb], slide);
                }
                x.grips();
            }
            ZoneKind::Lift => {
                let (dw, dh) = (mw - GAP, zh - GAP);
                let lift = Motion::Lift(zy + 1 + dh, zf);
                let hl = 160.min(mw / 2);
                let bar = Some(([x0 + (mw - hl) / 2, zy + 33.min(dh / 2), zf + tf], [hl, 12, 24]));
                front(x, s, k.book, Face { name: "Cánh nâng", board: f, edge: fe, t: tf, o: [x0 + 1, zy + 1, zf], w: dw, h: dh, motion: lift, look: z.look(s, 0), bar, side: 2, end: 2 });
                x.hw(z_hinge, hinges_for(dw));
                let lift_id = &k.book.bindings.lift;
                if !lift_id.is_empty() && k.book.hw(lift_id).is_some() {
                    x.hw(lift_id, 1);
                } else {
                    x.warn(format!("Bảng giá không có phụ kiện mã “{lift_id}” nên tay nâng cánh chưa được tính tiền"));
                }
                x.grips();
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
                    let hl = 160.min(dh / 2);
                    // Tủ cao: tay nắm ngang tầm tay; tủ dưới: gần mép trên; tủ treo, ô trên cao: gần mép dưới.
                    let hy = if !lower || (n + 1 < slots.len() && zy > 1100) { zy + 50 } else if zh > 1300 { (1000 - hl / 2).max(zy + 50) } else if s.plinth > 0 { zy + dh - hl - 50 } else { zy + 50 };
                    let bar = Some(([if left { px + dw - 45 } else { px + 33 }, hy, zf + tf], [12, hl, 24]));
                    let side = u8::from(left);
                    // Cánh thấp nắm ở cạnh trên hoặc dưới, cánh cao nắm ở cạnh đứng.
                    let end = if dh > 1300 { side } else if hy + hl / 2 > zy + dh / 2 { 3 } else { 2 };
                    front(x, s, k.book, Face { name: "Cánh tủ", board: f, edge: fe, t: tf, o: [px, zy + 1, zf], w: dw, h: dh, motion, look: z.look(s, j as usize), bar, side, end });
                }
                x.hw(z_hinge, nd * hinges_for(dh));
                x.grips();
                if dw > 600 {
                    x.warn(format!("Cánh rộng {dw} mm dễ xệ/cong, nên ≤ 600 mm"));
                }
            }
        }
        x.zone_colors = [String::new(), String::new()];
    }
}

/// Đồ gỗ đựng rượu trong lòng `[rộng, cao, sâu]` đặt tại `o`. Trả về chiều cao đã chiếm tính từ đáy.
fn rack(x: &mut Exploded, s: &Spec, z: &Zone, o: [i64; 3], [w, h, depth]: [i64; 3], (t, tb): (i64, i64), book: &PriceBook) -> i64 {
    use Axis::*;
    if z.rack == Rack::Stems {
        // Thanh treo ly đặt dọc theo chiều sâu, cách nhau một đường kính miệng ly.
        let n = (w / 110).max(1);
        for k in 0..=n {
            x.show(Role::Rail, [o[0] + w * k / n - i64::from(k == n) * 8, o[1] + h - 34, o[2] + 20], [8, 8, (depth - 60).max(60)], Motion::Fixed);
        }
        let stem_id = &book.bindings.stem_rack;
        if !stem_id.is_empty() && book.hw(stem_id).is_some() {
            x.hw(stem_id, n);
        } else {
            x.warn(format!("Bảng giá không có phụ kiện mã “{stem_id}” nên giá treo ly chưa được tính tiền"));
        }
        return 0;
    }
    let (c, e) = (s.carcass.as_str(), s.edge.as_str());
    // Chai 750 ml dài khoảng 300–330 mm nên giá sâu 320 là đủ, tủ nông hơn thì theo tủ.
    let rd = (depth - 20).min(320);
    if w < 250 || h < 200 || rd < 200 {
        x.warn(format!("Ô {w}×{h} mm sâu {depth} mm quá nhỏ để làm ô đựng rượu"));
        return 0;
    }
    let zr = o[2] + depth - 20 - rd;
    let part = z.rack_h > 0 && z.rack_h + t + 150 < h;
    let h = if part { z.rack_h.max(200) } else { h };
    if part {
        x.put("Nóc ô chai", c, t, w, depth, e, (1, 0), at([o[0], o[1] + h, o[2]], X, Z, Role::Carcass));
    }
    let (thin, tr) = if tb >= 8 { (s.back.as_str(), tb) } else { (c, t) };
    let starts = |total: i64, n: i64, t: i64| -> Vec<(i64, i64)> {
        split_even(total - (n - 1) * t, n).into_iter().scan(0, |a, v| { let p = *a; *a += v + t; Some((p, v)) }).collect()
    };
    let bay = |at: u8, pos: i64, a: i64, b: i64| Cut { kind: CutKind::Bay, at, from: [-1, -1], pos: [pos, pos], a, b, raw: true, ..Cut::default() };
    if z.rack == Rack::Cells {
        // Lưới ngàm chữ thập: thanh ngang xẻ từ lưng, thanh đứng xẻ từ mặt trước, mỗi bên nửa chiều sâu.
        let count = |v: i64| ((v + tr) / (100 + tr)).max(1);
        let (xs, ys) = (starts(w, count(w), tr), starts(h, count(h), tr));
        for (y, _) in &ys[1..] {
            let cuts = xs[1..].iter().map(|(p, _)| bay(0, p - tr + tr / 2, tr + 1, rd / 2 + 1)).collect();
            x.shape("Thanh ngang ô chai", w, rd, cuts, DoorStyle::Flat);
            x.put("Thanh ngang ô chai", thin, tr, w, rd, e, (1, 0), at([o[0], o[1] + y - tr, zr], X, Z, Role::Carcass));
        }
        for (p, _) in &xs[1..] {
            let cuts = ys[1..].iter().map(|(y, _)| bay(1, y - tr + tr / 2, tr + 1, rd / 2 + 1)).collect();
            x.shape("Thanh đứng ô chai", h, rd, cuts, DoorStyle::Flat);
            x.put("Thanh đứng ô chai", thin, tr, h, rd, e, (1, 0), at([o[0] + p - tr, o[1], zr], Y, Z, Role::Carcass));
        }
        for (i, (p, cw)) in xs.iter().enumerate() {
            for (j, (y, _)) in ys.iter().enumerate() {
                if (i * 7 + j * 5) % 6 > 1 {
                    let m = o[0] + p + cw / 2;
                    x.show(Role::Bottle, [m - 37, o[1] + y, zr + 10], [74, 74, rd * 7 / 10], Motion::Fixed);
                    x.show(Role::Bottle, [m - 14, o[1] + y + 23, zr + 10 + rd * 7 / 10], [28, 28, rd * 25 / 100], Motion::Fixed);
                }
            }
        }
    } else {
        // Ô chéo: mỗi ô gần vuông có hai vách bắt chéo, xẻ ngàm ở giữa.
        let count = |v: i64| ((v + 200) / 420).max(1);
        let (xs, ys) = (starts(w, count(w), t), starts(h, count(h), t));
        for (p, _) in &xs[1..] {
            x.put("Vách ngăn ô chéo", c, t, h, rd, e, (1, 0), at([o[0] + p - t, o[1], zr], Y, Z, Role::Carcass));
        }
        for (p, cw) in &xs {
            for (y, _) in &ys[1..] {
                x.put("Vách ngang ô chéo", c, t, *cw, rd, e, (1, 0), at([o[0] + p, o[1] + y - t, zr], X, Z, Role::Carcass));
            }
            for (y, ch) in &ys {
                let (a, b) = (*cw as f64, *ch as f64);
                let l = a.hypot(b).round() as i64;
                let deg = (b.atan2(a).to_degrees() * 100.0).round() as i64;
                let mid = [o[0] + p + cw / 2, o[1] + y + ch / 2];
                // Hai vách cắt nhau xiên góc nên ngàm rộng hơn bề dày tấm.
                let slot = (tr as f64 / (2.0 * b.atan2(a)).sin().abs().max(0.2)).ceil() as i64 + 1;
                for (edge, turn) in [(0, deg), (1, -deg)] {
                    x.shape("Vách chéo", l, rd, vec![Cut { from: [0, 0], pos: [0, 0], ..bay(edge, 0, slot, rd / 2 + 1) }], DoorStyle::Flat);
                    x.tilt(Tilt { axis: Z, at: mid, deg: turn });
                    x.put("Vách chéo", thin, tr, l, rd, e, (1, 0), at([mid[0] - l / 2, mid[1] - tr / 2, zr], X, Z, Role::Carcass));
                }
            }
        }
    }
    if part { h + t } else { i64::MAX }
}

/// Các ngăn kéo âm xếp từ `base` lên, trong lòng `(mép trái, bề rộng)`.
#[allow(clippy::too_many_arguments)]
fn inner_drawers(x: &mut Exploded, s: &Spec, slide_id: &str, (px, wi): (i64, i64), base: i64, count: i64, inner: i64, t: i64, (tb, zb): (i64, i64)) {
    for k in 0..count {
        let y = base + level(k) + 2;
        x.put("Mặt ngăn kéo âm", &s.carcass, t, wi - 2 * GAP, INNER_FRONT_H, &s.edge, (2, 2), at([px + GAP, y, zb + inner - t], Axis::X, Axis::Y, Role::Carcass));
        drawer_box(x, s, slide_id, wi, inner - t, DRAWER_BOX_H, t, tb, [px, y + 12, zb], Motion::Fixed);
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
/// Hỗ trợ cả chia khoang tự động lẫn chia khoang tuỳ chỉnh (`s.cabins`).
/// Trả về các khoang đặt được ngăn kéo âm (đã trừ vách đệm) và chiều sâu lòng phía sau cánh.
#[allow(clippy::too_many_arguments)]
fn sliding_body(x: &mut Exploded, s: &Spec, x_off: i64, [w, d, th]: [i64; 3], y0: i64, lay_bays: &[Bay], m: i64, end_cfg: [(EndFinish, bool); 2], book: &PriceBook) -> (Vec<(i64, i64)>, i64) {
    use Axis::*;
    let n = lay_bays.len() as i64;
    let thick = |id: &str| book.board(id).map_or(0, |b| b.thickness);
    let (t, tf, tb) = (thick(&s.carcass), thick(&s.front), thick(&s.back));
    let (c, e) = (s.carcass.as_str(), s.edge.as_str());
    let band = if s.band_all { (2, 2) } else { (1, 0) };
    let groove = groove(book, s, tb);
    let (zb, zo) = groove.map_or((tb, tb), |g| (g.0 + tb, 0));
    let body = d - zo;
    let inner = d - zb - 2 * tf - LUA_GAPS.iter().sum::<i64>();
    let (wi, hi) = (w - 2 * t, th - 2 * t);
    let custom = !s.cabins.is_empty();
    let bays: Vec<i64> = if custom {
        let wants: Vec<i64> = lay_bays.iter().map(|b| if b.cabin.w > 0 { b.cabin.w } else { 0 }).collect();
        fit_sizes(wi - (n - 1) * t, &wants, MIN_CABIN).0
    } else {
        split_even(wi - (n - 1) * t, n)
    };
    if inner < 80 || hi < 300 || bays.iter().any(|b| *b < 100) {
        x.warn(format!("Kích thước {w}×{d}×{th} mm quá nhỏ cho tủ cánh lùa {n} khoang"));
        return (vec![], inner);
    }
    let xs: Vec<i64> = bays.iter().scan(x_off + t, |a, b| { let px = *a; *a += b + t; Some(px) }).collect();
    x.open_unit();
    // Mép chia đáy, nóc và hậu nằm giữa vách ngăn.
    let cut = |k: usize, lo: i64, hi: i64| if k == 0 { lo } else if k == bays.len() { hi } else { xs[k] - t + t / 2 };

    for (side_k, px) in [(0usize, x_off), (1usize, x_off + w - t)] {
        let (fin, wide) = end_cfg[side_k];
        let ext = if fin == EndFinish::Floor || (fin == EndFinish::Clad && wide) { s.plinth } else { 0 };
        let side_band = if fin == EndFinish::Clad && wide {
            (0, 0)
        } else if ext > 0 {
            (band.0.max(1), band.1.max(1))
        } else {
            band
        };
        x.put("Hồi tủ", c, t, th + ext, body, e, side_band, at([px, y0 - ext, zo], Y, Z, Role::Carcass));
    }
    let max_l = book.board(c).map_or(i64::MAX, |b| b.sheet_l - 2 * book.rates.trim);
    let mut k = 0;
    for run in split_even(n, div_ceil(wi, max_l).clamp(1, n)) {
        let (a, b) = (cut(k, x_off + t, x_off + w - t), cut(k + run as usize, x_off + t, x_off + w - t));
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
            let (a, b) = (cut(k, x_off + t - gd, x_off + w - t + gd), cut(k + 1, x_off + t - gd, x_off + w - t + gd));
            x.put("Hậu tủ", &s.back, tb, hi + 2 * gd, b - a, "", (0, 0), at([a, y0 + t - gd, gz], Y, X, Role::Back));
        }
    } else if !s.back.is_empty() {
        for k in 0..bays.len() {
            let (a, b) = (cut(k, x_off, x_off + w), cut(k + 1, x_off, x_off + w));
            x.put("Hậu tủ", &s.back, tb, th, b - a, "", (0, 0), at([a, y0, 0], Y, X, Role::Back));
        }
    }

    // Cánh: `m` cánh chồng mép nhau phủ kín lòng tủ, cánh chẵn chạy ray ngoài.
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
        let px = x_off + t + left(k);
        let own = s.leaves.get(k as usize).copied().unwrap_or_default();
        let look = (own.style.unwrap_or(s.style), own.pull.unwrap_or(s.pull));
        // Tay nắm âm ở mép ngoài cánh, không vướng khi hai cánh lướt qua nhau.
        let first = k * 2 < m;
        let hx = if first { px + 25 } else { px + dw - 50 };
        let bar = Some(([hx, y0 + (950 - y0).clamp(60, (dh - 200).max(60)), z + tf], [25, 160.min(dh / 2), 6]));
        front(x, s, book, Face { name: "Cánh lùa", board: &s.front, edge: &s.front_edge, t: tf, o: [px, y0 + t + 15, z], w: dw, h: dh, motion, look, bar, side: u8::from(!first), end: u8::from(!first) });
    }
    x.hw(&s.slider, m);
    x.hw(&s.track, div_ceil(2 * wi, 1000));
    x.grips();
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
        .map(|(a, b)| (x_off + a + t, x_off + b + t)).collect();
    // Mép cánh lấn vào khoang vài mm: hai vách đệm đẩy ngăn kéo vào trong để kéo ra không chạm cánh.
    let hosts: Vec<(i64, i64, usize)> = bays.iter().zip(&xs).enumerate()
        .map(|(k, (b, px))| (px + t, b - 2 * t, k))
        .filter(|(px, b, _)| clear.iter().any(|(lo, hi)| px >= lo && px + b <= *hi)).collect();
    if custom {
        let mut any_hanging = false;
        for (k, (&b, &px)) in bays.iter().zip(&xs).enumerate() {
            let slots = &lay_bays[k].tiers[0];
            for (sn, slot) in slots.iter().enumerate() {
                x.scope = format!("z{k}.0.{sn}");
                let (z, zh, zy) = (&slot.zone, slot.h, s.plinth + slot.y);
                x.zone_colors = [z.front_color.clone(), z.box_color.clone()];
                let z_slide = if z.slide.is_empty() { s.slide.as_str() } else { z.slide.as_str() };
                for ex in &z.extras {
                    x.hw(&ex.hw, ex.qty);
                }
                let top = if sn == 0 { y0 + th - t } else { zy + zh - t / 2 };
                let base = if sn + 1 == slots.len() { y0 + t } else { zy - t / 2 + t };
                if sn + 1 < slots.len() {
                    x.put("Vách ngang", c, t, b, inner, e, band, at([px, zy - t / 2, zb], X, Z, Role::Carcass));
                }
                let inner_cnt = if z.kind == ZoneKind::Drawer { z.n.max(1) } else { z.inner };
                let floor = base + level(inner_cnt);
                if top - floor < 0 {
                    x.warn(format!("Khoang {} không đủ chỗ cho {inner_cnt} ngăn kéo âm", k + 1));
                }
                if inner_cnt > 0 {
                    if !hosts.iter().any(|h| h.2 == k) {
                        x.warn(format!("Khoang {} có ngăn kéo âm bị cấn cánh lùa khi mở; hãy chỉnh bề rộng khoang khớp mép cánh", k + 1));
                    }
                    let spacer_h = level(inner_cnt).min((top - base).max(0));
                    if b - 2 * t > 80 && spacer_h > 0 {
                        for sx in [px, px + b - t] {
                            x.put("Vách đệm ngăn kéo", c, t, inner, spacer_h, e, band, at([sx, base, zb], Z, Y, Role::Carcass));
                        }
                        if top - floor >= 0 {
                            inner_drawers(x, s, z_slide, (px + t, b - 2 * t), base, inner_cnt, inner, t, (tb, zb));
                        }
                    }
                }
                let (mut floor, mut shelves) = (floor, if z.rod && top - floor < 900 { 0 } else { z.shelves });
                if z.rack != Rack::None {
                    let used = rack(x, s, z, [px, floor, zb], [b, top - floor, inner], (t, tb), book);
                    if used >= top - floor { shelves = 0 } else { floor += used }
                }
                if z.led {
                    x.show(Role::Led, [px + 10, top - 8, zb + inner - 45], [b - 20, 8, 14], Motion::Fixed);
                    let led_id = &book.bindings.led;
                    if !led_id.is_empty() && book.hw(led_id).is_some() {
                        *x.runs.entry(led_id.clone()).or_default() += b;
                    }
                }
                let shelf_d = (inner - 20 - z.shelf_inset.max(0)).max(80);
                let ys: Vec<i64> = if !z.shelf_ys.is_empty() {
                    z.shelf_ys.iter().map(|&dy| (floor + dy).clamp(floor + 20, (top - t - 20).max(floor + 20))).collect()
                } else {
                    shelf_levels(shelves, z.rod, inner_cnt > 0, floor, top)
                };
                for y in ys {
                    x.put("Đợt", c, t, b, shelf_d, e, band, at([px, y, zb], X, Z, Role::Carcass));
                }
                if z.rod {
                    any_hanging = true;
                    x.show(Role::Rod, [px, top - if shelves > 0 || !z.shelf_ys.is_empty() { 420 } else { 70 }, zb + inner / 2 - 12], [b, 25, 25], Motion::Fixed);
                    count_rod(x, s, book, 1);
                }
                if (shelves > 0 || !z.shelf_ys.is_empty()) && b > 900 {
                    x.warn(format!("Đợt dài {b} mm dễ võng, nên chia thêm khoang"));
                }
                x.zone_colors = [String::new(), String::new()];
            }
        }
        if any_hanging && inner < 500 {
            x.warn(format!("Lòng tủ sau cánh lùa còn sâu {inner} mm, móc áo dễ cấn cánh, nên làm tủ sâu từ 600 mm"));
        }
        return (vec![], inner);
    }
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
            count_rod(x, s, book, 1);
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
                count_rod(x, s, book, 2);
            }
        }
        if has_front {
            // Cánh thứ nhất che luôn góc trong; cánh thứ hai gập vào cánh thứ nhất.
            let (dh, w1, w2) = (th - GAP, w - body - GAP, d - arm - GAP);
            let hinge = w - 2;
            // Cánh góc dùng kiểu cánh của tủ; tay nắm luôn là loại gắn mặt vì cạnh mở nằm sát góc trong.
            let style = if thick_glass(book, f) || book.bindings.insert_for(s.style).is_some() { DoorStyle::Flat } else { fitted(s.style, dh, w1.min(w2)) };
            if style != s.style {
                x.warn(format!("Cánh gập của tủ góc chữ L chưa làm được kiểu {}, đang làm {}", s.style.label().to_lowercase(), style.label().to_lowercase()));
            }
            let dressed = |x: &mut Exploded, name: &str, w: i64| { x.shape(name, dh, w, vec![], style); dress(&mut x.next.0, style, dh, w); };
            dressed(x, "Cánh góc 1", w1);
            x.put("Cánh góc 1", f, tf, dh, w1, fe, (2, 2), At { motion: Motion::Swing(hinge, false, false), ..at([hinge - w1, y0 + 1, body], Y, X, Role::Front) });
            let fold = Motion::Fold(hinge, arm);
            dressed(x, "Cánh góc 2", w2);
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
    if s.wall_mount {
        count_wall_brackets(x, book, 2 * tiers.len() as i64);
    }
}

/// Tủ góc vát chéo: mặt bằng năm cạnh, lưng ở hai tường, cánh nằm trên mặt chéo.
fn explode_diagonal(x: &mut Exploded, s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) {
    use Axis::*;
    let thick = |id: &str| book.board(id).map_or(0, |b| b.thickness);
    let has_front = !s.front.is_empty();
    let (t, tf, tb) = (thick(&s.carcass), if has_front { thick(&s.front) } else { 0 }, thick(&s.back));
    let arm = s.arm_in(w, d).unwrap_or(0);
    let (run, rise) = (w - arm, d - arm);
    if h <= 0 || arm - tb < 150 || run < 200 || rise < 200 {
        x.warn(format!("Tủ góc chéo {w}×{d} mm với hai đầu sâu {arm} mm không đủ chỗ cho mặt chéo, mỗi cạnh phải dài hơn đầu tủ ít nhất 200 mm"));
        return;
    }
    let (c, f, e, fe) = (s.carcass.as_str(), s.front.as_str(), s.edge.as_str(), s.front_edge.as_str());
    let band = if s.band_all { (2, 2) } else { (1, 0) };
    // Mặt chéo của thùng đi qua mép trước hai hồi: (w, arm) và (arm, d).
    let (fr, fd) = (run as f64, rise as f64);
    let (diag, deg) = (fr.hypot(fd), (fd.atan2(fr).to_degrees() * 100.0).round() as i64);
    let mid = [arm + run / 2, arm + rise / 2];
    let turn = Tilt { axis: Y, at: mid, deg };
    let (lx, lz) = (w - t - tb, d - t - tb);
    // Góc cắt của đáy, nóc; đợt lùi vào thêm `back` mm theo phương vuông góc với mặt chéo.
    let cut = |back: i64| {
        let b = back as f64 * diag;
        let (a, z) = ((fr - (t as f64) + b / fd - t as f64 * fr / fd).round() as i64, (fd - (t as f64) + b / fr - t as f64 * fd / fr).round() as i64);
        Cut { kind: CutKind::Bevel, at: 3, a, b: z, ..Cut::default() }
    };
    let tiers = tiers(s, h);
    let mut y0 = s.plinth;
    for (ti, &th) in tiers.iter().enumerate() {
        let lower = ti == 0;
        x.open_unit();
        x.put("Hồi tủ", c, t, th, arm - tb, e, band, at([w - t, y0, tb], Y, Z, Role::Carcass));
        x.put("Hồi tủ", c, t, th, arm - tb, e, band, at([tb, y0, d - t], Y, X, Role::Carcass));
        if !s.back.is_empty() {
            x.put("Hậu tủ", &s.back, tb, th, w, "", (0, 0), at([0, y0, 0], Y, X, Role::Back));
            x.put("Hậu tủ", &s.back, tb, th, d - tb, "", (0, 0), at([0, y0, tb], Y, Z, Role::Back));
        }
        // Chiều dài tấm theo cạnh lớn hơn; góc cắt đổi theo.
        let level = |x: &mut Exploded, name: &str, y: i64, back: i64| {
            let k = cut(back);
            let long = lx >= lz;
            let (l, wd, k) = if long { (lx, lz, k) } else { (lz, lx, Cut { a: k.b, b: k.a, ..k }) };
            x.shape(name, l, wd, vec![k], DoorStyle::Flat);
            x.put(name, c, t, l, wd, e, (1, 0), at([tb, y, tb], if long { X } else { Z }, if long { Z } else { X }, Role::Carcass));
        };
        let top = y0 + th - t;
        level(x, "Đáy góc", y0, 0);
        level(x, "Nóc góc", top, 0);
        let hanging = lower && th > 1700 && s.shelves <= 3 && has_front;
        if lower {
            for y in shelf_levels(s.shelves, hanging, false, y0 + t, top) {
                level(x, "Đợt góc", y, 20);
            }
            if hanging {
                let y = top - if s.shelves > 0 { 420 } else { 70 };
                x.show(Role::Rod, [tb + 250, y, tb + 250], [w - t - tb - 250, 25, 25], Motion::Fixed);
                x.show(Role::Rod, [tb + 250, y, tb + 250], [25, 25, d - t - tb - 250], Motion::Fixed);
                count_rod(x, s, book, 2);
            }
        }
        if has_front {
            // Cánh lùi khỏi hai đầu mặt chéo để không thò ra ngoài khổ tủ.
            let inset = (tf as f64 * (fr / fd).max(fd / fr)).ceil() as i64 + 2;
            let face = diag.floor() as i64 - 2 * inset;
            let nd = if s.doors_per_module > 0 { s.doors_per_module } else { 1 + i64::from(face > 600) };
            let (dw, dh) = ((face - GAP * (nd - 1)) / nd, th - GAP);
            let left0 = mid[0] - (nd * dw + (nd - 1) * GAP) / 2;
            for j in 0..nd {
                let left = nd == 1 || j % 2 == 0;
                let px = left0 + j * (dw + GAP);
                let hl = 160.min(dh / 2);
                let hy = if !lower { y0 + 50 } else if th > 1300 { (1000 - hl / 2).max(y0 + 50) } else if s.plinth > 0 { y0 + dh - hl - 50 } else { y0 + 50 };
                let bar = Some(([if left { px + dw - 45 } else { px + 33 }, hy, mid[1] + tf], [12, hl, 24]));
                let side = u8::from(left);
                let end = if dh > 1300 { side } else if hy + hl / 2 > y0 + dh / 2 { 3 } else { 2 };
                let look = Zone::default().look(s, 0);
                let first = x.placed.len();
                x.tilt(turn);
                front(x, s, book, Face { name: "Cánh chéo", board: f, edge: fe, t: tf, o: [px, y0 + 1, mid[1]], w: dw, h: dh, motion: Motion::Swing(if left { px } else { px + dw }, left, true), look, bar, side, end });
                // Kính, tay nắm đi theo mặt chéo.
                for p in &mut x.placed[first..] {
                    p.tilt = Some(turn);
                    if let Some(k) = p.panel {
                        x.panels[k].tilt = Some(turn);
                    }
                }
                if dw > 600 {
                    x.warn(format!("Cánh rộng {dw} mm dễ xệ/cong, nên ≤ 600 mm"));
                }
            }
            x.hw(&s.hinge, nd * hinges_for(dh));
            x.grips();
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
        let l = diag as i64 - 60;
        x.tilt(turn);
        x.put("Len chân", c, t, l, s.plinth, e, (1, 0), at([mid[0] - l / 2, 0, mid[1] - 60], X, Y, Role::Carcass));
    }
    x.hw(&s.leg, 5);
    if s.wall_mount {
        count_wall_brackets(x, book, 2 * tiers.len() as i64);
    }
}

/// Hộp ngăn kéo trong lòng rộng `inside`; `o` là góc trái – sau – dưới của lòng khoang.
#[allow(clippy::too_many_arguments)]
fn drawer_box(x: &mut Exploded, s: &Spec, slide_id: &str, inside: i64, depth: i64, bh: i64, t: i64, tb: i64, o: [i64; 3], motion: Motion) {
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
    x.hw(slide_id, 1);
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
    cost_of_colored(x, &[String::new(), String::new()], book)
}

/// Tính giá vốn một chiếc có xét đến mã màu ván hãng (cánh `colors[0]`, thùng `colors[1]`, và màu riêng từng tấm `p.color`).
pub fn cost_of_colored(x: &Exploded, colors: &[String; 2], book: &PriceBook) -> Cost {
    let r = &book.rates;
    let mut c = Cost::default();
    let mut add = |group, label: String, detail: String, v: Decimal| {
        let amount = to_vnd(v);
        if amount != 0 {
            c.lines.push(CostLine { group, label, detail, amount });
        }
    };

    let mut area: BTreeMap<(&str, &str), i64> = BTreeMap::new();
    let mut edges: BTreeMap<(&str, &str), i64> = BTreeMap::new();
    for p in &x.parts {
        let raw_color = if !p.color.is_empty() { p.color.as_str() } else { colors[usize::from(!p.front)].as_str() };
        let board_color = book
            .board(&p.board)
            .and_then(|b| book.color_applies_to_board(b, raw_color))
            .filter(|col| col.price > 0)
            .map_or("", |col| col.id.as_str());
        *area.entry((&p.board, board_color)).or_default() += p.area_mm2();
        if p.edge_mm() > 0 && book.board(&p.board).is_some_and(|b| !b.by_area) {
            let edge_color = book
                .edge(&p.edge)
                .and_then(|e| book.color_applies_to_edge(e, raw_color))
                .map_or("", |col| col.id.as_str());
            *edges.entry((&p.edge, edge_color)).or_default() += p.edge_mm();
        }
    }
    let (mut cut_area, mut all_area) = (0, 0);
    for b in &book.boards {
        for ((bid, cid), &a) in &area {
            if *bid != b.id.as_str() {
                continue;
            }
            all_area += a;
            let unit_price = book.effective_board_price(&b.id, cid);
            let label = match book.color(cid) {
                Some(col) => format!("{} ({})", b.name, col.display_name()),
                None => b.name.clone(),
            };
            if b.by_area {
                add("Vật liệu", label, format!("{} m²", fmt_fixed(m2(a), 2)), m2(a) * Decimal::from(unit_price));
            } else {
                cut_area += a;
                let sheet = Decimal::from((b.sheet_l * b.sheet_w).max(1));
                let sheets = Decimal::from(a) * (Decimal::ONE + pct(r.waste_pct)) / sheet;
                let detail = if cid.is_empty() {
                    format!("{} m² + {}% hao hụt = {} tấm", fmt_fixed(m2(a), 2), fmt_dec(r.waste_pct), fmt_fixed(sheets, 2))
                } else {
                    format!("{} m² + {}% hao hụt = {} tấm × {}", fmt_fixed(m2(a), 2), fmt_dec(r.waste_pct), fmt_fixed(sheets, 2), fmt_money(unit_price))
                };
                add("Vật liệu", label, detail, sheets * Decimal::from(unit_price));
            }
        }
    }
    // Cánh phay kiểu và đường dao khoét, bo cong.
    let mut doors: BTreeMap<&str, (DoorStyle, i64)> = BTreeMap::new();
    let mut cnc = 0;
    for p in &x.parts {
        cnc += p.cnc * p.qty;
        if p.style != DoorStyle::Flat {
            doors.entry(p.style.code()).or_insert((p.style, 0)).1 += p.area_mm2();
        }
    }
    let mut edge_mm = 0;
    for e in &book.edges {
        for ((eid, cid), &mm) in &edges {
            if *eid != e.id.as_str() {
                continue;
            }
            edge_mm += mm;
            let unit_price = book.effective_edge_price(&e.id, cid);
            let label = match book.color(cid) {
                Some(col) => format!("{} ({})", e.name, col.short_label()),
                None => e.name.clone(),
            };
            let m = Decimal::from(mm) / Decimal::ONE_THOUSAND * (Decimal::ONE + pct(r.edge_waste_pct));
            add("Vật liệu", label, format!("{} m (gồm {}% hao hụt)", fmt_fixed(m, 1), fmt_dec(r.edge_waste_pct)), m * Decimal::from(unit_price));
        }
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
    for (style, a) in doors.values() {
        let rate = book.craft.door(*style);
        add("Nhân công", format!("Làm cánh kiểu {}", style.label().to_lowercase()), per(m2(*a), "m²", rate), m2(*a) * Decimal::from(rate));
    }
    let cm = Decimal::from(cnc) / Decimal::ONE_THOUSAND;
    add("Nhân công", "Phay khoét, bo cong CNC".into(), per(cm, "m", book.craft.cnc_per_m), cm * Decimal::from(book.craft.cnc_per_m));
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
    /// Giá vốn một đơn vị tính (1 md, 1 m², 1 cái…), để đặt cạnh giá báo.
    pub fn unit_cost(&self) -> Option<i64> {
        self.cost_total.filter(|_| !self.qty.is_zero()).map(|c| to_vnd(Decimal::from(c) / self.qty))
    }
}

/// Ba con số của một sản phẩm mẫu, cùng tính cho một đơn vị: giá vốn, giá báo tự tính, giá báo đang dùng.
pub struct UnitPrices {
    pub cost: Option<i64>,
    pub auto: Option<i64>,
    pub price: i64,
    /// Cách ra giá vốn một chiếc cỡ chuẩn.
    pub detail: Option<Cost>,
}

impl UnitPrices {
    pub fn margin(&self) -> Option<Decimal> {
        margin_pct(self.price, self.cost?)
    }
}

pub fn unit_prices(i: &Item, book: &PriceBook) -> UnitPrices {
    let (cost, auto, detail) = if i.cost_mode == CostMode::Manual {
        // Giá vốn nhập tay đã tính theo đơn vị nên không cần kích thước.
        let c = Some(i.manual_cost).filter(|c| *c > 0);
        let r = &book.rates;
        let profit = book.profit_for(i.profit_pct, &i.group);
        (c, c.map(|c| ceil_to(sell_price(Decimal::from(c), profit, r.profit_mode), r.price_round)), None)
    } else {
        let c = calc_item(i, book);
        (c.unit_cost(), c.suggested, c.cost)
    };
    let price = match i.price_mode {
        PriceMode::List => i.unit_price,
        PriceMode::Cost => auto.unwrap_or(0),
    };
    UnitPrices { cost, auto, price, detail }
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
            let c = cost_of_colored(&x, &i.colors, book);
            // Thiếu bất kỳ vật tư cấu thành nào (ván, nẹp, phụ kiện) hoặc giá nhập = 0 đ thì giá vốn chưa đáng tin.
            let complete = !x.parts.is_empty() || !x.hardware.is_empty();
            let mut missing = false;
            let mut extra_notes = Vec::new();
            for p in &x.parts {
                let raw_color = i.colors[usize::from(!p.front)].as_str();
                match book.board(&p.board) {
                    None => missing = true,
                    Some(b) => {
                        if book.effective_board_price(&b.id, raw_color) <= 0 {
                            extra_notes.push(format!("Ván “{}” đang có giá nhập 0 đ nên chưa tính được giá vốn", b.name));
                            missing = true;
                        }
                        if !b.by_area {
                            let grain = book.effective_board_grain(&b.id, raw_color);
                            if grain != b.grain {
                                let (sl, sw) = (b.sheet_l - 2 * book.rates.trim, b.sheet_w - 2 * book.rates.trim);
                                let fits = (p.l <= sl && p.w <= sw) || (!grain && p.w <= sl && p.l <= sw);
                                if !fits {
                                    extra_notes.push(format!("{} {}×{} lớn hơn khổ tấm {}×{} (theo chiều vân màu đã chọn)", p.name, p.l, p.w, b.sheet_l, b.sheet_w));
                                }
                            }
                            if p.edge_mm() > 0 {
                                match book.edge(&p.edge) {
                                    None => missing = true,
                                    Some(e) if book.effective_edge_price(&e.id, raw_color) <= 0 => {
                                        extra_notes.push(format!("Nẹp “{}” đang có giá nhập 0 đ nên chưa tính được giá vốn", e.name));
                                        missing = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
            for (id, q) in &x.hardware {
                if *q <= 0 {
                    continue;
                }
                match book.hw(id) {
                    None => missing = true,
                    Some(h) if h.price <= 0 => {
                        extra_notes.push(format!("Phụ kiện “{}” đang có giá nhập 0 đ nên chưa tính được giá vốn", h.name));
                        missing = true;
                    }
                    _ => {}
                }
            }
            for note in extra_notes {
                x.warn(note);
            }
            warnings.extend(x.warnings.iter().cloned());
            let total = (complete && !missing && c.total > 0).then_some(c.total * i.count);
            (exploded, cost) = (Some(x), Some(c));
            total
        }
    };
    let profit = book.profit_for(i.profit_pct, &i.group);
    let suggested = cost_total.filter(|_| !qty.is_zero()).map(|c| {
        ceil_to(sell_price(Decimal::from(c) / qty, profit, r.profit_mode), r.price_round)
    });
    let unit_price = match i.price_mode {
        PriceMode::List => i.unit_price,
        PriceMode::Cost => suggested.unwrap_or(0),
    };
    if unit_price == 0 {
        warnings.push(match i.price_mode {
            PriceMode::List => "Chưa có giá báo".into(),
            PriceMode::Cost => "Chưa có giá vốn nên chưa tính được giá báo".into(),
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

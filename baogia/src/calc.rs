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
use std::collections::{BTreeMap, BTreeSet};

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
    /// Cánh dưới của bộ cánh gập đôi nâng lên (Blum Aventos HF): bản lề trên tại `0`, bản lề gập giữa tại `1`.
    LiftFold(i64, i64),
    /// Giá bát đĩa nâng hạ 2 tầng: trượt ra trước `0` mm và hạ xuống `1` mm khi mở cánh 3D.
    PullDown(i64, i64),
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
    /// Kính, mây, gương, đá ốp, CNC lắp trong khung.
    Insert,
    Led,
    Bottle,
    /// Thanh treo ly.
    Rail,
    /// Nẹp inox / chỉ đồng mạ PVD vàng.
    TrimGold,
    /// Nẹp nhôm đen / khe ron âm / khung bao tối.
    TrimDark,
    /// Nan lam sóng, thanh phào nổi đồng màu mặt chính (phần vật tư đã tính riêng theo m² / m dài).
    TrimFront,
    /// Lưới hoa văn CNC trang trí của phụ kiện mua bộ (tấm chống ám khói trần).
    CncDecor,
    /// Tranh Trúc Chỉ tròn có đèn LED hắt sáng.
    Halo,
    /// Tấm bọc nỉ / da mút bo tròn đầu giường.
    Cushion,
    /// Thân inox / nhôm xước sáng của máy hút mùi minh hoạ.
    MetalLight,
    /// Lưới lọc mỡ / thân động cơ kim loại tối của máy hút mùi minh hoạ.
    MetalDark,
    /// Mặt kính cường lực đen / bảng cảm ứng của máy hút mùi minh hoạ.
    GlassDark,
    /// Bát đĩa gốm sứ trắng minh hoạ trên giá bát 2 tầng.
    Ceramic,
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
    /// Ánh xạ (ván gốc, mã màu ghi đè, cánh phay?) → (ván đích, nẹp đơn đích, nẹp ván đôi đích, độ dày) cho `PanelEdit.color` & `Zone.box_color`.
    color_overrides: BTreeMap<(String, String, bool), (String, String, String, i64)>,
    /// Tập mã nẹp khổ lớn (ván đôi ≥ 35 mm) để giữ đúng nẹp đôi khi ghi đè màu tấm.
    wide_edges: BTreeSet<String>,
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
        let color = edit.as_ref().filter(|e| !e.color.is_empty()).map(|e| e.color.clone()).unwrap_or_default();
        let (board_s, edge_s, t) = if let Some(ed) = edit.as_ref() {
            if !ed.board.is_empty() {
                let nt = self.board_thick.get(&ed.board).copied().unwrap_or(t);
                let es = if !ed.edge.is_empty() { ed.edge.clone() } else { edge.to_string() };
                (ed.board.clone(), es, nt)
            } else if !color.is_empty() {
                let (rb, re, nt) = resolve_override_board(book, board, edge, &color, false);
                let es = if !ed.edge.is_empty() {
                    ed.edge.clone()
                } else if edge.is_empty() {
                    String::new()
                } else if self.wide_edges.contains(edge) && !re.is_empty() {
                    book.wide_edge_for(&re)
                } else {
                    re
                };
                (rb, es, if nt > 0 { nt } else { t })
            } else {
                let es = if !ed.edge.is_empty() { ed.edge.clone() } else { edge.to_string() };
                (board.to_string(), es, t)
            }
        } else {
            (board.to_string(), edge.to_string(), t)
        };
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
        let explicit_board = edit.as_ref().is_some_and(|ed| !ed.board.is_empty());
        let explicit_edge = edit.as_ref().is_some_and(|ed| !ed.edge.is_empty());
        let has_panel_color = edit.as_ref().is_some_and(|ed| !ed.color.is_empty());
        let has_zone_box_color = next_color.is_none() && a.role == Role::Carcass && !self.zone_colors[1].is_empty();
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
        if !explicit_board && (has_panel_color || has_zone_box_color) && !color.is_empty()
            && let Some((rb, re, wide_re, nt)) = self.color_overrides.get(&(board_s.clone(), color.clone(), style.milled()))
        {
            board_s = rb.clone();
            if *nt > 0 {
                t = *nt;
            }
            if !explicit_edge && !edge_s.is_empty() {
                let next_edge = if self.wide_edges.contains(&edge_s) { wide_re } else { re };
                if !next_edge.is_empty() {
                    edge_s = next_edge.clone();
                }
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
    /// Khối hiển thị 3D gắn trục vân (ví dụ từng nan lam sóng, thanh phào nổi) khi vật tư đã tính riêng theo m² / m dài.
    fn show_mat(&mut self, role: Role, o: [i64; 3], d: [i64; 3], grain: Axis, motion: Motion) {
        self.placed.push(Placed { role, board: String::new(), color: String::new(), o, d, grain, motion, panel: None, tilt: None });
    }
    /// Khối hiển thị 3D đặt nghiêng (ví dụ mặt kính vát nghiêng của máy hút mùi), không vào bảng cắt.
    fn show_tilt(&mut self, role: Role, o: [i64; 3], d: [i64; 3], tilt: Tilt) {
        self.placed.push(Placed { role, board: String::new(), color: String::new(), o, d, grain: Axis::X, motion: Motion::Fixed, panel: None, tilt: Some(tilt) });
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

/// Vai trò mặt cánh để định vị tay nắm đúng kỹ thuật tiêu chuẩn ngành gỗ.
#[derive(Clone, Copy)]
enum FaceRole {
    /// Cánh mở bản lề: `hinge_left` = bản lề bên trái, `def_top` = mặc định gần mép trên (tủ dưới), `tall` = cánh cao (>1300 mm), `waist_y` = cao độ tầm tay (mm).
    Swing { hinge_left: bool, def_top: bool, tall: bool, waist_y: i64 },
    /// Mặt ngăn kéo.
    Drawer,
    /// Cánh nâng lên trên (bản lề ở cạnh trên).
    Lift,
    /// Cánh lùa trượt ngang (`def_left` = mặc định tay nắm âm ở mép trái).
    Slide { def_left: bool, waist_y: i64 },
}

/// Định vị tay nắm theo `PullPos` đúng kỹ thuật tiêu chuẩn (lùi mép 39 mm tránh xé ván & khớp khung Shaker,
/// tự xoay ngang/đứng, núm tròn ở góc mở tạo đòn bẩy, cảnh báo khi trùng cạnh bản lề).
#[allow(clippy::too_many_arguments)]
fn place_pull(
    x: &mut Exploded,
    role: FaceRole,
    pos: PullPos,
    pull: Pull,
    o: [i64; 3],
    w: i64,
    h: i64,
    tf: i64,
) -> (Option<([i64; 3], [i64; 3])>, u8, u8) {
    let z = o[2] + tf;
    let silent = matches!(pull, Pull::None | Pull::Push);
    let is_slide = matches!(role, FaceRole::Slide { .. });
    let mx = 39.min((w / 3).max(16));
    let my = 39.min((h / 3).max(16));
    let h_bar_len = 160.min((w - 70).max(40)).min((w - 20).max(20));
    let v_bar_len = 160.min((h - 70).max(40)).min((h - 20).max(20));

    let swing_y = |def_top: bool, tall: bool, waist_y: i64, hl: i64, point: bool| -> i64 {
        if tall {
            waist_y.clamp(o[1] + hl / 2 + 40, (o[1] + h - hl / 2 - 40).max(o[1] + hl / 2 + 40))
        } else if h < 340 {
            o[1] + h / 2
        } else if def_top {
            if point { o[1] + h - 50.min(h / 3) } else { (o[1] + h - hl / 2 - 45).max(o[1] + h / 2) }
        } else if point {
            o[1] + 50.min(h / 3)
        } else {
            (o[1] + hl / 2 + 45).min(o[1] + h / 2)
        }
    };

    match pos {
        PullPos::Auto => match role {
            FaceRole::Swing { hinge_left, def_top, tall, waist_y } => {
                let hl = 160.min((h / 2).max(20));
                let hy = if tall {
                    (waist_y - hl / 2).max(o[1] + 49)
                } else if def_top {
                    o[1] + h - hl - 51
                } else {
                    o[1] + 49
                };
                let bar = Some(([if hinge_left { o[0] + w - 45 } else { o[0] + 33 }, hy, z], [12, hl, 24]));
                let side = u8::from(hinge_left);
                let end = if tall { side } else if hy + hl / 2 > o[1] + h / 2 { 3 } else { 2 };
                (bar, side, end)
            }
            FaceRole::Drawer => {
                let hl = 160.min((w / 2).max(20));
                let bar = Some(([o[0] + (w - hl) / 2, o[1] + h - 45.min(h / 2), z], [hl, 12, 24]));
                (bar, 3, 3)
            }
            FaceRole::Lift => {
                let hl = 160.min((w / 2).max(20));
                let bar = Some(([o[0] + (w - hl) / 2, o[1] + 32.min(h / 2), z], [hl, 12, 24]));
                (bar, 2, 2)
            }
            FaceRole::Slide { def_left, waist_y } => {
                let hl = 160.min((h / 2).max(20));
                let hx = if def_left { o[0] + 25 } else { o[0] + w - 50 };
                let hy = (waist_y - o[1] + 15).clamp(60, (h - 200).max(60)) + o[1] - 15;
                let bar = Some(([hx, hy, z], [25, hl, 6]));
                let side = u8::from(!def_left);
                (bar, side, side)
            }
        },
        PullPos::Top => {
            if matches!(role, FaceRole::Lift) && !silent {
                x.warn("Tay nắm đặt phía trên đang trùng cạnh bản lề cánh nâng: nên đặt phía dưới để dễ kéo mở");
            }
            let bar = if is_slide {
                let by = o[1] + h - 25 - 25.min(h / 4);
                Some(([o[0] + (w - h_bar_len) / 2, by, z], [h_bar_len, 25, 6]))
            } else if matches!(pull, Pull::Knob | Pull::Finger) {
                let cx = match role {
                    FaceRole::Swing { hinge_left, .. } => if hinge_left { o[0] + w - mx } else { o[0] + mx },
                    _ => o[0] + w / 2,
                };
                let cy = o[1] + h - my;
                Some(([cx - 6, cy - 6, z], [12, 12, 24]))
            } else {
                let cy = o[1] + h - my;
                Some(([o[0] + (w - h_bar_len) / 2, cy - 6, z], [h_bar_len, 12, 24]))
            };
            (bar, 3, 3)
        }
        PullPos::Bottom => {
            let bar = if is_slide {
                let by = o[1] + 25.min(h / 4);
                Some(([o[0] + (w - h_bar_len) / 2, by, z], [h_bar_len, 25, 6]))
            } else if matches!(pull, Pull::Knob | Pull::Finger) {
                let cx = match role {
                    FaceRole::Swing { hinge_left, .. } => if hinge_left { o[0] + w - mx } else { o[0] + mx },
                    _ => o[0] + w / 2,
                };
                let cy = o[1] + my;
                Some(([cx - 6, cy - 6, z], [12, 12, 24]))
            } else {
                let cy = o[1] + my;
                Some(([o[0] + (w - h_bar_len) / 2, cy - 6, z], [h_bar_len, 12, 24]))
            };
            (bar, 2, 2)
        }
        PullPos::Left => {
            if matches!(role, FaceRole::Swing { hinge_left: true, .. }) && !silent {
                x.warn("Tay nắm đặt bên trái đang trùng phía bản lề trái: nên đổi bản lề sang phải hoặc chọn vị trí tay nắm khác");
            }
            let point = matches!(pull, Pull::Knob | Pull::Finger);
            let cy = match role {
                FaceRole::Swing { def_top, tall, waist_y, .. } => swing_y(def_top, tall, waist_y, v_bar_len, point),
                FaceRole::Slide { waist_y, .. } => waist_y.clamp(o[1] + v_bar_len / 2 + 40, (o[1] + h - v_bar_len / 2 - 40).max(o[1] + v_bar_len / 2 + 40)),
                FaceRole::Drawer | FaceRole::Lift => o[1] + h / 2,
            };
            let bar = if is_slide {
                Some(([o[0] + 25.min(w / 4), cy - v_bar_len / 2, z], [25, v_bar_len, 6]))
            } else {
                Some(([o[0] + mx - 6, cy - v_bar_len / 2, z], [12, v_bar_len, 24]))
            };
            (bar, 0, 0)
        }
        PullPos::Right => {
            if matches!(role, FaceRole::Swing { hinge_left: false, .. }) && !silent {
                x.warn("Tay nắm đặt bên phải đang trùng phía bản lề phải: nên đổi bản lề sang trái hoặc chọn vị trí tay nắm khác");
            }
            let point = matches!(pull, Pull::Knob | Pull::Finger);
            let cy = match role {
                FaceRole::Swing { def_top, tall, waist_y, .. } => swing_y(def_top, tall, waist_y, v_bar_len, point),
                FaceRole::Slide { waist_y, .. } => waist_y.clamp(o[1] + v_bar_len / 2 + 40, (o[1] + h - v_bar_len / 2 - 40).max(o[1] + v_bar_len / 2 + 40)),
                FaceRole::Drawer | FaceRole::Lift => o[1] + h / 2,
            };
            let bar = if is_slide {
                Some(([o[0] + w - 25 - 25.min(w / 4), cy - v_bar_len / 2, z], [25, v_bar_len, 6]))
            } else {
                Some(([o[0] + w - mx - 6, cy - v_bar_len / 2, z], [12, v_bar_len, 24]))
            };
            (bar, 1, 1)
        }
    }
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
    let run = if edge < 2 { h } else { w };
    let margin = match pull {
        Pull::Finger => 35.min(run / 2),
        Pull::Moon => (90.min(run / 2) / 2 + 10).min(run / 2),
        Pull::Slit => (110.min(run / 2) / 2 + 15).min(run / 2),
        _ => run.min(140) / 2,
    };
    let mid = if pull.whole_edge() {
        run / 2
    } else if edge < 2 {
        (hand[1] - o[1]).clamp(margin, (h - margin).max(margin))
    } else {
        (hand[0] - o[0]).clamp(margin, (w - margin).max(margin))
    };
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
        Pull::Long => { let l = (w * 6 / 10).clamp(w.min(120), (w - 40).max(20).min(1400)); show(Role::Handle, [o[0] + w / 2, hand[1]], [l, 12, 28], z) }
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

/// Suy loại ván & nẹp tương ứng khi có mã màu ghi đè riêng (theo ô `Zone`, tấm `PanelEdit`, hoặc `ExtraPanel`)
/// mà không chỉ định đích danh loại ván. Giữ nguyên ván kính/tính theo m² (`is_glass_like`),
/// ván mỏng < 15 mm (hậu, đáy ngăn kéo `mdf9`), và ván sơn phay (`BoardSurface::Paint` + `milled`).
fn resolve_override_board(
    book: &PriceBook,
    base_board: &str,
    base_edge: &str,
    raw_color: &str,
    milled: bool,
) -> (String, String, i64) {
    let mut board = base_board.to_string();
    let mut edge = base_edge.to_string();
    if !raw_color.is_empty()
        && !base_board.is_empty()
        && let Some(col) = book.color(raw_color)
    {
        let cur_b = book.board(base_board);
        let is_glass = cur_b.is_some_and(Board::is_glass_like);
        let is_thin = cur_b.is_some_and(|b| b.thickness < 15);
        let keep_milled_paint = milled && cur_b.is_some_and(|b| b.surface_kind() == BoardSurface::Paint);
        if !is_glass
            && !is_thin
            && let Some(next) = book.board_for_color(col, base_board)
            && !(keep_milled_paint && book.board(&next).is_some_and(Board::coated_cannot_mill))
        {
            board = next;
            edge = book.edge_for_board(&board, &col.id, base_edge);
        } else if !is_glass
            && !keep_milled_paint
            && !col.edge.is_empty()
            && cur_b.is_some_and(|b| book.board_uses_color(b, &col.id))
            && book.edge(&col.edge).is_some()
        {
            edge = col.edge.clone();
        }
    }
    let t = book.board(&board).map_or(0, |b| b.thickness);
    (board, edge, t)
}

pub fn explode(s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) -> Exploded {
    explode_colored(s, w, d, h, &[String::new(), String::new()], book)
}

pub fn explode_colored(s: &Spec, w: i64, d: i64, h: i64, colors: &[String; 2], book: &PriceBook) -> Exploded {
    let panel_edits: BTreeMap<String, PanelEdit> = s.panel_edits.iter().map(|(k, e)| {
        let mut ed = e.clone();
        if !ed.color.is_empty() {
            ed.color = book.resolve_color_id(&ed.color).to_string();
        }
        (k.clone(), ed)
    }).collect();
    let mut distinct_overrides: BTreeSet<String> = panel_edits
        .values()
        .filter(|e| !e.color.is_empty())
        .map(|e| e.color.clone())
        .collect();
    for z in s.cabins.iter().flat_map(|c| c.zones.iter().chain(&c.up)) {
        if !z.box_color.is_empty() {
            distinct_overrides.insert(book.resolve_color_id(&z.box_color).to_string());
        }
    }
    let mut color_overrides = BTreeMap::new();
    let mut wide_edges = BTreeSet::new();
    if !distinct_overrides.is_empty() {
        wide_edges = book
            .edges
            .iter()
            .filter(|e| e.width >= 35)
            .map(|e| e.id.clone())
            .collect();
        for cid in &distinct_overrides {
            for b in &book.boards {
                for milled in [false, true] {
                    let (rb, re, nt) = resolve_override_board(book, &b.id, "", cid, milled);
                    if rb != b.id || !re.is_empty() {
                        let wide_re = if re.is_empty() { String::new() } else { book.wide_edge_for(&re) };
                        color_overrides.insert((b.id.clone(), cid.clone(), milled), (rb, re, wide_re, nt));
                    }
                }
            }
        }
    }
    let mut x = Exploded {
        scope: "s".into(),
        panel_edits,
        board_thick: book.boards.iter().map(|b| (b.id.clone(), b.thickness)).collect(),
        color_overrides,
        wide_edges,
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
        Shape::Wall => explode_wall(&mut x, s, w, d, h, book),
        Shape::Altar => explode_altar(&mut x, s, w, d, h, book),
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
            let base_board = if ep.front && !s.front.is_empty() { s.front.as_str() } else { s.carcass.as_str() };
            let base_edge = if ep.front { s.front_edge.as_str() } else { s.edge.as_str() };
            let resolved_color = if ep.color.is_empty() { String::new() } else { book.resolve_color_id(&ep.color).to_string() };
            let (board_id, edge_id) = if ep.board.is_empty() && !resolved_color.is_empty() {
                let (rb, re, _) = resolve_override_board(book, base_board, base_edge, &resolved_color, false);
                let edge = if ep.edge.is_empty() { re } else { ep.edge.clone() };
                (rb, edge)
            } else {
                let board = if ep.board.is_empty() { base_board.to_string() } else { ep.board.clone() };
                let edge = if ep.edge.is_empty() {
                    if !ep.board.is_empty() {
                        book.edge_for_board(&board, &resolved_color, base_edge)
                    } else {
                        base_edge.to_string()
                    }
                } else {
                    ep.edge.clone()
                };
                (board, edge)
            };
            let t = book.board(&board_id).map_or(17, |b| b.thickness);
            let name = if ep.name.trim().is_empty() { "Tấm thêm" } else { ep.name.trim() };
            x.next_band = Some(ep.band);
            if !resolved_color.is_empty() {
                x.next_color = Some(resolved_color);
            }
            if !ep.note.is_empty() {
                x.next_note = Some(ep.note.clone());
            }
            x.put(name, &board_id, t, ep.size[0], ep.size[1], &edge_id, (0, 0), at(ep.o, al, aw, if ep.front { Role::Front } else { Role::Carcass }));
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
    let auto_brackets = s.wall_mount && (s.is_cabinet() || (s.shape == Shape::Altar && s.altar_style == AltarStyle::Hanging));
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
                let raw_color = if !p.color.is_empty() { p.color.as_str() } else { colors[usize::from(!p.front)].as_str() };
                let color_id = book.resolve_color_id(raw_color);
                let grain = book.effective_board_grain(&b.id, color_id);
                let (sl, sw) = (b.sheet_l - 2 * book.rates.trim, b.sheet_w - 2 * book.rates.trim);
                let fits = (p.l <= sl && p.w <= sw) || (!grain && p.w <= sl && p.l <= sw);
                if !fits {
                    if grain && !b.grain {
                        notes.push(format!("{} {}×{} lớn hơn khổ tấm {}×{} (theo chiều vân màu đã chọn)", p.name, p.l, p.w, b.sheet_l, b.sheet_w));
                    } else {
                        notes.push(format!("{} {}×{} lớn hơn khổ tấm {}×{}", p.name, p.l, p.w, b.sheet_l, b.sheet_w));
                    }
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

// ------------------------------------------------ Vách ốp tường & vách ngăn (12 kiểu)

fn sheet_limits(book: &PriceBook, board: &str) -> (i64, i64) {
    match book.board(board) {
        Some(b) if !b.by_area => (
            (b.sheet_l - 2 * book.rates.trim).max(200),
            (b.sheet_w - 2 * book.rates.trim).max(200),
        ),
        _ => (i64::MAX / 4, i64::MAX / 4),
    }
}

fn hw_safe(x: &mut Exploded, book: &PriceBook, id: &str, qty: i64, what: &str) {
    if qty <= 0 || id.is_empty() {
        return;
    }
    if book.hw(id).is_some() {
        x.hw(id, qty);
    } else {
        x.warn(format!("Bảng giá không có phụ kiện mã “{id}” nên {what} chưa được tính tiền"));
    }
}

fn run_safe(x: &mut Exploded, book: &PriceBook, id: &str, mm: i64, what: &str) {
    if mm <= 0 || id.is_empty() {
        return;
    }
    if book.hw(id).is_some() {
        *x.runs.entry(id.into()).or_default() += mm;
    } else {
        x.warn(format!("Bảng giá không có phụ kiện mã “{id}” nên {what} chưa được tính tiền"));
    }
}

fn led_strip(x: &mut Exploded, book: &PriceBook, o: [i64; 3], d: [i64; 3]) {
    let span = d[0].max(d[1]).max(d[2]);
    if span <= 0 {
        return;
    }
    x.show(Role::Led, o, d, Motion::Fixed);
    let led_id = book.bindings.led.as_str();
    if !led_id.is_empty() && book.hw(led_id).is_some() {
        *x.runs.entry(led_id.into()).or_default() += span;
    } else if !led_id.is_empty() {
        x.warn(format!("Bảng giá không có phụ kiện mã “{led_id}” nên đèn LED chưa được tính tiền"));
    }
}

fn area_board<'a>(x: &mut Exploded, book: &PriceBook, prefer: &'a str, fallback: &'a str, what: &str) -> (&'a str, i64) {
    if let Some(b) = book.board(prefer) {
        (prefer, b.thickness.max(4))
    } else {
        x.warn(format!("Bảng giá thiếu vật tư mã “{prefer}” cho {what}, đang tạm tính bằng ván thay thế"));
        (fallback, book.board(fallback).map_or(17, |b| b.thickness).max(4))
    }
}

/// Chia một mảng ván đứng (trục dài Y, rộng X) vừa khít khổ tấm `sl × sw` (trừ trim), có thể chừa khe ron `gap`.
#[allow(clippy::too_many_arguments)]
fn put_wall_sheets(
    x: &mut Exploded,
    name: &str,
    board: &str,
    edge: &str,
    o: [i64; 3],
    [w, h]: [i64; 2],
    min_cols: i64,
    min_rows: i64,
    gap: i64,
    band: (i64, i64),
    role: Role,
    book: &PriceBook,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let t = book.board(board).map_or(17, |b| b.thickness).max(1);
    let (sl, sw) = sheet_limits(book, board);
    let cols = min_cols.max(div_ceil(w, sw)).max(1);
    let rows = min_rows.max(div_ceil(h, sl)).max(1);
    let gx = if w - gap * (cols - 1) >= cols * 40 { gap } else { 0 };
    let gy = if h - gap * (rows - 1) >= rows * 40 { gap } else { 0 };
    let mut py = o[1];
    for ph in split_even(h - gy * (rows - 1), rows) {
        let mut px = o[0];
        for pw in split_even(w - gx * (cols - 1), cols) {
            x.put(name, board, t, ph, pw, edge, band, at([px, py, o[2]], Axis::Y, Axis::X, role));
            px += pw + gx;
        }
        py += ph + gy;
    }
}

/// Mảng lam sóng đứng: 1 tấm nền `lam-song` chuẩn m² (khớp tuyệt đối bảng cắt == 3D) + hệ nan 3D nổi sắc nét.
#[allow(clippy::too_many_arguments)]
fn put_fluted_zone(
    x: &mut Exploded,
    s: &Spec,
    book: &PriceBook,
    x0: i64,
    y0: i64,
    z0: i64,
    w: i64,
    h: i64,
    depth: i64,
) {
    if w < 40 || h < 80 {
        return;
    }
    let (lb, tl) = area_board(x, book, "lam-song", &s.front, "mảng lam sóng");
    if book.board(lb).is_some_and(|b| b.by_area) {
        x.put("Mảng lam sóng", lb, tl, h, w, "", (0, 0), at([x0, y0, z0], Axis::Y, Axis::X, Role::TrimDark));
    } else {
        put_wall_sheets(x, "Mảng lam sóng", lb, &s.front_edge, [x0, y0, z0], [w, h], 1, 1, 0, (2, 2), Role::Front, book);
        return;
    }
    let rib_d = (depth - tl).clamp(10, 22);
    let pitch = (w / 48).max(34);
    let count = (w / pitch).clamp(2, 52);
    let step = w as f64 / count as f64;
    let rib_w = ((step * 0.62).round() as i64).clamp(14, 34);
    let inset = ((step - rib_w as f64) / 2.0).round() as i64;
    for k in 0..count {
        let rx = x0 + (k as f64 * step).round() as i64 + inset;
        let rw = rib_w.min(x0 + w - rx);
        if rw >= 8 {
            x.show_mat(Role::TrimFront, [rx, y0, z0 + tl], [rw, h, rib_d], Axis::Y, Motion::Fixed);
        }
    }
}

/// Khung xương đỡ vách tính theo m² (làm tròn lên nguyên m²).
fn wall_framing(x: &mut Exploded, book: &PriceBook, area_mm2: i64) {
    let m2_cnt = div_ceil(area_mm2.max(1), 1_000_000).max(1);
    hw_safe(x, book, "khung-xuong", m2_cnt, "hệ khung xương vách");
}

fn explode_wall(x: &mut Exploded, s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) {
    use Axis::*;
    if w < 400 || h < 600 {
        x.warn("Vách ốp / vách ngăn cần Dài ≥ 400 mm và Cao ≥ 600 mm");
        return;
    }
    let thick = |id: &str| book.board(id).map_or(17, |b| b.thickness).max(1);
    let f = if s.front.is_empty() { s.carcass.as_str() } else { s.front.as_str() };
    let fe = if s.front.is_empty() { s.edge.as_str() } else { s.front_edge.as_str() };
    let c = if s.carcass.is_empty() { f } else { s.carcass.as_str() };
    let e = if s.edge.is_empty() { fe } else { s.edge.as_str() };
    let (tf, tc) = (thick(f), thick(c));
    let d_cap = d.max(20);
    x.unit = 0;

    match s.wall_style {
        WallStyle::TvMarble => {
            wall_framing(x, book, w * h);
            let wing = (w * 21 / 100).clamp(120, ((w - 280) / 2).max(120)).min(780);
            let mid = w - 2 * wing;
            let (stone_b, ts) = area_board(x, book, "pvc-da", c, "mảng đá vân mây");
            let slat_d = (d_cap - 14).clamp(18, 34).min(d_cap);
            let slat_z = 4.min((d_cap - slat_d).max(0));
            put_fluted_zone(x, s, book, 0, 0, slat_z, wing, h, slat_d);
            put_fluted_zone(x, s, book, wing + mid, 0, slat_z, wing, h, slat_d);
            // Cốt MDF đỡ tấm đá vân mây ở giữa nằm gọn trong phủ bì d.
            let stone_z = (d_cap - ts).max(0);
            let sub_z = (stone_z - tc).max(0);
            if mid > 40 && sub_z + tc <= d_cap {
                put_wall_sheets(x, "Tấm cốt đỡ đá", c, e, [wing + 12, 0, sub_z], [mid - 24, h], 1, 1, 0, (1, 1), Role::Carcass, book);
            }
            let panels = if s.modules > 0 { s.modules.clamp(1, 4) } else if mid > 1800 { 2 } else { 1 };
            let mut sx = wing + 10;
            for sw in split_even((mid - 20).max(40), panels) {
                x.put("Mảng đá vân mây", stone_b, ts, h, sw, "", (0, 0), at([sx, 0, stone_z], Y, X, Role::Insert));
                sx += sw;
            }
            for gx in [wing + 2, wing + mid - 10] {
                x.show(Role::TrimGold, [gx, 0, stone_z.min((d_cap - 8).max(0))], [8, h, 8], Motion::Fixed);
            }
            run_safe(x, book, "nep-inox", 2 * h + 2 * mid, "nẹp inox trang trí");
            if s.led {
                led_strip(x, book, [wing - 4, 20, sub_z], [10, h - 40, 10]);
                led_strip(x, book, [wing + mid - 6, 20, sub_z], [10, h - 40, 10]);
            }
        }
        WallStyle::FullSlats => {
            wall_framing(x, book, w * h);
            let bays = if s.modules > 0 { s.modules.clamp(1, 8) } else { (w / 720).clamp(2, 5) };
            let trim_w = 10;
            let usable = w - trim_w * (bays - 1);
            let slat_d = (d_cap - 4).clamp(18, 38).min(d_cap);
            let slat_z = (d_cap - slat_d).min(4);
            let mut px = 0;
            for (i, bw) in split_even(usable, bays).into_iter().enumerate() {
                put_fluted_zone(x, s, book, px, 0, slat_z, bw, h, slat_d);
                px += bw;
                if i + 1 < bays as usize {
                    x.show(Role::TrimGold, [px, 0, slat_z], [trim_w, h, slat_d], Motion::Fixed);
                    px += trim_w;
                }
            }
            x.show(Role::TrimGold, [0, h - 14, slat_z], [w, 12, slat_d], Motion::Fixed);
            x.show(Role::TrimGold, [0, 0, slat_z], [w, 14, slat_d], Motion::Fixed);
            run_safe(x, book, "nep-inox", (bays - 1) * h + 2 * w, "nẹp chỉ inox PVD");
            if s.led {
                led_strip(x, book, [2, 20, slat_z], [8, h - 40, 10]);
                led_strip(x, book, [w - 10, 20, slat_z], [8, h - 40, 10]);
            }
        }
        WallStyle::ShadowGap => {
            wall_framing(x, book, w * h);
            let face_z = (d_cap - tf).max(0);
            if face_z > 0 {
                x.show(Role::TrimDark, [0, 0, 0], [w, h, face_z], Motion::Fixed);
            }
            let cols = if s.modules > 0 { s.modules.clamp(1, 10) } else { div_ceil(w, 950).max(3) };
            let (sl, _) = sheet_limits(book, f);
            let rows = div_ceil(h, sl).max(2);
            put_wall_sheets(x, "Tấm ốp vách", f, fe, [0, 0, face_z], [w, h], cols, rows, 10, (2, 2), Role::Front, book);
            let run_mm = (cols - 1) * h + (rows - 1) * w;
            run_safe(x, book, "nep-inox", run_mm, "nẹp ron âm đen");
            if s.led {
                led_strip(x, book, [10, h - 12, (face_z - 8).max(0)], [w - 20, 10, 10]);
            }
        }
        WallStyle::Headboard => {
            wall_framing(x, book, w * h);
            let pad_h = (if s.plinth >= 500 { s.plinth } else { h * 43 / 100 }).clamp(220, (h - 200).max(220));
            let top_h = h - pad_h;
            let (pad_b, tp) = area_board(x, book, "boc-ni", c, "mảng ốp bọc nỉ/da");
            let pad_z = (d_cap - tp).max(0);
            let back_z = (pad_z.saturating_sub(4)).min((d_cap - tf).max(0));
            // Phần ốp gỗ phía trên đầu giường.
            put_wall_sheets(x, "Tấm ốp vách trên", f, fe, [0, pad_h, back_z], [w, top_h], 3, 1, 6, (2, 2), Role::Front, book);
            x.show(Role::TrimGold, [0, pad_h - 8, back_z + tf.min(16)], [w, 12, 12], Motion::Fixed);
            // Mảng bọc nỉ / da mút chia ô bo tròn phía dưới (dùng đúng bề dày tp của `boc-ni`).
            let pads = if s.modules > 0 { s.modules.clamp(2, 10) } else { (w / 540).clamp(4, 7) };
            let trim_w = 10;
            let mut px = 0;
            for (i, pw) in split_even(w - trim_w * (pads - 1), pads).into_iter().enumerate() {
                x.put("Mảng bọc nỉ / da", pad_b, tp, (pad_h - 10).max(80), pw, "", (0, 0), at([px, 0, pad_z], Y, X, Role::Cushion));
                px += pw;
                if i + 1 < pads as usize {
                    x.show(Role::TrimGold, [px, 0, pad_z + 4], [trim_w, (pad_h - 10).max(80), (tp - 6).max(8)], Motion::Fixed);
                    px += trim_w;
                }
            }
            run_safe(x, book, "nep-inox", w + (pads - 1) * pad_h, "nẹp chỉ đồng PVD");
            if s.led {
                led_strip(x, book, [30, pad_h + 6, (back_z + tf).min((d_cap - 10).max(0))], [w - 60, 10, 10]);
            }
        }
        WallStyle::Wainscot => {
            wall_framing(x, book, w * h);
            let mold_d = 16.min((d_cap - tf).max(0));
            let sub_z = (d_cap - tf - mold_d).max(0);
            put_wall_sheets(x, "Tấm nền phào chỉ", f, fe, [0, 0, sub_z], [w, h], 2, 1, 0, (2, 2), Role::Front, book);
            let face_z = sub_z + tf;
            let dado = (if s.plinth >= 400 { s.plinth } else { h * 34 / 100 }).clamp(220, (h - 240).max(220));
            let base_h = 90.min(dado / 3);
            let crown_h = 65.min((h - dado) / 4);
            let md = mold_d.max(8);
            x.show_mat(Role::TrimFront, [0, 0, face_z], [w, base_h, md], Axis::X, Motion::Fixed);
            x.show_mat(Role::TrimFront, [0, dado - 20, face_z], [w, 40, md], Axis::X, Motion::Fixed);
            x.show_mat(Role::TrimFront, [0, h - crown_h, face_z], [w, crown_h, md], Axis::X, Motion::Fixed);
            let bays = if s.modules > 0 { s.modules.clamp(1, 8) } else { (w / 740).clamp(2, 6) };
            let mut mold_mm = 3 * w;
            let mut draw_frame = |x: &mut Exploded, fx: i64, fy: i64, fw: i64, fh: i64| {
                if fw < 120 || fh < 120 {
                    return;
                }
                let bar = 26;
                x.show_mat(Role::TrimFront, [fx, fy, face_z], [fw, bar, md], Axis::X, Motion::Fixed);
                x.show_mat(Role::TrimFront, [fx, fy + fh - bar, face_z], [fw, bar, md], Axis::X, Motion::Fixed);
                x.show_mat(Role::TrimFront, [fx, fy + bar, face_z], [bar, fh - 2 * bar, md], Axis::Y, Motion::Fixed);
                x.show_mat(Role::TrimFront, [fx + fw - bar, fy + bar, face_z], [bar, fh - 2 * bar, md], Axis::Y, Motion::Fixed);
                mold_mm += 2 * (fw + fh);
            };
            let margin = 75.min(w / (bays * 5));
            let mut bx = 0;
            for bw in split_even(w, bays) {
                let fw = bw - 2 * margin;
                draw_frame(x, bx + margin, dado + 75, fw, h - crown_h - dado - 150);
                draw_frame(x, bx + margin, base_h + 60, fw, dado - base_h - 135);
                bx += bw;
            }
            run_safe(x, book, "phao-chi", mold_mm, "phào chỉ tân cổ điển");
            if s.led {
                led_strip(x, book, [20, h - crown_h - 10, face_z], [w - 40, 8, 8]);
            }
        }
        WallStyle::FlutedArch => {
            wall_framing(x, book, w * h);
            let wing = (w * 23 / 100).clamp(120, ((w - 300) / 2).max(120)).min(700);
            let mid = w - 2 * wing;
            let slat_d = (d_cap - 8).clamp(18, 38).min(d_cap);
            let slat_z = (d_cap - slat_d).min(6);
            put_fluted_zone(x, s, book, 0, 0, slat_z, wing, h, slat_d);
            put_fluted_zone(x, s, book, wing + mid, 0, slat_z, wing, h, slat_d);
            let back_z = 6.min((d_cap - tf).max(0));
            put_wall_sheets(x, "Tấm nền vách vòm", f, fe, [wing, 0, back_z], [mid, h], 1, 1, 0, (2, 2), Role::Front, book);
            let arch_z = back_z + tf;
            let arch_d = (d_cap - arch_z).clamp(12, 36);
            let side_p = 75.min(mid / 8).max(28);
            let top_cap = 80.min(h / 7);
            let arch_h = (mid / 3).clamp(top_cap + 40, (h / 3).max(top_cap + 40)).min(420);
            x.show_mat(Role::TrimFront, [wing, 0, arch_z], [side_p, (h - arch_h).max(40), arch_d], Axis::Y, Motion::Fixed);
            x.show_mat(Role::TrimFront, [wing + mid - side_p, 0, arch_z], [side_p, (h - arch_h).max(40), arch_d], Axis::Y, Motion::Fixed);
            x.show_mat(Role::TrimFront, [wing, h - top_cap, arch_z], [mid, top_cap, arch_d], Axis::X, Motion::Fixed);
            let steps = 5;
            for k in 0..steps {
                let frac = (k as f64 + 1.0) / steps as f64;
                let dy = h - arch_h + (arch_h - top_cap) * k / steps;
                let sh = ((arch_h - top_cap) / steps).max(12) + 2;
                let reach = (side_p as f64 + (mid as f64 / 2.0 - side_p as f64) * (1.0 - (1.0 - frac * frac).max(0.0).sqrt())).round() as i64;
                if reach > 10 && dy + sh <= h {
                    x.show_mat(Role::TrimFront, [wing, dy, arch_z], [reach, sh, arch_d], Axis::X, Motion::Fixed);
                    x.show_mat(Role::TrimFront, [wing + mid - reach, dy, arch_z], [reach, sh, arch_d], Axis::X, Motion::Fixed);
                }
            }
            if s.led && h > arch_h + 80 {
                led_strip(x, book, [wing + side_p + 2, 40, arch_z], [10, h - arch_h - 40, 10]);
                led_strip(x, book, [wing + mid - side_p - 12, 40, arch_z], [10, h - arch_h - 40, 10]);
                if mid > 2 * side_p + 100 {
                    led_strip(x, book, [wing + side_p + 40, h - top_cap - 12, arch_z], [mid - 2 * side_p - 80, 10, 10]);
                }
            }
        }
        WallStyle::MirrorGlass => {
            wall_framing(x, book, w * h);
            let bays = if s.modules > 0 { s.modules.clamp(2, 8) } else { (w / 620).clamp(3, 5) };
            let mullion = 22;
            let (glass_b, tg) = area_board(x, book, "kinh-soc", c, "gương thủy trà / kính sọc");
            let frame_d = 22.min(d_cap);
            let frame_z = (d_cap - frame_d).max(0);
            let glass_z = (frame_z + (frame_d - tg) / 2).min((d_cap - tg).max(0));
            let wood_z = (d_cap - tf).max(0);
            let trans_y = (h * 70 / 100).clamp(240, (h - 180).max(240));
            x.show(Role::TrimDark, [0, 0, frame_z], [w, mullion, frame_d], Motion::Fixed);
            x.show(Role::TrimDark, [0, h - mullion, frame_z], [w, mullion, frame_d], Motion::Fixed);
            x.show(Role::TrimDark, [0, trans_y, frame_z], [w, mullion - 4, frame_d], Motion::Fixed);
            let alu_mm = 3 * w + (bays + 1) * h;
            let mut px = 0;
            let inner_w = w - mullion * (bays + 1);
            for (i, bw) in split_even(inner_w, bays).into_iter().enumerate() {
                x.show(Role::TrimDark, [px, 0, frame_z], [mullion, h, frame_d], Motion::Fixed);
                px += mullion;
                let is_wood = bays >= 4 && (i == 0 || i + 1 == bays as usize);
                if is_wood {
                    put_wall_sheets(x, "Tấm ốp gỗ khung nhôm", f, fe, [px, mullion, wood_z], [bw, h - 2 * mullion], 1, 1, 0, (2, 2), Role::Front, book);
                } else {
                    let bot_h = (trans_y - mullion).max(60);
                    let top_h = (h - mullion - (trans_y + mullion - 4)).max(60);
                    x.put("Gương thủy trà / kính sọc", glass_b, tg, bot_h, bw, "", (0, 0), at([px, mullion, glass_z], Y, X, Role::Insert));
                    x.put("Gương thủy trà / kính sọc", glass_b, tg, top_h, bw, "", (0, 0), at([px, trans_y + mullion - 4, glass_z], Y, X, Role::Insert));
                }
                px += bw;
            }
            x.show(Role::TrimDark, [px, 0, frame_z], [mullion, h, frame_d], Motion::Fixed);
            run_safe(x, book, "nep-inox", alu_mm, "hệ khung nẹp nhôm đen");
            if s.led {
                led_strip(x, book, [mullion + 10, h - mullion - 12, frame_z], [w - 2 * mullion - 20, 10, 10]);
            }
        }
        WallStyle::LayeredNiche => {
            wall_framing(x, book, w * h);
            let niche_w = (w * 30 / 100).clamp(240, (w - 300).max(240)).min(920);
            let main_w = w - niche_w;
            let niche_d = d_cap;
            let tb = if s.back.is_empty() { tc } else { thick(&s.back) };
            let back_b = if s.back.is_empty() { c } else { s.back.as_str() };
            let step_z = (niche_d * 38 / 100).clamp(18, 90).min((niche_d - tf).max(0));
            if step_z > 0 {
                x.show(Role::TrimDark, [0, 0, 0], [main_w, h, step_z], Motion::Fixed);
            }
            put_wall_sheets(x, "Tấm vách giật cấp", f, fe, [0, 0, step_z], [main_w - 20, h], 2, 1, 8, (2, 2), Role::Front, book);
            x.show(Role::TrimGold, [main_w - 20, 0, (step_z + tf - 8).min((niche_d - 10).max(0))], [10, h, 10], Motion::Fixed);
            run_safe(x, book, "nep-inox", h, "nẹp inox cạnh giật cấp");
            if s.led {
                led_strip(x, book, [main_w - 16, 20, (step_z - 10).max(0)], [10, h - 40, 10]);
            }
            // Cột hốc kệ trang trí bên phải: thùng gỗ thực (2 hồi, đáy, nóc, hậu, các đợt LED).
            if niche_d > tb + 30 {
                x.open_unit();
                let (sl, _) = sheet_limits(book, c);
                let tiers = div_ceil(h, sl);
                let mut ty = 0;
                for th in split_even(h, tiers) {
                    for sx in [main_w, w - tc] {
                        x.put("Hồi hốc kệ", c, tc, th, niche_d - tb, e, (1, 0), at([sx, ty, tb], Y, Z, Role::Carcass));
                    }
                    x.put("Hậu hốc kệ", back_b, tb, th, niche_w, "", (0, 0), at([main_w, ty, 0], Y, X, Role::Back));
                    ty += th;
                }
                let inner_w = niche_w - 2 * tc;
                x.put("Đáy hốc kệ", c, tc, inner_w, niche_d - tb, e, (1, 0), at([main_w + tc, 0, tb], X, Z, Role::Carcass));
                x.put("Nóc hốc kệ", c, tc, inner_w, niche_d - tb, e, (1, 0), at([main_w + tc, h - tc, tb], X, Z, Role::Carcass));
                let shelves = if s.modules > 0 { s.modules.clamp(2, 7) } else { (h / 550).clamp(2, 4) };
                for k in 1..=shelves {
                    let sy = k * (h - tc) / (shelves + 1);
                    x.put("Đợt hốc kệ", f, tf, inner_w, niche_d - tb - 10, fe, (1, 0), at([main_w + tc, sy, tb], X, Z, Role::Front));
                    if s.led {
                        led_strip(x, book, [main_w + tc + 10, sy - 8, (niche_d - 38).max(tb)], [inner_w - 20, 8, 12]);
                    }
                }
                if s.led {
                    led_strip(x, book, [main_w + tc + 10, h - tc - 8, (niche_d - 38).max(tb)], [inner_w - 20, 8, 12]);
                }
                x.unit = 0;
            }
        }
        WallStyle::DividerCnc => {
            let has_base = d >= 180 && s.plinth >= 180 && w >= 600 && h >= 900;
            let base_h = if has_base { s.plinth.clamp(220, (h - 400).max(220)).min(750) } else { 0 };
            if has_base {
                let tb = if s.back.is_empty() { 0 } else { thick(&s.back) };
                let zb = tb;
                let depth = (d - tf - zb).max(120);
                let zf = zb + depth;
                let box_h = base_h - tf;
                let (sl_f, _) = sheet_limits(book, f);
                let mut tx = 0;
                for tw in split_even(w, div_ceil(w, sl_f)) {
                    x.put("Nóc tủ", f, tf, tw, d, fe, (2, 2), at([tx, box_h, 0], X, Z, Role::Front));
                    tx += tw;
                }
                let bays = if w >= 1000 { div_ceil(w, 900).max(2) } else { 1 };
                let inner_h = box_h - 40 - tc;
                let drw_ok = depth >= 260 && inner_h >= 140;
                let mut bx0 = 0;
                for (i, bw_full) in split_even(w, bays).into_iter().enumerate() {
                    x.open_unit();
                    let wi = bw_full - 2 * tc;
                    for sx in [bx0, bx0 + bw_full - tc] {
                        x.put("Hồi tủ", c, tc, box_h, depth, e, (1, 2), at([sx, 0, zb], Y, Z, Role::Carcass));
                    }
                    x.put("Đáy tủ", c, tc, wi, depth, e, (1, 0), at([bx0 + tc, 40, zb], X, Z, Role::Carcass));
                    x.put("Len chân", c, tc, wi, 40, e, (1, 0), at([bx0 + tc, 0, (zf - 30).max(zb)], X, Y, Role::Carcass));
                    if !s.back.is_empty() && tb > 0 {
                        x.put("Hậu tủ", &s.back, tb, box_h, bw_full, "", (0, 0), at([bx0, 0, 0], Y, X, Role::Back));
                    }
                    let fw = bw_full - GAP;
                    let fx = bx0 + GAP / 2;
                    let fh = box_h - 40 - GAP;
                    if drw_ok && wi >= 140 {
                        let bh = (inner_h - 40).clamp(110, DRAWER_BOX_H);
                        let mot = Motion::Slide((depth / 2).clamp(160, 260));
                        drawer_box(x, s, &s.slide, wi, depth, bh, tc, tb, [bx0 + tc, 40 + tc + 20, zb], mot);
                        let bar = Some(([fx + (fw - 140.min(fw / 2)) / 2, 40 + fh / 2 - 6, zf + tf], [140.min(fw / 2), 12, 24]));
                        front(x, s, book, Face { name: "Mặt ngăn kéo", board: f, edge: fe, t: tf, o: [fx, 40 + 1, zf], w: fw, h: fh, motion: mot, look: (DoorStyle::Flat, Pull::Bar), bar, side: 3, end: 3 });
                        x.grips();
                    } else {
                        let left = i % 2 == 0;
                        let mot = Motion::Swing(if left { fx } else { fx + fw }, left, false);
                        front(x, s, book, Face { name: "Cánh tủ", board: f, edge: fe, t: tf, o: [fx, 40 + 1, zf], w: fw, h: fh, motion: mot, look: (DoorStyle::Flat, Pull::Push), bar: None, side: u8::from(left), end: u8::from(left) });
                        x.hw(&s.hinge, 2);
                        x.grips();
                    }
                    bx0 += bw_full;
                }
                x.unit = 0;
            }
            let scr_h = h - base_h;
            let (cnc_b, tcnc) = area_board(x, book, "mdf-cnc", f, "tấm hoa văn CNC");
            let scr_d = if has_base { (d / 3).clamp(48, 80).min(d) } else { d_cap.clamp(tcnc.max(tf), 90).min(d_cap) };
            let scr_z = ((d_cap - scr_d) / 2).max(0);
            let frame = 40;
            let (sl, _) = sheet_limits(book, f);
            for sx in [0, w - frame] {
                put_wall_sheets(x, "Khung đứng vách ngăn", f, fe, [sx, base_h, scr_z], [frame, scr_h], 1, 1, 0, (2, 2), Role::Front, book);
            }
            let inner_w = w - 2 * frame;
            if inner_w > 60 {
                let segs = div_ceil(inner_w, sl);
                let mut rx = frame;
                for rw in split_even(inner_w, segs) {
                    x.put("Khung ngang vách ngăn", f, tf, rw, scr_d, fe, (2, 2), at([rx, h - tf, scr_z], X, Z, Role::Front));
                    if !has_base {
                        x.put("Khung ngang vách ngăn", f, tf, rw, scr_d, fe, (2, 2), at([rx, base_h, scr_z], X, Z, Role::Front));
                    }
                    rx += rw;
                }
            }
            let inner_y0 = base_h + if has_base { 0 } else { tf };
            let inner_h = h - tf - inner_y0;
            let cnc_z = (scr_z + (scr_d - tcnc).max(0) / 2).min((d_cap - tcnc).max(0));
            if inner_w <= 720 {
                x.put("Vách CNC hoa văn", cnc_b, tcnc, inner_h, inner_w, "", (0, 0), at([frame, inner_y0, cnc_z], Y, X, Role::Insert));
            } else {
                let slat_w = inner_w * 48 / 100;
                let cnc_w = inner_w - slat_w - frame;
                let n_slats = if s.modules > 0 { s.modules.clamp(3, 16) } else { (slat_w / 85).clamp(4, 12) };
                let step = slat_w as f64 / (n_slats + 1) as f64;
                let rows = div_ceil(inner_h, sl);
                for k in 1..=n_slats {
                    let nx = frame + (k as f64 * step).round() as i64 - tf / 2;
                    let mut ny = inner_y0;
                    for sh in split_even(inner_h, rows) {
                        x.put("Nan đứng vách ngăn", f, tf, sh, scr_d, fe, (2, 2), at([nx, ny, scr_z], Y, Z, Role::Front));
                        ny += sh;
                    }
                }
                put_wall_sheets(x, "Khung đứng giữa", f, fe, [frame + slat_w, inner_y0, scr_z], [frame, inner_h], 1, 1, 0, (2, 2), Role::Front, book);
                if cnc_w > 80 {
                    x.put("Vách CNC hoa văn", cnc_b, tcnc, inner_h, cnc_w, "", (0, 0), at([frame + slat_w + frame, inner_y0, cnc_z], Y, X, Role::Insert));
                }
            }
            if !has_base {
                hw_safe(x, book, "khung-xuong", div_ceil(w * h, 2_000_000).max(1), "phụ kiện cố định vách ngăn");
            }
        }
        WallStyle::ConcreteWood => {
            wall_framing(x, book, w * h);
            let wood_w = (w * 34 / 100).clamp(200, (w - 280).max(200)).min(1100);
            let stone_w = w - wood_w;
            let (stone_b, ts) = area_board(x, book, "pvc-da", c, "tấm ốp bê tông / đá xám");
            let stone_z = (d_cap - ts).max(0);
            if stone_z > 0 {
                x.show(Role::TrimDark, [0, 0, 0], [stone_w, h, stone_z], Motion::Fixed);
            }
            let cols = if s.modules > 0 { s.modules.clamp(1, 5) } else { (stone_w / 850).clamp(2, 3) };
            let rows = (h / 1100).clamp(2, 3);
            let gap = 8;
            let mut py = 0;
            for ph in split_even(h - gap * (rows - 1), rows) {
                let mut px = 0;
                for pw in split_even(stone_w - gap * (cols - 1), cols) {
                    x.put("Tấm bê tông / đá xám", stone_b, ts, ph, pw, "", (0, 0), at([px, py, stone_z], Y, X, Role::Insert));
                    px += pw + gap;
                }
                py += ph + gap;
            }
            let slat_d = (d_cap - 6).clamp(18, 38).min(d_cap);
            put_fluted_zone(x, s, book, stone_w + 8, 0, (d_cap - slat_d).min(6), wood_w - 8, h, slat_d);
            run_safe(x, book, "nep-inox", (cols - 1) * h + (rows - 1) * stone_w + h, "nẹp ron đen");
            if s.led {
                led_strip(x, book, [stone_w - 2, 20, stone_z.min((d_cap - 12).max(0))], [10, h - 40, 12]);
            }
        }
        WallStyle::HiddenDoor => {
            let door_w = if w >= 1650 { 860 } else { (w / 2).clamp(320, (w - 160).max(320)).min(860) };
            let door_h = (h - 160).clamp(360, (h - 60).max(360)).min(2200);
            let door_x = ((w - door_w) * 32 / 100).clamp(60, (w - door_w - 60).max(60));
            let gap = 4;
            let wall_area = (w * h - door_w * door_h).max(500_000);
            wall_framing(x, book, wall_area);
            let face_z = (d_cap - tf).max(0);
            let inner_z = (face_z - tf).max(0);
            if face_z > 0 {
                x.show(Role::TrimDark, [0, 0, 0], [door_x, h, face_z], Motion::Fixed);
                x.show(Role::TrimDark, [door_x + door_w, 0, 0], [w - door_x - door_w, h, face_z], Motion::Fixed);
                x.show(Role::TrimDark, [door_x, door_h, 0], [door_w, h - door_h, face_z], Motion::Fixed);
            }
            for jx in [door_x - tc, door_x + door_w] {
                if jx >= 0 && jx + tc <= w && tc <= d_cap {
                    put_wall_sheets(x, "Khung bao cửa ẩn", c, e, [jx, 0, 0], [tc, door_h], 1, 1, 0, (1, 0), Role::Carcass, book);
                }
            }
            if door_x - gap > 60 {
                put_wall_sheets(x, "Tấm ốp vách trái", f, fe, [0, 0, face_z], [door_x - gap, h], 1, 1, 6, (2, 2), Role::Front, book);
            }
            let right_x = door_x + door_w + gap;
            if w - right_x > 60 {
                put_wall_sheets(x, "Tấm ốp vách phải", f, fe, [right_x, 0, face_z], [w - right_x, h], 2, 1, 6, (2, 2), Role::Front, book);
            }
            if h - (door_h + gap) > 60 {
                put_wall_sheets(x, "Tấm trán trên cửa ẩn", f, fe, [door_x, door_h + gap, face_z], [door_w, h - door_h - gap], 1, 1, 0, (2, 2), Role::Front, book);
            }
            let swing = Motion::Swing(door_x, true, false);
            let wide_e = book.wide_edge_for(fe);
            x.put("Cánh cửa ẩn (mặt ngoài)", f, tf, door_h, door_w, &wide_e, (2, 2), At { motion: swing, ..at([door_x, 0, face_z], Y, X, Role::Front) });
            if face_z >= tf {
                x.put("Cánh cửa ẩn (lớp trong)", f, tf, door_h, door_w, "", (0, 0), At { motion: swing, ..at([door_x, 0, inner_z], Y, X, Role::Front) });
            }
            let hy = 1000.min(door_h - 140).max(160);
            x.show(Role::TrimDark, [door_x + door_w - 68, hy - 18, face_z + tf], [28, 36, 10], swing);
            x.show(Role::Handle, [door_x + door_w - 155, hy - 8, face_z + tf + 12], [105, 16, 16], swing);
            hw_safe(x, book, "bl-am", 3, "bản lề âm 3D cửa ẩn");
            hw_safe(x, book, "khoa-cua", 1, "khóa từ cửa ẩn");
            run_safe(x, book, "nep-inox", 2 * door_h + door_w, "nẹp khuôn giấu cửa ẩn");
            if s.led {
                led_strip(x, book, [10, h - 12, (face_z - 8).max(0)], [w - 20, 10, 10]);
            }
        }
        WallStyle::AltarWall => {
            wall_framing(x, book, w * h);
            let side_w = (w * 17 / 100).clamp(110, ((w - 320) / 2).max(110)).min(320);
            let mid_w = w - 2 * side_w;
            let frame_w = 34;
            let (cnc_b, tcnc) = area_board(x, book, "mdf-cnc", f, "hoa văn CNC vách thờ");
            let back_z = 6.min((d_cap - tf).max(0));
            let face_z = (d_cap - tf).max(0);
            let cnc_z = (d_cap - tcnc).max(0);
            put_wall_sheets(x, "Tấm hậu vách thờ", f, fe, [side_w, 0, back_z], [mid_w, h], 2, 1, 4, (2, 2), Role::Front, book);
            for (is_r, sx) in [(false, 0), (true, w - side_w)] {
                let outer_x = if is_r { w - frame_w } else { 0 };
                let inner_x = if is_r { sx } else { sx + side_w - frame_w };
                put_wall_sheets(x, "Khung đứng vách thờ", f, fe, [outer_x, 0, face_z], [frame_w, h], 1, 1, 0, (2, 2), Role::Front, book);
                put_wall_sheets(x, "Khung đứng vách thờ", f, fe, [inner_x, 0, face_z], [frame_w, h], 1, 1, 0, (2, 2), Role::Front, book);
                let cw = side_w - 2 * frame_w;
                if cw >= 40 && h > 100 {
                    x.put("Vách CNC phòng thờ", cnc_b, tcnc, h - 80, cw, "", (0, 0), at([sx + frame_w, 40, cnc_z], Y, X, Role::Insert));
                }
            }
            let val_h = 200.min(h / 7).max(60);
            x.put("Diềm CNC chữ Vạn", cnc_b, tcnc, val_h, mid_w, "", (0, 0), at([side_w, h - val_h, cnc_z], Y, X, Role::Insert));
            x.show_mat(Role::TrimFront, [side_w, h - val_h - 24, face_z], [mid_w, 24, tf], Axis::X, Motion::Fixed);
            let halo_d = (mid_w * 56 / 100).clamp(220, (h - val_h - 120).max(220)).min(740);
            let halo_y = (h * 64 / 100 - halo_d / 2).clamp(60, (h - val_h - halo_d - 30).max(60));
            let halo_z = (back_z + tf).min((d_cap - 24).max(0));
            x.show(Role::Halo, [(w - halo_d) / 2, halo_y, halo_z], [halo_d, halo_d, 24], Motion::Fixed);
            hw_safe(x, book, "truc-chi", 1, "tranh Trúc Chỉ LED");
            if s.led {
                led_strip(x, book, [side_w + 16, h - val_h - 32, (face_z - 6).max(0)], [mid_w - 32, 8, 10]);
            }
        }
    }
}

// ------------------------------------------------ Bàn thờ & Tủ thờ (3 kiểu chuẩn Lỗ Ban)

fn explode_altar(x: &mut Exploded, s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) {
    use Axis::*;
    let thick = |id: &str| book.board(id).map_or(17, |b| b.thickness).max(1);
    let f = if s.front.is_empty() { s.carcass.as_str() } else { s.front.as_str() };
    let fe = if s.front.is_empty() { s.edge.as_str() } else { s.front_edge.as_str() };
    let c = if s.carcass.is_empty() { f } else { s.carcass.as_str() };
    let e = if s.edge.is_empty() { fe } else { s.edge.as_str() };
    let (tf, tc, tb) = (thick(f), thick(c), thick(&s.back));
    let wide_fe = book.wide_edge_for(fe);

    // Dựng mặt bàn thờ 2 lớp + 2 tai cuốn vểnh nhẹ đặc trưng, nằm gọn trong phủ bì w × d × h.
    let put_top_with_ears = |x: &mut Exploded, top_y: i64, ear_h: i64, name: &str| {
        let (sl, _) = sheet_limits(book, f);
        let segs = div_ceil(w, sl);
        let mut px = 0;
        for sw in split_even(w, segs) {
            x.put(name, f, tf, sw, d, &wide_fe, (2, 2), at([px, top_y - tf, 0], X, Z, Role::Front));
            x.put(name, f, tf, sw, d, "", (0, 0), at([px, top_y - 2 * tf, 0], X, Z, Role::Front));
            px += sw;
        }
        let ear_total = ear_h + tf;
        for ex in [0, w - tf] {
            let bevels = vec![
                Cut { kind: CutKind::Bevel, at: 2, a: 18.min(ear_h), b: 22, ..Cut::default() },
                Cut { kind: CutKind::Bevel, at: 3, a: 18.min(ear_h), b: 22, ..Cut::default() },
            ];
            x.shape("Tai cuốn bàn thờ", d, ear_total, bevels, DoorStyle::Flat);
            x.put("Tai cuốn bàn thờ", f, tf, d, ear_total, fe, (2, 2), at([ex, top_y - tf, 0], Z, Y, Role::Front));
        }
    };

    match s.altar_style {
        AltarStyle::Hanging => {
            if w < 480 || d < 300 || h < 180 {
                x.warn("Bàn thờ treo tường cần Dài ≥ 480, Sâu ≥ 300 và Cao ≥ 180 mm");
                return;
            }
            let ear_h = 30.min(h / 7);
            let top_y = h - ear_h;
            let top_bot = top_y - 2 * tf;
            put_top_with_ears(x, top_y, ear_h, "Mặt bàn thờ treo");

            x.open_unit();
            let inset_x = 45.min(w / 10);
            let bx = inset_x;
            let bw = w - 2 * inset_x;
            let body_h = (top_bot - 28).max(110).min(top_bot);
            let body_y = top_bot - body_h;
            let zb = if s.back.is_empty() { 0 } else { tb };
            let box_d = (d - tf - zb - 16).max(200).min(d - tf - zb);
            let zf = zb + box_d;
            for sx in [bx, bx + bw - tc] {
                x.put("Hồi tủ", c, tc, body_h, box_d, e, (1, 1), at([sx, body_y, zb], Y, Z, Role::Carcass));
            }
            let wi = bw - 2 * tc;
            x.put("Đáy tủ", c, tc, wi, box_d, e, (1, 0), at([bx + tc, body_y, zb], X, Z, Role::Carcass));
            if !s.back.is_empty() {
                x.put("Hậu tủ", &s.back, tb, body_h, bw, "", (0, 0), at([bx, body_y, 0], Y, X, Role::Back));
            }
            let drw_h = body_h - tc - 2;
            let inner_h = drw_h - tc;
            if box_d >= 260 && inner_h >= 75 {
                let bh = (inner_h - 24).clamp(70, 120);
                let mot = Motion::Slide((box_d * 55 / 100).clamp(150, 260));
                drawer_box(x, s, &s.slide, wi, box_d, bh, tc, tb, [bx + tc, body_y + tc + 12, zb], mot);
                front(x, s, book, Face {
                    name: "Mặt ngăn kéo bàn thờ", board: f, edge: fe, t: tf,
                    o: [bx + 1, body_y + 1, zf], w: bw - 2, h: drw_h - 1, motion: mot,
                    look: (DoorStyle::Flat, Pull::Slope), bar: None, side: 3, end: 3,
                });
                x.grips();
            } else {
                x.put("Mặt trước bàn thờ", f, tf, bw, drw_h, fe, (2, 2), at([bx, body_y, zf], X, Y, Role::Front));
            }
            let (cnc_b, tcnc) = area_board(x, book, "mdf-cnc", f, "yếm CNC bàn thờ");
            if body_y >= 24 && zf + tcnc <= d {
                let apron_h = body_y.clamp(24, 55);
                x.put("Yếm CNC bàn thờ", cnc_b, tcnc, apron_h, bw, "", (0, 0), at([bx, 0, zf], Y, X, Role::Insert));
            }
            x.unit = 0;
            count_wall_brackets(x, book, 2);
            if s.led {
                let sg_w = (w * 68 / 100).clamp(320, 810).min(w);
                let sg_d = (d * 85 / 100).clamp(260, 480).min(d);
                let sg_y = h + 420;
                let gx = (w - sg_w) / 2;
                let gz = (d - sg_d) / 2;
                let ft = 26;
                x.show_mat(Role::TrimFront, [gx, sg_y, gz], [sg_w, 22, ft], Axis::X, Motion::Fixed);
                x.show_mat(Role::TrimFront, [gx, sg_y, gz + sg_d - ft], [sg_w, 22, ft], Axis::X, Motion::Fixed);
                x.show_mat(Role::TrimFront, [gx, sg_y, gz + ft], [ft, 22, sg_d - 2 * ft], Axis::Z, Motion::Fixed);
                x.show_mat(Role::TrimFront, [gx + sg_w - ft, sg_y, gz + ft], [ft, 22, sg_d - 2 * ft], Axis::Z, Motion::Fixed);
                x.show_mat(Role::CncDecor, [gx + ft, sg_y + 4, gz + ft], [sg_w - 2 * ft, 14, sg_d - 2 * ft], Axis::X, Motion::Fixed);
                hw_safe(x, book, "chan-khoi", 1, "tấm chống ám khói CNC");
            }
        }
        AltarStyle::Standing => {
            if w < 680 || d < 420 || h < 850 {
                x.warn("Bàn thờ đứng cần Dài ≥ 680, Sâu ≥ 420 và Cao ≥ 850 mm");
                return;
            }
            let ear_h = 34;
            let top_y = h - ear_h;
            let top_bot = top_y - 2 * tf;
            put_top_with_ears(x, top_y, ear_h, "Mặt bàn thờ");

            let leg_w = 54;
            let leg_h = top_bot;
            let ins = 22;
            for lx in [ins, w - ins - leg_w] {
                for lz in [ins, d - ins - leg_w] {
                    x.put("Chân bàn thờ", f, tf, leg_h, leg_w, fe, (2, 2), at([lx, 0, lz], Y, X, Role::Front));
                    x.put("Chân bàn thờ (ốp cạnh)", f, tf, leg_h, leg_w - tf, fe, (2, 2), at([lx + if lx < w / 2 { 0 } else { leg_w - tf }, 0, lz + tf], Y, Z, Role::Front));
                }
            }
            let apron_h = 150.min(leg_h / 5);
            let apron_y = top_bot - apron_h;
            let span_x = w - 2 * ins - 2 * leg_w;
            let span_z = d - 2 * ins - 2 * leg_w;
            let rail_h = 36;
            x.put("Yếm trên bàn thờ", f, tf, span_x, rail_h, fe, (2, 2), at([ins + leg_w, top_bot - rail_h, d - ins - tf], X, Y, Role::Front));
            x.put("Yếm dưới bàn thờ", f, tf, span_x, rail_h, fe, (2, 2), at([ins + leg_w, apron_y, d - ins - tf], X, Y, Role::Front));
            let (cnc_b, tcnc) = area_board(x, book, "mdf-cnc", f, "hoa văn CNC yếm bàn thờ");
            let cnc_h = apron_h - 2 * rail_h;
            if cnc_h >= 40 && span_x > 120 {
                x.put("Yếm CNC bàn thờ", cnc_b, tcnc, cnc_h, span_x, "", (0, 0), at([ins + leg_w, apron_y + rail_h, d - ins - tcnc], Y, X, Role::Insert));
            }
            for sx in [ins, w - ins - tf] {
                x.put("Yếm hông bàn thờ", f, tf, span_z, apron_h, fe, (2, 2), at([sx, apron_y, ins + leg_w], Z, Y, Role::Front));
            }
            x.put("Yếm hậu bàn thờ", f, tf, span_x, apron_h, fe, (2, 2), at([ins + leg_w, apron_y, ins], X, Y, Role::Front));
            let brace_y = 140;
            for sx in [ins, w - ins - tf] {
                x.put("Giằng hông bàn thờ", f, tf, span_z, 55, fe, (2, 2), at([sx, brace_y, ins + leg_w], Z, Y, Role::Front));
            }
            x.put("Giằng hậu bàn thờ", f, tf, span_x, 55, fe, (2, 2), at([ins + leg_w, brace_y, ins], X, Y, Role::Front));

            let cw = (span_x - 36).clamp(360, (w - 140).max(360));
            let cd = (d - 90).clamp(260, (d - 50).max(260));
            let ch = (h * 62 / 100).clamp(360, (apron_y - 30).max(360)).min(810);
            if cw >= 360 && cd >= 260 && ch >= 420 && ch <= apron_y - 20 {
                let cx = (w - cw) / 2;
                let cz = (d - cd - 10).max(ins + leg_w + 6).min(d - cd);
                let slide_out = Motion::Slide((cd * 75 / 100).clamp(240, 520));
                let cleg = 42;
                let ctop_bot = ch - 2 * tf;
                x.put("Mặt bàn cơm", f, tf, cw, cd, &wide_fe, (2, 2), At { motion: slide_out, ..at([cx, ch - tf, cz], X, Z, Role::Front) });
                x.put("Mặt bàn cơm", f, tf, cw, cd, "", (0, 0), At { motion: slide_out, ..at([cx, ctop_bot, cz], X, Z, Role::Front) });
                for lx in [cx + 12, cx + cw - 12 - cleg] {
                    for lz in [cz + 12, cz + cd - 12 - tf] {
                        x.put("Chân bàn cơm", f, tf, ctop_bot, cleg, fe, (2, 2), At { motion: slide_out, ..at([lx, 0, lz], Y, X, Role::Front) });
                    }
                }
                let cap_h = 85;
                x.put("Yếm bàn cơm", f, tf, cw - 24 - 2 * cleg, cap_h, fe, (2, 2), At { motion: slide_out, ..at([cx + 12 + cleg, ctop_bot - cap_h, cz + cd - 12 - tf], X, Y, Role::Front) });
                x.put("Đợt bàn cơm", c, tc, cw - 24 - 2 * cleg, cd - 48, e, (2, 2), At { motion: slide_out, ..at([cx + 12 + cleg, 160, cz + 24], X, Z, Role::Carcass) });
            }
            if s.led {
                hw_safe(x, book, "chan-khoi", 1, "tấm chống ám khói CNC");
            }
        }
        AltarStyle::Cabinet => {
            if w < 680 || d < 420 || h < 850 {
                x.warn("Tủ thờ cần Dài ≥ 680, Sâu ≥ 420 và Cao ≥ 850 mm");
                return;
            }
            let ear_h = 34;
            let top_y = h - ear_h;
            let top_bot = top_y - 2 * tf;
            put_top_with_ears(x, top_y, ear_h, "Mặt tủ thờ");

            let foot_h = if s.plinth > 0 { s.plinth.clamp(60, 220) } else { 100 };
            let body_h = top_bot - foot_h;
            let zb = if s.back.is_empty() { 0 } else { tb };
            let depth = (d - tf - zb - 10).max(260).min(d - tf - zb);
            let zf = zb + depth;
            let ins_x = 16;
            let bx = ins_x;
            let bw = w - 2 * ins_x;
            let wi = bw - 2 * tc;

            x.open_unit();
            for sx in [bx, bx + bw - tc] {
                x.put("Hồi tủ", c, tc, body_h, depth, e, (1, 1), at([sx, foot_h, zb], Y, Z, Role::Carcass));
            }
            x.put("Đáy tủ", c, tc, wi, depth, e, (1, 0), at([bx + tc, foot_h, zb], X, Z, Role::Carcass));
            if !s.back.is_empty() {
                x.put("Hậu tủ", &s.back, tb, body_h, bw, "", (0, 0), at([bx, foot_h, 0], Y, X, Role::Back));
            }
            let tray_h = 72;
            let y_tray_div = top_bot - tray_h;
            x.put("Vách ngang", c, tc, wi, depth, e, (1, 0), at([bx + tc, y_tray_div, zb], X, Z, Role::Carcass));
            let tray_slide = Motion::Slide((depth * 55 / 100).clamp(200, 340));
            x.put("Khay bày mâm cơm rút", f, tf, wi - SLIDE_CLEARANCE, depth - 16, fe, (2, 2), At { motion: tray_slide, ..at([bx + tc + SLIDE_CLEARANCE / 2, y_tray_div + tc + 12, zb + 16], X, Z, Role::Front) });
            // Mặt khay rút chạy ngang (Axis::X là chiều dài theo vân) nên vừa gọn khổ tấm 2440×1220!
            x.put("Mặt khay rút", f, tf, bw - 2, tray_h - tc - GAP, fe, (2, 2), At { motion: tray_slide, ..at([bx + 1, y_tray_div + tc + 1, zf], X, Y, Role::Front) });
            x.hw(&s.slide, 1);

            let drw_h = 165.min((y_tray_div - foot_h) / 3);
            let y_drw_div = y_tray_div - drw_h;
            let cab_h = y_drw_div - foot_h;
            let shelf_y = foot_h + cab_h / 2;
            let nd = if bw >= 1450 { 4 } else { 2 };
            let dh = cab_h - GAP;
            let look = (s.style, s.pull);
            let lw_full = bw / 2;
            let rw_full = bw - lw_full;
            let l_wall = bx + lw_full - tc;
            let r_wall = bx + lw_full;
            if nd == 4 {
                // Tủ thờ khổ rộng ≥ 1450 mm: 2 vách ngăn đôi chạy suốt từ đáy tới dưới khay rút, tách gọn 2 khoang trái/phải.
                for px in [l_wall, r_wall] {
                    x.put("Vách ngăn", c, tc, y_tray_div - (foot_h + tc), depth, e, (1, 0), at([px, foot_h + tc, zb], Y, Z, Role::Carcass));
                }
                x.put("Vách ngang", c, tc, l_wall - (bx + tc), depth, e, (1, 0), at([bx + tc, y_drw_div, zb], X, Z, Role::Carcass));
                x.put("Vách ngang", c, tc, (bx + bw - tc) - (r_wall + tc), depth, e, (1, 0), at([r_wall + tc, y_drw_div, zb], X, Z, Role::Carcass));
                x.put("Đợt", c, tc, l_wall - (bx + tc), depth - 20, e, (1, 0), at([bx + tc, shelf_y, zb], X, Z, Role::Carcass));
                x.put("Đợt", c, tc, (bx + bw - tc) - (r_wall + tc), depth - 20, e, (1, 0), at([r_wall + tc, shelf_y, zb], X, Z, Role::Carcass));
                let dw_slots = [
                    (bx + tc, l_wall - (bx + tc), bx + 1, lw_full - GAP),
                    (r_wall + tc, (bx + bw - tc) - (r_wall + tc), bx + lw_full + GAP / 2, rw_full - GAP),
                ];
                for (ix, iw, fx, fw) in dw_slots {
                    let bh = (drw_h - tc - 34).clamp(90, 125);
                    let mot = Motion::Slide((depth * 50 / 100).clamp(180, 300));
                    drawer_box(x, s, &s.slide, iw, depth, bh, tc, tb, [ix, y_drw_div + tc + 14, zb], mot);
                    let (fo, fh) = ([fx, y_drw_div + 2, zf], drw_h - GAP);
                    let (bar, side, end) = place_pull(x, FaceRole::Drawer, s.pull_pos, s.pull, fo, fw, fh, tf);
                    front(x, s, book, Face {
                        name: "Mặt ngăn kéo", board: f, edge: fe, t: tf,
                        o: fo, w: fw, h: fh, motion: mot,
                        look: (DoorStyle::Flat, s.pull), bar, side, end,
                    });
                }
                x.grips();
                for (sub_x, sub_w) in [(bx, lw_full), (bx + lw_full, rw_full)] {
                    let dw = (sub_w - 2 * GAP) / 2;
                    for j in 0..2 {
                        let left = j == 0;
                        let px = sub_x + 1 + j * (dw + GAP);
                        let mot = Motion::Swing(if left { px } else { px + dw }, left, false);
                        let fo = [px, foot_h + 1, zf];
                        let (bar, side, end) = place_pull(x, FaceRole::Swing { hinge_left: left, def_top: true, tall: false, waist_y: 1000 }, s.pull_pos, look.1, fo, dw, dh, tf);
                        front(x, s, book, Face {
                            name: "Cánh tủ", board: f, edge: fe, t: tf,
                            o: fo, w: dw, h: dh, motion: mot,
                            look, bar, side, end,
                        });
                    }
                }
            } else {
                x.put("Vách ngang", c, tc, wi, depth, e, (1, 0), at([bx + tc, y_drw_div, zb], X, Z, Role::Carcass));
                let mid_x = bx + tc + (wi - 2 * tc) / 2;
                x.put("Vách ngăn", c, tc, drw_h - tc, depth, e, (1, 0), at([mid_x, y_drw_div + tc, zb], Y, Z, Role::Carcass));
                x.put("Vách ngăn", c, tc, drw_h - tc, depth, e, (1, 0), at([mid_x + tc, y_drw_div + tc, zb], Y, Z, Role::Carcass));
                let dw_slots = [
                    (bx + tc, mid_x - (bx + tc), bx + 1, bw / 2 - GAP),
                    (mid_x + 2 * tc, bx + bw - tc - (mid_x + 2 * tc), bx + bw / 2 + GAP / 2, bw - bw / 2 - GAP),
                ];
                for (ix, iw, fx, fw) in dw_slots {
                    let bh = (drw_h - tc - 34).clamp(90, 125);
                    let mot = Motion::Slide((depth * 50 / 100).clamp(180, 300));
                    drawer_box(x, s, &s.slide, iw, depth, bh, tc, tb, [ix, y_drw_div + tc + 14, zb], mot);
                    let (fo, fh) = ([fx, y_drw_div + 2, zf], drw_h - GAP);
                    let (bar, side, end) = place_pull(x, FaceRole::Drawer, s.pull_pos, s.pull, fo, fw, fh, tf);
                    front(x, s, book, Face {
                        name: "Mặt ngăn kéo", board: f, edge: fe, t: tf,
                        o: fo, w: fw, h: fh, motion: mot,
                        look: (DoorStyle::Flat, s.pull), bar, side, end,
                    });
                }
                x.grips();
                x.put("Đợt", c, tc, wi, depth - 20, e, (1, 0), at([bx + tc, shelf_y, zb], X, Z, Role::Carcass));
                let dw = (bw - 2 * GAP) / 2;
                for j in 0..2 {
                    let left = j == 0;
                    let px = bx + 1 + j * (dw + GAP);
                    let mot = Motion::Swing(if left { px } else { px + dw }, left, false);
                    let fo = [px, foot_h + 1, zf];
                    let (bar, side, end) = place_pull(x, FaceRole::Swing { hinge_left: left, def_top: true, tall: false, waist_y: 1000 }, s.pull_pos, look.1, fo, dw, dh, tf);
                    front(x, s, book, Face {
                        name: "Cánh tủ", board: f, edge: fe, t: tf,
                        o: fo, w: dw, h: dh, motion: mot,
                        look, bar, side, end,
                    });
                }
            }
            x.hw(&s.hinge, nd * hinges_for(dh));
            x.grips();
            x.unit = 0;

            let leg_s = 50;
            for lx in [bx + 10, bx + bw - 10 - leg_s] {
                for lz in [zb + 10, zf - 10 - leg_s] {
                    x.put("Chân tủ thờ", f, tf, foot_h, leg_s, fe, (2, 2), at([lx, 0, lz], Y, X, Role::Front));
                }
            }
            x.put("Len chân", f, tf, bw - 20, (foot_h - 15).max(40), fe, (1, 0), at([bx + 10, 15, (zf - 30).max(zb)], X, Y, Role::Front));
            if s.led {
                hw_safe(x, book, "chan-khoi", 1, "tấm chống ám khói CNC");
            }
        }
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
    let tf = fronts
        .map(|z| thick(if z.zone.front.is_empty() { &s.front } else { &z.zone.front }))
        .chain(lay.bays.iter().filter(|b| !b.cabin.hood.is_none() && !s.front.is_empty()).map(|_| thick(&s.front)))
        .chain(ends.iter().filter(|e| e.lead() > 0).map(|_| tp))
        .chain((s.recess > 0 && lua == 0).then_some(tp))
        .max()
        .unwrap_or(0);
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
    if k.ti == 0 && !b.cabin.hood.is_none() && b.cabin.tip.side == 0 {
        explode_hood_bay(x, s, b, k);
        return;
    }
    if k.ti == 0 && !b.cabin.dish.is_none() && b.cabin.tip.side == 0 {
        explode_dish_bay(x, s, b, k);
        return;
    }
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
        x.zone_colors = [k.book.resolve_color_id(&z.front_color).to_string(), k.book.resolve_color_id(&z.box_color).to_string()];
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
        let z_fc = k.book.resolve_color_id(&z.front_color);
        let (f_owned, z_fe, tf) = if !z.front.is_empty() {
            let fb = z.front.clone();
            let fe2 = k.book.edge_for_board(&fb, z_fc, fe);
            let t2 = thick(&fb);
            (fb, fe2, t2)
        } else if !z_fc.is_empty() {
            let z_milled = z.style.unwrap_or(s.style).milled()
                || z.leaves.iter().any(|l| l.style.is_some_and(DoorStyle::milled));
            resolve_override_board(k.book, &s.front, fe, z_fc, z_milled)
        } else {
            (s.front.clone(), fe.to_string(), thick(&s.front))
        };
        let (f, fe) = (f_owned.as_str(), z_fe.as_str());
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
                    let (fo, fw) = ([x0 + 1, y, zf], mw - GAP);
                    let look = z.look(s, j);
                    let (bar, side, end) = place_pull(x, FaceRole::Drawer, z.pull_pos(s, j), look.1, fo, fw, fh, tf);
                    front(x, s, k.book, Face { name: "Mặt ngăn kéo", board: f, edge: fe, t: tf, o: fo, w: fw, h: fh, motion: slide, look, bar, side, end });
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
                let fo = [x0 + 1, zy + 1, zf];
                let look = z.look(s, 0);
                let (bar, side, end) = place_pull(x, FaceRole::Lift, z.pull_pos(s, 0), look.1, fo, dw, dh, tf);
                front(x, s, k.book, Face { name: "Cánh nâng", board: f, edge: fe, t: tf, o: fo, w: dw, h: dh, motion: lift, look, bar, side, end });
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
                    let fo = [px, zy + 1, zf];
                    let look = z.look(s, j as usize);
                    let high_slot = !lower || (n + 1 < slots.len() && zy > 1100);
                    let role = FaceRole::Swing { hinge_left: left, def_top: !high_slot && s.plinth > 0, tall: !high_slot && zh > 1300, waist_y: 1000 };
                    let (bar, side, end) = place_pull(x, role, z.pull_pos(s, j as usize), look.1, fo, dw, dh, tf);
                    front(x, s, k.book, Face { name: "Cánh tủ", board: f, edge: fe, t: tf, o: fo, w: dw, h: dh, motion, look, bar, side, end });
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

/// Bóc tách đầy đủ ván, hộp che ống khói, phào/LED, phụ kiện và hình minh hoạ 3D cho 6 kiểu khoang tủ máy hút mùi.
fn explode_hood_bay(x: &mut Exploded, s: &Spec, b: &Bay, k: &CabinBox) {
    use Axis::*;
    let thick = |id: &str| k.book.board(id).map_or(0, |b| b.thickness);
    let (t, c, e, fe) = (thick(&s.carcass), s.carcass.as_str(), s.edge.as_str(), s.front_edge.as_str());
    let CabinBox { th, y0, depth, tb, zb, zf, .. } = *k;
    let zo = if k.groove.is_some() { 0 } else { tb };
    let full = zf - zo;
    let band = if s.band_all { (2, 2) } else { (1, 0) };
    let (x0, mw) = (b.x, b.w);
    let hx = b.bx + t;
    let wi = b.bw - 2 * t;
    if wi < 40 || th < 160 || full < 60 || t <= 0 {
        return;
    }

    let slot0 = b.tiers.get(k.ti).and_then(|v| v.first());
    let z = slot0.map(|sl| &sl.zone);
    x.scope = format!("z{}.{}.0", k.i, k.ti);
    if let Some(z) = z {
        x.zone_colors = [k.book.resolve_color_id(&z.front_color).to_string(), k.book.resolve_color_id(&z.box_color).to_string()];
        for ex in &z.extras {
            x.hw(&ex.hw, ex.qty);
        }
    }
    let z_fc = z.map_or("", |z| k.book.resolve_color_id(&z.front_color));
    let (f_owned, z_fe_owned, tf) = if let Some(z) = z.filter(|z| !z.front.is_empty()) {
        let fb = z.front.clone();
        let fe2 = k.book.edge_for_board(&fb, z_fc, fe);
        let t2 = thick(&fb);
        (fb, fe2, t2)
    } else if !z_fc.is_empty() {
        let z_milled = z.is_some_and(|z| {
            z.style.unwrap_or(s.style).milled()
                || z.leaves.iter().any(|l| l.style.is_some_and(DoorStyle::milled))
        });
        resolve_override_board(k.book, &s.front, fe, z_fc, z_milled)
    } else {
        (s.front.clone(), fe.to_string(), thick(&s.front))
    };
    let (f, z_fe) = (f_owned.as_str(), z_fe_owned.as_str());
    let z_hinge = z.filter(|z| !z.hinge.is_empty()).map_or(s.hinge.as_str(), |z| z.hinge.as_str());
    let hood_led = s.led || z.is_some_and(|z| z.led);

    // Hậu khoang hút mùi (lùa rãnh hoặc ốp sau, luôn nằm gọn trong [b.bx..b.bx+b.bw, by..by+bh]).
    let put_back = |x: &mut Exploded, bx: i64, bw: i64, by: i64, bh: i64| {
        if s.back.is_empty() || tb <= 0 || bh <= 2 * t + 10 || bw <= 2 * t + 10 {
            return;
        }
        if let Some((gz, gd)) = k.groove {
            let bwi = bw - 2 * t;
            let hi = (bh - 2 * t + 2 * gd).max(20);
            if gz + tb <= zf && hi > 0 && bwi + 2 * gd > 0 {
                x.put("Hậu khoang hút mùi", &s.back, tb, hi, bwi + 2 * gd, "", (0, 0), at([bx + t - gd, by + t - gd, gz], Y, X, Role::Back));
            }
        } else {
            x.put("Hậu khoang hút mùi", &s.back, tb, bh, bw, "", (0, 0), at([bx, by, 0], Y, X, Role::Back));
        }
    };

    // Hộp chữ U che ống thoát mùi Ø150 bên trong lòng tủ (giúp 2 bên vẫn tận dụng cất gia vị).
    let put_duct = |x: &mut Exploded, y_lo: i64, y_hi: i64| -> Option<(i64, i64)> {
        let bh = y_hi - y_lo;
        if wi < 320 || bh < 90 || depth < 150 {
            return None;
        }
        let duct_w = 240.min(wi - 80).max(120);
        let duct_d = 210.min(depth - 24).max(90);
        if duct_w <= 2 * t + 20 || zb + duct_d > zf {
            return None;
        }
        let dx0 = hx + (wi - duct_w) / 2;
        let dx1 = dx0 + duct_w - t;
        x.put("Vách hộp che ống khói", c, t, bh, duct_d, e, (1, 0), at([dx0, y_lo, zb], Y, Z, Role::Carcass));
        x.put("Vách hộp che ống khói", c, t, bh, duct_d, e, (1, 0), at([dx1, y_lo, zb], Y, Z, Role::Carcass));
        x.put("Mặt hộp che ống khói", c, t, bh, duct_w - 2 * t, e, (0, 0), at([dx0 + t, y_lo, zb + duct_d - t], Y, X, Role::Carcass));
        Some((dx0, dx0 + duct_w))
    };

    // Đợt gia vị 2 bên hộp che ống khói.
    let put_side_shelves = |x: &mut Exploded, y_shelf: i64, duct: Option<(i64, i64)>| {
        let sd = (depth - 20).max(80);
        if let Some((dx0, dx1)) = duct {
            let lw = dx0 - hx;
            let rw = (hx + wi) - dx1;
            if lw >= 70 {
                x.put("Đợt phụ cạnh ống khói", c, t, lw, sd, e, band, at([hx, y_shelf, zb], X, Z, Role::Carcass));
            }
            if rw >= 70 {
                x.put("Đợt phụ cạnh ống khói", c, t, rw, sd, e, band, at([dx1, y_shelf, zb], X, Z, Role::Carcass));
            }
        } else if wi <= 900 {
            x.put("Đợt khoang hút mùi", c, t, wi, sd, e, band, at([hx, y_shelf, zb], X, Z, Role::Carcass));
        }
    };

    // Cánh mở hoặc cánh nâng mặt trước khoang hút mùi (kế thừa trọn vẹn kiểu cánh, tay nắm, bản lề / tay nâng).
    let put_doors = |x: &mut Exploded, zy: i64, zh: i64, force_lift: bool| {
        if f.is_empty() || tf <= 0 || mw <= GAP + 20 || zh <= GAP + 20 {
            return;
        }
        let lift_mode = z.map_or(force_lift, |z| z.kind == ZoneKind::Lift);
        if lift_mode {
            let (dw, dh) = (mw - GAP, zh - GAP);
            let lift = Motion::Lift(zy + 1 + dh, zf);
            let fo = [x0 + 1, zy + 1, zf];
            let look = z.map_or((s.style, s.pull), |z| z.look(s, 0));
            let pos = z.map_or(s.pull_pos, |z| z.pull_pos(s, 0));
            let (bar, side, end) = place_pull(x, FaceRole::Lift, pos, look.1, fo, dw, dh, tf);
            front(x, s, k.book, Face { name: "Cánh nâng khoang hút mùi", board: f, edge: z_fe, t: tf, o: fo, w: dw, h: dh, motion: lift, look, bar, side, end });
            x.hw(z_hinge, hinges_for(dw));
            let lift_id = &k.book.bindings.lift;
            if !lift_id.is_empty() && k.book.hw(lift_id).is_some() {
                x.hw(lift_id, 1);
            } else {
                x.warn(format!("Bảng giá không có phụ kiện mã “{lift_id}” nên tay nâng cánh chưa được tính tiền"));
            }
            x.grips();
        } else {
            let nd_cfg = z.map_or(0, |z| z.n);
            let nd = if nd_cfg > 0 { nd_cfg } else { 1 + i64::from(mw > 600) };
            let (dw, dh) = ((mw - GAP * nd) / nd, zh - GAP);
            if dw < 30 {
                return;
            }
            for j in 0..nd {
                let left = match (nd, z.map_or(0, |z| z.side)) {
                    (1, 1) => true,
                    (1, 2) => false,
                    (1, _) => !k.near[0],
                    _ => j % 2 == 0,
                };
                let px = x0 + 1 + j * (dw + GAP);
                let near = if left { k.near[0] && px <= x0 + 1 } else { k.near[1] && px + dw + GAP >= x0 + mw };
                let motion = Motion::Swing(if left { px } else { px + dw }, left, near);
                let fo = [px, zy + 1, zf];
                let look = z.map_or((s.style, s.pull), |z| z.look(s, j as usize));
                let pos = z.map_or(s.pull_pos, |z| z.pull_pos(s, j as usize));
                let role = FaceRole::Swing { hinge_left: left, def_top: false, tall: false, waist_y: 1000 };
                let (bar, side, end) = place_pull(x, role, pos, look.1, fo, dw, dh, tf);
                front(x, s, k.book, Face { name: "Cánh khoang hút mùi", board: f, edge: z_fe, t: tf, o: fo, w: dw, h: dh, motion, look, bar, side, end });
            }
            x.hw(z_hinge, nd * hinges_for(dh));
            x.grips();
        }
    };

    // Hai hồi khoang tiêu chuẩn (tôn trọng nẹp ván đôi nếu là đầu ngoài).
    let put_sides = |x: &mut Exploded, name: &str, by: i64, bh: i64| {
        for (side_k, px) in [(0usize, b.bx), (1usize, b.bx + b.bw - t)] {
            let (fin, wide) = k.outer[side_k].unwrap_or((EndFinish::Inner, false));
            let side_band = if fin == EndFinish::Clad && wide { (0, 0) } else { band };
            x.put(name, c, t, bh, full, e, side_band, at([px, by, zo], Y, Z, Role::Carcass));
        }
    };

    match b.cabin.hood {
        HoodStyle::None => {}
        HoodStyle::Telescopic => {
            // 01 · Âm tủ kéo rút: đáy thụt lên 55 mm so với tủ kề bên để lọt mặt kéo rút inox, bên trong có hộp che ống khói.
            let recess = if th >= 360 { 56.min(th - 240) } else { 0 };
            let y_box = y0 + recess;
            let box_h = th - recess;
            put_sides(x, "Hồi khoang hút mùi", y_box, box_h);
            x.next_note = Some("Khoét đáy lắp máy hút mùi kéo rút".into());
            x.put("Đáy khoang hút mùi", c, t, wi, full, e, band, at([hx, y_box, zo], X, Z, Role::Carcass));
            x.next_note = Some("Khoét lỗ ống thoát mùi Ø150".into());
            x.put("Nóc khoang hút mùi", c, t, wi, full, e, band, at([hx, y0 + th - t, zo], X, Z, Role::Carcass));
            put_back(x, b.bx, b.bw, y_box, box_h);
            if box_h >= 360 {
                let motor_h = (box_h * 30 / 100).clamp(140, 230).min(box_h - 140);
                let y_mid = y_box + motor_h;
                x.next_note = Some("Khoét lỗ ống thoát mùi Ø150".into());
                x.put("Đợt trên máy hút mùi", c, t, wi, full, e, band, at([hx, y_mid, zo], X, Z, Role::Carcass));
                let duct = put_duct(x, y_mid + t, y0 + th - t);
                if y0 + th - t - (y_mid + t) >= 340 {
                    put_side_shelves(x, y_mid + t + (y0 + th - t - (y_mid + t)) / 2, duct);
                }
            } else {
                put_duct(x, y_box + t, y0 + th - t);
            }
            put_doors(x, y_box, box_h, false);
            if hood_led && wi > 60 {
                led_strip(x, k.book, [hx + 10, y_box - 6, zb + 20], [wi - 20, 6, 12]);
            }
            if !b.cabin.hide_hood && recess >= 30 {
                let vd = (zf + tf - zb).clamp(160, full + tf).min(zf + tf);
                let vz = (zf + tf - vd).max(0);
                // Thân máy âm phía trên đáy + máng kéo rút inox + mặt kính đen mỏng + lưới lọc mỡ + 2 đèn LED
                x.show(Role::MetalDark, [hx + 14, y_box + t, (zb + 12).min(zf - 40)], [(wi - 28).max(40), (140).min(box_h - 2 * t).max(30), (depth - 36).max(60)], Motion::Fixed);
                x.show(Role::MetalLight, [b.bx + 2, y0 + 6, vz], [(b.bw - 4).max(40), (recess - 6).max(24), vd + 16], Motion::Fixed);
                x.show(Role::GlassDark, [b.bx + 10, y0 + 12, vz + vd + 14], [(b.bw - 20).max(30), (recess - 18).max(12), 4], Motion::Fixed);
                x.show(Role::MetalDark, [hx + 10, y0 + 4, vz + 24], [(wi - 20).max(30), 4, (vd - 44).max(40)], Motion::Fixed);
                x.show(Role::Led, [hx + wi / 5, y0 + 4, vz + 26], [(wi / 6).max(30), 4, 24], Motion::Fixed);
                x.show(Role::Led, [hx + wi * 3 / 5, y0 + 4, vz + 26], [(wi / 6).max(30), 4, 24], Motion::Fixed);
            }
        }
        HoodStyle::Integrated => {
            // 02 · Âm toàn phần cánh phủ kín: cánh chạy thẳng đồng mặt phẳng toàn dãy tủ trên, giấu máy 100%.
            put_sides(x, "Hồi khoang hút mùi", y0, th);
            let rail_d = (full * 22 / 100).clamp(45, 75).min(full / 3);
            x.next_note = Some("Giằng đáy khoét lắp máy hút mùi âm toàn phần".into());
            x.put("Giằng đáy khoang hút mùi", c, t, wi, rail_d, e, band, at([hx, y0, zo], X, Z, Role::Carcass));
            x.put("Giằng đáy khoang hút mùi", c, t, wi, rail_d, e, band, at([hx, y0, zf - rail_d], X, Z, Role::Carcass));
            x.next_note = Some("Khoét lỗ ống thoát mùi Ø150".into());
            x.put("Nóc khoang hút mùi", c, t, wi, full, e, band, at([hx, y0 + th - t, zo], X, Z, Role::Carcass));
            put_back(x, b.bx, b.bw, y0, th);
            if th >= 380 {
                let motor_h = (th * 30 / 100).clamp(160, 250).min(th - 150);
                let y_mid = y0 + motor_h;
                x.next_note = Some("Khoét lỗ ống thoát mùi Ø150".into());
                x.put("Đợt trên máy hút mùi", c, t, wi, full, e, band, at([hx, y_mid, zo], X, Z, Role::Carcass));
                let duct = put_duct(x, y_mid + t, y0 + th - t);
                if y0 + th - t - (y_mid + t) >= 340 {
                    put_side_shelves(x, y_mid + t + (y0 + th - t - (y_mid + t)) / 2, duct);
                }
            } else {
                put_duct(x, y0 + t, y0 + th - t);
            }
            put_doors(x, y0, th, false);
            if hood_led && wi > 60 {
                led_strip(x, k.book, [hx + 10, y0 + 2, zf - 28], [wi - 20, 6, 12]);
            }
            if !b.cabin.hide_hood {
                let in_d = (full - 2 * rail_d).max(80);
                let in_z = zo + rail_d;
                // Khung hút phẳng inox nằm gọn dưới đáy + lưới lọc mỡ + thân động cơ bên trong lòng tủ
                x.show(Role::MetalLight, [hx + 6, y0 + 2, in_z], [(wi - 12).max(40), 14, in_d], Motion::Fixed);
                x.show(Role::MetalDark, [hx + 24, y0, in_z + 14], [(wi - 48).max(30), 6, (in_d - 28).max(40)], Motion::Fixed);
                x.show(Role::MetalDark, [hx + 24, y0 + 16, in_z + 10], [(wi - 48).max(30), (150).min(th - 2 * t).max(30), (in_d - 20).max(40)], Motion::Fixed);
                x.show(Role::Led, [hx + wi / 5, y0 + 1, in_z + 16], [(wi / 6).max(30), 4, 24], Motion::Fixed);
                x.show(Role::Led, [hx + wi * 3 / 5, y0 + 1, in_z + 16], [(wi / 6).max(30), 4, 24], Motion::Fixed);
            }
        }
        HoodStyle::TWall => {
            // 03 · Hút mùi chữ T áp tường lộ máy + Tủ trán che ống khói ở trên.
            let header_h = if th >= 440 { (th * 38 / 100).clamp(220, 420).min(th - 220) } else { th };
            let y_hdr = y0 + th - header_h;
            let clear_h = y_hdr - y0;
            put_sides(x, "Hồi tủ trán", y_hdr, header_h);
            x.next_note = Some("Khoét đáy đi ống thoát mùi Ø150".into());
            x.put("Đáy tủ trán", c, t, wi, full, e, band, at([hx, y_hdr, zo], X, Z, Role::Carcass));
            x.next_note = Some("Khoét nóc đi ống thoát mùi Ø150".into());
            x.put("Nóc tủ trán", c, t, wi, full, e, band, at([hx, y0 + th - t, zo], X, Z, Role::Carcass));
            put_back(x, b.bx, b.bw, y_hdr, header_h);
            put_duct(x, y_hdr + t, y0 + th - t);
            put_doors(x, y_hdr, header_h, true);
            if !b.cabin.hide_hood && clear_h >= 180 {
                let chim_w = (b.bw * 34 / 100).clamp(160, 280).min((b.bw - 40).max(80));
                let chim_d = (full * 62 / 100).clamp(120, 230).min(full);
                let canopy_h = 54.min(clear_h / 3).max(36);
                let canopy_d = (zf + tf + 40).min(zf + tf + 60);
                // Ống khói đứng đen mờ + thân máy chữ T + dải kính cảm ứng đen + lưới lọc inox + LED
                x.show(Role::TrimDark, [b.bx + (b.bw - chim_w) / 2, y0 + canopy_h, 0], [chim_w, clear_h - canopy_h, chim_d], Motion::Fixed);
                x.show(Role::TrimDark, [b.bx + 4, y0 + 6, 0], [(b.bw - 8).max(60), canopy_h, canopy_d], Motion::Fixed);
                x.show(Role::GlassDark, [b.bx + 14, y0 + 12, canopy_d - 4], [(b.bw - 28).max(40), (canopy_h - 12).max(20), 6], Motion::Fixed);
                x.show(Role::Led, [b.bx + b.bw / 2 - 45, y0 + 26, canopy_d + 1], [90, 6, 3], Motion::Fixed);
                x.show(Role::MetalLight, [b.bx + 26, y0 + 4, 24], [(b.bw - 52).max(40), 4, (canopy_d - 48).max(60)], Motion::Fixed);
                x.show(Role::MetalDark, [b.bx + 40, y0 + 2, 36], [(b.bw - 80).max(30), 4, (canopy_d - 76).max(40)], Motion::Fixed);
                x.show(Role::Led, [b.bx + b.bw / 5, y0 + 4, 30], [(b.bw / 7).max(30), 4, 28], Motion::Fixed);
                x.show(Role::Led, [b.bx + b.bw * 4 / 6, y0 + 4, 30], [(b.bw / 7).max(30), 4, 28], Motion::Fixed);
            }
        }
        HoodStyle::SlantedGlass => {
            // 04 · Hút mùi kính vát nghiêng / kính cong lộ máy + Hộp tủ che ống khói phía trên.
            let header_h = if th >= 480 { (th * 35 / 100).clamp(210, 390).min(th - 260) } else { th };
            let y_hdr = y0 + th - header_h;
            let clear_h = y_hdr - y0;
            put_sides(x, "Hồi tủ trán", y_hdr, header_h);
            x.next_note = Some("Khoét đáy đi ống thoát mùi Ø150".into());
            x.put("Đáy tủ trán", c, t, wi, full, e, band, at([hx, y_hdr, zo], X, Z, Role::Carcass));
            x.next_note = Some("Khoét nóc đi ống thoát mùi Ø150".into());
            x.put("Nóc tủ trán", c, t, wi, full, e, band, at([hx, y0 + th - t, zo], X, Z, Role::Carcass));
            put_back(x, b.bx, b.bw, y_hdr, header_h);
            put_duct(x, y_hdr + t, y0 + th - t);
            put_doors(x, y_hdr, header_h, true);
            if !b.cabin.hide_hood && clear_h >= 220 {
                let chim_w = (b.bw * 34 / 100).clamp(160, 270).min((b.bw - 40).max(80));
                let chim_d = (full * 58 / 100).clamp(120, 210).min(full);
                let body_h = (clear_h * 64 / 100).clamp(200, 340).min(clear_h - 40);
                let glass_y = y0 + 18;
                let cy = glass_y + body_h / 2;
                let cz = ((zf + tf) * 64 / 100).max(115);
                let tilt = Tilt { axis: X, at: [cy, cz], deg: 2600 };
                // Ống khói đứng + thân hộp sau + 2 tầng kính cường lực đen nghiêng 26° + chỉ inox ngang + đèn LED
                x.show(Role::TrimDark, [b.bx + (b.bw - chim_w) / 2, glass_y + body_h / 2, 0], [chim_w, (y_hdr - (glass_y + body_h / 2)).max(60), chim_d], Motion::Fixed);
                x.show(Role::TrimDark, [b.bx + 24, glass_y + 10, 0], [(b.bw - 48).max(60), (body_h * 72 / 100).max(80), (cz - 10).max(80)], Motion::Fixed);
                x.show_tilt(Role::GlassDark, [b.bx + 6, glass_y, (cz - 20).max(10)], [(b.bw - 12).max(60), body_h, 40], tilt);
                x.show_tilt(Role::MetalLight, [b.bx + 14, glass_y + body_h * 58 / 100, cz + 18], [(b.bw - 28).max(40), 10, 5], tilt);
                x.show_tilt(Role::Led, [b.bx + b.bw / 2 - 50, glass_y + body_h * 74 / 100, cz + 18], [100, 7, 4], tilt);
                x.show(Role::Led, [b.bx + b.bw / 5, y0 + 14, (cz - 50).max(40)], [(b.bw / 7).max(30), 6, 30], Motion::Fixed);
                x.show(Role::Led, [b.bx + b.bw * 4 / 6, y0 + 14, (cz - 50).max(40)], [(b.bw / 7).max(30), 6, 30], Motion::Fixed);
            }
        }
        HoodStyle::MantelCanopy => {
            // 05 · Chụp ống khói Tân Cổ Điển: thân chụp giật cấp + váy chụp dưới rộng + 2 tay đỡ con sơn + phào chỉ PU.
            let apron_h = (th * 28 / 100).clamp(130, 220).min((th - 120).max(100));
            let corbel_h = if th >= 520 { (th * 13 / 100).clamp(65, 110).min((th - apron_h - 180).max(0)) } else { 0 };
            let y_apron = y0 + corbel_h;
            let y_shaft = y_apron + apron_h;
            let shaft_h = (y0 + th - y_shaft).max(0);
            let step_x = if b.bw >= 420 { (b.bw * 11 / 100).clamp(24, 90).min((b.bw - 220) / 2) } else { 0 };
            let sx0 = b.bx + step_x;
            let sw = b.bw - 2 * step_x;
            let swi = (sw - 2 * t).max(40);
            let shaft_d = (full * 78 / 100).max(110.min(full));
            let shaft_zf = zo + shaft_d;
            let can_mill = !f.is_empty() && !k.book.board(f).is_some_and(Board::coated_cannot_mill);
            let face_style = if !can_mill {
                DoorStyle::Flat
            } else if matches!(s.style, DoorStyle::Classic | DoorStyle::Shaker) {
                s.style
            } else {
                DoorStyle::Classic
            };

            // 1. Váy chụp dưới (full width b.bw, y_apron..y_shaft)
            put_sides(x, "Hồi váy chụp", y_apron, apron_h);
            x.next_note = Some("Khoét đáy lắp máy hút mùi âm chụp".into());
            x.put("Đáy khoét chụp ống khói", c, t, wi, full, e, band, at([hx, y_apron, zo], X, Z, Role::Carcass));
            x.next_note = Some("Khoét lỗ ống thoát mùi Ø150".into());
            x.put("Nắp giật cấp chụp", c, t, wi, full, e, band, at([hx, y_shaft - t, zo], X, Z, Role::Carcass));
            put_back(x, b.bx, b.bw, y_apron, apron_h);
            if !f.is_empty() && tf > 0 && mw > GAP + 20 && apron_h > GAP + 20 {
                front(x, s, k.book, Face { name: "Mặt váy chụp tân cổ điển", board: f, edge: z_fe, t: tf, o: [x0 + 1, y_apron + 1, zf], w: mw - GAP, h: apron_h - GAP, motion: Motion::Fixed, look: (DoorStyle::Flat, Pull::None), bar: None, side: 2, end: 2 });
            }

            // 2. Thân chụp ống trên giật cấp (sx0..sx0+sw, y_shaft..y0+th)
            if shaft_h >= 120 && sw > 2 * t + 40 {
                for px in [sx0, sx0 + sw - t] {
                    x.put("Hồi chụp ống trên", c, t, shaft_h, shaft_d, e, band, at([px, y_shaft, zo], Y, Z, Role::Carcass));
                }
                x.next_note = Some("Khoét lỗ ống thoát mùi Ø150".into());
                x.put("Nóc chụp ống khói", c, t, swi, shaft_d, e, band, at([sx0 + t, y0 + th - t, zo], X, Z, Role::Carcass));
                put_back(x, sx0, sw, y_shaft, shaft_h);
                if !f.is_empty() && tf > 0 && sw > GAP + 20 && shaft_h > GAP + 20 && shaft_zf + tf <= zf + tf {
                    let motion = Motion::Swing(sx0 + 1, true, false);
                    front(x, s, k.book, Face { name: "Mặt chụp ống khói", board: f, edge: z_fe, t: tf, o: [sx0 + 1, y_shaft + 1, shaft_zf], w: sw - GAP, h: shaft_h - GAP, motion, look: (face_style, Pull::None), bar: None, side: 1, end: 1 });
                    x.hw(z_hinge, hinges_for(shaft_h));
                }
            }

            // 3. Hai tay đỡ con sơn trang trí hai bên dưới váy chụp
            if corbel_h >= 60 {
                let (cb, ce, ct, cr) = if !f.is_empty() && tf > 0 { (f, z_fe, tf, Role::Front) } else { (c, e, t, Role::Carcass) };
                let cd = (full * 68 / 100).max(80.min(full));
                for px in [b.bx, b.bx + b.bw - ct] {
                    x.put("Con sơn đỡ chụp cổ điển", cb, ct, corbel_h, cd, ce, (2, 2), at([px, y0, zo], Y, Z, cr));
                }
            }

            // 4. Hệ phào chỉ PU đỉnh vương miện + phào gờ váy (hiển thị 3D & tính mét dài vào BOM)
            let trim_z = (zf + tf).max(shaft_zf + tf);
            x.show_mat(Role::TrimFront, [b.bx - 4, y_shaft - 22, zo], [b.bw + 8, 22, trim_z - zo + 14], X, Motion::Fixed);
            x.show_mat(Role::TrimFront, [b.bx - 2, y_apron, zo], [b.bw + 4, 18, trim_z - zo + 8], X, Motion::Fixed);
            if shaft_h >= 120 {
                x.show_mat(Role::TrimFront, [sx0 - 12.min(step_x), y0 + th - 36, zo], [sw + 24.min(2 * step_x), 36, shaft_zf + tf - zo + 18], X, Motion::Fixed);
            }
            run_safe(x, k.book, "phao-chi", 3 * b.bw + 2 * full, "phào chỉ chụp ống khói");

            // 5. Máy hút mùi âm giấu dưới gầm váy chụp
            if !b.cabin.hide_hood {
                let in_d = (full - 60).max(80);
                x.show(Role::MetalLight, [hx + 16, y_apron - 12, zo + 24], [(wi - 32).max(40), 14, in_d], Motion::Fixed);
                x.show(Role::MetalDark, [hx + 32, y_apron - 14, zo + 36], [(wi - 64).max(30), 6, (in_d - 24).max(40)], Motion::Fixed);
                x.show(Role::Led, [hx + wi / 4, y_apron - 13, zo + 34], [(wi / 7).max(28), 4, 24], Motion::Fixed);
                x.show(Role::Led, [hx + wi * 3 / 5, y_apron - 13, zo + 34], [(wi / 7).max(28), 4, 24], Motion::Fixed);
            }
        }
        HoodStyle::SpiceLed => {
            // 06 · Giật cấp kệ gia vị hở LED: hốc gia vị hở có LED 3000K dưới đáy + khoang che máy/ống phía trên.
            let niche_h = if th >= 420 { (th * 25 / 100).clamp(155, 220).min(th - 220) } else { 0 };
            let y_up = y0 + niche_h;
            let up_h = th - niche_h;
            put_sides(x, "Hồi khoang hút mùi", y0, th);
            if niche_h >= 120 {
                x.put("Đáy hốc gia vị", c, t, wi, full, e, band, at([hx, y0, zo], X, Z, Role::Carcass));
            }
            x.next_note = Some("Khoét lỗ lắp máy hút mùi âm + rãnh đèn LED".into());
            x.put("Đáy khoang hút mùi", c, t, wi, full, e, band, at([hx, y_up, zo], X, Z, Role::Carcass));
            x.next_note = Some("Khoét lỗ ống thoát mùi Ø150".into());
            x.put("Nóc khoang hút mùi", c, t, wi, full, e, band, at([hx, y0 + th - t, zo], X, Z, Role::Carcass));
            put_back(x, b.bx, b.bw, y0, th);
            let duct = put_duct(x, y_up + t, y0 + th - t);
            if up_h >= 460 {
                put_side_shelves(x, y_up + t + (up_h - 2 * t) / 2, duct);
            }
            put_doors(x, y_up, up_h, false);
            // Đèn LED thanh 3000K chiếu sáng hốc kệ gia vị hở (tự tính mét dài LED vào BOM).
            if wi > 60 {
                let led_y = if niche_h >= 120 { y_up - 8 } else { y0 + 2 };
                led_strip(x, k.book, [hx + 10, led_y, (zf - 38).max(zb + 10)], [wi - 20, 8, 14]);
            }
            if !b.cabin.hide_hood {
                let visor_y = (y_up - 28).max(y0 + t + 4);
                x.show(Role::MetalLight, [hx + 6, visor_y, (zb + 16).min(zf - 40)], [(wi - 12).max(40), 28, (zf + tf - zb - 10).max(120)], Motion::Fixed);
                x.show(Role::MetalDark, [hx + 24, visor_y - 2, (zb + 28).min(zf - 40)], [(wi - 48).max(30), 4, (full - 56).max(60)], Motion::Fixed);
            }
        }
    }
    x.zone_colors = [String::new(), String::new()];
}

/// Bóc tách đầy đủ ván thùng, mặt cánh (gập đôi Blum Aventos HF / nâng 1 cánh Blum HK / thủy lực / cánh mở),
/// giá bát đĩa 2 tầng nâng hạ inox 304 (có giỏ đũa & khay hứng nước) và tự động tính phụ kiện đi kèm vào BOM.
fn explode_dish_bay(x: &mut Exploded, s: &Spec, b: &Bay, k: &CabinBox) {
    use Axis::*;
    let thick = |id: &str| k.book.board(id).map_or(0, |b| b.thickness);
    let (t, c, e, fe) = (thick(&s.carcass), s.carcass.as_str(), s.edge.as_str(), s.front_edge.as_str());
    let CabinBox { th, y0, depth, tb, zb, zf, .. } = *k;
    let zo = if k.groove.is_some() { 0 } else { tb };
    let full = zf - zo;
    let band = if s.band_all { (2, 2) } else { (1, 0) };
    let (x0, mw) = (b.x, b.w);
    let hx = b.bx + t;
    let wi = b.bw - 2 * t;
    if wi < 80 || th < 200 || full < 80 || t <= 0 {
        return;
    }
    let dish = b.cabin.dish;
    let slot0 = b.tiers.get(k.ti).and_then(|v| v.first());
    let z = slot0.map(|sl| &sl.zone);
    x.scope = format!("z{}.{}.0", k.i, k.ti);
    if let Some(z) = z {
        x.zone_colors = [k.book.resolve_color_id(&z.front_color).to_string(), k.book.resolve_color_id(&z.box_color).to_string()];
        for ex in &z.extras {
            x.hw(&ex.hw, ex.qty);
        }
    }
    let z_fc = z.map_or("", |z| k.book.resolve_color_id(&z.front_color));
    let (f_owned, z_fe_owned, tf) = if let Some(z) = z.filter(|z| !z.front.is_empty()) {
        let fb = z.front.clone();
        let fe2 = k.book.edge_for_board(&fb, z_fc, fe);
        let t2 = thick(&fb);
        (fb, fe2, t2)
    } else if !z_fc.is_empty() {
        let z_milled = z.is_some_and(|z| {
            z.style.unwrap_or(s.style).milled()
                || z.leaves.iter().any(|l| l.style.is_some_and(DoorStyle::milled))
        });
        resolve_override_board(k.book, &s.front, fe, z_fc, z_milled)
    } else {
        (s.front.clone(), fe.to_string(), thick(&s.front))
    };
    let (f, z_fe) = (f_owned.as_str(), z_fe_owned.as_str());
    let z_hinge = z.filter(|z| !z.hinge.is_empty()).map_or(s.hinge.as_str(), |z| z.hinge.as_str());

    // Cảnh báo kỹ thuật theo khổ tiêu chuẩn giá bát 2 tầng (600 / 700 / 800 / 900 mm).
    if b.bw < 560 || b.bw > 960 {
        x.warn(format!("Khoang giá bát rộng {} mm ngoài khổ phụ kiện chuẩn (600 / 700 / 800 / 900 mm)", b.bw));
    }
    if depth < 270 {
        x.warn(format!("Lòng tủ sâu {depth} mm quá nông cho giá bát 2 tầng (nên sâu phủ bì ≥ 320 mm)"));
    }
    if th < 560 {
        x.warn(format!("Thùng tủ cao {th} mm quá thấp cho giá bát 2 tầng nâng hạ (nên cao 700–850 mm)"));
    }

    // 1. Thùng tủ: 2 hồi chịu lực treo giá bát + đáy (ghi chú lắp khay hứng nước) + nóc + hậu.
    for (side_k, px) in [(0usize, b.bx), (1usize, b.bx + b.bw - t)] {
        let (fin, wide) = k.outer[side_k].unwrap_or((EndFinish::Inner, false));
        let side_band = if fin == EndFinish::Clad && wide { (0, 0) } else { band };
        x.put("Hồi tủ", c, t, th, full, e, side_band, at([px, y0, zo], Y, Z, Role::Carcass));
    }
    x.next_note = Some("Khoang giá bát đĩa 2 tầng (lắp khay hứng nước inox)".into());
    x.put("Đáy tủ", c, t, wi, full, e, band, at([hx, y0, zo], X, Z, Role::Carcass));
    x.put("Nóc tủ", c, t, wi, full, e, band, at([hx, y0 + th - t, zo], X, Z, Role::Carcass));
    if !s.back.is_empty() && tb > 0 {
        if let Some((gz, gd)) = k.groove {
            let hi = (th - 2 * t + 2 * gd).max(20);
            if gz + tb <= zf && hi > 0 && wi + 2 * gd > 0 {
                x.put("Hậu tủ", &s.back, tb, hi, wi + 2 * gd, "", (0, 0), at([hx - gd, y0 + t - gd, gz], Y, X, Role::Back));
            }
        } else {
            x.put("Hậu tủ", &s.back, tb, th, b.bw, "", (0, 0), at([b.bx, y0, 0], Y, X, Role::Back));
        }
    }
    if z.is_some_and(|z| z.led) && wi > 60 {
        led_strip(x, k.book, [hx + 10, y0 + th - t - 8, (zf - 45).max(zb + 10)], [wi - 20, 8, 14]);
    }

    let count_hw = |x: &mut Exploded, id: &str, qty: i64, what: &str| {
        if !id.is_empty() && k.book.hw(id).is_some() {
            x.hw(id, qty);
        } else {
            x.warn(format!("Bảng giá không có phụ kiện mã “{id}” nên {what} chưa được tính tiền"));
        }
    };

    // 2. Mặt cánh & cơ cấu tay nâng cánh (Blum Aventos HF gập đôi / Blum HK 1 cánh / thủy lực / cánh mở đôi).
    let in_h = th - 2 * t;
    if !f.is_empty() && tf > 0 && mw > GAP + 20 && th > GAP + 20 {
        if dish.is_bifold() {
            // Blum Aventos HF: 2 cánh ngang gập đôi, tay nắm đặt ở cạnh dưới cánh dưới theo chuẩn kỹ thuật Blum.
            let dw = mw - GAP;
            let dh_bot = (th - 2 * GAP) / 2;
            let dh_top = th - 2 * GAP - dh_bot;
            if dh_bot >= 80 && dh_top >= 80 {
                let y_bot = y0 + 1;
                let y_top = y_bot + dh_bot + GAP;
                let top_pivot = y_top + dh_top;
                let mid_pivot = y_bot + dh_bot;
                let look_top = (z.map_or(s.style, |z| z.look(s, 0).0), Pull::None);
                let look_bot = z.map_or((s.style, s.pull), |z| z.look(s, 0));
                let pos_bot = z.map_or(s.pull_pos, |z| z.pull_pos(s, 0));
                let m_top = Motion::Lift(top_pivot, zf);
                let m_bot = Motion::LiftFold(top_pivot, mid_pivot);
                front(x, s, k.book, Face {
                    name: "Cánh trên gập đôi", board: f, edge: z_fe, t: tf,
                    o: [x0 + 1, y_top, zf], w: dw, h: dh_top, motion: m_top,
                    look: look_top, bar: None, side: 2, end: 2,
                });
                let fo_bot = [x0 + 1, y_bot, zf];
                let (bar, side, end) = place_pull(x, FaceRole::Lift, pos_bot, look_bot.1, fo_bot, dw, dh_bot, tf);
                front(x, s, k.book, Face {
                    name: "Cánh dưới gập đôi", board: f, edge: z_fe, t: tf,
                    o: fo_bot, w: dw, h: dh_bot, motion: m_bot,
                    look: look_bot, bar, side, end,
                });
                x.hw(z_hinge, hinges_for(dw));
                if let Some(lid) = dish.lift_hw(&k.book.bindings.lift) {
                    count_hw(x, lid, 1, "tay nâng cánh gập đôi Blum Aventos HF");
                }
                x.grips();
                // Mô hình 3D 2 cụm hộp lực & cánh tay đòn Blum Aventos HF áp 2 hồi trên.
                if in_h >= 240 && depth >= 180 {
                    let ph = 116.min(in_h / 3);
                    let pd = 210.min(depth - 28).max(110);
                    let py = y0 + th - t - ph - 16;
                    let pz = (zf - pd - 16).max(zb + 8);
                    for px in [hx + 1, hx + wi - 22] {
                        x.show(Role::MetalDark, [px, py, pz], [21, ph, pd], Motion::Fixed);
                    }
                    let arm_l = (in_h * 34 / 100).clamp(150, 260).min(in_h - 80);
                    let arm_y = (py - arm_l / 2 + 24).max(y0 + t + 30);
                    let arm_z = (zf - 54).max(zb + 24);
                    let tilt = Tilt { axis: X, at: [arm_y + arm_l / 2, arm_z + 6], deg: -2400 };
                    for ax in [hx + 18, hx + wi - 28] {
                        x.show_tilt(Role::MetalLight, [ax, arm_y, arm_z], [10, arm_l, 12], tilt);
                    }
                }
            }
        } else if dish.is_single_lift() {
            // 1 cánh nâng nguyên tấm (Blum Aventos HK-top hoặc tay nâng thủy lực).
            let (dw, dh) = (mw - GAP, th - GAP);
            let fo = [x0 + 1, y0 + 1, zf];
            let lift = Motion::Lift(y0 + 1 + dh, zf);
            let look = z.map_or((s.style, s.pull), |z| z.look(s, 0));
            let pos = z.map_or(s.pull_pos, |z| z.pull_pos(s, 0));
            let (bar, side, end) = place_pull(x, FaceRole::Lift, pos, look.1, fo, dw, dh, tf);
            front(x, s, k.book, Face {
                name: "Cánh nâng khoang giá bát", board: f, edge: z_fe, t: tf,
                o: fo, w: dw, h: dh, motion: lift, look, bar, side, end,
            });
            if dish == DishRack::PullDownPiston {
                x.hw(z_hinge, hinges_for(dw));
            }
            if let Some(lid) = dish.lift_hw(&k.book.bindings.lift) {
                count_hw(x, lid, 1, if dish == DishRack::PullDownBlumHk { "tay nâng 1 cánh Blum Aventos HK-top" } else { "tay nâng cánh thủy lực" });
            }
            x.grips();
            if in_h >= 200 && depth >= 160 {
                let ph = 86.min(in_h / 4);
                let pd = 185.min(depth - 28).max(95);
                let py = y0 + th - t - ph - 20;
                let pz = (zf - pd - 18).max(zb + 8);
                for px in [hx + 1, hx + wi - 20] {
                    x.show(Role::MetalDark, [px, py, pz], [19, ph, pd], Motion::Fixed);
                    x.show(Role::MetalLight, [px + 5, py + ph / 2 - 4, pz + pd - 10], [9, 9, (zf - (pz + pd - 10)).max(24)], Motion::Fixed);
                }
            }
        } else {
            // Cánh mở đôi truyền thống (hoặc 1 cánh nếu rộng ≤ 600 mm).
            let nd_cfg = z.map_or(0, |z| z.n);
            let nd = if nd_cfg > 0 { nd_cfg } else { 1 + i64::from(mw > 600) };
            let (dw, dh) = ((mw - GAP * nd) / nd, th - GAP);
            if dw >= 30 {
                for j in 0..nd {
                    let left = match (nd, z.map_or(0, |z| z.side)) {
                        (1, 1) => true,
                        (1, 2) => false,
                        (1, _) => !k.near[0],
                        _ => j % 2 == 0,
                    };
                    let px = x0 + 1 + j * (dw + GAP);
                    let near = if left { k.near[0] && px <= x0 + 1 } else { k.near[1] && px + dw + GAP >= x0 + mw };
                    let motion = Motion::Swing(if left { px } else { px + dw }, left, near);
                    let fo = [px, y0 + 1, zf];
                    let look = z.map_or((s.style, s.pull), |z| z.look(s, j as usize));
                    let pos = z.map_or(s.pull_pos, |z| z.pull_pos(s, j as usize));
                    let role = FaceRole::Swing { hinge_left: left, def_top: false, tall: false, waist_y: 1000 };
                    let (bar, side, end) = place_pull(x, role, pos, look.1, fo, dw, dh, tf);
                    front(x, s, k.book, Face {
                        name: "Cánh khoang giá bát", board: f, edge: z_fe, t: tf,
                        o: fo, w: dw, h: dh, motion, look, bar, side, end,
                    });
                }
                x.hw(z_hinge, nd * hinges_for(dh));
                x.grips();
            }
        }
    }

    // 3. Phụ kiện giá bát đĩa 2 tầng inox 304 đi kèm (tự cộng vào BOM & báo giá).
    if let Some(rid) = dish.rack_hw() {
        count_hw(x, rid, 1, if dish.is_pulldown() { "giá bát nâng hạ 2 tầng inox 304" } else { "giá bát đĩa 2 tầng cố định inox 304" });
    }

    // 4. Mô hình 3D giá bát đĩa 2 tầng inox 304 (tầng trên úp đĩa, tầng dưới úp bát + giỏ đũa + khay hứng nước + hộp trợ lực nâng hạ).
    let side_box = if dish.is_pulldown() { 22 } else { 8 };
    let rw = (wi - 2 * side_box - 8).max(120);
    let rd = (depth - 34).clamp(150, 286).min((depth - 16).max(80));
    if rw >= 120 && in_h >= 340 && rd >= 120 {
        let rx0 = hx + (wi - rw) / 2;
        let rz0 = zb + (depth - rd) / 2;
        // Hai cụm hộp trợ lực nâng hạ gắn cố định lên hồi trái/phải của thùng tủ.
        if dish.is_pulldown() {
            let bh = (in_h * 42 / 100).clamp(160, 250).min(in_h - 100);
            let bd = (rd - 34).clamp(110, 210);
            let by = y0 + t + 48;
            let bz = rz0 + (rd - bd) / 2;
            for px in [hx + 1, hx + wi - 20] {
                x.show(Role::MetalDark, [px, by, bz], [19, bh, bd], Motion::Fixed);
            }
            // Tay đòn chữ X trợ lực nối hộp lực với khung giá bát.
            for ax in [hx + 20, hx + wi - 26] {
                x.show(Role::MetalLight, [ax, by + 36, bz + 20], [6, 10, bd - 24], Motion::Fixed);
                x.show(Role::MetalLight, [ax, by + bh - 46, bz + 20], [6, 10, bd - 24], Motion::Fixed);
            }
        }

        let rack_m = if dish.is_pulldown() {
            Motion::PullDown((depth - 18).clamp(180, 280), (in_h * 36 / 100).clamp(160, 240))
        } else {
            Motion::Fixed
        };
        let y_lo = y0 + t + 56;
        let y_hi = (y0 + t + (in_h * 52 / 100)).max(y_lo + 200).min(y0 + th - t - 160);
        let frame_h = (y_hi + 96 - y_lo).max(240);

        // Khung trụ đứng 2 bên liên kết tầng dưới & tầng trên.
        for px in [rx0, rx0 + rw - 10] {
            for pz in [rz0 + 16, rz0 + rd - 26] {
                x.show(Role::MetalLight, [px, y_lo, pz], [10, frame_h, 10], rack_m);
            }
            x.show(Role::MetalLight, [px, y_lo, rz0 + 16], [10, 12, rd - 32], rack_m);
            x.show(Role::MetalLight, [px, y_hi, rz0 + 16], [10, 12, rd - 32], rack_m);
        }

        // Khay hứng nước inox nằm ngay dưới tầng dưới.
        x.show(Role::MetalLight, [rx0 + 6, y_lo - 18, rz0 + 8], [rw - 12, 6, rd - 16], rack_m);
        x.show(Role::TrimDark, [rx0 + 4, y_lo - 14, rz0 + rd - 12], [rw - 8, 8, 6], rack_m);

        // Vẽ khung giỏ inox chữ nhật cho từng tầng (thanh đáy + lan can chắn rơi bát đĩa).
        let put_basket = |x: &mut Exploded, yb: i64, rail_h: i64| {
            // Đáy trước & sau + lan can trên trước & sau
            for dz in [0, rd - 10] {
                x.show(Role::MetalLight, [rx0, yb, rz0 + dz], [rw, 10, 10], rack_m);
                x.show(Role::MetalLight, [rx0, yb + rail_h, rz0 + dz], [rw, 8, 8], rack_m);
            }
            for px in [rx0, rx0 + rw - 8] {
                x.show(Role::MetalLight, [px, yb + rail_h, rz0], [8, 8, rd], rack_m);
            }
        };

        // --- Tầng dưới: úp bát con + giỏ cắm đũa thìa + tay kéo nâng hạ ---
        put_basket(x, y_lo, 54);
        let chop_w = 82.min(rw / 4).max(56);
        let bowl_w = (rw - chop_w - 20).max(80);
        // Nan đáy úp bát
        let n_wire = (bowl_w / 48).clamp(3, 14);
        for i in 1..n_wire {
            let wx = rx0 + 10 + bowl_w * i / n_wire;
            x.show(Role::MetalLight, [wx, y_lo + 2, rz0 + 10], [5, 5, rd - 20], rack_m);
        }
        // Giỏ đựng đũa thìa inox đặt gọn góc phải tầng dưới
        let cx = rx0 + rw - chop_w - 6;
        let ch = 96.min(y_hi - y_lo - 40).max(60);
        x.show(Role::MetalLight, [cx, y_lo + 4, rz0 + 16], [chop_w, ch, rd - 36], rack_m);
        x.show(Role::TrimDark, [cx - 2, y_lo + 4 + ch - 8, rz0 + 14], [chop_w + 4, 10, rd - 32], rack_m);
        // Bó đũa / thìa minh hoạ cắm đứng trong giỏ
        for k_s in 0..3 {
            x.show(Role::MetalDark, [cx + 14 + k_s * ((chop_w - 28) / 2).max(12), y_lo + 14, rz0 + rd / 2 - 4], [5, ch + 46, 5], rack_m);
        }
        // Bát sứ trắng xếp gọn trên tầng dưới
        let n_bowls = (bowl_w / 108).clamp(2, 6);
        for i in 0..n_bowls {
            let bx = rx0 + 18 + i * (bowl_w - 20) / n_bowls;
            let bw_b = 76.min((bowl_w - 20) / n_bowls - 12).max(42);
            x.show(Role::Ceramic, [bx, y_lo + 10, rz0 + 28], [bw_b, 48, (rd - 56).clamp(60, 130)], rack_m);
        }
        // Tay kéo hạ giá bát đặt ngang mặt trước tầng dưới (chỉ có trên loại nâng hạ)
        if dish.is_pulldown() {
            let bar_w = (rw * 72 / 100).max(160).min(rw - 24);
            let bar_x = rx0 + (rw - bar_w) / 2;
            let bar_z = (rz0 + rd + 4).min(zf - 12);
            x.show(Role::TrimDark, [bar_x, y_lo - 24, bar_z], [bar_w, 12, 12], rack_m);
            for arm_x in [bar_x, bar_x + bar_w - 8] {
                x.show(Role::MetalLight, [arm_x, y_lo - 24, rz0 + rd - 10], [8, 30, (bar_z - (rz0 + rd - 10) + 8).max(12)], rack_m);
            }
        }

        // --- Tầng trên: nan chia úp đĩa đứng + đĩa sứ trắng ---
        put_basket(x, y_hi, 62);
        let plate_h = (y0 + th - t - y_hi - 34).clamp(110, 175);
        let plate_d = (rd - 40).clamp(100, 185);
        let n_div = (rw / 46).clamp(4, 18);
        for i in 1..n_div {
            let wx = rx0 + rw * i / n_div;
            x.show(Role::MetalLight, [wx, y_hi + 2, rz0 + 10], [5, 5, rd - 20], rack_m);
            x.show(Role::MetalLight, [wx, y_hi + 6, rz0 + 18], [4, 72.min(plate_h / 2), 4], rack_m);
        }
        let n_plates = (rw / 86).clamp(3, 8);
        for i in 0..n_plates {
            let px = rx0 + 28 + i * (rw - 56) / n_plates;
            x.show(Role::Ceramic, [px, y_hi + 12, rz0 + (rd - plate_d) / 2], [11, plate_h, plate_d], rack_m);
        }
    }

    x.zone_colors = [String::new(), String::new()];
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
        let pos = own.pull_pos.unwrap_or(s.pull_pos);
        // Tay nắm âm ở mép ngoài cánh (hoặc theo vị trí chọn), luôn mỏng 6 mm để không vướng khi hai cánh lướt qua nhau.
        let first = k * 2 < m;
        let fo = [px, y0 + t + 15, z];
        let (bar, side, end) = place_pull(x, FaceRole::Slide { def_left: first, waist_y: 950 }, pos, look.1, fo, dw, dh, tf);
        front(x, s, book, Face { name: "Cánh lùa", board: &s.front, edge: &s.front_edge, t: tf, o: fo, w: dw, h: dh, motion, look, bar, side, end });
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
                x.zone_colors = [book.resolve_color_id(&z.front_color).to_string(), book.resolve_color_id(&z.box_color).to_string()];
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
            if !s.handle.is_empty() && !matches!(s.pull, Pull::None | Pull::Push) {
                let hl = 160.min((dh / 2).max(20));
                let hy = if !lower { y0 + 50 } else if th > 1300 { (1000 - hl / 2).max(y0 + 50) } else if s.plinth > 0 { y0 + dh - hl - 50 } else { y0 + 50 };
                let my = 39.min((dh / 3).max(16));
                let h_len = 160.min((w2 - 70).max(40)).min((w2 - 20).max(20));
                match s.pull_pos {
                    PullPos::Top => x.show(Role::Handle, [arm, y0 + 1 + dh - my - 6, arm + 1 + (w2 - h_len) / 2], [24, 12, h_len], fold),
                    PullPos::Bottom => x.show(Role::Handle, [arm, y0 + 1 + my - 6, arm + 1 + (w2 - h_len) / 2], [24, 12, h_len], fold),
                    PullPos::Right => {
                        x.warn("Tay nắm đặt bên phải đang trùng phía bản lề gập của cánh góc: nên chọn Trái, Trên hoặc Dưới");
                        x.show(Role::Handle, [arm, hy, arm + 1 + 33.min(w2 / 3)], [24, hl, 12], fold);
                    }
                    PullPos::Auto | PullPos::Left => x.show(Role::Handle, [arm, hy, arm + 1 + w2 - 45], [24, hl, 12], fold),
                }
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
                let fo = [px, y0 + 1, mid[1]];
                let look = Zone::default().look(s, 0);
                let role = FaceRole::Swing { hinge_left: left, def_top: lower && s.plinth > 0, tall: lower && th > 1300, waist_y: 1000 };
                let (bar, side, end) = place_pull(x, role, s.pull_pos, look.1, fo, dw, dh, tf);
                let first = x.placed.len();
                x.tilt(turn);
                front(x, s, book, Face { name: "Cánh chéo", board: f, edge: fe, t: tf, o: fo, w: dw, h: dh, motion: Motion::Swing(if left { px } else { px + dw }, left, true), look, bar, side, end });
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
        let color_id = book.resolve_color_id(raw_color);
        let board_color = book
            .board(&p.board)
            .and_then(|b| book.color_applies_to_board(b, color_id))
            .filter(|col| col.price > 0)
            .map_or("", |col| col.id.as_str());
        *area.entry((&p.board, board_color)).or_default() += p.area_mm2();
        if p.edge_mm() > 0 && book.board(&p.board).is_some_and(|b| !b.by_area) {
            let edge_color = if book.board(&p.board).is_some_and(|b| book.board_uses_color(b, color_id)) {
                book.edge(&p.edge)
                    .and_then(|e| book.color_applies_to_edge(e, color_id))
                    .map_or("", |col| col.id.as_str())
            } else {
                ""
            };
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
            let mut x = explode_colored(&i.spec, i.w, i.d, i.h, &i.colors, book);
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
                let raw_color = if !p.color.is_empty() { p.color.as_str() } else { i.colors[usize::from(!p.front)].as_str() };
                let color_id = book.resolve_color_id(raw_color);
                match book.board(&p.board) {
                    None => missing = true,
                    Some(b) => {
                        if book.effective_board_price(&b.id, color_id) <= 0 {
                            extra_notes.push(format!("Ván “{}” đang có giá nhập 0 đ nên chưa tính được giá vốn", b.name));
                            missing = true;
                        }
                        if !b.by_area {
                            if p.edge_mm() > 0 {
                                let edge_cid = if book.board_uses_color(b, color_id) { color_id } else { "" };
                                match book.edge(&p.edge) {
                                    None => missing = true,
                                    Some(e) if book.effective_edge_price(&e.id, edge_cid) <= 0 => {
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

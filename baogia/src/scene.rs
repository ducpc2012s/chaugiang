//! Hình khối 3D: tủ gỗ dựng từ chính bảng bóc tách, đồ trang trí dựng từ khối
//! cơ bản nên kéo giãn được mà không méo. Giao diện chỉ vẽ lại những gì ở đây.

use crate::{calc::*, form::*, model::*};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Kind {
    /// Khối hộp / hộp bo góc / trụ theo trục y, x, z / cầu dẹt / chóp cụt.
    #[serde(rename = "b")]
    Box,
    #[serde(rename = "r")]
    Round,
    #[serde(rename = "y")]
    CylY,
    #[serde(rename = "x")]
    CylX,
    #[serde(rename = "z")]
    CylZ,
    #[serde(rename = "e")]
    Ball,
    #[serde(rename = "c")]
    Cone,
}

/// Một khối nằm gọn trong hộp `o`..`o+d` (mm; gốc trái – sau – dưới của vật).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Prim {
    pub k: Kind,
    pub o: [i64; 3],
    pub d: [i64; 3],
    pub m: &'static str,
    /// Bán kính bo (hộp bo góc) hoặc % bề rộng đỉnh so với đáy (chóp cụt).
    #[serde(skip_serializing_if = "is_zero")]
    pub r: i64,
    /// Chiều vân gỗ: 0 = x, 1 = y, 2 = z.
    pub g: u8,
    /// Mở cánh: `[1, x bản lề, 1 = bên trái, +2 = chỉ mở tới 90°]`, `[5, cao độ cạnh trên, z]` (cánh nâng), `[2, quãng kéo ra, 0]`, `[3, quãng lùa ngang, 0]`
    /// hoặc `[4, x bản lề, x nếp gập]` (cánh thứ hai của tủ góc).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v: Option<[i64; 3]>,
    /// Tấm thứ mấy trong danh sách tấm gửi kèm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p: Option<usize>,
    /// Biên dạng của tấm, kèm trục chiều dài và chiều rộng.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s: Option<(Form, [u8; 2])>,
    /// Quay cả tấm quanh một trục: [trục, hai toạ độ điểm quay, phần trăm độ].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t: Option<[i64; 4]>,
    /// Mã màu riêng của tấm/ô (rỗng = theo màu cánh/thùng chung của tủ).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub c: String,
}
fn is_zero(v: &i64) -> bool {
    *v == 0
}

fn prim(k: Kind, o: [i64; 3], d: [i64; 3], m: &'static str, r: i64) -> Prim {
    Prim { k, o, d: d.map(|x| x.max(1)), m, r, g: 1, v: None, p: None, s: None, t: None, c: String::new() }
}

pub const STONE_T: i64 = 40;

/// Một tấm để chọn, sửa riêng vật tư/kích thước và khoét trong giao diện 3D.
#[derive(Clone, Debug, Serialize)]
pub struct Piece {
    pub key: String,
    pub name: String,
    pub o: [i64; 3],
    pub d: [i64; 3],
    /// Dài, rộng, dày và trục của chiều dài, chiều rộng.
    pub size: [i64; 3],
    pub ax: [u8; 2],
    pub band: [bool; 4],
    pub board: String,
    pub edge: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
    pub role: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Đặt ngoài theo m²: không khoét được. `ell` = tấm chữ L.
    pub out: bool,
    pub ell: [i64; 2],
    #[serde(skip_serializing_if = "Form::plain")]
    pub form: Form,
}

pub fn pieces(x: &Exploded, book: &PriceBook) -> Vec<Piece> {
    x.panels.iter().map(|p| {
        let (o, d) = p.own_frame().unwrap_or(([0; 3], [0; 3]));
        let role = match p.role {
            Role::Front => "canh",
            Role::Back => "hau",
            Role::Carcass => "thung",
            _ => "khac",
        };
        Piece {
            key: p.key.clone(), name: if p.name == "Đáy / nóc tủ" { if p.key.ends_with("#0") { "Đáy tủ" } else { "Nóc tủ" }.into() } else { p.name.clone() }, o, d, size: p.size,
            ax: p.place.map_or([1, 0], |(_, l, w)| [l as u8, w as u8]), band: p.band,
            board: p.board.clone(), edge: p.edge.clone(), color: p.color.clone(), role, note: p.note.clone(),
            out: book.board(&p.board).is_none_or(|b| b.by_area), ell: p.notch, form: p.form.clone(),
        }
    }).collect()
}

/// Hình của một sản phẩm gỗ. `Err` = cấu tạo chưa dựng được, vẽ khối thay thế.
pub fn product(s: &Spec, size: (i64, i64, i64), stone: bool, by_spec: bool, book: &PriceBook) -> Vec<Prim> {
    let x = if by_spec { explode(s, size.0, size.1, size.2, book) } else { Exploded::default() };
    shapes(&x, s, size, stone, by_spec, book)
}

pub fn shapes(x: &Exploded, s: &Spec, (w, d, h): (i64, i64, i64), stone: bool, by_spec: bool, book: &PriceBook) -> Vec<Prim> {
    let mut out: Vec<Prim> = Vec::new();
    if by_spec {
        let mut whole = std::collections::BTreeSet::new();
        for p in &x.placed {
            let panel = p.panel.map(|i| &x.panels[i]);
            let area = book.board(&p.board).is_some_and(|b| b.by_area);
            let (k, m, r) = match p.role {
                Role::Insert => (Kind::Box, match p.board.as_str() { "may" => "may", "guong" => "guong", _ => "kinh" }, 0),
                _ if area => (Kind::Box, "kinh", 0),
                Role::Front => (Kind::Box, "canh", 0),
                Role::Carcass => (Kind::Box, "thung", 0),
                Role::Back => (Kind::Box, "hau", 0),
                Role::Handle => (Kind::Round, "taynam", 5),
                Role::Rod => (if p.d[2] > p.d[0] { Kind::CylZ } else { Kind::CylX }, "inox", 0),
                Role::Mattress => (Kind::Round, "nem", 50),
                Role::Pillow => (Kind::Round, "goi", 55),
                Role::Knob => (Kind::Ball, "taynam", 0),
                Role::Led => (Kind::Box, "densang", 0),
                Role::Bottle => (Kind::CylZ, "chai", 0),
                Role::Rail => (Kind::CylZ, "inox", 0),
            };
            let v = match p.motion {
                Motion::Fixed => None,
                Motion::Swing(x, left, stop) => Some([1, x, i64::from(left) + 2 * i64::from(stop)]),
                Motion::Slide(n) => Some([2, n, 0]),
                Motion::Shift(n) => Some([3, n, 0]),
                Motion::Fold(x, fold) => Some([4, x, fold]),
                Motion::Lift(y, z) => Some([5, y, z]),
            };
            let (mut o, mut size, mut shape) = (p.o, p.d, None);
            if let Some(q) = panel.filter(|q| !q.form.plain()) {
                let (_, l, wd) = q.place.unwrap_or((p.o, Axis::Y, Axis::X));
                let mut form = q.form.clone();
                if q.notch != [0, 0] {
                    // Tấm chữ L có lỗ: vẽ liền một tấm thay cho hai hộp.
                    if !whole.insert(p.panel) {
                        continue;
                    }
                    (o, size) = q.own_frame().unwrap_or((o, size));
                    let [a, b] = [q.size[0] * 10, q.size[1] * 10];
                    let [c, e] = [a - q.notch[0] * 10, b - q.notch[1] * 10];
                    form.outline = [(0, 0), (a, 0), (a, e), (c, e), (c, b), (0, b)].map(|(x, y)| Vtx { x, y, r: 0, e: 0 }).to_vec();
                }
                shape = Some((form, [l as u8, wd as u8]));
            }
            let t = p.tilt.map(|t| [t.axis as i64, t.at[0], t.at[1], t.deg]);
            out.push(Prim { v, g: p.grain as u8, p: p.panel, s: shape, t, c: p.color.clone(), ..prim(k, o, size, m, r) });
        }
    }
    if out.is_empty() {
        // Chi tiết tự khai báo hoặc hàng thuê ngoài: chỉ biết kích thước bao.
        let glass = !by_spec && h > 0;
        out.push(prim(Kind::Box, [0, 0, 0], [w, h.max(20), if d > 0 { d } else { 8 }], if glass { "kinhmau" } else { "canh" }, 0));
    }
    if stone {
        match s.arm_in(w, d).filter(|_| by_spec) {
            // Mặt đá chữ L theo tủ góc, mép trước nhô 20 mm ở cả hai nhánh.
            Some(a) => {
                out.push(prim(Kind::Box, [0, h, 0], [w, STONE_T, a + 20], "da", 0));
                out.push(prim(Kind::Box, [0, h, a + 20], [a + 20, STONE_T, d - a - 20], "da", 0));
            }
            None => {
                // Đầu đâm vào dãy vuông góc: đá dãy kia đã nhô 20 mm nên dãy này lùi lại cho khít.
                let cut = s.ends.map(|e| if by_spec && e.butt { 20 } else { 0 });
                out.push(prim(Kind::Box, [cut[0], h, 0], [w - cut[0] - cut[1], STONE_T, d + 20], "da", 0));
            }
        }
    }
    out
}

/// Mặt hàng trong thư viện trang trí / thiết bị / hiện trạng.
#[derive(Clone, Copy, Serialize)]
pub struct Decor {
    pub kind: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub size: [i64; 3],
    /// Cao độ đáy mặc định.
    pub z: i64,
    /// `true` = tự áp lưng vào tường.
    pub wall: bool,
    /// Màu mặc định của phần chính.
    pub color: &'static str,
}

const fn dc(group: &'static str, kind: &'static str, name: &'static str, size: [i64; 3], z: i64, wall: bool, color: &'static str) -> Decor {
    Decor { kind, group, name, size, z, wall, color }
}

const KH: &str = "Phòng khách";
const BE: &str = "Bếp & ăn";
const NG: &str = "Ngủ & làm việc";
const WC: &str = "Vệ sinh & giặt";
const TB: &str = "Đèn & trang trí";
/// Hiện trạng công trình: đo ngoài hiện trường, không bán.
pub const HT: &str = "Hiện trạng";

/// Kích thước theo thứ tự Dài, Sâu, Cao.
pub const DECOR: &[Decor] = &[
    dc(KH, "sofa", "Sofa 3 chỗ", [2200, 900, 780], 0, true, "be"),
    dc(KH, "sofa2", "Sofa 2 chỗ", [1600, 880, 780], 0, true, "xam-nhat"),
    dc(KH, "sofal", "Sofa góc L", [2700, 1650, 780], 0, true, "xam-nhat"),
    dc(KH, "ghe-banh", "Ghế bành", [850, 850, 800], 0, false, "xanh-reu"),
    dc(KH, "ban-tra", "Bàn trà", [1200, 600, 400], 0, false, "oc-cho"),
    dc(KH, "ban-tra-tron", "Bàn trà tròn", [800, 800, 420], 0, false, "soi"),
    dc(KH, "tv", "Tivi 65 inch", [1450, 70, 830], 850, true, "den"),
    dc(KH, "tham", "Thảm trải sàn", [2400, 1600, 12], 0, false, "kem"),
    dc(BE, "ban-an", "Bàn ăn chữ nhật", [1600, 850, 750], 0, false, "soi"),
    dc(BE, "ban-an-tron", "Bàn ăn tròn", [1200, 1200, 750], 0, false, "soi"),
    dc(BE, "ghe-an", "Ghế ăn", [450, 520, 820], 0, false, "xanh-reu"),
    dc(BE, "ghe-bar", "Ghế bar", [400, 420, 950], 0, false, "den"),
    dc(BE, "tu-lanh", "Tủ lạnh 2 cánh lớn", [910, 720, 1780], 0, true, "xam-dam"),
    dc(BE, "tu-lanh-nho", "Tủ lạnh ngăn đá trên", [600, 660, 1700], 0, true, "xam-nhat"),
    dc(BE, "bep-tu", "Bếp từ âm", [750, 440, 8], 850, true, "den"),
    dc(BE, "chau", "Chậu rửa + vòi", [800, 460, 330], 850, true, "trang"),
    dc(BE, "hut-mui", "Hút mùi", [750, 480, 650], 1550, true, "den"),
    dc(BE, "lo-nuong", "Lò nướng / lò vi sóng", [595, 550, 460], 850, true, "den"),
    dc(NG, "ghe-xoay", "Ghế làm việc", [620, 620, 1050], 0, false, "den"),
    dc(NG, "may-tinh", "Màn hình máy tính", [610, 200, 470], 750, true, "den"),
    dc(NG, "den-ban", "Đèn bàn", [260, 260, 450], 450, false, "kem"),
    dc(NG, "guong", "Gương đứng", [600, 40, 1600], 200, true, "soi"),
    dc(NG, "don", "Đôn / ghế trang điểm", [420, 420, 440], 0, false, "hong-dat"),
    dc(WC, "bon-cau", "Bồn cầu", [380, 700, 760], 0, true, "trang"),
    dc(WC, "lavabo", "Chậu lavabo đặt bàn", [500, 400, 340], 800, true, "trang"),
    dc(WC, "tam-dung", "Vách kính tắm đứng", [900, 900, 2000], 0, true, "trang"),
    dc(WC, "bon-tam", "Bồn tắm", [1600, 750, 560], 0, true, "trang"),
    dc(WC, "may-giat", "Máy giặt / sấy", [600, 600, 850], 0, true, "trang"),
    dc(TB, "dieu-hoa", "Điều hoà treo tường", [900, 220, 300], 2250, true, "trang"),
    dc(TB, "den-tha", "Đèn thả", [450, 450, 700], 1900, false, "den"),
    dc(TB, "den-op", "Đèn ốp trần", [500, 500, 80], 2620, false, "trang"),
    dc(TB, "den-cay", "Đèn cây", [420, 420, 1600], 0, false, "kem"),
    dc(TB, "cay", "Chậu cây", [700, 700, 1500], 0, false, "trang"),
    dc(TB, "cay-nho", "Bình cây nhỏ", [260, 260, 420], 750, false, "dat-nung"),
    dc(TB, "tranh", "Tranh treo", [900, 30, 600], 1400, true, "den"),
    dc(TB, "rem", "Rèm cửa", [2000, 140, 2600], 50, true, "kem"),
    dc(HT, "tuong", "Vách ngăn / tường lửng", [2000, 100, 2700], 0, false, "trang"),
    dc(HT, "cot", "Cột", [300, 300, 2700], 0, true, "trang"),
    dc(HT, "dam", "Dầm trần", [2000, 250, 300], 2400, true, "trang"),
    dc(HT, "hop-kt", "Hộp kỹ thuật", [500, 400, 2700], 0, true, "trang"),
    dc(HT, "o-dien", "Ổ cắm điện", [120, 12, 80], 300, true, "trang"),
    dc(HT, "cong-tac", "Công tắc", [80, 12, 120], 1250, true, "trang"),
    dc(HT, "tu-dien", "Tủ điện / aptomat", [350, 60, 250], 1500, true, "xam-nhat"),
    dc(HT, "cap-nuoc", "Đầu cấp nước", [60, 60, 60], 550, true, "xanh-than"),
    dc(HT, "thoat-nuoc", "Đầu thoát nước", [90, 70, 90], 400, true, "xam-dam"),
    dc(HT, "ong-gas", "Đầu chờ gas / ống đồng", [60, 60, 60], 650, true, "dat-nung"),
];

pub fn decor(kind: &str) -> Option<&'static Decor> {
    DECOR.iter().find(|d| d.kind == kind)
}

/// Vật đặt âm, đặt trên, chui gầm hoặc treo: không tính là va chạm với tủ.
pub fn is_soft(kind: &str) -> bool {
    matches!(
        kind,
        "tham" | "bep-tu" | "chau" | "lo-nuong" | "lavabo" | "may-tinh" | "tv" | "den-ban" | "cay-nho" | "ghe-an" | "ghe-bar" | "ghe-xoay" | "don" | "rem" | "tranh" | "guong" | "den-tha" | "den-op" | "dieu-hoa" | "hut-mui"
    ) || is_point(kind)
}
/// Điểm chờ điện, nước đo tại hiện trường.
pub fn is_point(kind: &str) -> bool {
    matches!(kind, "o-dien" | "cong-tac" | "tu-dien" | "cap-nuoc" | "thoat-nuoc" | "ong-gas")
}

pub fn decor_prims(kind: &str, (w, d, h): (i64, i64, i64)) -> Vec<Prim> {
    use Kind::*;
    let mut p: Vec<Prim> = Vec::new();
    macro_rules! add {
        ($k:expr, [$x:expr, $y:expr, $z:expr], [$w:expr, $h:expr, $d:expr], $m:expr) => { p.push(prim($k, [$x, $y, $z], [$w, $h, $d], $m, 0)) };
        ($k:expr, [$x:expr, $y:expr, $z:expr], [$w:expr, $h:expr, $d:expr], $m:expr, $r:expr) => { p.push(prim($k, [$x, $y, $z], [$w, $h, $d], $m, $r)) };
    }
    const M: &str = "chinh";
    // Bốn chân thanh mảnh ở bốn góc.
    macro_rules! legs {
        ($top:expr, $s:expr, $in:expr, $m:expr) => {
            for (x, z) in [($in, $in), (w - $in - $s, $in), ($in, d - $in - $s), (w - $in - $s, d - $in - $s)] {
                add!(CylY, [x, 0, z], [$s, $top, $s], $m);
            }
        };
    }
    match kind {
        "sofa" | "sofa2" | "sofal" => {
            let l = kind == "sofal";
            let (arm, back, seat) = (160.min(w / 8), 230.min(d / 3), h * 55 / 100);
            let sd = if l { d * 57 / 100 } else { d }; // chiều sâu phần ghế chính
            let leg = 60;
            for (x, z) in [(60, 60), (w - 100, 60), (60, if l { d } else { sd } - 110), (w - 100, sd - 110)] {
                add!(CylY, [x, 0, z], [36, leg + 10, 36], "go");
            }
            add!(Round, [0, leg, 0], [w, seat - leg - 130, sd], M, 40);
            add!(Round, [0, leg, 0], [w, h * 80 / 100 - leg, back], M, 60);
            add!(Round, [0, leg, 0], [arm, h * 72 / 100 - leg, if l { d } else { sd }], M, 60);
            add!(Round, [w - arm, leg, 0], [arm, h * 72 / 100 - leg, sd], M, 60);
            let n = ((w - 2 * arm) / 620).clamp(1, 4);
            let cw = (w - 2 * arm) / n;
            for k in 0..n {
                let x = arm + k * cw;
                let deep = if l && k == 0 { d - back - 10 } else { sd - back + 20 };
                add!(Round, [x + 4, seat - 140, back - 10], [cw - 8, 150, deep], M, 45);
                add!(Round, [x + 8, seat, back - 40], [cw - 16, h - seat, 190], M, 75);
            }
            if l {
                add!(Round, [0, leg, sd - 40], [arm + cw, seat - leg - 130, d - sd + 40], M, 40);
            }
            add!(Round, [arm + 30, seat + 10, back + 90], [380.min(cw), (h * 46 / 100).min(h - seat), 140.min(d / 5)], "goi2", 65);
        }
        "ghe-banh" => {
            let arm = w / 7;
            legs!(150, 34, 80, "go");
            add!(Round, [0, 140, 0], [w, h * 20 / 100, d], M, 60);
            add!(Round, [0, 140, 0], [w, h - 140, d / 4], M, 90);
            for x in [0, w - arm] {
                add!(Round, [x, 140, 0], [arm, h * 50 / 100, d - 30], M, 55);
            }
            add!(Round, [arm, 140 + h * 17 / 100, d / 5], [w - 2 * arm, 130, d * 78 / 100], M, 50);
        }
        "ban-tra" => {
            add!(Round, [0, h - 35, 0], [w, 35, d], M, 12);
            add!(Round, [40, h / 3, 40], [w - 80, 20, d - 80], M, 8);
            legs!(h - 30, 30, 40, "den");
        }
        "ban-tra-tron" => {
            add!(CylY, [0, h - 32, 0], [w, 32, d], M);
            add!(Cone, [w / 4, 0, d / 4], [w / 2, h - 30, d / 2], M, 70);
        }
        "ban-an" => {
            add!(Round, [0, h - 38, 0], [w, 38, d], M, 14);
            for x in [w * 12 / 100, w - w * 12 / 100 - 60] {
                add!(Box, [x, 0, d * 14 / 100], [60, h - 38, 60], M);
                add!(Box, [x, 0, d - d * 14 / 100 - 60], [60, h - 38, 60], M);
                add!(Box, [x, h - 110, d * 14 / 100], [60, 70, d - d * 28 / 100], M);
            }
        }
        "ban-an-tron" => {
            add!(CylY, [0, h - 35, 0], [w, 35, d], M);
            add!(Cone, [w * 42 / 100, 20, d * 42 / 100], [w * 16 / 100, h - 50, d * 16 / 100], M, 70);
            add!(Cone, [w / 4, 0, d / 4], [w / 2, 40, d / 2], M, 85);
        }
        "ghe-an" => {
            legs!(h * 53 / 100, 30, 30, "go");
            add!(Round, [0, h * 50 / 100, 20], [w, 75, d - 20], M, 34);
            add!(Round, [15, h * 58 / 100, 0], [w - 30, h * 42 / 100, 60], M, 28);
        }
        "ghe-bar" => {
            let s = h * 75 / 100;
            legs!(s, 26, 25, M);
            for (x, z, a, b) in [(30, 32, w - 60, 14), (30, d - 46, w - 60, 14)] {
                add!(Box, [x, s / 3, z], [a, 14, b], M);
            }
            add!(Round, [0, s, 0], [w, 60, d], "go", 28);
            add!(Round, [20, s + 60, 0], [w - 40, h - s - 60, 40], "go", 18);
        }
        "tv" => {
            add!(Round, [0, 0, d - 32], [w, h, 28], "den", 6);
            add!(Box, [10, 12, d - 5], [w - 20, h - 22, 5], "man");
            add!(Box, [w / 3, h / 3, 0], [w / 3, h / 3, d - 30], "den");
        }
        "tham" => add!(Round, [0, 0, 0], [w, h, d], M, 5),
        "tu-lanh" | "tu-lanh-nho" => {
            add!(Box, [0, 30, 0], [w, h - 30, d - 62], "xamtoi");
            add!(Box, [20, 0, 40], [w - 40, 30, d - 130], "den");
            let big = kind == "tu-lanh";
            let split = if big { h * 44 / 100 } else { h * 66 / 100 };
            let cols = if big { 2 } else { 1 };
            let cw = w / cols;
            for (y, dh) in [(30, split - 34), (split, h - split)] {
                for c in 0..cols {
                    add!(Round, [c * cw + 2, y, d - 60], [cw - 4, dh, 50], M, 10);
                    let x = if big && c == 0 { cw - 40 } else if big { cw + 26 } else { 30 };
                    add!(Round, [x, y + dh / 4, d - 12], [14, dh / 2, 12], "inox", 5);
                }
            }
        }
        "bep-tu" => {
            add!(Round, [0, 0, 0], [w, h, d], "kinhden", 4);
            for x in [w / 4, w * 3 / 4] {
                let r = (w / 2 - 60).min(d - 120).max(60);
                add!(CylY, [x - r / 2, h, d / 2 - r / 2 - 20], [r, 1, r], "vachbep");
                add!(CylY, [x - r / 2 + 5, h + 1, d / 2 - r / 2 - 15], [r - 10, 1, r - 10], "kinhden");
            }
        }
        "chau" => {
            let rim = 8;
            add!(Round, [0, 0, 0], [w, rim, d], "inox", 4);
            let half = (w - 90) / 2;
            for x in [30, 60 + half] {
                add!(Round, [x, rim, 90], [half, 2, d - 120], "inoxtoi", 1);
            }
            add!(CylY, [w / 2 - 22, 0, 24], [44, 40, 44], "inox");
            add!(CylY, [w / 2 - 12, 0, 34], [24, h - 12, 24], "inox");
            add!(CylZ, [w / 2 - 12, h - 26, 34], [24, 24, 190], "inox");
            add!(CylY, [w / 2 - 12, h - 80, 204], [24, 66, 24], "inox");
        }
        "hut-mui" => {
            add!(Box, [w / 2 - 140, 60, 0], [280, h - 60, 260.min(d)], M);
            add!(Round, [0, 0, 0], [w, 60, d], M, 8);
            add!(Box, [40, 0, d - 14], [w - 80, 50, 15], "kinhden");
        }
        "lo-nuong" => {
            add!(Box, [0, 0, 0], [w, h, d - 20], "xamtoi");
            add!(Round, [0, 0, d - 22], [w, h, 22], "kinhden", 6);
            add!(CylX, [50, h - 110, d - 2], [w - 100, 18, 18], "inox");
            add!(Box, [w / 2 - 60, h - 60, d], [120, 30, 2], "man");
        }
        "ghe-xoay" => {
            let c = |s: i64| (w / 2 - s / 2, d / 2 - s / 2);
            add!(Round, [0, 40, d / 2 - 20], [w, 30, 40], "den", 12);
            add!(Round, [w / 2 - 20, 40, 0], [40, 30, d], "den", 12);
            for (x, z) in [(0, d / 2 - 28), (w - 56, d / 2 - 28), (w / 2 - 28, 0), (w / 2 - 28, d - 56)] {
                add!(Ball, [x, 0, z], [56, 56, 56], "den");
            }
            let (x, z) = c(60);
            add!(CylY, [x, 60, z], [60, h * 36 / 100, 60], "inox");
            add!(Round, [w * 10 / 100, h * 42 / 100, d * 12 / 100], [w * 80 / 100, 85, d * 78 / 100], M, 38);
            add!(Round, [w * 14 / 100, h * 52 / 100, d * 6 / 100], [w * 72 / 100, h * 48 / 100, 70], M, 32);
            for x in [w * 4 / 100, w * 96 / 100 - 50] {
                add!(Round, [x, h * 60 / 100, d * 25 / 100], [50, 30, d * 42 / 100], "den", 12);
                add!(Box, [x + 15, h * 46 / 100, d * 40 / 100], [20, h * 15 / 100, 40], "den");
            }
        }
        "may-tinh" => {
            add!(Round, [w / 2 - 110, 0, 10], [220, 12, d - 20], "inox", 5);
            add!(Box, [w / 2 - 20, 0, d / 2 - 30], [40, h / 2, 14], "inox");
            add!(Round, [0, h - w * 58 / 100, d / 2 - 16], [w, w * 58 / 100, 22], "den", 6);
            add!(Box, [8, h - w * 58 / 100 + 10, d / 2 + 6], [w - 16, w * 58 / 100 - 18, 2], "man");
        }
        "den-ban" => {
            add!(CylY, [w * 28 / 100, 0, d * 28 / 100], [w * 44 / 100, 18, d * 44 / 100], "go");
            add!(CylY, [w / 2 - 9, 0, d / 2 - 9], [18, h * 60 / 100, 18], "go");
            add!(Cone, [0, h * 50 / 100, 0], [w, h * 50 / 100, d], "chaoden", 65);
        }
        "guong" => {
            add!(Round, [0, 0, 0], [w, h, d - 5], M, 10);
            add!(Box, [22, 22, d - 5], [w - 44, h - 44, 5], "guong");
        }
        "don" => {
            legs!(h - 150, 28, 50, "go");
            add!(Round, [0, h - 170, 0], [w, 170, d], M, 70);
        }
        "bon-cau" => {
            add!(Round, [w * 8 / 100, h * 48 / 100, 0], [w * 84 / 100, h * 52 / 100, d * 26 / 100], "su", 35);
            add!(Round, [w * 18 / 100, 0, d * 8 / 100], [w * 64 / 100, h * 45 / 100, d * 66 / 100], "su", 70);
            add!(Round, [0, h * 40 / 100, d * 24 / 100], [w, h * 10 / 100, d * 76 / 100], "su", 37);
            add!(Round, [6, h * 50 / 100, d * 25 / 100], [w - 12, 26, d * 74 / 100], "su", 12);
        }
        "lavabo" => {
            let b = 130.min(h * 45 / 100);
            add!(Round, [0, 0, 60], [w, b, d - 60], "su", 50);
            add!(Round, [25, b, 85], [w - 50, 2, d - 110], "inoxtoi", 1);
            add!(CylY, [w / 2 - 14, 0, 10], [28, h, 28], "inox");
            add!(CylZ, [w / 2 - 12, h - 40, 24], [24, 22, 170], "inox");
        }
        "tam-dung" => {
            add!(Round, [0, 0, 0], [w, 45, d], "su", 8);
            add!(Box, [0, 45, d - 10], [w, h - 45, 10], "kinh");
            add!(Box, [w - 10, 45, 0], [10, h - 45, d - 10], "kinh");
            add!(CylY, [60, h * 45 / 100, 18], [22, h * 53 / 100, 22], "inox");
            add!(CylY, [w * 14 / 100, h * 96 / 100, 90], [230, 16, 230], "inox");
            add!(CylZ, [w * 14 / 100 + 104, h * 97 / 100, 20], [20, 20, 190], "inox");
            add!(CylY, [w - 30, h / 2, d], [18, 300, 18], "inox");
        }
        "bon-tam" => {
            add!(Round, [0, 0, 0], [w, h, d], "su", 90);
            add!(Round, [70, h - 1, 70], [w - 140, 3, d - 140], "nuoc", 1);
            add!(CylY, [w - 110, h, d / 2 - 14], [28, 170, 28], "inox");
            add!(CylX, [w - 260, h + 145, d / 2 - 12], [170, 24, 24], "inox");
        }
        "may-giat" => {
            add!(Round, [0, 10, 0], [w, h - 10, d - 30], "su", 14);
            let r = (w * 64 / 100).min(h * 60 / 100);
            add!(CylZ, [(w - r) / 2, h * 42 / 100 - r / 2, d - 34], [r, r, 24], "inox");
            add!(CylZ, [(w - r) / 2 + 40, h * 42 / 100 - r / 2 + 40, d - 12], [r - 80, r - 80, 10], "kinhden");
            add!(Box, [w * 45 / 100, h - 100, d - 31], [w * 45 / 100, 60, 4], "man");
        }
        "dieu-hoa" => {
            add!(Round, [0, 0, 0], [w, h, d], "su", 45);
            add!(Box, [60, 6, d - 60], [w - 120, 14, 58], "xamtoi");
        }
        "den-tha" => {
            add!(CylY, [w / 2 - 50, h - 25, d / 2 - 50], [100, 25, 100], M);
            add!(CylY, [w / 2 - 4, h * 38 / 100, d / 2 - 4], [8, h * 60 / 100, 8], M);
            add!(Cone, [0, 0, 0], [w, h * 40 / 100, d], M, 25);
            add!(Ball, [w / 2 - 55, 2, d / 2 - 55], [110, 110, 110], "densang");
        }
        "den-op" => {
            add!(CylY, [0, h / 2, 0], [w, h / 2, d], M);
            add!(CylY, [14, 0, 14], [w - 28, h / 2 + 2, d - 28], "densang");
        }
        "den-cay" => {
            add!(CylY, [w / 5, 0, d / 5], [w * 3 / 5, 22, d * 3 / 5], "den");
            add!(CylY, [w / 2 - 11, 0, d / 2 - 11], [22, h - 150, 22], "den");
            add!(Cone, [0, h - 330, 0], [w, 330, d], "chaoden", 72);
        }
        "cay" | "cay-nho" => {
            let pot = h * if kind == "cay" { 24 } else { 40 } / 100;
            add!(Cone, [w * 26 / 100, 0, d * 26 / 100], [w * 48 / 100, pot, d * 48 / 100], M, 125);
            add!(CylY, [w * 29 / 100, pot - 12, d * 29 / 100], [w * 42 / 100, 14, d * 42 / 100], "dat");
            for (x, z, y, s) in [(30, 32, 44, 46), (52, 28, 56, 44), (28, 54, 62, 42), (54, 54, 48, 46), (38, 40, 74, 40), (8, 40, 50, 36), (62, 42, 72, 34), (42, 8, 66, 34), (40, 66, 78, 32)] {
                let hh = h * 26 / 100;
                add!(CylY, [w / 2 - 6 + (x - 38) * w / 400, pot, d / 2 - 6 + (z - 40) * d / 400], [12.min(w / 20), (h * y / 100 - pot).max(10), 12.min(w / 20)], "than");
                add!(Ball, [w * x / 100, (h * y / 100).min(h - hh), d * z / 100], [w * s / 100, hh, d * s / 100], if (x + y) % 3 == 0 { "la2" } else { "la" });
            }
        }
        "tranh" => {
            add!(Box, [0, 0, 0], [w, h, d], M);
            add!(Box, [18, 18, d], [w - 36, h - 36, 2], "tranh");
        }
        "rem" => {
            add!(CylX, [0, h - 28, d / 2 - 14], [w, 26, 26], "inox");
            let side = w * 24 / 100;
            let n = (side / 75).max(2);
            for x0 in [20, w - side - 20] {
                for k in 0..n {
                    add!(CylY, [x0 + k * side / n, 0, if k % 2 == 0 { d / 2 - 45 } else { d / 2 - 25 }], [side / n + 26, h - 26, 74], "vairem");
                }
            }
        }
        "o-dien" => {
            add!(Round, [0, 0, 0], [w, h, d], "su", 4);
            for x in [w / 4, w * 3 / 4] {
                add!(CylZ, [x - 14, h / 2 - 14, d], [28, 28, 2], "den");
            }
        }
        "cong-tac" => {
            add!(Round, [0, 0, 0], [w, h, d], "su", 4);
            add!(Box, [w / 4, h / 4, d], [w / 2, h / 2, 4], "su");
        }
        "cap-nuoc" | "thoat-nuoc" | "ong-gas" => {
            add!(CylZ, [0, 0, 0], [w, h, d], M);
            add!(CylZ, [w / 5, h / 5, d], [w * 3 / 5, h * 3 / 5, 3], "den");
        }
        "tuong" | "cot" | "dam" | "hop-kt" => add!(Box, [0, 0, 0], [w, h, d], "tuong"),
        _ => add!(Box, [0, 0, 0], [w, h, d], M),
    }
    p
}

/// Màu hoàn thiện: mã, tên, màu nền, kiểu vân (rỗng = trơn, `go`, `goth` = gỗ vân bè, vân thẳng…), nhóm. Cùng một loại ván giá không
/// đổi theo màu nên màu nằm ở thiết kế, không nằm ở bảng giá.
pub const FINISHES: &[(&str, &str, &str, &str, &str)] = &[
    ("soi", "Vân sồi sáng", "#c8a06c", "go", "Vân gỗ"),
    ("soi-trang", "Vân sồi trắng", "#ddccb0", "go", "Vân gỗ"),
    ("tan-bi", "Vân tần bì", "#dcc7a4", "goth", "Vân gỗ"),
    ("thong", "Vân thông", "#d9b27c", "go", "Vân gỗ"),
    ("teak", "Vân teak", "#a66f3c", "goth", "Vân gỗ"),
    ("anh-dao", "Vân anh đào", "#a8643f", "go", "Vân gỗ"),
    ("tram", "Vân tràm", "#9c6b3f", "go", "Vân gỗ"),
    ("cam-xe", "Vân căm xe", "#7f3f26", "goth", "Vân gỗ"),
    ("huong", "Vân gỗ hương", "#93482f", "go", "Vân gỗ"),
    ("go-do", "Vân gõ đỏ", "#87452a", "go", "Vân gỗ"),
    ("oc-cho", "Vân óc chó", "#6a4530", "go", "Vân gỗ"),
    ("oc-cho-dam", "Vân óc chó đậm", "#4b3226", "goth", "Vân gỗ"),
    ("soi-xam", "Vân sồi xám", "#a3988a", "go", "Vân gỗ"),
    ("soi-khoi", "Vân sồi hun khói", "#5d5044", "go", "Vân gỗ"),
    ("mun", "Vân gỗ mun", "#33292a", "goth", "Vân gỗ"),
    ("trang", "Trắng", "#f3f1ec", "", "Màu trơn"),
    ("trang-am", "Trắng ấm", "#ece6da", "", "Màu trơn"),
    ("kem", "Kem", "#e9dfce", "", "Màu trơn"),
    ("be", "Be cát", "#d2c2aa", "", "Màu trơn"),
    ("xam-kem", "Xám be", "#b9afa1", "", "Màu trơn"),
    ("xam-nhat", "Xám nhạt", "#bdbcb8", "", "Màu trơn"),
    ("xam-dam", "Xám đậm", "#66686b", "", "Màu trơn"),
    ("den", "Đen", "#29292b", "", "Màu trơn"),
    ("hong-phan", "Hồng phấn", "#dfc3ba", "", "Màu trơn"),
    ("hong-dat", "Hồng đất", "#d3a797", "", "Màu trơn"),
    ("dat-nung", "Đất nung", "#b0613f", "", "Màu trơn"),
    ("do-dun", "Đỏ đun", "#6f2b2b", "", "Màu trơn"),
    ("vang-mu", "Vàng mù tạt", "#c4973f", "", "Màu trơn"),
    ("xanh-bac", "Xanh bạc hà", "#a8c0b2", "", "Màu trơn"),
    ("xanh-reu", "Xanh rêu", "#66745a", "", "Màu trơn"),
    ("xanh-la", "Xanh lá đậm", "#33493c", "", "Màu trơn"),
    ("xanh-khoi", "Xanh khói", "#8ea2ae", "", "Màu trơn"),
    ("co-vit", "Xanh cổ vịt", "#24535a", "", "Màu trơn"),
    ("xanh-than", "Xanh than", "#2e4056", "", "Màu trơn"),
    ("nau-dat", "Nâu đất", "#6d5443", "", "Màu trơn"),
    ("da-trang", "Vân đá trắng", "#eceae6", "da", "Đá, bê tông"),
    ("da-xam", "Vân đá xám", "#8f9091", "da", "Đá, bê tông"),
    ("da-marquina", "Vân đá đen", "#1f1f21", "da", "Đá, bê tông"),
    ("da-travertine", "Vân travertine", "#d6c7ae", "tra", "Đá, bê tông"),
    ("terrazzo", "Đá mài terrazzo", "#e4dfd6", "maicat", "Đá, bê tông"),
    ("be-tong", "Bê tông", "#a4a29d", "betong", "Đá, bê tông"),
    ("be-tong-dam", "Bê tông đậm", "#6c6b69", "betong", "Đá, bê tông"),
    ("vai-lanh", "Vân vải lanh", "#cdbfa9", "vai", "Vải, kim loại"),
    ("vai-xam", "Vân vải xám", "#8b8d8f", "vai", "Vải, kim loại"),
    ("nhom-xuoc", "Kim loại xước", "#b4b5b6", "kl", "Vải, kim loại"),
    ("dong-xuoc", "Đồng xước", "#a97c4f", "kl", "Vải, kim loại"),
    ("den-xuoc", "Kim loại đen", "#3b3b3d", "kl", "Vải, kim loại"),
];

/// Sàn: mã, tên, màu, kiểu hoa văn (g = gỗ, o = gạch ô vuông).
pub const FLOORS: &[(&str, &str, &str, &str)] = &[
    ("go-soi", "Gỗ sồi", "#c39c6b", "g"),
    ("go-oc-cho", "Gỗ óc chó", "#74503a", "g"),
    ("go-xam", "Gỗ xám", "#a69c8e", "g"),
    ("gach-kem", "Gạch kem 800", "#e4dccf", "o"),
    ("gach-xam", "Gạch xám 800", "#b4b2ad", "o"),
    ("gach-trang", "Gạch trắng 600", "#efeeea", "o"),
    ("tho", "Sàn thô", "#c3beb5", ""),
];

pub fn finish_name(code: &str) -> Option<&'static str> {
    FINISHES.iter().find(|f| f.0 == code).map(|f| f.1)
}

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
                Role::Insert => (
                    Kind::Box,
                    match p.board.as_str() {
                        "may" => "may",
                        "guong" => "guong",
                        "kinh-soc" => "kinhsoc",
                        "mdf-cnc" => "cnc",
                        "pvc-da" | "boc-ni" => "thung",
                        "lam-song" => "canh",
                        _ => "kinh",
                    },
                    0,
                ),
                Role::Cushion => (Kind::Round, "thung", 12),
                Role::TrimGold => (Kind::Box, "vang", 0),
                Role::TrimDark => (Kind::Box, "denmo", 0),
                Role::TrimFront => (Kind::Box, "canh", 0),
                Role::CncDecor => (Kind::Box, "cnc", 0),
                Role::Halo => (Kind::CylZ, "trucchi", 0),
                Role::MetalLight => (Kind::Box, "inox", 0),
                Role::MetalDark => (Kind::Box, "inoxtoi", 0),
                Role::GlassDark => (Kind::Box, "kinhden", 0),
                Role::Ceramic => (Kind::Round, "su", 4),
                _ if area => (
                    Kind::Box,
                    match p.board.as_str() {
                        "pvc-da" | "boc-ni" => "thung",
                        "lam-song" => "canh",
                        "kinh-soc" => "kinhsoc",
                        "mdf-cnc" => "cnc",
                        "guong" => "guong",
                        "may" => "may",
                        _ => "kinh",
                    },
                    0,
                ),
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
                Motion::LiftFold(top_y, mid_y) => Some([6, top_y, mid_y]),
                Motion::PullDown(dz, dy) => Some([7, dz, dy]),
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
    /// Cách đặt thích ứng: `san` (đặt sàn), `tuong` (gắn tường), `mat` (đặt mặt bàn/tủ),
    /// `khoang` (chui khoang trống tủ/chồng tầng), `lo` (lắp ô thiết bị tủ cột),
    /// `tren-bep` (treo trên bếp / âm tủ trên), `guong-lavabo` (gắn tường căn giữa tủ lavabo), `tran` (ốp/treo trần).
    pub mount: &'static str,
}

const fn dc(group: &'static str, kind: &'static str, name: &'static str, size: [i64; 3], z: i64, wall: bool, color: &'static str, mount: &'static str) -> Decor {
    Decor { kind, group, name, size, z, wall, color, mount }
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
    // Phòng khách
    dc(KH, "sofa", "Sofa 3 chỗ", [2200, 900, 780], 0, true, "ac-mel-ms-220-1-mm", "san"),
    dc(KH, "sofa2", "Sofa 2 chỗ", [1600, 880, 780], 0, true, "ac-mel-ms-258-sh", "san"),
    dc(KH, "sofal", "Sofa góc L", [2700, 1650, 780], 0, true, "ac-mel-ms-258-sh", "san"),
    dc(KH, "ghe-banh", "Ghế bành", [850, 850, 800], 0, false, "ac-mel-ms-216-zn", "san"),
    dc(KH, "ban-tra", "Bàn trà", [1200, 600, 400], 0, false, "ac-440rl", "san"),
    dc(KH, "ban-tra-tron", "Bàn trà tròn", [800, 800, 420], 0, false, "ac-388ev", "san"),
    dc(KH, "tv", "Tivi 65 inch", [1450, 70, 830], 850, true, "ac-mel-ms-230-sc05", "tuong"),
    dc(KH, "tham", "Thảm trải sàn", [2400, 1600, 12], 0, false, "ac-mel-ms-245-ap", "san"),
    // Bếp & ăn
    dc(BE, "ban-an", "Bàn ăn chữ nhật", [1600, 850, 750], 0, false, "ac-388ev", "san"),
    dc(BE, "ban-an-tron", "Bàn ăn tròn", [1200, 1200, 750], 0, false, "ac-388ev", "san"),
    dc(BE, "ghe-an", "Ghế ăn", [450, 520, 820], 0, false, "ac-mel-ms-216-zn", "san"),
    dc(BE, "ghe-bar", "Ghế bar", [400, 420, 950], 0, false, "ac-mel-ms-230-sc05", "san"),
    dc(BE, "tu-lanh", "Tủ lạnh 2 cánh lớn", [910, 700, 1780], 0, true, "ac-mel-ms-lq240", "khoang"),
    dc(BE, "tu-lanh-nho", "Tủ lạnh ngăn đá trên", [600, 660, 1700], 0, true, "ac-mel-ms-258-sh", "khoang"),
    dc(BE, "may-rua-bat", "Máy rửa bát độc lập", [600, 580, 810], 0, true, "ac-mel-ms-258-sh", "khoang"),
    dc(BE, "may-rua-bat-am", "Máy rửa bát bán âm", [598, 570, 810], 0, true, "ac-101sh", "khoang"),
    dc(BE, "bep-tu", "Bếp từ âm", [750, 440, 8], 850, true, "ac-mel-ms-230-sc05", "mat"),
    dc(BE, "chau", "Chậu rửa 2 hố + vòi", [800, 460, 330], 850, true, "ac-101sh", "mat"),
    dc(BE, "chau-don", "Chậu rửa 1 hố lớn + vòi rút", [680, 460, 360], 850, true, "ac-mel-ms-lq240", "mat"),
    dc(BE, "hut-mui", "Hút mùi áp tường chữ T", [750, 480, 650], 1550, true, "ac-mel-ms-230-sc05", "tren-bep"),
    dc(BE, "hut-mui-am", "Hút mùi âm tủ kéo rút", [700, 320, 260], 1450, true, "ac-mel-ms-258-sh", "tren-bep"),
    dc(BE, "hut-mui-kinh-vat", "Hút mùi kính vát nghiêng", [700, 400, 820], 1450, true, "ac-mel-ms-230-sc05", "tren-bep"),
    dc(BE, "hut-mui-kinh-cong", "Hút mùi kính cong áp tường", [700, 480, 620], 1450, true, "ac-mel-ms-258-sh", "tren-bep"),
    dc(BE, "lo-nuong", "Lò nướng âm tủ", [595, 550, 595], 850, true, "ac-mel-ms-230-sc05", "lo"),
    dc(BE, "lo-vi-song", "Lò vi sóng âm tủ", [595, 420, 385], 1450, true, "ac-mel-ms-230-sc05", "lo"),
    dc(BE, "tu-ruou-lanh", "Tủ bảo quản rượu vang", [600, 580, 810], 0, true, "ac-mel-ms-230-sc05", "khoang"),
    dc(BE, "may-loc-nuoc", "Máy lọc nước đứng", [320, 400, 1050], 0, true, "ac-mel-ms-230-sc05", "san"),
    // Ngủ & làm việc
    dc(NG, "ghe-xoay", "Ghế làm việc", [620, 620, 1050], 0, false, "ac-mel-ms-230-sc05", "san"),
    dc(NG, "may-tinh", "Màn hình máy tính", [610, 200, 470], 750, true, "ac-mel-ms-230-sc05", "mat"),
    dc(NG, "den-ban", "Đèn bàn", [260, 260, 450], 450, false, "ac-mel-ms-245-ap", "mat"),
    dc(NG, "guong", "Gương đứng", [600, 40, 1600], 200, true, "ac-388ev", "tuong"),
    dc(NG, "don", "Đôn / ghế trang điểm", [420, 420, 440], 0, false, "ac-mel-ms-222-zn", "san"),
    // Vệ sinh & giặt
    dc(WC, "sen-cay", "Cây tắm đứng (sen cây)", [320, 420, 1280], 880, true, "ac-mel-ms-230-sc05", "tuong"),
    dc(WC, "sen-am", "Sen tắm âm tường", [280, 400, 1250], 920, true, "ac-mel-ms-230-sc05", "tuong"),
    dc(WC, "tam-dung", "Cabin kính tắm góc", [900, 900, 2000], 0, true, "ac-101sh", "san"),
    dc(WC, "vach-tam-thang", "Vách kính tắm ngăn thẳng", [1100, 40, 2000], 0, true, "ac-mel-ms-230-sc05", "tuong"),
    dc(WC, "lavabo", "Lavabo đặt bàn vuông", [500, 400, 340], 840, true, "ac-101sh", "mat"),
    dc(WC, "lavabo-tron", "Lavabo đặt bàn bầu dục", [520, 390, 320], 840, true, "ac-101sh", "mat"),
    dc(WC, "lavabo-am", "Lavabo âm bàn đá", [560, 420, 220], 840, true, "ac-101sh", "mat"),
    dc(WC, "lavabo-doi", "Lavabo đôi 2 chậu", [1200, 440, 290], 840, true, "ac-101sh", "mat"),
    dc(WC, "lavabo-treo", "Lavabo treo tường chân lửng", [500, 430, 560], 360, true, "ac-101sh", "tuong"),
    dc(WC, "guong-led", "Gương LED chữ nhật", [800, 38, 700], 1280, true, "ac-mel-ms-230-sc05", "guong-lavabo"),
    dc(WC, "guong-tron", "Gương tròn LED viền mảnh", [700, 38, 700], 1280, true, "ac-mel-ms-lq285", "guong-lavabo"),
    dc(WC, "bon-cau", "Bồn cầu đặt sàn", [380, 700, 760], 0, true, "ac-101sh", "san"),
    dc(WC, "bon-cau-treo", "Bồn cầu treo tường", [370, 540, 920], 140, true, "ac-101sh", "tuong"),
    dc(WC, "bon-tam", "Bồn tắm chữ nhật", [1600, 750, 560], 0, true, "ac-101sh", "san"),
    dc(WC, "bon-tam-oval", "Bồn tắm độc lập bầu dục", [1650, 780, 920], 0, false, "ac-101sh", "san"),
    dc(WC, "gia-khan", "Giá treo khăn tắm", [600, 160, 190], 1250, true, "ac-mel-ms-230-sc05", "tuong"),
    dc(WC, "binh-nong-lanh", "Bình nóng lạnh ngang", [660, 290, 290], 2150, true, "ac-101sh", "tuong"),
    dc(WC, "may-giat", "Máy giặt cửa ngang", [600, 600, 850], 0, true, "ac-101sh", "khoang"),
    dc(WC, "may-say", "Máy sấy quần áo", [600, 600, 850], 0, true, "ac-mel-ms-lq240", "khoang"),
    // Đèn & trang trí
    dc(TB, "dieu-hoa", "Điều hoà treo tường", [900, 220, 300], 2250, true, "ac-101sh", "tuong"),
    dc(TB, "den-tha", "Đèn thả", [450, 450, 700], 1900, false, "ac-mel-ms-230-sc05", "tran"),
    dc(TB, "den-op", "Đèn ốp trần", [500, 500, 80], 2620, false, "ac-101sh", "tran"),
    dc(TB, "quat-tran", "Quạt trần 5 cánh đèn LED", [1300, 1300, 340], 2360, false, "ac-440rl", "tran"),
    dc(TB, "den-tuong", "Đèn tường trang trí", [140, 120, 360], 1650, true, "ac-mel-ms-lq285", "tuong"),
    dc(TB, "den-cay", "Đèn cây", [420, 420, 1600], 0, false, "ac-mel-ms-245-ap", "san"),
    dc(TB, "cay", "Chậu cây", [700, 700, 1500], 0, false, "ac-101sh", "san"),
    dc(TB, "cay-nho", "Bình cây nhỏ", [260, 260, 420], 750, false, "ac-mel-ms-lq243", "mat"),
    dc(TB, "tranh", "Tranh treo", [900, 30, 600], 1400, true, "ac-mel-ms-230-sc05", "tuong"),
    dc(TB, "rem", "Rèm cửa", [2000, 140, 2600], 50, true, "ac-mel-ms-245-ap", "tuong"),
    // Hiện trạng
    dc(HT, "tuong", "Vách ngăn / tường lửng", [2000, 100, 2700], 0, false, "ac-101sh", "san"),
    dc(HT, "cot", "Cột", [300, 300, 2700], 0, true, "ac-101sh", "san"),
    dc(HT, "dam", "Dầm trần", [2000, 250, 300], 2400, true, "ac-101sh", "tran"),
    dc(HT, "hop-kt", "Hộp kỹ thuật", [500, 400, 2700], 0, true, "ac-101sh", "san"),
    dc(HT, "o-dien", "Ổ cắm điện", [120, 12, 80], 300, true, "ac-101sh", "tuong"),
    dc(HT, "cong-tac", "Công tắc", [80, 12, 120], 1250, true, "ac-101sh", "tuong"),
    dc(HT, "tu-dien", "Tủ điện / aptomat", [350, 60, 250], 1500, true, "ac-mel-ms-258-sh", "tuong"),
    dc(HT, "cap-nuoc", "Đầu cấp nước", [60, 60, 60], 550, true, "bt-mel-sc-028m", "tuong"),
    dc(HT, "thoat-nuoc", "Đầu thoát nước", [90, 70, 90], 400, true, "ac-mel-ms-lq240", "tuong"),
    dc(HT, "ong-gas", "Đầu chờ gas / ống đồng", [60, 60, 60], 650, true, "ac-mel-ms-lq243", "tuong"),
];

pub fn decor(kind: &str) -> Option<&'static Decor> {
    DECOR.iter().find(|d| d.kind == kind)
}

/// Vật đặt âm, đặt trên, chui gầm hoặc treo: không tính là va chạm với tủ.
pub fn is_soft(kind: &str) -> bool {
    matches!(
        kind,
        "tham" | "bep-tu" | "chau" | "chau-don" | "lo-nuong" | "lo-vi-song"
            | "lavabo" | "lavabo-tron" | "lavabo-am" | "lavabo-doi" | "lavabo-treo"
            | "sen-cay" | "sen-am" | "vach-tam-thang" | "guong-led" | "guong-tron"
            | "gia-khan" | "binh-nong-lanh"
            | "may-tinh" | "tv" | "den-ban" | "cay-nho" | "ghe-an" | "ghe-bar" | "ghe-xoay" | "don"
            | "rem" | "tranh" | "guong" | "den-tha" | "den-op" | "quat-tran" | "den-tuong"
            | "dieu-hoa" | "hut-mui" | "hut-mui-am" | "hut-mui-kinh-vat" | "hut-mui-kinh-cong"
    ) || is_point(kind)
}
/// Điểm chờ điện, nước đo tại hiện trường.
pub fn is_point(kind: &str) -> bool {
    matches!(kind, "o-dien" | "cong-tac" | "tu-dien" | "cap-nuoc" | "thoat-nuoc" | "ong-gas")
}
/// Thiết bị đặt vừa vào khoang trống tủ hoặc ô thiết bị (tủ lạnh, máy rửa bát, máy giặt/sấy, tủ rượu lạnh, lò).
pub fn is_bay_appliance(kind: &str) -> bool {
    matches!(
        kind,
        "tu-lanh" | "tu-lanh-nho" | "may-rua-bat" | "may-rua-bat-am"
            | "may-giat" | "may-say" | "tu-ruou-lanh" | "lo-nuong" | "lo-vi-song"
    )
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
        "may-rua-bat" => {
            let toe = (h * 11 / 100).clamp(60, 105);
            let panel_h = (h * 15 / 100).clamp(85, 130);
            let lid = 14.min(h / 20).max(6);
            // Chân lùi sâu phía dưới + thân inox/xám
            add!(Box, [10, 0, 20], [w - 20, toe, (d - 70).max(40)], "den");
            add!(Box, [0, toe, 0], [w, (h - toe - lid).max(20), (d - 28).max(40)], "xamtoi");
            // Nắp trên bo nhẹ
            add!(Round, [0, h - lid, 0], [w, lid, d - 4], M, 4);
            // Cánh cửa trước + khe rãnh tay nắm âm
            let door_h = (h - toe - panel_h - lid - 6).max(40);
            add!(Round, [3, toe + 2, d - 30], [w - 6, door_h, 28], M, 6);
            // Bảng điều khiển kính đen phía trên cùng màn hình LED & nút bấm
            let py = toe + door_h + 6;
            add!(Round, [3, py, d - 30], [w - 6, panel_h, 28], "kinhden", 4);
            // Tay nắm âm ngang giữa bảng điều khiển
            let hw = (w * 34 / 100).clamp(110, 240);
            add!(Round, [(w - hw) / 2, py + 12, d - 6], [hw, 26, 8], "inox", 4);
            // Màn hình LED số và 4 phím cảm ứng
            add!(Box, [w / 2 - 48, py + panel_h - 42, d - 2], [96, 26, 3], "man");
            for k in 0..4 {
                add!(CylZ, [34 + k * 28, py + panel_h - 36, d - 2], [14, 14, 3], "inox");
            }
            add!(CylZ, [w - 52, py + panel_h - 38, d - 2], [18, 18, 3], "inox");
        }
        "may-rua-bat-am" => {
            let toe = (h * 12 / 100).clamp(70, 110);
            let ctrl = (h * 14 / 100).clamp(80, 120);
            add!(Box, [12, 0, 20], [w - 24, toe, (d - 70).max(40)], "den");
            add!(Box, [0, toe, 0], [w, (h - toe).max(40), (d - 24).max(40)], "xamtoi");
            // Mặt cánh ốp đồng màu tủ (chinh) + dải điều khiển inox xám trên cùng
            let door_h = (h - toe - ctrl - 4).max(40);
            add!(Round, [2, toe, d - 22], [w - 4, door_h, 22], M, 3);
            let py = toe + door_h + 4;
            add!(Round, [2, py, d - 22], [w - 4, ctrl, 22], "inoxxam", 3);
            add!(Box, [w / 2 - 54, py + ctrl / 2 - 14, d - 1], [108, 28, 3], "man");
            add!(Round, [w / 2 - 80, py + 8, d - 4], [160, 14, 6], "inox", 3);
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
        "chau-don" => {
            // Chậu rửa 1 hố lớn phong cách workstation + vòi dây rút cổ cao
            let rim = 10;
            add!(Round, [0, 0, 0], [w, rim, d], "inoxxam", 6);
            add!(Round, [28, rim, 82], [(w - 56).max(40), 3, (d - 110).max(40)], "denmo", 8);
            // Lỗ thoát rác inox giữa đáy chậu + thớt/giá gác bên phải
            add!(CylY, [w / 2 - 38, rim + 3, d / 2 + 12], [76, 2, 76], "inox");
            add!(Round, [w - (w * 28 / 100).max(90) - 22, rim + 2, 86], [(w * 28 / 100).max(90), 10, (d - 118).max(30)], "go", 4);
            // Chân vòi & cổ ngỗng dây rút màu đen mờ
            let fx = w / 2 - 14;
            add!(CylY, [fx - 10, rim, 18], [48, 34, 48], "denmo");
            add!(CylY, [fx, rim, 28], [28, (h - rim - 20).max(80), 28], "denmo");
            add!(CylZ, [fx + 2, h - 34, 30], [24, 24, (d / 2).clamp(130, 210)], "denmo");
            add!(CylY, [fx + 2, h - 98, 20 + (d / 2).clamp(130, 210)], [24, 72, 24], "denmo");
            add!(CylY, [fx - 2, h - 106, 16 + (d / 2).clamp(130, 210)], [32, 16, 32], "inox");
            // Tay gạt nóng lạnh ngang
            add!(CylX, [fx + 26, rim + 56, 36], [54, 14, 14], "denmo");
        }
        "hut-mui" => {
            add!(Box, [w / 2 - 140, 60, 0], [280, h - 60, 260.min(d)], M);
            add!(Round, [0, 0, 0], [w, 60, d], M, 8);
            add!(Box, [40, 0, d - 14], [w - 80, 50, 15], "kinhden");
        }
        "hut-mui-am" => {
            // Hộp động cơ ẩn gọn trong khoang tủ trên + máng rút inox phía dưới + 2 đèn LED
            let visor = 48.min(h / 3).max(28);
            add!(Box, [30, visor, 0], [(w - 60).max(80), (h - visor).max(40), (d * 78 / 100).max(120)], "xamtoi");
            add!(Round, [0, 0, 0], [w, visor, d], "inox", 4);
            add!(Box, [28, 0, 24], [(w - 56).max(40), 4, (d - 58).max(40)], "inoxtoi");
            add!(Box, [w * 20 / 100, 0, 24], [w * 18 / 100, 5, 34], "densang");
            add!(Box, [w * 62 / 100, 0, 24], [w * 18 / 100, 5, 34], "densang");
            add!(Box, [18, visor / 2 - 9, d - 2], [w - 36, 18, 3], "kinhden");
        }
        "hut-mui-kinh-vat" => {
            // Hút mùi kính vát nghiêng: ống khói đứng áp tường + hộp động cơ sau + mặt kính đen nghiêng 26° + nẹp inox + LED
            let chim_w = (w * 38 / 100).clamp(180, 280);
            let body_h = (h * 52 / 100).clamp(240, 420);
            add!(Box, [(w - chim_w) / 2, body_h * 60 / 100, 0], [chim_w, (h - body_h * 60 / 100).max(80), (d * 56 / 100).max(120)], M);
            add!(Box, [18, 28, 0], [(w - 36).max(80), (body_h * 75 / 100).max(100), (d * 48 / 100).max(100)], "denmo");
            let cy = 22 + body_h / 2;
            let cz = (d * 62 / 100).max(110);
            p.push(Prim { t: Some([0, cy, cz, 2600]), ..prim(Kind::Box, [0, 22, (cz - 22).max(10)], [w, body_h, 44], "kinhden", 0) });
            p.push(Prim { t: Some([0, cy, cz, 2600]), ..prim(Kind::Box, [10, 22 + body_h * 58 / 100, (cz + 20).max(30)], [(w - 20).max(40), 12, 4], "inox", 0) });
            p.push(Prim { t: Some([0, cy, cz, 2600]), ..prim(Kind::Box, [w / 2 - 60, 22 + body_h * 72 / 100, (cz + 20).max(30)], [120, 8, 4], "densang", 0) });
            add!(Box, [w * 20 / 100, 12, (d * 34 / 100).max(40)], [w * 16 / 100, 6, 36], "densang");
            add!(Box, [w * 64 / 100, 12, (d * 34 / 100).max(40)], [w * 16 / 100, 6, 36], "densang");
        }
        "hut-mui-kinh-cong" => {
            // Hút mùi kính cong áp tường: ống khói inox + thân hộp động cơ + vòm kính cong cường lực + lưới lọc + LED
            let chim_w = (w * 38 / 100).clamp(180, 280);
            let box_w = (w * 64 / 100).max(260);
            add!(Box, [(w - chim_w) / 2, 130, 0], [chim_w, (h - 130).max(80), (d * 54 / 100).max(120)], "inox");
            add!(Round, [(w - box_w) / 2, 24, 10], [box_w, 115, (d * 78 / 100).max(160)], "inox", 6);
            add!(Round, [0, 48, 0], [w, 20, d], "kinh", 10);
            add!(Round, [16, 62, 12], [(w - 32).max(60), 14, (d - 28).max(60)], "kinh", 8);
            add!(Box, [(w - box_w) / 2 + 24, 20, 32], [(box_w - 48).max(60), 6, (d * 62 / 100).max(100)], "inoxtoi");
            add!(Box, [(w - box_w) / 2 + 30, 54, (d * 78 / 100).max(160) + 6], [(box_w - 60).max(60), 34, 6], "kinhden");
            add!(Box, [w * 22 / 100, 22, 24], [w * 14 / 100, 5, 32], "densang");
            add!(Box, [w * 64 / 100, 22, 24], [w * 14 / 100, 5, 32], "densang");
        }
        "lo-nuong" => {
            add!(Box, [0, 0, 0], [w, h, d - 20], "xamtoi");
            add!(Round, [0, 0, d - 22], [w, h, 22], "kinhden", 6);
            add!(CylX, [50, h - 110, d - 2], [w - 100, 18, 18], "inox");
            add!(Box, [w / 2 - 60, h - 60, d], [120, 30, 2], "man");
            add!(CylZ, [w / 5 - 16, h - 62, d - 2], [32, 32, 16], "inox");
            add!(CylZ, [w * 4 / 5 - 16, h - 62, d - 2], [32, 32, 16], "inox");
        }
        "lo-vi-song" => {
            add!(Box, [0, 0, 0], [w, h, (d - 22).max(40)], "xamtoi");
            add!(Round, [0, 0, d - 24], [w, h, 24], "kinhden", 5);
            // Ô cửa kính bên trái + cột điều khiển điện tử bên phải
            let col = (w * 24 / 100).clamp(95, 160);
            add!(Round, [26, 28, d - 2], [(w - col - 46).max(80), (h - 56).max(60), 4], "inoxxam", 4);
            add!(Box, [w - col + 14, h - 95, d - 1], [col - 30, 42, 3], "man");
            add!(CylZ, [w - col / 2 - 18, h / 2 - 22, d - 2], [36, 36, 16], "inox");
            add!(Round, [w - col + 20, 34, d - 2], [col - 42, 30, 6], "inox", 4);
        }
        "tu-ruou-lanh" => {
            // Tủ rượu lạnh âm tủ bếp: khung đen, kính nhìn thấy kệ gỗ & chai rượu, đèn LED ấm
            let grille = 80.min(h / 7);
            add!(Box, [0, grille, 0], [w, (h - grille).max(80), (d - 34).max(60)], "den");
            add!(Box, [12, 0, 24], [w - 24, grille, (d - 54).max(40)], "xamtoi");
            // Khung viền cửa kính 4 cạnh
            let ft = 34;
            let dh = (h - grille - 4).max(60);
            add!(Box, [0, grille + 2, d - 34], [ft, dh, 32], "denmo");
            add!(Box, [w - ft, grille + 2, d - 34], [ft, dh, 32], "denmo");
            add!(Box, [ft, grille + 2, d - 34], [(w - 2 * ft).max(20), ft, 32], "denmo");
            add!(Box, [ft, h - ft - 2, d - 34], [(w - 2 * ft).max(20), ft, 32], "denmo");
            add!(Box, [ft, grille + ft, d - 20], [(w - 2 * ft).max(20), (dh - 2 * ft).max(20), 8], "kinh");
            // Tay nắm đứng inox bên trái
            add!(CylY, [14, grille + 90, d - 4], [14, (dh - 180).max(120), 14], "inox");
            // Dải LED hắt ấm bên trong + 4 tầng kệ gỗ sồi & chai rượu
            add!(Box, [ft + 10, h - ft - 22, d - 68], [(w - 2 * ft - 20).max(20), 10, 12], "ledam");
            let shelves = 4;
            let usable = (dh - 2 * ft - 30).max(120);
            let step = usable / shelves;
            for k in 0..shelves {
                let sy = grille + ft + 18 + k * step;
                add!(Box, [ft + 4, sy, 40], [(w - 2 * ft - 8).max(20), 14, (d - 92).max(40)], "go");
                let cols = ((w - 2 * ft - 30) / 105).clamp(2, 6);
                let cw = (w - 2 * ft - 24) / cols;
                for b in 0..cols {
                    let bx = ft + 16 + b * cw + (cw - 64).max(0) / 2;
                    add!(CylZ, [bx, sy + 14, 70], [62.min(cw - 8), 62.min(step - 24).max(28), (d - 140).max(80)], "chai");
                }
            }
        }
        "may-loc-nuoc" => {
            add!(Round, [0, 0, 0], [w, h, (d - 16).max(40)], M, 10);
            add!(Round, [10, 10, d - 18], [(w - 20).max(40), (h - 20).max(80), 18], "kinhden", 6);
            // Hốc lấy nước + vòi inox + khay hứng nước + bảng cảm ứng trên cùng
            let ay = h * 58 / 100;
            let ah = (h * 22 / 100).clamp(140, 240);
            add!(Box, [32, ay, d - 64], [(w - 64).max(60), ah, 56], "xamtoi");
            add!(CylY, [w / 2 - 12, ay + ah - 54, d - 34], [24, 54, 24], "inox");
            add!(Box, [28, ay, d - 20], [(w - 56).max(60), 16, 22], "inoxtoi");
            add!(Box, [w / 2 - 56, h - 88, d - 1], [112, 34, 3], "man");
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
        "guong-led" => {
            // Hộp đèn LED hắt tường phía sau + viền khung mảnh + mặt gương sáng + nút cảm ứng LED
            let halo_t = (d * 48 / 100).clamp(10, 20);
            let pad = 16.min(w / 12).min(h / 12);
            add!(Round, [pad, pad, 0], [(w - 2 * pad).max(40), (h - 2 * pad).max(40), halo_t], "ledam", 14);
            add!(Round, [0, 0, halo_t], [w, h, (d - halo_t - 4).max(8)], M, 18);
            add!(Round, [10, 10, d - 6], [(w - 20).max(30), (h - 20).max(30), 6], "guong", 12);
            // Viền đèn hắt mờ quanh mặt gương + nút cảm ứng
            add!(Round, [26, 26, d - 2], [(w - 52).max(20), 6, 3], "densang", 2);
            add!(Round, [26, h - 32, d - 2], [(w - 52).max(20), 6, 3], "densang", 2);
            add!(CylZ, [w / 2 - 14, 72.min(h / 5), d - 1], [28, 28, 2], "densang");
        }
        "guong-tron" => {
            // Gương tròn LED viền mảnh sang trọng
            let s = w.min(h);
            let ox = (w - s) / 2;
            let oy = (h - s) / 2;
            let halo_t = (d * 45 / 100).clamp(10, 20);
            add!(CylZ, [ox + 12, oy + 12, 0], [(s - 24).max(40), (s - 24).max(40), halo_t], "ledam");
            add!(CylZ, [ox, oy, halo_t], [s, s, (d - halo_t - 4).max(8)], M);
            add!(CylZ, [ox + 12, oy + 12, d - 6], [(s - 24).max(30), (s - 24).max(30), 6], "guong");
            add!(CylZ, [ox + s / 2 - 13, oy + s / 6, d - 1], [26, 26, 2], "densang");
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
        "bon-cau-treo" => {
            // Bồn cầu treo tường két âm + mặt nạ nút nhấn xả kép gắn tường phía trên
            let bowl_h = (h * 34 / 100).min(340).max(60);
            add!(Round, [w * 12 / 100, 0, 0], [w * 76 / 100, (bowl_h - 40).max(30), d * 76 / 100], "su", 75);
            add!(Round, [0, (bowl_h - 90).max(0), 0], [w, 95.min(bowl_h), d], "su", 45);
            add!(Round, [8, bowl_h + 2, 16.min(d / 6)], [(w - 16).max(20), 24.min(h / 12).max(8), (d - 22.min(d / 5)).max(20)], "su", 12);
            // Mặt nạ xả kép âm tường (inox/đen mờ) đặt cao trên tường
            let pw = (w * 62 / 100).min(250).max(60);
            let ph = 148.min(h / 5).max(30);
            let py = (h - ph - 10).max(bowl_h + 20).min(h - ph);
            add!(Round, [(w - pw) / 2, py, 0], [pw, ph, 12], "inox", 6);
            add!(Round, [(w - pw) / 2 + pw * 12 / 100, py + ph * 22 / 100, 10], [pw * 42 / 100, ph * 56 / 100, 5], "inoxxam", 6);
            add!(Round, [w / 2 + pw * 6 / 100, py + ph * 22 / 100, 10], [pw * 28 / 100, ph * 56 / 100, 5], "inoxxam", 6);
        }
        "lavabo" => {
            let b = 130.min(h * 45 / 100);
            add!(Round, [0, 0, 60], [w, b, d - 60], "su", 50);
            add!(Round, [25, b, 85], [w - 50, 2, d - 110], "suto", 12);
            add!(CylY, [w / 2 - 20, b + 1, 60 + (d - 60) / 2 - 20], [40, 3, 40], "inox");
            add!(CylY, [w / 2 - 14, 0, 10], [28, h, 28], "inox");
            add!(CylZ, [w / 2 - 12, h - 40, 24], [24, 22, 170], "inox");
        }
        "lavabo-tron" => {
            // Chậu lavabo đặt bàn bầu dục vát côn tinh tế + vòi cổ cao đen mờ
            let b = 142.min(h * 48 / 100).max(20);
            let off = 58.min(d / 4);
            let bd = (d - off).max(40);
            // Thân chậu sứ vát nhẹ loe lên trên (Cone r=124)
            add!(Cone, [0, 0, off], [w, b, bd], "su", 124);
            // Lòng chậu sứ xám nhẹ + nút xả pop-up đen mờ
            let rim = 24.min(w / 8).min(bd / 8);
            add!(CylY, [rim, b - 1, off + rim], [(w - 2 * rim).max(20), 3, (bd - 2 * rim).max(20)], "suto");
            let dr = 44.min(w / 5).min(bd / 4).max(16);
            add!(CylY, [w / 2 - dr / 2, b + 2, off + bd / 2 - dr / 2], [dr, 3, dr], "denmo");
            // Vòi cổ cao đen mờ đặt bàn phía sau chậu
            let spout = (d * 42 / 100).min(175).max(30);
            add!(CylY, [w / 2 - 22, 0, 10], [44, 22, 44], "denmo");
            add!(CylY, [w / 2 - 13, 0, 19], [26, (h - 18).max(40), 26], "denmo");
            add!(CylZ, [w / 2 - 11, (h - 36).max(20), 22], [22, 20, spout], "denmo");
            add!(CylY, [w / 2 - 11, (h - 66).max(10), 12 + spout], [22, 42.min(h / 3).max(14), 22], "denmo");
            add!(CylX, [w / 2 + 10, (h - 22).max(16), 26], [42.min(w / 5).max(16), 10, 12], "denmo");
        }
        "lavabo-am" => {
            // Chậu lavabo âm bàn đá (vành mỏng nổi sát mặt đá + lòng chậu sâu + vòi đồng vàng thanh lịch)
            let rim = 12;
            let pad = 20.min(w / 10);
            let off = 75.min(d / 4);
            let bw = (w - 2 * pad).max(40);
            let bd = (d - off - pad).max(40);
            add!(Round, [pad, 0, off], [bw, rim, bd], "su", 58);
            add!(Round, [pad + 20.min(bw / 6), rim, off + 20.min(bd / 6)], [(bw - 40.min(bw / 3)).max(20), 3, (bd - 40.min(bd / 3)).max(20)], "suto", 44);
            let dr = 44.min(bw / 5).min(bd / 4).max(16);
            add!(CylY, [w / 2 - dr / 2, rim + 2, off + bd / 2 - dr / 2], [dr, 3, dr], "vang");
            // Vòi lavabo thân thấp mạ đồng vàng sang trọng
            let spout = (d * 34 / 100).min(155).max(30);
            add!(CylY, [w / 2 - 22, 0, 16], [44, 24, 44], "vang");
            add!(CylY, [w / 2 - 14, 0, 24], [28, (h - 24).max(40), 28], "vang");
            add!(CylZ, [w / 2 - 12, (h - 42).max(20), 28], [24, 18, spout], "vang");
            add!(Round, [w / 2 - 14, (h - 16).max(14), 14], [28, 12, 62.min(d / 3).max(20)], "vang", 4);
        }
        "lavabo-doi" => {
            // Bộ lavabo đôi 2 chậu cho tủ vanity master 1200–1600mm
            let b = 125.min(h * 46 / 100).max(20);
            let gap = (w * 12 / 100).min(220).max(20);
            let bw = ((w - gap) / 2).max(40);
            let off = 64.min(d / 4);
            let bd = (d - off).max(40);
            let spout = (d * 36 / 100).min(165).max(30);
            for bx in [0, w - bw] {
                add!(Round, [bx, 0, off], [bw, b, bd], "su", 42);
                let rim = 24.min(bw / 8).min(bd / 8);
                add!(Round, [bx + rim, b, off + rim], [(bw - 2 * rim).max(20), 3, (bd - 2 * rim).max(20)], "suto", 26);
                let dr = 40.min(bw / 5).min(bd / 4).max(14);
                add!(CylY, [bx + bw / 2 - dr / 2, b + 2, off + bd / 2 - dr / 2], [dr, 3, dr], "inox");
                // Mỗi chậu một vòi inox hiện đại
                let fx = bx + bw / 2;
                add!(CylY, [fx - 18, 0, 12], [36, 20, 36], "inox");
                add!(CylY, [fx - 12, 0, 18], [24, (h - 18).max(40), 24], "inox");
                add!(CylZ, [fx - 10, (h - 38).max(20), 22], [20, 18, spout], "inox");
                add!(Round, [fx - 12, (h - 14).max(12), 12], [24, 10, 56.min(d / 3).max(20)], "inox", 4);
            }
        }
        "lavabo-treo" => {
            // Lavabo treo tường liền chân lửng che xi-phông, gắn trực tiếp lên tường không cần tủ
            let ped_h = (h * 48 / 100).min(290).max(40);
            let bowl_h = (h * 24 / 100).min(165).max(30);
            // Chân lửng vát côn ôm sát tường
            add!(Cone, [w * 30 / 100, 0, 0], [w * 40 / 100, ped_h + 15.min(bowl_h / 2), (d * 52 / 100).max(40)], "su", 132);
            // Thân chậu treo rộng + lòng chậu
            add!(Round, [0, ped_h, 0], [w, bowl_h, d], "su", 48);
            let rim = 36.min(w / 6);
            let back = 96.min(d / 3);
            add!(Round, [rim, ped_h + bowl_h, back], [(w - 2 * rim).max(20), 3, (d - back - 24.min(d / 6)).max(20)], "suto", 28);
            let dr = 40.min(w / 5).max(14);
            add!(CylY, [w / 2 - dr / 2, ped_h + bowl_h + 2, back + (d - back) / 2 - dr / 2], [dr, 3, dr], "inox");
            // Vòi gắn trên gờ sứ
            let top_y = ped_h + bowl_h;
            let fh = (h - top_y).max(40);
            let spout = (d * 34 / 100).min(145).max(30);
            add!(CylY, [w / 2 - 18, top_y, 26.min(d / 6)], [36, 16, 36], "inox");
            add!(CylY, [w / 2 - 12, top_y, 32.min(d / 5)], [24, (fh - 16).max(24), 24], "inox");
            add!(CylZ, [w / 2 - 10, (h - 34).max(top_y + 10), 34.min(d / 5)], [20, 18, spout], "inox");
            add!(Round, [w / 2 - 12, (h - 12).max(top_y + 16), 22.min(d / 6)], [24, 10, 52.min(d / 3).max(20)], "inox", 4);
        }
        "sen-cay" => {
            // Cây tắm đứng / sen cây nóng lạnh hoàn chỉnh: củ sen, thân đứng, bát sen mưa, tay sen trượt
            let cx = w / 2;
            let bar_w = (w * 72 / 100).min(260).max(60);
            let bar_y = 70.min(h / 10).max(16);
            let pipe_z = 54.min(d / 4).max(16);
            // Hai chân kết nối âm tường + củ sen ngang + 2 núm chỉnh nhiệt độ & lưu lượng + vòi xả dưới
            add!(CylZ, [cx - bar_w / 2 + bar_w / 10, bar_y, 0], [44.min(bar_w / 4).max(16), 36, pipe_z + 4], M);
            add!(CylZ, [cx + bar_w / 2 - bar_w / 10 - 44.min(bar_w / 4).max(16), bar_y, 0], [44.min(bar_w / 4).max(16), 36, pipe_z + 4], M);
            add!(CylX, [cx - bar_w / 2, bar_y + 2, pipe_z - 10], [bar_w, 34, 34], M);
            add!(CylX, [(cx - bar_w / 2 - 10).max(0), bar_y, pipe_z - 12], [20, 38, 38], "inox");
            add!(CylX, [(cx + bar_w / 2 - 10).min(w - 20).max(0), bar_y, pipe_z - 12], [20, 38, 38], "inox");
            add!(Round, [cx - 16, (bar_y - 12).max(0), pipe_z + 6], [32, 22, (d * 28 / 100).min(105).max(24)], M, 6);
            // Trụ ống đứng + bát cố định vào tường
            add!(CylY, [cx - 11, bar_y + 28, pipe_z], [22, (h - bar_y - 44).max(60), 22], M);
            add!(CylZ, [cx - 16, h * 76 / 100, 0], [32, 32, pipe_z + 18], M);
            // Tay đỡ ngang phía trên + bát sen mưa to mảnh
            let head = (w * 74 / 100).min(d * 62 / 100).min(270).max(40);
            let hz = (d - head).max(pipe_z + 10).min(d - head);
            add!(CylZ, [cx - 11, (h - 34).max(20), pipe_z], [22, 22, (hz + head / 2 - pipe_z).max(20)], M);
            add!(CylY, [cx - 11, (h - 62).max(10), hz + head / 2 - 11], [22, 32.min(h / 10).max(12), 22], M);
            add!(Round, [cx - head / 2, (h - 76).max(6), hz], [head, 16, head], M, 18);
            add!(Round, [cx - head / 2 + 10.min(head / 6), (h - 79).max(3), hz + 10.min(head / 6)], [(head - 20.min(head / 3)).max(20), 4, (head - 20.min(head / 3)).max(20)], "inox", 12);
            // Tay sen cầm tay + con trượt trên thân đứng
            let hy = (h * 44 / 100).min(h - 120).max(bar_y + 40);
            let wand_d = 80.min(w / 3).max(28);
            let wx = (cx + 22).min(w - wand_d).max(cx);
            add!(Round, [cx - 16, hy, (pipe_z - 8).max(0)], [56.min(w / 3).max(24), 32, 36], M, 6);
            add!(CylY, [wx + wand_d / 2 - 10, (hy - 30).max(0), pipe_z + 4], [20, 120.min(h / 5).max(40), 20], M);
            add!(CylZ, [wx, (hy + 80.min(h / 6)).min(h - wand_d), pipe_z + 16], [wand_d, wand_d, 18], M);
            add!(CylZ, [wx + 8, (hy + 80.min(h / 6)).min(h - wand_d) + 8, pipe_z + 32], [(wand_d - 16).max(12), (wand_d - 16).max(12), 4], "inox");
        }
        "sen-am" => {
            // Sen tắm âm tường tối giản: mặt nạ nút chỉnh + tay sen + cần sen mưa trên cao
            let cx = w / 2;
            let pw = (w * 48 / 100).min(150).max(40);
            let ph = 190.min(h / 5).max(60);
            // Mặt nạ âm tường + tay gạt + nút chuyển hướng
            add!(Round, [cx - pw / 2, 30.min(h / 12), 0], [pw, ph, 14], M, 12);
            add!(CylZ, [cx - 16, 56.min(h / 8), 12], [32, 32, 42.min(d / 3).max(16)], M);
            add!(Round, [cx - 7, 68.min(h / 7), 42.min(d / 3).max(16)], [14, 58.min(ph / 2).max(20), 12], "inox", 4);
            add!(CylZ, [cx - 14, (30.min(h / 12) + ph * 64 / 100).min(h - 32), 12], [28, 28, 28], "inox");
            // Đế gài tay sen âm tường bên phải
            let wand_d = 68.min(w / 3).max(24);
            let hx = (cx + pw / 2 + 16).min(w - wand_d / 2).max(cx);
            add!(CylZ, [hx - 14, 120.min(h / 4), 0], [28, 28, 38.min(d / 3).max(16)], M);
            add!(CylY, [hx - 9, 110.min(h / 4), 28.min(d / 4)], [18, 125.min(h / 5).max(40), 18], M);
            add!(CylZ, [(hx - wand_d / 2).min(w - wand_d).max(0), (220.min(h * 38 / 100)).min(h - wand_d), 36.min(d / 3)], [wand_d, wand_d, 16], M);
            add!(CylZ, [(hx - wand_d / 2).min(w - wand_d).max(0) + 7, (220.min(h * 38 / 100)).min(h - wand_d) + 7, 50.min(d / 3 + 14)], [(wand_d - 14).max(10), (wand_d - 14).max(10), 4], "inox");
            // Cần sen mưa ngang vươn từ tường ở đỉnh + đĩa sen tròn siêu mỏng
            let head = (w * 82 / 100).min(d * 64 / 100).min(260).max(40);
            let hz = (d - head).max(20).min(d - head);
            add!(CylZ, [cx - 22, (h - 52).max(20), 0], [44, 44.min(h / 8).max(16), 14], M);
            add!(CylZ, [cx - 10, (h - 40).max(20), 8], [20, 20, (hz + head / 2 - 8).max(20)], M);
            add!(CylY, [cx - 10, (h - 68).max(10), hz + head / 2 - 10], [20, 30.min(h / 10).max(12), 20], M);
            add!(CylY, [cx - head / 2, (h - 82).max(6), hz], [head, 14, head], M);
            add!(CylY, [cx - head / 2 + 10.min(head / 6), (h - 85).max(3), hz + 10.min(head / 6)], [(head - 20.min(head / 3)).max(20), 4, (head - 20.min(head / 3)).max(20)], "inox");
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
        "vach-tam-thang" => {
            // Vách kính tắm phẳng tối giản: gờ đá chắn nước + nẹp khung U mỏng + kính cường lực + thanh giằng trên + tay nắm
            let g_z = (d - 10).max(0) / 2;
            add!(Round, [0, 0, 0], [w, 32.min(h / 10).max(10), d], "da", 4);
            let ch = 32.min(h / 10).max(10);
            add!(Box, [0, ch, g_z.saturating_sub(5)], [22.min(w / 10).max(8), (h - ch).max(40), 20.min(d).max(8)], M);
            add!(Box, [0, (h - 24).max(ch), g_z.saturating_sub(5)], [w, 24.min(h / 10).max(8), 20.min(d).max(8)], M);
            add!(Box, [22.min(w / 10).max(8), ch, g_z], [(w - 22.min(w / 10).max(8)).max(20), (h - ch - 24.min(h / 10).max(8)).max(40), 10.min(d).max(4)], "kinh");
            // Tay nắm vắt khăn ngang ở giữa tấm kính
            let pw = (w * 34 / 100).min(420).max(60);
            let px = (w - pw - 60.min(w / 8)).max(24);
            add!(CylX, [px, h * 52 / 100, (g_z + 12).min(d)], [pw.min(w - px), 16, 16], M);
            add!(CylZ, [px + 10, h * 52 / 100, g_z + 4], [16, 16, 20], M);
            add!(CylZ, [(px + pw - 16).min(w - 16), h * 52 / 100, g_z + 4], [16, 16, 20], M);
        }
        "bon-tam" => {
            add!(Round, [0, 0, 0], [w, h, d], "su", 90);
            add!(Round, [70, h - 1, 70], [w - 140, 3, d - 140], "nuoc", 1);
            add!(CylY, [w - 110, h, d / 2 - 14], [28, 170, 28], "inox");
            add!(CylX, [w - 260, h + 145, d / 2 - 12], [170, 24, 24], "inox");
        }
        "bon-tam-oval" => {
            // Bồn tắm độc lập bầu dục vát côn + cây vòi xả bồn đứng sàn mạ vàng đồng
            let tub_h = (h * 62 / 100).min(620).max(40);
            let margin = (w * 7 / 100).min(110).max(40);
            let tub_w = (w - margin).max(w * 70 / 100);
            // Thân bồn bầu dục vát côn loe lên trên (Cone r=122)
            add!(Cone, [0, 0, 0], [tub_w, tub_h, d], "su", 122);
            // Lòng nước trong bồn + viền trong + nút xả đáy
            let rim = 58.min(tub_w / 8).min(d / 6);
            add!(CylY, [rim, tub_h - 2, rim], [(tub_w - 2 * rim).max(40), 4, (d - 2 * rim).max(40)], "nuoc");
            let dr = 56.min(tub_w / 8).min(d / 6).max(18);
            add!(CylY, [tub_w / 2 - dr / 2, tub_h + 2, d / 2 - dr / 2], [dr, 2, dr], "vang");
            // Cây vòi xả bồn độc lập gắn sàn bên phải bồn tắm
            let fx = w - (margin / 2).max(20);
            let fz = d / 2;
            let base_d = 76.min(margin).min(d / 4).max(24);
            let reach = (w * 12 / 100).min(195).max(40);
            add!(CylY, [(fx - base_d / 2).min(w - base_d), 0, fz - base_d / 2], [base_d, 18, base_d], "vang");
            add!(CylY, [(fx - 16).min(w - 32), 14, fz - 16], [32, (h - 24).max(40), 32], "vang");
            add!(CylX, [(fx - reach).max(0), (h - 36).max(24), fz - 12], [reach, 22, 24], "vang");
            add!(CylY, [(fx - reach).max(0), (h - 68).max(10), fz - 12], [24, 38.min(h / 8).max(12), 24], "vang");
            // Tay sen nhỏ gắn bên hông cây vòi
            let sh_h = 150.min(h / 4).max(40);
            add!(CylY, [(fx - 10).min(w - 20), (h - sh_h - 60).max(20), (fz + 24).min(d - 20)], [20, sh_h, 20], "vang");
        }
        "gia-khan" => {
            // Giá treo khăn tắm 2 tầng kiểu khách sạn kèm khăn gấp gọn phía trên
            let inset = 26.min(w / 10);
            for lx in [inset, w - inset - 28.min(w / 8)] {
                add!(Round, [lx, (h - 56.min(h / 2)).max(0), 0], [28.min(w / 8).max(12), 56.min(h / 2).max(20), 14], M, 6);
                add!(CylZ, [lx + 6, (h - 38.min(h / 2)).max(0), 10], [16, 16, (d - 18).max(20)], M);
                add!(CylZ, [lx + 6, 24.min(h / 4), 10], [14, 14, (d * 56 / 100).max(20)], M);
                add!(Round, [lx + 6, 20.min(h / 4), 0], [16, 28.min(h / 3).max(12), 12], M, 4);
            }
            // 3 thanh nan giá trên + 1 thanh vắt khăn dưới
            for fz in [d * 28 / 100, d * 55 / 100, (d - 20).max(16)] {
                add!(CylX, [inset + 4, (h - 36.min(h / 2)).max(0), fz.min(d - 14).max(0)], [(w - 2 * inset - 8).max(30), 14, 14], M);
            }
            add!(CylX, [inset + 4, 24.min(h / 4), (d * 56 / 100).min(d - 14).max(0)], [(w - 2 * inset - 8).max(30), 14, 14], M);
            // Chồng khăn bông trắng xếp gọn trên giá
            add!(Round, [w / 4, (h - 22.min(h / 3)).max(0), 24.min(d / 4)], [w / 2, 48.min(h / 2).max(16), (d - 42.min(d / 2)).max(24)], "goi", 16);
        }
        "binh-nong-lanh" => {
            // Bình nóng lạnh ngang bo tròn, dải kính đen mặt trước hiển thị nhiệt độ + 2 đầu ống
            let stub = 22.min(h / 6);
            let bh = (h - stub).max(40);
            add!(Round, [0, stub, 0], [w, bh, d], "su", 58);
            let bw = 180.min(w * 45 / 100).max(40);
            add!(Round, [w / 2 - bw / 2, stub + bh * 28 / 100, (d - 12).max(0)], [bw, (bh * 44 / 100).max(24), 14.min(d)], "kinhden", 10);
            add!(Box, [w / 2 - bw / 4, stub + bh * 44 / 100, d], [bw / 2, (bh * 18 / 100).max(12), 2], "man");
            add!(CylY, [w / 2 - 44.min(w / 6), 0, d / 2 - 10], [20, stub + 6, 20], "inox");
            add!(CylY, [w / 2 + 24.min(w / 6), 0, d / 2 - 10], [20, stub + 6, 20], "inox");
        }
        "may-giat" => {
            add!(Round, [0, 10, 0], [w, h - 10, d - 30], "su", 14);
            let r = (w * 64 / 100).min(h * 60 / 100);
            add!(CylZ, [(w - r) / 2, h * 42 / 100 - r / 2, d - 34], [r, r, 24], "inox");
            add!(CylZ, [(w - r) / 2 + 40, h * 42 / 100 - r / 2 + 40, d - 12], [r - 80, r - 80, 10], "kinhden");
            add!(Box, [w * 45 / 100, h - 100, d - 31], [w * 45 / 100, 60, 4], "man");
        }
        "may-say" => {
            // Máy sấy bơm nhiệt đồng bộ kích thước máy giặt (xếp cạnh hoặc xếp chồng tầng)
            add!(Round, [0, 10, 0], [w, h - 10, (d - 28).max(20)], M, 14);
            let r = (w * 66 / 100).min(h * 60 / 100);
            add!(CylZ, [(w - r) / 2, (h * 42 / 100 - r / 2).max(10), (d - 32).max(0)], [r, r, 26], "inoxxam");
            let ir = (r - 68.min(r / 3)).max(20);
            add!(CylZ, [(w - ir) / 2, (h * 42 / 100 - ir / 2).max(10), (d - 8).max(0)], [ir, ir, 10], "kinhden");
            // Khay nước ngưng bên trái + núm xoay giữa + màn hình LED bên phải
            let ch = (h * 11 / 100).min(74).max(24);
            add!(Round, [22.min(w / 10), (h - ch - 28.min(h / 10)).max(10), (d - 30).max(0)], [w * 28 / 100, ch, 8], "inoxxam", 6);
            let dial = 44.min(w / 8).min(ch).max(16);
            add!(CylZ, [w / 2 - dial / 2, (h - ch - 18.min(h / 12)).max(10), (d - 30).max(0)], [dial, dial, 20], "inox");
            add!(Box, [w * 60 / 100, (h - ch - 20.min(h / 12)).max(10), (d - 29).max(0)], [w * 32 / 100, (ch * 72 / 100).max(16), 4], "man");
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
        "quat-tran" => {
            // Quạt trần 5 cánh gỗ kèm đèn LED trung tâm
            let cx = w / 2;
            let cz = d / 2;
            let span = w.min(d);
            let hub = (span * 18 / 100).min(260).max(40);
            let cap = 130.min(span / 4).max(30);
            add!(CylY, [cx - cap / 2, (h - 32.min(h / 4)).max(0), cz - cap / 2], [cap, 32.min(h / 4).max(10), cap], "denmo");
            let rod_y = (h * 28 / 100).min(95);
            add!(CylY, [cx - 12, rod_y, cz - 12], [24, (h - rod_y - 20.min(h / 6)).max(20), 24], "denmo");
            let hub_y = (h * 14 / 100).min(46);
            add!(CylY, [cx - hub / 2, hub_y, cz - hub / 2], [hub, 62.min(h / 3).max(20), hub], "denmo");
            add!(CylY, [cx - hub * 38 / 100, 0, cz - hub * 38 / 100], [hub * 76 / 100, (hub_y + 12).min(h / 3).max(14), hub * 76 / 100], "densang");
            let bl = (span / 2 - hub / 2).max(40);
            let bw = (span * 11 / 100).min(160).max(20);
            for k in 0..5 {
                let mut blade = prim(Round, [cx + hub / 2 - 10.min(hub / 4), hub_y + 20.min(h / 8), cz - bw / 2], [bl, 14, bw], M, 6);
                blade.t = Some([1, cx, cz, k * 7200]);
                p.push(blade);
            }
        }
        "den-tuong" => {
            // Đèn tường trang trí: đế đồng/đen + thanh đỡ + cầu thuỷ tinh sáng ấm
            let cx = w / 2;
            let bp_w = 52.min(w).max(20);
            let bp_h = 180.min(h).max(40);
            add!(Round, [cx - bp_w / 2, (h - bp_h) / 2, 0], [bp_w, bp_h, 16.min(d)], M, 14);
            add!(CylZ, [cx - 7, h / 2 - 7, 10.min(d / 3)], [14, 14, (d / 2).max(16)], M);
            let ball = w.min(d).min(h / 2).min(140).max(30);
            add!(Ball, [cx - ball / 2, (h / 2).min(h - ball), (d - ball).max(0)], [ball, ball, ball], "densang");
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

/// Bảng 47 màu hoàn thiện gốc v7–v12 (mã, tên, màu nền, kiểu vân, nhóm): giữ lại nội bộ để nâng cấp
/// CSDL v12 → v13 không mất dữ liệu và làm tên/mã màu dự phòng khi mã hãng đích bị xoá thủ công.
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

pub fn finish_hex(code: &str) -> Option<&'static str> {
    FINISHES.iter().find(|f| f.0 == code).map(|f| f.2)
}

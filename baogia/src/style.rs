//! Kiểu cánh, kiểu tay nắm và phần phay, khoét tương ứng trên mặt cánh.

use crate::choices;
use crate::form::*;
use serde::{Deserialize, Serialize};

choices!(/// Kiểu mặt cánh, mặt ngăn kéo.
DoorStyle {
    Flat = "phang", "Phẳng";
    Shaker = "khung", "Khung nổi (shaker)";
    Classic = "phao", "Phào tân cổ điển";
    Lines = "soi", "Soi rãnh dọc";
    Flutes = "lam", "Lam sóng";
    Louver = "lasach", "Lá sách";
    Glass = "kinh", "Khung kính";
    Arch = "vom", "Khung kính vòm";
    Rattan = "may", "Mây đan";
    Mirror = "guong", "Dán gương";
});

choices!(/// Kiểu tay nắm.
Pull {
    Bar = "thanh", "Tay nắm thanh";
    Knob = "num", "Núm tròn";
    Long = "dai", "Thanh dài";
    Cup = "am", "Tay nắm âm (chén lắp chìm)";
    Lip = "mep", "Nhôm ốp mép cánh";
    Gola = "gola", "Rãnh nhôm gola";
    Moon = "khoet", "Khoét bán nguyệt";
    Bay = "mang", "Khoét máng ở mép";
    Slope = "vat", "Vát mép";
    Finger = "lo", "Lỗ tròn móc tay";
    Slit = "khe", "Lỗ bầu dục";
    Push = "nhan", "Nhấn mở, không tay nắm";
    None = "khong", "Không tay nắm";
});

#[allow(clippy::derivable_impls)] // enum sinh từ macro
impl Default for DoorStyle {
    fn default() -> Self {
        DoorStyle::Flat
    }
}

impl DoorStyle {
    /// Vật liệu lắp vào cánh, đặt theo m²: (mã trong bảng giá, tên chi tiết).
    pub fn insert(self) -> Option<(&'static str, &'static str)> {
        match self {
            DoorStyle::Glass | DoorStyle::Arch => Some(("kinh5", "Kính cánh")),
            DoorStyle::Rattan => Some(("may", "Mây đan cánh")),
            DoorStyle::Mirror => Some(("guong", "Gương cánh")),
            _ => None,
        }
    }
    /// Phay ăn vào mặt cánh nên phải sơn hoặc phủ sau khi phay.
    pub fn milled(self) -> bool {
        !matches!(self, DoorStyle::Flat | DoorStyle::Mirror)
    }
}

impl Pull {
    /// Phụ kiện dùng cho kiểu này: (mã, đo theo mét). `Bar` lấy tay nắm đã chọn của tủ.
    pub fn hardware(self) -> Option<(&'static str, bool)> {
        match self {
            Pull::Knob => Some(("tn-num", false)),
            Pull::Long => Some(("tn-dai", false)),
            Pull::Cup => Some(("tn-am", false)),
            Pull::Lip => Some(("tn-mep", true)),
            Pull::Gola => Some(("tn-gola", true)),
            Pull::Push => Some(("nut-nhan", false)),
            _ => None,
        }
    }
    /// Nắm dọc theo cả cạnh mở chứ không ở một điểm.
    pub fn whole_edge(self) -> bool {
        matches!(self, Pull::Lip | Pull::Gola | Pull::Bay | Pull::Slope)
    }
}

choices!(/// Vị trí đặt tay nắm trên cánh / mặt ngăn kéo theo tiêu chuẩn kỹ thuật.
PullPos {
    Auto = "tu-dong", "Tự động";
    Top = "tren", "Phía trên";
    Bottom = "duoi", "Phía dưới";
    Left = "trai", "Bên trái";
    Right = "phai", "Bên phải";
});

#[allow(clippy::derivable_impls)]
impl Default for PullPos {
    fn default() -> Self {
        PullPos::Auto
    }
}

impl PullPos {
    pub fn is_auto(&self) -> bool {
        *self == PullPos::Auto
    }
}

/// Kiểu riêng của một cánh hoặc một ngăn kéo; `None` = theo ô, theo tủ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Leaf {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<DoorStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull: Option<Pull>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull_pos: Option<PullPos>,
}

choices!(/// Đồ gỗ đựng rượu trong ô.
Rack {
    None = "khong", "Không";
    Cells = "o", "Ô vuông từng chai";
    Cross = "cheo", "Ô chéo chữ X";
    Stems = "ly", "Giá treo ly";
});

/// Đầu tủ hở bo tròn hoặc vát, không có hồi phía ngoài.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tip {
    /// 0 = không, 1 = bo phía trái, 2 = bo phía phải.
    pub side: u8,
    /// Bán kính; 0 = hết chiều sâu.
    pub r: i64,
    /// Vát thẳng thay cho bo tròn.
    pub flat: bool,
}

choices!(/// Mặt bằng của tủ góc.
CornerPlan {
    Ell = "l", "Chữ L, cánh gập đôi";
    Cut = "cheo", "Vát chéo, cánh ở mặt chéo";
});

/// Bề rộng khung quanh cánh cho cánh `l` × `w` mm; `None` = cánh nhỏ quá, phải để phẳng.
fn frame(style: DoorStyle, l: i64, w: i64) -> Option<i64> {
    let small = l.min(w);
    let want = match style {
        DoorStyle::Lines | DoorStyle::Mirror | DoorStyle::Flat => return (small >= 60).then_some(0),
        DoorStyle::Flutes => 45,
        DoorStyle::Glass | DoorStyle::Arch | DoorStyle::Rattan | DoorStyle::Louver => 60,
        _ => 70,
    };
    // Mặt ngăn kéo thấp: khung mảnh lại theo.
    let f = want.min(small / 4);
    (small >= 120).then_some(f)
}

/// Kiểu thật sự làm được trên cánh `l` (cao) × `w` (rộng).
pub fn fitted(style: DoorStyle, l: i64, w: i64) -> DoorStyle {
    // Lòng kính, mây quá thấp thì thành khung nổi cho đồng bộ với cánh bên cạnh.
    let style = if matches!(style, DoorStyle::Glass | DoorStyle::Arch | DoorStyle::Rattan) && l.min(w) < 240 { DoorStyle::Shaker } else { style };
    if frame(style, l, w).is_some() { style } else { DoorStyle::Flat }
}

/// Thêm phần phay, lòng khoét của kiểu cánh. Trả về khổ kính, mây, gương lắp vào: `[x, y, dài, rộng]` mm.
pub fn dress(f: &mut Form, style: DoorStyle, l: i64, w: i64) -> Option<[i64; 4]> {
    let fr = frame(style, l, w)?;
    let (tl, tw) = (l * 10, w * 10);
    let inset = |k: i64| [k * 10, k * 10, tl - k * 10, tw - k * 10];
    let mut mill = |rect, isle, depth, kind| f.mills.push(Mill { rect, isle, depth, kind });
    match style {
        DoorStyle::Flat => None,
        DoorStyle::Mirror => Some([2, 2, l - 4, w - 4]),
        DoorStyle::Shaker => { mill(inset(fr), None, 60, MillKind::Flat); None }
        DoorStyle::Classic => {
            let a = fr * 6 / 10;
            mill(inset(a), Some(inset(a + 6)), 30, MillKind::Vee);
            let b = fr * 9 / 10;
            if l.min(w) - 2 * b > 110 {
                mill(inset(b), Some(inset(b + 32)), 60, MillKind::Flat);
            }
            None
        }
        DoorStyle::Lines => {
            // Chia đều quanh bước 100 mm, bỏ rãnh sát hai mép.
            let n = ((w + 50) / 100).max(2);
            for k in 1..n {
                let y = tw * k / n;
                mill([10, y - 25, tl - 10, y + 25], None, 30, MillKind::Vee);
            }
            f.split_mills();
            None
        }
        DoorStyle::Flutes => {
            let iw = tw - 2 * fr * 10;
            let n = ((iw + 120) / 240).max(2);
            for k in 0..n {
                let (a, b) = (fr * 10 + iw * k / n, fr * 10 + iw * (k + 1) / n);
                mill([fr * 10, a + 15, tl - fr * 10, b - 15], None, 60, MillKind::Flute);
            }
            f.split_mills();
            None
        }
        DoorStyle::Louver => {
            let il = tl - 2 * fr * 10;
            let n = ((il + 225) / 450).max(1);
            for k in 0..n {
                let (a, b) = (fr * 10 + il * k / n, fr * 10 + il * (k + 1) / n);
                mill([a, fr * 10, b - 30, tw - fr * 10], None, 90, MillKind::Slope(2));
            }
            None
        }
        DoorStyle::Glass | DoorStyle::Rattan => {
            f.holes.push(ring(inset(fr), 0));
            Some([fr - 8, fr - 8, l - 2 * fr + 16, w - 2 * fr + 16])
        }
        DoorStyle::Arch => {
            // Vòm nửa vòng tròn ở đầu trên (phía xa của chiều cao).
            let [a, b, c, d] = inset(fr);
            let r = (d - b) / 2;
            let top = (c - r).max(a + 10);
            let r = c - top;
            let v = |x, y, r| Vtx { x, y, r, e: 16 };
            let bulge = ((d - b) * (d - b) / 4 + r * r) / (2 * r);
            f.holes.push(vec![v(a, b, 0), v(top, b, bulge), v(top, d, 0), v(a, d, 0)]);
            Some([fr - 8, fr - 8, l - 2 * fr + 16, w - 2 * fr + 16])
        }
    }
}

/// Phần khoét làm tay nắm trên cánh `l` (cao) × `w`: `edge` là cạnh nắm, `mid` là vị trí dọc cạnh tính từ gốc.
pub fn grip(pull: Pull, edge: u8, mid: i64, l: i64, w: i64) -> Option<Cut> {
    let run = if edge < 2 { l } else { w };
    let cut = |kind, a: i64, b, r| Cut { kind, at: edge, from: [-1, -1], pos: [mid, mid], a, b, r, ..Cut::default() };
    // Lỗ trong lòng cánh: tâm cách cạnh nắm `d`.
    let hole = |kind, d: i64, a: i64, b: i64| {
        let (x, y) = match edge { 0 => (mid, d), 1 => (mid, w - d), 2 => (d, mid), _ => (l - d, mid) };
        let (a, b) = if edge < 2 { (a, b) } else { (b, a) };
        Cut { kind, from: [-1, -1], pos: [x, y], a, b, ..Cut::default() }
    };
    match pull {
        Pull::Moon => { let a = 90.min(run / 2); Some(cut(CutKind::Arc, a, a / 2, 0)) }
        Pull::Bay => Some(cut(CutKind::Bay, 160.min(run / 2), 28, 14)),
        Pull::Finger => Some(hole(CutKind::Round, 35, 32, 32)),
        Pull::Slit => Some(hole(CutKind::Oval, 35, 110.min(run / 2), 28)),
        _ => None,
    }
}

/// Vát 45° chạy hết cạnh nắm.
pub fn slope(edge: u8, l: i64, w: i64) -> Mill {
    let (l, w, d, g) = (l * 10, w * 10, 200, 10);
    let rect = match edge {
        0 => [g, g, l - g, d],
        1 => [g, w - d, l - g, w - g],
        2 => [g, g, d, w - g],
        _ => [l - d, g, l - g, w - g],
    };
    Mill { rect, isle: None, depth: 120, kind: MillKind::Slope(edge) }
}

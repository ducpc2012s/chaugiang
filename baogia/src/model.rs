//! Cấu trúc dữ liệu: bảng giá, báo giá, cấu tạo sản phẩm.

use crate::cabin::{Cabin, End};
use crate::form::Cut;
use crate::style::*;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Khai báo enum kèm mã lưu trữ và nhãn tiếng Việt, dùng chung cho ô chọn.
#[macro_export]
macro_rules! choices {
    ($(#[$m:meta])* $name:ident { $($var:ident = $code:literal, $label:literal;)+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $(#[serde(rename = $code)] $var),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),+];
            pub fn code(self) -> &'static str { match self { $($name::$var => $code),+ } }
            pub fn label(self) -> &'static str { match self { $($name::$var => $label),+ } }
            pub fn from_code(s: &str) -> Result<Self, String> {
                match s { $($code => Ok($name::$var),)+ _ => Err(format!("Lựa chọn không hợp lệ: {s}")) }
            }
        }
    };
}

choices!(/// Đơn vị tính, quyết định cách tính khối lượng từ kích thước.
Unit {
    Md = "md", "md (dài)";
    M2 = "m2", "m² (dài × cao)";
    M2Plan = "m2mb", "m² (dài × sâu)";
    Cai = "cai", "cái";
    Bo = "bo", "bộ";
    Goi = "goi", "gói";
});

impl Unit {
    /// Tên ngắn in trên báo giá.
    pub fn short(self) -> &'static str {
        match self {
            Unit::Md => "md",
            Unit::M2 | Unit::M2Plan => "m²",
            u => u.label(),
        }
    }
    pub fn is_measured(self) -> bool {
        matches!(self, Unit::Md | Unit::M2 | Unit::M2Plan)
    }
}

choices!(/// Đơn giá bán lấy từ đâu.
PriceMode {
    List = "dongia", "Tự nhập";
    Cost = "giavon", "Tự tính từ giá vốn + lợi nhuận";
});

choices!(/// Giá vốn của hạng mục lấy từ đâu.
CostMode {
    None = "khong", "Chưa tính";
    Manual = "nhap", "Nhập tay / thuê ngoài";
    Spec = "boctach", "Bóc tách cấu tạo";
});

choices!(/// Cách hiểu "% lợi nhuận".
ProfitMode {
    Margin = "giaban", "trên giá báo: giá vốn ÷ (1 − %)";
    Markup = "giathanh", "trên giá vốn: giá vốn × (1 + %)";
});

choices!(Status {
    Draft = "nhap", "Đang soạn";
    Sent = "gui", "Đã gửi khách";
    Won = "chot", "Đã chốt";
    Lost = "khong", "Không chốt";
});

choices!(HwKind {
    Hinge = "banle", "Bản lề";
    Slide = "ray", "Ray ngăn kéo";
    Handle = "taynam", "Tay nắm";
    Leg = "chan", "Chân tủ";
    Slider = "lua", "Bộ cánh lùa (tính theo cánh)";
    Track = "raylua", "Ray cánh lùa (tính theo mét)";
    Other = "khac", "Khác";
});

choices!(/// Cách ghép hai tấm vuông góc.
JoinKind {
    Cam = "cam", "Ốc cam 15 mm + chốt gỗ 8 mm";
    Screw = "vit", "Vít liên kết 7×50";
    Dowel = "chot", "Chốt gỗ 8 mm + keo";
});

choices!(/// Hậu tủ đặt thế nào.
BackMode {
    Over = "op", "Ốp sau lưng";
    Groove = "ranh", "Lùa rãnh";
});

choices!(/// Hai lỗ bắt vít của chén bản lề: khoảng cách hai lỗ / lùi vào so với tâm chén.
CupScrews {
    S45 = "45", "45 / 9,5 mm";
    S48 = "48", "48 / 6 mm";
    S52 = "52", "52 / 5,5 mm";
    None = "khong", "Không khoan mồi";
});

impl CupScrews {
    /// (nửa khoảng cách, lùi vào), phần mười mm.
    pub fn at(self) -> Option<(i64, i64)> {
        match self {
            CupScrews::S45 => Some((225, 95)),
            CupScrews::S48 => Some((240, 60)),
            CupScrews::S52 => Some((260, 55)),
            CupScrews::None => None,
        }
    }
}

/// Quy cách liên kết và khoan của xưởng. Trường ghi “phần mười mm” để giữ được số lẻ như 22,5.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Joinery {
    pub kind: JoinKind,
    /// Tính ốc, chốt, vít thật vào giá vốn. Báo giá lập từ bản cũ để tắt nên tiền không đổi.
    pub count: bool,
    /// Tâm lỗ ốc cam cách cạnh tấm.
    pub cam_b: i64,
    /// Liên kết đầu tiên cách mép, và khoảng cách tối đa giữa hai liên kết.
    pub margin: i64,
    pub pitch: i64,
    pub back: BackMode,
    /// Mép sau của rãnh cách cạnh sau tấm, và độ sâu rãnh.
    pub groove_in: i64,
    pub groove_d: i64,
    /// Tâm chén bản lề cách cạnh cánh, phần mười mm.
    pub cup: i64,
    pub cup_screws: CupScrews,
    /// Lỗ mồi bắt vít đế bản lề, ray: đường kính (phần mười mm) và độ sâu (mm).
    pub pilot: i64,
    pub pilot_d: i64,
    /// Số nấc 32 mm chỉnh được lên và xuống của đợt.
    pub shelf_adj: i64,
    /// Khoảng cách hai lỗ tay nắm; 0 = không khoan.
    pub handle_cc: i64,
    /// Máy dán cạnh phay bớt mỗi cạnh trước khi dán, phần mười mm.
    pub premill: i64,
}

impl Default for Joinery {
    fn default() -> Self {
        Joinery {
            kind: JoinKind::Cam, count: false, cam_b: 34, margin: 50, pitch: 400, back: BackMode::Over, groove_in: 18, groove_d: 8,
            cup: 225, cup_screws: CupScrews::S45, pilot: 30, pilot_d: 10, shelf_adj: 1, handle_cc: 0, premill: 0,
        }
    }
}

choices!(/// Kiểu cấu tạo dùng để bóc tách chi tiết.
Shape {
    Box = "thung", "Thùng tủ";
    Corner = "goc", "Tủ góc liền khối (chữ L)";
    Flat = "tamphang", "Tấm phẳng (vách ốp, mặt)";
    Wall = "vach", "Vách ốp tường / vách ngăn";
    Altar = "bantho", "Bàn thờ / Tủ thờ";
    Bed = "giuong", "Giường";
    Desk = "ban", "Bàn";
    Free = "tudo", "Tự khai báo chi tiết";
});

choices!(/// 12 kiểu cấu tạo vách ốp tường & vách ngăn trang trí.
WallStyle {
    TvMarble = "tv-da", "Vách TV đá vân mây + lam sóng LED";
    FullSlats = "lam-inox", "Vách lam sóng toàn khổ + nẹp inox";
    ShadowGap = "ron-am", "Vách phẳng ghép khổ lớn chạy ron đen";
    Headboard = "dau-giuong", "Vách đầu giường bọc nỉ / da + chỉ đồng";
    Wainscot = "phao-chi", "Vách phào chỉ tân cổ điển";
    FlutedArch = "bo-cong", "Vách rãnh sáo bo cong Japandi + LED";
    MirrorGlass = "kinh-nhom", "Vách gương thủy trà & kính sọc khung nhôm";
    LayeredNiche = "giat-cap", "Vách giật cấp 3D + hốc kệ LED";
    DividerCnc = "ngan-cnc", "Vách ngăn nan gỗ + CNC + bệ tủ";
    ConcreteWood = "be-tong", "Vách bê tông / đá xám ghép gỗ + LED";
    HiddenDoor = "cua-an", "Vách ốp kết hợp cửa ẩn / giấu khuôn";
    AltarWall = "vach-tho", "Vách thờ CNC + hậu ốp gỗ & tranh Trúc Chỉ";
});

impl Default for WallStyle {
    fn default() -> Self {
        WallStyle::TvMarble
    }
}

impl WallStyle {
    pub fn is_default(&self) -> bool {
        *self == WallStyle::TvMarble
    }
    /// Vách sử dụng 2 tông màu/vật liệu (màu gỗ chính + màu đá/nỉ/bê tông/hốc kệ).
    pub fn two_tone(self) -> bool {
        matches!(
            self,
            WallStyle::TvMarble
                | WallStyle::Headboard
                | WallStyle::LayeredNiche
                | WallStyle::DividerCnc
                | WallStyle::ConcreteWood
                | WallStyle::AltarWall
        )
    }
    /// Vách ngăn phòng độc lập thay vì ốp sát tường.
    pub fn is_divider(self) -> bool {
        self == WallStyle::DividerCnc
    }
}

choices!(/// 3 kiểu cấu tạo bàn thờ / tủ thờ chuẩn thước Lỗ Ban.
AltarStyle {
    Hanging = "treo", "Bàn thờ treo tường + tấm chống ám khói";
    Standing = "dung", "Bàn thờ đứng hiện đại + bàn cơm lồng gọn";
    Cabinet = "tu-tho", "Tủ thờ kín có khay rút + ngăn kéo & cánh";
});

impl Default for AltarStyle {
    fn default() -> Self {
        AltarStyle::Standing
    }
}

impl AltarStyle {
    pub fn is_default(&self) -> bool {
        *self == AltarStyle::Standing
    }
}

choices!(/// Kiểu bề mặt ván, quyết định khả năng phay CNC, độ bóng 3D và kiểm tra tương thích.
BoardSurface {
    Melamine = "melamine", "Phủ Melamine";
    Laminate = "laminate", "Phủ Laminate";
    Acrylic = "acrylic", "Phủ Acrylic bóng";
    Paint = "son", "Sơn / phủ PVC (phay được)";
    Veneer = "veneer", "Phủ Veneer";
    Glass = "kinh", "Kính / Gương";
    Rattan = "may", "Mây đan / vật liệu chèn";
    Other = "khac", "Khác";
});

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub id: String,
    pub name: String,
    pub thickness: i64,
    pub sheet_l: i64,
    pub sheet_w: i64,
    /// Giá một tấm, hoặc giá 1 m² nếu `by_area`.
    pub price: i64,
    /// Có vân: chiều dài chi tiết phải theo chiều dài tấm, không được xoay.
    pub grain: bool,
    /// Đặt gia công theo m² (kính khung nhôm…): không hao hụt, không dán cạnh, không cắt tấm.
    pub by_area: bool,
    /// Nẹp dán cạnh mặc định đi kèm loại ván này; rỗng = giữ nẹp đang chọn.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub default_edge: String,
    /// Kiểu bề mặt; `None` = suy tự động từ tên cho dữ liệu cũ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<BoardSurface>,
}

impl Board {
    pub fn surface_kind(&self) -> BoardSurface {
        if let Some(s) = self.surface {
            return s;
        }
        let n = self.name.to_lowercase();
        if n.contains("acrylic") {
            BoardSurface::Acrylic
        } else if n.contains("laminate") {
            BoardSurface::Laminate
        } else if n.contains("melamine") {
            BoardSurface::Melamine
        } else if n.contains("veneer") {
            BoardSurface::Veneer
        } else if n.contains("sơn") || n.contains("pvc") {
            BoardSurface::Paint
        } else if n.contains("kính") || n.contains("gương") {
            BoardSurface::Glass
        } else if n.contains("mây") {
            BoardSurface::Rattan
        } else {
            BoardSurface::Other
        }
    }
    /// Ván đã phủ sẵn bề mặt cứng (Melamine/Laminate/Acrylic): phay ăn vào mặt sẽ lộ lõi.
    pub fn coated_cannot_mill(&self) -> bool {
        matches!(self.surface_kind(), BoardSurface::Melamine | BoardSurface::Laminate | BoardSurface::Acrylic)
    }
    pub fn is_gloss(&self) -> bool {
        self.surface_kind() == BoardSurface::Acrylic || self.name.to_lowercase().contains("bóng")
    }
    pub fn is_glass_like(&self) -> bool {
        self.by_area || matches!(self.surface_kind(), BoardSurface::Glass | BoardSurface::Rattan)
    }
}

fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

/// Mã màu ván hãng (VD: An Cường MS 388 EV, Minh Long...) quản lý trực tiếp trong Bảng giá.
/// Có thể gắn loại ván/nẹp mặc định và giá nhập riêng (đ/tấm hoặc đ/m²).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoardColor {
    pub id: String,
    /// Mã hiệu của hãng (VD: "MS 388 EV", "MS 101 SH"). Rỗng = màu chuẩn xưởng.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sku: String,
    /// Tên màu hiển thị.
    pub name: String,
    /// Hãng / bộ sưu tập (VD: "An Cường", "Minh Long", "Mộc Phát", "Ba Thanh").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub brand: String,
    /// Bề mặt vật liệu ("melamine", "laminate", "acrylic", "veneer", "khac").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub surface: String,
    /// Dòng phụ / bộ sưu tập bề mặt (VD: "Melamine", "Laminate Kingdom", "High Gloss Acrylic", "SGP").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subline: String,
    /// Nhóm hiển thị trên bảng màu ("Vân gỗ", "Màu trơn", "Đá, bê tông", "Vải, kim loại", "Hiệu ứng khác").
    pub group: String,
    /// Màu nền HEX để hiển thị 3D.
    pub hex: String,
    /// Kiểu vân 3D ("", "go", "goth", "da", "tra", "maicat", "betong", "vai", "kl").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pattern: String,
    /// Hoàn thiện bề mặt PBR ("matte", "satin", "gloss", "supermatte", "textured", "metallic", "stone", "fabric", "pearl").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub finish: String,
    /// Mã băm 16 ký tự hex trỏ tới ảnh WebP trong `textures.pack`; rỗng = màu trơn không dùng ảnh.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tex: String,
    /// Tỷ lệ ảnh map nhúng: `0` = không ảnh, `1` = 1:1 (256×256), `2` = 1:2 đứng (256×512).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub tex_aspect: u8,
    /// Loại ván mặc định khi chọn mã màu này; rỗng = dùng chung cho mọi loại ván.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub board: String,
    /// Loại nẹp mặc định; rỗng = theo nẹp mặc định của loại ván.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub edge: String,
    /// Giá nhập riêng của mã màu này (đ/tấm hoặc đ/m²); 0 = dùng giá của loại ván gốc.
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub price: i64,
    /// Giá nhập riêng của nẹp đồng màu (đ/m); 0 = dùng giá nẹp gốc.
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub edge_price: i64,
    /// Có vân định hướng khi cắt; `None` = suy theo kiểu vân hoặc loại ván.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain: Option<bool>,
}

impl Default for BoardColor {
    fn default() -> Self {
        BoardColor {
            id: String::new(),
            sku: String::new(),
            name: String::new(),
            brand: String::new(),
            surface: String::new(),
            subline: String::new(),
            group: "Màu trơn".into(),
            hex: "#f3f1ec".into(),
            pattern: String::new(),
            finish: String::new(),
            tex: String::new(),
            tex_aspect: 0,
            board: String::new(),
            edge: String::new(),
            price: 0,
            edge_price: 0,
            grain: None,
        }
    }
}

impl BoardColor {
    /// Nhãn đầy đủ gồm hãng và mã màu (nếu có) để in quy cách, bảng cắt, tem QR.
    pub fn display_name(&self) -> String {
        match (self.brand.is_empty(), self.sku.is_empty()) {
            (true, true) => self.name.clone(),
            (true, false) => format!("{} · {}", self.sku, self.name),
            (false, true) => format!("{} · {}", self.brand, self.name),
            (false, false) => format!("{} {} · {}", self.brand, self.sku, self.name),
        }
    }
    /// Nhãn ngắn gọn cho giao diện chọn màu.
    pub fn short_label(&self) -> String {
        if self.sku.is_empty() { self.name.clone() } else { format!("{} · {}", self.sku, self.name) }
    }
    pub fn is_wood_pattern(&self) -> bool {
        matches!(self.pattern.as_str(), "go" | "goth")
    }
    pub fn has_custom_price(&self) -> bool {
        self.price > 0 || self.edge_price > 0
    }
}

/// Ánh xạ các vai trò vật tư hệ thống tới mã trong Bảng giá (thay cho mã cố định rải rác).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaterialBindings {
    pub paint_board: String,
    pub glass_insert: String,
    pub rattan_insert: String,
    pub mirror_insert: String,
    pub led: String,
    pub rod: String,
    pub lift: String,
    pub wall_bracket: String,
    pub stem_rack: String,
    pub corner_hinge: String,
    pub diag_hinge: String,
    pub pull_knob: String,
    pub pull_long: String,
    pub pull_cup: String,
    pub pull_lip: String,
    pub pull_gola: String,
    pub pull_push: String,
    pub stone_product: String,
    pub wood_floor_product: String,
    pub tile_floor_product: String,
    pub skirt_product: String,
    pub ceiling_product: String,
    pub tray_product: String,
    pub led_ceil_product: String,
    pub paint_product: String,
}

impl Default for MaterialBindings {
    fn default() -> Self {
        let s = str::to_string;
        MaterialBindings {
            paint_board: s("son18"),
            glass_insert: s("kinh5"),
            rattan_insert: s("may"),
            mirror_insert: s("guong"),
            led: s("led"),
            rod: s("treo-ao"),
            lift: s("tay-nang"),
            wall_bracket: s("bat-treo"),
            stem_rack: s("treo-ly"),
            corner_hinge: s("bl-goc"),
            diag_hinge: s("bl-45"),
            pull_knob: s("tn-num"),
            pull_long: s("tn-dai"),
            pull_cup: s("tn-am"),
            pull_lip: s("tn-mep"),
            pull_gola: s("tn-gola"),
            pull_push: s("nut-nhan"),
            stone_product: s("mat-da"),
            wood_floor_product: s("san-go"),
            tile_floor_product: s("san-gach"),
            skirt_product: s("len-chan"),
            ceiling_product: s("tran"),
            tray_product: s("tran-gc"),
            led_ceil_product: s("led-tran"),
            paint_product: s("son-tuong"),
        }
    }
}

impl MaterialBindings {
    pub fn insert_for(&self, style: DoorStyle) -> Option<(&str, &'static str)> {
        match style {
            DoorStyle::Glass | DoorStyle::Arch => Some((&self.glass_insert, "Kính cánh")),
            DoorStyle::Rattan => Some((&self.rattan_insert, "Mây đan cánh")),
            DoorStyle::Mirror => Some((&self.mirror_insert, "Gương cánh")),
            _ => None,
        }
    }
    pub fn pull_hw(&self, pull: Pull) -> Option<(&str, bool)> {
        match pull {
            Pull::Knob => Some((&self.pull_knob, false)),
            Pull::Long => Some((&self.pull_long, false)),
            Pull::Cup => Some((&self.pull_cup, false)),
            Pull::Lip => Some((&self.pull_lip, true)),
            Pull::Gola => Some((&self.pull_gola, true)),
            Pull::Push => Some((&self.pull_push, false)),
            _ => None,
        }
    }
    pub fn uses_board(&self, id: &str) -> bool {
        [&self.paint_board, &self.glass_insert, &self.rattan_insert, &self.mirror_insert].iter().any(|x| *x == id)
    }
    pub fn uses_hw(&self, id: &str) -> bool {
        [
            &self.led, &self.rod, &self.lift, &self.wall_bracket, &self.stem_rack,
            &self.corner_hinge, &self.diag_hinge, &self.pull_knob, &self.pull_long,
            &self.pull_cup, &self.pull_lip, &self.pull_gola, &self.pull_push,
        ]
        .iter()
        .any(|x| *x == id)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub id: String,
    pub name: String,
    pub price: i64,
    /// Độ dày nẹp, phần mười mm; khổ cắt nhỏ hơn thành phẩm đúng bằng phần nẹp dán thêm.
    #[serde(default = "edge_thick")]
    pub thick: i64,
    /// Khổ rộng nẹp (mm): mặc định 21 mm cho ván đơn; 45 mm cho ván đôi chập (34–36 mm).
    #[serde(default = "edge_width")]
    pub width: i64,
    /// Mã nẹp khổ lớn tương ứng khi chập ván đôi (rỗng = tự tìm theo độ rộng >= 35 mm).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub wide_id: String,
}

fn edge_thick() -> i64 {
    10
}

fn edge_width() -> i64 {
    21
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hardware {
    pub id: String,
    pub name: String,
    pub kind: HwKind,
    pub unit: String,
    pub price: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    /// Hao hụt ván, % cộng thêm trên diện tích tinh.
    pub waste_pct: Decimal,
    pub edge_waste_pct: Decimal,
    /// Vật tư phụ (ốc cam, vít, keo, silicon) trên 1 m² ván.
    pub aux_per_m2: i64,
    pub labor_per_m2: i64,
    pub edging_per_m: i64,
    pub install_per_m2: i64,
    pub overhead_pct: Decimal,
    pub profit_pct: Decimal,
    pub profit_mode: ProfitMode,
    /// Tỷ suất lãi trên giá bán thấp hơn mức này thì cảnh báo.
    pub min_margin_pct: Decimal,
    pub kerf: i64,
    pub trim: i64,
    pub price_round: i64,
    pub qty_dp: u32,
}

impl Default for Rates {
    fn default() -> Self {
        Rates {
            waste_pct: dec!(15),
            edge_waste_pct: dec!(8),
            aux_per_m2: 12_000,
            labor_per_m2: 60_000,
            edging_per_m: 3_000,
            install_per_m2: 30_000,
            overhead_pct: dec!(10),
            profit_pct: dec!(25),
            profit_mode: ProfitMode::Margin,
            min_margin_pct: dec!(15),
            kerf: 4,
            trim: 10,
            price_round: 1_000,
            qty_dp: 2,
        }
    }
}

/// Tiền gia công thêm cho cánh phay kiểu và nét khoét. Tấm thường không dùng tới nên báo giá cũ không đổi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Craft {
    /// Phay khoét, bo cong theo mét đường dao.
    pub cnc_per_m: i64,
    /// Phụ thu một mét vuông cánh theo kiểu, gồm phay và sơn hoặc phủ lại; mã kiểu → đồng.
    pub doors: std::collections::BTreeMap<String, i64>,
}

impl Default for Craft {
    fn default() -> Self {
        let doors = [("khung", 250_000), ("phao", 380_000), ("soi", 180_000), ("lam", 350_000), ("lasach", 420_000), ("kinh", 220_000), ("vom", 280_000), ("may", 220_000), ("guong", 60_000)];
        Craft { cnc_per_m: 15_000, doors: doors.into_iter().map(|(k, v)| (k.to_string(), v)).collect() }
    }
}

impl Craft {
    pub fn door(&self, s: DoorStyle) -> i64 {
        self.doors.get(s.code()).copied().unwrap_or(0)
    }
}

/// Sai khác giữa bản chụp `PriceBook` của báo giá và Bảng giá hiện hành.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PriceDiff {
    pub materials: Vec<String>,
    pub craft: bool,
    pub rates: bool,
    pub group_profits: bool,
    pub join: bool,
}

impl PriceDiff {
    pub fn any(&self) -> bool {
        !self.materials.is_empty() || self.craft || self.rates || self.group_profits || self.join
    }
    pub fn has_material_changes(&self) -> bool {
        !self.materials.is_empty() || self.craft
    }
    pub fn has_rate_changes(&self) -> bool {
        self.rates || self.group_profits || self.join
    }
    pub fn labels(&self) -> Vec<String> {
        let mut out = self.materials.clone();
        if self.craft {
            out.push("Kiểu cánh & phay CNC".into());
        }
        if self.rates {
            out.push("Nhân công, hao hụt & lợi nhuận".into());
        }
        if self.group_profits {
            out.push("Lợi nhuận theo nhóm sản phẩm".into());
        }
        if self.join {
            out.push("Quy cách liên kết".into());
        }
        out
    }
}

/// Giá vật tư và định mức. Mỗi báo giá giữ một bản chụp riêng để giá thị
/// trường thay đổi không làm sai lệch báo giá đã lập.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PriceBook {
    pub boards: Vec<Board>,
    pub edges: Vec<Edge>,
    pub hardware: Vec<Hardware>,
    pub rates: Rates,
    #[serde(default)]
    pub join: Joinery,
    #[serde(default)]
    pub craft: Craft,
    /// Danh mục mã màu ván hãng kèm giá riêng.
    #[serde(default)]
    pub colors: Vec<BoardColor>,
    /// Ánh xạ vật tư hệ thống (thay cho mã gán cứng).
    #[serde(default)]
    pub bindings: MaterialBindings,
    /// % lợi nhuận mục tiêu theo nhóm sản phẩm (VD: "Thuê ngoài & dịch vụ" → 15%).
    #[serde(default)]
    pub group_profits: std::collections::BTreeMap<String, Decimal>,
}

impl PriceBook {
    pub fn board(&self, id: &str) -> Option<&Board> {
        self.boards.iter().find(|b| b.id == id)
    }
    pub fn edge(&self, id: &str) -> Option<&Edge> {
        self.edges.iter().find(|b| b.id == id)
    }
    pub fn hw(&self, id: &str) -> Option<&Hardware> {
        self.hardware.iter().find(|b| b.id == id)
    }
    /// Chuẩn hoá mã màu: ưu tiên khớp trực tiếp trong `self.colors` (bảo toàn màu cũ đã sửa giá riêng),
    /// sau đó mới tra ánh xạ 47 mã cũ sang mã hãng hiện có trong `self.colors`.
    pub fn resolve_color_id<'a>(&'a self, id: &'a str) -> &'a str {
        if id.is_empty() {
            return "";
        }
        if self.colors.iter().any(|c| c.id == id) {
            return id;
        }
        if let Some(target) = crate::catalog::legacy_alias(id)
            && self.colors.iter().any(|c| c.id == target)
        {
            return target;
        }
        id
    }

    pub fn color(&self, id: &str) -> Option<&BoardColor> {
        if id.is_empty() {
            return None;
        }
        self.colors
            .iter()
            .find(|c| c.id == id)
            .or_else(|| crate::catalog::legacy_alias(id).and_then(|t| self.colors.iter().find(|c| c.id == t)))
    }

    /// Tên hiển thị của mã màu (ưu tiên danh mục màu hãng trong Bảng giá + ánh xạ mã cũ, dự phòng bảng 47 màu gốc).
    pub fn color_label(&self, id: &str) -> Option<String> {
        if id.is_empty() {
            return None;
        }
        self.color(id)
            .map(BoardColor::display_name)
            .or_else(|| crate::scene::finish_name(id).map(str::to_string))
    }

    /// Kiểm tra mã màu có tồn tại (trong bảng màu của xưởng, ánh xạ mã cũ, danh mục hãng nhúng sẵn hoặc bảng màu gốc).
    pub fn has_color(&self, id: &str) -> bool {
        if id.is_empty() {
            return false;
        }
        self.color(id).is_some()
            || crate::catalog::legacy_alias(id).is_some()
            || crate::catalog::has_builtin_id(id)
            || crate::scene::finish_name(id).is_some()
    }

    fn color_surface_kind(s: &str) -> Option<BoardSurface> {
        let s = s.trim();
        if s.eq_ignore_ascii_case("melamine") {
            Some(BoardSurface::Melamine)
        } else if s.eq_ignore_ascii_case("laminate") {
            Some(BoardSurface::Laminate)
        } else if s.eq_ignore_ascii_case("acrylic") {
            Some(BoardSurface::Acrylic)
        } else if s.eq_ignore_ascii_case("veneer") {
            Some(BoardSurface::Veneer)
        } else {
            None
        }
    }

    /// Loại ván tương ứng khi chọn `col` trên bề mặt hiện tại `cur_board_id`.
    /// - Nếu `col.board` được gán đích danh và tồn tại → trả về `col.board`.
    /// - Nếu `col.board` rỗng nhưng `col.surface` mâu thuẫn với bề mặt tấm phủ sẵn hiện tại
    ///   (`Melamine`/`Laminate`/`Acrylic`/`Veneer`) → tự chuyển về ván mặc định cùng bề mặt
    ///   (giữ nguyên ván nếu đã cùng bề mặt như `mfc18`/`ply17`/`mdf15`, hoặc đang dùng ván sơn `son18` / kính `kinh`).
    pub fn board_for_color(&self, col: &BoardColor, cur_board_id: &str) -> Option<String> {
        if !col.board.is_empty() && self.board(&col.board).is_some() {
            return Some(col.board.clone());
        }
        let want = Self::color_surface_kind(&col.surface)?;
        let cur = self.board(cur_board_id)?.surface_kind();
        if cur == want
            || !matches!(
                cur,
                BoardSurface::Melamine
                    | BoardSurface::Laminate
                    | BoardSurface::Acrylic
                    | BoardSurface::Veneer
            )
        {
            return None;
        }
        let wood = col.grain.unwrap_or_else(|| col.is_wood_pattern());
        let preferred = match want {
            BoardSurface::Melamine => {
                if wood {
                    "mdf17v"
                } else {
                    "mdf17t"
                }
            }
            BoardSurface::Laminate => "lam18",
            BoardSurface::Acrylic => "acr18",
            BoardSurface::Veneer => "ven18",
            _ => "",
        };
        if !preferred.is_empty()
            && self
                .board(preferred)
                .is_some_and(|b| !b.by_area && b.surface_kind() == want)
        {
            return Some(preferred.to_string());
        }
        self.boards
            .iter()
            .find(|b| !b.by_area && b.thickness >= 15 && b.surface_kind() == want && b.grain == wood)
            .or_else(|| {
                self.boards
                    .iter()
                    .find(|b| !b.by_area && b.thickness >= 15 && b.surface_kind() == want)
            })
            .map(|b| b.id.clone())
    }

    fn surface_matches_board(c: &BoardColor, b: &Board) -> bool {
        Self::color_surface_kind(&c.surface).is_none_or(|want| b.surface_kind() == want)
    }

    /// Mã màu `color_id` có áp dụng giá riêng cho loại ván `b` hay không.
    pub fn color_applies_to_board<'a>(&'a self, b: &Board, color_id: &str) -> Option<&'a BoardColor> {
        if b.by_area || color_id.is_empty() {
            return None;
        }
        let c = self.color(color_id)?;
        // Nếu mã màu gắn đích danh loại ván này → áp dụng; nếu không gắn ván riêng → chỉ áp dụng cho ván chính (≥ 15 mm) cùng bề mặt, không đè lên hậu 9 mm hay ván khác bề mặt (sơn 2K, Acrylic, Laminate, Veneer).
        if c.board == b.id || (c.board.is_empty() && b.thickness >= 15 && Self::surface_matches_board(c, b)) {
            Some(c)
        } else {
            None
        }
    }

    /// Mã màu có gắn vào tấm ván `b` khi gom sơ đồ cắt & in bản vẽ hay không.
    /// Giống `color_applies_to_board`: ván mỏng (< 15 mm như hậu 9 mm) chỉ nhận màu khi mã màu gắn đích danh loại ván đó,
    /// và mã màu không gắn ván riêng chỉ áp dụng cho loại ván cùng bề mặt.
    pub fn board_uses_color(&self, b: &Board, color_id: &str) -> bool {
        if b.by_area || color_id.is_empty() {
            return false;
        }
        match self.color(color_id) {
            Some(col) => {
                col.board == b.id
                    || (col.board.is_empty() && b.thickness >= 15 && Self::surface_matches_board(col, b))
            }
            None => b.thickness >= 15,
        }
    }

    /// Giá nhập thực tế của loại ván `board_id` khi dùng mã màu `color_id` (đ/tấm hoặc đ/m²).
    pub fn effective_board_price(&self, board_id: &str, color_id: &str) -> i64 {
        let Some(b) = self.board(board_id) else { return 0 };
        if let Some(c) = self.color_applies_to_board(b, color_id).filter(|c| c.price > 0) {
            c.price
        } else {
            b.price
        }
    }

    /// Chiều vân thực tế khi cắt tấm `board_id` theo mã màu `color_id`.
    pub fn effective_board_grain(&self, board_id: &str, color_id: &str) -> bool {
        let Some(b) = self.board(board_id) else { return false };
        if let Some(c) = self.color_applies_to_board(b, color_id) {
            if let Some(g) = c.grain {
                return g;
            }
            if c.is_wood_pattern() {
                return true;
            }
        }
        b.grain
    }

    /// Mã màu `color_id` có áp dụng giá nẹp riêng cho loại nẹp `e` hay không.
    pub fn color_applies_to_edge<'a>(&'a self, e: &Edge, color_id: &str) -> Option<&'a BoardColor> {
        if color_id.is_empty() {
            return None;
        }
        let c = self.color(color_id)?;
        // Nẹp khổ lớn (ván đôi >= 35mm) không bị đè giá bởi đơn giá nẹp đơn của mã màu, trừ khi mã màu gắn đích danh nẹp đó.
        if c.edge_price > 0 && (c.edge == e.id || (c.edge.is_empty() && e.width < 35)) {
            Some(c)
        } else {
            None
        }
    }

    /// Giá nhập thực tế của nẹp `edge_id` khi đi cùng mã màu `color_id` (đ/m).
    pub fn effective_edge_price(&self, edge_id: &str, color_id: &str) -> i64 {
        let Some(e) = self.edge(edge_id) else { return 0 };
        if let Some(c) = self.color_applies_to_edge(e, color_id) {
            c.edge_price
        } else {
            e.price
        }
    }

    /// Tìm mã nẹp khổ lớn (ván đôi >= 35mm) tương ứng với mã nẹp đơn `edge_id`.
    pub fn wide_edge_for(&self, edge_id: &str) -> String {
        if let Some(e) = self.edge(edge_id) {
            if !e.wide_id.is_empty() && self.edge(&e.wide_id).is_some() {
                return e.wide_id.clone();
            }
            if e.width >= 35 {
                return e.id.clone();
            }
        }
        self.edges
            .iter()
            .find(|e| e.width >= 35)
            .map(|e| e.id.clone())
            .unwrap_or_else(|| edge_id.to_string())
    }

    /// Nẹp phù hợp nhất cho loại ván `board_id` (và mã màu `color_id` nếu có); không có thì giữ `fallback`.
    pub fn edge_for_board(&self, board_id: &str, color_id: &str, fallback: &str) -> String {
        if let Some(c) = self.color(color_id)
            && !c.edge.is_empty()
            && (c.board == board_id
                || (c.board.is_empty()
                    && self.board(board_id).is_none_or(|b| Self::surface_matches_board(c, b))))
            && self.edge(&c.edge).is_some()
        {
            return c.edge.clone();
        }
        if let Some(b) = self.board(board_id)
            && !b.default_edge.is_empty()
            && self.edge(&b.default_edge).is_some()
        {
            return b.default_edge.clone();
        }
        fallback.to_string()
    }

    /// % lợi nhuận mục tiêu cho một hạng mục: ưu tiên riêng hạng mục → nhóm sản phẩm → chung toàn xưởng.
    pub fn profit_for(&self, item_pct: Option<Decimal>, group: &str) -> Decimal {
        item_pct
            .or_else(|| (!group.is_empty()).then(|| self.group_profits.get(group).copied()).flatten())
            .unwrap_or(self.rates.profit_pct)
    }

    /// Thêm vật tư / mã màu mới có trong `lib`; giá của vật tư đã có được giữ nguyên.
    pub fn merge_missing(&mut self, lib: &PriceBook) {
        for b in &lib.boards {
            if self.board(&b.id).is_none() {
                self.boards.push(b.clone());
            }
        }
        for e in &lib.edges {
            if self.edge(&e.id).is_none() {
                self.edges.push(e.clone());
            }
        }
        for h in &lib.hardware {
            if self.hw(&h.id).is_none() {
                self.hardware.push(h.clone());
            }
        }
        let missing_colors: Vec<BoardColor> = {
            let mut have: HashSet<&str> = self.colors.iter().map(|c| c.id.as_str()).collect();
            lib.colors
                .iter()
                .filter(|c| have.insert(c.id.as_str()))
                .cloned()
                .collect()
        };
        self.colors.extend(missing_colors);
    }

    /// Chi tiết sai khác giữa bản chụp này và Bảng giá `lib`.
    pub fn diff_against(&self, lib: &PriceBook) -> PriceDiff {
        let mut lib_colors: HashMap<&str, &BoardColor> = HashMap::with_capacity(lib.colors.len());
        for c in &lib.colors {
            lib_colors.entry(c.id.as_str()).or_insert(c);
        }
        let b = self.boards.iter().filter(|b| lib.board(&b.id).is_some_and(|n| n != *b)).map(|b| b.name.clone());
        let c = self
            .colors
            .iter()
            .filter(|c| lib_colors.get(c.id.as_str()).is_some_and(|n| *n != *c))
            .map(|c| format!("Màu {}", c.short_label()));
        let e = self.edges.iter().filter(|b| lib.edge(&b.id).is_some_and(|n| n != *b)).map(|b| b.name.clone());
        let h = self.hardware.iter().filter(|b| lib.hw(&b.id).is_some_and(|n| n != *b)).map(|b| b.name.clone());
        PriceDiff {
            materials: b.chain(c).chain(e).chain(h).collect(),
            craft: self.craft != lib.craft,
            rates: self.rates != lib.rates,
            group_profits: self.group_profits != lib.group_profits,
            join: self.join != lib.join,
        }
    }

    /// Tên các mục có trong cả hai bảng nhưng khác giá/quy cách.
    pub fn changed_against(&self, lib: &PriceBook) -> Vec<String> {
        self.diff_against(lib).labels()
    }

    /// Lấy giá mới từ `lib` cho mọi vật tư, mã màu và gia công; định mức riêng của báo giá giữ nguyên.
    pub fn refresh(&mut self, lib: &PriceBook) {
        self.refresh_materials(lib);
    }

    pub fn refresh_materials(&mut self, lib: &PriceBook) {
        for b in &mut self.boards {
            if let Some(n) = lib.board(&b.id) {
                *b = n.clone();
            }
        }
        let mut lib_colors: HashMap<&str, &BoardColor> = HashMap::with_capacity(lib.colors.len());
        for c in &lib.colors {
            lib_colors.entry(c.id.as_str()).or_insert(c);
        }
        for c in &mut self.colors {
            if let Some(n) = lib_colors.get(c.id.as_str()) {
                *c = (*n).clone();
            }
        }
        for e in &mut self.edges {
            if let Some(n) = lib.edge(&e.id) {
                *e = n.clone();
            }
        }
        for h in &mut self.hardware {
            if let Some(n) = lib.hw(&h.id) {
                *h = n.clone();
            }
        }
        self.craft = lib.craft.clone();
        self.bindings = lib.bindings.clone();
        self.merge_missing(lib);
    }

    /// Đồng bộ toàn bộ: vật tư, mã màu, gia công, định mức nhân công/hao hụt, lợi nhuận nhóm và quy cách liên kết.
    pub fn refresh_all(&mut self, lib: &PriceBook) {
        self.refresh_materials(lib);
        self.rates = lib.rates.clone();
        self.group_profits = lib.group_profits.clone();
        self.join = lib.join.clone();
    }
}

/// Chi tiết tự khai báo (mm). Dài là chiều theo vân.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomPart {
    pub name: String,
    pub board: String,
    pub l: i64,
    pub w: i64,
    pub qty: i64,
    /// Số cạnh dài / cạnh ngắn được dán nẹp (0–2).
    pub edge_l: i64,
    pub edge_w: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExtraHw {
    pub hw: String,
    pub qty: i64,
}

/// Chỉnh sửa riêng cho một tấm ván theo `Panel.key` (giữ nguyên cấu trúc tham số khi co kéo tủ).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelEdit {
    /// Đổi riêng mã ván (rỗng = giữ nguyên).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub board: String,
    /// Đổi riêng mã màu hãng cho tấm (rỗng = kế thừa màu cánh/thùng của tủ).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// Đổi riêng mã nẹp dán cạnh (vd chuyển sang nẹp lớn 45mm; rỗng = giữ nguyên).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub edge: String,
    /// Bật/tắt dán cạnh độc lập 4 mép: [dài 1, dài 2, rộng 1, rộng 2].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub band: Option<[bool; 4]>,
    /// Nới hoặc cắt 4 mép tấm (±mm): [đầu chiều dài, cuối chiều dài, đầu chiều rộng, cuối chiều rộng].
    #[serde(skip_serializing_if = "is_zero4")]
    pub pad: [i64; 4],
    /// Dịch vị trí tấm trong hệ tọa độ tủ [dx, dy, dz] (±mm).
    #[serde(skip_serializing_if = "is_zero3")]
    pub shift: [i64; 3],
    /// Đảo chiều vân gỗ 90° (đổi trục dài ↔ rộng).
    #[serde(skip_serializing_if = "is_false")]
    pub flip_grain: bool,
    /// Ẩn / bỏ riêng tấm này khỏi 3D, báo giá và bảng cắt.
    #[serde(skip_serializing_if = "is_false")]
    pub omit: bool,
    /// Ghi chú riêng của tấm cho thợ (in trên tem nhãn / bản vẽ xưởng).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
}

impl PanelEdit {
    pub fn is_empty(&self) -> bool {
        self.board.is_empty()
            && self.color.is_empty()
            && self.edge.is_empty()
            && self.band.is_none()
            && self.pad == [0; 4]
            && self.shift == [0; 3]
            && !self.flip_grain
            && !self.omit
            && self.note.is_empty()
    }
}

/// Tấm ván rời thêm mới trực tiếp trong hệ tọa độ 3D của tủ (mm).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtraPanel {
    pub name: String,
    pub board: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
    pub edge: String,
    pub band: [bool; 4],
    /// Góc gốc [x, y, z] trong hệ trục tủ (mm).
    pub o: [i64; 3],
    /// Kích thước [dài theo vân, rộng] (mm); độ dày tự lấy theo `board`.
    pub size: [i64; 2],
    /// Trục [dài, rộng]: 0=X, 1=Y, 2=Z (mặc định [1, 2] = đứng như vách hồi).
    #[serde(default = "default_extra_ax")]
    pub ax: [u8; 2],
    /// `true` = coi như mặt cánh (lấy màu cánh mặc định nếu `color` rỗng).
    #[serde(skip_serializing_if = "is_false")]
    pub front: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
}

fn default_extra_ax() -> [u8; 2] {
    [1, 2]
}

fn is_zero3(v: &[i64; 3]) -> bool {
    *v == [0; 3]
}

fn is_zero4(v: &[i64; 4]) -> bool {
    *v == [0; 4]
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spec {
    pub shape: Shape,
    pub carcass: String,
    pub front: String,
    /// Rỗng = không có hậu; `front` rỗng = không có cánh (kệ hở).
    pub back: String,
    pub edge: String,
    pub front_edge: String,
    /// 0 = tự chia theo chiều dài.
    pub modules: i64,
    pub drawer_modules: i64,
    pub drawers_per_module: i64,
    pub open_modules: i64,
    pub inner_drawers: i64,
    pub shelves: i64,
    /// 0 = tự chọn 1 hoặc 2 cánh theo bề rộng khoang.
    pub doors_per_module: i64,
    /// Nóc là hai thanh giằng thay cho tấm kín (tủ bếp dưới có mặt đá).
    pub top_rails: bool,
    pub band_all: bool,
    pub plinth: i64,
    /// Chiều cao thùng kịch trần; 0 = tự tách khi tủ cao quá 2400.
    pub upper_h: i64,
    pub end_panels: i64,
    pub hinge: String,
    pub slide: String,
    pub handle: String,
    pub leg: String,
    /// Số cánh lùa trên cả bề rộng tủ; 0 = cánh mở bản lề.
    pub sliding: i64,
    pub slider: String,
    pub track: String,
    /// Tủ góc: sâu của hai nhánh, tính cả cánh; 0 = hai phần ba cạnh ngắn.
    pub arm: i64,
    /// Các khoang tự chia, từ trái sang phải; rỗng = chia theo các số đếm ở trên.
    pub cabins: Vec<Cabin>,
    /// Đầu trái, đầu phải: góc khuất, nẹp bù và quy cách hồi kết thúc (chạm sàn / ốp ván đôi).
    pub ends: [End; 2],
    pub parts: Vec<CustomPart>,
    pub extras: Vec<ExtraHw>,
    /// Kiểu cánh và tay nắm chung của tủ; từng ô, từng cánh có thể đặt khác.
    pub style: DoorStyle,
    pub pull: Pull,
    /// Vị trí đặt tay nắm chung của tủ (Tự động / Trên / Dưới / Trái / Phải).
    #[serde(default, skip_serializing_if = "PullPos::is_auto")]
    pub pull_pos: PullPos,
    /// Kiểu riêng của từng cánh lùa, từ trái sang.
    pub leaves: Vec<Leaf>,
    /// Nét khoét trên các tấm không thuộc khoang nào (tủ cánh lùa, tủ góc, bàn, kệ…).
    pub cuts: Vec<Cut>,
    pub plan: CornerPlan,
    /// Tủ âm tường: bề rộng nẹp viền che khe quanh tủ; 0 = tủ đặt nổi.
    pub recess: i64,
    /// Tủ treo tường: tự đếm bát treo theo số thùng thực tế (1 bộ/thùng).
    #[serde(default, skip_serializing_if = "is_false")]
    pub wall_mount: bool,
    /// Bật đèn LED mặc định cho các khoang tự chia (vd tủ bếp trên cánh kính LED).
    #[serde(default, skip_serializing_if = "is_false")]
    pub led: bool,
    /// Chỉnh sửa riêng theo từng tấm ván (`Panel.key` -> `PanelEdit`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub panel_edits: std::collections::BTreeMap<String, PanelEdit>,
    /// Các tấm ván rời đặt thêm trực tiếp trong 3D của tủ.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_panels: Vec<ExtraPanel>,
    /// Kiểu cấu tạo vách ốp / vách ngăn (dùng khi `shape == Shape::Wall`).
    #[serde(default, skip_serializing_if = "WallStyle::is_default")]
    pub wall_style: WallStyle,
    /// Kiểu cấu tạo bàn thờ / tủ thờ (dùng khi `shape == Shape::Altar`).
    #[serde(default, skip_serializing_if = "AltarStyle::is_default")]
    pub altar_style: AltarStyle,
}

fn is_false(v: &bool) -> bool {
    !*v
}

impl Default for Spec {
    fn default() -> Self {
        let s = String::new;
        Spec {
            shape: Shape::Box,
            carcass: s(), front: s(), back: s(), edge: s(), front_edge: s(),
            modules: 0, drawer_modules: 0, drawers_per_module: 3, open_modules: 0, inner_drawers: 0,
            shelves: 1, doors_per_module: 0, top_rails: false, band_all: false, plinth: 0, upper_h: 0,
            end_panels: 0, hinge: s(), slide: s(), handle: s(), leg: s(),
            sliding: 0, slider: s(), track: s(), arm: 0, cabins: vec![], ends: [End::default(); 2],
            parts: vec![], extras: vec![],
            style: DoorStyle::Flat, pull: Pull::Bar, pull_pos: PullPos::Auto, leaves: vec![], cuts: vec![], plan: CornerPlan::Ell, recess: 0,
            wall_mount: false, led: false, panel_edits: std::collections::BTreeMap::new(), extra_panels: vec![],
            wall_style: WallStyle::default(), altar_style: AltarStyle::default(),
        }
    }
}

impl Spec {
    /// Thùng tủ hoặc tủ góc: có ván thùng, hậu, bản lề, chân.
    pub fn is_cabinet(&self) -> bool {
        matches!(self.shape, Shape::Box | Shape::Corner)
    }
    pub fn slides(&self) -> bool {
        self.shape == Shape::Box && self.sliding > 0
    }
    /// Sâu nhánh của tủ góc trong khung bao `w` × `d`; `None` nếu là tủ thẳng.
    pub fn arm_in(&self, w: i64, d: i64) -> Option<i64> {
        (self.shape == Shape::Corner).then(|| if self.arm > 0 { self.arm } else { w.min(d) * 2 / 3 }.min(w).min(d))
    }
}

/// Sản phẩm mẫu trong bảng đơn giá bán.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub group: String,
    pub name: String,
    pub desc: String,
    pub unit: Unit,
    pub price: i64,
    /// Khối lượng tính tiền tối thiểu cho một chiếc.
    pub min_qty: Decimal,
    pub w: i64,
    pub d: i64,
    pub h: i64,
    pub price_mode: PriceMode,
    pub cost_mode: CostMode,
    pub manual_cost: i64,
    pub spec: Spec,
    /// Cao độ đáy khi đặt vào thiết kế 3D (tủ treo), mm.
    #[serde(default)]
    pub elev: i64,
    /// % lợi nhuận riêng của mẫu; `None` = theo nhóm sản phẩm hoặc mặc định xưởng.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profit_pct: Option<Decimal>,
}

/// Một thành phần trong bộ combo nội thất (toạ độ tương đối theo tâm combo ở góc 0°, mm).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ComboPiece {
    /// "sp" cho sản phẩm gỗ (dùng `product`), hoặc mã đồ trang trí ("tv", "bep-tu", "chau"…).
    pub kind: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub product: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Vị trí tương đối (x sang phải, y hướng mặt trước, z từ sàn) và góc xoay (độ).
    pub dx: f64,
    pub dy: f64,
    pub z: i64,
    pub rot: f64,
    pub w: i64,
    pub d: i64,
    pub h: i64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color2: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec: Option<Spec>,
    pub stone: bool,
}

/// Bộ combo nội thất đa khối (bếp chữ L/U/đảo, tủ áo liền bàn phấn, phòng thay đồ…).
/// Khi đặt vào bản vẽ, mỗi mảnh trở thành một tủ độc lập có thể tuỳ biến tự do.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Combo {
    pub id: String,
    pub group: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub desc: String,
    /// Phong cách mặc định gợi ý ("hiendai", "japandi", "tancodien", "indochine", "luxury", "bacau").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub style: String,
    pub pieces: Vec<ComboPiece>,
    /// `true` khi do xưởng tự lưu.
    pub custom: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub book: PriceBook,
    pub products: Vec<Product>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub combos: Vec<Combo>,
}

fn no_color(c: &[String; 2]) -> bool {
    c.iter().all(String::is_empty)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u32,
    pub name: String,
    pub desc: String,
    pub w: i64,
    pub d: i64,
    pub h: i64,
    pub count: i64,
    pub unit: Unit,
    pub min_qty: Decimal,
    pub price_mode: PriceMode,
    pub unit_price: i64,
    pub cost_mode: CostMode,
    /// Giá vốn nhập tay cho một đơn vị tính (1 md, 1 m², 1 cái…).
    pub manual_cost: i64,
    /// % lợi nhuận riêng; `None` = theo nhóm sản phẩm hoặc báo giá.
    pub profit_pct: Option<Decimal>,
    pub spec: Spec,
    /// Khối lượng đo thẳng (sàn, trần, tổng md mặt đá…); có thì không tính từ Dài/Sâu/Cao.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qty: Option<Decimal>,
    /// Mã màu [cánh / mặt ngoài, thùng] chọn trong thiết kế 3D hoặc báo giá, để ván khác màu có giá riêng và cắt riêng tấm.
    #[serde(default, skip_serializing_if = "no_color")]
    pub colors: [String; 2],
    /// Các vật trong thiết kế 3D sinh ra dòng này; rỗng = dòng nhập tay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub src: Vec<String>,
    /// Dòng này lúc cập nhật từ thiết kế lần trước, để biết chỗ nào đã sửa tay trên báo giá.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<Box<Item>>,
    /// Mã sản phẩm mẫu nguồn trong Bảng giá, dùng để đồng bộ giá mẫu/giá thuê ngoài.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub product_id: String,
    /// Nhóm sản phẩm nguồn, dùng để tra % lợi nhuận mặc định theo nhóm.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub id: u32,
    pub name: String,
    pub items: Vec<Item>,
    /// Phòng tương ứng trong thiết kế 3D.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Customer {
    pub name: String,
    pub phone: String,
    pub email: String,
    pub address: String,
    pub tax_code: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Discount {
    Percent(Decimal),
    Amount(i64),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Payment {
    pub label: String,
    pub pct: Decimal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Quote {
    #[serde(default)]
    pub id: i64,
    pub number: String,
    pub revision: i64,
    pub status: Status,
    pub date: NaiveDate,
    pub valid_days: i64,
    pub customer: Customer,
    pub project: String,
    pub sales: String,
    pub sections: Vec<Section>,
    pub discount: Discount,
    /// `None` = báo giá chưa gồm VAT.
    pub vat: Option<Decimal>,
    pub payments: Vec<Payment>,
    pub terms: String,
    pub book: PriceBook,
    pub next_id: u32,
    /// Bản thiết kế 3D đã sinh ra báo giá này.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<i64>,
}

impl Quote {
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.sections.iter().flat_map(|s| &s.items)
    }
    pub fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
    pub fn valid_until(&self) -> NaiveDate {
        self.date + chrono::Days::new(self.valid_days.max(0) as u64)
    }
    pub fn code(&self) -> String {
        if self.revision > 1 { format!("{}-R{}", self.number, self.revision) } else { self.number.clone() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Company {
    pub name: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub tax_code: String,
    pub bank: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub company: Company,
    pub prefix: String,
    pub valid_days: i64,
    pub vat_standard: Decimal,
    /// Thuế suất giảm tạm thời và ngày cuối cùng được áp dụng.
    pub vat_reduced: Decimal,
    pub vat_reduced_until: NaiveDate,
    pub payments: Vec<Payment>,
    pub terms: String,
    pub lan: bool,
    pub password_hash: String,
    /// Tự hỏi GitHub xem có bản phát hành mới không.
    #[serde(default = "yes")]
    pub auto_update: bool,
    /// (Cũ) Gemini API Key giữ lại để tương thích khi đọc tệp dữ liệu phiên bản trước.
    #[serde(default)]
    pub gemini_api_key: String,
    /// (Cũ) Model Gemini giữ lại để tương thích ngược.
    #[serde(default)]
    pub gemini_image_model: String,
    /// OpenSpeaker / AI33 API Key (`xi-api-key`) lưu cục bộ để render ảnh phối cảnh Imagen v3.
    #[serde(default)]
    pub ai33_api_key: String,
    /// Độ phân giải mặc định cho Imagen v3 (`1K`, `2K`, `4K`).
    #[serde(default = "default_ai33_resolution")]
    pub ai33_resolution: String,
    /// Định dạng ảnh mặc định cho Imagen v3 (`webp`, `png`).
    #[serde(default = "default_ai33_format")]
    pub ai33_output_format: String,
}
fn yes() -> bool {
    true
}
fn default_ai33_resolution() -> String {
    "2K".into()
}
fn default_ai33_format() -> String {
    "webp".into()
}

impl Settings {
    pub fn vat_on(&self, date: NaiveDate) -> Decimal {
        if date <= self.vat_reduced_until { self.vat_reduced } else { self.vat_standard }
    }
}

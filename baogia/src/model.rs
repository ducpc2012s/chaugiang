//! Cấu trúc dữ liệu: bảng giá, báo giá, cấu tạo sản phẩm.

use crate::cabin::{Cabin, End};
use crate::form::Cut;
use crate::style::*;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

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
    List = "dongia", "Theo đơn giá";
    Cost = "giavon", "Giá vốn + lợi nhuận";
});

choices!(/// Giá vốn của hạng mục lấy từ đâu.
CostMode {
    None = "khong", "Chưa tính";
    Manual = "nhap", "Nhập tay / thuê ngoài";
    Spec = "boctach", "Bóc tách cấu tạo";
});

choices!(/// Cách hiểu "% lợi nhuận".
ProfitMode {
    Margin = "giaban", "% trên giá bán — giá bán = giá thành ÷ (1 − %)";
    Markup = "giathanh", "% trên giá thành — giá bán = giá thành × (1 + %)";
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
    Bed = "giuong", "Giường";
    Desk = "ban", "Bàn";
    Free = "tudo", "Tự khai báo chi tiết";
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub id: String,
    pub name: String,
    pub price: i64,
    /// Độ dày nẹp, phần mười mm; khổ cắt nhỏ hơn thành phẩm đúng bằng phần nẹp dán thêm.
    #[serde(default = "edge_thick")]
    pub thick: i64,
}

fn edge_thick() -> i64 {
    10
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

    /// Thêm vật tư mới có trong `lib`; giá của vật tư đã có được giữ nguyên.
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
    }

    /// Tên các vật tư có trong cả hai bảng nhưng khác giá/quy cách.
    pub fn changed_against(&self, lib: &PriceBook) -> Vec<String> {
        let b = self.boards.iter().filter(|b| lib.board(&b.id).is_some_and(|n| n != *b)).map(|b| b.name.clone());
        let e = self.edges.iter().filter(|b| lib.edge(&b.id).is_some_and(|n| n != *b)).map(|b| b.name.clone());
        let h = self.hardware.iter().filter(|b| lib.hw(&b.id).is_some_and(|n| n != *b)).map(|b| b.name.clone());
        b.chain(e).chain(h).collect()
    }

    /// Lấy giá mới từ `lib` cho mọi vật tư; định mức riêng của báo giá giữ nguyên.
    pub fn refresh(&mut self, lib: &PriceBook) {
        for b in &mut self.boards {
            if let Some(n) = lib.board(&b.id) {
                *b = n.clone();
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
        self.merge_missing(lib);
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
    /// Đầu trái, đầu phải: góc khuất và nẹp bù khi giáp dãy tủ vuông góc.
    pub ends: [End; 2],
    pub parts: Vec<CustomPart>,
    pub extras: Vec<ExtraHw>,
    /// Kiểu cánh và tay nắm chung của tủ; từng ô, từng cánh có thể đặt khác.
    pub style: DoorStyle,
    pub pull: Pull,
    /// Kiểu riêng của từng cánh lùa, từ trái sang.
    pub leaves: Vec<Leaf>,
    /// Nét khoét trên các tấm không thuộc khoang nào (tủ cánh lùa, tủ góc, bàn, kệ…).
    pub cuts: Vec<Cut>,
    pub plan: CornerPlan,
    /// Tủ âm tường: bề rộng nẹp viền che khe quanh tủ; 0 = tủ đặt nổi.
    pub recess: i64,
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
            style: DoorStyle::Flat, pull: Pull::Bar, leaves: vec![], cuts: vec![], plan: CornerPlan::Ell, recess: 0,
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
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Library {
    pub book: PriceBook,
    pub products: Vec<Product>,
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
    /// % lợi nhuận riêng; `None` = theo báo giá.
    pub profit_pct: Option<Decimal>,
    pub spec: Spec,
    /// Khối lượng đo thẳng (sàn, trần, tổng md mặt đá…); có thì không tính từ Dài/Sâu/Cao.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qty: Option<Decimal>,
    /// Mã màu [cánh / mặt ngoài, thùng] chọn trong thiết kế 3D, để ván khác màu không bị cắt chung tấm.
    #[serde(default, skip_serializing_if = "no_color")]
    pub colors: [String; 2],
    /// Các vật trong thiết kế 3D sinh ra dòng này; rỗng = dòng nhập tay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub src: Vec<String>,
    /// Dòng này lúc cập nhật từ thiết kế lần trước, để biết chỗ nào đã sửa tay trên báo giá.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<Box<Item>>,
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
}
fn yes() -> bool {
    true
}

impl Settings {
    pub fn vat_on(&self, date: NaiveDate) -> Decimal {
        if date <= self.vat_reduced_until { self.vat_reduced } else { self.vat_standard }
    }
}

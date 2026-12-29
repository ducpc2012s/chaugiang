//! Dữ liệu khởi tạo. Đơn giá là GIÁ MẪU để chạy thử, xưởng phải thay bằng giá
//! nhập thực tế (xem README, mục "Nguồn của giá mẫu").

use crate::cabin::{Cabin, End, EndFinish, Zone, ZoneKind};
use crate::model::*;
use crate::style::*;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

#[allow(clippy::too_many_arguments)]
fn board(id: &str, name: &str, thickness: i64, price: i64, grain: bool, by_area: bool, default_edge: &str, surface: BoardSurface) -> Board {
    Board {
        id: id.into(),
        name: name.into(),
        thickness,
        sheet_l: 2440,
        sheet_w: 1220,
        price,
        grain,
        by_area,
        default_edge: default_edge.into(),
        surface: Some(surface),
    }
}

fn hw(id: &str, name: &str, kind: HwKind, unit: &str, price: i64) -> Hardware {
    Hardware { id: id.into(), name: name.into(), kind, unit: unit.into(), price }
}

/// Danh mục màu khởi tạo: gồm 47 màu chuẩn xưởng + các mã màu hãng mẫu để xưởng sửa/thêm giá riêng.
pub fn default_colors() -> Vec<BoardColor> {
    let mut out: Vec<BoardColor> = vec![
        BoardColor { id: "ac-388ev".into(), sku: "MS 388 EV".into(), name: "Sồi tự nhiên".into(), brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#c8a06c".into(), pattern: "go".into(), board: "mdf17v".into(), edge: "pvc1".into(), price: 740_000, edge_price: 3_000, grain: Some(true) },
        BoardColor { id: "ac-440rl".into(), sku: "MS 440 RL".into(), name: "Óc chó đậm".into(), brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#5a3c2b".into(), pattern: "go".into(), board: "mdf17v".into(), edge: "pvc1".into(), price: 760_000, edge_price: 3_000, grain: Some(true) },
        BoardColor { id: "ac-101sh".into(), sku: "MS 101 SH".into(), name: "Trắng sứ".into(), brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#f5f4f0".into(), pattern: String::new(), board: "mdf17t".into(), edge: "pvc1".into(), price: 640_000, edge_price: 2_500, grain: Some(false) },
        BoardColor { id: "ac-parc01".into(), sku: "PARC 01".into(), name: "Acrylic trắng bóng".into(), brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#f7f7f5".into(), pattern: String::new(), board: "acr18".into(), edge: "acr".into(), price: 2_050_000, edge_price: 9_500, grain: Some(false) },
        BoardColor { id: "ac-lk4451".into(), sku: "LK 4451 A".into(), name: "Laminate sồi sáng".into(), brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#cfa978".into(), pattern: "goth".into(), board: "lam18".into(), edge: "lam".into(), price: 1_380_000, edge_price: 6_500, grain: Some(true) },
        BoardColor { id: "ml-202sh".into(), sku: "ML 202".into(), name: "Trắng ấm".into(), brand: "Minh Long".into(), group: "Mã màu hãng".into(), hex: "#ece6da".into(), pattern: String::new(), board: "mdf17t".into(), edge: "pvc1".into(), price: 610_000, edge_price: 2_500, grain: Some(false) },
    ];
    for &(id, name, hex, pattern, group) in crate::scene::FINISHES {
        let wood = matches!(pattern, "go" | "goth");
        out.push(BoardColor {
            id: id.into(),
            sku: String::new(),
            name: name.into(),
            brand: String::new(),
            group: group.into(),
            hex: hex.into(),
            pattern: pattern.into(),
            board: String::new(),
            edge: String::new(),
            price: 0,
            edge_price: 0,
            grain: if wood { Some(true) } else { None },
        });
    }
    out
}

pub fn library() -> Library {
    let edge = |id: &str, name: &str, price, width, wide_id: &str| Edge { id: id.into(), name: name.into(), price, thick: 10, width, wide_id: wide_id.into() };
    use BoardSurface as S;
    let book = PriceBook {
        boards: vec![
            board("mdf17t", "MDF chống ẩm 17mm phủ Melamine trơn/trắng", 17, 600_000, false, false, "pvc1", S::Melamine),
            board("mdf17v", "MDF chống ẩm 17mm phủ Melamine vân gỗ", 17, 680_000, true, false, "pvc1", S::Melamine),
            board("mfc18", "MFC chống ẩm 18mm phủ Melamine", 18, 520_000, true, false, "pvc1", S::Melamine),
            board("ply17", "Plywood 17mm phủ Melamine", 17, 950_000, true, false, "pvc1", S::Melamine),
            board("lam18", "MDF chống ẩm 18mm phủ Laminate", 18, 1_250_000, true, false, "lam", S::Laminate),
            board("acr18", "MDF chống ẩm 18mm phủ Acrylic bóng gương", 18, 1_900_000, false, false, "acr", S::Acrylic),
            board("mdf9", "MDF chống ẩm 9mm phủ Melamine (hậu, đáy ngăn kéo)", 9, 430_000, false, false, "pvc1", S::Melamine),
            board("son18", "MDF chống ẩm 18mm sơn bệt 2K hai mặt", 18, 1_650_000, false, false, "pvc1", S::Paint),
            board("ven18", "MDF chống ẩm 18mm phủ Veneer sồi, sơn PU", 18, 1_750_000, true, false, "pvc1", S::Veneer),
            board("kinh", "Cánh kính cường lực khung nhôm (đặt theo m²)", 20, 1_900_000, false, true, "", S::Glass),
            board("kinh5", "Kính cường lực 5mm mài cạnh (lắp cánh khung)", 5, 420_000, false, true, "", S::Glass),
            board("may", "Mây đan mắt cáo, nẹp giữ (lắp cánh khung)", 5, 380_000, false, true, "", S::Rattan),
            board("guong", "Gương 5mm dán cánh", 5, 480_000, false, true, "", S::Glass),
        ],
        edges: vec![
            edge("pvc1", "Nẹp PVC 1mm", 2_500, 21, "pvc45"),
            edge("lam", "Nẹp Laminate / ABS 1mm", 6_000, 21, "lam45"),
            edge("acr", "Nẹp Acrylic 2 màu", 9_000, 21, "acr45"),
            edge("pvc45", "Nẹp PVC 1×45mm (ván đôi)", 5_500, 45, ""),
            edge("lam45", "Nẹp Laminate 45mm (ván đôi)", 12_000, 45, ""),
            edge("acr45", "Nẹp Acrylic 45mm (ván đôi)", 18_000, 45, ""),
        ],
        hardware: vec![
            hw("bl-pt", "Bản lề giảm chấn phổ thông", HwKind::Hinge, "cái", 28_000),
            hw("bl-blum", "Bản lề giảm chấn Blum", HwKind::Hinge, "cái", 98_000),
            hw("ray-bi", "Ray bi giảm chấn 3 tầng", HwKind::Slide, "bộ", 106_000),
            hw("ray-am", "Ray âm giảm chấn Blum", HwKind::Slide, "bộ", 667_000),
            hw("tn-nhom", "Tay nắm nhôm / tay nắm âm", HwKind::Handle, "cái", 40_000),
            hw("tn-cc", "Tay nắm cao cấp", HwKind::Handle, "cái", 120_000),
            hw("chan", "Chân nhựa tăng chỉnh", HwKind::Leg, "cái", 9_000),
            hw("treo-ao", "Bộ suốt treo áo", HwKind::Other, "bộ", 90_000),
            hw("tay-nang", "Tay nâng cánh thủy lực", HwKind::Other, "cặp", 180_000),
            hw("bat-treo", "Bát treo tủ bếp trên", HwKind::Other, "bộ", 35_000),
            hw("gia-bat", "Giá bát đĩa inox 304 cố định", HwKind::Other, "bộ", 850_000),
            hw("gia-bat-nh", "Giá bát nâng hạ inox 304", HwKind::Other, "bộ", 3_200_000),
            hw("gia-gv", "Giá gia vị, dao thớt inox 304", HwKind::Other, "bộ", 1_600_000),
            hw("led", "Đèn LED thanh + nguồn", HwKind::Other, "m", 180_000),
            hw(crate::edit::CORNER_HINGE, "Bản lề góc cánh gập đôi (165° + 135°)", HwKind::Hinge, "cặp", 170_000),
            hw("lua-pt", "Bánh xe, dẫn hướng cánh lùa phổ thông", HwKind::Slider, "cánh", 180_000),
            hw("lua-gc", "Bánh xe cánh lùa giảm chấn", HwKind::Slider, "cánh", 850_000),
            hw("ray-lua", "Ray nhôm đôi cho cánh lùa", HwKind::Track, "m", 110_000),
            hw("dat-giuong", "Bộ khung sắt + nan đỡ nệm", HwKind::Other, "bộ", 900_000),
            hw(crate::joinery::CAM, "Ốc cam liên kết 15 mm (thân, chân, nắp)", HwKind::Other, "bộ", 1_500),
            hw(crate::joinery::DOWEL, "Chốt gỗ 8×30", HwKind::Other, "cái", 200),
            hw(crate::joinery::SCREW, "Vít liên kết 7×50", HwKind::Other, "cái", 600),
            hw("tn-num", "Tay nắm núm tròn", HwKind::Handle, "cái", 35_000),
            hw("tn-dai", "Tay nắm thanh dài", HwKind::Handle, "cái", 160_000),
            hw("tn-am", "Tay nắm âm lắp chìm", HwKind::Handle, "cái", 55_000),
            hw("tn-mep", "Nhôm ốp mép cánh làm tay nắm", HwKind::Other, "m", 90_000),
            hw("tn-gola", "Thanh nhôm rãnh gola", HwKind::Other, "m", 140_000),
            hw("nut-nhan", "Nút nhấn mở cánh", HwKind::Other, "cái", 30_000),
            hw("treo-ly", "Thanh treo ly inox", HwKind::Other, "thanh", 45_000),
            hw("bl-45", "Bản lề góc 45° cho cánh trên mặt chéo", HwKind::Hinge, "cái", 65_000),
            hw(crate::joinery::PIN, "Chốt đỡ đợt 5 mm", HwKind::Other, "cái", 500),
        ],
        rates: Rates { aux_per_m2: AUX_LEFT, ..Rates::default() },
        join: Joinery { count: true, ..Joinery::default() },
        craft: Craft::default(),
        colors: default_colors(),
        bindings: MaterialBindings::default(),
        group_profits: Default::default(),
    };

    let base = Spec {
        carcass: "mdf17t".into(),
        front: "mdf17v".into(),
        back: "mdf9".into(),
        edge: "pvc1".into(),
        front_edge: "pvc1".into(),
        hinge: "bl-pt".into(),
        slide: "ray-bi".into(),
        handle: "tn-nhom".into(),
        ..Spec::default()
    };
    let acrylic = |s: &Spec| Spec { front: "acr18".into(), front_edge: "acr".into(), ..s.clone() };
    let extra = |hw: &str, qty| ExtraHw { hw: hw.into(), qty };

    let lower = Spec { drawer_modules: 1, top_rails: true, plinth: 100, leg: "chan".into(), ..base.clone() };
    let upper = Spec { wall_mount: true, ..base.clone() };
    let wardrobe = Spec { shelves: 2, plinth: 80, inner_drawers: 2, ..base.clone() };
    let shelf = Spec { front: String::new(), shelves: 5, plinth: 60, ..base.clone() };
    let tv = Spec { drawer_modules: 1, drawers_per_module: 1, open_modules: 1, shelves: 0, ..base.clone() };
    let shoe = Spec { shelves: 5, plinth: 80, ..base.clone() };
    let flat = Spec { shape: Shape::Flat, ..base.clone() };
    let bed = Spec { shape: Shape::Bed, extras: vec![extra("dat-giuong", 1)], ..base.clone() };
    let desk = Spec { shape: Shape::Desk, ..base.clone() };

    let mut products = Vec::new();
    let mut add = |id: &str, group: &str, name: &str, desc: &str, unit, price, min_qty: Decimal, (w, d, h), spec: Option<&Spec>| {
        products.push(Product {
            id: id.into(), group: group.into(), name: name.into(), desc: desc.into(), unit, price, min_qty, w, d, h,
            price_mode: PriceMode::List,
            cost_mode: if spec.is_some() { CostMode::Spec } else { CostMode::None },
            manual_cost: 0,
            spec: spec.cloned().unwrap_or_default(),
            elev: 0,
            profit_pct: None,
        });
    };
    const MEL: &str = "Thùng và cánh MDF chống ẩm 17mm phủ Melamine; hậu MDF 9mm; dán cạnh PVC 1mm; phụ kiện giảm chấn";
    const ACR: &str = "Thùng MDF chống ẩm 17mm phủ Melamine; cánh MDF 18mm phủ Acrylic bóng gương; hậu MDF 9mm; phụ kiện giảm chấn";
    let z = Decimal::ZERO;
    let bep = "Tủ bếp";
    add("bep-duoi", bep, "Tủ bếp dưới", MEL, Unit::Md, 3_000_000, dec!(1), (3000, 600, 810), Some(&lower));
    add("bep-tren", bep, "Tủ bếp trên", MEL, Unit::Md, 2_500_000, dec!(1), (3000, 350, 800), Some(&upper));
    add("bep-duoi-acr", bep, "Tủ bếp dưới cánh Acrylic", ACR, Unit::Md, 3_900_000, dec!(1), (3000, 600, 810), Some(&acrylic(&lower)));
    add("bep-tren-acr", bep, "Tủ bếp trên cánh Acrylic", ACR, Unit::Md, 3_200_000, dec!(1), (3000, 350, 800), Some(&acrylic(&upper)));
    let ngu = "Phòng ngủ";
    add("tu-ao", ngu, "Tủ quần áo cánh mở", MEL, Unit::M2, 2_600_000, dec!(1), (2000, 600, 2400), Some(&wardrobe));
    add("tu-ao-acr", ngu, "Tủ quần áo cánh Acrylic", ACR, Unit::M2, 4_000_000, dec!(1), (2000, 600, 2400), Some(&acrylic(&wardrobe)));
    add("giuong", ngu, "Giường ngủ 1,6 × 2,0 m", "MDF chống ẩm 17mm phủ Melamine; khung sắt và nan đỡ nệm. Chưa gồm nệm", Unit::Cai, 5_900_000, z, (1640, 2050, 1000), Some(&bed));
    add("ban", ngu, "Bàn làm việc / trang điểm", "MDF chống ẩm 17mm phủ Melamine, mặt dày 34mm", Unit::Cai, 1_900_000, z, (1200, 600, 750), Some(&desk));
    let khach = "Phòng khách";
    add("ke-tv", khach, "Kệ tivi", MEL, Unit::Md, 1_500_000, dec!(1), (2000, 400, 400), Some(&tv));
    add("ke-sach", khach, "Kệ sách / kệ trang trí hở", "MDF chống ẩm 17mm phủ Melamine; hậu MDF 9mm; dán cạnh PVC 1mm", Unit::M2, 1_500_000, dec!(1), (1200, 300, 2200), Some(&shelf));
    add("tu-giay", khach, "Tủ giày", MEL, Unit::M2, 2_600_000, dec!(1), (1200, 350, 1200), Some(&shoe));
    add("vach", khach, "Vách ốp phẳng", "Tấm MDF chống ẩm 17mm phủ Melamine, dán cạnh 4 mặt. Chưa gồm khung xương", Unit::M2, 620_000, dec!(1), (3000, 0, 2700), Some(&flat));
    // Mẫu cho thư viện 3D: không có đơn giá niêm yết, tính từ giá vốn + lợi nhuận.
    let glass = |s: &Spec| Spec { front: "kinh".into(), front_edge: "pvc1".into(), ..s.clone() };
    let tall = Spec { shelves: 5, plinth: 100, ..base.clone() };
    let chest = |drawers| Spec { modules: 1, drawer_modules: 1, drawers_per_module: drawers, ..base.clone() };
    let vanity = Spec { shelves: 0, top_rails: true, wall_mount: true, extras: vec![], ..base.clone() };
    add("tu-kho", bep, "Tủ đồ khô / tủ đứng bếp", MEL, Unit::Cai, 0, z, (600, 600, 2200), Some(&tall));
    add("dao-bep", bep, "Đảo bếp", MEL, Unit::Cai, 0, z, (1800, 800, 810), Some(&Spec { end_panels: 2, ..lower.clone() }));
    add("bep-kt", bep, "Tủ bếp kịch trần", MEL, Unit::Md, 0, dec!(1), (3000, 350, 400), Some(&Spec { shelves: 0, ..upper.clone() }));
    add("tu-ao-kt", ngu, "Tủ quần áo kịch trần", MEL, Unit::M2, 0, dec!(1), (2000, 600, 2700), Some(&wardrobe));
    add("giuong-18", ngu, "Giường ngủ 1,8 × 2,0 m", "MDF chống ẩm 17mm phủ Melamine; khung sắt và nan đỡ nệm. Chưa gồm nệm", Unit::Cai, 0, z, (1840, 2050, 1000), Some(&bed));
    add("giuong-12", ngu, "Giường đơn 1,2 × 2,0 m", "MDF chống ẩm 17mm phủ Melamine; khung sắt và nan đỡ nệm. Chưa gồm nệm", Unit::Cai, 0, z, (1240, 2050, 900), Some(&bed));
    add("tab", ngu, "Tab đầu giường", MEL, Unit::Cai, 0, z, (450, 400, 450), Some(&chest(2)));
    add("tu-keo", ngu, "Tủ ngăn kéo", MEL, Unit::Cai, 0, z, (900, 450, 850), Some(&chest(4)));
    add("ban-phan", ngu, "Bàn trang điểm nhỏ", "MDF chống ẩm 17mm phủ Melamine, mặt dày 34mm", Unit::Cai, 0, z, (900, 420, 750), Some(&desk));
    add("tu-kinh", khach, "Tủ trưng bày cánh kính", "Thùng MDF chống ẩm 17mm phủ Melamine; cánh kính cường lực khung nhôm; hậu MDF 9mm", Unit::Cai, 0, z, (900, 350, 2100), Some(&glass(&Spec { shelves: 4, plinth: 60, ..base.clone() })));
    add("ke-treo", khach, "Kệ treo tường", "MDF chống ẩm 17mm phủ Melamine; dán cạnh PVC 1mm", Unit::Cai, 0, z, (1000, 250, 300), Some(&Spec { modules: 1, shelves: 0, back: String::new(), band_all: true, plinth: 0, wall_mount: true, ..shelf.clone() }));
    add("tu-ho-so", khach, "Tủ sách / hồ sơ có cánh", MEL, Unit::Cai, 0, z, (800, 400, 2000), Some(&Spec { shelves: 4, plinth: 60, ..base.clone() }));
    add("tu-lavabo", "Vệ sinh", "Tủ lavabo treo", MEL, Unit::Cai, 0, z, (800, 480, 500), Some(&vanity));
    add("tu-guong", "Vệ sinh", "Tủ treo phòng vệ sinh", MEL, Unit::Cai, 0, z, (700, 160, 700), Some(&Spec { shelves: 2, wall_mount: true, ..base.clone() }));
    let sliding = |s: &Spec| Spec { sliding: 2, slider: "lua-pt".into(), track: "ray-lua".into(), ..s.clone() };
    add("tu-ao-lua", ngu, "Tủ quần áo cánh lùa", MEL, Unit::M2, 0, dec!(1), (1800, 650, 2400), Some(&sliding(&wardrobe)));
    let corner = |s: &Spec, arm| Spec { shape: Shape::Corner, arm, drawer_modules: 0, inner_drawers: 0, hinge: crate::edit::CORNER_HINGE.into(), ..s.clone() };
    add("bep-goc-duoi", bep, "Tủ bếp dưới góc L liền khối", MEL, Unit::Cai, 0, z, (900, 900, 810), Some(&corner(&lower, 600)));
    add("bep-goc-tren", bep, "Tủ bếp trên góc L liền khối", MEL, Unit::Cai, 0, z, (650, 650, 800), Some(&corner(&upper, 350)));
    add("tu-ao-goc", ngu, "Tủ quần áo góc L liền khối", MEL, Unit::Cai, 0, z, (1150, 1150, 2400), Some(&corner(&wardrobe, 600)));
    // Cabin lẻ để ghép dãy, và mẫu tủ áo chia khoang sẵn.
    use ZoneKind::*;
    let z0 = |kind, h, n| Zone { kind, h, n, ..Zone::default() };
    let cab = |zones| vec![Cabin { zones, ..Cabin::default() }];
    let one = |s: &Spec, zones| Spec { drawer_modules: 0, shelves: 1, cabins: cab(zones), ..s.clone() };
    let le = "Cabin lẻ (ghép dãy)";
    add("cab-keo", le, "Cabin dưới 3 ngăn kéo", MEL, Unit::Cai, 0, z, (600, 600, 810), Some(&one(&lower, vec![z0(Drawer, 160, 1), z0(Drawer, 0, 2)])));
    add("cab-canh", le, "Cabin dưới 2 cánh", MEL, Unit::Cai, 0, z, (800, 600, 810), Some(&one(&lower, vec![Zone { shelves: 1, ..z0(Door, 0, 2) }])));
    add("cab-chau", le, "Cabin chậu rửa", MEL, Unit::Cai, 0, z, (900, 600, 810), Some(&one(&lower, vec![z0(Door, 0, 2)])));
    add("cab-bep", le, "Cabin bếp từ, 2 ngăn kéo lớn", MEL, Unit::Cai, 0, z, (800, 600, 810), Some(&one(&lower, vec![z0(Drawer, 0, 2)])));
    add("cab-lo", le, "Tủ cột lò nướng, lò vi sóng", MEL, Unit::Cai, 0, z, (600, 600, 2200), Some(&one(&tall, vec![Zone { shelves: 1, ..z0(Door, 0, 0) }, z0(Device, 400, 0), z0(Device, 600, 0), z0(Drawer, 500, 2)])));
    add("cab-nang", le, "Cabin trên 2 tầng cánh nâng", MEL, Unit::Cai, 0, z, (900, 350, 800), Some(&one(&upper, vec![z0(Lift, 0, 1), z0(Lift, 0, 1)])));
    add("cab-kinh", le, "Cabin trên cánh kính", MEL, Unit::Cai, 0, z, (800, 350, 800), Some(&one(&upper, vec![Zone { shelves: 2, front: "kinh".into(), ..z0(Door, 0, 2) }])));
    let hang = |shelves, inner| Zone { rod: true, shelves, inner, ..z0(Door, 0, 2) };
    add("tu-ao-khoang", ngu, "Tủ quần áo chia khoang", MEL, Unit::M2, 0, dec!(1), (2400, 600, 2400), Some(&Spec { inner_drawers: 0, cabins: vec![
        Cabin { repeat: true, zones: vec![hang(1, 0)], ..Cabin::default() },
        Cabin { zones: vec![Zone { shelves: 4, ..z0(Door, 0, 2) }, z0(Drawer, 600, 3)], ..Cabin::default() },
        Cabin { repeat: true, zones: vec![hang(1, 2)], ..Cabin::default() },
    ], ..wardrobe.clone() }));
    // Mẫu theo phong cách và biên dạng; mọi mẫu tự chia lại theo kích thước đặt.
    let paint = |s: &Spec, style, pull| Spec { front: "son18".into(), style, pull, ..s.clone() };
    const SON: &str = "Thùng MDF chống ẩm 17mm phủ Melamine; cánh MDF 18mm sơn bệt 2K; hậu MDF 9mm; phụ kiện giảm chấn";
    use {DoorStyle as K, Pull as P};
    add("bep-duoi-khung", bep, "Tủ bếp dưới cánh khung nổi", SON, Unit::Md, 0, dec!(1), (3000, 600, 810), Some(&paint(&lower, K::Shaker, P::Knob)));
    add("bep-tren-khung", bep, "Tủ bếp trên cánh khung nổi", SON, Unit::Md, 0, dec!(1), (3000, 350, 800), Some(&paint(&upper, K::Shaker, P::Knob)));
    add("bep-duoi-phao", bep, "Tủ bếp dưới tân cổ điển", SON, Unit::Md, 0, dec!(1), (3000, 600, 810), Some(&paint(&lower, K::Classic, P::Knob)));
    add("bep-tren-phao", bep, "Tủ bếp trên tân cổ điển", SON, Unit::Md, 0, dec!(1), (3000, 350, 800), Some(&paint(&upper, K::Classic, P::Knob)));
    add("bep-duoi-gola", bep, "Tủ bếp dưới không tay nắm (gola)", MEL, Unit::Md, 0, dec!(1), (3000, 600, 810), Some(&Spec { pull: P::Gola, ..lower.clone() }));
    add("bep-tren-vat", bep, "Tủ bếp trên nhấn mở", MEL, Unit::Md, 0, dec!(1), (3000, 350, 800), Some(&Spec { pull: P::Push, ..upper.clone() }));
    add("tu-ao-khung", ngu, "Tủ quần áo cánh khung nổi", SON, Unit::M2, 0, dec!(1), (2000, 600, 2400), Some(&paint(&wardrobe, K::Shaker, P::Long)));
    add("tu-ao-phao", ngu, "Tủ quần áo tân cổ điển", SON, Unit::M2, 0, dec!(1), (2000, 600, 2400), Some(&paint(&wardrobe, K::Classic, P::Knob)));
    add("tu-ao-lam", ngu, "Tủ quần áo lam sóng", SON, Unit::M2, 0, dec!(1), (2000, 600, 2400), Some(&paint(&wardrobe, K::Flutes, P::Lip)));
    add("tu-ao-may", ngu, "Tủ quần áo mây đan", SON, Unit::M2, 0, dec!(1), (2000, 600, 2400), Some(&paint(&wardrobe, K::Rattan, P::Slit)));
    add("tu-ao-guong", ngu, "Tủ quần áo cánh lùa gương", MEL, Unit::M2, 0, dec!(1), (1800, 650, 2400), Some(&Spec { leaves: vec![Leaf { style: Some(K::Mirror), pull: None }], ..sliding(&wardrobe) }));
    let cut = |s: &Spec, arm| Spec { plan: CornerPlan::Cut, hinge: "bl-45".into(), ..corner(s, arm) };
    add("tu-ao-cheo", ngu, "Tủ quần áo góc vát chéo", MEL, Unit::Cai, 0, z, (1150, 1150, 2400), Some(&cut(&wardrobe, 600)));
    add("bep-cheo-tren", bep, "Tủ bếp trên góc vát chéo", MEL, Unit::Cai, 0, z, (650, 650, 800), Some(&cut(&upper, 350)));
    add("tu-goc-kinh", khach, "Tủ góc trưng bày cánh kính", SON, Unit::Cai, 0, z, (800, 800, 2100), Some(&cut(&Spec { shelves: 4, ..paint(&Spec { plinth: 60, ..base.clone() }, K::Glass, P::Knob) }, 350)));
    let tip = |side, zones| Cabin { tip: Tip { side, ..Tip::default() }, zones, ..Cabin::default() };
    let hollow = |shelves| Zone { shelves, ..z0(Open, 0, 0) };
    add("ke-goc-bo", khach, "Kệ góc bo tròn", "MDF chống ẩm 17mm phủ Melamine; hậu MDF 9mm; dán cạnh cong PVC 1mm", Unit::Cai, 0, z, (350, 350, 2000), Some(&Spec { shelves: 5, cabins: vec![tip(2, vec![hollow(5)])], ..shelf.clone() }));
    add("ke-goc-vat", khach, "Kệ góc vát chéo", "MDF chống ẩm 17mm phủ Melamine; hậu MDF 9mm; dán cạnh cong PVC 1mm", Unit::Cai, 0, z, (350, 350, 2000), Some(&Spec { shelves: 5, cabins: vec![Cabin { tip: Tip { side: 2, r: 0, flat: true }, ..tip(2, vec![hollow(5)]) }], ..shelf.clone() }));
    let side_shelf = |w, side, n| Cabin { w, ..tip(side, vec![hollow(n)]) };
    add("tu-ao-bo", ngu, "Tủ quần áo, đầu tủ kệ bo tròn", MEL, Unit::M2, 0, dec!(1), (2400, 600, 2400), Some(&Spec { inner_drawers: 0, cabins: vec![
        Cabin { repeat: true, zones: vec![hang(1, 2)], ..Cabin::default() }, Cabin { repeat: true, zones: vec![hang(1, 2)], ..Cabin::default() },
        Cabin { zones: vec![Zone { shelves: 4, ..z0(Door, 0, 2) }, z0(Drawer, 500, 2)], ..Cabin::default() }, side_shelf(350, 2, 5),
    ], ..wardrobe.clone() }));
    add("bep-bo", bep, "Đảo bếp hai đầu kệ bo tròn", MEL, Unit::Cai, 0, z, (2000, 600, 810), Some(&Spec { drawer_modules: 0, cabins: vec![
        side_shelf(300, 1, 1), Cabin { zones: vec![z0(Drawer, 0, 3)], ..Cabin::default() }, Cabin { repeat: true, zones: vec![Zone { shelves: 1, ..z0(Door, 0, 2) }], ..Cabin::default() }, side_shelf(300, 2, 1),
    ], ..lower.clone() }));
    // Tủ rượu: đặt nổi và âm tường.
    let ruou = "Tủ rượu & quầy bar";
    let wine = |rack, h| Zone { rack, ..z0(Open, h, 0) };
    let show = |shelves, h, n| Zone { shelves, led: true, style: Some(K::Glass), ..z0(Door, h, n) };
    let bar = Spec { back: "mdf9".into(), plinth: 80, ..paint(&base, K::Shaker, P::Knob) };
    add("ruou-noi", ruou, "Tủ rượu đặt nổi", SON, Unit::Cai, 0, z, (1200, 380, 2200), Some(&Spec { cabins: vec![
        Cabin { zones: vec![show(3, 0, 1), Zone { shelves: 1, ..z0(Door, 550, 1) }], ..Cabin::default() },
        Cabin { zones: vec![Zone { rack: Rack::Stems, led: true, ..z0(Open, 0, 0) }, wine(Rack::Cells, 750), Zone { shelves: 1, ..z0(Door, 550, 1) }], ..Cabin::default() },
    ], ..bar.clone() }));
    let sunk = |s: &Spec| Spec { recess: 40, plinth: 0, ..s.clone() };
    add("ruou-am", ruou, "Tủ rượu âm tường", SON, Unit::Cai, 0, z, (1200, 380, 1800), Some(&sunk(&Spec { cabins: vec![
        Cabin { zones: vec![Zone { shelves: 2, led: true, ..z0(Open, 0, 0) }, wine(Rack::Cross, 580)], ..Cabin::default() },
        Cabin { zones: vec![Zone { shelves: 1, led: true, ..z0(Open, 0, 0) }, wine(Rack::Cells, 1000)], ..Cabin::default() },
    ], ..bar.clone() })));
    add("ruou-quay", ruou, "Quầy bar có giá ly, ô chéo", SON, Unit::Cai, 0, z, (1800, 400, 2200), Some(&Spec { cabins: vec![
        Cabin { zones: vec![Zone { rack: Rack::Stems, led: true, shelves: 1, ..z0(Open, 0, 0) }, Zone { shelves: 1, ..z0(Door, 800, 2) }], ..Cabin::default() },
        Cabin { zones: vec![Zone { rack: Rack::Stems, led: true, shelves: 1, ..z0(Open, 0, 0) }, z0(Drawer, 800, 3)], ..Cabin::default() },
        Cabin { w: 500, zones: vec![show(4, 0, 1), wine(Rack::Cross, 800)], ..Cabin::default() },
    ], ..bar.clone() }));
    add("ruou-vom", ruou, "Tủ rượu cánh kính vòm", SON, Unit::Cai, 0, z, (900, 400, 2100), Some(&Spec { cabins: vec![
        Cabin { zones: vec![Zone { style: Some(K::Arch), ..show(3, 0, 2) }, wine(Rack::Cells, 420), z0(Drawer, 220, 1)], ..Cabin::default() },
    ], ..bar.clone() }));
    add("ke-am", khach, "Hốc kệ trang trí âm tường", "MDF chống ẩm 17mm phủ Melamine; hậu MDF 9mm; nẹp viền quanh ô tường", Unit::Cai, 0, z, (900, 220, 1200), Some(&sunk(&Spec { cabins: vec![Cabin { zones: vec![Zone { shelves: 2, led: true, ..z0(Open, 0, 0) }], ..Cabin::default() }], ..shelf.clone() })));
    add("ke-tv-lam", khach, "Kệ tivi lam sóng", SON, Unit::Md, 0, dec!(1), (2000, 400, 400), Some(&paint(&tv, K::Flutes, P::Push)));
    add("tu-giay-lasach", khach, "Tủ giày cánh lá sách", SON, Unit::M2, 0, dec!(1), (1200, 350, 1200), Some(&paint(&shoe, K::Louver, P::Knob)));
    add("vach-lam", khach, "Vách ốp lam sóng", "MDF 18mm phay lam sóng, sơn bệt 2K. Chưa gồm khung xương", Unit::M2, 0, dec!(1), (3000, 0, 2700), Some(&Spec { style: K::Flutes, front: "son18".into(), ..flat.clone() }));
    add("tab-soi", ngu, "Tab đầu giường soi rãnh", SON, Unit::Cai, 0, z, (450, 400, 450), Some(&paint(&chest(2), K::Lines, P::Bay)));
    // Mẫu mở rộng bản 8: đầy đủ 6 phong cách tủ bếp, tủ quần áo cánh kính/âm tường, đảo phụ kiện, tủ giày kèm ghế & khoang cầu thang.
    const KINH_LED: &str = "Thùng MDF chống ẩm 17mm phủ Melamine; cánh kính cường lực khung nhôm kèm đèn LED thanh; hậu MDF 9mm";
    let rattan_bep = |s: &Spec| Spec { front: "son18".into(), style: K::Rattan, pull: P::Knob, ..s.clone() };
    add("bep-duoi-may", bep, "Tủ bếp dưới mây đan (Indochine)", SON, Unit::Md, 0, dec!(1), (3000, 600, 810), Some(&Spec { drawer_modules: 0, ..rattan_bep(&lower) }));
    add("bep-tren-may", bep, "Tủ bếp trên mây đan (Indochine)", SON, Unit::Md, 0, dec!(1), (3000, 350, 800), Some(&rattan_bep(&upper)));
    add("bep-tren-kinh", bep, "Tủ bếp trên cánh kính LED", KINH_LED, Unit::Md, 0, dec!(1), (2400, 350, 800), Some(&Spec {
        front: "kinh".into(), front_edge: "pvc1".into(), shelves: 2, led: true,
        ..upper.clone()
    }));
    add("dao-bep-lam", bep, "Đảo bếp lam sóng (Japandi)", SON, Unit::Cai, 0, z, (1800, 800, 810), Some(&Spec { end_panels: 2, ..paint(&lower, K::Flutes, P::Push) }));
    add("tu-ao-kinh", ngu, "Tủ quần áo cánh kính LED", KINH_LED, Unit::M2, 0, dec!(1), (2400, 600, 2400), Some(&Spec {
        front: "kinh".into(), front_edge: "pvc1".into(), pull: P::Lip, inner_drawers: 0,
        cabins: vec![
            Cabin { repeat: true, zones: vec![Zone { rod: true, shelves: 1, led: true, front: "kinh".into(), ..z0(Door, 0, 2) }], ..Cabin::default() },
            Cabin { zones: vec![Zone { shelves: 4, led: true, front: "kinh".into(), ..z0(Door, 0, 2) }, Zone { front: "mdf17v".into(), ..z0(Drawer, 560, 3) }], ..Cabin::default() },
            Cabin { repeat: true, zones: vec![Zone { rod: true, shelves: 1, inner: 2, led: true, front: "kinh".into(), ..z0(Door, 0, 2) }], ..Cabin::default() },
        ],
        ..wardrobe.clone()
    }));
    add("tu-ao-am", ngu, "Tủ quần áo âm tường", MEL, Unit::M2, 0, dec!(1), (2200, 600, 2400), Some(&sunk(&Spec { pull: P::Cup, ..wardrobe.clone() })));
    add("dao-ao", ngu, "Đảo phụ kiện phòng thay đồ", MEL, Unit::Cai, 0, z, (1400, 700, 850), Some(&Spec {
        end_panels: 2, plinth: 80, pull: P::Slope,
        cabins: vec![
            Cabin { repeat: true, zones: vec![z0(Drawer, 0, 4)], ..Cabin::default() },
            Cabin { repeat: true, zones: vec![z0(Drawer, 0, 4)], ..Cabin::default() },
        ],
        ..base.clone()
    }));
    add("tu-giay-ghe", khach, "Tủ giày kịch trần kèm ghế ngồi", MEL, Unit::M2, 0, dec!(1), (2000, 400, 2600), Some(&Spec {
        plinth: 80, pull: P::Slope,
        cabins: vec![
            Cabin { repeat: true, zones: vec![Zone { shelves: 5, ..z0(Door, 0, 0) }], ..Cabin::default() },
            Cabin { zones: vec![Zone { shelves: 1, ..z0(Door, 450, 0) }, Zone { led: true, ..z0(Open, 0, 0) }, z0(Drawer, 420, 2)], ..Cabin::default() },
            Cabin { repeat: true, zones: vec![Zone { shelves: 2, ..z0(Door, 0, 0) }, Zone { led: true, ..z0(Open, 360, 0) }, Zone { shelves: 4, ..z0(Door, 960, 0) }], ..Cabin::default() },
        ],
        ..base.clone()
    }));
    add("tu-lavabo-lam", "Vệ sinh", "Tủ lavabo treo lam sóng", SON, Unit::Cai, 0, z, (1000, 480, 500), Some(&paint(&vanity, K::Flutes, P::Push)));
    add("tu-cau-thang", khach, "Khoang tủ gầm cầu thang", MEL, Unit::Cai, 0, z, (600, 600, 1400), Some(&Spec {
        modules: 0, shelves: 2, plinth: 60, pull: P::Push, ..base.clone()
    }));
    // Mẫu mở rộng bản 10: tủ bao tủ lạnh, khoang chờ máy rửa bát, tủ cột giặt sấy, tủ lavabo đôi & tủ gương LED phòng tắm.
    let gable = End { finish: EndFinish::Clad, wide_edge: Some(false), ..End::default() };
    let tower_void = |upper_h, shelves| Spec {
        plinth: 0, upper_h, pull: P::Push,
        ends: [gable, gable],
        cabins: vec![Cabin { void: true, up: vec![Zone { shelves, ..z0(Door, 0, 2) }], ..Cabin::default() }],
        ..base.clone()
    };
    add("tu-tu-lanh", bep, "Tủ cao đặt tủ lạnh 2 cánh", MEL, Unit::Cai, 0, z, (1000, 700, 2400), Some(&tower_void(540, 0)));
    add("tu-tu-lanh-nho", bep, "Tủ cao đặt tủ lạnh tiêu chuẩn", MEL, Unit::Cai, 0, z, (700, 680, 2400), Some(&tower_void(600, 1)));
    add("cab-mrb", le, "Khoang tủ chờ máy rửa bát", MEL, Unit::Cai, 0, z, (640, 600, 810), Some(&Spec {
        plinth: 0, top_rails: true, ends: [gable, gable],
        cabins: vec![Cabin { void: true, ..Cabin::default() }],
        ..base.clone()
    }));
    add("tu-may-giat", "Vệ sinh", "Tủ cột máy giặt + máy sấy", MEL, Unit::Cai, 0, z, (700, 680, 2400), Some(&tower_void(550, 1)));
    add("tu-lavabo-doi", "Vệ sinh", "Tủ lavabo đôi treo tường", MEL, Unit::Cai, 0, z, (1400, 500, 500), Some(&Spec {
        pull: P::Slope,
        cabins: vec![
            Cabin { repeat: true, zones: vec![z0(Drawer, 0, 2)], ..Cabin::default() },
            Cabin { repeat: true, zones: vec![z0(Drawer, 0, 2)], ..Cabin::default() },
        ],
        ..vanity.clone()
    }));
    add("tu-guong-led", "Vệ sinh", "Tủ gương LED phòng tắm", "Thùng MDF chống ẩm 17mm phủ Melamine; cánh dán gương soi; ngăn hở LED phía dưới; hậu MDF 9mm", Unit::Cai, 0, z, (800, 160, 750), Some(&Spec {
        wall_mount: true, pull: P::Push, led: true,
        cabins: vec![Cabin {
            repeat: true,
            zones: vec![
                Zone { shelves: 2, style: Some(K::Mirror), ..z0(Door, 0, 2) },
                Zone { led: true, ..z0(Open, 180, 0) },
            ],
            ..Cabin::default()
        }],
        ..base.clone()
    }));
    let ht = "Hoàn thiện phòng";
    add("san-go", ht, "Sàn gỗ công nghiệp", "", Unit::M2Plan, 0, z, (0, 0, 0), None);
    add("san-gach", ht, "Gạch lát nền", "", Unit::M2Plan, 0, z, (0, 0, 0), None);
    add("len-chan", ht, "Len chân tường", "", Unit::Md, 0, z, (0, 0, 0), None);
    add("tran", ht, "Trần thạch cao", "", Unit::M2Plan, 0, z, (0, 0, 0), None);
    add("tran-gc", ht, "Trần thạch cao giật cấp", "Khối lượng khai triển: mặt trần, thành đứng và phần viền đua khe hắt", Unit::M2Plan, 0, z, (0, 0, 0), None);
    add("led-tran", ht, "Đèn LED hắt trần", "Đèn LED dây và nguồn, đo theo mép viền trần", Unit::Md, 0, z, (0, 0, 0), None);
    add("son-tuong", ht, "Sơn tường", "", Unit::M2, 0, z, (0, 0, 0), None);
    let khac = "Thuê ngoài & dịch vụ";
    add("mat-da", khac, "Mặt đá bếp", "Đá nhân tạo gốc thạch anh, gồm khoét chậu và bếp", Unit::Md, 3_200_000, dec!(1), (3000, 600, 0), None);
    add("kinh-op", khac, "Kính ốp bếp", "Kính cường lực 8mm sơn màu", Unit::M2, 950_000, dec!(1), (3000, 0, 600), None);
    add("van-chuyen", khac, "Vận chuyển, bốc xếp", "Nội thành, xe tải đến chân công trình", Unit::Goi, 1_500_000, z, (0, 0, 0), None);
    add("thao-do", khac, "Tháo dỡ, vận chuyển đồ cũ", "", Unit::Goi, 1_000_000, z, (0, 0, 0), None);
    for (id, c) in [("mat-da", 2_300_000), ("kinh-op", 700_000), ("van-chuyen", 1_200_000), ("thao-do", 800_000)] {
        let p = products.iter_mut().find(|p| p.id == id).unwrap();
        (p.cost_mode, p.manual_cost) = (CostMode::Manual, c);
    }
    for p in &mut products {
        if p.price == 0 && p.cost_mode == CostMode::Spec {
            p.price_mode = PriceMode::Cost;
        }
        p.elev = elevation(&p.id);
    }
    Library { book, products, combos: vec![] }
}

fn elevation(id: &str) -> i64 {
    match id {
        "bep-tren-khung" | "bep-tren-phao" | "bep-tren-vat" | "bep-cheo-tren" | "bep-tren-may" | "bep-tren-kinh" => 1_450,
        "ruou-am" => 500,
        "ke-am" => 900,
        "bep-tren" | "bep-tren-acr" | "bep-goc-tren" | "cab-nang" | "cab-kinh" => 1_450,
        "bep-kt" => 2_250,
        "kinh-op" => 850,
        "ke-treo" => 1_400,
        "tu-lavabo" | "tu-lavabo-lam" | "tu-lavabo-doi" => 300,
        "tu-guong" | "tu-guong-led" => 1_300,
        _ => 0,
    }
}

/// Vật tư và mẫu thêm ở bản 3 (cánh lùa, tủ góc, trần giật cấp).
const V3_HW: [&str; 4] = [crate::edit::CORNER_HINGE, "lua-pt", "lua-gc", "ray-lua"];
const V3_PRODUCTS: [&str; 6] = ["tu-ao-lua", "bep-goc-duoi", "bep-goc-tren", "tu-ao-goc", "tran-gc", "led-tran"];
/// Mẫu thêm ở bản 4 (tủ chia khoang).
const V4_PRODUCTS: [&str; 8] = ["cab-keo", "cab-canh", "cab-chau", "cab-bep", "cab-lo", "cab-nang", "cab-kinh", "tu-ao-khoang"];

/// Vật tư và mẫu thêm ở bản 6 (kiểu cánh, tay nắm, tủ rượu, đầu tủ bo).
const V6_BOARDS: [&str; 5] = ["son18", "ven18", "kinh5", "may", "guong"];
const V6_HW: [&str; 8] = ["tn-num", "tn-dai", "tn-am", "tn-mep", "tn-gola", "nut-nhan", "treo-ly", "bl-45"];
const V6_PRODUCTS: [&str; 27] = [
    "bep-duoi-khung", "bep-tren-khung", "bep-duoi-phao", "bep-tren-phao", "bep-duoi-gola", "bep-tren-vat", "tu-ao-khung", "tu-ao-phao", "tu-ao-lam", "tu-ao-may", "tu-ao-guong", "tu-ao-cheo",
    "bep-cheo-tren", "tu-goc-kinh", "ke-goc-bo", "ke-goc-vat", "tu-ao-bo", "bep-bo", "ruou-noi", "ruou-am", "ruou-quay", "ruou-vom", "ke-am", "ke-tv-lam", "tu-giay-lasach", "tab-soi", "vach-lam",
];

/// Mẫu thêm ở bản 7 (gạch lát nền để tách riêng với sàn gỗ khi chọn nền gạch trong 3D).
const V7_PRODUCTS: [&str; 1] = ["san-gach"];

/// Mẫu thêm ở bản 8 (đủ các phong cách bếp, tủ áo kính LED, âm tường, đảo phụ kiện, tủ giày ghế sảnh, lavabo lam sóng, tủ cầu thang).
const V8_PRODUCTS: [&str; 10] = [
    "bep-duoi-may", "bep-tren-may", "bep-tren-kinh", "dao-bep-lam", "tu-ao-kinh",
    "tu-ao-am", "dao-ao", "tu-giay-ghe", "tu-lavabo-lam", "tu-cau-thang",
];

/// Mẫu thêm ở bản 10 (tủ bao tủ lạnh, khoang chờ máy rửa bát, tủ cột giặt sấy, tủ lavabo đôi, tủ gương LED).
const V10_PRODUCTS: [&str; 6] = [
    "tu-tu-lanh", "tu-tu-lanh-nho", "cab-mrb", "tu-may-giat", "tu-lavabo-doi", "tu-guong-led",
];

/// Vật tư phụ còn lại (keo, vít, silicon) khi ốc, chốt đã tính riêng.
const AUX_LEFT: i64 = 6_000;

/// Bảng giá lập từ bản `from`: thêm vật tư và mẫu mới của các bản sau, không đụng tới giá
/// và sản phẩm xưởng đã sửa hay đã xoá. Mẫu cần vật tư xưởng đã xoá thì bỏ qua.
pub fn upgrade(l: &mut Library, from: i64) {
    let new = library();
    if from < 3 {
        for h in new.book.hardware.iter().filter(|h| V3_HW.contains(&h.id.as_str())) {
            if l.book.hw(&h.id).is_none() {
                l.book.hardware.push(h.clone());
            }
        }
    }
    // Công tắc tính ốc, chốt vào giá vốn để tắt: tiền của xưởng đang dùng không tự đổi.
    if from < 5 {
        use crate::joinery::{CAM, DOWEL, PIN, SCREW};
        for h in new.book.hardware.iter().filter(|h| [CAM, DOWEL, SCREW, PIN].contains(&h.id.as_str())) {
            if l.book.hw(&h.id).is_none() {
                l.book.hardware.push(h.clone());
            }
        }
    }
    if from < 6 {
        for b in new.book.boards.iter().filter(|b| V6_BOARDS.contains(&b.id.as_str())) {
            if l.book.board(&b.id).is_none() {
                l.book.boards.push(b.clone());
            }
        }
        for h in new.book.hardware.iter().filter(|h| V6_HW.contains(&h.id.as_str())) {
            if l.book.hw(&h.id).is_none() {
                l.book.hardware.push(h.clone());
            }
        }
    }
    if from < 7 {
        for b in &mut l.book.boards {
            if let Some(ref_b) = new.book.board(&b.id) {
                if b.default_edge.is_empty() {
                    b.default_edge = ref_b.default_edge.clone();
                }
                if b.surface.is_none() {
                    b.surface = ref_b.surface;
                }
            }
        }
        if l.book.colors.is_empty() {
            l.book.colors = default_colors();
        }
    }
    if from < 9 {
        // Bổ sung 3 mã nẹp khổ lớn 45mm (ván đôi) và liên kết wide_id cho nẹp đơn.
        for ref_e in &new.book.edges {
            match l.book.edges.iter_mut().find(|e| e.id == ref_e.id) {
                Some(e) => {
                    if e.width == 21 && ref_e.width != 21 {
                        e.width = ref_e.width;
                    }
                    if e.wide_id.is_empty() && !ref_e.wide_id.is_empty() {
                        e.wide_id = ref_e.wide_id.clone();
                    }
                }
                None if ref_e.width >= 35 => l.book.edges.push(ref_e.clone()),
                None => {}
            }
        }
        // Bật khoang đàn hồi / tự chia ngăn cho các mẫu combo chưa chỉnh tay.
        for id in ["tu-ao-khoang", "tu-ao-bo", "bep-bo", "bep-tren-kinh", "tu-ao-kinh", "dao-ao", "tu-giay-ghe", "tu-cau-thang"] {
            if let (Some(q), Some(ref_p)) = (l.products.iter_mut().find(|p| p.id == id), new.products.iter().find(|p| p.id == id)) {
                if q.spec.cabins.len() == ref_p.spec.cabins.len() {
                    for (c, rc) in q.spec.cabins.iter_mut().zip(&ref_p.spec.cabins) {
                        if rc.repeat {
                            c.repeat = true;
                        }
                    }
                } else if id == "bep-tren-kinh" && q.spec.cabins.len() == 3 && q.spec.cabins.iter().all(|c| c.w == 0 && c.zones.len() == 1 && c.zones[0].led) {
                    q.spec.cabins.clear();
                    q.spec.shelves = 2;
                    q.spec.led = true;
                } else if id == "dao-ao" && q.spec.cabins.is_empty() && q.spec.modules == 2 {
                    q.spec.modules = 0;
                    q.spec.cabins = ref_p.spec.cabins.clone();
                }
                if id == "tu-cau-thang" && q.spec.modules == 1 && q.spec.cabins.is_empty() {
                    q.spec.modules = 0;
                }
            }
        }
    }
    for p in new.products {
        if from >= 2
            && !(from < 10 && V10_PRODUCTS.contains(&p.id.as_str()))
            && !(from < 8 && V8_PRODUCTS.contains(&p.id.as_str()))
            && !(from < 7 && V7_PRODUCTS.contains(&p.id.as_str()))
            && !(from < 6 && V6_PRODUCTS.contains(&p.id.as_str()))
            && !(from < 3 && V3_PRODUCTS.contains(&p.id.as_str()))
            && !(from < 4 && V4_PRODUCTS.contains(&p.id.as_str()))
        {
            continue;
        }
        match l.products.iter_mut().find(|q| q.id == p.id) {
            Some(q) => {
                if q.elev == 0 {
                    q.elev = p.elev;
                }
                // Giường và bàn mẫu cũ khai chi tiết cố định; nếu chưa ai sửa thì chuyển sang kiểu tự co giãn.
                let sizes: i64 = q.spec.parts.iter().map(|x| x.l * x.w * x.qty).sum();
                if q.spec.shape == Shape::Free && [("giuong", 7_018_000), ("ban", 2_727_700)].contains(&(q.id.as_str(), sizes)) {
                    q.spec.shape = p.spec.shape;
                    q.spec.parts.clear();
                }
            }
            None => {
                let s = &p.spec;
                let known = p.cost_mode != CostMode::Spec
                    || ([&s.carcass, &s.front, &s.back].into_iter().chain(s.zones().map(|z| &z.front)).all(|b| b.is_empty() || l.book.board(b).is_some())
                        && (!s.has_lift() || l.book.hw(&l.book.bindings.lift).is_some())
                        && [&s.edge, &s.front_edge].iter().all(|e| l.book.edge(e).is_some())
                        && [&s.hinge, &s.slide, &s.handle, &s.leg, &s.slider, &s.track].iter().all(|h| h.is_empty() || l.book.hw(h).is_some())
                        && s.extras.iter().all(|e| l.book.hw(&e.hw).is_some()));
                // Chỉ thêm mẫu mới của thư viện 3D (chưa có đơn giá); mẫu cũ thiếu là do xưởng đã xoá.
                if known && p.price == 0 {
                    l.products.push(p);
                }
            }
        }
    }
}

pub fn settings() -> Settings {
    let pay = |label: &str, pct| Payment { label: label.into(), pct };
    Settings {
        company: Company {
            name: "Nội Thất Châu Giang".into(),
            address: "Tầng 4, Số 28 Quảng An, Tây Hồ, Hà Nội".into(),
            phone: "0912 345 678".into(),
            email: "studio@chaugianginterior.vn".into(),
            ..Company::default()
        },
        prefix: "BG".into(),
        valid_days: 15,
        vat_standard: dec!(10),
        vat_reduced: dec!(8),
        vat_reduced_until: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        payments: vec![
            pay("Tạm ứng khi ký hợp đồng", dec!(40)),
            pay("Khi hàng về đến công trình", dec!(50)),
            pay("Sau khi nghiệm thu bàn giao", dec!(10)),
        ],
        terms: "Khối lượng thanh toán theo kích thước thực tế nghiệm thu.\n\
                Thời gian sản xuất và lắp đặt: 20–25 ngày kể từ ngày nhận tạm ứng và chốt bản vẽ.\n\
                Bảo hành 24 tháng với sản phẩm gỗ; phụ kiện bảo hành theo nhà sản xuất.\n\
                Giá chưa gồm thiết bị bếp, thiết bị điện, nệm và các hạng mục không nêu trong báo giá."
            .into(),
        lan: false,
        password_hash: String::new(),
        auto_update: true,
        gemini_api_key: String::new(),
        gemini_image_model: String::new(),
        ai33_api_key: String::new(),
        ai33_resolution: "2K".into(),
        ai33_output_format: "webp".into(),
    }
}

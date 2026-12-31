//! Dữ liệu khởi tạo. Đơn giá là GIÁ MẪU để chạy thử, xưởng phải thay bằng giá
//! nhập thực tế (xem README, mục "Nguồn của giá mẫu").

use crate::cabin::{Cabin, DishRack, End, EndFinish, HoodStyle, Zone, ZoneKind};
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

/// Danh mục màu khởi tạo: toàn bộ bộ màu 4 hãng (An Cường, Minh Long, Mộc Phát, Ba Thanh) từ `catalog.json`.
pub fn default_colors() -> Vec<BoardColor> {
    crate::catalog::default_colors()
}

struct V12Sample {
    id: &'static str,
    sku: &'static str,
    name: &'static str,
    brand: &'static str,
    group: &'static str,
    hex: &'static str,
    pattern: &'static str,
    board: &'static str,
    edge: &'static str,
    price: i64,
    edge_price: i64,
    grain: Option<bool>,
}

const V12_SAMPLES: &[V12Sample] = &[
    V12Sample { id: "ac-388ev",  sku: "MS 388 EV", name: "Sồi tự nhiên",       brand: "An Cường",  group: "Mã màu hãng", hex: "#c8a06c", pattern: "go",   board: "mdf17v", edge: "pvc1", price: 740_000,   edge_price: 3_000, grain: Some(true)  },
    V12Sample { id: "ac-440rl",  sku: "MS 440 RL", name: "Óc chó đậm",         brand: "An Cường",  group: "Mã màu hãng", hex: "#5a3c2b", pattern: "go",   board: "mdf17v", edge: "pvc1", price: 760_000,   edge_price: 3_000, grain: Some(true)  },
    V12Sample { id: "ac-101sh",  sku: "MS 101 SH", name: "Trắng sứ",           brand: "An Cường",  group: "Mã màu hãng", hex: "#f5f4f0", pattern: "",     board: "mdf17t", edge: "pvc1", price: 640_000,   edge_price: 2_500, grain: Some(false) },
    V12Sample { id: "ac-parc01", sku: "PARC 01",   name: "Acrylic trắng bóng", brand: "An Cường",  group: "Mã màu hãng", hex: "#f7f7f5", pattern: "",     board: "acr18",  edge: "acr",  price: 2_050_000, edge_price: 9_500, grain: Some(false) },
    V12Sample { id: "ac-lk4451", sku: "LK 4451 A", name: "Laminate sồi sáng",  brand: "An Cường",  group: "Mã màu hãng", hex: "#cfa978", pattern: "goth", board: "lam18",  edge: "lam",  price: 1_380_000, edge_price: 6_500, grain: Some(true)  },
    V12Sample { id: "ml-202sh",  sku: "ML 202",    name: "Trắng ấm",           brand: "Minh Long", group: "Mã màu hãng", hex: "#ece6da", pattern: "",     board: "mdf17t", edge: "pvc1", price: 610_000,   edge_price: 2_500, grain: Some(false) },
];

fn is_unmodified_legacy(c: &BoardColor, def_name: &str, def_hex: &str, def_pat: &str, def_grp: &str) -> bool {
    let def_grain = if matches!(def_pat, "go" | "goth") { Some(true) } else { None };
    c.price == 0
        && c.edge_price == 0
        && c.board.is_empty()
        && c.edge.is_empty()
        && c.sku.is_empty()
        && c.brand.is_empty()
        && c.name == def_name
        && c.hex.eq_ignore_ascii_case(def_hex)
        && c.pattern == def_pat
        && c.group == def_grp
        && c.grain == def_grain
        && c.surface.is_empty()
        && c.subline.is_empty()
        && c.finish.is_empty()
        && c.tex.is_empty()
        && c.tex_aspect == 0
}

fn is_unmodified_v12_sample(c: &BoardColor, s: &V12Sample) -> bool {
    c.sku == s.sku
        && c.name == s.name
        && c.brand == s.brand
        && c.group == s.group
        && c.hex.eq_ignore_ascii_case(s.hex)
        && c.pattern == s.pattern
        && c.board == s.board
        && c.edge == s.edge
        && c.price == s.price
        && c.edge_price == s.edge_price
        && c.grain == s.grain
        && c.surface.is_empty()
        && c.subline.is_empty()
        && c.finish.is_empty()
        && c.tex.is_empty()
        && c.tex_aspect == 0
}

fn upgrade_colors_v13(existing: &mut Vec<BoardColor>, m1_list: Vec<BoardColor>) {
    use std::collections::{HashMap, HashSet};
    let legacy_map: HashMap<&str, (&str, &str, &str, &str)> = crate::scene::FINISHES
        .iter()
        .map(|&(id, name, hex, pat, grp)| (id, (name, hex, pat, grp)))
        .collect();
    let sample_map: HashMap<&str, &V12Sample> = V12_SAMPLES.iter().map(|s| (s.id, s)).collect();
    let m1_map: HashMap<&str, usize> = m1_list
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.as_str(), i))
        .collect();

    let mut seen_custom: HashSet<String> = HashSet::new();
    let mut kept_custom: Vec<BoardColor> = Vec::new();
    let mut upgraded_m1: HashMap<String, (BoardColor, bool)> = HashMap::new();

    for mut c in std::mem::take(existing) {
        if let Some(&idx) = m1_map.get(c.id.as_str()) {
            // Case C: mã đã có trong danh mục hãng mới (bao gồm 6 mã mẫu v7–v12).
            if matches!(upgraded_m1.get(c.id.as_str()), Some(&(_, true))) {
                continue;
            }
            let m1 = &m1_list[idx];
            let maybe_sample = sample_map.get(c.id.as_str()).copied();
            let is_v12_sample = maybe_sample.is_some_and(|s| is_unmodified_v12_sample(&c, s));
            let updated = if is_v12_sample {
                m1.clone()
            } else if &c == m1 {
                c
            } else {
                if c.surface.is_empty() {
                    c.surface = m1.surface.clone();
                }
                if c.subline.is_empty() {
                    c.subline = m1.subline.clone();
                }
                if c.finish.is_empty() {
                    c.finish = m1.finish.clone();
                }
                if c.tex.is_empty() {
                    if !m1.tex.is_empty() && c.pattern == m1.pattern {
                        c.tex = m1.tex.clone();
                        c.tex_aspect = m1.tex_aspect;
                    } else {
                        c.tex_aspect = 0;
                    }
                } else if c.tex == m1.tex {
                    c.tex_aspect = m1.tex_aspect;
                }
                if c.group.is_empty() {
                    c.group = m1.group.clone();
                }
                if c.hex.eq_ignore_ascii_case(&m1.hex) {
                    c.hex = m1.hex.clone();
                }
                if let Some(s) = maybe_sample {
                    if c.hex.eq_ignore_ascii_case(s.hex) {
                        c.hex = m1.hex.clone();
                    }
                    if c.sku == s.sku {
                        c.sku = m1.sku.clone();
                    }
                    if c.name == s.name {
                        c.name = m1.name.clone();
                    }
                    if c.group == s.group {
                        c.group = m1.group.clone();
                    }
                }
                c
            };
            let updated_is_custom = &updated != m1;
            if upgraded_m1.contains_key(updated.id.as_str()) && !updated_is_custom {
                continue;
            }
            upgraded_m1.insert(updated.id.clone(), (updated, updated_is_custom));
        } else if let Some(&(def_name, def_hex, def_pat, def_grp)) = legacy_map.get(c.id.as_str()) {
            if is_unmodified_legacy(&c, def_name, def_hex, def_pat, def_grp) {
                // Case A: màu chung cũ chưa từng sửa -> loại bỏ (ánh xạ ngầm qua legacy_alias).
                // Không đánh dấu seen_custom để không bỏ sót bản sao cùng ID đã được xưởng sửa.
            } else if seen_custom.insert(c.id.clone()) {
                // Case B: màu chung cũ xưởng đã sửa giá/tên/mã riêng -> giữ nguyên (bản sửa đầu tiên thắng).
                kept_custom.push(c);
            }
        } else if seen_custom.insert(c.id.clone()) {
            // Case D: mã màu tự thêm của xưởng -> giữ nguyên (bản đầu tiên thắng).
            kept_custom.push(c);
        }
    }

    let mut out = Vec::with_capacity(kept_custom.len() + m1_list.len());
    out.extend(kept_custom);
    for m1 in m1_list {
        if let Some((custom_m1, _)) = upgraded_m1.remove(&m1.id) {
            out.push(custom_m1);
        } else {
            out.push(m1);
        }
    }
    *existing = out;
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
            board("pvc-da", "Tấm PVC vân đá / đá nhân tạo mỏng ốp vách (theo m²)", 8, 480_000, false, true, "", S::Other),
            board("lam-song", "Lam sóng gỗ / nhựa phủ film ốp tường (theo m²)", 8, 420_000, true, true, "", S::Other),
            board("boc-ni", "Tấm ốp bọc nỉ / da mút cao cấp (theo m²)", 30, 950_000, false, true, "", S::Other),
            board("kinh-soc", "Gương thủy trà / kính sọc cường lực 5mm (theo m²)", 5, 680_000, false, true, "", S::Glass),
            board("mdf-cnc", "Tấm MDF 18mm cắt hoa văn CNC + sơn hoàn thiện (theo m²)", 18, 1_350_000, false, true, "", S::Paint),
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
            hw("tay-nang-blum", "Tay nâng cánh gập đôi Blum Aventos HF", HwKind::Other, "bộ", 3_150_000),
            hw("tay-nang-blum-hk", "Tay nâng 1 cánh Blum Aventos HK-top", HwKind::Other, "bộ", 2_350_000),
            hw("bat-treo", "Bát treo tủ bếp trên", HwKind::Other, "bộ", 35_000),
            hw("gia-bat", "Giá bát đĩa inox 304 cố định", HwKind::Other, "bộ", 850_000),
            hw("gia-bat-nh", "Giá bát nâng hạ 2 tầng inox 304 (có giỏ đũa, khay nước)", HwKind::Other, "bộ", 3_200_000),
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
            hw("nep-inox", "Nẹp chữ T / U inox mạ PVD (vàng / đen)", HwKind::Other, "m", 85_000),
            hw("phao-chi", "Phào chỉ PU / PS tân cổ điển ốp tường", HwKind::Other, "m", 75_000),
            hw("khung-xuong", "Hệ khung xương đỡ vách + keo dán chuyên dụng", HwKind::Other, "m²", 120_000),
            hw("bl-am", "Bản lề âm 3D cửa giấu khuôn (tải nặng)", HwKind::Hinge, "cái", 280_000),
            hw("khoa-cua", "Khóa từ tay gạt cửa ẩn cao cấp", HwKind::Other, "bộ", 650_000),
            hw("truc-chi", "Tranh Trúc Chỉ tròn có đèn LED hắt sáng", HwKind::Other, "bộ", 1_850_000),
            hw("chan-khoi", "Tấm chống ám khói trần hoa văn CNC", HwKind::Other, "bộ", 380_000),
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
    add("tu-ao-guong", ngu, "Tủ quần áo cánh lùa gương", MEL, Unit::M2, 0, dec!(1), (1800, 650, 2400), Some(&Spec { leaves: vec![Leaf { style: Some(K::Mirror), pull: None, pull_pos: None }], ..sliding(&wardrobe) }));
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
    // Mẫu mở rộng bản 11: 12 kiểu vách ốp tường / vách ngăn + 3 kiểu bàn thờ / tủ thờ chuẩn thước Lỗ Ban.
    let vach_g = "Vách ốp & ngăn";
    let wall_spec = |ws: WallStyle, front: &str, led: bool, plinth: i64| Spec {
        shape: Shape::Wall,
        wall_style: ws,
        front: front.into(),
        carcass: "mdf17t".into(),
        back: if ws == WallStyle::DividerCnc { "mdf9".into() } else { String::new() },
        edge: "pvc1".into(),
        front_edge: "pvc1".into(),
        led,
        plinth,
        ..base.clone()
    };
    add("vach-tv-da", vach_g, "Vách TV đá vân mây + lam sóng LED", "Khung xương đỡ vách; mảng PVC vân đá ốp giữa; 2 cánh lam sóng gỗ 2 bên; nẹp chỉ inox vàng PVD & LED hắt", Unit::M2, 0, dec!(1), (3200, 60, 2700), Some(&wall_spec(WallStyle::TvMarble, "mdf17v", true, 0)));
    add("vach-lam-inox", vach_g, "Vách lam sóng toàn khổ + nẹp inox", "Hệ lam sóng ốp tường toàn khổ trên khung xương; chia nhịp nẹp chỉ inox mạ PVD vàng & LED viền", Unit::M2, 0, dec!(1), (2400, 45, 2700), Some(&wall_spec(WallStyle::FullSlats, "mdf17v", true, 0)));
    add("vach-ron-am", vach_g, "Vách phẳng ghép khổ lớn chạy ron đen", "Tấm MDF chống ẩm 17mm phủ Melamine dán cạnh 4 mặt; ghép khối chạy nẹp ron âm đen trên khung xương", Unit::M2, 0, dec!(1), (3000, 45, 2700), Some(&wall_spec(WallStyle::ShadowGap, "mdf17v", false, 0)));
    add("vach-dau-giuong", vach_g, "Vách đầu giường bọc nỉ / da + chỉ đồng", "Mảng ốp bọc nỉ/da mút chia ô đầu giường kèm nẹp chỉ đồng PVD; vách gỗ MDF 17mm bên trên & đèn LED hắt", Unit::M2, 0, dec!(1), (3000, 65, 2700), Some(&wall_spec(WallStyle::Headboard, "mdf17v", true, 1150)));
    add("vach-phao-chi", vach_g, "Vách phào chỉ tân cổ điển", "Tấm nền MDF 18mm sơn bệt 2K; hệ phào chỉ PU/PS chia ô cân đối kèm phào chân, phào phân tầng & phào trần", Unit::M2, 0, dec!(1), (3000, 45, 2700), Some(&wall_spec(WallStyle::Wainscot, "son18", false, 900)));
    add("vach-bo-cong", vach_g, "Vách rãnh sáo bo cong Japandi + LED", "Mảng nền MDF 18mm sơn bệt 2K kết hợp lam sóng rãnh sáo 2 bên; viền vòm giật cấp bo cong hắt LED ấm", Unit::M2, 0, dec!(1), (2800, 65, 2700), Some(&wall_spec(WallStyle::FlutedArch, "son18", true, 0)));
    add("vach-kinh-nhom", vach_g, "Vách gương thủy trà & kính sọc khung nhôm", "Gương thủy trà / kính sọc cường lực 5mm chia ô khung nẹp nhôm đen phối mảng gỗ MDF 17mm & LED hắt", Unit::M2, 0, dec!(1), (2400, 45, 2700), Some(&wall_spec(WallStyle::MirrorGlass, "mdf17v", true, 0)));
    add("vach-giat-cap", vach_g, "Vách giật cấp 3D + hốc kệ LED", "Vách ốp gỗ MDF 17mm giật cấp 3D kèm hệ hốc kệ trang trí 4 tầng tích hợp đèn LED thanh hắt từng đợt", Unit::M2, 0, dec!(1), (3000, 180, 2700), Some(&wall_spec(WallStyle::LayeredNiche, "mdf17v", true, 0)));
    add("vach-ngan-cnc", vach_g, "Vách ngăn nan gỗ + CNC + bệ tủ", "Hệ nan gỗ đứng kết hợp tấm hoa văn CNC MDF 18mm sơn hoàn thiện; bệ tủ dưới 2 ngăn kéo ray giảm chấn", Unit::M2, 0, dec!(1), (1600, 320, 2700), Some(&wall_spec(WallStyle::DividerCnc, "mdf17v", false, 480)));
    add("vach-be-tong", vach_g, "Vách bê tông / đá xám ghép gỗ + LED", "Tấm ốp vân bê tông / đá xám chạy ron âm đen phối mảng lam sóng gỗ ấm & khe LED hắt dọc", Unit::M2, 0, dec!(1), (3000, 55, 2700), Some(&wall_spec(WallStyle::ConcreteWood, "mdf17v", true, 0)));
    add("vach-cua-an", vach_g, "Vách ốp kết hợp cửa ẩn / giấu khuôn", "Vách ốp gỗ MDF 17mm chạy ron đồng bộ; cánh cửa ẩn dày đôi 34mm, khung bao giấu khuôn, 3 bản lề âm 3D & khóa từ", Unit::M2, 0, dec!(1), (2600, 65, 2700), Some(&wall_spec(WallStyle::HiddenDoor, "mdf17v", false, 0)));
    add("vach-tho", vach_g, "Vách thờ CNC + hậu ốp gỗ & tranh Trúc Chỉ", "Hậu ốp Veneer sồi sơn PU; 2 cánh vách hoa văn CNC & diềm chữ Vạn; tranh Trúc Chỉ tròn có đèn LED hắt sáng", Unit::M2, 0, dec!(1), (1600, 60, 2700), Some(&Spec { carcass: "mdf17v".into(), ..wall_spec(WallStyle::AltarWall, "ven18", true, 0) }));
    let tho_g = "Phòng thờ";
    let altar_base = Spec {
        shape: Shape::Altar,
        front: "ven18".into(),
        carcass: "mdf17v".into(),
        back: "mdf9".into(),
        edge: "pvc1".into(),
        front_edge: "pvc1".into(),
        hinge: "bl-pt".into(),
        slide: "ray-bi".into(),
        handle: "tn-num".into(),
        ..base.clone()
    };
    add("ban-tho-treo", tho_g, "Bàn thờ treo tường + tấm chống ám khói", "Gỗ Veneer sồi sơn PU, mặt dày đôi có tai cuốn; ngăn kéo rút mâm lễ ray giảm chấn; kèm bát treo & tấm chống ám khói CNC", Unit::Cai, 0, z, (890, 480, 340), Some(&Spec { altar_style: AltarStyle::Hanging, wall_mount: true, led: true, ..altar_base.clone() }));
    add("ban-tho-dung", tho_g, "Bàn thờ đứng hiện đại + bàn cơm lồng gọn", "Gỗ Veneer sồi sơn PU chuẩn thước Lỗ Ban; mặt dày đôi có tai cuốn, yếm CNC hoa văn, kèm bàn cơm lồng gọn kéo rút 3D", Unit::Cai, 0, z, (1270, 610, 1270), Some(&Spec { altar_style: AltarStyle::Standing, ..altar_base.clone() }));
    add("tu-tho", tho_g, "Tủ thờ kín có khay rút + ngăn kéo & cánh", "Gỗ Veneer sồi sơn PU chuẩn thước Lỗ Ban; khay bày mâm cơm rút, 2 ngăn kéo ray giảm chấn, khoang tủ cánh khung & 1 đợt", Unit::Cai, 0, z, (1270, 610, 1270), Some(&Spec { altar_style: AltarStyle::Cabinet, plinth: 100, style: K::Shaker, pull: P::Knob, ..altar_base }));
    // 6 mẫu tủ bếp trên khoang máy hút mùi (01–06), tự động bóc tách hộp che ống khói, đợt khoét, phào/LED & bát treo.
    let hood_spec = |base_s: &Spec, hood: HoodStyle, zone: Zone, led: bool| Spec {
        drawer_modules: 0,
        shelves: 0,
        led,
        cabins: vec![Cabin { hood, zones: vec![zone], ..Cabin::default() }],
        ..base_s.clone()
    };
    add("cab-hut-am-keo", le, "Tủ hút mùi âm tủ kéo rút", "Thùng MDF chống ẩm 17mm phủ Melamine; đáy thụt 56 mm lắp máy hút mùi kéo rút, hộp chữ U che ống khói Ø150 & đợt phụ gia vị (chưa gồm máy)", Unit::Cai, 0, z, (800, 350, 800), Some(&hood_spec(&Spec { pull: P::Push, ..upper.clone() }, HoodStyle::Telescopic, z0(Door, 0, 2), false)));
    add("cab-hut-am-kin", le, "Tủ hút mùi âm toàn phần cánh phủ", "Thùng MDF chống ẩm 17mm phủ Melamine; cánh phủ kín đồng mặt phẳng, khoét đáy lắp máy hút mùi âm & hộp che ống khói Ø150 (chưa gồm máy)", Unit::Cai, 0, z, (800, 350, 800), Some(&hood_spec(&Spec { pull: P::Push, ..upper.clone() }, HoodStyle::Integrated, z0(Door, 0, 2), false)));
    add("cab-hut-chu-t", le, "Tủ hút mùi chữ T áp tường + tủ trán", "Tủ trán che ống khói MDF chống ẩm 17mm cánh nâng tay nâng giảm chấn, chừa khoang thoáng lắp máy hút mùi chữ T áp tường (chưa gồm máy)", Unit::Cai, 0, z, (800, 350, 800), Some(&hood_spec(&Spec { pull: P::Push, ..upper.clone() }, HoodStyle::TWall, z0(Lift, 0, 1), false)));
    add("cab-hut-kinh-vat", le, "Tủ hút mùi kính vát nghiêng + hộp che ống", "Hộp tủ trán che ống khói cánh nâng giảm chấn, chừa khoảng thoáng cao cho máy hút mùi kính vát nghiêng / kính cong (chưa gồm máy)", Unit::Cai, 0, z, (800, 350, 800), Some(&hood_spec(&Spec { pull: P::Push, ..upper.clone() }, HoodStyle::SlantedGlass, z0(Lift, 0, 1), false)));
    add("cab-hut-co-dien", le, "Tủ hút mùi chụp ống khói Tân Cổ Điển", "Chụp ống khói giật cấp MDF 18mm sơn 2K soi phào cổ điển, 2 tay đỡ con sơn, phào chỉ PU đỉnh & khoét đáy giấu máy hút mùi âm (chưa gồm máy)", Unit::Cai, 0, z, (900, 400, 850), Some(&hood_spec(&paint(&upper, K::Classic, P::Knob), HoodStyle::MantelCanopy, z0(Door, 0, 1), false)));
    add("cab-hut-ke-led", le, "Tủ hút mùi giật cấp kệ gia vị hở LED", "Thùng MDF chống ẩm 17mm phủ Melamine; hốc kệ gia vị hở phía dưới tích hợp đèn LED thanh 3000K & khoang che ống khói phía trên (chưa gồm máy)", Unit::Cai, 0, z, (800, 350, 800), Some(&hood_spec(&Spec { pull: P::Push, ..upper.clone() }, HoodStyle::SpiceLed, z0(Door, 0, 2), true)));
    let dish_spec = |dish| Spec {
        cabins: vec![Cabin { dish, zones: vec![z0(Lift, 0, 1)], ..Cabin::default() }],
        ..upper.clone()
    };
    add("cab-gia-bat-blum", le, "Tủ giá bát 2 tầng nâng hạ (tay nâng Blum HF)", "Thùng MDF chống ẩm 17mm phủ Melamine; cánh gập đôi kèm sẵn bộ tay nâng Blum Aventos HF và giá bát đĩa 2 tầng nâng hạ inox 304 (có giỏ đũa, khay hứng nước)", Unit::Cai, 0, z, (800, 350, 800), Some(&dish_spec(DishRack::PullDownBlumHf)));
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
        "cab-hut-am-keo" | "cab-hut-am-kin" | "cab-hut-chu-t" | "cab-hut-kinh-vat" | "cab-hut-co-dien" | "cab-hut-ke-led" | "cab-gia-bat-blum" => 1_450,
        "ruou-am" => 500,
        "ke-am" => 900,
        "bep-tren" | "bep-tren-acr" | "bep-goc-tren" | "cab-nang" | "cab-kinh" => 1_450,
        "bep-kt" => 2_250,
        "kinh-op" => 850,
        "ke-treo" => 1_400,
        "tu-lavabo" | "tu-lavabo-lam" | "tu-lavabo-doi" => 300,
        "tu-guong" | "tu-guong-led" => 1_300,
        "ban-tho-treo" => 1_950,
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

/// Vật tư và mẫu thêm ở bản 11 (12 kiểu vách ốp/vách ngăn + 3 kiểu bàn thờ/tủ thờ + 6 kiểu tủ khoang máy hút mùi).
const V11_BOARDS: [&str; 5] = ["pvc-da", "lam-song", "boc-ni", "kinh-soc", "mdf-cnc"];
const V11_HW: [&str; 7] = ["nep-inox", "phao-chi", "khung-xuong", "bl-am", "khoa-cua", "truc-chi", "chan-khoi"];
const V11_PRODUCTS: [&str; 21] = [
    "vach-tv-da", "vach-lam-inox", "vach-ron-am", "vach-dau-giuong", "vach-phao-chi", "vach-bo-cong",
    "vach-kinh-nhom", "vach-giat-cap", "vach-ngan-cnc", "vach-be-tong", "vach-cua-an", "vach-tho",
    "ban-tho-treo", "ban-tho-dung", "tu-tho",
    "cab-hut-am-keo", "cab-hut-am-kin", "cab-hut-chu-t", "cab-hut-kinh-vat", "cab-hut-co-dien", "cab-hut-ke-led",
];
/// Vật tư và mẫu thêm ở bản 12 (tay nâng Blum Aventos HF/HK + tủ khoang giá bát 2 tầng nâng hạ).
const V12_HW: [&str; 2] = ["tay-nang-blum", "tay-nang-blum-hk"];
const V12_PRODUCTS: [&str; 1] = ["cab-gia-bat-blum"];

/// Vật tư phụ còn lại (keo, vít, silicon) khi ốc, chốt đã tính riêng.
const AUX_LEFT: i64 = 6_000;

/// Bảng giá lập từ bản `from`: thêm vật tư và mẫu mới của các bản sau, không đụng tới giá
/// và sản phẩm xưởng đã sửa hay đã xoá. Mẫu cần vật tư xưởng đã xoá thì bỏ qua.
pub fn upgrade(l: &mut Library, from: i64) {
    if from >= crate::store::LIBRARY_VERSION {
        return;
    }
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
    if from < 11 {
        for b in new.book.boards.iter().filter(|b| V11_BOARDS.contains(&b.id.as_str())) {
            if l.book.board(&b.id).is_none() {
                l.book.boards.push(b.clone());
            }
        }
        for h in new.book.hardware.iter().filter(|h| V11_HW.contains(&h.id.as_str())) {
            if l.book.hw(&h.id).is_none() {
                l.book.hardware.push(h.clone());
            }
        }
    }
    if from < 12 {
        for h in new.book.hardware.iter().filter(|h| V12_HW.contains(&h.id.as_str())) {
            if l.book.hw(&h.id).is_none() {
                l.book.hardware.push(h.clone());
            }
        }
    }
    if from < 13 {
        upgrade_colors_v13(&mut l.book.colors, new.book.colors);
    }
    for p in new.products {
        if from >= 2
            && !(from < 12 && V12_PRODUCTS.contains(&p.id.as_str()))
            && !(from < 11 && V11_PRODUCTS.contains(&p.id.as_str()))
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

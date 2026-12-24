//! Dữ liệu khởi tạo. Đơn giá là GIÁ MẪU để chạy thử, xưởng phải thay bằng giá
//! nhập thực tế (xem README, mục "Nguồn của giá mẫu").

use crate::model::*;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

#[allow(clippy::too_many_arguments)]
fn board(id: &str, name: &str, thickness: i64, price: i64, grain: bool, by_area: bool) -> Board {
    Board { id: id.into(), name: name.into(), thickness, sheet_l: 2440, sheet_w: 1220, price, grain, by_area }
}

fn hw(id: &str, name: &str, kind: HwKind, unit: &str, price: i64) -> Hardware {
    Hardware { id: id.into(), name: name.into(), kind, unit: unit.into(), price }
}

pub fn library() -> Library {
    let edge = |id: &str, name: &str, price| Edge { id: id.into(), name: name.into(), price };
    let book = PriceBook {
        boards: vec![
            board("mdf17t", "MDF chống ẩm 17mm phủ Melamine trơn/trắng", 17, 600_000, false, false),
            board("mdf17v", "MDF chống ẩm 17mm phủ Melamine vân gỗ", 17, 680_000, true, false),
            board("mfc18", "MFC chống ẩm 18mm phủ Melamine", 18, 520_000, true, false),
            board("ply17", "Plywood 17mm phủ Melamine", 17, 950_000, true, false),
            board("lam18", "MDF chống ẩm 18mm phủ Laminate", 18, 1_250_000, true, false),
            board("acr18", "MDF chống ẩm 18mm phủ Acrylic bóng gương", 18, 1_900_000, false, false),
            board("mdf9", "MDF chống ẩm 9mm phủ Melamine (hậu, đáy ngăn kéo)", 9, 430_000, false, false),
            board("kinh", "Cánh kính cường lực khung nhôm (đặt theo m²)", 20, 1_900_000, false, true),
        ],
        edges: vec![
            edge("pvc1", "Nẹp PVC 1mm", 2_500),
            edge("lam", "Nẹp Laminate / ABS 1mm", 6_000),
            edge("acr", "Nẹp Acrylic 2 màu", 9_000),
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
            hw("dat-giuong", "Bộ khung sắt + nan đỡ nệm", HwKind::Other, "bộ", 900_000),
        ],
        rates: Rates::default(),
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
    let part = |name: &str, b: &str, l, w, qty, edge_l, edge_w| CustomPart { name: name.into(), board: b.into(), l, w, qty, edge_l, edge_w };

    let lower = Spec { drawer_modules: 1, top_rails: true, plinth: 100, leg: "chan".into(), ..base.clone() };
    let upper = Spec { extras: vec![extra("bat-treo", 4)], ..base.clone() };
    let wardrobe = Spec { shelves: 2, plinth: 80, inner_drawers: 2, extras: vec![extra("treo-ao", 2)], ..base.clone() };
    let shelf = Spec { front: String::new(), shelves: 5, plinth: 60, ..base.clone() };
    let tv = Spec { drawer_modules: 1, drawers_per_module: 1, open_modules: 1, shelves: 0, ..base.clone() };
    let shoe = Spec { shelves: 5, plinth: 80, ..base.clone() };
    let flat = Spec { shape: Shape::Flat, ..base.clone() };
    let bed = Spec {
        shape: Shape::Free,
        parts: vec![
            part("Đầu giường", "mdf17v", 1000, 850, 2, 2, 2),
            part("Vai giường", "mdf17v", 2000, 300, 2, 2, 2),
            part("Đuôi giường", "mdf17v", 1640, 300, 1, 2, 2),
            part("Thanh đỡ giữa", "mdf17t", 1960, 250, 1, 1, 0),
            part("Giát phản", "mdf17t", 1960, 800, 2, 0, 0),
        ],
        extras: vec![extra("dat-giuong", 1)],
        ..base.clone()
    };
    let desk = Spec {
        shape: Shape::Free,
        parts: vec![
            part("Mặt bàn", "mdf17v", 1200, 600, 2, 2, 2),
            part("Chân hồi", "mdf17v", 733, 600, 2, 2, 2),
            part("Yếm bàn", "mdf17v", 1166, 350, 1, 2, 2),
        ],
        ..base.clone()
    };

    let mut products = Vec::new();
    let mut add = |id: &str, group: &str, name: &str, desc: &str, unit, price, min_qty: Decimal, (w, d, h), spec: Option<&Spec>| {
        products.push(Product {
            id: id.into(), group: group.into(), name: name.into(), desc: desc.into(), unit, price, min_qty, w, d, h,
            price_mode: PriceMode::List,
            cost_mode: if spec.is_some() { CostMode::Spec } else { CostMode::None },
            manual_cost: 0,
            spec: spec.cloned().unwrap_or_default(),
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
    let khac = "Thuê ngoài & dịch vụ";
    add("mat-da", khac, "Mặt đá bếp", "Đá nhân tạo gốc thạch anh, gồm khoét chậu và bếp", Unit::Md, 3_200_000, dec!(1), (3000, 600, 0), None);
    add("kinh-op", khac, "Kính ốp bếp", "Kính cường lực 8mm sơn màu", Unit::M2, 950_000, dec!(1), (3000, 0, 600), None);
    add("van-chuyen", khac, "Vận chuyển, bốc xếp", "Nội thành, xe tải đến chân công trình", Unit::Goi, 1_500_000, z, (0, 0, 0), None);
    add("thao-do", khac, "Tháo dỡ, vận chuyển đồ cũ", "", Unit::Goi, 1_000_000, z, (0, 0, 0), None);
    for (id, c) in [("mat-da", 2_300_000), ("kinh-op", 700_000), ("van-chuyen", 1_200_000), ("thao-do", 800_000)] {
        let p = products.iter_mut().find(|p| p.id == id).unwrap();
        (p.cost_mode, p.manual_cost) = (CostMode::Manual, c);
    }
    Library { book, products }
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
    }
}

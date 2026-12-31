//! Thư viện 6 gói Phong cách áp nhanh và 15 bộ Combo nội thất đa khối (Tủ bếp, Tủ quần áo, Phòng khách & Sảnh).
//! Khi đặt một Combo vào bản vẽ 3D, mỗi thành phần trở thành một `Object` độc lập để tuỳ biến linh hoạt.

use crate::{calc, catalog, design, edit, model::*, money::fmt_money, scene, style::*};
use serde_json::{Value, json};

/// Chọn mã ván ưu tiên nếu còn trong bảng giá; không có thì lùi về mã dự phòng.
fn pick_board(book: &PriceBook, prefs: &[&str]) -> String {
    for id in prefs {
        if book.board(id).is_some() {
            return (*id).to_string();
        }
    }
    book.boards.iter().find(|b| !b.by_area).map(|b| b.id.clone()).unwrap_or_default()
}

fn pick_edge(book: &PriceBook, board_id: &str, prefs: &[&str]) -> String {
    for id in prefs {
        if book.edge(id).is_some() {
            return (*id).to_string();
        }
    }
    if let Some(b) = book.board(board_id) && !b.default_edge.is_empty() && book.edge(&b.default_edge).is_some() {
        return b.default_edge.clone();
    }
    book.edges.first().map(|e| e.id.clone()).unwrap_or_default()
}

fn pick_color(book: &PriceBook, prefs: &[&str]) -> String {
    for id in prefs {
        if let Some(c) = book.color(id) {
            return c.id.clone();
        }
    }
    if let Some(first) = book.colors.first() {
        return first.id.clone();
    }
    prefs
        .first()
        .copied()
        .filter(|id| !id.is_empty())
        .unwrap_or(catalog::DEFAULT_WOOD_ID)
        .to_string()
}

fn color_hex(book: &PriceBook, id: &str, fallback: &str) -> String {
    book.color(id)
        .map(|c| c.hex.clone())
        .or_else(|| catalog::builtin_color(id).map(|c| c.hex.clone()))
        .or_else(|| scene::finish_hex(id).map(str::to_string))
        .unwrap_or_else(|| fallback.to_string())
}

/// 6 gói phong cách áp nhanh 1 chạm cho 1 tủ lẻ hoặc cả bộ combo (giữ nguyên kích thước và chia khoang).
pub fn style_presets(book: &PriceBook) -> Vec<Value> {
    struct Def<'a> {
        id: &'a str,
        name: &'a str,
        sub: &'a str,
        front: &'a [&'a str],
        upper_front: &'a [&'a str],
        carcass: &'a [&'a str],
        front_edge: &'a [&'a str],
        upper_edge: &'a [&'a str],
        color: &'a [&'a str],
        upper_color: &'a [&'a str],
        color2: &'a [&'a str],
        style: DoorStyle,
        accent_style: DoorStyle,
        pull: Pull,
        upper_pull: Pull,
        tall_pull: Pull,
        led: bool,
    }
    let defs = [
        Def {
            id: "hiendai", name: "Hiện đại tối giản", sub: "Acrylic trắng · Gỗ óc chó · Gola",
            front: &["mdf17v", "mdf17t"], upper_front: &["acr18", "mdf17t"], carcass: &["mdf17t", "mfc18"],
            front_edge: &["pvc1"], upper_edge: &["acr", "pvc1"],
            color: &["ac-440rl", "ac-388ev"], upper_color: &["ac-parc01", "ac-101sh"], color2: &["ac-101sh"],
            style: DoorStyle::Flat, accent_style: DoorStyle::Flat,
            pull: Pull::Gola, upper_pull: Pull::Push, tall_pull: Pull::Cup, led: false,
        },
        Def {
            id: "japandi", name: "Japandi · Wabi-Sabi", sub: "Sồi sáng · Be mờ · Lam sóng",
            front: &["mdf17v", "lam18", "mdf17t"], upper_front: &["mdf17t", "son18"], carcass: &["mdf17t", "mfc18"],
            front_edge: &["pvc1"], upper_edge: &["pvc1"],
            color: &["ac-388ev", "ac-lk4451"], upper_color: &["ac-mel-ms-9205-s", "ac-mel-ms-245-ap", "ac-101sh"], color2: &["ac-mel-ms-245-ap", "ac-101sh"],
            style: DoorStyle::Flat, accent_style: DoorStyle::Flutes,
            pull: Pull::Slope, upper_pull: Pull::Push, tall_pull: Pull::Slope, led: false,
        },
        Def {
            id: "tancodien", name: "Tân cổ điển", sub: "Cánh soi huỳnh kem · Sơn 2K · Núm đồng",
            front: &["son18", "mdf17t"], upper_front: &["son18", "mdf17t"], carcass: &["mdf17t", "mfc18"],
            front_edge: &["pvc1"], upper_edge: &["pvc1"],
            color: &["ac-mel-ms-245-ap", "ac-mel-ms-9205-s", "ac-101sh"], upper_color: &["ac-mel-ms-245-ap", "ac-mel-ms-9205-s", "ac-101sh"], color2: &["ac-101sh", "ac-mel-ms-245-ap"],
            style: DoorStyle::Classic, accent_style: DoorStyle::Classic,
            pull: Pull::Knob, upper_pull: Pull::Knob, tall_pull: Pull::Long, led: false,
        },
        Def {
            id: "indochine", name: "Indochine · Đông Dương", sub: "Gỗ óc chó đậm · Cánh mây mắt cáo",
            front: &["son18", "mdf17v"], upper_front: &["son18", "mdf17v"], carcass: &["mdf17v", "mdf17t"],
            front_edge: &["pvc1"], upper_edge: &["pvc1"],
            color: &["ac-440rl", "ac-mel-ms-432-pl"], upper_color: &["ac-440rl", "ac-mel-ms-432-pl"], color2: &["ac-440rl", "ac-mel-ms-432-pl"],
            style: DoorStyle::Rattan, accent_style: DoorStyle::Rattan,
            pull: Pull::Knob, upper_pull: Pull::Knob, tall_pull: Pull::Knob, led: false,
        },
        Def {
            id: "luxury", name: "Luxury Cánh kính LED", sub: "Cánh kính khung nhôm · Óc chó khói · LED",
            front: &["kinh", "mdf17v"], upper_front: &["kinh", "mdf17v"], carcass: &["mdf17v", "mdf17t"],
            front_edge: &["pvc1"], upper_edge: &["pvc1"],
            color: &["ac-440rl", "ac-mel-ms-467-sc04"], upper_color: &["ac-440rl", "ac-mel-ms-467-sc04"], color2: &["ac-440rl", "ac-mel-ms-467-sc04"],
            style: DoorStyle::Flat, accent_style: DoorStyle::Flat,
            pull: Pull::Lip, upper_pull: Pull::Lip, tall_pull: Pull::Lip, led: true,
        },
        Def {
            id: "bacau", name: "Bắc Âu · Scandinavian", sub: "Xanh rêu dịu · Khung Shaker · Gỗ sáng",
            front: &["son18", "mdf17t"], upper_front: &["son18", "mdf17t"], carcass: &["mdf17t", "mfc18"],
            front_edge: &["pvc1"], upper_edge: &["pvc1"],
            color: &["ac-mel-ms-216-zn", "gml-mel-ml-217", "ac-388ev"], upper_color: &["ac-mel-ms-216-zn", "ac-101sh"], color2: &["ac-101sh", "ac-388ev"],
            style: DoorStyle::Shaker, accent_style: DoorStyle::Shaker,
            pull: Pull::Knob, upper_pull: Pull::Knob, tall_pull: Pull::Bar, led: false,
        },
    ];
    defs.iter()
        .map(|d| {
            let fb = pick_board(book, d.front);
            let ub = pick_board(book, d.upper_front);
            let cb = pick_board(book, d.carcass);
            let fe = pick_edge(book, &fb, d.front_edge);
            let ue = pick_edge(book, &ub, d.upper_edge);
            let ce = pick_edge(book, &cb, &["pvc1"]);
            let col = pick_color(book, d.color);
            let ucol = pick_color(book, d.upper_color);
            let col2 = pick_color(book, d.color2);
            json!({
                "id": d.id,
                "name": d.name,
                "sub": d.sub,
                "swatches": [color_hex(book, &ucol, "#f5f4f0"), color_hex(book, &col, "#8a6240")],
                "frontBoard": fb,
                "upperFrontBoard": ub,
                "carcassBoard": cb,
                "frontEdge": fe,
                "upperFrontEdge": ue,
                "carcassEdge": ce,
                "color": col,
                "upperColor": ucol,
                "color2": col2,
                "style": d.style.code(),
                "accentStyle": d.accent_style.code(),
                "pull": d.pull.code(),
                "upperPull": d.upper_pull.code(),
                "tallPull": d.tall_pull.code(),
                "led": d.led,
            })
        })
        .collect()
}

/// Tạo mảnh sản phẩm gỗ từ danh mục hiện có của xưởng; trả về `None` nếu xưởng đã xoá mẫu gốc.
#[allow(clippy::too_many_arguments)]
fn sp(lib: &Library, pid: &str, dx: f64, dy: f64, z: Option<i64>, rot: f64, size: Option<[i64; 3]>, color: &str, color2: &str, stone: Option<bool>) -> Option<ComboPiece> {
    let p = lib.products.iter().find(|x| x.id == pid)?;
    let [w, d, h] = size.unwrap_or([p.w, p.d, p.h]);
    Some(ComboPiece {
        kind: design::PRODUCT.into(),
        product: p.id.clone(),
        name: String::new(),
        dx,
        dy,
        z: z.unwrap_or(p.elev),
        rot,
        w,
        d,
        h,
        color: pick_color(&lib.book, &[color, catalog::DEFAULT_WOOD_ID]),
        color2: pick_color(&lib.book, &[color2, catalog::DEFAULT_WHITE_ID]),
        spec: None,
        stone: stone.unwrap_or(p.cost_mode == CostMode::Spec && p.spec.top_rails),
    })
}

fn dec(kind: &str, dx: f64, dy: f64, z: Option<i64>, rot: f64, size: Option<[i64; 3]>) -> Option<ComboPiece> {
    let e = scene::decor(kind)?;
    let [w, d, h] = size.unwrap_or(e.size);
    Some(ComboPiece {
        kind: kind.into(),
        product: String::new(),
        name: String::new(),
        dx,
        dy,
        z: z.unwrap_or(e.z),
        rot,
        w,
        d,
        h,
        color: e.color.into(),
        color2: String::new(),
        spec: None,
        stone: false,
    })
}

/// 15 bộ Combo mẫu phủ đủ các kiểu dáng tủ bếp, tủ quần áo và hệ tủ cả nhà.
pub fn builtin_combos(lib: &Library) -> Vec<Combo> {
    let mut out = Vec::new();
    let mut push = |id: &str, group: &str, name: &str, desc: &str, style: &str, list: Vec<Option<ComboPiece>>| {
        let pieces: Vec<ComboPiece> = list.into_iter().flatten().collect();
        if pieces.iter().any(|p| p.kind == design::PRODUCT) {
            out.push(Combo {
                id: id.into(),
                group: group.into(),
                name: name.into(),
                desc: desc.into(),
                style: style.into(),
                pieces,
                custom: false,
            });
        }
    };

    let cb_bep = "Combo Tủ bếp";
    let cb_ao = "Combo Tủ quần áo";
    let cb_nha = "Combo Phòng khách & Sảnh";

    // 1. Tủ bếp Chữ I kịch trần (3000 × 600)
    push("cb-bep-i", cb_bep, "Bếp Chữ I kịch trần", "Bếp dưới, trên, kịch trần, kính ốp, đá & thiết bị", "hiendai", vec![
        sp(lib, "bep-duoi-gola", 0.0, 0.0, None, 0.0, Some([3000, 600, 810]), "ac-440rl", "ac-101sh", Some(true)),
        sp(lib, "bep-tren-acr", 0.0, -125.0, None, 0.0, Some([3000, 350, 800]), "ac-parc01", "ac-101sh", Some(false)),
        sp(lib, "bep-kt", 0.0, -125.0, None, 0.0, Some([3000, 350, 400]), "ac-parc01", "ac-101sh", Some(false)),
        sp(lib, "kinh-op", 0.0, -296.0, None, 0.0, Some([3000, 0, 600]), "ac-101sh", "ac-101sh", Some(false)),
        dec("bep-tu", 700.0, 10.0, Some(850), 0.0, None),
        dec("chau", -750.0, 10.0, Some(850), 0.0, None),
    ]);

    // 2. Tủ bếp Chữ L kịch trần (3000 × 2200) — hai dãy chạm góc chuẩn để tự động ghép góc & chèn nẹp bù
    push("cb-bep-l", cb_bep, "Bếp Chữ L kịch trần", "2 nhánh vuông góc tự ghép nẹp bù, kịch trần & đá", "hiendai", vec![
        sp(lib, "bep-duoi", 0.0, -800.0, None, 0.0, Some([3000, 600, 810]), "ac-440rl", "ac-101sh", Some(true)),
        sp(lib, "bep-duoi", -1200.0, 300.0, None, 270.0, Some([1600, 600, 810]), "ac-440rl", "ac-101sh", Some(true)),
        sp(lib, "bep-tren-acr", 0.0, -925.0, None, 0.0, Some([3000, 350, 800]), "ac-parc01", "ac-101sh", Some(false)),
        sp(lib, "bep-tren-acr", -1325.0, 175.0, None, 270.0, Some([1850, 350, 800]), "ac-parc01", "ac-101sh", Some(false)),
        sp(lib, "bep-kt", 0.0, -925.0, None, 0.0, Some([3000, 350, 400]), "ac-parc01", "ac-101sh", Some(false)),
        sp(lib, "bep-kt", -1325.0, 175.0, None, 270.0, Some([1850, 350, 400]), "ac-parc01", "ac-101sh", Some(false)),
        sp(lib, "kinh-op", 0.0, -1096.0, None, 0.0, Some([3000, 0, 600]), "ac-101sh", "ac-101sh", Some(false)),
        dec("bep-tu", 650.0, -790.0, Some(850), 0.0, None),
        dec("chau", -1190.0, 350.0, Some(850), 270.0, None),
    ]);

    // 3. Tủ bếp Chữ U + Tháp lò nướng (3400 × 2400)
    push("cb-bep-u", cb_bep, "Bếp Chữ U + Tháp lò", "3 nhánh bao quanh, tủ cột lò nướng & tủ trên", "tancodien", vec![
        sp(lib, "bep-duoi-phao", 0.0, -900.0, None, 0.0, Some([3400, 600, 810]), "ac-mel-ms-245-ap", "ac-101sh", Some(true)),
        sp(lib, "bep-duoi-phao", -1400.0, 0.0, None, 270.0, Some([1200, 600, 810]), "ac-mel-ms-245-ap", "ac-101sh", Some(true)),
        sp(lib, "cab-lo", -1400.0, 900.0, Some(0), 270.0, Some([600, 600, 2250]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "bep-duoi-phao", 1400.0, 300.0, None, 90.0, Some([1800, 600, 810]), "ac-mel-ms-245-ap", "ac-101sh", Some(true)),
        sp(lib, "bep-tren-phao", 0.0, -1025.0, None, 0.0, Some([3400, 350, 800]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "bep-tren-phao", -1525.0, -125.0, None, 270.0, Some([1450, 350, 800]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        dec("bep-tu", 0.0, -890.0, Some(850), 0.0, None),
        dec("chau", 1390.0, 350.0, Some(850), 90.0, None),
    ]);

    // 4. Tủ bếp Song song nhà phố (3000 × 2400, lối đi 1200)
    push("cb-bep-song", cb_bep, "Bếp Song song nhà phố", "2 dãy đối diện lối đi 1,2 m, kèm tủ khô & bếp từ", "japandi", vec![
        sp(lib, "bep-duoi", 0.0, -900.0, None, 0.0, Some([3000, 600, 810]), "ac-388ev", "ac-101sh", Some(true)),
        sp(lib, "bep-tren", 0.0, -1025.0, None, 0.0, Some([3000, 350, 800]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "bep-duoi", -300.0, 900.0, None, 180.0, Some([2400, 600, 810]), "ac-388ev", "ac-101sh", Some(true)),
        sp(lib, "tu-kho", 1200.0, 900.0, Some(0), 180.0, Some([600, 600, 2250]), "ac-388ev", "ac-101sh", Some(false)),
        sp(lib, "bep-tren", -300.0, 1025.0, None, 180.0, Some([2400, 350, 800]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        dec("bep-tu", 0.0, -890.0, Some(850), 0.0, None),
        dec("chau", -300.0, 890.0, Some(850), 180.0, None),
    ]);

    // 5. Tủ bếp Có Bàn đảo Luxury (3400 × 2500)
    push("cb-bep-dao", cb_bep, "Bếp Bàn đảo + Tủ cột", "Dãy bếp chính kịch trần, tháp lò & đảo lam sóng", "japandi", vec![
        sp(lib, "cab-lo", -1400.0, -950.0, Some(0), 0.0, Some([600, 600, 2650]), "ac-388ev", "ac-101sh", Some(false)),
        sp(lib, "bep-duoi-gola", 300.0, -950.0, None, 0.0, Some([2800, 600, 810]), "ac-388ev", "ac-101sh", Some(true)),
        sp(lib, "bep-tren", 300.0, -1075.0, None, 0.0, Some([2800, 350, 800]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "bep-kt", 300.0, -1075.0, None, 0.0, Some([2800, 350, 400]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "dao-bep-lam", 200.0, 850.0, Some(0), 180.0, Some([2000, 800, 810]), "ac-388ev", "ac-101sh", Some(true)),
        dec("bep-tu", 300.0, -940.0, Some(850), 0.0, None),
        dec("chau", 200.0, 840.0, Some(850), 180.0, None),
    ]);

    // 6. Tủ bếp Chữ L + Quầy bar & Cánh kính LED (3200 × 2200)
    push("cb-bep-bar", cb_bep, "Bếp Quầy bar & Kính LED", "Bếp góc kèm quầy bar bán đảo và tủ kính hắt LED", "luxury", vec![
        sp(lib, "cab-lo", -1300.0, -800.0, Some(0), 0.0, Some([600, 600, 2250]), "ac-440rl", "ac-440rl", Some(false)),
        sp(lib, "bep-duoi-gola", 300.0, -800.0, None, 0.0, Some([2600, 600, 810]), "ac-440rl", "ac-440rl", Some(true)),
        sp(lib, "bep-tren-kinh", 300.0, -925.0, None, 0.0, Some([2600, 350, 800]), "ac-440rl", "ac-440rl", Some(false)),
        sp(lib, "bep-bo", 1300.0, 300.0, Some(0), 90.0, Some([1600, 600, 810]), "ac-440rl", "ac-440rl", Some(true)),
        dec("bep-tu", 100.0, -790.0, Some(850), 0.0, None),
    ]);

    // 7. Tủ quần áo kịch trần + Kệ góc bo tròn (2600 × 600)
    push("cb-ao-kt", cb_ao, "Tủ áo kịch trần + Kệ bo", "Tủ chia khoang kịch trần ghép đầu kệ bo tròn 5 tầng", "japandi", vec![
        sp(lib, "tu-ao-khoang", -175.0, 0.0, Some(0), 0.0, Some([2250, 600, 2650]), "ac-388ev", "ac-101sh", Some(false)),
        sp(lib, "ke-goc-bo", 1125.0, 0.0, Some(0), 0.0, Some([350, 600, 2650]), "ac-388ev", "ac-101sh", Some(false)),
    ]);

    // 8. Tủ quần áo Luxury cánh kính LED (3000 × 600)
    push("cb-ao-kinh", cb_ao, "Tủ áo cánh kính LED", "Khoang giữa cánh kính khung nhôm LED + 2 khoang gỗ", "luxury", vec![
        sp(lib, "tu-ao-kinh", 0.0, 0.0, Some(0), 0.0, Some([2200, 600, 2600]), "ac-440rl", "ac-440rl", Some(false)),
        sp(lib, "tu-ao-kt", -1350.0, 0.0, Some(0), 0.0, Some([500, 600, 2600]), "ac-440rl", "ac-440rl", Some(false)),
        sp(lib, "tu-ao-kt", 1350.0, 0.0, Some(0), 0.0, Some([500, 600, 2600]), "ac-440rl", "ac-440rl", Some(false)),
    ]);

    // 9. Tủ quần áo Chữ L tận dụng góc (2600 × 2000)
    push("cb-ao-l", cb_ao, "Tủ áo Chữ L góc phòng", "Tủ góc L liền khối nối 2 cánh chia khoang kịch trần", "hiendai", vec![
        sp(lib, "tu-ao-goc", -725.0, -425.0, Some(0), 0.0, Some([1150, 1150, 2600]), "ac-388ev", "ac-101sh", Some(false)),
        sp(lib, "tu-ao-khoang", 575.0, -700.0, Some(0), 0.0, Some([1450, 600, 2600]), "ac-388ev", "ac-101sh", Some(false)),
        sp(lib, "tu-ao-kt", -1000.0, 575.0, Some(0), 270.0, Some([850, 600, 2600]), "ac-388ev", "ac-101sh", Some(false)),
    ]);

    // 10. Tủ quần áo liền Bàn trang điểm (3200 × 600)
    push("cb-ao-phan", cb_ao, "Tủ áo liền Bàn trang điểm", "Combo 2 trong 1: tủ áo kịch trần + bàn phấn + kệ treo", "japandi", vec![
        sp(lib, "tu-ao-khoang", -500.0, 0.0, Some(0), 0.0, Some([2200, 600, 2650]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "ban-phan", 1100.0, -90.0, Some(0), 0.0, Some([1000, 420, 750]), "ac-388ev", "ac-101sh", Some(false)),
        sp(lib, "ke-treo", 1100.0, -175.0, Some(1650), 0.0, Some([1000, 250, 320]), "ac-388ev", "ac-101sh", Some(false)),
    ]);

    // 11. Phòng thay đồ Walk-in Closet chữ U (3200 × 2600)
    push("cb-walkin", cb_ao, "Phòng thay đồ Walk-in", "2 dãy cánh kính LED đối diện + dãy hậu + đảo phụ kiện", "luxury", vec![
        sp(lib, "tu-ao-kinh", 0.0, -1000.0, Some(0), 0.0, Some([3200, 600, 2600]), "ac-440rl", "ac-440rl", Some(false)),
        sp(lib, "tu-ao-kinh", -1300.0, 300.0, Some(0), 270.0, Some([2000, 600, 2600]), "ac-440rl", "ac-440rl", Some(false)),
        sp(lib, "tu-ao-kinh", 1300.0, 300.0, Some(0), 90.0, Some([2000, 600, 2600]), "ac-440rl", "ac-440rl", Some(false)),
        sp(lib, "dao-ao", 0.0, 450.0, Some(0), 0.0, Some([1200, 650, 850]), "ac-440rl", "ac-440rl", Some(false)),
    ]);

    // 12. Hệ Tủ giày kịch trần kèm ghế ngồi sảnh (2000 × 400)
    push("cb-sanh-giay", cb_nha, "Tủ giày kèm ghế sảnh", "Tủ giày kịch trần tích hợp ghế ngồi & hộc treo LED", "japandi", vec![
        sp(lib, "tu-giay-ghe", 0.0, 0.0, Some(0), 0.0, Some([2000, 400, 2600]), "ac-388ev", "ac-101sh", Some(false)),
    ]);

    // 13. Hệ Kệ Tivi + Vách lam sóng + Tủ trưng bày kính (3400 × 400)
    push("cb-khach-tv", cb_nha, "Hệ kệ TV + Vách nan + Tủ kính", "Kệ TV lam sóng, vách ốp trang trí & tủ trưng bày LED", "hiendai", vec![
        sp(lib, "vach-lam", -450.0, -190.0, Some(0), 0.0, Some([2500, 20, 2650]), "ac-440rl", "ac-101sh", Some(false)),
        sp(lib, "ke-tv-lam", -450.0, 0.0, Some(220), 0.0, Some([2400, 400, 380]), "ac-440rl", "ac-101sh", Some(false)),
        sp(lib, "tu-kinh", 1250.0, 0.0, Some(0), 0.0, Some([900, 400, 2650]), "ac-440rl", "ac-440rl", Some(false)),
        dec("tv", -450.0, -145.0, Some(920), 0.0, None),
    ]);

    // 14. Tủ sách kịch trần liền Bàn làm việc (2800 × 600)
    push("cb-sach-ban", cb_nha, "Tủ sách liền Bàn làm việc", "Hệ tủ sách có cánh & hở kịch trần nối bàn làm việc", "japandi", vec![
        sp(lib, "tu-ho-so", -800.0, -100.0, Some(0), 0.0, Some([1200, 400, 2600]), "ac-388ev", "ac-101sh", Some(false)),
        sp(lib, "ban", 600.0, 0.0, Some(0), 0.0, Some([1600, 600, 750]), "ac-388ev", "ac-101sh", Some(false)),
        sp(lib, "ke-treo", 600.0, -175.0, Some(1500), 0.0, Some([1600, 250, 350]), "ac-388ev", "ac-101sh", Some(false)),
    ]);

    // 15. Hệ Tủ gầm cầu thang 4 bậc module (2400 × 600)
    push("cb-cau-thang", cb_nha, "Tủ gầm cầu thang 4 bậc", "4 khoang module cao dần 700→2050 mm, sửa riêng từng bậc", "hiendai", vec![
        sp(lib, "tu-cau-thang", -900.0, 0.0, Some(0), 0.0, Some([600, 600, 700]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "tu-cau-thang", -300.0, 0.0, Some(0), 0.0, Some([600, 600, 1150]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "tu-cau-thang", 300.0, 0.0, Some(0), 0.0, Some([600, 600, 1600]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
        sp(lib, "tu-cau-thang", 900.0, 0.0, Some(0), 0.0, Some([600, 600, 2050]), "ac-mel-ms-245-ap", "ac-101sh", Some(false)),
    ]);

    // 16. Bếp hiện đại + Tháp tủ lạnh + Máy rửa bát âm khoang (4000 × 700)
    let bep_mrb = sp(lib, "bep-duoi", 500.0, -50.0, Some(0), 0.0, Some([3000, 600, 810]), "ac-440rl", "ac-101sh", Some(true)).map(|mut pc| {
        if let Some(base_p) = lib.products.iter().find(|x| x.id == "bep-duoi") {
            let mut s = base_p.spec.clone();
            let z0 = |kind, n| crate::cabin::Zone { kind, n, ..crate::cabin::Zone::default() };
            s.cabins = vec![
                crate::cabin::Cabin { w: 620, void: true, ..crate::cabin::Cabin::default() },
                crate::cabin::Cabin { w: 880, zones: vec![z0(crate::cabin::ZoneKind::Door, 2)], ..crate::cabin::Cabin::default() },
                crate::cabin::Cabin { repeat: true, zones: vec![z0(crate::cabin::ZoneKind::Drawer, 3)], ..crate::cabin::Cabin::default() },
                crate::cabin::Cabin { w: 800, zones: vec![z0(crate::cabin::ZoneKind::Drawer, 2)], ..crate::cabin::Cabin::default() },
            ];
            pc.spec = Some(s);
        }
        pc
    });
    push("cb-bep-tu-lanh", cb_bep, "Bếp + Tháp tủ lạnh + Máy rửa bát", "Tủ bao tủ lạnh 2 cánh, khoang chờ máy rửa bát & hút mùi âm", "hiendai", vec![
        sp(lib, "tu-tu-lanh", -1500.0, 0.0, Some(0), 0.0, Some([1000, 700, 2400]), "ac-440rl", "ac-101sh", Some(false)),
        dec("tu-lanh", -1500.0, -10.0, Some(0), 0.0, Some([910, 680, 1780])),
        bep_mrb,
        dec("may-rua-bat", -690.0, -50.0, Some(0), 0.0, Some([600, 580, 810])),
        sp(lib, "bep-tren-acr", 500.0, -175.0, Some(1450), 0.0, Some([3000, 350, 950]), "ac-parc01", "ac-101sh", Some(false)),
        dec("chau-don", 60.0, -60.0, Some(850), 0.0, None),
        dec("bep-tu", 1600.0, -60.0, Some(850), 0.0, None),
        dec("hut-mui-am", 1600.0, -190.0, Some(1450), 0.0, None),
    ]);

    let cb_wc = "Combo Phòng tắm & Giặt";
    // 17. Phòng tắm Master: Tủ lavabo đôi + Gương LED + Vách kính tắm + Cây tắm đứng (2500 × 1100)
    push("cb-wc-master", cb_wc, "Phòng tắm Master (Lavabo đôi + Sen cây)", "Tủ lavabo đôi treo tường, gương LED hắt sáng, vách kính & sen cây", "luxury", vec![
        sp(lib, "tu-lavabo-doi", -550.0, -300.0, Some(300), 0.0, Some([1400, 500, 500]), "ac-440rl", "ac-101sh", Some(true)),
        dec("lavabo-doi", -550.0, -300.0, Some(840), 0.0, None),
        dec("guong-led", -550.0, -531.0, Some(1260), 0.0, Some([1300, 38, 720])),
        dec("vach-tam-thang", 220.0, 0.0, Some(0), 90.0, Some([1100, 40, 2000])),
        dec("sen-cay", 745.0, -340.0, Some(880), 0.0, None),
    ]);

    // 18. Hệ Tủ giặt sấy xếp chồng + Tủ lavabo phụ (1500 × 680)
    push("cb-giat-say", cb_wc, "Hệ Tủ giặt sấy + Lavabo phụ", "Tủ cột đặt máy giặt + máy sấy xếp chồng liền tủ lavabo bầu dục", "japandi", vec![
        sp(lib, "tu-may-giat", -400.0, 0.0, Some(0), 0.0, Some([700, 680, 2400]), "ac-388ev", "ac-101sh", Some(false)),
        dec("may-giat", -400.0, -40.0, Some(0), 0.0, Some([600, 600, 850])),
        dec("may-say", -400.0, -40.0, Some(850), 0.0, Some([600, 600, 850])),
        sp(lib, "tu-lavabo-lam", 350.0, -100.0, Some(300), 0.0, Some([800, 480, 500]), "ac-388ev", "ac-101sh", Some(true)),
        dec("lavabo-tron", 350.0, -100.0, Some(840), 0.0, None),
        dec("guong-tron", 350.0, -321.0, Some(1280), 0.0, Some([680, 38, 680])),
    ]);

    // 19. Combo Góc Thờ Đứng Hiện Đại (1600 × 700): Vách hậu Trúc Chỉ + Bàn thờ đứng kèm bàn cơm + 2 vách CNC che 2 bên
    let side_cnc = |dx: f64, rot: f64| {
        sp(lib, "vach-ngan-cnc", dx, 30.0, Some(0), rot, Some([640, 50, 2700]), "ac-440rl", "ac-440rl", Some(false)).map(|mut pc| {
            if let Some(base_p) = lib.products.iter().find(|x| x.id == "vach-ngan-cnc") {
                let mut s = base_p.spec.clone();
                s.plinth = 0;
                pc.spec = Some(s);
            }
            pc
        })
    };
    let cb_tho = "Combo Phòng thờ & Vách";
    push("cb-phong-tho", cb_tho, "Combo Góc thờ đứng + Vách Trúc Chỉ & CNC", "Vách hậu ốp gỗ gắn tranh Trúc Chỉ LED, bàn thờ đứng + bàn cơm rút và 2 vách CNC che 2 bên", "indochine", vec![
        sp(lib, "vach-tho", 0.0, -320.0, Some(0), 0.0, Some([1600, 60, 2700]), "ac-ven-m03-vnt82", "ac-440rl", Some(false)),
        sp(lib, "ban-tho-dung", 0.0, 20.0, Some(0), 0.0, Some([1270, 610, 1270]), "ac-ven-m03-vnt82", "ac-440rl", Some(false)),
        side_cnc(-775.0, 270.0),
        side_cnc(775.0, 90.0),
    ]);

    // 20. Combo Vách TV Đá Vân Mây + Lam Sóng LED + Kệ TV treo (3200 × 460)
    push("cb-vach-tv", cb_tho, "Combo Vách TV Đá Lam Sóng + Kệ TV", "Vách TV đá vân mây phối lam sóng LED, kệ tivi treo đồng bộ & TV 65 inch", "hiendai", vec![
        sp(lib, "vach-tv-da", 0.0, -200.0, Some(0), 0.0, Some([3200, 60, 2700]), "ac-440rl", "mp-mel-0136", Some(false)),
        sp(lib, "ke-tv-lam", 0.0, 30.0, Some(220), 0.0, Some([2400, 400, 360]), "ac-440rl", "ac-101sh", Some(false)),
        dec("tv", 0.0, -135.0, Some(920), 0.0, None),
    ]);

    out
}

/// Đóng gói một `Combo` thành thẻ thư viện 3D (gồm kích thước tổng, giá ước tính và mảng khối 3D vẽ ảnh thu nhỏ).
pub fn combo_card(c: &Combo, lib: &Library) -> Value {
    let mut x0 = f64::MAX;
    let mut x1 = f64::MIN;
    let mut y0 = f64::MAX;
    let mut y1 = f64::MIN;
    let mut h_max = 0i64;
    let mut total_price = 0i64;
    let mut wood_count = 0usize;
    let mut preview = Vec::new();

    for pc in &c.pieces {
        let rad = pc.rot.to_radians();
        let (sn, cs) = (rad.sin().abs(), rad.cos().abs());
        let hw = (pc.w as f64 * cs + pc.d.max(8) as f64 * sn) / 2.0;
        let hd = (pc.w as f64 * sn + pc.d.max(8) as f64 * cs) / 2.0;
        x0 = x0.min(pc.dx - hw);
        x1 = x1.max(pc.dx + hw);
        y0 = y0.min(pc.dy - hd);
        y1 = y1.max(pc.dy + hd);
        h_max = h_max.max(pc.z + pc.h + if pc.stone { scene::STONE_T } else { 0 });

        if pc.kind == design::PRODUCT {
            if let Some(p) = lib.products.iter().find(|x| x.id == pc.product) {
                wood_count += 1;
                let s = pc.spec.as_ref().unwrap_or(&p.spec);
                let by = p.cost_mode == CostMode::Spec;
                let prims = scene::product(s, (pc.w, pc.d, pc.h), pc.stone, by, &lib.book);
                let mut item = edit::item_from(p, 0);
                item.w = pc.w;
                item.d = pc.d;
                item.h = pc.h;
                if let Some(sp_ov) = &pc.spec {
                    item.spec = sp_ov.clone();
                }
                let c1 = lib.book.resolve_color_id(&pc.color).to_string();
                let c2 = lib.book.resolve_color_id(&pc.color2).to_string();
                item.colors = [c1.clone(), c2.clone()];
                let up = calc::unit_prices(&item, &lib.book);
                let qty = calc::quantity(&item, 2);
                total_price += crate::money::to_vnd(qty * rust_decimal::Decimal::from(up.price));
                preview.push(json!({
                    "kind": "sp", "dx": pc.dx, "dy": pc.dy, "z": pc.z, "rot": pc.rot,
                    "w": pc.w, "d": pc.d, "h": pc.h, "color": c1, "color2": c2,
                    "stone": pc.stone, "prims": prims,
                }));
            }
        } else if scene::decor(&pc.kind).is_some() {
            let prims = scene::decor_prims(&pc.kind, (pc.w, pc.d, pc.h));
            let c1 = lib.book.resolve_color_id(&pc.color);
            preview.push(json!({
                "kind": pc.kind, "dx": pc.dx, "dy": pc.dy, "z": pc.z, "rot": pc.rot,
                "w": pc.w, "d": pc.d, "h": pc.h, "color": c1, "color2": "",
                "stone": false, "prims": prims,
            }));
        }
    }

    let bw = if x1 > x0 { (x1 - x0).round() as i64 } else { 0 };
    let bd = if y1 > y0 { (y1 - y0).round() as i64 } else { 0 };
    let price_text = if total_price > 0 { format!("~{} đ", fmt_money(total_price)) } else { "tính theo cấu tạo".into() };

    json!({
        "combo": c,
        "size": [bw, bd, h_max],
        "count": wood_count,
        "price": price_text,
        "preview": preview,
    })
}

/// Kiểm tra hợp lệ và chuẩn hoá tâm (dx, dy về tâm hình bao) khi xưởng tự lưu Combo.
pub fn normalize_custom_combo(mut c: Combo, lib: &Library) -> Result<Combo, String> {
    let clean_line = |s: &mut String, max: usize| {
        *s = s.trim().chars().filter(|ch| !ch.is_control()).take(max).collect();
    };
    let clean_text = |s: &mut String, max: usize| {
        *s = s.trim().chars().filter(|ch| *ch == '\n' || !ch.is_control()).take(max).collect();
    };
    clean_line(&mut c.name, 120);
    clean_text(&mut c.desc, 500);
    clean_line(&mut c.style, 40);
    if c.name.is_empty() {
        return Err("Hãy đặt tên cho bộ combo.".into());
    }
    if c.pieces.is_empty() {
        return Err("Bộ combo cần ít nhất 1 tủ.".into());
    }
    if c.pieces.len() > 60 {
        return Err("Một bộ combo chứa tối đa 60 thành phần.".into());
    }
    let mut x0 = f64::MAX;
    let mut x1 = f64::MIN;
    let mut y0 = f64::MAX;
    let mut y1 = f64::MIN;
    for pc in &mut c.pieces {
        clean_line(&mut pc.name, 120);
        clean_line(&mut pc.color, 80);
        clean_line(&mut pc.color2, 80);
        if !(1..=30_000).contains(&pc.w) || !(0..=30_000).contains(&pc.d) || !(1..=30_000).contains(&pc.h) || !(0..=30_000).contains(&pc.z) {
            return Err("Kích thước thành phần trong combo chưa hợp lệ.".into());
        }
        const MAX_POS: f64 = 1_000_000.0;
        if ![pc.dx, pc.dy, pc.rot].iter().all(|v| v.is_finite() && v.abs() <= MAX_POS) {
            return Err("Toạ độ thành phần trong combo chưa hợp lệ.".into());
        }
        if pc.kind == design::PRODUCT {
            if lib.products.iter().all(|p| p.id != pc.product) {
                return Err(format!("Không tìm thấy mẫu sản phẩm “{}” trong Bảng giá.", pc.product));
            }
            if let Some(s) = &pc.spec {
                edit::check_spec(s)?;
            }
        } else if scene::decor(&pc.kind).is_none() {
            return Err(format!("Đồ trang trí “{}” không hợp lệ.", pc.kind));
        }
        let rad = pc.rot.to_radians();
        let (sn, cs) = (rad.sin().abs(), rad.cos().abs());
        let hw = (pc.w as f64 * cs + pc.d.max(8) as f64 * sn) / 2.0;
        let hd = (pc.w as f64 * sn + pc.d.max(8) as f64 * cs) / 2.0;
        x0 = x0.min(pc.dx - hw);
        x1 = x1.max(pc.dx + hw);
        y0 = y0.min(pc.dy - hd);
        y1 = y1.max(pc.dy + hd);
    }
    let cx = (x0 + x1) / 2.0;
    let cy = (y0 + y1) / 2.0;
    for pc in &mut c.pieces {
        pc.dx = ((pc.dx - cx) * 10.0).round() / 10.0;
        pc.dy = ((pc.dy - cy) * 10.0).round() / 10.0;
        pc.rot = pc.rot.rem_euclid(360.0);
        if !pc.dx.is_finite() || !pc.dy.is_finite() || !pc.rot.is_finite() {
            return Err("Toạ độ thành phần trong combo chưa hợp lệ.".into());
        }
    }
    c.group = "Combo của xưởng".into();
    c.custom = true;
    let valid_id = c.id.starts_with("cbx-")
        && c.id.len() <= 80
        && c.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !valid_id {
        let slug: String = crate::store::fold(&c.name)
            .chars()
            .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
            .take(64)
            .collect();
        let clean = slug.trim_matches('-');
        let base = if clean.is_empty() { "combo" } else { clean };
        let mut id = format!("cbx-{base}");
        let mut n = 2usize;
        while lib.combos.iter().any(|x| x.id == id && x.name != c.name) {
            id = format!("cbx-{base}-{n}");
            n += 1;
        }
        c.id = id;
    }
    Ok(c)
}

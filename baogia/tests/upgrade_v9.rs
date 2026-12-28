//! Kiểm tra 4 nâng cấp v9:
//! 1. Hồi kết thúc tủ bếp dưới lộ ngoài chạm sàn, ốp hồi đồng màu (ván đôi) + nẹp lớn 45mm.
//! 2. Tự động chia ngăn khi co kéo kích thước ở tất cả các mẫu/combo (kể cả khoang đàn hồi `repeat`).
//! 3. Chỉnh sửa từng tấm ván riêng (`panel_edits`) và thêm tấm rời 3D (`extra_panels`) đồng bộ 3D/BOM/Cắt ván.
//! 4. Chỉnh sửa sâu từng hộc tủ (khoang tủ cánh lùa, màu riêng từng ô, cao độ đợt/ngăn kéo, sâu khoang, phụ kiện riêng ô).

use baogia::{
    cabin::{Cabin, End, EndFinish, Zone, ZoneKind, layout},
    calc::{Role, calc_quote, cost_of_colored, explode},
    design::{self, Design, Object, Room},
    edit::check_spec,
    joinery::drill,
    model::*,
    production, scene, seed,
};

fn prod(lib: &Library, id: &str) -> Product {
    lib.products.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("thiếu mẫu {id}")).clone()
}

fn quote_of(lib: &Library, base_id: &str, name: &str, w: i64, d: i64, h: i64, spec: Spec, colors: [String; 2]) -> Quote {
    let p = prod(lib, base_id);
    let des = Design {
        id: 1,
        name: name.into(),
        rooms: vec![Room {
            id: 1,
            name: "Phòng".into(),
            pts: vec![[0, 0], [5000, 0], [5000, 4000], [0, 4000]],
            h: 2800,
            thick: 100,
            wt: vec![],
            arc: vec![],
            floor: "go-soi".into(),
            wall: "#f2efe9".into(),
            openings: vec![],
            finish: Default::default(),
            finish_ids: Default::default(),
            ceil: Default::default(),
        }],
        walls: vec![],
        objects: vec![Object {
            id: 2,
            kind: design::PRODUCT.into(),
            name: name.into(),
            group: String::new(),
            x: 2000.0,
            y: 2000.0,
            z: 0,
            rot: 0.0,
            w,
            d,
            h,
            color: colors[0].clone(),
            color2: colors[1].clone(),
            product: Some(Box::new(p)),
            spec: Some(spec),
            stone: false,
            stone_id: String::new(),
            skip: false,
            solo: false,
            trim: 0,
            link: [0, 0],
        }],
        customer: Default::default(),
        note: String::new(),
        next_id: 3,
    };
    design::preview(&des, lib, &seed::settings())
}

#[test]
fn lower_kitchen_exposed_end_floor_and_clad_wide_edge() {
    let lib = seed::library();
    let book = &lib.book;
    let p = prod(&lib, "bep-duoi");
    let t = book.board(&p.spec.carcass).unwrap().thickness;
    let tp = book.board(&p.spec.front).unwrap().thickness;

    // 1) Tủ bếp dưới đứng độc lập (cả 2 đầu lộ ngoài) -> cả 2 hồi tự động chạm sàn (cao 810, y=0) và len chân lọt giữa 2 hồi.
    let x_open = explode(&p.spec, 2400, 600, 810, book);
    let sides: Vec<_> = x_open.panels.iter().filter(|p| p.name == "Hồi tủ").collect();
    assert!(sides.len() >= 2);
    let left_side = sides.iter().min_by_key(|p| p.place.unwrap().0[0]).unwrap();
    let right_side = sides.iter().max_by_key(|p| p.place.unwrap().0[0]).unwrap();
    assert_eq!(left_side.size[0], 810, "hồi trái lộ ngoài phải chạm sàn");
    assert_eq!(left_side.place.unwrap().0[1], 0);
    assert_eq!(right_side.size[0], 810, "hồi phải lộ ngoài phải chạm sàn");
    assert_eq!(right_side.place.unwrap().0[1], 0);
    let plinth_sum: i64 = x_open.panels.iter().filter(|p| p.name == "Len chân").map(|p| p.size[0]).sum();
    assert_eq!(plinth_sum, 2400 - 2 * t, "tổng len chân phải lùi trong 2 hồi chạm sàn");
    assert!(drill(&x_open, book).clashes.is_empty(), "hồi chạm sàn không được đụng lỗ liên kết");

    // 2) Đầu trái áp tường/tủ (`covered = true`), đầu phải lộ ngoài -> trái dừng trên chân (710, y=100), phải chạm sàn (810, y=0).
    let mut s_cov = p.spec.clone();
    s_cov.ends[0].covered = true;
    let x_cov = explode(&s_cov, 2400, 600, 810, book);
    let sides_cov: Vec<_> = x_cov.panels.iter().filter(|p| p.name == "Hồi tủ").collect();
    let l_cov = sides_cov.iter().min_by_key(|p| p.place.unwrap().0[0]).unwrap();
    let r_cov = sides_cov.iter().max_by_key(|p| p.place.unwrap().0[0]).unwrap();
    assert_eq!(l_cov.size[0], 710, "hồi trái giáp tường phải dừng trên phào chân");
    assert_eq!(l_cov.place.unwrap().0[1], 100);
    assert_eq!(r_cov.size[0], 810, "hồi phải lộ ngoài phải chạm sàn");
    assert_eq!(r_cov.place.unwrap().0[1], 0);
    let plinth_cov: i64 = x_cov.panels.iter().filter(|p| p.name == "Len chân").map(|p| p.size[0]).sum();
    assert_eq!(plinth_cov, 2400 - t);
    assert!(drill(&x_cov, book).clashes.is_empty());

    // 3) Đầu phải chọn Ốp hồi đồng màu cánh (ván đôi) + nẹp lớn 45mm.
    let mut s_clad = s_cov.clone();
    s_clad.ends[1].finish = EndFinish::Clad;
    s_clad.ends[1].wide_edge = Some(true);
    let x_clad = explode(&s_clad, 2400, 600, 810, book);
    let clad = x_clad.panels.iter().find(|p| p.name.starts_with("Ốp hồi")).expect("phải sinh tấm Ốp hồi kết thúc (ván đôi)");
    assert_eq!(clad.size[0], 810, "tấm ốp hồi phải chạy xuống sàn");
    assert_eq!(clad.place.unwrap().0[0], 2400 - tp, "ốp hồi phải nằm gọn trong phủ bì w");
    assert_eq!(clad.place.unwrap().0[1], 0);
    assert_eq!(clad.board, s_clad.front, "ốp hồi phải đồng ván cánh");
    assert_eq!(clad.edge, "pvc45", "ốp hồi ván đôi Melamine phải dùng nẹp pvc45");
    assert_eq!(clad.role, Role::Front, "ốp hồi dùng màu cánh");

    // Hồi trong sát ốp hồi không bị dán trùng nẹp 21mm ở cạnh mặt trước.
    let r_inner = x_clad.panels.iter().filter(|p| p.name == "Hồi tủ").max_by_key(|p| p.place.unwrap().0[0]).unwrap();
    assert_eq!(r_inner.place.unwrap().0[0], 2400 - tp - t);
    assert_eq!(r_inner.band, [false, false, false, false], "hồi trong chập ván đôi không tính trùng nẹp đơn");

    let dr = drill(&x_clad, book);
    assert!(dr.clashes.is_empty(), "ốp hồi ván đôi không được báo xung đột CNC: {:?}", dr.clashes);
    assert!(dr.notes.iter().any(|n| n.contains("Ốp hồi")), "phải có ghi chú xưởng ép chập ván đôi + nẹp 45mm");

    // Giá vốn và bảng nẹp sản xuất phải tính đúng đơn giá nẹp 45mm (5.500 đ/m), KHÔNG bị đè bởi giá nẹp 21mm của mã màu.
    let color_id = book.colors.iter().find(|c| c.edge_price > 0 && c.edge.is_empty()).map(|c| c.id.clone()).unwrap_or_default();
    let cols = [color_id.clone(), String::new()];
    let q = quote_of(&lib, "bep-duoi", "Tủ bếp dưới ốp hồi", 2400, 600, 810, s_clad.clone(), cols.clone());
    let qc = calc_quote(&q);
    let prod_plan = production::plan(&q, &qc);
    let wide_row = prod_plan.edges.iter().find(|e| e.edge.id == "pvc45").expect("bảng vật tư phải có dòng nẹp pvc45");
    assert_eq!(wide_row.edge.width, 45);
    assert_eq!(wide_row.unit_price, book.edge("pvc45").unwrap().price, "giá nẹp 45mm không được bị đè bởi giá nẹp 21mm");
    assert!(wide_row.mm > 0);

    let c_floor = cost_of_colored(&x_cov, &cols, book).total;
    let c_clad = cost_of_colored(&x_clad, &cols, book).total;
    assert!(c_clad > c_floor, "ốp hồi ván đôi + nẹp 45mm phải có giá vốn lớn hơn hồi đơn");

    // 4) Tủ bếp Acrylic ốp hồi ván đôi dùng nẹp acr45 (18.000 đ/m).
    let mut s_acr = prod(&lib, "bep-duoi-acr").spec;
    s_acr.ends[1].finish = EndFinish::Clad;
    let x_acr = explode(&s_acr, 2400, 600, 810, book);
    let clad_acr = x_acr.panels.iter().find(|p| p.name.starts_with("Ốp hồi")).unwrap();
    assert_eq!(clad_acr.edge, "acr45");
}

#[test]
fn all_combo_models_auto_divide_when_resized() {
    let lib = seed::library();
    let book = &lib.book;

    // 1) Các mẫu có khoang đàn hồi (`repeat: true`) hoặc tự chia (`cabins: []`, `modules: 0`) phải tự tăng số khoang khi kéo dài.
    let cases = [
        ("bep-tren-kinh", 1200, 3600),
        ("tu-ao-kinh", 1200, 3600),
        ("tu-ao-khoang", 1600, 3600),
        ("tu-giay-ghe", 1000, 3000),
        ("bep-bo", 1400, 3600),
        ("tu-ao-bo", 1600, 3600),
        ("dao-ao", 900, 3200),
        ("tu-cau-thang", 1200, 3600),
    ];
    for (id, narrow_w, wide_w) in cases {
        let p = prod(&lib, id);
        let lay_n = layout(&p.spec, narrow_w, p.h);
        let lay_w = layout(&p.spec, wide_w, p.h);
        assert!(
            lay_w.bays.len() > lay_n.bays.len(),
            "{id}: kéo từ {narrow_w} lên {wide_w} mm phải tự tăng khoang ({} -> {})",
            lay_n.bays.len(),
            lay_w.bays.len()
        );
        let x_w = explode(&p.spec, wide_w, p.d, p.h, book);
        assert!(
            !x_w.warnings.iter().any(|w| w.contains("quá rộng")),
            "{id} ở {wide_w}mm không được báo cảnh báo quá rộng: {:?}",
            x_w.warnings
        );
        let dr = drill(&x_w, book);
        assert!(dr.clashes.is_empty(), "{id} ở {wide_w}mm bị xung đột lỗ khoan: {:?}", dr.clashes);
    }

    // 2) `bep-bo` giữ đúng 2 đầu kệ bo 300mm ở hai đầu và chỉ nhân bản khoang giữa.
    let bep_bo = prod(&lib, "bep-bo");
    let lay_bo = layout(&bep_bo.spec, 3600, bep_bo.h);
    assert_eq!(lay_bo.bays.first().unwrap().cabin.tip.side, 1);
    assert_eq!(lay_bo.bays.last().unwrap().cabin.tip.side, 2);
    assert!(lay_bo.bays.len() >= 5);

    // 3) `bep-tren-kinh` giữ nguyên đèn LED ở mọi khoang sau khi kéo dài.
    let btk = prod(&lib, "bep-tren-kinh");
    assert!(btk.spec.led);
    let x_btk = explode(&btk.spec, 3200, btk.d, btk.h, book);
    assert!(x_btk.hardware.iter().any(|(id, n)| id == "led" && *n >= 4), "bep-tren-kinh phải tự cộng đèn LED theo số khoang");
}

#[test]
fn per_panel_edits_and_extra_panels_sync_3d_bom_and_production() {
    let lib = seed::library();
    let book = &lib.book;
    let base = prod(&lib, "tu-ao").spec;
    let x0 = explode(&base, 1800, 600, 2400, book);
    let target = x0.panels.iter().find(|p| p.name == "Cánh tủ").expect("có cánh tủ").clone();
    let key = target.key.clone();
    let orig_size = target.size;
    let orig_o = target.place.unwrap().0;

    // Chọn 1 mã màu có giá riêng trong bảng giá để kiểm chứng đồng bộ BOM & Cắt ván.
    let color = book.colors.iter().find(|c| c.price > 0).expect("có mã màu kèm giá riêng");
    let alt_board = if color.board.is_empty() { "acr18".to_string() } else { color.board.clone() };

    let mut s = base.clone();
    s.panel_edits.insert(
        key.clone(),
        PanelEdit {
            board: alt_board.clone(),
            color: color.id.clone(),
            edge: "acr".into(),
            band: Some([true, true, true, true]),
            pad: [10, 20, 5, 0],
            shift: [0, 0, 8],
            flip_grain: true,
            omit: false,
            note: "Cánh nhấn màu riêng".into(),
        },
    );
    // Thêm 1 tấm ván rời có toạ độ 3D thật (tấm nẹp che khe tường).
    s.extra_panels.push(ExtraPanel {
        name: "Tấm nẹp che khe tường".into(),
        board: base.carcass.clone(),
        color: color.id.clone(),
        edge: "pvc1".into(),
        band: [true, true, false, false],
        o: [-50, 0, 550],
        size: [2400, 50],
        ax: [1, 0],
        front: true,
        note: "Cắt tại công trình".into(),
    });
    assert!(check_spec(&s).is_ok());

    let x1 = explode(&s, 1800, 600, 2400, book);
    let edited = x1.panels.iter().find(|p| p.key == key).expect("vẫn giữ đúng key tấm đã sửa");
    assert_eq!(edited.board, alt_board);
    assert_eq!(edited.color, color.id);
    assert_eq!(edited.edge, "acr");
    assert_eq!(edited.band, [true, true, true, true]);
    assert_eq!(edited.size[0], orig_size[1] + 5, "flip_grain xoay chiều vân: dài mới = rộng cũ + pad 5+0");
    assert_eq!(edited.size[1], orig_size[0] + 30, "flip_grain xoay chiều vân: rộng mới = dài cũ + pad 10+20");
    assert_eq!(edited.place.unwrap().0[2], orig_o[2] + 8, "shift Z=8 phải dịch toạ độ 3D");
    assert_eq!(edited.note, "Cánh nhấn màu riêng");

    let extra = x1.panels.iter().find(|p| p.key.starts_with("ex/")).expect("tấm thêm mới phải có trong bóc tách");
    assert_eq!(extra.name, "Tấm nẹp che khe tường");
    assert_eq!(extra.size[0], 2400);
    assert_eq!(extra.size[1], 50);

    // Kiểm tra 3D scene nhận đúng màu override của tấm và tấm rời.
    let prims = scene::shapes(&x1, &s, (1800, 600, 2400), false, true, book);
    assert!(prims.iter().any(|pr| pr.c == color.id), "scene 3D phải xuất mã màu riêng trên tấm đã sửa");
    let pieces = scene::pieces(&x1, book);
    assert!(pieces.iter().any(|pc| pc.key == key && pc.color == color.id && pc.note == "Cánh nhấn màu riêng"));

    // Kiểm tra bảng sản xuất tách đúng nhóm vật tư theo màu riêng & có tấm thêm mới.
    let q = quote_of(&lib, "tu-ao", "Tủ áo sửa từng tấm", 1800, 600, 2400, s.clone(), [String::new(), String::new()]);
    let qc = calc_quote(&q);
    let plan = production::plan(&q, &qc);
    assert!(plan.boards.iter().any(|b| b.color_id == color.id), "sơ đồ cắt ván phải gom tấm sửa màu vào đúng mã màu hãng");
    assert!(
        plan.boards.iter().flat_map(|b| &b.rows).any(|r| r.part.name == "Tấm nẹp che khe tường"),
        "bảng cắt ván phải có tấm rời thêm mới"
    );

    // Kiểm tra bỏ hẳn một tấm (`omit: true`).
    let mut s_omit = base.clone();
    s_omit.panel_edits.insert(key.clone(), PanelEdit { omit: true, ..PanelEdit::default() });
    let x_omit = explode(&s_omit, 1800, 600, 2400, book);
    assert!(!x_omit.panels.iter().any(|p| p.key == key), "tấm đặt omit=true phải biến mất khỏi 3D & BOM");
    let empty_cols = [String::new(), String::new()];
    assert!(cost_of_colored(&x_omit, &empty_cols, book).total < cost_of_colored(&x0, &empty_cols, book).total);
}

#[test]
fn sliding_wardrobe_custom_bays_and_deep_zone_overrides() {
    let lib = seed::library();
    let book = &lib.book;
    let color = book.colors.first().unwrap().id.clone();

    // 1) Tủ quần áo cánh lùa chia khoang tuỳ biến + cao độ đợt / ngăn kéo / ray riêng / phụ kiện riêng từng ô.
    let mut s = prod(&lib, "tu-ao-lua").spec;
    s.cabins = vec![
        Cabin {
            w: 1000,
            zones: vec![Zone {
                kind: ZoneKind::Door,
                rod: true,
                shelves: 1,
                inner: 2,
                drawer_hs: vec![220, 160],
                slide: "ray-am".into(),
                box_color: color.clone(),
                extras: vec![ExtraHw { hw: "den-tu".into(), qty: 1 }],
                ..Zone::default()
            }],
            ..Cabin::default()
        },
        Cabin {
            w: 0,
            zones: vec![Zone {
                kind: ZoneKind::Door,
                shelves: 3,
                shelf_ys: vec![350, 750, 1150],
                shelf_inset: 40,
                ..Zone::default()
            }],
            ..Cabin::default()
        },
    ];
    assert!(check_spec(&s).is_ok());

    let x = explode(&s, 2000, 650, 2400, book);
    assert!(x.hardware.iter().any(|(id, n)| id == "ray-am" && *n == 2), "ngăn kéo âm phải dùng ray riêng của ô");
    assert!(x.hardware.iter().any(|(id, n)| id == "den-tu" && *n == 1), "phải cộng phụ kiện gắn riêng của ô");
    assert!(x.panels.iter().any(|p| p.color == color), "màu thùng riêng của ô phải truyền xuống tấm ván");

    // 3 đợt ở khoang 2 phải đặt đúng cao độ shelf_ys [350, 750, 1150] tính từ mặt trong đáy tủ (plinth + t).
    let t_body = book.board(&s.carcass).unwrap().thickness;
    let bay1_shelves: Vec<_> = x.panels.iter().filter(|p| p.key.starts_with("z1.0.0/Đợt")).collect();
    assert_eq!(bay1_shelves.len(), 3);
    let mut ys: Vec<i64> = bay1_shelves.iter().map(|p| p.place.unwrap().0[1] - s.plinth - t_body).collect();
    ys.sort();
    assert_eq!(ys, vec![350, 750, 1150], "đợt phải nằm đúng cao độ tự nhập");
    assert!(drill(&x, book).clashes.is_empty(), "tủ cánh lùa khoang tuỳ biến không được đụng lỗ CNC");

    // 2) Tủ cánh mở có khoang giật sâu riêng (`Cabin.depth`) + màu cánh riêng + bản lề riêng.
    let mut sw = prod(&lib, "tu-ao").spec;
    sw.cabins = vec![
        Cabin {
            depth: 450,
            zones: vec![Zone {
                kind: ZoneKind::Door,
                shelves: 3,
                front_color: color.clone(),
                hinge: "bl-goc".into(),
                ..Zone::default()
            }],
            ..Cabin::default()
        },
        Cabin {
            zones: vec![Zone { kind: ZoneKind::Door, rod: true, shelves: 1, ..Zone::default() }],
            ..Cabin::default()
        },
    ];
    assert!(check_spec(&sw).is_ok());
    let xw = explode(&sw, 1600, 600, 2400, book);
    let shallow_side = xw.panels.iter().find(|p| p.key.starts_with("c0.0/Hồi")).expect("có hồi khoang 0");
    let deep_side = xw.panels.iter().find(|p| p.key.starts_with("c1.0/Hồi")).expect("có hồi khoang 1");
    assert!(shallow_side.size[1] < deep_side.size[1], "khoang có depth=450 phải nông hơn khoang depth=600");
    assert!(xw.panels.iter().any(|p| p.name == "Cánh tủ" && p.color == color), "cánh ô 0 phải mang màu riêng");
    assert!(xw.hardware.iter().any(|(id, n)| id == "bl-goc" && *n > 0), "ô 0 phải dùng bản lề riêng");
    assert!(drill(&xw, book).clashes.is_empty());

    // 3) Nâng cấp thư viện v8 -> v9 bổ sung nẹp 45mm không phá vỡ dữ liệu cũ.
    let mut old_lib = seed::library();
    old_lib.book.edges.retain(|e| e.width < 35);
    old_lib.book.edges.iter_mut().for_each(|e| e.wide_id.clear());
    old_lib.products.retain(|p| p.id != "bep-duoi-acr");
    seed::upgrade(&mut old_lib, 8);
    assert!(old_lib.book.edge("pvc45").is_some(), "nâng cấp v9 phải thêm nẹp pvc45");
    assert_eq!(old_lib.book.edge("pvc1").unwrap().wide_id, "pvc45");
    assert!(old_lib.products.iter().all(|p| p.id != "bep-duoi-acr"), "không hồi sinh sản phẩm xưởng đã xoá");
    assert_eq!(End::default().finish, EndFinish::Auto);
}

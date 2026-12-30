//! Kiểm thử tích hợp bản 11: 12 kiểu vách ốp tường / vách ngăn + 3 kiểu bàn thờ / tủ thờ chuẩn Lỗ Ban + Combo Phòng thờ & Vách TV.

use baogia::{calc, combos, design, edit, joinery, model::*, production, seed, store::Store};

fn v11_wall_ids() -> [&'static str; 12] {
    [
        "vach-tv-da", "vach-lam-inox", "vach-ron-am", "vach-dau-giuong", "vach-phao-chi", "vach-bo-cong",
        "vach-kinh-nhom", "vach-giat-cap", "vach-ngan-cnc", "vach-be-tong", "vach-cua-an", "vach-tho",
    ]
}

fn v11_altar_ids() -> [&'static str; 3] {
    ["ban-tho-treo", "ban-tho-dung", "tu-tho"]
}

fn v11_hood_ids() -> [&'static str; 6] {
    [
        "cab-hut-am-keo", "cab-hut-am-kin", "cab-hut-chu-t",
        "cab-hut-kinh-vat", "cab-hut-co-dien", "cab-hut-ke-led",
    ]
}

#[test]
fn all_21_v11_products_explode_with_zero_warnings_and_positive_bom() {
    let lib = seed::library();
    for id in v11_wall_ids().into_iter().chain(v11_altar_ids()).chain(v11_hood_ids()) {
        let p = lib.products.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("thiếu mẫu {id}"));
        let x = calc::explode(&p.spec, p.w, p.d, p.h, &lib.book);
        assert!(x.warnings.is_empty(), "mẫu {id} có cảnh báo bóc tách: {:?}", x.warnings);
        assert!(!x.parts.is_empty(), "mẫu {id} phải có chi tiết vật liệu");
        assert!(!x.placed.is_empty(), "mẫu {id} phải dựng được khối 3D");
        if id != "ban-tho-dung" {
            assert!(!x.hardware.is_empty(), "mẫu {id} phải tính phụ kiện đi kèm");
        }

        let item = edit::item_from(p, 1);
        let calc_res = calc::calc_item(&item, &lib.book);
        assert!(calc_res.warnings.is_empty(), "mẫu {id} có cảnh báo tính giá: {:?}", calc_res.warnings);
        assert!(calc_res.cost_total.unwrap_or(0) > 0, "mẫu {id} phải có giá vốn > 0");
        assert!(calc_res.unit_price > 0, "mẫu {id} phải có đơn giá báo tự tính > 0");
        assert_eq!(item.price_mode, PriceMode::Cost, "mẫu {id} mặc định tính từ giá vốn + lợi nhuận");

        // Kiểm tra bản khoan liên kết không gây lỗi hoặc mất ổn định.
        let drilled = joinery::drill(&x, &lib.book);
        assert!(!drilled.blanks.is_empty(), "mẫu {id} phải sinh danh sách tấm sản xuất");
    }
}

#[test]
fn upper_kitchen_cabinet_converts_cleanly_to_all_6_hood_styles() {
    let lib = seed::library();
    let upper = lib.products.iter().find(|p| p.id == "bep-tren").unwrap();
    for hs in [
        baogia::cabin::HoodStyle::Telescopic,
        baogia::cabin::HoodStyle::Integrated,
        baogia::cabin::HoodStyle::TWall,
        baogia::cabin::HoodStyle::SlantedGlass,
        baogia::cabin::HoodStyle::MantelCanopy,
        baogia::cabin::HoodStyle::SpiceLed,
    ] {
        // Chuyển khoang giữa của dãy tủ bếp trên 3000×350×800 sang kiểu khoang hút mùi.
        let mut s = upper.spec.clone();
        s.cabins = vec![
            baogia::cabin::Cabin { w: 0, zones: vec![baogia::cabin::Zone::default()], ..Default::default() },
            baogia::cabin::Cabin {
                w: 800,
                hood: hs,
                zones: vec![baogia::cabin::Zone {
                    kind: if matches!(hs, baogia::cabin::HoodStyle::TWall | baogia::cabin::HoodStyle::SlantedGlass) {
                        baogia::cabin::ZoneKind::Lift
                    } else {
                        baogia::cabin::ZoneKind::Door
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
            baogia::cabin::Cabin { w: 0, zones: vec![baogia::cabin::Zone::default()], ..Default::default() },
        ];
        let x = calc::explode(&s, 2800, 350, 800, &lib.book);
        assert!(x.warnings.is_empty(), "chuyển tủ bếp trên sang {:?} bị cảnh báo: {:?}", hs, x.warnings);
        assert!(x.hardware.iter().any(|(h, q)| h == "bat-treo" && *q == 3), "phải tính đủ 3 bộ bát treo");
        match hs {
            baogia::cabin::HoodStyle::TWall | baogia::cabin::HoodStyle::SlantedGlass => {
                assert!(x.parts.iter().any(|p| p.name == "Đáy tủ trán"), "{:?} phải có tủ trán che ống", hs);
                assert!(x.hardware.iter().any(|(h, q)| h == "tay-nang" && *q >= 1), "{:?} phải có tay nâng", hs);
            }
            baogia::cabin::HoodStyle::MantelCanopy => {
                assert!(x.parts.iter().any(|p| p.name == "Đáy khoét chụp ống khói"));
                assert!(x.hardware.iter().any(|(h, q)| h == "phao-chi" && *q >= 3));
            }
            baogia::cabin::HoodStyle::SpiceLed => {
                assert!(x.parts.iter().any(|p| p.name == "Đáy hốc gia vị"));
                assert!(x.hardware.iter().any(|(h, q)| h == "led" && *q >= 1));
            }
            _ => {
                assert!(x.parts.iter().any(|p| p.name == "Mặt hộp che ống khói"), "{:?} phải có hộp chữ U che ống khói", hs);
            }
        }
        let desc = edit::describe_with_colors(&s, &[String::new(), String::new()], &lib.book);
        assert!(desc.contains("Khoang máy hút mùi"), "mô tả báo giá thiếu quy cách hút mùi: {desc}");
    }
}

#[test]
fn walls_auto_split_cleanly_at_tall_and_wide_dimensions() {
    let lib = seed::library();
    for id in v11_wall_ids() {
        let p = lib.products.iter().find(|p| p.id == id).unwrap();
        for (w, h) in [(1600, 2700), (3600, 3200), (4200, 2900)] {
            let x = calc::explode(&p.spec, w, p.d, h, &lib.book);
            assert!(
                x.warnings.is_empty(),
                "vách {id} cỡ {w}×{h} không được sinh lỗi vượt khổ ván: {:?}",
                x.warnings
            );
        }
    }
}

#[test]
fn special_wall_and_altar_hardware_and_animations_are_accurate() {
    let lib = seed::library();
    let get = |id: &str| lib.products.iter().find(|p| p.id == id).unwrap();

    // Vách TV đá: có PVC vân đá, lam sóng, khung xương, nẹp inox, LED.
    let tv = get("vach-tv-da");
    let x_tv = calc::explode(&tv.spec, tv.w, tv.d, tv.h, &lib.book);
    assert!(x_tv.parts.iter().any(|p| p.board == "pvc-da"));
    assert!(x_tv.parts.iter().any(|p| p.board == "lam-song"));
    assert!(x_tv.hardware.iter().any(|(h, q)| h == "khung-xuong" && *q >= 8));
    assert!(x_tv.hardware.iter().any(|(h, q)| h == "nep-inox" && *q > 0));
    assert!(x_tv.hardware.iter().any(|(h, q)| h == "led" && *q >= 5));

    // Vách cửa ẩn: có cánh cửa ẩn mở quay (Motion::Swing), 3 bản lề âm 3D, 1 khóa từ.
    let hd = get("vach-cua-an");
    let x_hd = calc::explode(&hd.spec, hd.w, hd.d, hd.h, &lib.book);
    assert!(x_hd.placed.iter().any(|p| matches!(p.motion, calc::Motion::Swing(..))));
    assert!(x_hd.hardware.iter().any(|(h, q)| h == "bl-am" && *q == 3));
    assert!(x_hd.hardware.iter().any(|(h, q)| h == "khoa-cua" && *q == 1));

    // Vách thờ: có hoa văn CNC, tranh Trúc Chỉ LED và khung hình tròn Role::Halo.
    let aw = get("vach-tho");
    let x_aw = calc::explode(&aw.spec, aw.w, aw.d, aw.h, &lib.book);
    assert!(x_aw.parts.iter().any(|p| p.board == "mdf-cnc"));
    assert!(x_aw.hardware.iter().any(|(h, q)| h == "truc-chi" && *q == 1));
    assert!(x_aw.placed.iter().any(|p| p.role == calc::Role::Halo));

    // Bàn thờ treo: có ngăn kéo kéo ra (Slide), 2 bát treo, 1 tấm chống ám khói.
    let bt = get("ban-tho-treo");
    let x_bt = calc::explode(&bt.spec, bt.w, bt.d, bt.h, &lib.book);
    assert_eq!(bt.elev, 1950);
    assert!(x_bt.placed.iter().any(|p| matches!(p.motion, calc::Motion::Slide(_))));
    assert!(x_bt.hardware.iter().any(|(h, q)| h == "bat-treo" && *q == 2));
    assert!(x_bt.hardware.iter().any(|(h, q)| h == "chan-khoi" && *q == 1));

    // Bàn thờ đứng: có yếm CNC và bàn cơm kéo ra (Slide).
    let bd = get("ban-tho-dung");
    let x_bd = calc::explode(&bd.spec, bd.w, bd.d, bd.h, &lib.book);
    assert!(x_bd.parts.iter().any(|p| p.board == "mdf-cnc"));
    assert!(x_bd.placed.iter().any(|p| matches!(p.motion, calc::Motion::Slide(_))));

    // Tủ thờ: có khay rút + 2 ngăn kéo (3 bộ ray bi) + cánh tủ mở quay (Swing) + bản lề.
    let tt = get("tu-tho");
    let x_tt = calc::explode(&tt.spec, tt.w, tt.d, tt.h, &lib.book);
    assert!(x_tt.placed.iter().any(|p| matches!(p.motion, calc::Motion::Slide(_))));
    assert!(x_tt.placed.iter().any(|p| matches!(p.motion, calc::Motion::Swing(..))));
    assert!(x_tt.hardware.iter().any(|(h, q)| h == "ray-bi" && *q == 3));
    assert!(x_tt.hardware.iter().any(|(h, q)| h == "bl-pt" && *q >= 4));
}

#[test]
fn upgrade_from_v10_adds_v11_materials_and_products_without_overwriting_custom_prices() {
    let mut lib = seed::library();
    let v11_b = ["pvc-da", "lam-song", "boc-ni", "kinh-soc", "mdf-cnc"];
    let v11_h = ["nep-inox", "phao-chi", "khung-xuong", "bl-am", "khoa-cua", "truc-chi", "chan-khoi"];
    lib.book.boards.retain(|b| !v11_b.contains(&b.id.as_str()));
    lib.book.hardware.retain(|h| !v11_h.contains(&h.id.as_str()));
    lib.products.retain(|p| !v11_wall_ids().contains(&p.id.as_str()) && !v11_altar_ids().contains(&p.id.as_str()) && !v11_hood_ids().contains(&p.id.as_str()));
    // Giả lập xưởng đã sửa giá ván MDF 17mm và xoá 1 mẫu cũ.
    lib.book.boards.iter_mut().find(|b| b.id == "mdf17v").unwrap().price = 899_000;
    lib.products.retain(|p| p.id != "tu-giay");

    seed::upgrade(&mut lib, 10);

    for b in v11_b {
        assert!(lib.book.board(b).is_some(), "phải thêm ván {b}");
    }
    for h in v11_h {
        assert!(lib.book.hw(h).is_some(), "phải thêm phụ kiện {h}");
    }
    for id in v11_wall_ids().into_iter().chain(v11_altar_ids()).chain(v11_hood_ids()) {
        assert!(lib.products.iter().any(|p| p.id == id), "phải thêm mẫu {id}");
    }
    assert_eq!(lib.book.board("mdf17v").unwrap().price, 899_000, "không được ghi đè giá xưởng đã sửa");
    assert!(lib.products.iter().all(|p| p.id != "tu-giay"), "không được khôi phục mẫu xưởng đã xoá");
}

#[test]
fn worship_and_tv_combos_build_clean_quote_and_production_plan() {
    let tmp = std::env::temp_dir().join(format!("baogia-v11-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let store = Store::open(&tmp).unwrap();
    let lib = store.library().unwrap();
    let set = store.settings().unwrap();

    let all_combos = combos::builtin_combos(&lib);
    let tho = all_combos.iter().find(|c| c.id == "cb-phong-tho").expect("phải có Combo Phòng thờ");
    let tv = all_combos.iter().find(|c| c.id == "cb-vach-tv").expect("phải có Combo Vách TV");
    assert_eq!(tho.pieces.len(), 4);
    assert_eq!(tv.pieces.len(), 3);

    // Dựng 1 thiết kế chứa Combo Phòng thờ & Vách TV rồi sinh báo giá + sơ đồ cắt ván.
    let mut d = design::Design {
        name: "Test V11".into(),
        rooms: vec![design::Room {
            id: 1,
            name: "Phòng thờ & khách".into(),
            pts: vec![[0, 0], [5000, 0], [5000, 4000], [0, 4000]],
            h: 2700,
            thick: 100,
            floor: "go-soi".into(),
            wall: "#f2efe9".into(),
            ..Default::default()
        }],
        next_id: 10,
        ..Default::default()
    };
    let mut oid = 10u32;
    for (cx, cy, c) in [(1400.0, 380.0, tho), (3400.0, 260.0, tv)] {
        for pc in &c.pieces {
            oid += 1;
            let prod = if pc.kind == design::PRODUCT {
                lib.products.iter().find(|p| p.id == pc.product).cloned().map(Box::new)
            } else {
                None
            };
            d.objects.push(design::Object {
                id: oid,
                kind: pc.kind.clone(),
                x: cx + pc.dx,
                y: cy + pc.dy,
                z: pc.z,
                rot: pc.rot,
                w: pc.w,
                d: pc.d,
                h: pc.h,
                color: pc.color.clone(),
                color2: pc.color2.clone(),
                product: prod,
                spec: pc.spec.clone(),
                stone: pc.stone,
                ..Default::default()
            });
        }
    }
    let q = design::preview(&d, &lib, &set);
    let qc = calc::calc_quote(&q);
    assert!(qc.subtotal > 0);
    assert_eq!(qc.without_cost, 0, "mọi hạng mục trong combo đều phải có giá vốn tự động");
    let prod = production::plan(&q, &qc);
    assert!(!prod.boards.is_empty(), "phải xuất được bảng cắt ván & vật tư m²");
    assert!(prod.hardware.iter().any(|(h, _)| h.name.contains("Trúc Chỉ")));
    assert!(prod.hardware.iter().any(|(h, _)| h.name.contains("khung xương")));
    let _ = std::fs::remove_dir_all(&tmp);
}

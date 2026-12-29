//! Kiểm tra mở rộng thư viện v10:
//! 1. Đầy đủ thiết bị bếp, vệ sinh (máy rửa bát, cây tắm đứng, sen âm, 5 mẫu lavabo, gương LED, bồn cầu treo, bồn tắm bầu dục, máy sấy…).
//! 2. 6 mẫu tủ chuyên dụng mới (`tu-tu-lanh`, `tu-tu-lanh-nho`, `cab-mrb`, `tu-may-giat`, `tu-lavabo-doi`, `tu-guong-led`) + nâng cấp v9→v10 không phá dữ liệu cũ.
//! 3. Đặt thích ứng vào khoang trống tủ / ô thiết bị không báo va chạm giả, còn đặt chồng khoang kín vẫn cảnh báo đúng.

use baogia::{
    cabin::{Cabin, Zone, ZoneKind},
    calc, combos,
    design::{self, Design, Object, Room},
    joinery::drill,
    model::*,
    production, scene, seed,
};

fn test_room() -> Room {
    Room {
        id: 1,
        name: "Phòng thử".into(),
        pts: vec![[0, 0], [6000, 0], [6000, 5000], [0, 5000]],
        h: 2800,
        thick: 100,
        wt: vec![],
        arc: vec![],
        floor: "gach-kem".into(),
        wall: "#f2efe9".into(),
        openings: vec![],
        finish: Default::default(),
        finish_ids: Default::default(),
        ceil: Default::default(),
    }
}

fn prod_obj(lib: &Library, id: u32, pid: &str, x: f64, y: f64, z: i64, size: Option<[i64; 3]>, spec: Option<Spec>) -> Object {
    let p = lib.products.iter().find(|q| q.id == pid).unwrap_or_else(|| panic!("thiếu mẫu {pid}")).clone();
    let [w, d, h] = size.unwrap_or([p.w, p.d, p.h]);
    let stone = p.spec.top_rails;
    Object {
        id,
        kind: design::PRODUCT.into(),
        name: p.name.clone(),
        group: String::new(),
        x,
        y,
        z,
        rot: 0.0,
        w,
        d,
        h,
        color: "soi".into(),
        color2: "trang".into(),
        product: Some(Box::new(p)),
        spec,
        stone,
        stone_id: String::new(),
        skip: false,
        solo: false,
        trim: 0,
        link: [0, 0],
    }
}

fn decor_obj(id: u32, kind: &str, x: f64, y: f64, z: i64, size: Option<[i64; 3]>) -> Object {
    let e = scene::decor(kind).unwrap_or_else(|| panic!("thiếu decor {kind}"));
    let [w, d, h] = size.unwrap_or(e.size);
    Object {
        id,
        kind: kind.into(),
        name: e.name.into(),
        group: String::new(),
        x,
        y,
        z,
        rot: 0.0,
        w,
        d,
        h,
        color: e.color.into(),
        color2: String::new(),
        product: None,
        spec: None,
        stone: false,
        stone_id: String::new(),
        skip: false,
        solo: false,
        trim: 0,
        link: [0, 0],
    }
}

#[test]
fn all_v10_decor_models_have_valid_mount_geometry_and_materials() {
    let valid_mounts = ["san", "tuong", "mat", "khoang", "lo", "tren-bep", "guong-lavabo", "tran"];
    let valid_mats = [
        "chinh", "canh", "thung", "hau", "kinh", "kinhmau", "tranh", "may",
        "taynam", "inox", "inoxtoi", "inoxxam", "vang", "denmo", "nem", "goi", "goi2",
        "da", "go", "den", "trang", "xamtoi", "su", "suto", "kinhden", "vachbep",
        "chai", "man", "guong", "la", "la2", "dat", "than", "densang", "ledam",
        "chaoden", "nuoc", "vairem", "tuong",
    ];
    let must_have = [
        "may-rua-bat", "may-rua-bat-am", "lo-vi-song", "hut-mui-am", "chau-don", "tu-ruou-lanh", "may-loc-nuoc",
        "sen-cay", "sen-am", "vach-tam-thang", "lavabo-tron", "lavabo-am", "lavabo-doi", "lavabo-treo",
        "guong-led", "guong-tron", "bon-cau-treo", "bon-tam-oval", "gia-khan", "binh-nong-lanh", "may-say",
        "quat-tran", "den-tuong",
    ];
    for k in must_have {
        assert!(scene::decor(k).is_some(), "thiếu thiết bị mới trong scene::DECOR: {k}");
    }
    for e in scene::DECOR {
        assert!(valid_mounts.contains(&e.mount), "decor {} có mount không hợp lệ: {}", e.kind, e.mount);
        let prims = scene::decor_prims(e.kind, (e.size[0], e.size[1], e.size[2]));
        assert!(!prims.is_empty(), "decor {} không có khối 3D", e.kind);
        for pr in &prims {
            assert!(valid_mats.contains(&pr.m), "decor {} dùng vật liệu chưa khai báo: {}", e.kind, pr.m);
            assert!(pr.d.iter().all(|&v| v > 0), "decor {} có khối kích thước <= 0: {:?}", e.kind, pr.d);
        }
        // Kiểm tra không bị panic khi người dùng co nhỏ thiết bị
        let small = scene::decor_prims(e.kind, (220, 120, 220));
        assert!(!small.is_empty(), "decor {} lỗi khi thu nhỏ", e.kind);
    }
}

#[test]
fn v10_wood_cabinets_explode_price_cut_and_upgrade_cleanly() {
    let lib = seed::library();
    let book = &lib.book;
    let v10_ids = [
        "tu-tu-lanh", "tu-tu-lanh-nho", "cab-mrb", "tu-may-giat", "tu-lavabo-doi", "tu-guong-led",
    ];
    for id in v10_ids {
        let p = lib.products.iter().find(|x| x.id == id).unwrap_or_else(|| panic!("thiếu mẫu v10: {id}"));
        let x = calc::explode(&p.spec, p.w, p.d, p.h, book);
        assert!(!x.panels.is_empty(), "mẫu {id} phải có tấm ván thật");
        assert!(x.warnings.is_empty(), "mẫu {id} có cảnh báo bất thường: {:?}", x.warnings);
        let dr = drill(&x, book);
        assert!(dr.clashes.is_empty(), "mẫu {id} bị đụng lỗ khoan CNC: {:?}", dr.clashes);

        let prims = scene::product(&p.spec, (p.w, p.d, p.h), p.spec.top_rails, true, book);
        assert!(!prims.is_empty(), "mẫu {id} không có khối 3D");

        let item = baogia::edit::item_from(p, 0);
        let up = calc::unit_prices(&item, book);
        assert!(up.price > 0, "mẫu {id} chưa tính được đơn giá");

        // Đảm bảo tính báo giá & sơ đồ cắt ván cho đúng từng mẫu
        let d = Design {
            id: 1,
            name: id.into(),
            rooms: vec![test_room()],
            walls: vec![],
            objects: vec![prod_obj(&lib, 2, id, 2000.0, 400.0, p.elev, None, None)],
            customer: Default::default(),
            note: String::new(),
            next_id: 3,
        };
        let q = design::preview(&d, &lib, &seed::settings());
        let tot = calc::calc_quote(&q);
        assert!(tot.subtotal > 0, "mẫu {id} tổng tiền = 0");
        let plan = production::plan(&q, &tot);
        assert!(plan.boards.iter().map(|b| b.sheets()).sum::<usize>() > 0, "mẫu {id} không ra sơ đồ cắt ván");
    }

    // Nâng cấp từ v9 -> v10 chỉ bổ sung 6 mẫu v10, không hồi sinh mẫu cũ xưởng đã xoá.
    let mut old = seed::library();
    old.products.retain(|p| p.id != "bep-duoi" && !v10_ids.contains(&p.id.as_str()));
    seed::upgrade(&mut old, 9);
    assert!(old.products.iter().all(|p| p.id != "bep-duoi"), "không được hồi sinh mẫu xưởng đã xoá");
    for id in v10_ids {
        assert!(old.products.iter().any(|p| p.id == id), "nâng cấp v9→v10 thiếu mẫu {id}");
    }
}

#[test]
fn appliances_seated_in_void_bays_and_device_slots_emit_no_false_collisions() {
    let lib = seed::library();

    // 1) Tủ lạnh nằm gọn trong Tủ cao đặt tủ lạnh (`tu-tu-lanh`) -> 0 cảnh báo.
    let d_fridge = Design {
        id: 1,
        name: "Bếp tủ lạnh".into(),
        rooms: vec![test_room()],
        walls: vec![],
        objects: vec![
            prod_obj(&lib, 2, "tu-tu-lanh", 1500.0, 350.0, 0, None, None),
            decor_obj(3, "tu-lanh", 1500.0, 340.0, 0, Some([910, 680, 1780])),
        ],
        customer: Default::default(),
        note: String::new(),
        next_id: 4,
    };
    let w_fridge = design::warnings(&d_fridge);
    assert!(w_fridge.is_empty(), "tủ lạnh đặt trong tủ bao tủ lạnh không được báo va chạm: {w_fridge:?}");

    // 2) Máy rửa bát nằm gọn trong Khoang chờ máy rửa bát (`cab-mrb`) -> 0 cảnh báo.
    let d_mrb = Design {
        id: 1,
        name: "Khoang máy rửa bát".into(),
        rooms: vec![test_room()],
        walls: vec![],
        objects: vec![
            prod_obj(&lib, 2, "cab-mrb", 1500.0, 300.0, 0, None, None),
            decor_obj(3, "may-rua-bat", 1500.0, 290.0, 0, None),
        ],
        customer: Default::default(),
        note: String::new(),
        next_id: 4,
    };
    let w_mrb = design::warnings(&d_mrb);
    assert!(w_mrb.is_empty(), "máy rửa bát trong cab-mrb không được báo va chạm: {w_mrb:?}");

    // 3) Máy giặt + máy sấy xếp chồng trong Tủ cột giặt sấy (`tu-may-giat`) -> 0 cảnh báo.
    let d_laundry = Design {
        id: 1,
        name: "Cột giặt sấy".into(),
        rooms: vec![test_room()],
        walls: vec![],
        objects: vec![
            prod_obj(&lib, 2, "tu-may-giat", 1500.0, 340.0, 0, None, None),
            decor_obj(3, "may-giat", 1500.0, 300.0, 0, None),
            decor_obj(4, "may-say", 1500.0, 300.0, 850, None),
        ],
        customer: Default::default(),
        note: String::new(),
        next_id: 5,
    };
    let w_laundry = design::warnings(&d_laundry);
    assert!(w_laundry.is_empty(), "máy giặt + máy sấy xếp chồng trong tu-may-giat không được báo va chạm: {w_laundry:?}");

    // 4) Máy rửa bát đặt ĐÈ vào khoang CÓ THÙNG (không phải `void`) của `bep-duoi` -> PHẢI báo va chạm.
    let mut solid_spec = lib.products.iter().find(|p| p.id == "bep-duoi").unwrap().spec.clone();
    solid_spec.cabins = vec![
        Cabin { w: 620, zones: vec![Zone { kind: ZoneKind::Door, n: 1, ..Zone::default() }], ..Cabin::default() },
        Cabin { zones: vec![Zone { kind: ZoneKind::Door, n: 2, ..Zone::default() }], ..Cabin::default() },
    ];
    let d_bad = Design {
        id: 1,
        name: "Va chạm thật".into(),
        rooms: vec![test_room()],
        walls: vec![],
        objects: vec![
            prod_obj(&lib, 2, "bep-duoi", 1500.0, 300.0, 0, Some([1800, 600, 810]), Some(solid_spec)),
            decor_obj(3, "may-rua-bat", 910.0, 290.0, 0, None),
        ],
        customer: Default::default(),
        note: String::new(),
        next_id: 4,
    };
    let w_bad = design::warnings(&d_bad);
    assert!(w_bad.iter().any(|w| w.text.contains("chồng lên")), "đặt máy rửa bát đè khoang kín phải báo chồng lên: {w_bad:?}");

    // 5) Cả 3 bộ Combo mới đặt vào phòng đều sạch 0 cảnh báo va chạm!
    let list = combos::builtin_combos(&lib);
    for cid in ["cb-bep-tu-lanh", "cb-wc-master", "cb-giat-say"] {
        let c = list.iter().find(|x| x.id == cid).unwrap_or_else(|| panic!("thiếu combo {cid}"));
        let mut d = Design {
            id: 1,
            name: c.name.clone(),
            rooms: vec![test_room()],
            walls: vec![],
            objects: vec![],
            customer: Default::default(),
            note: String::new(),
            next_id: 2,
        };
        for pc in &c.pieces {
            let oid = d.next_id;
            d.next_id += 1;
            let prod = if pc.kind == design::PRODUCT {
                Some(Box::new(lib.products.iter().find(|p| p.id == pc.product).unwrap().clone()))
            } else {
                None
            };
            d.objects.push(Object {
                id: oid,
                kind: pc.kind.clone(),
                name: pc.name.clone(),
                group: cid.into(),
                x: 3000.0 + pc.dx,
                y: 800.0 + pc.dy,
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
                stone_id: String::new(),
                skip: false,
                solo: false,
                trim: 0,
                link: [0, 0],
            });
        }
        let ws = design::warnings(&d);
        assert!(ws.is_empty(), "combo {cid} không được sinh cảnh báo khi đặt trong phòng: {ws:?}");
    }
}

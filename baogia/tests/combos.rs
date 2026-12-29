//! Kiểm tra thư viện v8 (10 mẫu mới), 6 phong cách áp nhanh, 15 bộ Combo mẫu và CRUD Combo của xưởng.

use axum::{Router, body::Body, extract::connect_info::MockConnectInfo, http::{Request, StatusCode}};
use baogia::{
    calc, combos, design::{self, Design, Object, Room}, model::*, production, scene, seed,
    store::Store, web,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::{net::SocketAddr, path::PathBuf};
use tower::ServiceExt;

struct Env {
    dir: PathBuf,
    local: Router,
}
impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn env(name: &str) -> Env {
    let dir = std::env::temp_dir().join(format!("baogia-combos-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let app = web::router(web::App::new(Store::open(&dir).unwrap(), dir.clone(), vec![]));
    let local = app.layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000))));
    Env { dir, local }
}

async fn req(r: &Router, method: &str, url: &str, body: Option<Value>) -> (StatusCode, String) {
    let mut b = Request::builder().method(method).uri(url).header("host", "localhost:8686");
    let raw = if let Some(v) = body {
        b = b.header("content-type", "application/json");
        Body::from(v.to_string())
    } else {
        Body::empty()
    };
    let (parts, body) = r.clone().oneshot(b.body(raw).unwrap()).await.unwrap().into_parts();
    let bytes = body.collect().await.unwrap().to_bytes().to_vec();
    (parts.status, String::from_utf8_lossy(&bytes).into_owned())
}

#[test]
fn v8_library_adds_all_10_models_and_keeps_upgrade_non_destructive() {
    let lib = seed::library();
    let v8_ids = [
        "bep-duoi-may", "bep-tren-may", "bep-tren-kinh", "dao-bep-lam",
        "tu-ao-kinh", "tu-ao-am", "dao-ao", "tu-giay-ghe", "tu-lavabo-lam", "tu-cau-thang",
    ];
    for id in v8_ids {
        let p = lib.products.iter().find(|x| x.id == id).unwrap_or_else(|| panic!("thiếu mẫu v8: {id}"));
        let prims = scene::product(&p.spec, (p.w, p.d, p.h), p.spec.top_rails, p.cost_mode == CostMode::Spec, &lib.book);
        assert!(!prims.is_empty(), "mẫu {id} không có khối 3D");
        let item = baogia::edit::item_from(p, 0);
        let up = calc::unit_prices(&item, &lib.book);
        assert!(up.price > 0, "mẫu {id} chưa tính được đơn giá");
    }

    // Nâng cấp từ v7 lên v8 không hồi sinh mẫu cũ đã bị xưởng xoá
    let mut old = seed::library();
    old.products.retain(|p| p.id != "bep-duoi" && !v8_ids.contains(&p.id.as_str()));
    seed::upgrade(&mut old, 7);
    assert!(old.products.iter().all(|p| p.id != "bep-duoi"), "không được hồi sinh mẫu xưởng đã xoá");
    for id in v8_ids {
        assert!(old.products.iter().any(|p| p.id == id), "nâng cấp v7→v8 thiếu mẫu {id}");
    }
}

#[test]
fn all_18_builtin_combos_are_valid_priced_and_cuttable() {
    let lib = seed::library();
    let list = combos::builtin_combos(&lib);
    assert_eq!(list.len(), 18, "phải có đủ 18 bộ combo dựng sẵn");

    for c in &list {
        assert!(!c.pieces.is_empty(), "combo {} trống", c.id);
        let card = combos::combo_card(c, &lib);
        let size = card["size"].as_array().unwrap();
        assert!(size[0].as_i64().unwrap() >= 500 && size[1].as_i64().unwrap() >= 200 && size[2].as_i64().unwrap() >= 500, "combo {} kích thước lỗi: {size:?}", c.id);
        assert!(card["count"].as_u64().unwrap() >= 1, "combo {} không có tủ gỗ", c.id);
        assert!(card["price"].as_str().unwrap().starts_with('~'), "combo {} thiếu giá ước tính: {}", c.id, card["price"]);
        let preview = card["preview"].as_array().unwrap();
        assert_eq!(preview.len(), c.pieces.len(), "combo {} thiếu mảnh preview", c.id);
        for pc in preview {
            assert!(!pc["prims"].as_array().unwrap().is_empty(), "combo {} có mảnh rỗng prims", c.id);
        }

        // Đặt combo vào một phòng rộng 6000×5000 rồi kiểm tra Báo giá + Bảng cắt ván
        let mut d = Design {
            id: 1,
            name: format!("Test {}", c.name),
            rooms: vec![Room {
                id: 1,
                name: "Phòng thử".into(),
                pts: vec![[0, 0], [6000, 0], [6000, 5000], [0, 5000]],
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
            objects: vec![],
            customer: Default::default(),
            note: String::new(),
            next_id: 2,
        };
        for pc in &c.pieces {
            let id = d.next_id;
            d.next_id += 1;
            let prod = if pc.kind == design::PRODUCT {
                Some(Box::new(lib.products.iter().find(|p| p.id == pc.product).unwrap().clone()))
            } else {
                None
            };
            d.objects.push(Object {
                id,
                kind: pc.kind.clone(),
                name: pc.name.clone(),
                group: format!("cb-{}", c.id),
                x: 3000.0 + pc.dx,
                y: 2500.0 + pc.dy,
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
        let quote = design::preview(&d, &lib, &seed::settings());
        let totals = calc::calc_quote(&quote);
        assert!(totals.subtotal > 0, "combo {} cho tổng báo giá bằng 0", c.id);
        let prod_plan = production::plan(&quote, &totals);
        assert!(prod_plan.boards.iter().map(|b| b.sheets()).sum::<usize>() > 0, "combo {} không sinh sơ đồ cắt ván", c.id);
    }
}

#[test]
fn all_6_style_presets_resolve_valid_boards_edges_and_colors() {
    let lib = seed::library();
    let presets = combos::style_presets(&lib.book);
    assert_eq!(presets.len(), 6);
    for p in &presets {
        let id = p["id"].as_str().unwrap();
        let fb = p["frontBoard"].as_str().unwrap();
        let ub = p["upperFrontBoard"].as_str().unwrap();
        let cb = p["carcassBoard"].as_str().unwrap();
        assert!(lib.book.board(fb).is_some(), "preset {id} frontBoard không tồn tại: {fb}");
        assert!(lib.book.board(ub).is_some(), "preset {id} upperFrontBoard không tồn tại: {ub}");
        assert!(lib.book.board(cb).is_some(), "preset {id} carcassBoard không tồn tại: {cb}");
        let sw = p["swatches"].as_array().unwrap();
        assert_eq!(sw.len(), 2);
        assert!(sw[0].as_str().unwrap().starts_with('#'));
        assert!(sw[1].as_str().unwrap().starts_with('#'));
    }
}

#[tokio::test]
async fn custom_combo_http_crud_and_group_roundtrip() {
    let e = env("http");
    // Tạo căn hộ mẫu để có /thiet-ke/1
    let (s, _) = req(&e.local, "POST", "/thiet-ke", None).await;
    assert_ne!(s, StatusCode::INTERNAL_SERVER_ERROR);
    let b = Request::builder()
        .method("POST")
        .uri("/thiet-ke")
        .header("host", "localhost:8686")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("op=act&k=sample&v="))
        .unwrap();
    let res = e.local.clone().oneshot(b).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers().get("x-goto").unwrap(), "/thiet-ke/1");

    // 1. GET /thiet-ke/1/du-lieu trả về đủ 18 combo mẫu và 6 phong cách
    let (s, txt) = req(&e.local, "GET", "/thiet-ke/1/du-lieu", None).await;
    assert_eq!(s, StatusCode::OK);
    let data: Value = serde_json::from_str(&txt).unwrap();
    assert_eq!(data["combos"].as_array().unwrap().len(), 18);
    assert_eq!(data["stylePresets"].as_array().unwrap().len(), 6);

    // 2. Lưu Combo của xưởng qua POST /thiet-ke/combo (tự chuẩn hoá dx, dy về tâm)
    let custom_payload = json!({
        "name": "Bếp xưởng mẫu A",
        "desc": "2 tủ thử",
        "pieces": [
            { "kind": "sp", "product": "bep-duoi", "dx": 1000.0, "dy": 500.0, "z": 0, "rot": 0.0, "w": 2400, "d": 600, "h": 810, "color": "soi", "color2": "trang", "stone": true },
            { "kind": "sp", "product": "bep-tren", "dx": 1000.0, "dy": 375.0, "z": 1450, "rot": 0.0, "w": 2400, "d": 350, "h": 800, "color": "trang", "color2": "trang", "stone": false }
        ]
    });
    let (s, saved_txt) = req(&e.local, "POST", "/thiet-ke/combo", Some(custom_payload)).await;
    assert_eq!(s, StatusCode::OK, "lưu combo lỗi: {saved_txt}");
    let saved: Value = serde_json::from_str(&saved_txt).unwrap();
    let cid = saved["combo"]["id"].as_str().unwrap().to_string();
    assert!(cid.starts_with("cbx-"));
    assert_eq!(saved["combo"]["custom"], true);
    assert_eq!(saved["combo"]["group"], "Combo của xưởng");
    // Kiểm tra chuẩn hoá tâm: dx của cả hai tủ có cùng x=1000 nên sau chuẩn hoá dx = 0.0
    assert_eq!(saved["combo"]["pieces"][0]["dx"].as_f64().unwrap(), 0.0);

    // Kiểm tra xuất hiện trong /du-lieu (18 + 1 = 19)
    let (s, txt2) = req(&e.local, "GET", "/thiet-ke/1/du-lieu", None).await;
    assert_eq!(s, StatusCode::OK);
    let data2: Value = serde_json::from_str(&txt2).unwrap();
    assert_eq!(data2["combos"].as_array().unwrap().len(), 19);

    // 3. Từ chối payload lỗi
    let (s, _) = req(&e.local, "POST", "/thiet-ke/combo", Some(json!({ "name": "   ", "pieces": [] }))).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = req(&e.local, "POST", "/thiet-ke/combo", Some(json!({
        "name": "Lỗi SP",
        "pieces": [{ "kind": "sp", "product": "khong-ton-tai", "dx": 0.0, "dy": 0.0, "z": 0, "rot": 0.0, "w": 600, "d": 600, "h": 800 }]
    }))).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // 4. Xoá Combo của xưởng qua POST /thiet-ke/combo/xoa
    let (s, _) = req(&e.local, "POST", "/thiet-ke/combo/xoa", Some(json!({ "id": cid }))).await;
    assert_eq!(s, StatusCode::OK);
    let (_, txt3) = req(&e.local, "GET", "/thiet-ke/1/du-lieu", None).await;
    let data3: Value = serde_json::from_str(&txt3).unwrap();
    assert_eq!(data3["combos"].as_array().unwrap().len(), 18);

    // 5. Object.group lưu và đọc lại nguyên vẹn qua PUT /thiet-ke/1
    let mut design_val = data3["design"].clone();
    design_val["objects"][0]["group"] = json!("cb-test-99");
    let rev = data3["rev"].as_i64().unwrap();
    let (s, put_txt) = req(&e.local, "PUT", "/thiet-ke/1", Some(json!({ "rev": rev, "design": design_val }))).await;
    assert_eq!(s, StatusCode::OK, "PUT /thiet-ke/1 lỗi: {put_txt}");
    let (_, txt4) = req(&e.local, "GET", "/thiet-ke/1/du-lieu", None).await;
    let data4: Value = serde_json::from_str(&txt4).unwrap();
    assert_eq!(data4["design"]["objects"][0]["group"], "cb-test-99");
}

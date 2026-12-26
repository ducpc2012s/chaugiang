//! Kiểm thử tích hợp toàn luồng cho hệ thống giá, mã màu ván hãng, bóc tách BOM 3D,
//! đồng bộ 2 chiều và di trú dữ liệu từ phiên bản cũ.

use axum::{
    Router,
    body::Body,
    extract::connect_info::MockConnectInfo,
    http::{Request, Response, StatusCode},
};
use baogia::{
    cabin::{Cabin, Zone, ZoneKind},
    calc::*,
    design::*,
    edit,
    model::*,
    money::fmt_money,
    production,
    seed,
    store::Store,
    style::{DoorStyle, Pull, Rack},
    web,
    xlsx,
};
use calamine::{Data, Reader, Xlsx};
use http_body_util::BodyExt;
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
    let dir = std::env::temp_dir().join(format!("baogia-sync-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let app = web::router(web::App::new(Store::open(&dir).unwrap(), dir.clone(), vec![]));
    Env { dir, local: app.layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000)))) }
}

async fn call(r: &Router, method: &str, url: &str, headers: &[(&str, &str)], body: impl Into<Body>) -> (Response<()>, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(url).header("host", "localhost:8686");
    if !headers.iter().any(|h| h.0 == "content-type") {
        req = req.header("content-type", "application/x-www-form-urlencoded");
    }
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let (parts, body) = r.clone().oneshot(req.body(body.into()).unwrap()).await.unwrap().into_parts();
    (Response::from_parts(parts, ()), body.collect().await.unwrap().to_bytes().to_vec())
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

async fn send(e: &Env, url: &str, op: &str, k: &str, v: &str) -> (StatusCode, String) {
    let (r, b) = call(&e.local, "POST", url, &[], format!("op={op}&k={}&v={}", enc(k), enc(v))).await;
    (r.status(), String::from_utf8(b).unwrap())
}

async fn ok(e: &Env, url: &str, op: &str, k: &str, v: &str) -> String {
    let (s, b) = send(e, url, op, k, v).await;
    assert_eq!(s, 200, "{op} {k}={v}: {b}");
    b
}

async fn get(e: &Env, url: &str) -> (StatusCode, String) {
    let (r, b) = call(&e.local, "GET", url, &[], "").await;
    (r.status(), String::from_utf8_lossy(&b).into_owned())
}

fn room(id: u32, name: &str, x: i64, y: i64, w: i64, l: i64) -> Room {
    Room {
        id,
        name: name.into(),
        pts: vec![[x, y], [x + w, y], [x + w, y + l], [x, y + l]],
        h: 2700,
        thick: 100,
        wall: "#ffffff".into(),
        floor: "go-soi".into(),
        ..Room::default()
    }
}

fn obj(id: u32, lib: &Library, pid: &str, x: f64, y: f64) -> Object {
    let p = lib.products.iter().find(|p| p.id == pid).unwrap();
    Object {
        id,
        kind: PRODUCT.into(),
        x,
        y,
        z: p.elev,
        w: p.w,
        d: p.d,
        h: p.h,
        product: Some(Box::new(p.clone())),
        stone: p.spec.top_rails,
        ..Object::default()
    }
}

/// 1. Mã màu ván hãng kèm giá riêng đi xuyên suốt từ Bảng giá → 3D → Báo giá → Cắt ván → Excel.
#[tokio::test]
async fn brand_color_sku_pricing_syncs_across_quote_production_and_excel() {
    let lib = seed::library();
    // Hai tủ áo giống hệt nhau: một tủ dùng An Cường MS 388 EV (740k/tấm), một tủ dùng MS 101 SH (640k/tấm).
    let mut a = obj(10, &lib, "tu-ao", 1000.0, 300.0);
    a.color = "ac-388ev".into();
    a.color2 = "trang".into();
    let mut b = obj(11, &lib, "tu-ao", 4000.0, 300.0);
    b.color = "ac-101sh".into();
    b.color2 = "trang".into();
    let mut d = Design { name: "So sánh mã màu".into(), rooms: vec![room(1, "Ngủ", 0, 0, 7000, 4000)], objects: vec![a, b], next_id: 20, ..Design::default() };
    check_with_book(&mut d, &lib.book).unwrap();

    let ia = item_of(&d.objects[0], &lib).unwrap();
    let ib = item_of(&d.objects[1], &lib).unwrap();
    assert_eq!(ia.price_mode, PriceMode::Cost, "mã màu hãng có giá riêng phải tự chuyển sang giá vốn + lợi nhuận");
    assert_eq!(ib.price_mode, PriceMode::Cost);
    assert!(ia.desc.contains("MS 388 EV"), "{}", ia.desc);
    assert!(ib.desc.contains("MS 101 SH"), "{}", ib.desc);

    let ca = calc_item(&ia, &lib.book);
    let cb = calc_item(&ib, &lib.book);
    assert!(ca.cost_total.unwrap() > cb.cost_total.unwrap(), "MS 388 EV (740k) phải đắt hơn MS 101 SH (640k)");
    assert!(ca.amount > cb.amount);

    // Sản xuất & cắt ván: tách đúng từng mã màu, giữ nguyên chữ hoa mã hãng, không đè giá hậu 9mm.
    let q = preview(&d, &lib, &seed::settings());
    let qc = calc_quote(&q);
    let prod = production::plan(&q, &qc);
    let p388 = prod.boards.iter().find(|bp| bp.color_id == "ac-388ev").expect("thiếu tấm MS 388 EV");
    let p101 = prod.boards.iter().find(|bp| bp.color_id == "ac-101sh").expect("thiếu tấm MS 101 SH");
    assert!(p388.title().contains("MS 388 EV"), "{}", p388.title());
    assert!(p101.title().contains("MS 101 SH"), "{}", p101.title());
    assert_eq!(p388.unit_price, 740_000);
    assert_eq!(p101.unit_price, 640_000);
    assert_eq!(p388.purchase(), p388.sheets() as i64 * 740_000);
    // Hậu 9mm không bị gán giá tấm 17mm của mã màu hãng.
    let back = prod.boards.iter().find(|bp| bp.board.id == "mdf9").expect("thiếu hậu mdf9");
    assert_eq!(back.unit_price, lib.book.board("mdf9").unwrap().price);

    // Xuất Excel sản xuất: tab Vật tư khớp đúng số tiền mua tấm theo từng mã màu hãng.
    let bytes = xlsx::production(&q, &prod).unwrap();
    let mut wb: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let sheet = wb.worksheet_range("Vật tư").unwrap();
    let find_purchase = |sku: &str| {
        sheet.rows().find(|r| r[0].to_string().contains(sku)).map(|r| {
            let num = |c: &Data| match c {
                Data::Float(f) => *f as i64,
                Data::Int(i) => *i,
                other => panic!("unexpected cell {other:?}"),
            };
            (num(&r[3]), num(&r[4]))
        })
    };
    assert_eq!(find_purchase("MS 388 EV"), Some((740_000, p388.purchase())));
    assert_eq!(find_purchase("MS 101 SH"), Some((640_000, p101.purchase())));

    // Luồng HTTP: thêm mã màu mới trong Bảng giá, chọn trên Báo giá -> tự đổi ván + nẹp tương ứng, và chặn xoá ván đang gắn với mã màu.
    let e = env("color-http");
    let page = ok(&e, "/bang-gia?nhom=mau-van", "act", "add:color", "").await;
    assert!(page.contains("MS mới"));
    assert_eq!(send(&e, "/bang-gia?nhom=van", "act", "del:board:acr18", "").await.0, StatusCode::UNPROCESSABLE_ENTITY);

    ok(&e, "/", "act", "new", "").await;
    ok(&e, "/bao-gia/1", "act", "add:1:tu-ao", "").await;
    let qpage = ok(&e, "/bao-gia/1?sel=2", "set", "item.2.color0", "ac-parc01").await;
    // PARC 01 gắn ván acr18 và nẹp acr -> chọn màu tự đồng bộ ván cánh sang Acrylic.
    assert!(qpage.contains("PARC 01") && qpage.contains("Acrylic"));
}

/// 2. Vẽ đủ thành phần trong 3D: tủ dưới + đá + khoang chia riêng (ngăn kéo, LED, giá ly, cánh kính, phụ kiện thêm)
///    + tủ trên treo tường (bát treo tự đếm theo số khoang) + tủ áo có suốt treo + phòng lát gạch vs sàn gỗ.
#[test]
fn full_3d_bom_extraction_covers_all_drawn_components() {
    let lib = seed::library();
    let mut kitchen = obj(10, &lib, "bep-duoi", 1500.0, 300.0);
    kitchen.w = 2400;
    kitchen.color = "ac-388ev".into();
    kitchen.color2 = "trang".into();
    let mut kspec = kitchen.product.as_ref().unwrap().spec.clone();
    kspec.cabins = vec![
        Cabin { w: 800, zones: vec![Zone { kind: ZoneKind::Drawer, n: 4, ..Zone::default() }], ..Cabin::default() },
        Cabin { w: 800, zones: vec![Zone { kind: ZoneKind::Door, n: 2, shelves: 1, front: "kinh".into(), led: true, ..Zone::default() }], ..Cabin::default() },
        Cabin { w: 0, zones: vec![Zone { kind: ZoneKind::Open, rack: Rack::Stems, led: true, ..Zone::default() }], ..Cabin::default() },
    ];
    kspec.extras.push(ExtraHw { hw: "tay-nang".into(), qty: 1 });
    kitchen.spec = Some(kspec);

    // Tủ treo tường: mở rộng từ 1000 mm (2 khoang) lên 2400 mm (4 khoang) -> số bộ bát treo tự tăng tương ứng.
    let mut upper_small = obj(11, &lib, "bep-tren", 500.0, 175.0);
    upper_small.w = 1000;
    let mut upper_wide = obj(12, &lib, "bep-tren", 1500.0, 175.0);
    upper_wide.w = 2400;
    let ex_small = explode(&item_of(&upper_small, &lib).unwrap().spec, upper_small.w, upper_small.d, upper_small.h, &lib.book);
    let ex_wide = explode(&item_of(&upper_wide, &lib).unwrap().spec, upper_wide.w, upper_wide.d, upper_wide.h, &lib.book);
    let brackets = |x: &Exploded| x.hardware.iter().filter(|(h, _)| h == "bat-treo").map(|(_, q)| *q).sum::<i64>();
    assert!(brackets(&ex_small) >= 2 && brackets(&ex_wide) > brackets(&ex_small), "small={} wide={}", brackets(&ex_small), brackets(&ex_wide));

    // Tủ áo chia khoang có 2 ô suốt treo -> tự đếm đúng 2 cây suốt treo áo.
    let wardrobe = obj(13, &lib, "tu-ao-khoang", 1500.0, 3800.0);
    let ex_w = explode(&item_of(&wardrobe, &lib).unwrap().spec, wardrobe.w, wardrobe.d, wardrobe.h, &lib.book);
    let rods: i64 = ex_w.hardware.iter().filter(|(h, _)| h == "treo-ao").map(|(_, q)| *q).sum();
    assert_eq!(rods, 2, "tủ áo 2 khoang suốt treo phải đếm đúng 2 cây suốt treo");

    // Phòng bếp lát gỗ, phòng WC lát gạch -> tự ánh xạ sang san-go và san-gach.
    let mut r_bep = room(1, "Bếp", 0, 0, 5000, 3500);
    r_bep.floor = "go-soi".into();
    r_bep.finish.floor = true;
    let mut r_wc = room(2, "WC", 5100, 0, 2000, 2000);
    r_wc.floor = "gach-xam".into();
    r_wc.finish.floor = true;

    let d = Design {
        name: "BOM đầy đủ".into(),
        rooms: vec![r_bep, r_wc],
        objects: vec![kitchen, upper_wide, wardrobe],
        next_id: 20,
        ..Design::default()
    };
    let groups = items(&d, &lib);
    assert!(groups[0].items.iter().any(|i| i.product_id == "san-go"), "phòng lát gỗ phải ra Sàn gỗ công nghiệp");
    assert!(groups[1].items.iter().any(|i| i.product_id == "san-gach"), "phòng lát gạch phải ra Gạch lát nền");

    let k_item = groups[0].items.iter().find(|i| i.src.contains(&"o10".to_string())).unwrap();
    let k_calc = calc_item(k_item, &lib.book);
    let ex = k_calc.exploded.as_ref().unwrap();
    assert!(ex.hardware.iter().any(|(h, q)| h == "led" && *q >= 2), "thiếu đèn LED khoang: {:?}", ex.hardware);
    assert!(ex.hardware.iter().any(|(h, q)| h == "treo-ly" && *q >= 1), "thiếu thanh treo ly: {:?}", ex.hardware);
    assert!(ex.hardware.iter().any(|(h, q)| h == "ray-bi" && *q >= 4), "thiếu ray ngăn kéo: {:?}", ex.hardware);
    assert!(ex.hardware.iter().any(|(h, q)| h == "tay-nang" && *q >= 1), "thiếu phụ kiện gắn thêm: {:?}", ex.hardware);
    assert!(ex.parts.iter().any(|p| p.board == "kinh"), "thiếu cánh kính ô riêng");
    assert!(k_item.desc.contains("MS 388 EV") && k_item.desc.contains("LED"), "{}", k_item.desc);

    // design::info() trả về Live BOM và giá vốn đầy đủ cho giao diện 3D.
    let info_json = info(&d, &lib, &seed::settings());
    let o10 = &info_json["objects"]["10"];
    assert!(o10["bom"]["parts"].as_i64().unwrap() > 10);
    assert!(!o10["bom"]["lines"].as_array().unwrap().is_empty());
    assert!(o10["unit_cost"].is_string());
    assert_eq!(o10["missing_cost"], false);
}

/// 3. Tự động chuyển sang PriceMode::Cost khi tủ md/m² bị tuỳ biến cấu tạo, chiều không đo, hoặc màu hãng có giá riêng;
///    giữ nguyên PriceMode::List khi chỉ đổi chiều đo chuẩn.
#[test]
fn customized_measured_cabinet_auto_switches_to_bom_cost_mode() {
    let lib = seed::library();

    // Tủ bếp dưới (md): chỉ đổi dài w -> giữ PriceMode::List.
    let mut o = obj(1, &lib, "bep-duoi", 0.0, 0.0);
    o.w = 2800;
    assert_eq!(item_of(&o, &lib).unwrap().price_mode, PriceMode::List);

    // Đổi sâu d hoặc cao h -> tự chuyển PriceMode::Cost.
    let mut deep = o.clone();
    deep.d = 680;
    assert_eq!(item_of(&deep, &lib).unwrap().price_mode, PriceMode::Cost);
    let mut tall = o.clone();
    tall.h = 880;
    assert_eq!(item_of(&tall, &lib).unwrap().price_mode, PriceMode::Cost);

    // Đổi cấu tạo (thêm khoang ngăn kéo, kiểu cánh, tay nắm, dán cạnh 4 mặt, treo tường) -> PriceMode::Cost.
    let base_spec = o.product.as_ref().unwrap().spec.clone();
    for mutate in [
        Box::new(|s: &mut Spec| s.drawer_modules = 2) as Box<dyn Fn(&mut Spec)>,
        Box::new(|s: &mut Spec| s.shelves = 3),
        Box::new(|s: &mut Spec| s.band_all = true),
        Box::new(|s: &mut Spec| s.wall_mount = true),
        Box::new(|s: &mut Spec| s.style = DoorStyle::Shaker),
        Box::new(|s: &mut Spec| s.pull = Pull::Gola),
    ] {
        let mut custom = o.clone();
        let mut s = base_spec.clone();
        mutate(&mut s);
        custom.spec = Some(s);
        assert_eq!(item_of(&custom, &lib).unwrap().price_mode, PriceMode::Cost);
    }

    // Đổi sang mã màu hãng có giá riêng -> PriceMode::Cost.
    let mut branded = o.clone();
    branded.color = "ac-388ev".into();
    assert_eq!(item_of(&branded, &lib).unwrap().price_mode, PriceMode::Cost);

    // Tủ áo (m²): chỉ đổi w -> List; đổi h > 2400 (kịch trần tách 2 thùng) hoặc đổi sâu -> Cost.
    let mut w = obj(2, &lib, "tu-ao", 0.0, 0.0);
    w.w = 2600;
    assert_eq!(item_of(&w, &lib).unwrap().price_mode, PriceMode::List);
    let mut w_tall = w.clone();
    w_tall.h = 2650;
    assert_eq!(item_of(&w_tall, &lib).unwrap().price_mode, PriceMode::Cost);
    let mut w_deep = w.clone();
    w_deep.d = 650;
    assert_eq!(item_of(&w_deep, &lib).unwrap().price_mode, PriceMode::Cost);
}

/// 4. Thiếu vật tư hoặc vật tư có giá nhập = 0 đ tuyệt đối không bao giờ ra giá vốn ảo.
#[test]
fn missing_or_zero_price_materials_never_fake_cost() {
    let lib = seed::library();
    let p = lib.products.iter().find(|p| p.id == "bep-duoi").unwrap();
    let item = edit::item_from(p, 1);

    // Ván có giá = 0 đ.
    let mut b1 = lib.book.clone();
    b1.boards.iter_mut().find(|b| b.id == "mdf17t").unwrap().price = 0;
    let c1 = calc_item(&item, &b1);
    assert!(c1.cost_total.is_none());
    assert!(c1.warnings.iter().any(|w| w.contains("giá nhập 0 đ")), "{:?}", c1.warnings);

    // Nẹp bị xoá khỏi bảng giá.
    let mut b2 = lib.book.clone();
    b2.edges.retain(|e| e.id != "pvc1");
    let c2 = calc_item(&item, &b2);
    assert!(c2.cost_total.is_none());
    assert!(c2.warnings.iter().any(|w| w.contains("nẹp") || w.contains("Nẹp")), "{:?}", c2.warnings);

    // Phụ kiện bản lề có giá = 0 đ.
    let mut b3 = lib.book.clone();
    b3.hardware.iter_mut().find(|h| h.id == "bl-pt").unwrap().price = 0;
    let c3 = calc_item(&item, &b3);
    assert!(c3.cost_total.is_none());
    assert!(c3.warnings.iter().any(|w| w.contains("giá nhập 0 đ")), "{:?}", c3.warnings);

    // Báo giá có 1 dòng thiếu giá vốn -> tổng hợp báo without_cost = 1 và profit() = None.
    let mut q = preview(&Design { rooms: vec![room(1, "Bếp", 0, 0, 4000, 3000)], objects: vec![obj(10, &lib, "bep-duoi", 1000.0, 300.0)], ..Design::default() }, &lib, &seed::settings());
    q.book = b3;
    let qc = calc_quote(&q);
    assert!(qc.without_cost >= 1 && qc.profit().is_none());
}

/// 5. Gộp cấu tạo 3 chiều theo từng trường: sửa thêm phụ kiện/chi tiết trong Báo giá + đổi kích thước/ván/khoang trong 3D không bị ghi đè lẫn nhau.
#[test]
fn three_way_field_level_spec_merge_preserves_quote_edits() {
    let lib = seed::library();
    let mut d = Design {
        name: "Gộp 3 chiều".into(),
        rooms: vec![room(1, "Bếp", 0, 0, 5000, 3500)],
        objects: vec![obj(10, &lib, "bep-duoi", 1500.0, 300.0)],
        next_id: 20,
        ..Design::default()
    };
    let mut q = preview(&d, &lib, &seed::settings());
    q.sections.clear();
    apply(&d, &lib, &mut q).unwrap();

    let id = q.sections[0].items[0].id;
    let mut l_mut = lib.clone();
    // Người dùng sửa tay trong Báo giá: thêm phụ kiện, thêm chi tiết ván, đổi tên & chốt đơn giá riêng.
    edit::act_quote(&mut q, &mut l_mut, &format!("hwadd:{id}:led")).unwrap();
    edit::act_quote(&mut q, &mut l_mut, &format!("partadd:{id}")).unwrap();
    edit::set_quote(&mut q, &format!("part.{id}.0.name"), "Tấm ốp hông thêm").unwrap();
    edit::set_quote(&mut q, &format!("part.{id}.0.l"), "800").unwrap();
    edit::set_quote(&mut q, &format!("part.{id}.0.w"), "600").unwrap();
    edit::set_quote(&mut q, &format!("item.{id}.name"), "Tủ bếp dưới anh Minh").unwrap();
    edit::set_quote(&mut q, &format!("item.{id}.unit_price"), "3.350.000").unwrap();

    // Khi 3D chưa đổi gì, apply() phải báo không có thay đổi (stale = false).
    assert!(!apply(&d, &lib, &mut q.clone()).unwrap().any());

    // Trong 3D: kéo dài tủ 2400 mm, đổi cánh sang Acrylic và chia khoang riêng.
    d.objects[0].w = 2400;
    let mut s = d.objects[0].product.as_ref().unwrap().spec.clone();
    s.front = "acr18".into();
    s.front_edge = "acr".into();
    s.cabins = vec![
        Cabin { w: 800, zones: vec![Zone { kind: ZoneKind::Drawer, n: 3, ..Zone::default() }], ..Cabin::default() },
        Cabin { w: 0, zones: vec![Zone { kind: ZoneKind::Door, n: 2, shelves: 1, ..Zone::default() }], ..Cabin::default() },
    ];
    d.objects[0].spec = Some(s);

    let ch = apply(&d, &lib, &mut q).unwrap();
    // Cả tủ bếp dưới lẫn dòng mặt đá ăn theo chiều dài tủ đều được cập nhật.
    assert_eq!(ch.updated, 2);
    let it = &q.sections[0].items[0];
    // Các trường đổi ở 3D đã cập nhật:
    assert_eq!(it.w, 2400);
    assert_eq!(it.spec.front, "acr18");
    assert_eq!(it.spec.cabins.len(), 2);
    // Các trường sửa tay trong Báo giá vẫn được bảo toàn nguyên vẹn:
    assert_eq!(it.name, "Tủ bếp dưới anh Minh");
    assert_eq!(it.unit_price, 3_350_000);
    assert_eq!(it.spec.extras.len(), 1);
    assert_eq!(it.spec.extras[0].hw, "led");
    assert_eq!(it.spec.parts.len(), 1);
    assert_eq!(it.spec.parts[0].name, "Tấm ốp hông thêm");
}

/// 6. Đồng bộ 2 chiều qua HTTP: library_rev tăng khi sửa Bảng giá, đồng bộ báo giá nháp không chạm báo giá đã khoá,
///    xem trước chênh lệch 3D, kéo thay đổi từ 3D trong Báo giá, và so sánh tiền mua nguyên tấm không lộ ra bản in khách.
#[tokio::test]
async fn bidirectional_sync_library_rev_draft_sync_and_locked_quote_protection() {
    let e = env("bidir");
    // Tạo thiết kế mẫu và lập Báo giá #1 (Đang soạn).
    let (r, _) = call(&e.local, "POST", "/thiet-ke", &[], "op=act&k=sample&v=").await;
    assert_eq!(r.headers()["x-goto"], "/thiet-ke/1");
    let d1: serde_json::Value = serde_json::from_str(&get(&e, "/thiet-ke/1/du-lieu").await.1).unwrap();
    let lib_rev_0 = d1["library_rev"].as_i64().unwrap();

    let (r, _) = call(&e.local, "POST", "/thiet-ke/1/bao-gia", &[], "").await;
    assert_eq!(r.headers()["x-goto"], "/bao-gia/1");

    // Nhân bản thành Báo giá #2 và khoá ở trạng thái Đã gửi khách.
    let (r, _) = call(&e.local, "POST", "/bao-gia/1", &[], "op=act&k=copy").await;
    assert_eq!(r.headers()["x-goto"], "/bao-gia/2");
    ok(&e, "/bao-gia/2", "set", "status", "gui").await;
    let locked_print_before = get(&e, "/bao-gia/2/in").await.1;

    // Sửa Bảng giá: tăng giá ván 10%, đặt lợi nhuận nhóm Tủ bếp = 35%, đổi giá vốn mặt đá.
    ok(&e, "/bang-gia?nhom=van", "act", "bulk:board:10", "").await;
    ok(&e, "/bang-gia?nhom=loi-nhuan", "set", "gprof.Tủ bếp", "35").await;
    ok(&e, "/bang-gia?nhom=san-pham", "set", "prod.mat-da.cost", "2.500.000").await;

    let d2: serde_json::Value = serde_json::from_str(&get(&e, "/thiet-ke/1/du-lieu").await.1).unwrap();
    assert!(d2["library_rev"].as_i64().unwrap() > lib_rev_0, "library_rev phải tăng sau khi sửa Bảng giá");
    assert_eq!(d2["info"]["quote"]["price_stale"], true);

    // Trang Bảng giá chỉ đếm 1 báo giá đang soạn cần đồng bộ (không đếm báo giá #2 đã khoá).
    let lib_page = get(&e, "/bang-gia").await.1;
    assert!(lib_page.contains("1 báo giá đang soạn"), "{lib_page}");
    let after_sync = ok(&e, "/bang-gia", "act", "sync-drafts:all", "").await;
    assert!(!after_sync.contains("sync-drafts:materials"), "banner đồng bộ nháp phải biến mất sau khi đồng bộ");

    // Báo giá #2 đã khoá phải giữ nguyên tuyệt đối.
    assert_eq!(get(&e, "/bao-gia/2/in").await.1, locked_print_before);

    // Sửa bản vẽ 3D (xoá Kệ tivi) -> kiểm tra API xem trước chênh lệch và banner đồng bộ trong Báo giá #1.
    let mut design = d2["design"].clone();
    let rev = d2["rev"].as_i64().unwrap();
    design["objects"].as_array_mut().unwrap().retain(|o| o["product"]["id"] != "ke-tv");
    let body = serde_json::json!({ "rev": rev, "design": design }).to_string();
    let (r, _) = call(&e.local, "PUT", "/thiet-ke/1", &[("content-type", "application/json")], body).await;
    assert_eq!(r.status(), 200);

    let prev: serde_json::Value = serde_json::from_str(&get(&e, "/thiet-ke/1/xem-dong-bo").await.1).unwrap();
    assert!(prev["removed"].as_array().unwrap().iter().any(|v| v.as_str().unwrap().contains("Kệ tivi")));
    assert_ne!(prev["before_subtotal"], prev["after_subtotal"]);

    let q1_page = get(&e, "/bao-gia/1").await.1;
    assert!(q1_page.contains("Bản vẽ 3D đã thay đổi"));
    assert!(q1_page.contains("Tiền ván dự tính") && q1_page.contains("Mua nguyên tấm"));

    // Bản in khách tuyệt đối không lộ so sánh ván nguyên tấm hay giá vốn.
    let q1_print = get(&e, "/bao-gia/1/in").await.1;
    assert!(!q1_print.contains("Mua nguyên tấm") && !q1_print.contains("Tiền ván dự tính") && !q1_print.contains("Giá vốn"));

    // Bấm "Cập nhật từ bản vẽ 3D" ngay trong Báo giá #1 -> banner biến mất và Kệ tivi được gỡ.
    let q1_synced = ok(&e, "/bao-gia/1", "act", "sync3d", "").await;
    assert!(!q1_synced.contains("Bản vẽ 3D đã thay đổi"));
    assert!(!q1_synced.contains("Kệ tivi\""));
}

/// 7. Tương thích ngược với JSON/DB bản v1.0.1 thiếu toàn bộ trường mới.
#[test]
fn backward_compatibility_v1_json_and_db_migration() {
    // Bản vẽ và thư viện v1.0.1 không có colors, bindings, group_profits, default_edge, surface, wall_mount, product_id, group, stone_id, finish_ids.
    let old_board_json = r#"{"id":"mdf17t","name":"MDF chống ẩm 17mm phủ Melamine (màu trơn)","thickness":17,"sheet_l":2440,"sheet_w":1220,"price":620000,"grain":false,"by_area":false}"#;
    let b: Board = serde_json::from_str(old_board_json).unwrap();
    assert_eq!(b.surface_kind(), BoardSurface::Melamine);
    assert!(b.coated_cannot_mill());
    assert!(b.default_edge.is_empty());

    let old_design_json = r##"{"name":"Bản vẽ cũ","rooms":[{"id":1,"name":"Bếp","pts":[[0,0],[4000,0],[4000,3000],[0,3000]],"h":2700,"thick":100,"floor":"gach-xam","wall":"#ffffff","openings":[],"finish":{"floor":true,"skirt":false,"ceiling":false,"paint":false},"ceil":{"drop":0,"border":450,"led":false}}],"objects":[],"next_id":5}"##;
    let d: Design = serde_json::from_str(old_design_json).unwrap();
    assert!(d.rooms[0].finish_ids.floor.is_empty());

    // Nâng cấp thư viện từ v6 lên v7: bổ sung default_edge, surface, colors, san-gach; xoá san-gach ở v7 thì không mọc lại.
    let mut lib = seed::library();
    lib.book.colors.clear();
    for b in &mut lib.book.boards {
        b.default_edge.clear();
        b.surface = None;
    }
    lib.products.retain(|p| p.id != "san-gach");
    seed::upgrade(&mut lib, 6);
    assert!(!lib.book.colors.is_empty());
    assert!(lib.book.board("acr18").unwrap().default_edge == "acr");
    assert_eq!(lib.book.board("acr18").unwrap().surface, Some(BoardSurface::Acrylic));
    assert!(lib.products.iter().any(|p| p.id == "san-gach"));

    // Sau khi người dùng xoá Gạch lát nền ở v7, lần mở tiếp theo (from = 7) không tự tạo lại.
    lib.products.retain(|p| p.id != "san-gach");
    seed::upgrade(&mut lib, 7);
    assert!(!lib.products.iter().any(|p| p.id == "san-gach"));

    // Số tiền tính từ thư viện đã nâng cấp phải ổn định, có lãi dương cho mọi sản phẩm mẫu.
    let mut item = edit::item_from(lib.products.iter().find(|p| p.id == "bep-duoi").unwrap(), 1);
    item.product_id.clear();
    item.group.clear();
    let c = calc_item(&item, &lib.book);
    assert!(c.cost_total.is_some() && c.warnings.is_empty() && c.unit_price == 3_000_000 && c.amount == 9_000_000, "{c:?}");
    assert_eq!(fmt_money(c.amount), "9.000.000");
}

//! Kiểm tra qua HTTP: luồng làm việc, khoá báo giá, bảo mật, xuất Excel, sao lưu.

use axum::{Router, body::Body, extract::connect_info::MockConnectInfo, http::{Request, Response, StatusCode}};
use baogia::{store::Store, web};
use http_body_util::BodyExt;
use std::{net::SocketAddr, path::PathBuf};
use tower::ServiceExt;

struct Env {
    dir: PathBuf,
    local: Router,
    lan: Router,
}
impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn env(name: &str) -> Env {
    let dir = std::env::temp_dir().join(format!("baogia-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let app = web::router(web::App::new(Store::open(&dir).unwrap(), dir.clone(), vec![]));
    let from = |ip: [u8; 4]| app.clone().layer(MockConnectInfo(SocketAddr::from((ip, 5000))));
    Env { dir, local: from([127, 0, 0, 1]), lan: from([192, 168, 1, 7]) }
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
async fn get(r: &Router, url: &str) -> (StatusCode, String) {
    let (r, b) = call(r, "GET", url, &[], "").await;
    (r.status(), String::from_utf8_lossy(&b).into_owned())
}

/// Lập một báo giá: tủ bếp dưới 3,65 md + mặt đá, giảm 3%.
async fn sample(e: &Env) {
    let q = "/bao-gia/1";
    ok(e, "/", "act", "new", "").await;
    ok(e, q, "set", "customer.name", "Chị Hoà").await;
    ok(e, q, "act", "add:1:bep-duoi", "").await;
    ok(e, q, "act", "add:1:mat-da", "").await;
    ok(e, q, "set", "item.2.w", "3.650").await;
    ok(e, q, "set", "discount", "3%").await;
    ok(e, q, "set", "vat", "8").await;
}

#[tokio::test]
async fn customer_copies_never_leak_cost() {
    let e = env("leak");
    sample(&e).await;
    let (_, editor) = get(&e.local, "/bao-gia/1?sel=2").await;
    assert!(editor.contains("Xưởng lãi bao nhiêu") && editor.contains("Giá vốn một chiếc"));
    let (s, page) = get(&e.local, "/bao-gia/1/in").await;
    assert_eq!(s, 200);
    // 3,65×3.000.000 + 3×3.200.000 = 20.550.000; −616.500; +8% của 19.933.500 = 1.594.680
    for v in ["20.550.000", "616.500", "19.933.500", "1.594.680", "21.528.180", "Hai mươi mốt triệu năm trăm hai mươi tám nghìn một trăm tám mươi đồng"] {
        assert!(page.contains(v), "thiếu {v}");
    }
    for v in ["Giá vốn", "giá vốn", "Lợi nhuận", "Lãi", "noibo", "2.300.000"] {
        assert!(!page.contains(v), "bản gửi khách lộ “{v}”");
    }
}

#[tokio::test]
async fn excel_matches_the_quote_and_has_no_cost() {
    use calamine::{Data, Reader, Xlsx};
    let e = env("xlsx");
    sample(&e).await;
    let (_, b) = call(&e.local, "GET", "/bao-gia/1/excel", &[], "").await;
    let mut x: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(b)).unwrap();
    assert_eq!(x.sheet_names(), ["Báo giá"]);
    let cells = x.worksheet_range("Báo giá").unwrap();
    let row = |label: &str| cells.rows().find(|r| r[0].to_string().starts_with(label)).unwrap_or_else(|| panic!("thiếu dòng {label}"))[9].clone();
    let num = |d: Data| match d { Data::Float(f) => f as i64, Data::Int(i) => i, d => panic!("{d:?}") };
    assert_eq!([num(row("Cộng")), num(row("Giảm giá")), num(row("Thuế GTGT")), num(row("TỔNG CỘNG"))], [20_550_000, 616_500, 1_594_680, 21_528_180]);
    assert!(!cells.rows().flatten().any(|c| c.to_string().to_lowercase().contains("giá vốn")));
    let (r, b) = call(&e.local, "GET", "/bao-gia/1/san-xuat/excel", &[], "").await;
    assert_eq!(r.status(), 200);
    let x: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(b)).unwrap();
    assert_eq!(x.sheet_names(), ["Vật tư", "Bảng cắt", "Lỗ khoan"]);
}

#[tokio::test]
async fn bad_input_is_refused_and_changes_nothing() {
    let e = env("bad");
    sample(&e).await;
    let q = "/bao-gia/1";
    let before = get(&e.local, q).await.1;
    for (k, v) in [("item.2.w", "abc"), ("item.2.w", "-5"), ("item.2.w", "99999"), ("item.2.count", "0"), ("item.2.unit_price", "3,2"), ("discount", "5"), ("discount", "120%"), ("vat", "x"), ("spec.2.front", "khong-co"), ("item.99.w", "1"), ("la.gi", "1"), ("date", "31/12")] {
        let (s, msg) = send(&e, q, "set", k, v).await;
        assert_eq!(s, 422, "{k}={v}");
        assert!(!msg.is_empty());
    }
    assert_eq!(before, get(&e.local, q).await.1);
}

#[tokio::test]
async fn sent_quotes_are_locked_and_revisions_keep_the_original() {
    let e = env("lock");
    sample(&e).await;
    let q = "/bao-gia/1";
    ok(&e, q, "set", "status", "gui").await;
    assert_eq!(send(&e, q, "set", "item.2.w", "1000").await.0, 422);
    assert_eq!(send(&e, q, "act", "del:2", "").await.0, 422);
    let (r, _) = call(&e.local, "POST", q, &[], "op=act&k=revise").await;
    assert_eq!(r.headers()["x-goto"], "/bao-gia/2");
    ok(&e, "/bao-gia/2", "set", "item.2.w", "1000").await;
    assert!(get(&e.local, "/bao-gia/2/in").await.1.contains("BG-2026-0001-R2") || get(&e.local, "/bao-gia/2/in").await.1.contains("-0001-R2"));
    assert!(get(&e.local, "/bao-gia/1/in").await.1.contains("21.528.180"), "bản đã gửi phải giữ nguyên");
    // số mới không trùng kể cả khi báo giá cũ nằm trong thùng rác
    ok(&e, "/", "act", "trash:1", "").await;
    ok(&e, "/", "act", "new", "").await;
    assert!(get(&e.local, "/bao-gia/3").await.1.contains("-0002"));
}

#[tokio::test]
async fn price_list_changes_do_not_touch_old_quotes_until_asked() {
    let e = env("price");
    sample(&e).await;
    let q = "/bao-gia/1";
    let cost = |page: &str| page.split("<dt class=\"von\">Giá vốn</dt><dd class=\"von\">").nth(1).unwrap().split('<').next().unwrap().to_string();
    let old = cost(&get(&e.local, q).await.1);
    ok(&e, "/bang-gia", "act", "bulk:board:10", "").await;
    let page = get(&e.local, q).await.1;
    assert_eq!(cost(&page), old);
    assert!(page.contains("Giá nhập đã thay đổi"));
    let page = ok(&e, q, "act", "refresh", "").await;
    assert_ne!(cost(&page), old);
    assert!(!page.contains("Giá nhập đã thay đổi"));
    // không xoá được vật tư đang dùng trong sản phẩm mẫu
    assert_eq!(send(&e, "/bang-gia", "act", "del:board:mdf17t", "").await.0, 422);
}

#[tokio::test]
async fn text_is_escaped() {
    let e = env("xss");
    sample(&e).await;
    ok(&e, "/bao-gia/1", "set", "item.2.name", "<script>alert(1)</script>").await;
    for u in ["/bao-gia/1", "/bao-gia/1/in", "/bao-gia/1/san-xuat"] {
        assert!(!get(&e.local, u).await.1.contains("<script>alert"), "{u}");
    }
}

#[tokio::test]
async fn access_rules() {
    let e = env("access");
    sample(&e).await;
    // trang web khác không gửi lệnh vào được, tên miền lạ bị chặn
    assert_eq!(call(&e.local, "POST", "/", &[("origin", "http://evil.example")], "op=act&k=new").await.0.status(), 403);
    assert_eq!(call(&e.local, "POST", "/", &[("sec-fetch-site", "cross-site")], "op=act&k=new").await.0.status(), 403);
    let evil = Request::builder().uri("/").header("host", "evil.example").body(Body::empty()).unwrap();
    assert_eq!(e.local.clone().oneshot(evil).await.unwrap().status(), 403);
    // máy khác trong mạng: phải đăng nhập, và khi chưa đặt mật khẩu thì không vào được
    assert_eq!(get(&e.lan, "/bao-gia/1").await.0, 303);
    assert_eq!(get(&e.lan, "/sao-luu").await.0, 303);
    assert_eq!(call(&e.lan, "POST", "/dang-nhap", &[], "password=").await.0.status(), 401);
    assert_eq!(call(&e.local, "POST", "/cai-dat/mang", &[], "lan=1&password=ngan").await.0.status(), 422);
    assert_eq!(call(&e.local, "POST", "/cai-dat/mang", &[], "lan=1&password=xuongmoc88").await.0.status(), 200);
    assert_eq!(call(&e.lan, "POST", "/dang-nhap", &[], "password=saimatkhau").await.0.status(), 401);
    let (r, _) = call(&e.lan, "POST", "/dang-nhap", &[], "password=xuongmoc88").await;
    let cookie = r.headers()["set-cookie"].to_str().unwrap().split(';').next().unwrap().to_string();
    let c = [("cookie", cookie.as_str())];
    assert_eq!(call(&e.lan, "GET", "/bao-gia/1", &c, "").await.0.status(), 200);
    // máy khác không đổi được mật khẩu, không phục hồi dữ liệu
    assert_eq!(call(&e.lan, "POST", "/cai-dat/mang", &c, "lan=0").await.0.status(), 422);
    assert_eq!(call(&e.lan, "POST", "/phuc-hoi", &c, "x").await.0.status(), 422);
    // đổi mật khẩu thì phiên cũ hết hiệu lực
    call(&e.local, "POST", "/cai-dat/mang", &[], "lan=1&password=matkhaumoi1").await;
    assert_eq!(call(&e.lan, "GET", "/bao-gia/1", &c, "").await.0.status(), 303);
}

#[tokio::test]
async fn backup_round_trip() {
    let e = env("backup");
    sample(&e).await;
    let (r, file) = call(&e.local, "GET", "/sao-luu", &[], "").await;
    assert_eq!(r.status(), 200);
    ok(&e, "/bao-gia/1", "act", "del:2", "").await;
    // tệp rác bị từ chối, dữ liệu còn nguyên
    let (r, _) = call(&e.local, "POST", "/phuc-hoi", &[], b"khong phai co so du lieu".to_vec()).await;
    assert_eq!(r.status(), 422);
    assert!(!get(&e.local, "/bao-gia/1/in").await.1.contains("Tủ bếp dưới"));
    let (r, b) = call(&e.local, "POST", "/phuc-hoi", &[], file).await;
    assert_eq!(r.status(), 200, "{}", String::from_utf8_lossy(&b));
    assert!(get(&e.local, "/bao-gia/1/in").await.1.contains("21.528.180"));
    assert!(std::fs::read_dir(e.dir.join("sao-luu")).unwrap().count() >= 1);
}

#[tokio::test]
async fn template_and_search() {
    let e = env("tpl");
    sample(&e).await;
    ok(&e, "/bao-gia/1", "set", "item.2.name", "Tủ bếp dưới kiểu mới").await;
    ok(&e, "/bao-gia/1", "act", "template:2", "").await;
    assert!(get(&e.local, "/bang-gia").await.1.contains("Tủ bếp dưới kiểu mới"));
    assert!(get(&e.local, "/?q=chi%20hoa").await.1.contains("Chị Hoà"), "tìm không dấu");
    assert!(!get(&e.local, "/?q=anh%20nam").await.1.contains("Chị Hoà"));
}

// ------------------------------------------------------------- Thiết kế 3D

const JSON: &[(&str, &str)] = &[("content-type", "application/json")];

async fn data(e: &Env, id: i64) -> serde_json::Value {
    let (s, b) = get(&e.local, &format!("/thiet-ke/{id}/du-lieu")).await;
    assert_eq!(s, 200, "{b}");
    serde_json::from_str(&b).unwrap()
}
async fn put(e: &Env, id: i64, rev: i64, design: &serde_json::Value) -> (StatusCode, String) {
    let body = serde_json::json!({ "rev": rev, "design": design }).to_string();
    let (r, b) = call(&e.local, "PUT", &format!("/thiet-ke/{id}"), JSON, body).await;
    (r.status(), String::from_utf8(b).unwrap())
}
async fn quote_from(e: &Env, id: i64) -> String {
    let (r, b) = call(&e.local, "POST", &format!("/thiet-ke/{id}/bao-gia"), &[], "").await;
    assert_eq!(r.status(), 200, "{}", String::from_utf8_lossy(&b));
    r.headers()["x-goto"].to_str().unwrap().into()
}

#[tokio::test]
async fn design_to_quote_and_back() {
    let e = env("design");
    let (r, _) = call(&e.local, "POST", "/thiet-ke", &[], "op=act&k=sample&v=").await;
    assert_eq!(r.headers()["x-goto"], "/thiet-ke/1");
    let d = data(&e, 1).await;
    assert!(d["products"].as_array().unwrap().iter().all(|p| !p["prims"].as_array().unwrap().is_empty()));
    assert!(d["decor"].as_array().unwrap().len() > 40);
    assert_eq!(d["info"]["quote"], serde_json::Value::Null);
    let total = d["info"]["subtotal"].as_str().unwrap().to_string();

    // Tạo báo giá: cùng số tiền, dữ liệu báo khớp; tạo lần nữa không sinh báo giá thứ hai.
    assert_eq!(quote_from(&e, 1).await, "/bao-gia/1");
    assert!(get(&e.local, "/bao-gia/1").await.1.contains(&total));
    assert_eq!(data(&e, 1).await["info"]["quote"]["stale"], false);
    assert_eq!(quote_from(&e, 1).await, "/bao-gia/1");

    // Sửa bản vẽ: báo chưa khớp, cập nhật xong lại khớp.
    let mut design = d["design"].clone();
    let rev = d["rev"].as_i64().unwrap();
    design["objects"].as_array_mut().unwrap().retain(|o| o["product"]["id"] != "ke-tv");
    let (s, b) = put(&e, 1, rev, &design).await;
    assert_eq!(s, 200, "{b}");
    let saved: serde_json::Value = serde_json::from_str(&b).unwrap();
    assert_eq!(saved["info"]["quote"]["stale"], true);
    // Bản cũ hơn không được ghi đè bản mới.
    assert_eq!(put(&e, 1, rev, &d["design"]).await.0, StatusCode::CONFLICT);
    assert_eq!(quote_from(&e, 1).await, "/bao-gia/1");
    assert!(!get(&e.local, "/bao-gia/1").await.1.contains("Kệ tivi\""));

    // Báo giá đã gửi khách thì không sửa, mà mở bản điều chỉnh.
    ok(&e, "/bao-gia/1", "set", "status", "gui").await;
    design["objects"].as_array_mut().unwrap().retain(|o| o["product"]["id"] != "tu-giay");
    assert_eq!(put(&e, 1, saved["rev"].as_i64().unwrap(), &design).await.0, 200);
    let before = get(&e.local, "/bao-gia/1/in").await.1;
    assert_eq!(quote_from(&e, 1).await, "/bao-gia/2");
    assert_eq!(get(&e.local, "/bao-gia/1/in").await.1, before);

    let (s, page) = get(&e.local, "/thiet-ke/1/vat-tu").await;
    assert!(s == 200 && page.contains("Ván cần mua") && page.contains("MS 216 ZN"));
    let (r, b) = call(&e.local, "GET", "/thiet-ke/1/vat-tu/excel", &[], "").await;
    assert!(r.status() == 200 && b.starts_with(b"PK"));
}

#[tokio::test]
async fn design_refuses_bad_data() {
    let e = env("design-bad");
    call(&e.local, "POST", "/thiet-ke", &[], "op=act&k=sample&v=").await;
    let d = data(&e, 1).await;
    let rev = d["rev"].as_i64().unwrap();
    let bad = |path: &str, v: serde_json::Value| {
        let mut x = d["design"].clone();
        *x.pointer_mut(path).unwrap() = v;
        x
    };
    for (path, v) in [
        ("/rooms/0/pts", serde_json::json!([[0, 0], [1, 1]])), ("/rooms/0/h", 5.into()), ("/objects/0/w", 0.into()), ("/objects/0/kind", "khong-co".into()),
        ("/objects/0/x", 1e12.into()), ("/objects/1/id", d["design"]["objects"][0]["id"].clone()), ("/objects/0/product", serde_json::Value::Null),
        ("/rooms/0/openings/0/wall", 99.into()),
    ] {
        let (s, b) = put(&e, 1, rev, &bad(path, v)).await;
        assert!(s.is_client_error(), "{path}: {s} {b}");
    }
    assert_eq!(data(&e, 1).await["design"], d["design"]);
    // Chữ người dùng gõ không thành mã HTML ở danh sách.
    let (s, _) = put(&e, 1, rev, &bad("/name", "<script>x</script>".into())).await;
    assert_eq!(s, 200);
    assert!(!get(&e.local, "/thiet-ke").await.1.contains("<script>x"));
    // Hình khối: kích thước và cấu tạo quá đáng không làm sập phần mềm.
    let spec = d["products"][0]["product"]["spec"].clone();
    let mut huge = spec.clone();
    huge["modules"] = 1_000_000.into();
    let body = serde_json::json!([
        { "key": "a", "kind": "sp", "w": 3000, "d": 600, "h": 810, "by_spec": true, "spec": spec }, { "key": "b", "kind": "sofa", "w": -5, "d": 9_000_000_000_000i64, "h": 0 },
        { "key": "c", "kind": "sp", "w": 3000, "d": 600, "h": 810, "by_spec": true, "spec": huge }]);
    let (r, b) = call(&e.local, "POST", "/thiet-ke/hinh", JSON, body.to_string()).await;
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert!(v["a"]["prims"].as_array().unwrap().len() > 10);
    // Kèm vị trí các khoang để vẽ mặt đứng; đồ không phải tủ hoặc cấu tạo quá cỡ thì không có.
    let bays = v["a"]["lay"]["bays"].as_array().unwrap();
    assert_eq!(bays.iter().map(|b| b["w"].as_i64().unwrap()).sum::<i64>(), 3000);
    assert!(v["b"]["lay"].is_null() && v["c"]["lay"].is_null());
    // Khép số đo qua HTTP.
    let (r, b) = call(&e.local, "POST", "/thiet-ke/khep", JSON, r#"[{"len":4000,"dir":0},{"len":3000,"dir":90},{"len":3990,"dir":180},{"len":3000,"dir":270}]"#).await;
    assert!(r.status() == 200 && String::from_utf8_lossy(&b).contains("\"dx\":10"));
    let (r, _) = call(&e.local, "POST", "/thiet-ke/khep", JSON, r#"[{"len":4000,"dir":0},{"len":3000,"dir":90},{"len":2000,"dir":180}]"#).await;
    assert_eq!(r.status(), 422);
    // Máy khác trong mạng chưa mở khoá thì không xem được bản vẽ.
    assert_ne!(get(&e.lan, "/thiet-ke/1/du-lieu").await.0, 200);
}

/// Dữ liệu của phiên bản chưa có thiết kế 3D: mở lên phải dùng được ngay và giữ nguyên giá xưởng đã sửa.
#[tokio::test]
async fn old_databases_are_upgraded() {
    let e = env("upgrade");
    sample(&e).await;
    let file = std::fs::read_dir(&e.dir).unwrap().map(|f| f.unwrap().path()).find(|p| p.extension().is_some_and(|x| x == "db")).unwrap();
    {
        let db = rusqlite::Connection::open(&file).unwrap();
        let lib: String = db.query_row("SELECT body FROM kv WHERE key='library'", [], |r| r.get(0)).unwrap();
        let mut lib: serde_json::Value = serde_json::from_str(&lib).unwrap();
        lib["products"].as_array_mut().unwrap().retain(|p| ["bep-duoi", "bep-tren", "tu-ao"].contains(&p["id"].as_str().unwrap()));
        for p in lib["products"].as_array_mut().unwrap() {
            p.as_object_mut().unwrap().remove("elev");
            p["price"] = 1_234_000.into();
        }
        db.execute("UPDATE kv SET body=?1 WHERE key='library'", [lib.to_string()]).unwrap();
        db.execute_batch("DELETE FROM kv WHERE key='library_version'; DROP TABLE designs; PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
    }
    let old = std::fs::read(&file).unwrap();
    let check = async |r: &Router| {
        let (_, page) = get(r, "/bang-gia").await;
        assert!(page.contains("1.234.000") && page.contains("Đảo bếp"));
        let (_, page) = get(r, "/bang-gia?sel=bep-tren").await;
        assert!(page.contains("1450") || page.contains("1.450"));
        assert_eq!(get(r, "/thiet-ke").await.0, 200);
    };
    let again = web::router(web::App::new(Store::open(&e.dir).unwrap(), e.dir.clone(), vec![])).layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000))));
    check(&again).await;
    // Phục hồi một bản sao lưu cũ vào phần mềm mới cũng vậy.
    let f = env("upgrade-restore");
    let (r, b) = call(&f.local, "POST", "/phuc-hoi", &[], old).await;
    assert!(r.status().is_success(), "{}", String::from_utf8_lossy(&b));
    check(&f.local).await;
    let (r, _) = call(&f.local, "POST", "/thiet-ke", &[], "op=act&k=sample&v=").await;
    assert_eq!(r.status(), 200);
}

/// Từ bản 2 (đã có thiết kế 3D) chỉ thêm đồ mới của bản 3; mẫu xưởng đã xoá không tự mọc lại.
#[test]
fn upgrade_keeps_deleted_products_deleted() {
    let mut l = baogia::seed::library();
    let new = ["tu-ao-lua", "bep-goc-duoi", "bep-goc-tren", "tu-ao-goc", "tran-gc", "led-tran"];
    let v4 = ["cab-keo", "cab-canh", "cab-chau", "cab-bep", "cab-lo", "cab-nang", "cab-kinh", "tu-ao-khoang"];
    l.products.retain(|p| p.id != "dao-bep" && p.id != "giuong" && !new.contains(&p.id.as_str()) && !v4.contains(&p.id.as_str()));
    l.book.hardware.retain(|h| !["bl-goc", "lua-pt", "lua-gc", "ray-lua"].contains(&h.id.as_str()));
    let (n, m) = (l.products.len(), l.book.hardware.len());
    baogia::seed::upgrade(&mut l, 2);
    assert_eq!((l.products.len(), l.book.hardware.len()), (n + 6 + 8, m + 4));
    // Ốc, chốt có sẵn trong bảng giá từ bản mới; xưởng đã xoá thì không mọc lại ở lần nâng cấp sau.
    assert!(l.book.hw("lk-cam").is_some());
    assert!(!l.products.iter().any(|p| p.id == "giuong"));
    // Bản 3 chỉ nhận thêm mẫu của bản 4; xoá mẫu nào thì sau đó không mọc lại.
    l.products.retain(|p| !v4.contains(&p.id.as_str()) && p.id != "tu-ao-lua");
    baogia::seed::upgrade(&mut l, 3);
    assert_eq!(l.products.len(), n + 5 + 8);
}

/// Tủ chia khoang riêng: lưu thành mẫu, đi qua báo giá và trang sản xuất, rồi bỏ chia khoang.
#[tokio::test]
async fn custom_cabins_reach_the_quote() {
    let e = env("cabins");
    let (r, _) = call(&e.local, "POST", "/thiet-ke", &[], "op=act&k=sample&v=").await;
    let path = r.headers()["x-goto"].to_str().unwrap().to_string();
    let v: serde_json::Value = serde_json::from_str(&get(&e.local, &format!("{path}/du-lieu")).await.1).unwrap();
    let mut d = v["design"].clone();
    let n = d["objects"].as_array().unwrap().iter().position(|o| o["product"]["id"] == "bep-duoi").unwrap();
    let mut spec = d["objects"][n]["product"]["spec"].clone();
    spec["cabins"] = serde_json::json!([{ "w": 600, "zones": [{ "kind": "keo", "n": 4 }] }, { "w": 600, "void": true }, { "zones": [{ "kind": "canh", "shelves": 1, "front": "kinh" }] }]);
    spec["ends"] = serde_json::json!([{ "blind": 600, "filler": 50 }, {}]);
    d["objects"][n]["spec"] = spec;

    let mut o = d["objects"][n].clone();
    o["name"] = " ".into();
    assert_eq!(call(&e.local, "POST", "/thiet-ke/mau", JSON, o.to_string()).await.0.status(), 422);
    o["name"] = "Bếp nhà mẫu".into();
    let (r, b) = call(&e.local, "POST", "/thiet-ke/mau", JSON, o.to_string()).await;
    assert_eq!(r.status(), 200, "{}", String::from_utf8_lossy(&b));
    let c: serde_json::Value = serde_json::from_slice(&b).unwrap();
    // Mẫu giữ cách chia khoang nhưng không mang theo góc khuất của công trình này.
    assert_eq!((c["product"]["spec"]["cabins"].as_array().unwrap().len(), c["product"]["spec"]["ends"][0]["blind"].as_i64()), (3, Some(0)));
    assert!(get(&e.local, "/bang-gia").await.1.contains("Bếp nhà mẫu"));

    let body = serde_json::json!({ "rev": v["rev"], "design": d }).to_string();
    let (r, b) = call(&e.local, "PUT", &path, JSON, body).await;
    assert_eq!(r.status(), 200, "{}", String::from_utf8_lossy(&b));
    let (r, _) = call(&e.local, "POST", &format!("{path}/bao-gia"), &[], "").await;
    let quote = r.headers()["x-goto"].to_str().unwrap().to_string();
    let list = get(&e.local, &quote).await.1;
    let id = list.split("data-act=\"template:").skip(1).map(|x| x.split('"').next().unwrap()).find(|x| list.contains(&format!("id=\"i{x}\"")) && list.split(&format!("id=\"i{x}\"")).nth(1).unwrap().split("data-act=").next().unwrap().contains("Tủ bếp dưới")).unwrap().to_string();
    let quote_open = format!("{quote}?sel={id}");
    let page = get(&e.local, &quote_open).await.1;
    assert!(page.contains("khoang trống chờ thiết bị") && page.contains("4 ngăn kéo") && page.contains("góc khuất 600 mm"), "{page}");
    let cut = get(&e.local, &format!("{quote}/san-xuat")).await.1;
    assert!(cut.contains("Mặt góc khuất") && cut.contains("Nẹp bù"));
    let (r, _) = call(&e.local, "POST", &quote, &[], format!("op=act&k=cabreset:{id}&v=")).await;
    assert_eq!(r.status(), 200);
    assert!(!get(&e.local, &quote_open).await.1.contains("khoang trống chờ thiết bị"));
}

/// Bản vẽ sản xuất: có từ thiết kế lẫn báo giá, đổi quy cách khoan thì bản vẽ và giá vốn đổi theo.
#[tokio::test]
async fn shop_drawings() {
    let e = env("shop");
    call(&e.local, "POST", "/thiet-ke", &[], "op=act&k=sample&v=").await;
    let (s, all) = get(&e.local, "/thiet-ke/1/ban-ve").await;
    assert_eq!(s, 200);
    assert!(all.contains("T1-01") && all.contains("Hồi tủ trái") && all.contains("Ốc cam") && all.contains("Hình lắp ráp"));
    assert!(!all.contains("đụng"), "mẫu không được có lỗ đụng nhau");
    // Chỉ xem một tủ: theo số hiệu, và theo vật trong thiết kế.
    let one = get(&e.local, "/thiet-ke/1/ban-ve?tu=T2").await.1;
    assert!(one.contains("T2-01") && !one.contains("T1-01"));
    let d = data(&e, 1).await;
    let id = d["design"]["objects"].as_array().unwrap().iter().find(|o| o["product"]["id"] == "giuong").unwrap()["id"].as_u64().unwrap();
    let bed = get(&e.local, &format!("/thiet-ke/1/ban-ve?vat={id}")).await.1;
    assert!(bed.contains("Đầu giường") && !bed.contains("Hồi tủ"));
    let (s, tags) = get(&e.local, "/thiet-ke/1/tem?tu=T1").await;
    assert_eq!(s, 200);
    assert!(tags.contains("class=\"tem\"") && tags.contains("class=\"qr\""));

    let quote = quote_from(&e, 1).await;
    let (s, page) = get(&e.local, &format!("{quote}/ban-ve")).await;
    assert_eq!(s, 200);
    assert!(page.contains("T1-01"));
    // Bỏ tính ốc, chốt vào giá vốn: vẫn còn trong danh sách mua, tiền hạ xuống.
    assert!(page.contains("Ốc cam liên kết"));
    for (k, v) in [("join.count", "0"), ("join.kind", "vit"), ("join.back", "ranh"), ("join.cup", "21,5"), ("join.handle_cc", "128")] {
        let (r, b) = call(&e.local, "POST", &quote, &[], format!("op=set&k={k}&v={v}")).await;
        assert!(r.status().is_success(), "{k}: {}", String::from_utf8_lossy(&b));
    }
    let page = get(&e.local, &format!("{quote}/ban-ve")).await.1;
    assert!(page.contains("Rãnh hậu") && page.contains("Vít liên kết 7×50") && page.contains("21,5") && page.contains("Tay nắm"));
    let cut = get(&e.local, &format!("{quote}/san-xuat")).await.1;
    assert!(cut.contains("Vít liên kết 7×50") && cut.contains("T1-01"));
    for (k, v) in [("join.cup", "99"), ("join.kind", "han"), ("join.lung-tung", "1"), ("join.groove_d", "17")] {
        assert!(!call(&e.local, "POST", &quote, &[], format!("op=set&k={k}&v={v}")).await.0.status().is_success(), "{k}={v}");
    }
    // Bảng giá có mục riêng và ô độ dày nẹp.
    assert!(get(&e.local, "/bang-gia?nhom=lien-ket").await.1.contains("Cách ghép tấm"));
    assert!(call(&e.local, "POST", "/bang-gia?nhom=nep", &[], "op=set&k=edge.pvc1.thick&v=0,5").await.0.status().is_success());
    assert!(get(&e.local, "/bang-gia?nhom=nep").await.1.contains("0,5"));
}

/// Một ô “Giá báo” duy nhất: gõ số là giá cố định, để trống là tự tính từ giá vốn và lợi nhuận.
#[tokio::test]
async fn one_price_box_fixed_or_computed() {
    let e = env("giabao");
    let row = |page: &str, id: &str| page.split(&format!("id=\"i{id}\"")).nth(1).unwrap().split("</tr>").next().unwrap().split("id=\"i3\"").next().unwrap().to_string();
    let lib = "/bang-gia?nhom=san-pham";
    let page = ok(&e, lib, "set", "prod.bep-duoi.price", "").await;
    let r = row(&page, "bep-duoi");
    assert!(r.contains("tự tính") && r.contains("25%"), "{r}");
    // Lợi nhuận đổi thì giá tự tính đổi, giá cố định đứng yên.
    ok(&e, "/bang-gia?nhom=loi-nhuan", "set", "rate.profit_pct", "40").await;
    let r2 = row(&get(&e.local, lib).await.1, "bep-duoi");
    assert!(r2.contains("40%") && r2 != r, "{r2}");
    let r = row(&ok(&e, lib, "set", "prod.bep-duoi.price", "3.100.000").await, "bep-duoi");
    assert!(r.contains("3.100.000") && !r.contains("tự tính"));
    // Hàng thuê ngoài: nhập thẳng giá vốn một đơn vị; hàng bóc tách thì không cho ghi đè.
    let r = row(&ok(&e, lib, "set", "prod.mat-da.cost", "2.000.000").await, "mat-da");
    assert!(r.contains("2.000.000") && r.contains("37,5%"), "{r}");
    assert_eq!(send(&e, lib, "set", "prod.bep-duoi.cost", "1").await.0, 422);
    // Trong báo giá cũng vậy.
    sample(&e).await;
    let q = "/bao-gia/1";
    let page = ok(&e, q, "set", "item.2.unit_price", "").await;
    assert!(row(&page, "2").contains("tự tính"));
    let page = ok(&e, q, "set", "item.2.unit_price", "2.990.000").await;
    assert!(row(&page, "2").contains("2.990.000") && !row(&page, "2").contains("tự tính"));
    // Lọc và tìm.
    let page = get(&e.local, "/bang-gia?nhom=san-pham&q=l%C3%A0m%20vi%E1%BB%87c").await.1;
    assert!(page.contains("ibep-duoi") as u8 == 0 && page.contains("Bàn làm việc"));
}

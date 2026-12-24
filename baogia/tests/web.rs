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
    let mut req = Request::builder().method(method).uri(url).header("host", "localhost:8686").header("content-type", "application/x-www-form-urlencoded");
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
    assert!(editor.contains("Giá thành") && editor.contains("Giá vốn một chiếc"));
    let (s, page) = get(&e.local, "/bao-gia/1/in").await;
    assert_eq!(s, 200);
    // 3,65×3.000.000 + 3×3.200.000 = 20.550.000; −616.500; +8% của 19.933.500 = 1.594.680
    for v in ["20.550.000", "616.500", "19.933.500", "1.594.680", "21.528.180", "Hai mươi mốt triệu năm trăm hai mươi tám nghìn một trăm tám mươi đồng"] {
        assert!(page.contains(v), "thiếu {v}");
    }
    for v in ["Giá thành", "giá vốn", "Lãi", "noibo", "2.300.000"] {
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
    assert_eq!(x.sheet_names(), ["Vật tư", "Bảng cắt"]);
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
    let cost = |page: &str| page.split("<dt>Giá thành</dt><dd>").nth(1).unwrap().split('<').next().unwrap().to_string();
    let old = cost(&get(&e.local, q).await.1);
    ok(&e, "/bang-gia", "act", "bulk:board:10", "").await;
    let page = get(&e.local, q).await.1;
    assert_eq!(cost(&page), old);
    assert!(page.contains("Bảng giá đã thay đổi"));
    let page = ok(&e, q, "act", "refresh", "").await;
    assert_ne!(cost(&page), old);
    assert!(!page.contains("Bảng giá đã thay đổi"));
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

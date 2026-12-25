//! Cập nhật: đọc thông tin bản phát hành, tải và kiểm tra bộ cài, quyền gọi từ máy khác.

use axum::{Router, body::Body, extract::connect_info::MockConnectInfo, http::Request, response::Response};
use baogia::{
    store::Store,
    update::{Manifest, Phase, Updater, parse_version},
    web::{self, Shell},
};
use http_body_util::BodyExt;
use sha2::{Digest, Sha256};
use std::{
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tower::ServiceExt;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("baogia-cap-nhat-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect()
}
fn manifest(version: &str, size: usize, sha: &str) -> String {
    format!(r#"{{"version":"{version}","file":"BaoGia-{version}.msi","size":{size},"sha256":"{sha}","notes":"Có gì mới"}}"#)
}

/// Máy chủ tệp nhỏ thay cho GitHub.
fn serve(files: Vec<(String, Vec<u8>)>) -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", l.local_addr().unwrap());
    l.set_nonblocking(true).unwrap();
    std::thread::spawn(move || {
        tokio::runtime::Runtime::new().unwrap().block_on(async move {
            let app = files.into_iter().fold(Router::new(), |r, (p, b)| r.route(&format!("/{p}"), axum::routing::get(move || async move { b })));
            axum::serve(tokio::net::TcpListener::from_std(l).unwrap(), app).await.unwrap();
        })
    });
    at
}

#[test]
fn versions_compare_as_numbers() {
    assert_eq!(parse_version("1.10.0"), Some([1, 10, 0]));
    for bad in ["1.2", "1.2.3.4", "v1.2.3", "1.2.x", "1.2.-3", "+1.2.3", "", "1..3", "1.2.99999999999"] {
        assert_eq!(parse_version(bad), None, "{bad}");
    }
    let m = Manifest::parse(&manifest("1.10.0", 5, &"a".repeat(64))).unwrap();
    assert!(m.newer_than("1.9.9"));
    assert!(!m.newer_than("1.10.0"));
    assert!(!m.newer_than("2.0.0"));
}

#[test]
fn manifest_rejects_unsafe_values() {
    let ok = manifest("1.2.3", 5, &"a".repeat(64));
    for (from, to) in [("BaoGia-1.2.3.msi", "../x.msi"), ("BaoGia-1.2.3.msi", "a/b.msi"), ("BaoGia-1.2.3.msi", "x.exe"), ("BaoGia-1.2.3.msi", ".msi"), (":5,", ":0,"), (":5,", ":999999999999,"), ("aaaa\"", "zzzz\""), ("1.2.3\",", "1.2\",")] {
        assert!(Manifest::parse(&ok.replacen(from, to, 1)).is_err(), "{to}");
    }
}

#[test]
fn downloads_and_verifies() {
    let body = vec![7u8; 300_000];
    let at = serve(vec![("cap-nhat.json".into(), manifest("99.0.0", body.len(), &hex(&body)).into()), ("BaoGia-99.0.0.msi".into(), body.clone())]);
    let dir = tmp("tai");
    let u = Updater::with_source(dir.join("cap-nhat"), Some(at));
    assert!(!u.begin(Phase::Downloading), "chưa biết bản nào thì không tải");
    assert!(u.begin(Phase::Checking));
    assert!(!u.begin(Phase::Checking), "đang chạy thì không chạy thêm");
    u.check();
    assert_eq!(u.status().phase, Phase::Available);
    assert!(u.begin(Phase::Downloading));
    let msi = u.fetch().unwrap();
    assert_eq!(std::fs::read(&msi).unwrap(), body);
    assert_eq!(u.status().percent, 100);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bad_downloads_are_dropped() {
    let body = vec![7u8; 1000];
    for (name, size, sha) in [("sai-ma", 1000, "0".repeat(64)), ("lon-hon", 10, hex(&body))] {
        let at = serve(vec![("cap-nhat.json".into(), manifest("99.0.0", size, &sha).into()), ("BaoGia-99.0.0.msi".into(), body.clone())]);
        let dir = tmp(name);
        let u = Updater::with_source(dir.join("cap-nhat"), Some(at));
        u.begin(Phase::Checking);
        u.check();
        assert!(u.begin(Phase::Downloading));
        assert!(u.fetch().is_err(), "{name}");
        assert!(!dir.join("cap-nhat/BaoGia-99.0.0.msi").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn quiet_when_nothing_newer() {
    let dir = tmp("khong-co");
    for (files, want) in [
        (vec![], Phase::Latest),
        (vec![("cap-nhat.json".to_string(), manifest("0.0.1", 5, &"a".repeat(64)).into())], Phase::Latest),
        (vec![("cap-nhat.json".to_string(), b"<html>".to_vec())], Phase::Failed),
    ] {
        let u = Updater::with_source(dir.clone(), Some(serve(files)));
        u.begin(Phase::Checking);
        u.check();
        assert_eq!(u.status().phase, want);
        assert!(u.status().release.is_none());
    }
    std::fs::remove_dir_all(dir).unwrap();
}

async fn call(r: &Router, method: &str, url: &str, body: &str) -> (u16, String) {
    let req = Request::builder().method(method).uri(url).header("host", "127.0.0.1:8686").header("content-type", "application/x-www-form-urlencoded");
    let res: Response = r.clone().oneshot(req.body(Body::from(body.to_string())).unwrap()).await.unwrap();
    (res.status().as_u16(), String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
}

#[tokio::test]
async fn only_this_machine_controls_the_app() {
    let dir = tmp("quyen");
    let app = web::App::new(Store::open(&dir).unwrap(), dir.clone(), vec![]);
    let shown = Arc::new(Mutex::new(0));
    let r = web::router(app.clone());
    let from = |ip: [u8; 4]| r.clone().layer(MockConnectInfo(SocketAddr::from((ip, 5000))));
    let (local, lan) = (from([127, 0, 0, 1]), from([192, 168, 1, 7]));
    let here = format!("dir={}", dir.display().to_string().replace('/', "%2F"));
    assert!(call(&local, "GET", "/phien-ban", "").await.1.starts_with("baogia "));
    assert_eq!(call(&local, "POST", "/cua-so", &here).await.0, 409, "chưa có cửa sổ");
    let s = shown.clone();
    let _ = app.shell.set(Shell { show: Box::new(move || *s.lock().unwrap() += 1), install: None });
    assert_eq!(call(&local, "POST", "/cua-so", &here).await.0, 204);
    assert_eq!(call(&local, "POST", "/cua-so", "dir=khac").await.0, 409, "dữ liệu khác thì là phần mềm khác");
    assert_eq!(*shown.lock().unwrap(), 1);
    assert_eq!(call(&local, "GET", "/cap-nhat", "").await.0, 200);
    let (code, text) = call(&local, "POST", "/cap-nhat", "viec=cai").await;
    assert_eq!(code, 422, "bản chép tay không tự cài: {text}");
    for (m, u, b) in [("GET", "/cap-nhat", ""), ("POST", "/cap-nhat", "viec=cai"), ("POST", "/cua-so", here.as_str())] {
        assert_ne!(call(&lan, m, u, b).await.0, 200, "{m} {u}");
    }
    assert_eq!(*shown.lock().unwrap(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

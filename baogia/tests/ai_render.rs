//! Kiểm thử tích hợp Render AI (Nano Banana · Gemini API BYOK):
//! - Base64 thuần Rust, kiểm tra khóa, che khóa, dựng prompt từ vật liệu 3D thực.
//! - Gọi mock Gemini REST API: header x-goog-api-key, bỏ qua thought image, xử lý lỗi 401/403/429/safety.
//! - Bảo mật web: không lộ API Key ra HTML/JSON, chặn máy LAN chỉnh khóa, lưu & xoá thư viện ảnh render.

use axum::{
    Json, Router,
    body::Body,
    extract::{Path, State, connect_info::MockConnectInfo},
    http::{HeaderMap, Request, Response, StatusCode},
    routing::get,
};
use baogia::{ai_render, design, seed, store::Store, web};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::{
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tokio::net::TcpListener;
use tower::ServiceExt;

/// Ảnh PNG 1×1 hợp lệ tối thiểu để dùng làm dữ liệu đầu vào/đầu ra trong kiểm thử.
const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0xF8, 0xCF, 0xC0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, 0xB0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

/// Ảnh PNG 1×1 thứ hai (khác màu) để kiểm tra không trả nhầm ảnh `thought: true`.
const FINAL_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0x60, 0x60, 0xF8, 0x0F,
    0x00, 0x01, 0x04, 0x01, 0x00, 0x5E, 0xAB, 0x48, 0x7A, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

#[derive(Default)]
struct MockState {
    last_key: Option<String>,
    last_body: Option<Value>,
    mode: String, // "ok" | "401" | "403_billing" | "429" | "safety"
}

async fn start_mock_gemini() -> (String, Arc<Mutex<MockState>>) {
    let state = Arc::new(Mutex::new(MockState { mode: "ok".into(), ..Default::default() }));

    async fn get_model(
        State(st): State<Arc<Mutex<MockState>>>,
        Path(model): Path<String>,
        headers: HeaderMap,
    ) -> (StatusCode, Json<Value>) {
        let key = headers.get("x-goog-api-key").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let mut s = st.lock().unwrap();
        s.last_key = Some(key.clone());
        if s.mode == "401" || key.contains("INVALID") {
            return (StatusCode::UNAUTHORIZED, Json(json!({ "error": { "message": "API key not valid." } })));
        }
        (StatusCode::OK, Json(json!({ "name": format!("models/{model}"), "displayName": "Nano Banana 3" })))
    }

    async fn gen_content(
        State(st): State<Arc<Mutex<MockState>>>,
        Path(_model_action): Path<String>,
        headers: HeaderMap,
        Json(body): Json<Value>,
    ) -> (StatusCode, Json<Value>) {
        let key = headers.get("x-goog-api-key").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let mode = {
            let mut s = st.lock().unwrap();
            s.last_key = Some(key);
            s.last_body = Some(body);
            s.mode.clone()
        };
        match mode.as_str() {
            "401" => (StatusCode::UNAUTHORIZED, Json(json!({ "error": { "message": "API key not valid." } }))),
            "403_billing" => (StatusCode::FORBIDDEN, Json(json!({ "error": { "message": "Model requires paid billing tier." } }))),
            "429" => (StatusCode::TOO_MANY_REQUESTS, Json(json!({ "error": { "message": "RESOURCE_EXHAUSTED quota exceeded" } }))),
            "safety" => (StatusCode::OK, Json(json!({ "promptFeedback": { "blockReason": "SAFETY" } }))),
            _ => (
                StatusCode::OK,
                Json(json!({
                    "candidates": [{
                        "finishReason": "STOP",
                        "content": {
                            "parts": [
                                { "thought": true, "inlineData": { "mimeType": "image/png", "data": ai_render::b64_encode(TINY_PNG) } },
                                { "text": "Đã nâng cấp vật liệu gỗ sồi và ánh sáng tự nhiên." },
                                { "inlineData": { "mimeType": "image/png", "data": ai_render::b64_encode(FINAL_PNG) } }
                            ]
                        }
                    }]
                })),
            ),
        }
    }

    let app = Router::new()
        .route("/v1beta/models/{tail}", get(get_model).post(gen_content))
        .with_state(state.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}"), state)
}

#[test]
fn base64_and_key_helpers() {
    for sample in [&b""[..], b"a", b"ab", b"abc", b"hello nano banana 3!", TINY_PNG] {
        let enc = ai_render::b64_encode(sample);
        if sample.is_empty() {
            assert!(enc.is_empty());
        } else {
            assert_eq!(ai_render::b64_decode(&enc).unwrap(), sample);
        }
    }
    assert!(ai_render::b64_decode("not-valid!").is_err());
    assert_eq!(ai_render::mask_key("AIzaSyD1234567890ABCD"), "AIza••••ABCD");
    assert_eq!(ai_render::mask_key(""), "");
    assert!(ai_render::validate_api_key("short").is_err());
    assert!(ai_render::validate_api_key("AIzaSyD1234567890 has space").is_err());
    assert!(ai_render::validate_api_key("AIzaSyD1234567890ValidKey").is_ok());
    assert_eq!(ai_render::normalize_size("4K", "gemini-3.1-flash-lite-image"), "2K");
    assert_eq!(ai_render::normalize_size("4k", "gemini-nano-banana-3"), "4K");
    assert!(!ai_render::valid_render_id("../etc/passwd"));
    assert!(ai_render::valid_render_id("r-1735459200000-a1b2c3"));
}

#[test]
fn prompt_extracts_real_materials_from_sample_design() {
    let lib = seed::library();
    let d = design::sample(&lib);
    let summary = ai_render::scene_summary(&d, &lib);
    assert!(summary.contains("Phòng"), "thiếu tên phòng trong tóm tắt: {summary}");
    // Lọc đúng theo 1 phòng cụ thể (vd phòng đầu tiên vs phòng vệ sinh).
    let first_room = &d.rooms[0];
    let room_sum = ai_render::scene_summary_for(&d, &lib, Some(first_room.id));
    assert!(room_sum.contains(&first_room.name));
    if d.rooms.len() > 1 {
        assert!(!room_sum.contains(&format!("• {}:", d.rooms[1].name)), "lọc phòng không được trộn phòng khác");
    }
    let p_fresh = ai_render::build_prompt_with_camera(
        &d,
        &lib,
        "warm_evening",
        "strict",
        "Bật sáng đèn hắt tủ",
        "Hero corner diagonal, 24mm tilt-shift wide lens",
        Some(first_room.id),
        false,
    );
    assert!(p_fresh.contains("STRICT GEOMETRIC FIDELITY"));
    assert!(p_fresh.contains("CAMERA & LENS COMPOSITION"));
    assert!(p_fresh.contains("24mm tilt-shift"));
    assert!(p_fresh.contains("3000K"));
    assert!(p_fresh.contains("Bật sáng đèn hắt tủ"));
    let p_refine = ai_render::build_prompt(&d, &lib, "daylight", "magazine", "Thêm rèm voan trắng", true);
    assert!(p_refine.contains("refining an existing photorealistic interior render"));
    assert!(p_refine.contains("Thêm rèm voan trắng"));
}

#[tokio::test]
async fn mock_gemini_api_payload_parsing_and_error_translation() {
    let (base, state) = start_mock_gemini().await;
    let key = "AIzaSyTestKey1234567890";

    // Kiểm tra khóa hợp lệ
    let base_c = base.clone();
    let t = tokio::task::spawn_blocking(move || ai_render::test_key_at(&base_c, key, "gemini-nano-banana-3"))
        .await
        .unwrap()
        .unwrap();
    assert!(t.ok);
    assert_eq!(t.model, "gemini-nano-banana-3");
    assert_eq!(state.lock().unwrap().last_key.as_deref(), Some(key));

    // Gọi render: xác nhận payload chuẩn Nano Banana và bỏ qua ảnh thought: true
    let req = ai_render::GenerateReq {
        model: "gemini-nano-banana-3".into(),
        prompt: "Photorealistic kitchen".into(),
        image_mime: "image/png".into(),
        image_b64: ai_render::b64_encode(TINY_PNG),
        aspect_ratio: "16:9".into(),
        image_size: "2K".into(),
    };
    let base_c = base.clone();
    let req_c = req.clone();
    let out = tokio::task::spawn_blocking(move || ai_render::generate_at(&base_c, key, &req_c))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(out.bytes, FINAL_PNG, "phải lấy ảnh cuối cùng và bỏ qua ảnh thought: true");
    assert_eq!(out.mime, "image/png");
    assert!(out.text.contains("gỗ sồi"));

    let sent = state.lock().unwrap().last_body.clone().unwrap();
    let gen_cfg = &sent["generationConfig"];
    assert_eq!(gen_cfg["responseModalities"], json!(["TEXT", "IMAGE"]));
    assert_eq!(gen_cfg["imageConfig"]["aspectRatio"], json!("16:9"));
    assert_eq!(gen_cfg["imageConfig"]["imageSize"], json!("2K"));
    // Nano Banana không chấp nhận temperature/topP/seed
    assert!(gen_cfg.get("temperature").is_none());
    assert!(gen_cfg.get("topP").is_none());
    assert!(gen_cfg.get("seed").is_none());

    // Các mã lỗi trả tiếng Việt dễ hiểu
    for (mode, expect) in [
        ("401", "API Key không hợp lệ"),
        ("403_billing", "thanh toán"),
        ("429", "quota"),
        ("safety", "bộ lọc an toàn"),
    ] {
        state.lock().unwrap().mode = mode.into();
        let base_c = base.clone();
        let req_c = req.clone();
        let err = tokio::task::spawn_blocking(move || ai_render::generate_at(&base_c, key, &req_c))
            .await
            .unwrap()
            .unwrap_err();
        assert!(err.contains(expect), "mode={mode}: expected '{expect}' in '{err}'");
    }
}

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

fn web_env(name: &str) -> Env {
    let dir = std::env::temp_dir().join(format!("baogia-ai-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = Store::open(&dir).unwrap();
    let d = design::sample(&store.library().unwrap());
    store.add_design(&d).unwrap();
    let app = web::router(web::App::new(store, dir.clone(), vec![]));
    let from = |ip: [u8; 4]| app.clone().layer(MockConnectInfo(SocketAddr::from((ip, 5000))));
    Env { dir, local: from([127, 0, 0, 1]), lan: from([192, 168, 1, 7]) }
}

async fn call(r: &Router, method: &str, url: &str, content_type: &str, body: impl Into<Body>) -> (Response<()>, Vec<u8>) {
    let req = Request::builder()
        .method(method)
        .uri(url)
        .header("host", "localhost:8686")
        .header("content-type", content_type)
        .body(body.into())
        .unwrap();
    let (parts, body) = r.clone().oneshot(req).await.unwrap().into_parts();
    (Response::from_parts(parts, ()), body.collect().await.unwrap().to_bytes().to_vec())
}

#[tokio::test]
async fn end_to_end_settings_security_render_gallery_and_refine() {
    let (mock_url, _state) = start_mock_gemini().await;
    // Chỉ test duy nhất trong tệp này chạm tới biến môi trường BAOGIA_GEMINI_URL.
    unsafe { std::env::set_var(ai_render::BASE_URL_ENV, &mock_url) };

    let e = web_env("e2e");
    let secret_key = "AIzaSySecretKeyNeverLeak9876";

    // 1. Khi chưa cấu hình: không lộ khóa, POST /render báo hướng dẫn rõ ràng
    let (r, b) = call(&e.local, "GET", "/cai-dat?muc=ai", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let html = String::from_utf8(b).unwrap();
    assert!(html.contains("Chưa cấu hình Gemini API Key"));

    let (r, b) = call(&e.local, "POST", "/thiet-ke/1/render", "application/json", json!({ "image": format!("data:image/png;base64,{}", ai_render::b64_encode(TINY_PNG)) }).to_string()).await;
    assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(String::from_utf8(b).unwrap().contains("Chưa cấu hình Gemini API Key"));

    // 2. Máy LAN không được phép sửa hoặc kiểm tra API Key
    let (r, _) = call(&e.lan, "POST", "/cai-dat/ai", "application/x-www-form-urlencoded", format!("act=save&api_key={secret_key}&model=gemini-nano-banana-3")).await;
    assert_eq!(r.status(), StatusCode::UNAUTHORIZED);

    // 3. Máy cục bộ lưu API Key -> HTML chỉ hiển thị bản che, tuyệt đối không lộ khóa gốc
    let (r, b) = call(&e.local, "POST", "/cai-dat/ai", "application/x-www-form-urlencoded", format!("act=save&api_key={secret_key}&model=gemini-nano-banana-2.1")).await;
    assert_eq!(r.status(), StatusCode::OK);
    let html = String::from_utf8(b).unwrap();
    assert!(html.contains("AIza••••9876"), "phải hiển thị khóa đã che");
    assert!(!html.contains(secret_key), "TUYỆT ĐỐI KHÔNG ĐƯỢC LỘ KHÓA GỐC RA HTML");

    // 4. Kiểm tra /thiet-ke/1/du-lieu báo đã cấu hình nhưng không lộ khóa
    let (r, b) = call(&e.local, "GET", "/thiet-ke/1/du-lieu", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let data_txt = String::from_utf8(b).unwrap();
    assert!(!data_txt.contains(secret_key), "TUYỆT ĐỐI KHÔNG ĐƯỢC LỘ KHÓA GỐC RA JSON");
    let data: Value = serde_json::from_str(&data_txt).unwrap();
    assert_eq!(data["ai"]["configured"], json!(true));
    assert_eq!(data["ai"]["model"], json!("gemini-nano-banana-2.1"));

    // 5. Kiểm tra kết nối API Key qua /cai-dat/ai-test
    let (r, b) = call(&e.local, "POST", "/cai-dat/ai-test", "application/x-www-form-urlencoded", "model=gemini-nano-banana-3").await;
    assert_eq!(r.status(), StatusCode::OK);
    let test_json: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(test_json["ok"], json!(true));

    // 6. Chạy Render AI từ ảnh chụp 3D
    let data_uri = format!("data:image/png;base64,{}", ai_render::b64_encode(TINY_PNG));
    let (r, b) = call(
        &e.local,
        "POST",
        "/thiet-ke/1/render",
        "application/json",
        json!({
            "image": data_uri,
            "model": "gemini-nano-banana-3",
            "size": "2K",
            "aspect": "16:9",
            "lighting": "warm_evening",
            "style": "photoreal",
            "prompt": "Thêm rèm voan trắng"
        })
        .to_string(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::OK, "render fail: {}", String::from_utf8_lossy(&b));
    let res: Value = serde_json::from_slice(&b).unwrap();
    let rid1 = res["item"]["id"].as_str().unwrap().to_string();
    let img_url = res["imageUrl"].as_str().unwrap().to_string();
    assert_eq!(img_url, format!("/thiet-ke/1/render/{rid1}"));

    // 7. Tải ảnh đã lưu & kiểm tra chống path traversal
    let (r, img_bytes) = call(&e.local, "GET", &img_url, "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(r.headers().get("content-type").unwrap(), "image/png");
    assert_eq!(img_bytes, FINAL_PNG);

    let (r, _) = call(&e.local, "GET", "/thiet-ke/1/render/..%2Fsecret", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::NOT_FOUND);

    // 8. Chỉnh tiếp từ ảnh đã render (iterative refinement)
    let (r, b) = call(
        &e.local,
        "POST",
        "/thiet-ke/1/render",
        "application/json",
        json!({
            "source_render_id": rid1,
            "model": "gemini-nano-banana-3",
            "size": "2K",
            "lighting": "golden_hour",
            "style": "magazine",
            "prompt": "Đổi ánh nắng chiều ấm hơn"
        })
        .to_string(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::OK);
    let res2: Value = serde_json::from_slice(&b).unwrap();
    let rid2 = res2["item"]["id"].as_str().unwrap().to_string();
    assert_eq!(res2["item"]["refined_from"], json!(rid1));

    // 9. Danh sách thư viện có đủ 2 ảnh, rồi xoá 1 ảnh
    let (r, b) = call(&e.local, "GET", "/thiet-ke/1/render", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let list: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(list["items"].as_array().unwrap().len(), 2);

    let (r, _) = call(&e.local, "POST", &format!("/thiet-ke/1/render/{rid2}/xoa"), "application/json", "{}").await;
    assert_eq!(r.status(), StatusCode::OK);
    let (r, _) = call(&e.local, "GET", &format!("/thiet-ke/1/render/{rid2}"), "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::NOT_FOUND);

    // 10. Xoá API Key trong Cài đặt
    let (r, b) = call(&e.local, "POST", "/cai-dat/ai", "application/x-www-form-urlencoded", "act=clear").await;
    assert_eq!(r.status(), StatusCode::OK);
    assert!(String::from_utf8(b).unwrap().contains("Chưa cấu hình Gemini API Key"));

    // 11. Asset render_ai.js, camera_director.js & camera_pad.js phục vụ chuẩn, lọc tóm tắt theo phòng hoạt động
    let (r, _) = call(&e.local, "GET", "/static/render_ai.js", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let (r, _) = call(&e.local, "GET", "/static/camera_director.js", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let (r, _) = call(&e.local, "GET", "/static/camera_pad.js", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let (r, b) = call(&e.local, "GET", "/thiet-ke/1/render?room=1", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let room_meta: Value = serde_json::from_slice(&b).unwrap();
    assert!(room_meta["sceneSummary"].as_str().unwrap().contains("Công trình"));

    unsafe { std::env::remove_var(ai_render::BASE_URL_ENV) };
}

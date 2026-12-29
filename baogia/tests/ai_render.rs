//! Kiểm thử tích hợp Render AI · OpenSpeaker / AI33 Imagen v3 (`https://api.ai33.pro`):
//! - Base64, kiểm tra/che API Key, công thức tính credits, giới hạn 5 MiB và prompt có `@img1` (<= 5.000 ký tự).
//! - Gọi mock server `api.ai33.pro`: header `xi-api-key`, `GET /v1/credits`, `GET /v3/image/models`,
//!   `POST /v3/image` (multipart + `assets` → HTTP 202), thăm dò `GET /v3/task/{id}` (xử lý `doing`, 503 `server_busy`, 429 `Retry-After`, `done` nhiều ảnh),
//!   tải ảnh từ `imageUrl` (không lộ `xi-api-key` ra CDN), và dịch lỗi 401/402/410/413/task error.
//! - Bảo mật web: không lộ API Key ra HTML/JSON, chặn máy LAN chỉnh khóa, lưu & xoá thư viện ảnh render.

use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{Path, State, connect_info::MockConnectInfo},
    http::{HeaderMap, Request, Response, StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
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

/// Ảnh PNG 1×1 hợp lệ tối thiểu để dùng làm ảnh tham chiếu 3D đầu vào.
const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0xF8, 0xCF, 0xC0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, 0xB0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

/// Ảnh PNG 1×1 kết quả thứ nhất.
const OUT_PNG_1: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0x60, 0x60, 0xF8, 0x0F,
    0x00, 0x01, 0x04, 0x01, 0x00, 0x5E, 0xAB, 0x48, 0x7A, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

/// Ảnh WebP tối thiểu hợp lệ (header RIFF....WEBP) cho kết quả thứ hai.
const OUT_WEBP_2: &[u8] = b"RIFF\x14\x00\x00\x00WEBPVP8 \x08\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00";

#[derive(Default)]
struct MockState {
    base_url: String,
    last_key: Option<String>,
    last_content_type: Option<String>,
    last_multipart: Vec<u8>,
    poll_count: u32,
    cdn_saw_api_key: bool,
    mode: String, // "ok" | "ok_2_images_with_retries" | "401" | "402" | "410" | "413" | "task_error"
}

async fn start_mock_ai33() -> (String, Arc<Mutex<MockState>>) {
    let state = Arc::new(Mutex::new(MockState { mode: "ok".into(), ..Default::default() }));

    async fn get_credits(
        State(st): State<Arc<Mutex<MockState>>>,
        headers: HeaderMap,
    ) -> (StatusCode, Json<Value>) {
        let key = headers.get("xi-api-key").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let mut s = st.lock().unwrap();
        s.last_key = Some(key.clone());
        if s.mode == "401" || key.contains("INVALID") {
            return (StatusCode::UNAUTHORIZED, Json(json!({ "error": { "message": "Invalid API key" } })));
        }
        (StatusCode::OK, Json(json!({ "success": true, "credits": 8900 })))
    }

    async fn get_models(
        State(st): State<Arc<Mutex<MockState>>>,
        headers: HeaderMap,
    ) -> (StatusCode, Json<Value>) {
        let key = headers.get("xi-api-key").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let s = st.lock().unwrap();
        if s.mode == "401" || key.contains("INVALID") {
            return (StatusCode::UNAUTHORIZED, Json(json!({ "error": { "message": "Invalid API key" } })));
        }
        (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "models": [{ "id": "image-v3", "resolutions": ["1K", "2K", "4K"], "aspect_ratios": ["auto", "16:9", "4:3", "1:1", "3:4"] }]
            })),
        )
    }

    async fn post_image(
        State(st): State<Arc<Mutex<MockState>>>,
        headers: HeaderMap,
        body: Bytes,
    ) -> (StatusCode, Json<Value>) {
        let key = headers.get("xi-api-key").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let ct = headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let mode = {
            let mut s = st.lock().unwrap();
            s.last_key = Some(key);
            s.last_content_type = Some(ct);
            s.last_multipart = body.to_vec();
            s.poll_count = 0;
            s.mode.clone()
        };
        match mode.as_str() {
            "401" => (StatusCode::UNAUTHORIZED, Json(json!({ "error": { "message": "Invalid API key" } }))),
            "402" => (StatusCode::PAYMENT_REQUIRED, Json(json!({ "error": { "message": "Insufficient credits" } }))),
            "410" => (StatusCode::GONE, Json(json!({ "error": { "message": "Imagen 2 retired" } }))),
            "413" => (StatusCode::PAYLOAD_TOO_LARGE, Json(json!({ "error": { "message": "File too large" } }))),
            _ => (
                StatusCode::ACCEPTED,
                Json(json!({
                    "success": true,
                    "task_id": "task-ai33-demo-001",
                    "credits_used": 1400,
                    "remain_credits": 7500
                })),
            ),
        }
    }

    async fn get_task(
        State(st): State<Arc<Mutex<MockState>>>,
        Path(task_id): Path<String>,
        headers: HeaderMap,
    ) -> Response<Body> {
        let key = headers.get("xi-api-key").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let (mode, step, base) = {
            let mut s = st.lock().unwrap();
            s.last_key = Some(key);
            s.poll_count += 1;
            (s.mode.clone(), s.poll_count, s.base_url.clone())
        };

        if mode == "task_error" {
            return (
                StatusCode::OK,
                Json(json!({
                    "success": true,
                    "data": {
                        "id": task_id,
                        "type": "v3_image",
                        "status": "error",
                        "error_message": "Prompt violated safety policy"
                    }
                })),
            )
                .into_response();
        }

        if mode == "ok_2_images_with_retries" {
            if step == 1 {
                return (
                    StatusCode::OK,
                    Json(json!({
                        "success": true,
                        "data": { "id": task_id, "type": "v3_image", "status": "doing", "progress": 45 }
                    })),
                )
                    .into_response();
            }
            if step == 2 {
                return (
                    StatusCode::SERVICE_UNAVAILABLE,
                    Json(json!({ "code": "server_busy", "message": "Temporary server capacity pressure" })),
                )
                    .into_response();
            }
            if step == 3 {
                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    [(header::RETRY_AFTER, "1")],
                    Json(json!({ "message": "Rate limit exceeded" })),
                )
                    .into_response();
            }
            return (
                StatusCode::OK,
                Json(json!({
                    "success": true,
                    "data": {
                        "id": task_id,
                        "type": "v3_image",
                        "status": "done",
                        "progress": 100,
                        "metadata": {
                            "result_images": [
                                { "imageUrl": format!("{base}/cdn/out1.png"), "width": 1344, "height": 768, "seed": 1234 },
                                { "imageUrl": format!("{base}/cdn/out2.webp"), "width": 1344, "height": 768, "seed": 5678 }
                            ]
                        }
                    }
                })),
            )
                .into_response();
        }

        // Chế độ "ok": poll 1 trả "doing", poll 2 trả "done" với 1 ảnh (hoặc 2 nếu yêu cầu count=2)
        if step == 1 {
            return (
                StatusCode::OK,
                Json(json!({
                    "success": true,
                    "data": { "id": task_id, "type": "v3_image", "status": "doing", "progress": 50 }
                })),
            )
                .into_response();
        }
        let body_str = String::from_utf8_lossy(&st.lock().unwrap().last_multipart).into_owned();
        let want_two = body_str.contains("name=\"generations_count\"\r\n\r\n2");
        let imgs = if want_two {
            json!([
                { "imageUrl": format!("{base}/cdn/out1.png"), "width": 1344, "height": 768, "seed": 1234 },
                { "imageUrl": format!("{base}/cdn/out2.webp"), "width": 1344, "height": 768, "seed": 5678 }
            ])
        } else {
            json!([
                { "imageUrl": format!("{base}/cdn/out1.png"), "width": 1344, "height": 768, "seed": 1234 }
            ])
        };
        (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "data": {
                    "id": task_id,
                    "type": "v3_image",
                    "status": "done",
                    "progress": 100,
                    "metadata": { "result_images": imgs }
                }
            })),
        )
            .into_response()
    }

    async fn get_cdn(
        State(st): State<Arc<Mutex<MockState>>>,
        Path(name): Path<String>,
        headers: HeaderMap,
    ) -> Response<Body> {
        if headers.contains_key("xi-api-key") {
            st.lock().unwrap().cdn_saw_api_key = true;
        }
        if name.ends_with(".webp") {
            ([(header::CONTENT_TYPE, "image/webp")], OUT_WEBP_2.to_vec()).into_response()
        } else {
            ([(header::CONTENT_TYPE, "image/png")], OUT_PNG_1.to_vec()).into_response()
        }
    }

    let app = Router::new()
        .route("/v1/credits", get(get_credits))
        .route("/v3/image/models", get(get_models))
        .route("/v3/image", post(post_image))
        .route("/v3/task/{id}", get(get_task))
        .route("/cdn/{name}", get(get_cdn))
        .with_state(state.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://{addr}");
    state.lock().unwrap().base_url = base.clone();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base, state)
}

#[test]
fn base64_key_credit_and_size_helpers() {
    for sample in [&b""[..], b"a", b"ab", b"abc", b"hello imagen v3!", TINY_PNG] {
        let enc = ai_render::b64_encode(sample);
        if sample.is_empty() {
            assert!(enc.is_empty());
        } else {
            assert_eq!(ai_render::b64_decode(&enc).unwrap(), sample);
        }
    }
    assert!(ai_render::b64_decode("not-valid!").is_err());
    assert_eq!(ai_render::mask_key("sk_ai33_1234567890ABCD"), "sk_a••••ABCD");
    assert_eq!(ai_render::mask_key(""), "");
    assert!(ai_render::validate_api_key("short").is_err());
    assert!(ai_render::validate_api_key("sk_ai33_key has space").is_err());
    assert!(ai_render::validate_api_key("sk_ai33_valid_key_1234").is_ok());

    // Công thức credits chuẩn theo tài liệu POST /v3/image/price:
    assert_eq!(ai_render::estimate_credits("1K", 1, 1), 750);
    assert_eq!(ai_render::estimate_credits("2K", 1, 1), 1400);
    assert_eq!(ai_render::estimate_credits("2K", 2, 1), 2800);
    assert_eq!(ai_render::estimate_credits("4K", 1, 1), 3000);
    assert_eq!(ai_render::estimate_credits("4K", 1, 0), 2800);
    assert_eq!(ai_render::normalize_output_format("PNG"), "png");
    assert_eq!(ai_render::normalize_output_format("anything"), "webp");
    assert!(!ai_render::valid_render_id("../etc/passwd"));
    assert!(ai_render::valid_render_id("r-1735459200000-a1b2c3"));
}

#[test]
fn prompt_references_img1_extracts_materials_and_respects_5000_char_limit() {
    let lib = seed::library();
    let d = design::sample(&lib);
    let summary = ai_render::scene_summary(&d, &lib);
    assert!(summary.contains("Phòng"), "thiếu tên phòng trong tóm tắt: {summary}");
    let first_room = &d.rooms[0];
    let room_sum = ai_render::scene_summary_for(&d, &lib, Some(first_room.id));
    assert!(room_sum.contains(&first_room.name));
    if d.rooms.len() > 1 {
        assert!(!room_sum.contains(&format!("• {}:", d.rooms[1].name)), "lọc phòng không được trộn phòng khác");
    }
    let long_extra = "Giữ ánh sáng tự nhiên đẹp mắt. ".repeat(250);
    let p_fresh = ai_render::build_prompt_with_camera(
        &d,
        &lib,
        "warm_evening",
        "strict",
        &long_extra,
        "Hero corner diagonal, 24mm tilt-shift wide lens",
        Some(first_room.id),
        false,
    );
    assert!(p_fresh.contains("@img1"), "prompt Imagen v3 bắt buộc phải gắn @img1 để tham chiếu ảnh 3D");
    assert!(p_fresh.chars().count() <= 5000, "prompt vượt quá giới hạn 5.000 ký tự của Imagen v3: {}", p_fresh.chars().count());
    assert!(p_fresh.contains("STRICT GEOMETRIC FIDELITY"));
    assert!(p_fresh.contains("CAMERA & LENS COMPOSITION"));
    assert!(p_fresh.contains("24mm tilt-shift"));
    assert!(p_fresh.contains("3000K"));

    let p_refine = ai_render::build_prompt(&d, &lib, "daylight", "magazine", "Thêm rèm voan trắng", true);
    assert!(p_refine.contains("@img1"));
    assert!(p_refine.contains("refining an existing photorealistic interior render"));
    assert!(p_refine.contains("Thêm rèm voan trắng"));
}

#[tokio::test]
async fn mock_ai33_multipart_async_polling_retries_and_error_translation() {
    let (base, state) = start_mock_ai33().await;
    let key = "sk_ai33_TestKey1234567890";

    // 1. Kiểm tra khóa qua GET /v1/credits + GET /v3/image/models
    let base_c = base.clone();
    let t = tokio::task::spawn_blocking(move || ai_render::test_key_at(&base_c, key, "image-v3"))
        .await
        .unwrap()
        .unwrap();
    assert!(t.ok);
    assert_eq!(t.model, "image-v3");
    assert_eq!(t.credits, Some(8900));
    assert_eq!(state.lock().unwrap().last_key.as_deref(), Some(key));

    // 2. Gọi render bất đồng bộ: multipart + @img1 -> HTTP 202 -> poll doing -> 503 server_busy -> 429 Retry-After -> done (2 ảnh)
    state.lock().unwrap().mode = "ok_2_images_with_retries".into();
    let req = ai_render::GenerateReq {
        model: "image-v3".into(),
        prompt: "Convert @img1 into a photorealistic kitchen".into(),
        image_mime: "image/png".into(),
        image_bytes: TINY_PNG.to_vec(),
        aspect_ratio: "16:9".into(),
        image_size: "2K".into(),
        generations_count: 2,
        output_format: "webp".into(),
        seed: Some(42),
    };
    let base_c = base.clone();
    let req_c = req.clone();
    let out = tokio::task::spawn_blocking(move || ai_render::generate_at(&base_c, key, &req_c))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(out.task_id, "task-ai33-demo-001");
    assert_eq!(out.credits_used, Some(1400));
    assert_eq!(out.remain_credits, Some(7500));
    assert_eq!(out.images.len(), 2, "phải tải đủ cả 2 phương án trả về từ result_images");
    assert_eq!(out.images[0].bytes, OUT_PNG_1);
    assert_eq!(out.images[0].mime, "image/png");
    assert_eq!(out.images[0].seed, Some(1234));
    assert_eq!(out.images[1].bytes, OUT_WEBP_2);
    assert_eq!(out.images[1].mime, "image/webp");
    assert_eq!(out.images[1].seed, Some(5678));

    {
        let s = state.lock().unwrap();
        assert!(!s.cdn_saw_api_key, "KHÔNG ĐƯỢC gửi xi-api-key khi tải ảnh từ CDN imageUrl");
        assert!(s.last_content_type.as_deref().unwrap_or("").starts_with("multipart/form-data; boundary="));
        let mp = String::from_utf8_lossy(&s.last_multipart);
        assert!(mp.contains("name=\"prompt\"\r\n\r\nConvert @img1"));
        assert!(mp.contains("name=\"resolution\"\r\n\r\n2K"));
        assert!(mp.contains("name=\"aspect_ratio\"\r\n\r\n16:9"));
        assert!(mp.contains("name=\"generations_count\"\r\n\r\n2"));
        assert!(mp.contains("name=\"model_parameters\"\r\n\r\n{\"output_format\":\"webp\",\"seed\":42}"));
        assert!(mp.contains("name=\"assets\"; filename=\"reference.png\""));
    }

    // 3. Các mã lỗi trả tiếng Việt dễ hiểu
    for (mode, expect) in [
        ("401", "không hợp lệ"),
        ("402", "không đủ credits"),
        ("410", "410 Gone"),
        ("413", "5 MB"),
        ("task_error", "safety policy"),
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
    let dir = std::env::temp_dir().join(format!("baogia-ai33-test-{}-{name}", std::process::id()));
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
    let (mock_url, _state) = start_mock_ai33().await;
    // Chỉ test duy nhất trong tệp này chạm tới biến môi trường BAOGIA_AI33_URL.
    unsafe { std::env::set_var(ai_render::BASE_URL_ENV, &mock_url) };

    let e = web_env("e2e");
    let secret_key = "sk_ai33_SecretKeyNeverLeak9876";

    // 1. Khi chưa cấu hình: không lộ khóa, POST /render báo hướng dẫn rõ ràng
    let (r, b) = call(&e.local, "GET", "/cai-dat?muc=ai", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let html = String::from_utf8(b).unwrap();
    assert!(html.contains("Chưa cấu hình API Key OpenSpeaker / AI33"));

    let (r, b) = call(
        &e.local,
        "POST",
        "/thiet-ke/1/render",
        "application/json",
        json!({ "image": format!("data:image/png;base64,{}", ai_render::b64_encode(TINY_PNG)) }).to_string(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(String::from_utf8(b).unwrap().contains("Chưa cấu hình API Key OpenSpeaker / AI33"));

    // 2. Máy LAN không được phép sửa hoặc kiểm tra API Key
    let (r, _) = call(
        &e.lan,
        "POST",
        "/cai-dat/ai",
        "application/x-www-form-urlencoded",
        format!("act=save&api_key={secret_key}&resolution=2K&output_format=webp"),
    )
    .await;
    assert_eq!(r.status(), StatusCode::UNAUTHORIZED);

    // 3. Máy cục bộ lưu API Key -> HTML chỉ hiển thị bản che, tuyệt đối không lộ khóa gốc
    let (r, b) = call(
        &e.local,
        "POST",
        "/cai-dat/ai",
        "application/x-www-form-urlencoded",
        format!("act=save&api_key={secret_key}&resolution=1K&output_format=png"),
    )
    .await;
    assert_eq!(r.status(), StatusCode::OK);
    let html = String::from_utf8(b).unwrap();
    assert!(html.contains("sk_a••••9876"), "phải hiển thị khóa đã che");
    assert!(!html.contains(secret_key), "TUYỆT ĐỐI KHÔNG ĐƯỢC LỘ KHÓA GỐC RA HTML");

    // 4. Kiểm tra /thiet-ke/1/du-lieu báo đã cấu hình nhưng không lộ khóa
    let (r, b) = call(&e.local, "GET", "/thiet-ke/1/du-lieu", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let data_txt = String::from_utf8(b).unwrap();
    assert!(!data_txt.contains(secret_key), "TUYỆT ĐỐI KHÔNG ĐƯỢC LỘ KHÓA GỐC RA JSON");
    let data: Value = serde_json::from_str(&data_txt).unwrap();
    assert_eq!(data["ai"]["configured"], json!(true));
    assert_eq!(data["ai"]["model"], json!("image-v3"));
    assert_eq!(data["ai"]["resolution"], json!("1K"));
    assert_eq!(data["ai"]["output_format"], json!("png"));

    // 5. Kiểm tra kết nối & số dư qua /cai-dat/ai-test
    let (r, b) = call(&e.local, "POST", "/cai-dat/ai-test", "application/x-www-form-urlencoded", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let test_json: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(test_json["ok"], json!(true));
    assert_eq!(test_json["credits"], json!(8900));
    assert!(test_json["message"].as_str().unwrap().contains("8.900 credits"));

    // 6. Chạy Render AI tạo 2 phương án cùng lúc từ ảnh chụp 3D
    let data_uri = format!("data:image/png;base64,{}", ai_render::b64_encode(TINY_PNG));
    let (r, b) = call(
        &e.local,
        "POST",
        "/thiet-ke/1/render",
        "application/json",
        json!({
            "image": data_uri,
            "size": "2K",
            "aspect": "16:9",
            "count": 2,
            "output_format": "webp",
            "lighting": "warm_evening",
            "style": "photoreal",
            "prompt": "Thêm rèm voan trắng"
        })
        .to_string(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::OK, "render fail: {}", String::from_utf8_lossy(&b));
    let res: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(res["items"].as_array().unwrap().len(), 2);
    assert_eq!(res["credits_used"], json!(1400));
    assert_eq!(res["remain_credits"], json!(7500));
    let rid1 = res["item"]["id"].as_str().unwrap().to_string();
    let img_url = res["imageUrl"].as_str().unwrap().to_string();
    assert_eq!(img_url, format!("/thiet-ke/1/render/{rid1}"));

    // 7. Tải ảnh đã lưu & kiểm tra chống path traversal
    let (r, img_bytes) = call(&e.local, "GET", &img_url, "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(r.headers().get("content-type").unwrap(), "image/png");
    assert_eq!(img_bytes, OUT_PNG_1);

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
            "size": "2K",
            "count": 1,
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

    // 9. Danh sách thư viện có đủ 3 ảnh (2 từ lượt đầu + 1 chỉnh tiếp), rồi xoá 1 ảnh
    let (r, b) = call(&e.local, "GET", "/thiet-ke/1/render", "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::OK);
    let list: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(list["items"].as_array().unwrap().len(), 3);

    let (r, _) = call(&e.local, "POST", &format!("/thiet-ke/1/render/{rid2}/xoa"), "application/json", "{}").await;
    assert_eq!(r.status(), StatusCode::OK);
    let (r, _) = call(&e.local, "GET", &format!("/thiet-ke/1/render/{rid2}"), "text/plain", "").await;
    assert_eq!(r.status(), StatusCode::NOT_FOUND);

    // 10. Xoá API Key trong Cài đặt
    let (r, b) = call(&e.local, "POST", "/cai-dat/ai", "application/x-www-form-urlencoded", "act=clear").await;
    assert_eq!(r.status(), StatusCode::OK);
    assert!(String::from_utf8(b).unwrap().contains("Chưa cấu hình API Key OpenSpeaker / AI33"));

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

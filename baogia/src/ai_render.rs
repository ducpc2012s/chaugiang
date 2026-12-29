//! Render ảnh phối cảnh nội thất siêu thực bằng Gemini API (Nano Banana · BYOK).
//!
//! Dùng trực tiếp khóa API Gemini của chính người dùng (lưu cục bộ trong Cài đặt
//! hoặc biến môi trường `GEMINI_API_KEY`). Ứng dụng không lưu khóa trên máy chủ
//! trung gian nào; mọi yêu cầu đi thẳng từ máy xưởng tới `generativelanguage.googleapis.com`.

use crate::{design::Design, model::*, scene};
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const DEFAULT_MODEL: &str = "gemini-nano-banana-3";
pub const DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com";
/// Cho phép trỏ sang máy chủ giả lập khi chạy kiểm thử cục bộ (không dùng trong sản phẩm).
pub const BASE_URL_ENV: &str = "BAOGIA_GEMINI_URL";

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ModelInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub note: &'static str,
    pub supports_4k: bool,
}

/// Danh sách model Nano Banana chính thức hiện hành trên Gemini API.
pub const MODELS: &[ModelInfo] = &[
    ModelInfo {
        id: "gemini-nano-banana-3",
        label: "Nano Banana 3 (Khuyên dùng)",
        note: "Đời mới nhất — giữ bố cục, vân gỗ và ánh sáng chân thực nhất, hỗ trợ 1K / 2K / 4K.",
        supports_4k: true,
    },
    ModelInfo {
        id: "gemini-nano-banana-2.1",
        label: "Nano Banana 2.1",
        note: "Cân bằng tốt giữa tốc độ, chất lượng và chỉnh sửa nhiều lượt, hỗ trợ 1K / 2K / 4K.",
        supports_4k: true,
    },
    ModelInfo {
        id: "gemini-3.1-flash-lite-image",
        label: "Nano Banana 2 Lite (Nhanh & tiết kiệm)",
        note: "Tốc độ nhanh, chi phí thấp nhất để xem trước ý tưởng bố trí, hỗ trợ 1K / 2K.",
        supports_4k: false,
    },
    ModelInfo {
        id: "gemini-3-pro-image",
        label: "Nano Banana Pro",
        note: "Suy luận chi tiết cao cho phòng nhiều tủ phức tạp và ánh sáng tinh tế, hỗ trợ 1K / 2K / 4K.",
        supports_4k: true,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeySource {
    Settings,
    Env,
    None,
}

impl KeySource {
    pub fn code(self) -> &'static str {
        match self {
            KeySource::Settings => "settings",
            KeySource::Env => "env",
            KeySource::None => "none",
        }
    }
}

/// Lấy Gemini API Key đang hiệu lực: ưu tiên khóa đã lưu trong Cài đặt, sau đó tới `GEMINI_API_KEY`.
pub fn resolve_key(s: &Settings) -> (String, KeySource) {
    let saved = s.gemini_api_key.trim();
    if !saved.is_empty() {
        return (saved.to_string(), KeySource::Settings);
    }
    if let Ok(env) = std::env::var("GEMINI_API_KEY") {
        let env = env.trim();
        if !env.is_empty() {
            return (env.to_string(), KeySource::Env);
        }
    }
    (String::new(), KeySource::None)
}

/// Che bớt API Key khi hiển thị trạng thái (tuyệt đối không trả lại khóa gốc ra HTML/JSON).
pub fn mask_key(key: &str) -> String {
    let k = key.trim();
    if k.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = k.chars().collect();
    if chars.len() >= 10 {
        let head: String = chars[..4].iter().collect();
        let tail: String = chars[chars.len() - 4..].iter().collect();
        format!("{head}••••{tail}")
    } else if chars.len() >= 4 {
        let tail: String = chars[chars.len() - 2..].iter().collect();
        format!("••••{tail}")
    } else {
        "••••".into()
    }
}

pub fn model_info(id: &str) -> Option<&'static ModelInfo> {
    MODELS.iter().find(|m| m.id == id)
}

pub fn normalize_model(id: &str) -> &'static str {
    model_info(id.trim()).map_or(DEFAULT_MODEL, |m| m.id)
}

pub fn validate_api_key(key: &str) -> Result<String, String> {
    let k = key.trim();
    if k.is_empty() {
        return Err("Hãy dán Gemini API Key trước khi lưu.".into());
    }
    if k.len() < 16 || k.len() > 256 || !k.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Định dạng Gemini API Key chưa đúng (chỉ gồm ký tự ASCII liền nhau, tối thiểu 16 ký tự).".into());
    }
    Ok(k.to_string())
}

pub fn base_url() -> String {
    std::env::var(BASE_URL_ENV)
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_string())
}

fn http_agent(timeout: Duration) -> ureq::Agent {
    let c = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .user_agent("baogia-desktop");
    #[cfg(windows)]
    let c = c.tls_config(
        ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::NativeTls)
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build(),
    );
    c.build().new_agent()
}

// ------------------------------------------------------------- Base64 gọn nhẹ (không thêm crate)

const B64_ENC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_ENC[((n >> 18) & 63) as usize] as char);
        out.push(B64_ENC[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_ENC[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_ENC[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn b64_decode(input: &str) -> Result<Vec<u8>> {
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        bail!("dữ liệu ảnh base64 không hợp lệ");
    }
    let val = |b: u8| -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' | b'-' => Some(62),
            b'/' | b'_' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for (i, chunk) in bytes.chunks_exact(4).enumerate() {
        let last = i + 1 == bytes.len() / 4;
        let c0 = val(chunk[0]).context("ký tự base64 không hợp lệ")?;
        let c1 = val(chunk[1]).context("ký tự base64 không hợp lệ")?;
        let p2 = chunk[2] == b'=';
        let p3 = chunk[3] == b'=';
        if (p2 || p3) && !last {
            bail!("dấu đệm base64 nằm sai vị trí");
        }
        if p2 && !p3 {
            bail!("dấu đệm base64 không hợp lệ");
        }
        out.push((c0 << 2) | (c1 >> 4));
        if !p2 {
            let c2 = val(chunk[2]).context("ký tự base64 không hợp lệ")?;
            out.push((c1 << 4) | (c2 >> 2));
            if !p3 {
                let c3 = val(chunk[3]).context("ký tự base64 không hợp lệ")?;
                out.push((c2 << 6) | c3);
            }
        }
    }
    Ok(out)
}

/// Tách chuỗi ảnh (raw base64 hoặc `data:image/png;base64,...`) thành `(mime, clean_base64)`.
pub fn parse_data_image(raw: &str) -> Result<(String, String), String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("Chưa có ảnh chụp khung nhìn 3D để gửi render.".into());
    }
    let (mime, b64) = if let Some(rest) = s.strip_prefix("data:") {
        let (head, body) = rest.split_once(',').ok_or_else(|| "Định dạng ảnh chụp 3D không hợp lệ.".to_string())?;
        let m = head.split(';').next().unwrap_or("image/png").trim().to_ascii_lowercase();
        (m, body)
    } else {
        ("image/png".to_string(), s)
    };
    if !matches!(mime.as_str(), "image/png" | "image/jpeg" | "image/webp") {
        return Err("Chỉ hỗ trợ định dạng ảnh PNG, JPEG hoặc WebP.".into());
    }
    let clean: String = b64.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if clean.len() < 32 {
        return Err("Ảnh chụp 3D bị trống, hãy thử chụp lại góc nhìn 3D.".into());
    }
    if clean.len() > 28 * 1024 * 1024 {
        return Err("Ảnh đầu vào quá lớn (tối đa 20 MB).".into());
    }
    // Xác thực sơ bộ base64 giải mã được.
    b64_decode(&clean).map_err(|_| "Dữ liệu ảnh chụp 3D bị lỗi, hãy thử chụp lại.".to_string())?;
    Ok((mime, clean))
}

fn sniff_mime(bytes: &[u8], fallback: &str) -> &'static str {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        "image/png"
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else {
        match fallback {
            "image/jpeg" | "image/jpg" => "image/jpeg",
            "image/webp" => "image/webp",
            _ => "image/png",
        }
    }
}

fn ext_for_mime(mime: &str) -> &'static str {
    match mime {
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        _ => "png",
    }
}

// ------------------------------------------------------------- Mô tả ngữ cảnh 3D cho Nano Banana

fn finish_label(id: &str, lib: &Library) -> Option<String> {
    if id.is_empty() {
        return None;
    }
    if let Some(c) = lib.book.color(id) {
        return Some(format!("{} ({})", c.display_name(), c.hex));
    }
    scene::FINISHES.iter().find(|f| f.0 == id).map(|f| format!("{} ({})", f.1, f.2))
}

fn floor_label(id: &str) -> &'static str {
    scene::FLOORS.iter().find(|f| f.0 == id).map_or("Sàn gỗ tự nhiên", |f| f.1)
}

fn surface_prompt(board: &Board) -> &'static str {
    match board.surface_kind() {
        BoardSurface::Acrylic => "high-gloss mirror-finish acrylic lacquer",
        BoardSurface::Laminate => "textured satin laminate",
        BoardSurface::Veneer => "natural wood veneer with matte PU clear coat",
        BoardSurface::Paint => "smooth satin 2K painted MDF",
        BoardSurface::Glass => "tinted/clear tempered glass in slim anodized aluminum frame",
        BoardSurface::Rattan => "natural woven cane rattan insert",
        BoardSurface::Melamine => {
            if board.grain { "matte woodgrain melamine" } else { "matte solid-color melamine" }
        }
        BoardSurface::Other => {
            if board.grain { "natural woodgrain architectural panel" } else { "matte architectural cabinetry finish" }
        }
    }
}

/// Tạo bản tóm tắt vật liệu & bố cục phòng hiện tại (tiếng Việt để hiển thị cho người dùng xem trước).
pub fn scene_summary(d: &Design, lib: &Library) -> String {
    scene_summary_for(d, lib, None)
}

/// Tóm tắt vật liệu lọc theo đúng phòng đang chụp (`room_id = Some(id)`) hoặc toàn bộ căn hộ (`None`).
pub fn scene_summary_for(d: &Design, lib: &Library, room_id: Option<u32>) -> String {
    let target_idx = room_id.and_then(|rid| d.rooms.iter().position(|r| r.id == rid));
    let mut lines: Vec<String> = Vec::new();
    if !d.name.trim().is_empty() {
        lines.push(format!("Công trình: {}", d.name.trim()));
    }
    for (idx, r) in d.rooms.iter().enumerate() {
        if target_idx.is_some_and(|t| t != idx) {
            continue;
        }
        let mut s = format!("• {}: cao trần {} mm, sàn {}, tường màu {}", r.name, r.h, floor_label(&r.floor), r.wall);
        if r.ceil.drop > 0 {
            s.push_str(&format!(", trần thạch cao giật cấp {}{}", r.ceil.drop, if r.ceil.led { " có hắt LED" } else { "" }));
        }
        lines.push(s);
    }
    let mut wood_count = 0usize;
    let mut decor_names: Vec<String> = Vec::new();
    for o in &d.objects {
        if let Some(tidx) = target_idx
            && crate::design::room_of(d, o) != Some(tidx)
        {
            continue;
        }
        if o.kind == crate::design::PRODUCT {
            wood_count += 1;
            if wood_count <= 14 {
                let name = if !o.name.is_empty() {
                    o.name.as_str()
                } else {
                    o.product.as_ref().map_or("Tủ gỗ", |p| p.name.as_str())
                };
                let spec = o.spec.as_ref().or_else(|| o.product.as_ref().map(|p| &p.spec));
                let mut desc = format!("• {} ({}×{}×{} mm)", name, o.w, o.d, o.h);
                if let Some(f) = finish_label(&o.color, lib) {
                    desc.push_str(&format!(" — cánh/mặt ngoài: {f}"));
                }
                if !o.color2.is_empty() && o.color2 != o.color
                    && let Some(c2) = finish_label(&o.color2, lib)
                {
                    desc.push_str(&format!(", thùng: {c2}"));
                }
                if let Some(sp) = spec {
                    if let Some(b) = lib.book.board(&sp.front) {
                        desc.push_str(&format!(" [{}]", b.surface_kind().label()));
                    }
                    if sp.style != crate::style::DoorStyle::Flat {
                        desc.push_str(&format!(", kiểu cánh {}", sp.style.label()));
                    }
                    if sp.led || sp.zones().any(|z| z.led) {
                        desc.push_str(", có đèn LED hắt tủ");
                    }
                }
                if o.stone {
                    desc.push_str(", mặt đá bếp/lavabo");
                }
                lines.push(desc);
            }
        } else if let Some(dec) = scene::DECOR.iter().find(|x| x.kind == o.kind) {
            let label = if o.name.is_empty() { dec.name.to_string() } else { o.name.clone() };
            if !decor_names.contains(&label) {
                decor_names.push(label);
            }
        }
    }
    if wood_count > 14 {
        lines.push(format!("• ... và {} hạng mục đồ gỗ khác.", wood_count - 14));
    }
    if !decor_names.is_empty() {
        lines.push(format!("Thiết bị & đồ trang trí: {}", decor_names.join(", ")));
    }
    if lines.is_empty() {
        "Phối cảnh nội thất từ mô hình 3D hiện tại.".into()
    } else {
        lines.join("\n")
    }
}

/// Dựng prompt kiến trúc nội thất chuẩn xác cho Nano Banana từ thiết kế 3D + tuỳ chọn người dùng.
pub fn build_prompt(d: &Design, lib: &Library, lighting: &str, style: &str, user_prompt: &str, is_refine: bool) -> String {
    build_prompt_with_camera(d, lib, lighting, style, user_prompt, "", None, is_refine)
}

/// Dựng prompt kèm thông số ống kính / góc máy kiến trúc và lọc vật liệu theo đúng phòng đang chụp.
#[allow(clippy::too_many_arguments)]
pub fn build_prompt_with_camera(
    d: &Design,
    lib: &Library,
    lighting: &str,
    style: &str,
    user_prompt: &str,
    camera_note: &str,
    room_id: Option<u32>,
    is_refine: bool,
) -> String {
    let target_idx = room_id.and_then(|rid| d.rooms.iter().position(|r| r.id == rid));
    let light_clause = match lighting {
        "warm_evening" => "Warm evening interior lighting: cozy 3000K recessed ceiling downlights, glowing warm recessed LED strips inside glass/display/under-cabinet niches, subtle twilight outside windows, rich atmospheric shadows.",
        "studio" => "Bright, clean, neutral architectural showroom lighting: crisp soft diffused light, balanced white point, accurate true-to-life wood grain and paint colors, minimal harsh glare.",
        "golden_hour" => "Late afternoon golden-hour sunlight streaming softly at an angle across the room, warm sunlit highlights on wood grain and stone surfaces, gentle elongated shadows, serene mood.",
        _ => "Soft natural daylight entering through windows with balanced architectural interior fill light, natural global illumination, realistic contact shadows and ambient occlusion.",
    };

    let style_clause = match style {
        "strict" => "STRICT GEOMETRIC FIDELITY MODE: Preserve 100% of the exact camera perspective, room boundaries, cabinet dimensions, door/drawer divisions, handles, stone countertops, appliances, and fixtures shown in the reference image. Do NOT add, move, or remove furniture. Focus exclusively on photorealistic materials, realistic lighting, reflections, shadows, and surface textures.",
        "magazine" => "EDITORIAL ARCHITECTURAL MAGAZINE MODE: Transform the 3D scene into a luxury interior design photograph (Architectural Digest / Elle Decor quality) while keeping all built-in cabinetry, dimensions, layout, and camera perspective faithful. You may add tasteful, understated finishing touches (subtle sheer curtains on windows, minimal ceramic decor on open shelves or countertops, neat towels in bathroom) without obscuring or altering any cabinets.",
        _ => "PHOTOREALISTIC INTERIOR PHOTOGRAPHY MODE: Transform the 3D CAD preview into a crisp, ultra-realistic architectural interior photograph captured on a full-frame camera with a tilt-shift lens (vertical lines straight, f/8 sharpness). Strictly preserve the camera angle, room geometry, every cabinet's placement, proportions, door divisions, handles, appliances, and fixtures, upgrading all surfaces into true-to-life materials.",
    };

    // Chi tiết bề mặt vật liệu chuẩn từ bảng giá / mẫu 3D (ưu tiên đúng phòng đang chụp).
    let mut mat_hints: Vec<String> = Vec::new();
    for (idx, r) in d.rooms.iter().enumerate() {
        if target_idx.is_some_and(|t| t != idx) {
            continue;
        }
        mat_hints.push(format!(
            "Room '{}' (ceiling {}mm): floor {}, wall color {}, {}.",
            r.name,
            r.h,
            floor_label(&r.floor),
            r.wall,
            if r.ceil.drop > 0 {
                if r.ceil.led { "recessed gypsum tray ceiling with warm indirect cove LED light" } else { "recessed gypsum tray ceiling" }
            } else {
                "clean matte white gypsum ceiling"
            }
        ));
    }
    let in_scope = |o: &&crate::design::Object| target_idx.is_none_or(|t| crate::design::room_of(d, o) == Some(t));
    for o in d.objects.iter().filter(|o| o.kind == crate::design::PRODUCT && in_scope(o)).take(14) {
        let name = if !o.name.is_empty() { o.name.as_str() } else { o.product.as_ref().map_or("Cabinet", |p| p.name.as_str()) };
        let spec = o.spec.as_ref().or_else(|| o.product.as_ref().map(|p| &p.spec));
        let front_fin = finish_label(&o.color, lib).unwrap_or_else(|| "matching cabinetry finish".into());
        let surf = spec.and_then(|sp| lib.book.board(&sp.front)).map(surface_prompt).unwrap_or("matte architectural cabinetry surface");
        let mut line = format!("- {name}: {front_fin} ({surf})");
        if o.stone {
            line.push_str(", honed quartz/marble stone countertop with subtle realistic veining");
        }
        if spec.is_some_and(|sp| sp.led || sp.zones().any(|z| z.led)) {
            line.push_str(", illuminated warm 3000K recessed LED strips");
        }
        mat_hints.push(line);
    }
    let decor_list: Vec<&str> = d.objects.iter()
        .filter(|o| o.kind != crate::design::PRODUCT && in_scope(o))
        .filter_map(|o| scene::DECOR.iter().find(|x| x.kind == o.kind).map(|x| x.name))
        .take(16)
        .collect();
    if !decor_list.is_empty() {
        mat_hints.push(format!(
            "Appliances & fixtures present (render with realistic brushed steel, ceramic glaze, chrome faucets, tempered glass): {}.",
            decor_list.join(", ")
        ));
    }

    let mut prompt = String::with_capacity(1600);
    if is_refine {
        prompt.push_str("You are refining an existing photorealistic interior render. Keep the room layout, camera perspective, cabinetry proportions, and photorealistic architectural quality intact, and apply ONLY the requested adjustments cleanly without artifacts.\n\n");
    } else {
        prompt.push_str("Convert the attached 3D interior layout viewport into a high-resolution photorealistic architectural interior photograph.\n\n");
    }
    prompt.push_str(style_clause);
    let cam = camera_note.trim();
    if !cam.is_empty() && !is_refine {
        prompt.push_str("\n\nCAMERA & LENS COMPOSITION:\n");
        prompt.push_str(&cam.chars().take(400).collect::<String>());
    }
    prompt.push_str("\n\nLIGHTING & MOOD:\n");
    prompt.push_str(light_clause);
    if !mat_hints.is_empty() {
        prompt.push_str("\n\nREAL MATERIAL & SCENE SPECIFICATION FROM THE 3D MODEL:\n");
        prompt.push_str(&mat_hints.join("\n"));
    }
    prompt.push_str("\n\nQUALITY REQUIREMENTS: Clean architectural verticals, realistic wood grain direction, crisp cabinet reveals and shadow gaps (2-3mm), physically plausible reflections on glass/acrylic/stone/chrome, no watermarks, no overlaid text, no UI artifacts, no distorted handles or extra floating objects.");

    let extra = user_prompt.trim();
    if !extra.is_empty() {
        prompt.push_str("\n\nADDITIONAL USER INSTRUCTIONS (high priority):\n");
        prompt.push_str(&extra.chars().take(1500).collect::<String>());
    }
    prompt
}

// ------------------------------------------------------------- Gọi Gemini REST API

#[derive(Clone, Debug, Serialize)]
pub struct KeyTestResult {
    pub ok: bool,
    pub model: String,
    pub display_name: String,
}

fn translate_api_error(status: u16, body: &str) -> String {
    let api_msg = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v.get("error")?.get("message")?.as_str().map(String::from))
        .unwrap_or_default();
    let lower = api_msg.to_lowercase();
    if status == 401 || lower.contains("api key not valid") || lower.contains("api_key_invalid") {
        return "API Key không hợp lệ hoặc đã bị thu hồi. Hãy kiểm tra lại khóa trong Cài đặt → Render AI.".into();
    }
    if status == 403 {
        if lower.contains("billing") || lower.contains("paid") || lower.contains("tier") {
            return format!("Model này yêu cầu bật thanh toán (Pay-as-you-go) trên Google AI Studio / Google Cloud. Hãy thử chọn model khác hoặc kiểm tra gói API. ({api_msg})");
        }
        return format!("API Key không có quyền gọi model này (403). {}", if api_msg.is_empty() { "Kiểm tra giới hạn khóa trong Google AI Studio." } else { &api_msg });
    }
    if status == 429 || lower.contains("quota") || lower.contains("resource_exhausted") || lower.contains("rate limit") {
        return "API Key đã vượt hạn mức / hết quota tạm thời (429). Hãy đợi một lát, đổi sang Nano Banana 2 Lite, hoặc kiểm tra hạn mức thanh toán trên Google AI Studio.".into();
    }
    if status == 404 {
        return format!("Model không khả dụng với API Key này (404). Hãy thử chọn model Nano Banana khác. {}", api_msg);
    }
    if status == 400 {
        return format!("Yêu cầu không hợp lệ (400): {}", if api_msg.is_empty() { "kiểm tra lại tỷ lệ khung hình hoặc độ phân giải." } else { &api_msg });
    }
    if status >= 500 {
        return format!("Máy chủ Google Gemini tạm bận (mã {status}), hãy thử lại sau vài giây.");
    }
    if !api_msg.is_empty() {
        format!("Gemini API trả lỗi (mã {status}): {api_msg}")
    } else {
        format!("Gemini API trả lỗi (mã {status}).")
    }
}

/// Kiểm tra nhanh Gemini API Key bằng endpoint metadata (`GET /v1beta/models/{model}` — không tốn chi phí sinh ảnh).
pub fn test_key(api_key: &str, model: &str) -> Result<KeyTestResult, String> {
    test_key_at(&base_url(), api_key, model)
}

pub fn test_key_at(base: &str, api_key: &str, model: &str) -> Result<KeyTestResult, String> {
    let key = validate_api_key(api_key)?;
    let model = normalize_model(model);
    let url = format!("{}/v1beta/models/{model}", base.trim_end_matches('/'));
    let mut res = http_agent(Duration::from_secs(15))
        .get(&url)
        .header("x-goog-api-key", &key)
        .call()
        .map_err(|e| format!("Không kết nối được tới máy chủ Google Gemini. Kiểm tra mạng Internet hoặc tường lửa. ({e})"))?;
    let status = res.status().as_u16();
    let body = res.body_mut().with_config().limit(256 * 1024).read_to_string().unwrap_or_default();
    if status >= 400 {
        return Err(translate_api_error(status, &body));
    }
    let display_name = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|v| v.get("displayName")?.as_str().map(String::from))
        .unwrap_or_else(|| model.to_string());
    Ok(KeyTestResult { ok: true, model: model.to_string(), display_name })
}

#[derive(Clone, Debug)]
pub struct GenerateReq {
    pub model: String,
    pub prompt: String,
    pub image_mime: String,
    pub image_b64: String,
    pub aspect_ratio: String,
    pub image_size: String,
}

#[derive(Clone, Debug)]
pub struct GenerateOut {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub text: String,
}

const VALID_ASPECTS: &[&str] = &["16:9", "4:3", "3:2", "1:1", "3:4", "9:16"];
const VALID_SIZES: &[&str] = &["1K", "2K", "4K"];

pub fn normalize_aspect(s: &str) -> Option<&'static str> {
    let t = s.trim();
    VALID_ASPECTS.iter().copied().find(|a| *a == t)
}

pub fn normalize_size(s: &str, model: &str) -> &'static str {
    let t = s.trim().to_ascii_uppercase();
    let picked = VALID_SIZES.iter().copied().find(|z| *z == t).unwrap_or("2K");
    if picked == "4K" && model_info(model).is_some_and(|m| !m.supports_4k) {
        "2K"
    } else {
        picked
    }
}

/// Gọi `POST /v1beta/models/{model}:generateContent` để render ảnh phối cảnh từ ảnh 3D + prompt.
pub fn generate(api_key: &str, req: &GenerateReq) -> Result<GenerateOut, String> {
    generate_at(&base_url(), api_key, req)
}

pub fn generate_at(base: &str, api_key: &str, req: &GenerateReq) -> Result<GenerateOut, String> {
    let key = validate_api_key(api_key)?;
    let model = normalize_model(&req.model);
    let size = normalize_size(&req.image_size, model);
    let mut img_cfg = serde_json::Map::new();
    if let Some(ar) = normalize_aspect(&req.aspect_ratio) {
        img_cfg.insert("aspectRatio".into(), json!(ar));
    }
    img_cfg.insert("imageSize".into(), json!(size));

    // Lưu ý: KHÔNG gửi temperature/topP/topK/seed cho model Nano Banana (gây lỗi 400 INVALID_ARGUMENT).
    let payload = json!({
        "contents": [{
            "role": "user",
            "parts": [
                { "text": req.prompt },
                {
                    "inlineData": {
                        "mimeType": req.image_mime,
                        "data": req.image_b64
                    }
                }
            ]
        }],
        "generationConfig": {
            "responseModalities": ["TEXT", "IMAGE"],
            "imageConfig": Value::Object(img_cfg)
        }
    });

    let payload_bytes = serde_json::to_vec(&payload)
        .map_err(|e| format!("Không đóng gói được dữ liệu gửi Gemini API: {e}"))?;
    let url = format!("{}/v1beta/models/{model}:generateContent", base.trim_end_matches('/'));
    let mut res = http_agent(Duration::from_secs(180))
        .post(&url)
        .header("x-goog-api-key", &key)
        .header("content-type", "application/json")
        .send(&payload_bytes)
        .map_err(|e| {
            let msg = e.to_string();
            if msg.to_lowercase().contains("timeout") || msg.to_lowercase().contains("timed out") {
                "Yêu cầu render quá thời gian chờ. Hãy thử lại hoặc chọn độ phân giải 1K / 2K.".into()
            } else {
                format!("Không kết nối được tới Google Gemini API. Kiểm tra mạng Internet rồi thử lại. ({msg})")
            }
        })?;

    let status = res.status().as_u16();
    // Ảnh 4K PNG base64 có thể đạt ~30–40 MB.
    let body = res
        .body_mut()
        .with_config()
        .limit(64 * 1024 * 1024)
        .read_to_string()
        .map_err(|e| format!("Không đọc được dữ liệu ảnh từ Gemini API: {e}"))?;

    if status >= 400 {
        return Err(translate_api_error(status, &body));
    }

    let root: Value = serde_json::from_str(&body).map_err(|_| "Phản hồi từ Gemini API không đúng định dạng JSON.".to_string())?;

    if let Some(reason) = root.pointer("/promptFeedback/blockReason").and_then(Value::as_str) {
        return Err(format!("Yêu cầu bị bộ lọc an toàn của Google từ chối ({reason}). Hãy diễn đạt lại mô tả ngắn gọn, tập trung vào vật liệu nội thất."));
    }

    let cand = root
        .get("candidates")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .ok_or_else(|| "Gemini không trả về kết quả nào. Hãy thử lại hoặc rút gọn mô tả.".to_string())?;

    let parts = cand.pointer("/content/parts").and_then(Value::as_array);
    let mut texts: Vec<String> = Vec::new();
    let mut final_img: Option<(String, String)> = None;

    if let Some(parts) = parts {
        for p in parts {
            // Bỏ qua các ảnh nháp nội bộ của chế độ Thinking (`thought: true`).
            if p.get("thought").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            if let Some(t) = p.get("text").and_then(Value::as_str) {
                let t = t.trim();
                if !t.is_empty() {
                    texts.push(t.to_string());
                }
            }
            let inline = p.get("inlineData").or_else(|| p.get("inline_data"));
            if let Some(d) = inline
                && let Some(b64) = d.get("data").and_then(Value::as_str)
                && !b64.trim().is_empty()
            {
                let mime = d
                    .get("mimeType")
                    .or_else(|| d.get("mime_type"))
                    .and_then(Value::as_str)
                    .unwrap_or("image/png")
                    .to_string();
                final_img = Some((mime, b64.to_string()));
            }
        }
    }

    let Some((raw_mime, b64)) = final_img else {
        let finish = cand.get("finishReason").and_then(Value::as_str).unwrap_or("");
        let note = texts.join(" ");
        return Err(if !finish.is_empty() && finish != "STOP" {
            format!("Gemini dừng sinh ảnh (lý do: {finish}). {}", note)
        } else if !note.is_empty() {
            format!("Gemini chỉ trả về chữ mà chưa tạo ảnh: {note}")
        } else {
            "Gemini chưa trả về ảnh trong phản hồi. Hãy thử lại.".into()
        });
    };

    let bytes = b64_decode(&b64).map_err(|_| "Không giải mã được dữ liệu ảnh từ Gemini API.".to_string())?;
    if bytes.len() < 16 {
        return Err("Ảnh trả về từ Gemini API bị lỗi hoặc trống.".into());
    }
    let mime = sniff_mime(&bytes, &raw_mime).to_string();
    Ok(GenerateOut { bytes, mime, text: texts.join("\n") })
}

// ------------------------------------------------------------- Lưu thư viện ảnh render theo thiết kế

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RenderItem {
    pub id: String,
    pub created_ms: u64,
    pub created_label: String,
    pub model: String,
    pub size: String,
    pub aspect: String,
    pub lighting: String,
    pub style: String,
    pub prompt: String,
    #[serde(default)]
    pub note: String,
    pub mime: String,
    #[serde(default)]
    pub bytes_len: usize,
    #[serde(default)]
    pub refined_from: String,
}

pub fn valid_render_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn render_dir(root: &Path, design_id: i64) -> PathBuf {
    root.join("render").join(design_id.to_string())
}

fn new_render_id() -> Result<(String, u64)> {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64;
    let mut rnd = [0u8; 3];
    getrandom::fill(&mut rnd).map_err(|e| anyhow!("không tạo được mã ảnh: {e}"))?;
    let hex: String = rnd.iter().map(|b| format!("{b:02x}")).collect();
    Ok((format!("r-{ms}-{hex}"), ms))
}

#[derive(Clone, Debug)]
pub struct SaveMeta {
    pub model: String,
    pub size: String,
    pub aspect: String,
    pub lighting: String,
    pub style: String,
    pub prompt: String,
    pub note: String,
    pub refined_from: String,
}

pub fn save_render(root: &Path, design_id: i64, bytes: &[u8], mime: &str, meta: SaveMeta) -> Result<RenderItem> {
    let dir = render_dir(root, design_id);
    std::fs::create_dir_all(&dir).with_context(|| format!("không tạo được thư mục {}", dir.display()))?;
    let (id, created_ms) = new_render_id()?;
    let ext = ext_for_mime(mime);
    let img_path = dir.join(format!("{id}.{ext}"));
    let json_path = dir.join(format!("{id}.json"));
    let created_label = chrono::Local::now().format("%d/%m %H:%M").to_string();
    let item = RenderItem {
        id: id.clone(),
        created_ms,
        created_label,
        model: meta.model,
        size: meta.size,
        aspect: meta.aspect,
        lighting: meta.lighting,
        style: meta.style,
        prompt: meta.prompt,
        note: meta.note,
        mime: mime.to_string(),
        bytes_len: bytes.len(),
        refined_from: meta.refined_from,
    };
    std::fs::write(&img_path, bytes).with_context(|| format!("không ghi được {}", img_path.display()))?;
    let meta_bytes = serde_json::to_vec_pretty(&item)?;
    std::fs::write(&json_path, meta_bytes).with_context(|| format!("không ghi được {}", json_path.display()))?;
    Ok(item)
}

pub fn list_renders(root: &Path, design_id: i64) -> Result<Vec<RenderItem>> {
    let dir = render_dir(root, design_id);
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut items = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        if let Ok(raw) = std::fs::read(&path)
            && let Ok(item) = serde_json::from_slice::<RenderItem>(&raw)
            && valid_render_id(&item.id)
        {
            let img = dir.join(format!("{}.{}", item.id, ext_for_mime(&item.mime)));
            if img.exists() {
                items.push(item);
            }
        }
    }
    items.sort_by(|a, b| b.created_ms.cmp(&a.created_ms));
    items.truncate(40);
    Ok(items)
}

pub fn load_render(root: &Path, design_id: i64, rid: &str) -> Result<Option<(Vec<u8>, String)>> {
    if !valid_render_id(rid) {
        return Ok(None);
    }
    let dir = render_dir(root, design_id);
    let json_path = dir.join(format!("{rid}.json"));
    let mime = std::fs::read(&json_path)
        .ok()
        .and_then(|b| serde_json::from_slice::<RenderItem>(&b).ok())
        .map(|m| m.mime)
        .unwrap_or_else(|| "image/png".to_string());
    for ext in [ext_for_mime(&mime), "png", "jpg", "webp"] {
        let p = dir.join(format!("{rid}.{ext}"));
        if p.exists() {
            let bytes = std::fs::read(&p)?;
            let detected = sniff_mime(&bytes, &mime).to_string();
            return Ok(Some((bytes, detected)));
        }
    }
    Ok(None)
}

pub fn delete_render(root: &Path, design_id: i64, rid: &str) -> Result<bool> {
    if !valid_render_id(rid) {
        return Ok(false);
    }
    let dir = render_dir(root, design_id);
    let mut removed = false;
    for ext in ["json", "png", "jpg", "webp"] {
        let p = dir.join(format!("{rid}.{ext}"));
        if p.exists() && std::fs::remove_file(&p).is_ok() {
            removed = true;
        }
    }
    Ok(removed)
}

//! Render ảnh phối cảnh nội thất siêu thực bằng OpenSpeaker / AI33 Imagen v3 (`https://api.ai33.pro`).
//!
//! Dùng trực tiếp API Key của người dùng (lưu cục bộ trong Cài đặt hoặc biến môi trường
//! `AI33_API_KEY` / `OPENSPEAKER_API_KEY`) gửi qua header `xi-api-key`.
//! Quy trình bất đồng bộ theo tài liệu Imagen v3:
//! 1. `POST /v3/image` (multipart/form-data gồm ảnh tham chiếu `assets` và prompt có `@img1`) → trả `task_id` (HTTP 202).
//! 2. Thăm dò `GET /v3/task/{task_id}` (tôn trọng `Retry-After` khi 429 và thử lại khi 503 `server_busy`).
//! 3. Tải ảnh kết quả từ `data.metadata.result_images[].imageUrl` và lưu cục bộ theo thiết kế.

use crate::{design::Design, model::*, scene};
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const DEFAULT_MODEL: &str = "image-v3";
pub const DEFAULT_BASE_URL: &str = "https://api.ai33.pro";
/// Cho phép trỏ sang máy chủ giả lập khi chạy kiểm thử cục bộ (không dùng trong sản phẩm).
pub const BASE_URL_ENV: &str = "BAOGIA_AI33_URL";
/// Giới hạn mỗi ảnh tham chiếu của Imagen v3 (5 MiB theo tài liệu).
pub const MAX_ASSET_BYTES: usize = 5 * 1024 * 1024;
/// Giới hạn độ dài prompt của Imagen v3 (5.000 ký tự theo tài liệu; chừa đệm an toàn).
pub const MAX_PROMPT_CHARS: usize = 4_950;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ModelInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub note: &'static str,
    pub supports_4k: bool,
}

/// Model tạo & chỉnh sửa ảnh tham chiếu Imagen v3 trên OpenSpeaker / AI33 (`POST /v3/image`).
pub const MODELS: &[ModelInfo] = &[ModelInfo {
    id: "image-v3",
    label: "Imagen v3 (api.ai33.pro)",
    note: "Tạo & chỉnh sửa phối cảnh từ ảnh 3D tham chiếu (@img1), hỗ trợ 1K (750 cr), 2K (1.400 cr), 4K (3.000 cr) và xuất 1–4 phương án.",
    supports_4k: true,
}];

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

/// Lấy OpenSpeaker / AI33 API Key đang hiệu lực: ưu tiên khóa trong Cài đặt, sau đó tới `AI33_API_KEY` / `OPENSPEAKER_API_KEY`.
pub fn resolve_key(s: &Settings) -> (String, KeySource) {
    let saved = s.ai33_api_key.trim();
    if !saved.is_empty() {
        return (saved.to_string(), KeySource::Settings);
    }
    for var in ["AI33_API_KEY", "OPENSPEAKER_API_KEY"] {
        if let Ok(env) = std::env::var(var) {
            let env = env.trim();
            if !env.is_empty() {
                return (env.to_string(), KeySource::Env);
            }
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
        return Err("Hãy dán API Key OpenSpeaker / AI33 trước khi lưu.".into());
    }
    if k.len() < 8 || k.len() > 256 || !k.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Định dạng API Key chưa đúng (chỉ gồm ký tự ASCII liền nhau, tối thiểu 8 ký tự).".into());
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

/// Công thức tính credits theo tài liệu `POST /v3/image/price`:
/// 1K = 550, 2K = 1200, 4K = 2800 credits/ảnh; mỗi ảnh tham chiếu cộng 200 credits/ảnh.
pub fn estimate_credits(resolution: &str, generations_count: u8, asset_count: u8) -> u64 {
    let base: u64 = match normalize_size(resolution, DEFAULT_MODEL) {
        "1K" => 550,
        "4K" => 2800,
        _ => 1200,
    };
    let count = u64::from(generations_count.clamp(1, 4));
    let surcharge = 200 * u64::from(asset_count.min(8));
    (base + surcharge) * count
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

/// Tách chuỗi ảnh (raw base64 hoặc `data:image/png;base64,...`) thành `(mime, raw_bytes)`.
pub fn parse_data_image_bytes(raw: &str) -> Result<(String, Vec<u8>), String> {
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
    let bytes = b64_decode(&clean).map_err(|_| "Dữ liệu ảnh chụp 3D bị lỗi, hãy thử chụp lại.".to_string())?;
    if bytes.len() > MAX_ASSET_BYTES {
        return Err("Ảnh tham chiếu vượt quá giới hạn 5 MB của Imagen v3. Hãy chọn định dạng WebP hoặc giảm kích thước ảnh.".into());
    }
    let real_mime = sniff_mime(&bytes, &mime).to_string();
    Ok((real_mime, bytes))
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

// ------------------------------------------------------------- Đóng gói multipart/form-data thuần Rust

struct MultipartBuilder {
    boundary: String,
    body: Vec<u8>,
}

impl MultipartBuilder {
    fn new() -> Self {
        let mut rnd = [0u8; 8];
        let _ = getrandom::fill(&mut rnd);
        let hex: String = rnd.iter().map(|b| format!("{b:02x}")).collect();
        Self { boundary: format!("----BaoGiaAi33{hex}"), body: Vec::with_capacity(4096) }
    }

    fn text(&mut self, name: &str, value: &str) {
        self.body.extend_from_slice(b"--");
        self.body.extend_from_slice(self.boundary.as_bytes());
        self.body.extend_from_slice(b"\r\nContent-Disposition: form-data; name=\"");
        self.body.extend_from_slice(name.as_bytes());
        self.body.extend_from_slice(b"\"\r\n\r\n");
        self.body.extend_from_slice(value.as_bytes());
        self.body.extend_from_slice(b"\r\n");
    }

    fn file(&mut self, name: &str, filename: &str, mime: &str, bytes: &[u8]) {
        self.body.extend_from_slice(b"--");
        self.body.extend_from_slice(self.boundary.as_bytes());
        self.body.extend_from_slice(b"\r\nContent-Disposition: form-data; name=\"");
        self.body.extend_from_slice(name.as_bytes());
        self.body.extend_from_slice(b"\"; filename=\"");
        self.body.extend_from_slice(filename.as_bytes());
        self.body.extend_from_slice(b"\"\r\nContent-Type: ");
        self.body.extend_from_slice(mime.as_bytes());
        self.body.extend_from_slice(b"\r\n\r\n");
        self.body.extend_from_slice(bytes);
        self.body.extend_from_slice(b"\r\n");
    }

    fn finish(mut self) -> (String, Vec<u8>) {
        self.body.extend_from_slice(b"--");
        self.body.extend_from_slice(self.boundary.as_bytes());
        self.body.extend_from_slice(b"--\r\n");
        (format!("multipart/form-data; boundary={}", self.boundary), self.body)
    }
}

// ------------------------------------------------------------- Mô tả ngữ cảnh 3D cho Imagen v3 (@img1)

fn finish_label(id: &str, lib: &Library) -> Option<String> {
    if id.is_empty() {
        return None;
    }
    if let Some(c) = lib.book.color(id) {
        return Some(format!("{} ({})", c.display_name(), c.hex));
    }
    if let (Some(name), Some(hex)) = (scene::finish_name(id), scene::finish_hex(id)) {
        return Some(format!("{name} ({hex})"));
    }
    crate::catalog::builtin_color(id).map(|c| format!("{} ({})", c.display_name(), c.hex))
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

fn color_surface_prompt(color: Option<&BoardColor>, board: Option<&Board>) -> &'static str {
    if let Some(b) = board
        && matches!(b.surface_kind(), BoardSurface::Glass | BoardSurface::Rattan | BoardSurface::Paint)
    {
        return surface_prompt(b);
    }
    if let Some(c) = color {
        if c.surface == "acrylic" {
            if matches!(c.finish.as_str(), "matte" | "supermatte") {
                return if c.is_wood_pattern() {
                    "matte woodgrain acrylic panel"
                } else {
                    "ultra-matte acrylic cabinetry panel"
                };
            }
            if matches!(c.finish.as_str(), "metallic" | "pearl") || c.pattern == "kl" {
                return "high-gloss metallic acrylic lacquer";
            }
            if matches!(c.pattern.as_str(), "betong" | "tra") {
                return "high-gloss concrete / travertine-effect acrylic lacquer";
            }
            return "high-gloss mirror-finish acrylic lacquer";
        }
        if c.surface == "veneer" {
            return "natural wood veneer with matte PU clear coat";
        }
        if c.finish == "gloss" {
            return if c.surface == "laminate" {
                if c.pattern == "kl" {
                    "high-gloss metallic architectural laminate"
                } else if matches!(c.pattern.as_str(), "da" | "maicat") {
                    "high-gloss veined stone / marble architectural laminate"
                } else if c.is_wood_pattern() {
                    "high-gloss woodgrain architectural laminate"
                } else {
                    "high-gloss architectural laminate"
                }
            } else {
                "high-gloss mirror-finish architectural panel"
            };
        }
        if matches!(c.pattern.as_str(), "betong" | "tra") {
            return "matte textured concrete / travertine architectural finish";
        }
        if matches!(c.finish.as_str(), "metallic" | "pearl") || c.pattern == "kl" {
            return "brushed metallic architectural laminate";
        }
        if c.finish == "stone" || matches!(c.pattern.as_str(), "da" | "maicat") {
            return "veined stone / marble architectural panel";
        }
        if c.finish == "fabric" || c.pattern == "vai" {
            return "fine woven textile-textured cabinetry panel";
        }
        if c.finish == "supermatte" {
            return "ultra-matte velvet soft-touch finish";
        }
        if c.surface == "laminate" {
            return if c.is_wood_pattern() { "textured woodgrain satin laminate" } else { "textured satin laminate" };
        }
        if c.surface == "melamine" {
            return if c.is_wood_pattern() { "matte woodgrain melamine" } else { "matte solid-color melamine" };
        }
    }
    board.map(surface_prompt).unwrap_or("matte architectural cabinetry surface")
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
                if !o.color2.is_empty()
                    && lib.book.resolve_color_id(&o.color2) != lib.book.resolve_color_id(&o.color)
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

/// Dựng prompt kiến trúc nội thất chuẩn xác cho Imagen v3 (luôn gắn `@img1` và bảo đảm <= 5.000 ký tự).
pub fn build_prompt(d: &Design, lib: &Library, lighting: &str, style: &str, user_prompt: &str, is_refine: bool) -> String {
    build_prompt_with_camera(d, lib, lighting, style, user_prompt, "", None, is_refine)
}

/// Dựng prompt kèm thông số ống kính / góc máy / mặt cắt 3D và lọc vật liệu theo đúng phòng đang chụp.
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
        "strict" => "STRICT GEOMETRIC FIDELITY MODE: Preserve 100% of the exact camera perspective, room boundaries, cabinet dimensions, door/drawer divisions, handles, stone countertops, appliances, and fixtures shown in @img1. Do NOT add, move, or remove furniture. Focus exclusively on photorealistic materials, realistic lighting, reflections, shadows, and surface textures.",
        "magazine" => "EDITORIAL ARCHITECTURAL MAGAZINE MODE: Transform @img1 into a luxury interior design photograph (Architectural Digest / Elle Decor quality) while keeping all built-in cabinetry, dimensions, layout, and camera perspective faithful. You may add tasteful, understated finishing touches (subtle sheer curtains on windows, minimal ceramic decor on open shelves or countertops, neat towels in bathroom) without obscuring or altering any cabinets.",
        _ => "PHOTOREALISTIC INTERIOR PHOTOGRAPHY MODE: Transform the 3D CAD viewport in @img1 into a crisp, ultra-realistic architectural interior photograph captured on a full-frame camera with a tilt-shift lens (vertical lines straight, f/8 sharpness). Strictly preserve the camera angle, room geometry, every cabinet's placement, proportions, door divisions, handles, appliances, and fixtures from @img1, upgrading all surfaces into true-to-life materials.",
    };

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
    for o in d.objects.iter().filter(|o| o.kind == crate::design::PRODUCT && in_scope(o)).take(12) {
        let name = if !o.name.is_empty() { o.name.as_str() } else { o.product.as_ref().map_or("Cabinet", |p| p.name.as_str()) };
        let spec = o.spec.as_ref().or_else(|| o.product.as_ref().map(|p| &p.spec));
        let front_fin = finish_label(&o.color, lib).unwrap_or_else(|| "matching cabinetry finish".into());
        let front_col = lib.book.color(&o.color);
        let front_board = spec.and_then(|sp| lib.book.board(&sp.front));
        let surf = color_surface_prompt(front_col, front_board);
        let mut line = format!("- {name}: {front_fin} ({surf})");
        if let Some(sp) = spec {
            match sp.shape {
                Shape::Wall => {
                    let accent = finish_label(&o.color2, lib).unwrap_or_default();
                    let wdesc = match sp.wall_style {
                        WallStyle::TvMarble => format!(", feature TV wall combining fluted wood slats with large bookmatched veined marble stone slab ({accent}) and brushed brass PVD inlay strips"),
                        WallStyle::FullSlats => ", full-height vertical fluted wood slat wall cladding accented with vertical brushed brass PVD strips".into(),
                        WallStyle::ShadowGap => ", architectural flush wood wall panels separated by crisp recessed matte-black aluminum shadow gaps".into(),
                        WallStyle::Headboard => format!(", luxury upholstered fabric/leather vertical cushioned headboard panels ({accent}) with brushed gold inlay trims under wood paneling"),
                        WallStyle::Wainscot => ", classical neoclassical 2K painted wall paneling with crisp rectangular wainscoting moldings, chair rail, and crown cornice".into(),
                        WallStyle::FlutedArch => ", Japandi fluted wood slats framing a softly recessed curved portal wall with warm indirect cove halo".into(),
                        WallStyle::MirrorGlass => ", bronze-tinted fluted glass and smoky bronze mirror wall panels framed in slim matte-black aluminum mullions".into(),
                        WallStyle::LayeredNiche => format!(", 3D layered architectural wall cladding integrated with a recessed vertical display shelf niche ({accent}) with under-shelf warm LEDs"),
                        WallStyle::DividerCnc => ", freestanding wood vertical louver slat and intricately carved openwork CNC lattice room divider".into(),
                        WallStyle::ConcreteWood => format!(", architectural micro-cement / dark slate stone cladding ({accent}) with black reveals paired with warm fluted wood slats"),
                        WallStyle::HiddenDoor => ", flush wood wall paneling seamlessly integrating a concealed frameless hidden door with crisp 3mm shadow reveal and sleek black lever handle".into(),
                        WallStyle::AltarWall => ", serene Vietnamese ancestral worship wall with carved wooden CNC lattice side screens, warm walnut wood backdrop, and a glowing warm-amber backlit circular Truc Chi lotus art medallion".into(),
                    };
                    line.push_str(&wdesc);
                }
                Shape::Altar => {
                    let adesc = match sp.altar_style {
                        AltarStyle::Hanging => ", traditional-modern Vietnamese wall-mounted wooden ancestral altar with upturned end scrolls, concealed offering drawer, and ceiling CNC smoke-guard panel",
                        AltarStyle::Standing => ", dignified modern Vietnamese standing wooden ancestral altar with upturned end scrolls, carved CNC fretwork apron, and nested lower offering table",
                        AltarStyle::Cabinet => ", Vietnamese ancestral wooden altar cabinet with upturned end scrolls, pull-out offering tray, drawers, and symmetrical shaker cabinet doors",
                    };
                    line.push_str(adesc);
                }
                Shape::Box => {
                    for c in sp.cabins.iter().filter(|c| !c.hood.is_none()) {
                        let hdesc = match c.hood {
                            crate::cabin::HoodStyle::None => "",
                            crate::cabin::HoodStyle::Telescopic => ", featuring a recessed pull-out stainless-steel telescopic range-hood bay",
                            crate::cabin::HoodStyle::Integrated => ", featuring a fully integrated concealed under-cabinet range-hood bay with seamless flush cabinet doors",
                            crate::cabin::HoodStyle::TWall => ", featuring an exposed matte-black inverted-T wall chimney range hood beneath a matching upper header cabinet",
                            crate::cabin::HoodStyle::SlantedGlass => ", featuring a sleek angled black tempered-glass range hood beneath an upper duct-enclosure cabinet",
                            crate::cabin::HoodStyle::MantelCanopy => ", featuring a neoclassical stepped mantelpiece wood range-hood canopy with decorative corbels and crown molding",
                            crate::cabin::HoodStyle::SpiceLed => ", featuring a stepped range-hood bay with a warm 3000K backlit open wooden spice niche below",
                        };
                        line.push_str(hdesc);
                    }
                    for c in sp.cabins.iter().filter(|c| !c.dish.is_none()) {
                        let ddesc = if c.dish.is_bifold() {
                            ", featuring a 2-tier stainless-steel pull-down dish rack bay with horizontal bi-fold Blum Aventos HF lift doors"
                        } else {
                            ", featuring a 2-tier stainless-steel pull-down dish rack bay"
                        };
                        line.push_str(ddesc);
                    }
                }
                _ => {}
            }
        }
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
        .take(14)
        .collect();
    if !decor_list.is_empty() {
        mat_hints.push(format!(
            "Appliances & fixtures present (render with realistic brushed steel, ceramic glaze, chrome faucets, tempered glass): {}.",
            decor_list.join(", ")
        ));
    }

    let mut prompt = String::with_capacity(1800);
    if is_refine {
        prompt.push_str("You are refining an existing photorealistic interior render (@img1). Keep the room layout, camera perspective, cabinetry proportions, and photorealistic architectural quality of @img1 intact, and apply ONLY the requested adjustments cleanly without artifacts.\n\n");
    } else {
        prompt.push_str("Convert the attached 3D interior layout viewport (@img1) into a high-resolution photorealistic architectural interior photograph. Faithfully preserve the structure, perspective, and furniture layout of @img1.\n\n");
    }
    prompt.push_str(style_clause);
    let cam = camera_note.trim();
    if !cam.is_empty() && !is_refine {
        prompt.push_str("\n\nCAMERA & LENS COMPOSITION:\n");
        prompt.push_str(&cam.chars().take(420).collect::<String>());
    }
    prompt.push_str("\n\nLIGHTING & MOOD:\n");
    prompt.push_str(light_clause);
    if !mat_hints.is_empty() {
        prompt.push_str("\n\nREAL MATERIAL & SCENE SPECIFICATION FROM THE 3D MODEL:\n");
        let mats = mat_hints.join("\n");
        prompt.push_str(&mats.chars().take(1600).collect::<String>());
    }
    prompt.push_str("\n\nQUALITY REQUIREMENTS: Clean architectural verticals, realistic wood grain direction, crisp cabinet reveals and shadow gaps (2-3mm), physically plausible reflections on glass/acrylic/stone/chrome, no watermarks, no overlaid text, no UI artifacts, no distorted handles or extra floating objects.");

    let extra = user_prompt.trim();
    if !extra.is_empty() {
        let user_block = format!("\n\nADDITIONAL USER INSTRUCTIONS (high priority):\n{}", extra.chars().take(1200).collect::<String>());
        let max_base = MAX_PROMPT_CHARS.saturating_sub(user_block.chars().count());
        if prompt.chars().count() > max_base {
            prompt = prompt.chars().take(max_base).collect();
        }
        prompt.push_str(&user_block);
    } else if prompt.chars().count() > MAX_PROMPT_CHARS {
        prompt = prompt.chars().take(MAX_PROMPT_CHARS).collect();
    }
    prompt
}

// ------------------------------------------------------------- Gọi OpenSpeaker / AI33 Imagen v3 API

#[derive(Clone, Debug, Serialize)]
pub struct KeyTestResult {
    pub ok: bool,
    pub model: String,
    pub display_name: String,
    pub credits: Option<u64>,
}

fn json_u64(v: &Value) -> Option<u64> {
    if let Some(n) = v.as_u64() {
        return Some(n);
    }
    if let Some(f) = v.as_f64() && f.is_finite() && f >= 0.0 {
        return Some(f.round() as u64);
    }
    v.as_str()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|f| f.is_finite() && *f >= 0.0)
        .map(|f| f.round() as u64)
}

fn extract_credits(v: &Value) -> Option<u64> {
    for ptr in [
        "/remain_credits",
        "/ec_remain_credits",
        "/credits",
        "/balance",
        "/data/remain_credits",
        "/data/ec_remain_credits",
        "/data/credits",
        "/data/balance",
    ] {
        if let Some(n) = v.pointer(ptr).and_then(json_u64) {
            return Some(n);
        }
    }
    None
}

fn extract_api_message(body: &str) -> (String, String) {
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return (String::new(), String::new());
    };
    let code = v
        .get("code")
        .or_else(|| v.pointer("/error/code"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let msg = v
        .pointer("/error/message")
        .or_else(|| v.get("error").filter(|e| e.is_string()))
        .or_else(|| v.get("error_message"))
        .or_else(|| v.get("message"))
        .or_else(|| v.get("detail"))
        .or_else(|| v.pointer("/data/error_message"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    (code, msg)
}

fn translate_api_error(status: u16, body: &str) -> String {
    let (code, api_msg) = extract_api_message(body);
    let lower = format!("{} {}", code, api_msg).to_lowercase();
    if status == 401 || lower.contains("invalid api key") || lower.contains("unauthorized") || lower.contains("api_key") {
        return "API Key OpenSpeaker / AI33 không hợp lệ hoặc đã bị thu hồi. Hãy kiểm tra lại khóa trong Cài đặt → Render AI.".into();
    }
    if status == 402 || lower.contains("insufficient") || lower.contains("not enough credit") || lower.contains("credit") && lower.contains("low") {
        return format!(
            "Tài khoản OpenSpeaker / AI33 không đủ credits để render. Hãy nạp thêm credits hoặc chọn độ phân giải thấp hơn (1K = 750 cr).{}",
            if api_msg.is_empty() { String::new() } else { format!(" ({api_msg})") }
        );
    }
    if status == 403 {
        return format!(
            "API Key không có quyền gọi Imagen v3 (403). {}",
            if api_msg.is_empty() { "Hãy kiểm tra trạng thái tài khoản trên OpenSpeaker / AI33." } else { &api_msg }
        );
    }
    if status == 410 {
        return "Endpoint tạo ảnh đã ngừng hỗ trợ (410 Gone). Hãy cập nhật phần mềm lên phiên bản mới nhất.".into();
    }
    if status == 413 {
        return "Ảnh tham chiếu 3D vượt quá giới hạn 5 MB của Imagen v3. Hãy chọn định dạng WebP hoặc chụp lại góc 3D.".into();
    }
    if status == 429 || lower.contains("rate limit") || lower.contains("too many requests") {
        return "Đang chạm giới hạn tốc độ của api.ai33.pro (429). Hãy đợi vài giây rồi thử lại.".into();
    }
    if status == 503 || lower.contains("server_busy") {
        return "Máy chủ api.ai33.pro đang bận tạm thời (503 server_busy). Hãy thử lại sau vài giây.".into();
    }
    if status == 400 || status == 422 {
        return format!(
            "Yêu cầu gửi Imagen v3 chưa hợp lệ ({status}): {}",
            if api_msg.is_empty() { "kiểm tra lại tỷ lệ khung hình, độ phân giải hoặc độ dài mô tả." } else { &api_msg }
        );
    }
    if status >= 500 {
        return format!("Máy chủ api.ai33.pro tạm bận (mã {status}), hãy thử lại sau vài giây.");
    }
    if !api_msg.is_empty() {
        format!("API ai33.pro trả lỗi (mã {status}): {api_msg}")
    } else {
        format!("API ai33.pro trả lỗi (mã {status}).")
    }
}

fn is_server_busy(status: u16, body: &str) -> bool {
    if status != 503 {
        return false;
    }
    let (code, msg) = extract_api_message(body);
    let lower = format!("{code} {msg} {body}").to_lowercase();
    lower.contains("server_busy") || lower.contains("busy") || lower.contains("capacity") || code.is_empty()
}

fn retry_after_secs(res: &ureq::http::Response<ureq::Body>, fallback: u64) -> u64 {
    res.headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|n| n.is_finite() && *n > 0.0)
        .map(|n| (n.ceil() as u64).clamp(1, 20))
        .unwrap_or(fallback)
}

fn sleep_cancelable(dur: Duration, cancel: &AtomicBool) -> bool {
    let deadline = Instant::now() + dur;
    while Instant::now() < deadline {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        std::thread::sleep(left.min(Duration::from_millis(120)));
    }
    !cancel.load(Ordering::Relaxed)
}

/// Kiểm tra kết nối API Key qua `GET /v1/credits` và xác nhận quyền dùng Imagen v3 qua `GET /v3/image/models` (không tốn credits).
pub fn test_key(api_key: &str, model: &str) -> Result<KeyTestResult, String> {
    test_key_at(&base_url(), api_key, model)
}

pub fn test_key_at(base: &str, api_key: &str, model: &str) -> Result<KeyTestResult, String> {
    let key = validate_api_key(api_key)?;
    let model = normalize_model(model);
    let base = base.trim_end_matches('/');
    let agent = http_agent(Duration::from_secs(15));

    let credits_url = format!("{base}/v1/credits");
    let mut res = agent
        .get(&credits_url)
        .header("xi-api-key", &key)
        .header("content-type", "application/json")
        .call()
        .map_err(|e| format!("Không kết nối được tới api.ai33.pro. Kiểm tra mạng Internet hoặc tường lửa. ({e})"))?;
    let status = res.status().as_u16();
    let body = res.body_mut().with_config().limit(256 * 1024).read_to_string().unwrap_or_default();
    if status >= 400 {
        return Err(translate_api_error(status, &body));
    }
    let credits = serde_json::from_str::<Value>(&body).ok().and_then(|v| extract_credits(&v));

    // Xác nhận endpoint Imagen v3 khả dụng (bỏ qua nếu 404 do server mock tối giản, nhưng báo lỗi nếu 401/403).
    let models_url = format!("{base}/v3/image/models");
    if let Ok(mut mres) = agent.get(&models_url).header("xi-api-key", &key).call() {
        let mstatus = mres.status().as_u16();
        if mstatus == 401 || mstatus == 403 {
            let mbody = mres.body_mut().with_config().limit(64 * 1024).read_to_string().unwrap_or_default();
            return Err(translate_api_error(mstatus, &mbody));
        }
    }

    Ok(KeyTestResult {
        ok: true,
        model: model.to_string(),
        display_name: "Imagen v3 (api.ai33.pro)".to_string(),
        credits,
    })
}

#[derive(Clone, Debug)]
pub struct GenerateReq {
    pub model: String,
    pub prompt: String,
    pub image_mime: String,
    pub image_bytes: Vec<u8>,
    pub aspect_ratio: String,
    pub image_size: String,
    pub generations_count: u8,
    pub output_format: String,
    pub seed: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct GeneratedImage {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub seed: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct GenerateOut {
    pub images: Vec<GeneratedImage>,
    pub task_id: String,
    pub credits_used: Option<u64>,
    pub remain_credits: Option<u64>,
}

const VALID_ASPECTS: &[&str] = &["16:9", "4:3", "3:2", "1:1", "3:4", "9:16"];
const VALID_SIZES: &[&str] = &["1K", "2K", "4K"];

pub fn normalize_aspect(s: &str) -> Option<&'static str> {
    let t = s.trim();
    VALID_ASPECTS.iter().copied().find(|a| *a == t)
}

pub fn normalize_size(s: &str, _model: &str) -> &'static str {
    let t = s.trim().to_ascii_uppercase();
    VALID_SIZES.iter().copied().find(|z| *z == t).unwrap_or("2K")
}

pub fn normalize_output_format(s: &str) -> &'static str {
    match s.trim().to_ascii_lowercase().as_str() {
        "png" => "png",
        _ => "webp",
    }
}

pub fn normalize_count(n: u8) -> u8 {
    n.clamp(1, 4)
}

fn allowed_image_url(url: &str, base: &str) -> bool {
    let u = url.trim();
    if u.starts_with("https://") {
        return true;
    }
    let b = base.trim_end_matches('/');
    // Cho phép HTTP cục bộ CHỈ khi khớp chính xác origin của máy chủ giả lập đang kiểm thử.
    u.starts_with(&format!("{b}/"))
}

/// Gọi `POST /v3/image` rồi thăm dò `GET /v3/task/{task_id}` và tải toàn bộ ảnh kết quả về máy.
pub fn generate(api_key: &str, req: &GenerateReq, cancel: &AtomicBool) -> Result<GenerateOut, String> {
    generate_at_with_poll(&base_url(), api_key, req, cancel, Duration::from_millis(1600), Duration::from_secs(180))
}

pub fn generate_at(base: &str, api_key: &str, req: &GenerateReq) -> Result<GenerateOut, String> {
    let cancel = AtomicBool::new(false);
    generate_at_with_poll(base, api_key, req, &cancel, Duration::from_millis(25), Duration::from_secs(30))
}

pub fn generate_at_with_poll(
    base: &str,
    api_key: &str,
    req: &GenerateReq,
    cancel: &AtomicBool,
    base_poll: Duration,
    max_wait: Duration,
) -> Result<GenerateOut, String> {
    let key = validate_api_key(api_key)?;
    if req.image_bytes.len() < 16 {
        return Err("Ảnh chụp khung nhìn 3D bị trống, hãy thử chụp lại.".into());
    }
    if req.image_bytes.len() > MAX_ASSET_BYTES {
        return Err("Ảnh tham chiếu vượt quá giới hạn 5 MB của Imagen v3. Hãy chọn định dạng WebP hoặc chụp lại góc 3D.".into());
    }

    let base = base.trim_end_matches('/');
    let size = normalize_size(&req.image_size, &req.model);
    let aspect = normalize_aspect(&req.aspect_ratio).unwrap_or("auto");
    let count = normalize_count(req.generations_count);
    let out_fmt = normalize_output_format(&req.output_format);
    let prompt_safe: String = req.prompt.trim().chars().take(MAX_PROMPT_CHARS).collect();
    if prompt_safe.is_empty() {
        return Err("Mô tả render không được để trống.".into());
    }

    let mut mp = serde_json::Map::new();
    mp.insert("output_format".into(), json!(out_fmt));
    if let Some(seed) = req.seed {
        mp.insert("seed".into(), json!(seed.min(2_147_483_647)));
    }
    let mp_json = serde_json::to_string(&Value::Object(mp)).unwrap_or_else(|_| r#"{"output_format":"webp"}"#.into());

    let mime = sniff_mime(&req.image_bytes, &req.image_mime);
    let filename = format!("reference.{}", ext_for_mime(mime));

    let mut form = MultipartBuilder::new();
    form.text("prompt", &prompt_safe);
    form.text("resolution", size);
    form.text("aspect_ratio", aspect);
    form.text("generations_count", &count.to_string());
    form.text("model_parameters", &mp_json);
    form.file("assets", &filename, mime, &req.image_bytes);
    let (content_type, body_bytes) = form.finish();

    let create_url = format!("{base}/v3/image");
    let agent = http_agent(Duration::from_secs(60));
    let deadline = Instant::now() + max_wait;

    // Bước 1: Tạo tác vụ bất đồng bộ `POST /v3/image` (tự thử lại nếu gặp 429 hoặc 503 server_busy).
    let mut create_root: Option<Value> = None;
    for attempt in 0..3u32 {
        if cancel.load(Ordering::Relaxed) {
            return Err("Đã huỷ yêu cầu render.".into());
        }
        let mut res = agent
            .post(&create_url)
            .header("xi-api-key", &key)
            .header("content-type", &content_type)
            .send(&body_bytes)
            .map_err(|e| format!("Không kết nối được tới api.ai33.pro. Kiểm tra mạng Internet rồi thử lại. ({e})"))?;
        let status = res.status().as_u16();
        let retry_s = retry_after_secs(&res, 2 * (attempt as u64 + 1));
        let body = res.body_mut().with_config().limit(2 * 1024 * 1024).read_to_string().unwrap_or_default();

        if (status == 429 || is_server_busy(status, &body)) && attempt < 2 {
            let wait = if base_poll < Duration::from_millis(200) {
                base_poll
            } else {
                Duration::from_secs(retry_s)
            };
            if !sleep_cancelable(wait, cancel) {
                return Err("Đã huỷ yêu cầu render.".into());
            }
            continue;
        }
        if status >= 400 {
            return Err(translate_api_error(status, &body));
        }
        let parsed: Value = serde_json::from_str(&body)
            .map_err(|_| "Phản hồi tạo tác vụ từ api.ai33.pro không đúng định dạng JSON.".to_string())?;
        if parsed.get("success").and_then(Value::as_bool) == Some(false) {
            return Err(translate_api_error(400, &body));
        }
        create_root = Some(parsed);
        break;
    }

    let create_root = create_root.ok_or_else(|| "Máy chủ api.ai33.pro đang bận, hãy thử lại sau vài giây.".to_string())?;
    let task_id = create_root
        .get("task_id")
        .or_else(|| create_root.pointer("/data/task_id"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "api.ai33.pro không trả về mã tác vụ (task_id). Hãy thử lại.".to_string())?
        .to_string();
    let credits_used = create_root.get("credits_used").and_then(json_u64);
    let mut remain_credits = extract_credits(&create_root);

    // Bước 2: Thăm dò `GET /v3/task/{task_id}` cho tới khi `status == "done"` hoặc lỗi.
    let poll_url = format!("{base}/v3/task/{task_id}");
    let mut poll_step = 0u32;
    let result_entries: Vec<Value> = loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Đã huỷ chờ kết quả render.".into());
        }
        if Instant::now() >= deadline {
            return Err("Quá thời gian chờ ảnh từ Imagen v3. Hãy thử lại hoặc chọn độ phân giải 1K / 2K.".into());
        }

        let wait = if poll_step == 0 {
            base_poll
        } else if base_poll < Duration::from_millis(200) {
            base_poll
        } else {
            Duration::from_millis((base_poll.as_millis() as u64 + u64::from(poll_step.min(5)) * 300).min(3000))
        };
        if !sleep_cancelable(wait, cancel) {
            return Err("Đã huỷ chờ kết quả render.".into());
        }
        poll_step += 1;

        let mut res = match agent
            .get(&poll_url)
            .header("xi-api-key", &key)
            .header("content-type", "application/json")
            .call()
        {
            Ok(r) => r,
            Err(e) => {
                if Instant::now() + Duration::from_secs(3) < deadline {
                    continue;
                }
                return Err(format!("Mất kết nối khi theo dõi tiến trình render: {e}"));
            }
        };

        let status = res.status().as_u16();
        let retry_s = retry_after_secs(&res, 2);
        let body = res.body_mut().with_config().limit(2 * 1024 * 1024).read_to_string().unwrap_or_default();

        if status == 429 || is_server_busy(status, &body) {
            let backoff = if base_poll < Duration::from_millis(200) {
                base_poll
            } else {
                Duration::from_secs(retry_s)
            };
            if !sleep_cancelable(backoff, cancel) {
                return Err("Đã huỷ chờ kết quả render.".into());
            }
            continue;
        }
        if status >= 400 {
            return Err(translate_api_error(status, &body));
        }

        let root: Value = serde_json::from_str(&body)
            .map_err(|_| "Phản hồi kiểm tra tác vụ từ api.ai33.pro không đúng định dạng JSON.".to_string())?;
        if let Some(rc) = extract_credits(&root) {
            remain_credits = Some(rc);
        }
        let task = root.get("data").filter(|v| v.is_object()).unwrap_or(&root);
        let st = task.get("status").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();

        match st.as_str() {
            "done" | "completed" | "succeeded" => {
                let imgs = task
                    .pointer("/metadata/result_images")
                    .or_else(|| root.pointer("/metadata/result_images"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                if imgs.is_empty() {
                    return Err("Imagen v3 báo hoàn tất nhưng không có đường dẫn ảnh kết quả.".into());
                }
                break imgs;
            }
            "error" | "failed" | "cancelled" | "canceled" => {
                let msg = task
                    .get("error_message")
                    .or_else(|| root.get("error_message"))
                    .or_else(|| task.get("message"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim();
                return Err(if msg.is_empty() {
                    "Tác vụ render trên Imagen v3 thất bại. Hãy thử lại hoặc điều chỉnh mô tả.".into()
                } else {
                    format!("Imagen v3 báo lỗi khi render: {msg}")
                });
            }
            _ => continue,
        }
    };

    // Bước 3: Tải từng ảnh hoàn chỉnh từ `imageUrl` (KHÔNG gửi `xi-api-key` ra máy chủ CDN bên ngoài).
    let dl_agent = http_agent(Duration::from_secs(60));
    let mut images: Vec<GeneratedImage> = Vec::with_capacity(result_entries.len());

    for entry in &result_entries {
        if cancel.load(Ordering::Relaxed) {
            return Err("Đã huỷ tải ảnh kết quả.".into());
        }
        let Some(url) = entry
            .get("imageUrl")
            .or_else(|| entry.get("image_url"))
            .or_else(|| entry.get("url"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        if !allowed_image_url(url, base) {
            return Err("Đường dẫn ảnh trả về không hợp lệ (chỉ chấp nhận HTTPS).".into());
        }
        let mut img_res = dl_agent
            .get(url)
            .call()
            .map_err(|e| format!("Không tải được ảnh kết quả từ Imagen v3: {e}"))?;
        let status = img_res.status().as_u16();
        if status >= 400 {
            return Err(format!("Không tải được ảnh kết quả từ máy chủ lưu trữ (mã {status})."));
        }
        let content_type_hdr = img_res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("image/webp")
            .split(';')
            .next()
            .unwrap_or("image/webp")
            .trim()
            .to_ascii_lowercase();
        let bytes = img_res
            .body_mut()
            .with_config()
            .limit(40 * 1024 * 1024)
            .read_to_vec()
            .map_err(|e| format!("Lỗi đọc dữ liệu ảnh tải về: {e}"))?;
        if bytes.len() < 16 {
            continue;
        }
        let mime = sniff_mime(&bytes, &content_type_hdr).to_string();
        let width = entry.get("width").and_then(json_u64).map(|n| n as u32);
        let height = entry.get("height").and_then(json_u64).map(|n| n as u32);
        let seed = entry.get("seed").and_then(json_u64);
        images.push(GeneratedImage { bytes, mime, width, height, seed });
    }

    if images.is_empty() {
        return Err("Không tải được ảnh nào từ kết quả Imagen v3. Hãy thử lại.".into());
    }

    Ok(GenerateOut { images, task_id, credits_used, remain_credits })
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
        .unwrap_or_else(|| "image/webp".to_string());
    for ext in [ext_for_mime(&mime), "webp", "png", "jpg"] {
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

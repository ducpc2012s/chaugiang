//! Danh mục mã màu ván 4 hãng (An Cường, Minh Long, Mộc Phát, Ba Thanh) và kho ảnh WebP nhúng sẵn (`CBTP` v1).

use crate::model::BoardColor;
use serde::Deserialize;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

static TEXTURE_PACK: &[u8] = include_bytes!("../static/textures.pack");
static CATALOG_JSON: &str = include_str!("../static/catalog.json");

const CBTP_MAGIC: &[u8; 4] = b"CBTP";
const CBTP_VERSION: u32 = 1;
const CBTP_HEADER_LEN: usize = 12;
const CBTP_ENTRY_LEN: usize = 16;

pub const DEFAULT_WOOD_ID: &str = "ac-388ev";
pub const DEFAULT_WHITE_ID: &str = "ac-101sh";

#[derive(Deserialize)]
struct RawCatalog {
    version: u32,
    #[serde(default)]
    legacy_aliases: BTreeMap<String, String>,
    colors: Vec<BoardColor>,
}

struct CatalogData {
    colors: Vec<BoardColor>,
    legacy_aliases: BTreeMap<String, String>,
    by_id: HashMap<String, usize>,
}

static CATALOG: OnceLock<CatalogData> = OnceLock::new();

fn data() -> &'static CatalogData {
    CATALOG.get_or_init(|| {
        let raw: RawCatalog = serde_json::from_str(CATALOG_JSON)
            .expect("embedded baogia/static/catalog.json must be valid JSON");
        assert_eq!(raw.version, 1, "unsupported embedded catalog.json version");
        let mut by_id = HashMap::with_capacity(raw.colors.len());
        for (i, c) in raw.colors.iter().enumerate() {
            by_id.entry(c.id.clone()).or_insert(i);
        }
        CatalogData {
            colors: raw.colors,
            legacy_aliases: raw.legacy_aliases,
            by_id,
        }
    })
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn parse_hash8(hash_hex: &str) -> Option<[u8; 8]> {
    let bytes = hash_hex.as_bytes();
    if bytes.len() != 16 {
        return None;
    }
    let mut key = [0u8; 8];
    for i in 0..8 {
        let hi = hex_nibble(bytes[i * 2])?;
        let lo = hex_nibble(bytes[i * 2 + 1])?;
        key[i] = (hi << 4) | lo;
    }
    Some(key)
}

/// Tra cứu không sao chép (O(log N)) ảnh WebP từ bộ đệm `CBTP` v1 theo mã băm 16 ký tự hex chữ thường.
/// Kiểm tra chặt header, chống tràn số nguyên và chống vượt biên cho dữ liệu hỏng/cắt cụt.
pub fn texture_from_pack<'a>(pack: &'a [u8], hash_hex: &str) -> Option<&'a [u8]> {
    let key = parse_hash8(hash_hex)?;
    if pack.len() < CBTP_HEADER_LEN || &pack[0..4] != CBTP_MAGIC {
        return None;
    }
    let version = u32::from_le_bytes(pack[4..8].try_into().ok()?);
    if version != CBTP_VERSION {
        return None;
    }
    let count = u32::from_le_bytes(pack[8..12].try_into().ok()?) as usize;
    let table_bytes = count.checked_mul(CBTP_ENTRY_LEN)?;
    let table_end = CBTP_HEADER_LEN.checked_add(table_bytes)?;
    if table_end > pack.len() {
        return None;
    }

    let mut lo = 0usize;
    let mut hi = count;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let entry_off = CBTP_HEADER_LEN + mid * CBTP_ENTRY_LEN;
        let entry_key = &pack[entry_off..entry_off + 8];
        match entry_key.cmp(&key[..]) {
            Ordering::Equal => {
                let off = u32::from_le_bytes(pack[entry_off + 8..entry_off + 12].try_into().ok()?) as usize;
                let len = u32::from_le_bytes(pack[entry_off + 12..entry_off + 16].try_into().ok()?) as usize;
                if len == 0 || off < table_end {
                    return None;
                }
                let end = off.checked_add(len)?;
                if end > pack.len() {
                    return None;
                }
                return Some(&pack[off..end]);
            }
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
        }
    }
    None
}

/// Tra cứu ảnh WebP từ `baogia/static/textures.pack` nhúng sẵn.
pub fn texture(hash_hex: &str) -> Option<&'static [u8]> {
    texture_from_pack(TEXTURE_PACK, hash_hex)
}

/// Toàn bộ danh mục màu ván mặc định (3.243 mã hãng, 6 mã nổi bật ở đầu).
pub fn default_colors() -> Vec<BoardColor> {
    data().colors.clone()
}

/// Tham chiếu chỉ-đọc không sao chép tới toàn bộ danh mục màu nhúng sẵn.
pub fn builtin_colors() -> &'static [BoardColor] {
    &data().colors
}

/// Tra cứu 1 mã màu nhúng sẵn theo ID (O(1)).
pub fn builtin_color(id: &str) -> Option<&'static BoardColor> {
    let d = data();
    d.by_id.get(id).map(|&idx| &d.colors[idx])
}

/// Kiểm tra nhanh O(1) xem `id` có thuộc danh mục màu hãng nhúng sẵn hay không.
pub fn has_builtin_id(id: &str) -> bool {
    data().by_id.contains_key(id)
}

/// Ánh xạ 47 mã màu cũ (v7–v12) sang mã hãng mới tương ứng.
pub fn legacy_alias(id: &str) -> Option<&'static str> {
    data().legacy_aliases.get(id).map(String::as_str)
}

/// Bảng ánh xạ đầy đủ 47 mã màu cũ (thứ tự xác định theo `BTreeMap`) cho API JSON.
pub fn legacy_alias_map() -> &'static BTreeMap<String, String> {
    &data().legacy_aliases
}

/// Bỏ dấu tiếng Việt và chuyển về chữ thường (hỗ trợ cả NFC dựng sẵn, NFD tổ hợp và `đ`/`Đ` -> `d`).
pub fn fold_vi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.to_lowercase().chars() {
        if matches!(c, '\u{0300}'..='\u{036f}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}') {
            continue;
        }
        let mapped = match c {
            'à' | 'á' | 'ả' | 'ã' | 'ạ'
            | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ'
            | 'â' | 'ầ' | 'ấ' | 'ẩ' | 'ẫ' | 'ậ'
            | 'ä' | 'å' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ'
            | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ'
            | 'ë' => 'e',
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' | 'ï' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ'
            | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ'
            | 'ơ' | 'ờ' | 'ớ' | 'ở' | 'ỡ' | 'ợ'
            | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ'
            | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự'
            | 'ü' => 'u',
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' | 'ÿ' => 'y',
            'đ' => 'd',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        };
        out.push(mapped);
    }
    out
}

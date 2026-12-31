//! Đọc, định dạng số theo kiểu Việt Nam và đọc số tiền bằng chữ.
//!
//! Tiền luôn là số nguyên đồng (`i64`); khối lượng và tỷ lệ là `Decimal`.
//! Không dùng số thực `f64` ở bất kỳ bước tính tiền nào.

use rust_decimal::prelude::*;

/// Trần cho mọi ô nhập tiền, đủ lớn cho thực tế và chặn tràn số khi nhân.
pub const MAX_MONEY: i64 = 10_000_000_000;

/// `1234567` → `1.234.567`
pub fn fmt_money(v: i64) -> String {
    let digits = v.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if v < 0 {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Số thập phân với đúng `dp` chữ số lẻ: `3.6` → `3,60`
pub fn fmt_fixed(v: Decimal, dp: u32) -> String {
    let r = round_half_up(v, dp);
    let s = format!("{:.*}", dp as usize, r.abs());
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let int = fmt_money(int.parse().unwrap_or(0));
    let sign = if r.is_sign_negative() && !r.is_zero() { "-" } else { "" };
    if frac.is_empty() { format!("{sign}{int}") } else { format!("{sign}{int},{frac}") }
}

/// Số thập phân bỏ số 0 thừa: `12.50` → `12,5`
pub fn fmt_dec(v: Decimal) -> String {
    let n = v.normalize();
    fmt_fixed(n, n.scale())
}

pub fn round_half_up(v: Decimal, dp: u32) -> Decimal {
    v.round_dp_with_strategy(dp, RoundingStrategy::MidpointAwayFromZero)
}

/// Làm tròn về đồng (0,5 đồng trở lên thì làm tròn lên).
pub fn to_vnd(v: Decimal) -> i64 {
    round_half_up(v, 0).to_i64().unwrap_or(i64::MAX)
}

/// Làm tròn lên bội số của `step` đồng.
pub fn ceil_to(v: Decimal, step: i64) -> i64 {
    let step = Decimal::from(step.max(1));
    (v / step).ceil().checked_mul(step).and_then(|d| d.to_i64()).unwrap_or(i64::MAX)
}

/// Đọc số người dùng gõ. `prefer_group`: "2.700" là hai nghìn bảy (tiền, mm)
/// hay 2,7 (phần trăm, khối lượng).
fn parse_number(raw: &str, prefer_group: bool) -> Result<Decimal, String> {
    let bad = || format!("“{}” không phải là số hợp lệ", raw.trim());
    let s: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    if s.is_empty() {
        return Ok(Decimal::ZERO);
    }
    if !s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') || s.len() > 20 {
        return Err(bad());
    }
    let seps: Vec<(usize, char)> = s.char_indices().filter(|(_, c)| !c.is_ascii_digit()).collect();
    // Vị trí dấu thập phân (nếu có); mọi dấu còn lại phải là dấu nhóm nghìn.
    let decimal_at = match seps.as_slice() {
        [] => None,
        [(at, _)] => {
            let (before, after) = (*at, s.len() - at - 1);
            let looks_grouped = after == 3 && (1..=3).contains(&before) && !s.starts_with('0');
            if looks_grouped && prefer_group { None } else { Some(*at) }
        }
        [.., (at, last)] => {
            let same = seps.iter().filter(|(_, c)| c == last).count();
            if same == seps.len() {
                None
            } else if same == 1 {
                Some(*at)
            } else {
                return Err(bad());
            }
        }
    };
    let (int, frac) = match decimal_at {
        Some(at) => (&s[..at], &s[at + 1..]),
        None => (s.as_str(), ""),
    };
    if decimal_at.is_some() && (frac.is_empty() || int.is_empty()) {
        return Err(bad());
    }
    let groups: Vec<&str> = int.split(['.', ',']).collect();
    if groups.len() > 1 && (groups[0].is_empty() || groups[0].len() > 3 || groups[1..].iter().any(|g| g.len() != 3)) {
        return Err(bad());
    }
    let clean = format!("{}.{}", groups.concat(), if frac.is_empty() { "0" } else { frac });
    Decimal::from_str(&clean).map(|d| d.normalize()).map_err(|_| bad())
}

/// Tiền: `1.200.000`, `1200000`, `1,2tr`, `850k`, `1,5 tỷ`.
pub fn parse_money(raw: &str) -> Result<i64, String> {
    let s = raw.trim().to_lowercase();
    let s = s.trim_end_matches("vnđ").trim_end_matches("vnd").trim_end_matches(['đ', '₫']).trim();
    let units = [("triệu", 1_000_000), ("tr", 1_000_000), ("nghìn", 1_000), ("ngàn", 1_000), ("k", 1_000), ("tỷ", 1_000_000_000), ("tỉ", 1_000_000_000)];
    let v = match units.iter().find_map(|(u, m)| s.strip_suffix(u).map(|rest| (rest, *m))) {
        Some((rest, _)) if rest.trim().is_empty() => return Err(format!("“{}” thiếu con số", raw.trim())),
        Some((rest, m)) => parse_number(rest, false)?
            .checked_mul(Decimal::from(m))
            .ok_or_else(|| "Số tiền quá lớn (tối đa 10 tỷ mỗi ô)".to_string())?,
        None => parse_number(s, true)?,
    };
    if !v.fract().is_zero() {
        return Err(format!("“{}”: số tiền phải là số nguyên đồng (gõ 3,2tr nếu muốn 3.200.000)", raw.trim()));
    }
    v.to_i64().filter(|v| *v <= MAX_MONEY).ok_or_else(|| "Số tiền quá lớn (tối đa 10 tỷ mỗi ô)".to_string())
}

/// Số nguyên trong khoảng cho phép (kích thước mm, số lượng…).
pub fn parse_int(raw: &str, min: i64, max: i64) -> Result<i64, String> {
    let v = parse_number(raw, true)?;
    if !v.fract().is_zero() {
        return Err(format!("“{}” phải là số nguyên", raw.trim()));
    }
    let v = v.to_i64().ok_or("Số quá lớn")?;
    if v < min || v > max {
        return Err(format!("Giá trị phải từ {} đến {}", fmt_money(min), fmt_money(max)));
    }
    Ok(v)
}

/// Số thập phân trong khoảng `0..=max` (phần trăm, khối lượng tối thiểu).
pub fn parse_dec(raw: &str, max: i64) -> Result<Decimal, String> {
    let v = parse_number(raw.trim().trim_end_matches('%'), false)?;
    if v > Decimal::from(max) {
        return Err(format!("Giá trị tối đa là {max}"));
    }
    if v.scale() > 4 {
        return Err("Tối đa 4 chữ số thập phân".into());
    }
    Ok(v)
}

const DIGITS: [&str; 10] = ["không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín"];

/// Đọc nhóm ba chữ số; `full` = phải đọc cả "không trăm" vì phía trước còn nhóm lớn hơn.
fn read_triple(n: u64, full: bool, out: &mut Vec<&'static str>) {
    let (h, t, u) = ((n / 100) as usize, (n / 10 % 10) as usize, (n % 10) as usize);
    let has_hundreds = h > 0 || full;
    if has_hundreds {
        out.extend([DIGITS[h], "trăm"]);
    }
    match t {
        0 if u > 0 && has_hundreds => out.push("linh"),
        0 => {}
        1 => out.push("mười"),
        _ => out.extend([DIGITS[t], "mươi"]),
    }
    match (t, u) {
        (_, 0) => {}
        (2.., 1) => out.push("mốt"),
        (1.., 5) => out.push("lăm"),
        _ => out.push(DIGITS[u]),
    }
}

fn read_number(n: u64, full: bool, out: &mut Vec<&'static str>) {
    // Trên một tỷ: đọc phần tỷ rồi đến phần còn lại ("một nghìn hai trăm tỷ …").
    if n >= 1_000_000_000 {
        read_number(n / 1_000_000_000, full, out);
        out.push("tỷ");
        if !n.is_multiple_of(1_000_000_000) {
            read_number(n % 1_000_000_000, true, out);
        }
        return;
    }
    let mut full = full;
    for (value, name) in [(n / 1_000_000, "triệu"), (n / 1_000 % 1_000, "nghìn"), (n % 1_000, "")] {
        if value > 0 {
            read_triple(value, full, out);
            if !name.is_empty() {
                out.push(name);
            }
            full = true;
        }
    }
}

/// `1_250_000` → "Một triệu hai trăm năm mươi nghìn đồng"
pub fn money_in_words(v: i64) -> String {
    let mut words = Vec::new();
    if v < 0 {
        words.push("âm");
    }
    if v == 0 {
        words.push("không");
    } else {
        read_number(v.unsigned_abs(), false, &mut words);
    }
    let text = words.join(" ");
    let mut chars = text.chars();
    let first = chars.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    format!("{first}{} đồng", chars.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn formats() {
        assert_eq!(fmt_money(0), "0");
        assert_eq!(fmt_money(999), "999");
        assert_eq!(fmt_money(1_000), "1.000");
        assert_eq!(fmt_money(-1_234_567), "-1.234.567");
        assert_eq!(fmt_fixed(dec!(3.6), 2), "3,60");
        assert_eq!(fmt_fixed(dec!(1234.565), 2), "1.234,57");
        assert_eq!(fmt_dec(dec!(12.50)), "12,5");
        assert_eq!(fmt_dec(dec!(8)), "8");
    }

    #[test]
    fn parses_money_the_way_people_type_it() {
        for (s, v) in [
            ("1.200.000", 1_200_000), ("1,200,000", 1_200_000), ("1200000", 1_200_000), ("1 200 000 đ", 1_200_000), ("500000 VNĐ", 500_000),
            ("1,2tr", 1_200_000), ("3.25 triệu", 3_250_000), ("850k", 850_000), ("1,5 tỷ", 1_500_000_000), ("", 0), ("2.700", 2_700),
        ] {
            assert_eq!(parse_money(s), Ok(v), "{s}");
        }
        for s in [
            "3,2", "3.2", "1.20.000", "abc", "-5", "1.2000", "tr", "1..000", "99999999999",
            "99999999999999999999 tỷ", "80000000000000000000 tỉ", "99999999999999999999 triệu",
        ] {
            assert!(parse_money(s).is_err(), "{s} phải bị từ chối");
        }
    }

    #[test]
    fn parses_decimals_and_ints() {
        assert_eq!(parse_dec("12,5%", 100), Ok(dec!(12.5)));
        assert_eq!(parse_dec("12.5", 100), Ok(dec!(12.5)));
        assert_eq!(parse_dec("0,125", 100), Ok(dec!(0.125)));
        assert!(parse_dec("101", 100).is_err());
        assert_eq!(parse_int("2.700", 0, 30_000), Ok(2700));
        assert!(parse_int("600,5", 0, 30_000).is_err());
        assert!(parse_int("40000", 0, 30_000).is_err());
    }

    #[test]
    fn rounding() {
        assert_eq!(to_vnd(dec!(0.5)), 1);
        assert_eq!(to_vnd(dec!(2.5)), 3); // không phải kiểu "ngân hàng" (2)
        assert_eq!(ceil_to(dec!(1000), 1000), 1000);
        assert_eq!(ceil_to(dec!(1000.01), 1000), 2000);
    }

    #[test]
    fn words() {
        for (n, s) in [
            (0, "Không đồng"),
            (5, "Năm đồng"),
            (15, "Mười lăm đồng"),
            (21, "Hai mươi mốt đồng"),
            (11, "Mười một đồng"),
            (105, "Một trăm linh năm đồng"),
            (1_000, "Một nghìn đồng"),
            (1_005, "Một nghìn không trăm linh năm đồng"),
            (1_250_000, "Một triệu hai trăm năm mươi nghìn đồng"),
            (45_055_000, "Bốn mươi lăm triệu không trăm năm mươi lăm nghìn đồng"),
            (1_000_000_000, "Một tỷ đồng"),
            (1_000_000_001, "Một tỷ không trăm linh một đồng"),
            (2_005_000_000, "Hai tỷ không trăm linh năm triệu đồng"),
            (1_200_000_000_000, "Một nghìn hai trăm tỷ đồng"),
        ] {
            assert_eq!(money_in_words(n), s);
        }
    }
}

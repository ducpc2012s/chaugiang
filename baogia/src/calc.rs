//! Bóc tách chi tiết, tính giá vốn, đơn giá bán và tổng hợp báo giá.
//!
//! Nguyên tắc: mỗi con số in ra đều là số đã làm tròn và là số được dùng cho
//! bước tính kế tiếp, nên khách bấm máy tính từ các số trên giấy sẽ ra đúng
//! thành tiền và tổng cộng.

use crate::model::*;
use crate::money::*;
use rust_decimal::Decimal;
use std::collections::BTreeMap;

/// Khe hở quanh cánh / mặt ngăn kéo.
const GAP: i64 = 3;
/// Bề rộng khoang tối đa khi tự chia.
const MAX_MODULE: i64 = 900;
/// Chiều cao thùng tối đa trước khi tách thùng kịch trần (tấm dài 2440).
const MAX_BOX_H: i64 = 2400;
const DRAWER_BOX_H: i64 = 150;
const INNER_FRONT_H: i64 = 180;
/// Hai bên ray bi chiếm khoảng 13 mm mỗi bên.
const SLIDE_CLEARANCE: i64 = 26;

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub board: String,
    pub l: i64,
    pub w: i64,
    pub qty: i64,
    pub edge: String,
    pub edge_l: i64,
    pub edge_w: i64,
}

impl Part {
    pub fn area_mm2(&self) -> i64 {
        self.l * self.w * self.qty
    }
    pub fn edge_mm(&self) -> i64 {
        (self.l * self.edge_l + self.w * self.edge_w) * self.qty
    }
}

/// Kết quả bóc tách cho MỘT chiếc.
#[derive(Clone, Debug, Default)]
pub struct Exploded {
    pub parts: Vec<Part>,
    pub hardware: Vec<(String, i64)>,
    pub warnings: Vec<String>,
}

impl Exploded {
    #[allow(clippy::too_many_arguments)]
    fn part(&mut self, name: &str, board: &str, l: i64, w: i64, qty: i64, edge: &str, edge_l: i64, edge_w: i64) {
        if qty <= 0 {
            return;
        }
        if l <= 0 || w <= 0 {
            self.warn(format!("{name}: kích thước tính ra {l}×{w} mm, hãy xem lại kích thước và số khoang"));
            return;
        }
        let p = Part { name: name.into(), board: board.into(), l, w, qty, edge: edge.into(), edge_l, edge_w };
        match self.parts.iter_mut().find(|q| Part { qty: p.qty, ..(*q).clone() } == p) {
            Some(q) => q.qty += qty,
            None => self.parts.push(p),
        }
    }
    fn hw(&mut self, id: &str, qty: i64) {
        if id.is_empty() || qty <= 0 {
            return;
        }
        match self.hardware.iter_mut().find(|(h, _)| h == id) {
            Some((_, q)) => *q += qty,
            None => self.hardware.push((id.into(), qty)),
        }
    }
    fn warn(&mut self, s: impl Into<String>) {
        let s = s.into();
        if !self.warnings.contains(&s) {
            self.warnings.push(s);
        }
    }
}

/// Số bản lề mỗi cánh theo chiều cao cánh.
pub fn hinges_for(h: i64) -> i64 {
    match h {
        ..=900 => 2,
        901..=1600 => 3,
        1601..=2000 => 4,
        2001..=2400 => 5,
        _ => 6,
    }
}

/// Chia `total` thành `n` phần nguyên, tổng luôn khớp.
fn split_even(total: i64, n: i64) -> Vec<i64> {
    (0..n).map(|i| total / n + i64::from(i < total % n)).collect()
}

fn div_ceil(a: i64, b: i64) -> i64 {
    (a + b - 1) / b
}

pub fn explode(s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) -> Exploded {
    let mut x = Exploded::default();
    match s.shape {
        Shape::Box => explode_box(&mut x, s, w, d, h, book),
        Shape::Flat => explode_flat(&mut x, s, w, h, book),
        Shape::Free => {}
    }
    for p in &s.parts {
        x.part(&p.name, &p.board, p.l, p.w, p.qty, &s.edge, p.edge_l, p.edge_w);
    }
    for e in &s.extras {
        x.hw(&e.hw, e.qty);
    }
    if x.parts.is_empty() && x.hardware.is_empty() && x.warnings.is_empty() {
        x.warn("Cấu tạo chưa có chi tiết nào");
    }
    // Vật tư bị thiếu và chi tiết lớn hơn khổ tấm.
    let mut notes = Vec::new();
    for p in &x.parts {
        match book.board(&p.board) {
            None => notes.push(format!("{}: chưa chọn ván", p.name)),
            Some(b) if !b.by_area => {
                let (sl, sw) = (b.sheet_l - 2 * book.rates.trim, b.sheet_w - 2 * book.rates.trim);
                let fits = (p.l <= sl && p.w <= sw) || (!b.grain && p.w <= sl && p.l <= sw);
                if !fits {
                    notes.push(format!("{} {}×{} lớn hơn khổ tấm {}×{}", p.name, p.l, p.w, b.sheet_l, b.sheet_w));
                }
                if p.edge_mm() > 0 && book.edge(&p.edge).is_none() {
                    notes.push("Chưa chọn nẹp dán cạnh".into());
                }
            }
            _ => {}
        }
    }
    for (id, _) in &x.hardware {
        if book.hw(id).is_none() {
            notes.push("Có phụ kiện không còn trong bảng giá".into());
        }
    }
    notes.into_iter().for_each(|n| x.warn(n));
    x
}

fn explode_flat(x: &mut Exploded, s: &Spec, w: i64, h: i64, book: &PriceBook) {
    if w <= 0 || h <= 0 {
        x.warn("Tấm phẳng cần nhập Dài và Cao");
        return;
    }
    let (max_l, max_w) = match book.board(&s.front) {
        Some(b) if !b.by_area => (b.sheet_l - 2 * book.rates.trim, b.sheet_w - 2 * book.rates.trim),
        _ => (i64::MAX / 4, i64::MAX / 4),
    };
    let cols = if s.modules > 0 { s.modules } else { div_ceil(w, max_w) };
    let rows = div_ceil(h, max_l);
    for ph in split_even(h, rows) {
        for pw in split_even(w, cols) {
            x.part("Tấm ốp", &s.front, ph, pw, 1, &s.front_edge, 2, 2);
        }
    }
}

fn explode_box(x: &mut Exploded, s: &Spec, w: i64, d: i64, h: i64, book: &PriceBook) {
    if w <= 0 || d <= 0 || h <= 0 {
        x.warn("Thùng tủ cần nhập đủ Dài, Sâu, Cao");
        return;
    }
    let thick = |id: &str| book.board(id).map_or(0, |b| b.thickness);
    let n = if s.modules > 0 { s.modules } else { div_ceil(w, MAX_MODULE) };
    let drawers_m = s.drawer_modules.min(n);
    // Không chọn ván cánh nghĩa là tủ/kệ hở toàn bộ.
    let open_m = if s.front.is_empty() { n - drawers_m } else { s.open_modules.min(n - drawers_m) };
    if s.drawer_modules + s.open_modules > n {
        x.warn(format!("Tủ chỉ có {n} khoang, ít hơn số khoang ngăn kéo + khoang hở đã khai"));
    }
    let has_front = n > open_m;
    let t = thick(&s.carcass);
    let tf = if has_front { thick(&s.front) } else { 0 };
    let tb = thick(&s.back);
    let depth = d - tf - tb; // chiều sâu lọt của hồi: trừ cánh phía trước và hậu ốp phía sau
    if depth < 80 {
        x.warn(format!("Chiều sâu {d} mm quá nhỏ cho thùng tủ"));
        return;
    }

    let hc = h - s.plinth;
    let upper = if s.upper_h > 0 && s.upper_h < hc {
        s.upper_h
    } else if hc > MAX_BOX_H {
        (hc - MAX_BOX_H).max(400)
    } else {
        0
    };
    let tiers: Vec<i64> = if upper > 0 { vec![hc - upper, upper] } else { vec![hc] };
    let widths = split_even(w, n);
    let e = s.edge.as_str();
    let (el, ew) = if s.band_all { (2, 2) } else { (1, 0) };

    for (ti, &th) in tiers.iter().enumerate() {
        let (lower, last) = (ti == 0, ti + 1 == tiers.len());
        for (i, &mw) in widths.iter().enumerate() {
            let i = i as i64;
            let wi = mw - 2 * t;
            let is_drawer = lower && i < drawers_m;
            let is_open = i >= drawers_m && i < drawers_m + open_m;

            x.part("Hồi tủ", &s.carcass, th, depth, 2, e, el, ew);
            if last && s.top_rails {
                x.part("Đáy tủ", &s.carcass, wi, depth, 1, e, el, ew);
                x.part("Giằng nóc", &s.carcass, wi, 100, 2, e, el, ew);
            } else {
                x.part("Đáy / nóc tủ", &s.carcass, wi, depth, 2, e, el, ew);
            }
            if !s.back.is_empty() {
                x.part("Hậu tủ", &s.back, th, mw, 1, "", 0, 0);
            }
            if lower && !is_drawer {
                x.part("Đợt", &s.carcass, wi, depth - 20, s.shelves, e, el, ew);
                if s.shelves > 0 && wi > 900 {
                    x.warn(format!("Đợt dài {wi} mm dễ võng, nên chia thêm khoang"));
                }
            }
            if is_drawer {
                let nd = s.drawers_per_module.max(1);
                let fh = th / nd - GAP;
                x.part("Mặt ngăn kéo", &s.front, fh, mw - GAP, nd, &s.front_edge, 2, 2);
                x.hw(&s.handle, nd);
                drawer_box(x, s, wi, depth, (fh - 40).clamp(60, DRAWER_BOX_H), nd, t);
            } else if !is_open {
                let nd = if s.doors_per_module > 0 { s.doors_per_module } else { 1 + i64::from(mw > 600) };
                let (dw, dh) = ((mw - GAP * nd) / nd, th - GAP);
                x.part("Cánh tủ", &s.front, dh, dw, nd, &s.front_edge, 2, 2);
                x.hw(&s.hinge, nd * hinges_for(dh));
                x.hw(&s.handle, nd);
                if dw > 600 {
                    x.warn(format!("Cánh rộng {dw} mm dễ xệ/cong, nên ≤ 600 mm"));
                }
            }
        }
        // Hồi che dày thêm mặt ngoài, phủ cả phần chân ở thùng dưới.
        let ph = th + if lower { s.plinth } else { 0 };
        x.part("Tấm che hồi", &s.front, ph, d, s.end_panels, &s.front_edge, 2, 2);
    }

    // Ngăn kéo âm: chia lần lượt vào các khoang có cánh / hở.
    let hosts = &widths[drawers_m as usize..];
    if s.inner_drawers > 0 && hosts.is_empty() {
        x.warn("Không còn khoang nào để đặt ngăn kéo âm");
    } else {
        for i in 0..s.inner_drawers as usize {
            let wi = hosts[i % hosts.len()] - 2 * t;
            x.part("Mặt ngăn kéo âm", &s.carcass, wi - 2 * GAP, INNER_FRONT_H, 1, e, 2, 2);
            drawer_box(x, s, wi, depth - t, DRAWER_BOX_H, 1, t);
        }
    }
    if s.plinth > 0 {
        for &mw in &widths {
            x.part("Len chân", &s.carcass, mw, s.plinth, 1, e, 1, 0);
        }
    }
    x.hw(&s.leg, 4 * n);
}

fn drawer_box(x: &mut Exploded, s: &Spec, inside: i64, depth: i64, bh: i64, qty: i64, t: i64) {
    let l = ((depth - 10) / 50 * 50).clamp(250, 600);
    if depth < 260 {
        x.warn(format!("Lòng tủ sâu {depth} mm không đủ cho ray ngăn kéo 250 mm"));
    }
    let bw = inside - SLIDE_CLEARANCE;
    let bottom = if s.back.is_empty() { &s.carcass } else { &s.back };
    x.part("Thành ngăn kéo", &s.carcass, l, bh, 2 * qty, &s.edge, 1, 0);
    x.part("Đầu ngăn kéo", &s.carcass, bw - 2 * t, bh, 2 * qty, &s.edge, 1, 0);
    x.part("Đáy ngăn kéo", bottom, l, bw, qty, "", 0, 0);
    x.hw(&s.slide, qty);
}

#[derive(Clone, Debug)]
pub struct CostLine {
    pub group: &'static str,
    pub label: String,
    pub detail: String,
    pub amount: i64,
}

/// Giá vốn của MỘT chiếc.
#[derive(Clone, Debug, Default)]
pub struct Cost {
    pub lines: Vec<CostLine>,
    pub direct: i64,
    pub overhead: i64,
    pub total: i64,
}

const M2: i64 = 1_000_000;

fn pct(p: Decimal) -> Decimal {
    p / Decimal::ONE_HUNDRED
}

pub fn m2(area_mm2: i64) -> Decimal {
    Decimal::from(area_mm2) / Decimal::from(M2)
}

pub fn cost_of(x: &Exploded, book: &PriceBook) -> Cost {
    let r = &book.rates;
    let mut c = Cost::default();
    let mut add = |group, label: String, detail: String, v: Decimal| {
        let amount = to_vnd(v);
        if amount != 0 {
            c.lines.push(CostLine { group, label, detail, amount });
        }
    };

    let mut area: BTreeMap<&str, i64> = BTreeMap::new();
    let mut edges: BTreeMap<&str, i64> = BTreeMap::new();
    for p in &x.parts {
        *area.entry(&p.board).or_default() += p.area_mm2();
        if p.edge_mm() > 0 && book.board(&p.board).is_some_and(|b| !b.by_area) {
            *edges.entry(&p.edge).or_default() += p.edge_mm();
        }
    }
    let (mut cut_area, mut all_area) = (0, 0);
    for b in &book.boards {
        let Some(&a) = area.get(b.id.as_str()) else { continue };
        all_area += a;
        if b.by_area {
            add("Vật liệu", b.name.clone(), format!("{} m²", fmt_fixed(m2(a), 2)), m2(a) * Decimal::from(b.price));
        } else {
            cut_area += a;
            let sheet = Decimal::from((b.sheet_l * b.sheet_w).max(1));
            let sheets = Decimal::from(a) * (Decimal::ONE + pct(r.waste_pct)) / sheet;
            let detail = format!("{} m² + {}% hao hụt = {} tấm", fmt_fixed(m2(a), 2), fmt_dec(r.waste_pct), fmt_fixed(sheets, 2));
            add("Vật liệu", b.name.clone(), detail, sheets * Decimal::from(b.price));
        }
    }
    let mut edge_mm = 0;
    for e in &book.edges {
        let Some(&mm) = edges.get(e.id.as_str()) else { continue };
        edge_mm += mm;
        let m = Decimal::from(mm) / Decimal::ONE_THOUSAND * (Decimal::ONE + pct(r.edge_waste_pct));
        add("Vật liệu", e.name.clone(), format!("{} m (gồm {}% hao hụt)", fmt_fixed(m, 1), fmt_dec(r.edge_waste_pct)), m * Decimal::from(e.price));
    }
    for (id, q) in &x.hardware {
        if let Some(h) = book.hw(id) {
            add("Phụ kiện", h.name.clone(), format!("{q} {} × {}", h.unit, fmt_money(h.price)), Decimal::from(q * h.price));
        }
    }
    let (cut, all) = (m2(cut_area), m2(all_area));
    let per = |m: Decimal, u: &str, rate: i64| format!("{} {u} × {}", fmt_fixed(m, 2), fmt_money(rate));
    add("Phụ kiện", "Vật tư phụ (ốc, vít, keo)".into(), per(cut, "m²", r.aux_per_m2), cut * Decimal::from(r.aux_per_m2));
    let em = Decimal::from(edge_mm) / Decimal::ONE_THOUSAND;
    add("Nhân công", "Cắt, khoan, lắp ráp tại xưởng".into(), per(cut, "m²", r.labor_per_m2), cut * Decimal::from(r.labor_per_m2));
    add("Nhân công", "Chạy máy dán cạnh".into(), per(em, "m", r.edging_per_m), em * Decimal::from(r.edging_per_m));
    add("Nhân công", "Lắp đặt tại công trình".into(), per(all, "m²", r.install_per_m2), all * Decimal::from(r.install_per_m2));

    c.direct = c.lines.iter().map(|l| l.amount).sum();
    c.overhead = to_vnd(Decimal::from(c.direct) * pct(r.overhead_pct));
    c.total = c.direct + c.overhead;
    c
}

/// Giá bán từ giá thành theo cách tính lợi nhuận đã chọn (chưa làm tròn).
pub fn sell_price(cost: Decimal, profit: Decimal, mode: ProfitMode) -> Decimal {
    match mode {
        ProfitMode::Margin => cost / (Decimal::ONE - pct(profit.min(Decimal::from(90)))),
        ProfitMode::Markup => cost * (Decimal::ONE + pct(profit)),
    }
}

/// Khối lượng tính tiền của cả dòng (đã nhân số lượng, đã làm tròn).
pub fn quantity(i: &Item, dp: u32) -> Decimal {
    let each = match i.unit {
        Unit::Md => Decimal::from(i.w) / Decimal::ONE_THOUSAND,
        Unit::M2 => m2(i.w * i.h),
        Unit::M2Plan => m2(i.w * i.d),
        _ => Decimal::ONE,
    };
    let each = if i.unit.is_measured() && !each.is_zero() { each.max(i.min_qty) } else { each };
    round_half_up(each * Decimal::from(i.count), dp)
}

#[derive(Clone, Debug)]
pub struct ItemCalc {
    pub qty: Decimal,
    pub unit_price: i64,
    pub amount: i64,
    /// Giá vốn cả dòng; `None` khi chưa đủ dữ liệu để tính.
    pub cost_total: Option<i64>,
    /// Đơn giá nên bán để đạt % lợi nhuận mục tiêu.
    pub suggested: Option<i64>,
    pub exploded: Option<Exploded>,
    pub cost: Option<Cost>,
    pub warnings: Vec<String>,
}

impl ItemCalc {
    pub fn profit(&self) -> Option<i64> {
        self.cost_total.map(|c| self.amount - c)
    }
    pub fn margin(&self) -> Option<Decimal> {
        margin_pct(self.amount, self.cost_total?)
    }
}

/// Tỷ suất lãi trên giá bán, %, 1 chữ số lẻ.
pub fn margin_pct(revenue: i64, cost: i64) -> Option<Decimal> {
    (revenue > 0).then(|| round_half_up(Decimal::from(revenue - cost) * Decimal::ONE_HUNDRED / Decimal::from(revenue), 1))
}

pub fn calc_item(i: &Item, book: &PriceBook) -> ItemCalc {
    let r = &book.rates;
    let qty = quantity(i, r.qty_dp);
    let mut warnings = Vec::new();
    if i.unit.is_measured() && qty.is_zero() {
        warnings.push(match i.unit {
            Unit::Md => "Chưa nhập chiều dài".to_string(),
            Unit::M2 => "Cần nhập Dài và Cao để tính m²".to_string(),
            _ => "Cần nhập Dài và Sâu để tính m²".to_string(),
        });
    }

    let (mut exploded, mut cost) = (None, None);
    let cost_total = match i.cost_mode {
        CostMode::None => None,
        CostMode::Manual => (i.manual_cost > 0 && !qty.is_zero()).then(|| to_vnd(qty * Decimal::from(i.manual_cost))),
        CostMode::Spec => {
            let x = explode(&i.spec, i.w, i.d, i.h, book);
            let c = cost_of(&x, book);
            // Thiếu ván hoặc thiếu kích thước thì giá vốn chưa đáng tin: không đưa ra số.
            let complete = !x.parts.is_empty() || !x.hardware.is_empty();
            let missing = x.parts.iter().any(|p| book.board(&p.board).is_none());
            warnings.extend(x.warnings.iter().cloned());
            let total = (complete && !missing && c.total > 0).then_some(c.total * i.count);
            (exploded, cost) = (Some(x), Some(c));
            total
        }
    };
    let profit = i.profit_pct.unwrap_or(r.profit_pct);
    let suggested = cost_total.filter(|_| !qty.is_zero()).map(|c| {
        ceil_to(sell_price(Decimal::from(c) / qty, profit, r.profit_mode), r.price_round)
    });
    let unit_price = match i.price_mode {
        PriceMode::List => i.unit_price,
        PriceMode::Cost => suggested.unwrap_or(0),
    };
    if unit_price == 0 {
        warnings.push(match i.price_mode {
            PriceMode::List => "Chưa có đơn giá".into(),
            PriceMode::Cost => "Chưa có giá vốn nên chưa tính được đơn giá".into(),
        });
    }
    let amount = to_vnd(qty * Decimal::from(unit_price));
    if let Some(m) = cost_total.and_then(|c| margin_pct(amount, c))
        && m < r.min_margin_pct
    {
        warnings.push(if m < Decimal::ZERO { format!("Đang lỗ {}%", fmt_dec(-m)) } else { format!("Lãi {}% thấp hơn mức tối thiểu {}%", fmt_dec(m), fmt_dec(r.min_margin_pct)) });
    }
    ItemCalc { qty, unit_price, amount, cost_total, suggested, exploded, cost, warnings }
}

#[derive(Clone, Debug)]
pub struct QuoteCalc {
    pub items: BTreeMap<u32, ItemCalc>,
    pub sections: BTreeMap<u32, i64>,
    pub subtotal: i64,
    pub discount: i64,
    pub before_vat: i64,
    pub vat: i64,
    pub total: i64,
    pub payments: Vec<i64>,
    /// Tổng giá vốn các dòng đã có giá vốn.
    pub cost: i64,
    /// Số dòng có tiền nhưng chưa có giá vốn (khi > 0 thì chưa kết luận được lãi).
    pub without_cost: usize,
}

impl QuoteCalc {
    /// Lãi sau giảm giá; chỉ có khi mọi dòng đều có giá vốn.
    pub fn profit(&self) -> Option<i64> {
        (self.without_cost == 0 && self.before_vat > 0).then(|| self.before_vat - self.cost)
    }
    pub fn margin(&self) -> Option<Decimal> {
        self.profit()?;
        margin_pct(self.before_vat, self.cost)
    }
}

pub fn calc_quote(q: &Quote) -> QuoteCalc {
    let mut items = BTreeMap::new();
    let mut sections = BTreeMap::new();
    let (mut subtotal, mut cost, mut without_cost) = (0, 0, 0);
    for s in &q.sections {
        let mut sum = 0;
        for i in &s.items {
            let c = calc_item(i, &q.book);
            sum += c.amount;
            cost += c.cost_total.unwrap_or(0);
            without_cost += usize::from(c.cost_total.is_none() && c.amount > 0);
            items.insert(i.id, c);
        }
        sections.insert(s.id, sum);
        subtotal += sum;
    }
    let discount = match q.discount {
        Discount::Percent(p) => to_vnd(Decimal::from(subtotal) * pct(p)),
        Discount::Amount(a) => a,
    }
    .min(subtotal);
    let before_vat = subtotal - discount;
    let vat = q.vat.map_or(0, |r| to_vnd(Decimal::from(before_vat) * pct(r)));
    let total = before_vat + vat;
    QuoteCalc { items, sections, subtotal, discount, before_vat, vat, total, payments: split_payments(total, &q.payments), cost, without_cost }
}

/// Chia tiền theo đợt; đợt cuối nhận phần dư làm tròn để tổng luôn khớp.
/// Nếu tổng tỷ lệ khác 100% thì tính đúng theo tỷ lệ, không tự ép cho khớp.
pub fn split_payments(total: i64, plan: &[Payment]) -> Vec<i64> {
    let mut out: Vec<i64> = plan.iter().map(|p| to_vnd(Decimal::from(total) * pct(p.pct))).collect();
    if plan.iter().map(|p| p.pct).sum::<Decimal>() == Decimal::ONE_HUNDRED {
        let sum: i64 = out.iter().sum();
        if let Some(last) = out.last_mut() {
            *last += total - sum;
        }
    }
    out
}

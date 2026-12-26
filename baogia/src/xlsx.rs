//! Xuất Excel. Thành tiền và tổng cộng là công thức sống để khách/kế toán kiểm tra được.

use crate::{calc::*, joinery::Side, model::*, money::*, production::*, style::DoorStyle, web::roman};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use rust_xlsxwriter::*;

type Res<T = ()> = Result<T, XlsxError>;

fn f(d: Decimal) -> f64 {
    d.to_f64().unwrap_or(0.0)
}

const INK: Color = Color::RGB(0x2A2521);
const SOFT: Color = Color::RGB(0xECE6DC);

fn base() -> Format {
    Format::new().set_font_name("Times New Roman").set_font_size(11).set_align(FormatAlign::VerticalCenter)
}

pub fn quote(q: &Quote, c: &QuoteCalc, s: &Settings) -> Res<Vec<u8>> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Báo giá")?.set_paper_size(9).set_print_fit_to_pages(1, 0).set_landscape();
    ws.set_margins(0.4, 0.4, 0.5, 0.5, 0.3, 0.3);
    for (col, w) in [5.0, 48.0, 9.0, 9.0, 9.0, 6.0, 7.0, 11.0, 14.0, 17.0].into_iter().enumerate() {
        ws.set_column_width(col as u16, w)?;
    }
    let cell = base().set_border(FormatBorder::Thin).set_border_color(Color::RGB(0xB8B0A4));
    let center = cell.clone().set_align(FormatAlign::Center);
    let wrap = cell.clone().set_text_wrap();
    let money = cell.clone().set_num_format("#,##0");
    let qtyf = cell.clone().set_num_format(if q.book.rates.qty_dp == 3 { "#,##0.000" } else { "#,##0.00" });
    let head = center.clone().set_bold().set_background_color(INK).set_font_color(Color::White).set_text_wrap();
    let sec = cell.clone().set_bold().set_background_color(SOFT);
    let sec_m = sec.clone().set_num_format("#,##0");
    let bold = base().set_bold();
    let tot = cell.clone().set_bold().set_align(FormatAlign::Right);
    let tot_m = tot.clone().set_num_format("#,##0");

    ws.merge_range(0, 0, 0, 9, &s.company.name, &base().set_bold().set_font_size(14))?;
    let co = &s.company;
    let contact: Vec<&str> = [&co.address, &co.phone, &co.email].into_iter().filter(|v| !v.is_empty()).map(String::as_str).collect();
    ws.merge_range(1, 0, 1, 9, &contact.join(" · "), &base())?;
    ws.merge_range(3, 0, 3, 9, "BÁO GIÁ NỘI THẤT", &base().set_bold().set_font_size(18).set_align(FormatAlign::Center))?;
    let d = |d: chrono::NaiveDate| d.format("%d/%m/%Y").to_string();
    ws.merge_range(4, 0, 4, 9, &format!("Số: {} – Ngày {} – Hiệu lực đến {}", q.code(), d(q.date), d(q.valid_until())), &base().set_align(FormatAlign::Center))?;
    let mut r = 5;
    for (l, v) in [("Khách hàng", &q.customer.name), ("Điện thoại", &q.customer.phone), ("Địa chỉ", &q.customer.address), ("Công trình", &q.project), ("Mã số thuế", &q.customer.tax_code)] {
        if !v.is_empty() {
            ws.merge_range(r, 0, r, 9, &format!("{l}: {v}"), &base())?;
            r += 1;
        }
    }
    r += 1;
    for (n, h) in ["STT", "Hạng mục, quy cách", "Dài (mm)", "Sâu (mm)", "Cao (mm)", "SL", "ĐVT", "Khối lượng", "Đơn giá (đ)", "Thành tiền (đ)"].iter().enumerate() {
        ws.write_with_format(r, n as u16, *h, &head)?;
    }
    ws.set_row_height(r, 30)?;
    ws.set_repeat_rows(r, r)?;
    r += 1;

    let mut sec_cells = Vec::new();
    for (n, s) in q.sections.iter().filter(|s| !s.items.is_empty()).enumerate() {
        let sr = r;
        ws.write_with_format(sr, 0, roman(n + 1), &sec)?;
        ws.merge_range(sr, 1, sr, 8, &s.name, &sec)?;
        r += 1;
        for (m, i) in s.items.iter().enumerate() {
            let k = &c.items[&i.id];
            ws.write_with_format(r, 0, (m + 1) as u32, &center)?;
            let name = if i.name.is_empty() { "—" } else { &i.name };
            if i.desc.is_empty() {
                ws.write_with_format(r, 1, name, &wrap)?;
            } else {
                let plain = Format::new().set_font_name("Times New Roman").set_font_size(10);
                let strong = Format::new().set_font_name("Times New Roman").set_font_size(11).set_bold();
                let desc = format!("\n{}", i.desc);
                ws.write_rich_string_with_format(r, 1, &[(&strong, name), (&plain, desc.as_str())], &wrap)?;
                // Excel không tự giãn dòng cho ô nhiều định dạng: ước lượng theo số ký tự.
                let lines = 1 + i.desc.lines().map(|l| l.chars().count().div_ceil(50).max(1)).sum::<usize>();
                ws.set_row_height(r, 15.0 * lines as f64)?;
            }
            for (col, v) in [(2, i.w), (3, i.d), (4, i.h)] {
                if v > 0 { ws.write_with_format(r, col, v as f64, &center)?; } else { ws.write_blank(r, col, &center)?; }
            }
            ws.write_with_format(r, 5, i.count as f64, &center)?;
            ws.write_with_format(r, 6, i.unit.short(), &center)?;
            ws.write_with_format(r, 7, f(k.qty), if i.unit.is_measured() { &qtyf } else { &money })?;
            ws.write_with_format(r, 8, k.unit_price as f64, &money)?;
            ws.write_with_format(r, 9, Formula::new(format!("=ROUND(H{0}*I{0},0)", r + 1)).set_result(k.amount.to_string()), &money)?;
            r += 1;
        }
        ws.write_with_format(sr, 9, Formula::new(format!("=SUM(J{}:J{})", sr + 2, r)).set_result(c.sections[&s.id].to_string()), &sec_m)?;
        sec_cells.push(format!("J{}", sr + 1));
    }

    let mut line = |r: &mut u32, label: &str, formula: String, v: i64| -> Res<String> {
        ws.merge_range(*r, 0, *r, 8, label, &tot)?;
        ws.write_with_format(*r, 9, Formula::new(formula).set_result(v.to_string()), &tot_m)?;
        *r += 1;
        Ok(format!("J{r}"))
    };
    let sum = if sec_cells.is_empty() { "=0".into() } else { format!("={}", sec_cells.join("+")) };
    let mut before = line(&mut r, "Cộng", sum, c.subtotal)?;
    if c.discount > 0 {
        let (label, formula) = match q.discount {
            Discount::Percent(p) => (format!("Giảm giá {}%", fmt_dec(p)), format!("=ROUND({before}*{}%,0)", p.normalize())),
            Discount::Amount(_) => ("Giảm giá".into(), format!("={}", c.discount)),
        };
        let disc = line(&mut r, &label, formula, c.discount)?;
        before = line(&mut r, "Sau giảm giá", format!("={before}-{disc}"), c.before_vat)?;
    }
    let total = match q.vat {
        Some(v) => {
            let vat = line(&mut r, &format!("Thuế GTGT {}%", fmt_dec(v)), format!("=ROUND({before}*{}%,0)", v.normalize()), c.vat)?;
            line(&mut r, "TỔNG CỘNG", format!("={before}+{vat}"), c.total)?
        }
        None => line(&mut r, "TỔNG CỘNG (chưa gồm thuế GTGT)", format!("={before}"), c.total)?,
    };
    ws.merge_range(r, 0, r, 9, &format!("Bằng chữ: {}.", money_in_words(c.total)), &base().set_italic())?;
    r += 2;

    if !q.payments.is_empty() {
        ws.write_with_format(r, 0, "Tiến độ thanh toán", &bold)?;
        r += 1;
        let first = r + 1;
        let full = q.payments.iter().map(|p| p.pct).sum::<Decimal>() == Decimal::ONE_HUNDRED;
        for (n, p) in q.payments.iter().enumerate() {
            ws.write_with_format(r, 0, (n + 1) as u32, &center)?;
            ws.merge_range(r, 1, r, 7, &p.label, &cell)?;
            ws.write_with_format(r, 8, format!("{}%", fmt_dec(p.pct)), &center)?;
            let last = full && n > 0 && n + 1 == q.payments.len();
            let formula = if last { format!("={total}-SUM(J{first}:J{r})") } else { format!("=ROUND({total}*{}%,0)", p.pct.normalize()) };
            ws.write_with_format(r, 9, Formula::new(formula).set_result(c.payments[n].to_string()), &money)?;
            r += 1;
        }
        if !co.bank.is_empty() {
            ws.write_with_format(r, 0, format!("Chuyển khoản: {}", co.bank), &base())?;
            r += 1;
        }
        r += 1;
    }
    if !q.terms.is_empty() {
        ws.write_with_format(r, 0, "Điều khoản", &bold)?;
        r += 1;
        for l in q.terms.lines().filter(|l| !l.trim().is_empty()) {
            ws.merge_range(r, 0, r, 9, &format!("– {l}"), &base().set_text_wrap())?;
            r += 1;
        }
        r += 1;
    }
    let sign = bold.clone().set_align(FormatAlign::Center);
    ws.merge_range(r, 0, r, 2, "KHÁCH HÀNG", &sign)?;
    ws.merge_range(r, 6, r, 9, &format!("ĐẠI DIỆN {}", co.name.to_uppercase()), &sign)?;
    wb.save_to_buffer()
}

pub fn production(q: &Quote, p: &Production) -> Res<Vec<u8>> {
    let mut wb = Workbook::new();
    let cell = base().set_border(FormatBorder::Thin).set_border_color(Color::RGB(0xB8B0A4));
    let num = cell.clone().set_num_format("#,##0");
    let dec = cell.clone().set_num_format("#,##0.00");
    let head = cell.clone().set_bold().set_background_color(INK).set_font_color(Color::White);
    let r = &q.book.rates;

    let ws = wb.add_worksheet();
    ws.set_name("Vật tư")?.set_column_width(0, 52)?.set_column_width(1, 14)?.set_column_width(2, 14)?.set_column_width(3, 16)?.set_column_width(4, 18)?;
    ws.write_with_format(0, 0, format!("Dự trù vật tư – {} – {}", q.code(), q.customer.name), &base().set_bold().set_font_size(14))?;
    for (n, h) in ["Vật tư", "ĐVT", "Số lượng", "Đơn giá (đ)", "Thành tiền (đ)"].iter().enumerate() {
        ws.write_with_format(2, n as u16, *h, &head)?;
    }
    let edge_m = |mm: i64| round_half_up(Decimal::from(mm) / Decimal::ONE_THOUSAND * (Decimal::ONE + r.edge_waste_pct / Decimal::ONE_HUNDRED), 1);
    let boards = p.boards.iter().map(|b| {
        if b.board.by_area { (b.title(), "m²".to_string(), round_half_up(m2(b.area_mm2), 2), b.unit_price) }
        else { (b.title(), "tấm".into(), Decimal::from(b.sheets()), b.unit_price) }
    });
    let edges = p.edges.iter().map(|(e, color, mm, price)| (title(&e.name, color.as_deref()), "m".to_string(), edge_m(*mm), *price));
    let hw = p.hardware.iter().map(|(h, n)| (h.name.clone(), h.unit.clone(), Decimal::from(*n), h.price));
    let mut row = 3;
    let mut sum = 0;
    for (name, unit, qty, price) in boards.chain(edges).chain(hw) {
        let amount = to_vnd(qty * Decimal::from(price));
        sum += amount;
        ws.write_with_format(row, 0, name, &cell)?;
        ws.write_with_format(row, 1, unit, &cell)?;
        ws.write_with_format(row, 2, f(qty), if qty.fract().is_zero() { &num } else { &dec })?;
        ws.write_with_format(row, 3, price as f64, &num)?;
        ws.write_with_format(row, 4, Formula::new(format!("=ROUND(C{0}*D{0},0)", row + 1)).set_result(amount.to_string()), &num)?;
        row += 1;
    }
    if row > 3 {
        ws.merge_range(row, 0, row, 3, "Cộng vật tư", &head)?;
        ws.write_with_format(row, 4, Formula::new(format!("=SUM(E4:E{row})")).set_result(sum.to_string()), &num.clone().set_bold())?;
    }

    let ws = wb.add_worksheet();
    ws.set_name("Bảng cắt")?.set_freeze_panes(1, 0)?;
    let cuts = [("Ván", 44.0), ("Mã", 9.0), ("Hạng mục", 40.0), ("Chi tiết", 22.0), ("Dài (vân)", 10.0), ("Rộng", 10.0), ("Cắt dài", 10.0), ("Cắt rộng", 10.0), ("SL", 7.0), ("Dán cạnh dài", 13.0), ("Dán cạnh ngắn", 13.0), ("Nẹp", 26.0)];
    for (n, (h, w)) in cuts.iter().enumerate() {
        ws.set_column_width(n as u16, *w)?;
        ws.write_with_format(0, n as u16, *h, &head)?;
    }
    let one = cell.clone().set_num_format("0.0");
    let mut row = 1;
    for b in &p.boards {
        for x in &b.rows {
            let banded = !b.board.by_area && x.part.edge_mm() > 0;
            ws.write_with_format(row, 0, b.title(), &cell)?;
            ws.write_with_format(row, 1, &x.code, &cell)?;
            ws.write_with_format(row, 2, &x.item, &cell)?;
            let note = if banded && x.part.notch != [0, 0] { ", dán nẹp 2 cạnh khoét" } else { "" };
            ws.write_with_format(row, 3, format!("{}{note}{}", x.part.name, if x.part.cnc > 0 || x.part.style != DoorStyle::Flat { ", phay CNC theo bản vẽ" } else { "" }), &cell)?;
            for (c, v) in [(4, x.part.l), (5, x.part.w), (8, x.part.qty), (9, if banded { x.part.edge_l } else { 0 }), (10, if banded { x.part.edge_w } else { 0 })] {
                ws.write_with_format(row, c, v as f64, &num)?;
            }
            for (c, v) in [(6, x.cut[0]), (7, x.cut[1])] {
                ws.write_with_format(row, c, v as f64 / 10.0, &one)?;
            }
            ws.write_with_format(row, 11, if banded { q.book.edge(&x.part.edge).map_or("", |e| &e.name) } else { "" }, &cell)?;
            row += 1;
        }
    }
    if row > 1 {
        ws.autofilter(0, 0, row - 1, cuts.len() as u16 - 1)?;
    }

    let ws = wb.add_worksheet();
    ws.set_name("Lỗ khoan")?.set_freeze_panes(2, 0)?;
    ws.write_with_format(0, 0, "Tọa độ tính từ góc trái dưới của tấm đã dán nẹp, nhìn thẳng vào mặt vẽ trong bản vẽ sản xuất. Lỗ mặt sau và lỗ cạnh cũng đo theo góc đó.", &base().set_italic())?;
    let holes = [("Mã", 9.0), ("Hạng mục", 40.0), ("Chi tiết", 22.0), ("Số tấm", 8.0), ("Vị trí", 12.0), ("Loại", 20.0), ("X", 9.0), ("Y", 9.0), ("Cách mặt vẽ", 12.0), ("Φ", 7.0), ("Sâu", 9.0)];
    for (n, (h, w)) in holes.iter().enumerate() {
        ws.set_column_width(n as u16, *w)?;
        ws.write_with_format(1, n as u16, *h, &head)?;
    }
    let mut row = 2;
    for u in &p.units {
        for (k, b) in u.drilled.blanks.iter().enumerate() {
            let mut line = |place: &str, what: &str, v: [Option<i64>; 5]| -> Res {
                for (c, t) in [u.code_of(k).as_str(), &u.item, &b.name].into_iter().enumerate() {
                    ws.write_with_format(row, c as u16, t, &cell)?;
                }
                ws.write_with_format(row, 3, (b.qty * u.count) as f64, &num)?;
                ws.write_with_format(row, 4, place, &cell)?;
                ws.write_with_format(row, 5, what, &cell)?;
                for (c, v) in v.into_iter().enumerate() {
                    match v {
                        Some(v) => ws.write_with_format(row, 6 + c as u16, v as f64 / 10.0, &one)?,
                        None => ws.write_with_format(row, 6 + c as u16, "", &cell)?,
                    };
                }
                row += 1;
                Ok(())
            };
            for h in &b.holes {
                let edge = !matches!(h.side, Side::Top | Side::Under);
                line(h.side.label(), h.usage.label(), [Some(h.x), Some(h.y), edge.then_some(h.z), Some(h.dia), if h.through { None } else { Some(h.depth) }])?;
            }
            for g in &b.slots {
                let [a, c, d, e] = g.rect;
                line(if g.top { "Mặt vẽ" } else { "Mặt sau" }, &format!("Rãnh hậu X {}–{}, Y {}–{}", mm10(a), mm10(d), mm10(c), mm10(e)), [Some(a), Some(c), None, None, Some(g.depth)])?;
            }
        }
    }
    if row > 2 {
        ws.autofilter(1, 0, row - 1, holes.len() as u16 - 1)?;
    }
    wb.save_to_buffer()
}

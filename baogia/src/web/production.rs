use super::ui::*;
use crate::{calc::m2, model::*, money::*, production::*, style::DoorStyle};
use maud::{Html, html};
use rust_decimal::Decimal;

pub fn page_of(q: &Quote, p: &Production) -> Html {
    let r = &q.book.rates;
    let buy: i64 = p.boards.iter().map(BoardPlan::purchase).sum();
    // Tiền ván đã tính trong giá vốn (theo % hao hụt), để đối chiếu với tiền mua nguyên tấm.
    let est: i64 = p.boards.iter().filter(|b| b.plan.is_some()).map(|b| {
        to_vnd(Decimal::from(b.area_mm2) * (Decimal::ONE + r.waste_pct / Decimal::ONE_HUNDRED) / Decimal::from(b.board.sheet_l * b.board.sheet_w) * Decimal::from(b.board.price))
    }).sum();
    let body = html! {
        div.bar.noprint {
            div.titled { h1 { "Vật tư & cắt ván · " (q.code()) } }
            div.actions {
                // Số 0 = bản tạm tính thẳng từ thiết kế 3D, chưa lưu thành báo giá.
                @if q.id == 0 { @if let Some(d) = q.design { a.btn href={ "/thiet-ke/" (d) } { "← Quay lại thiết kế" } a.btn href={ "/thiet-ke/" (d) "/ban-ve" } { "Bản vẽ sản xuất" } a.btn href={ "/thiet-ke/" (d) "/vat-tu/excel" } { "Tải Excel" } } }
                @else {
                    a.btn href={ "/bao-gia/" (q.id) } { "← Quay lại báo giá" }
                    a.btn href={ "/bao-gia/" (q.id) "/ban-ve" } { "Bản vẽ sản xuất" }
                    a.btn href={ "/bao-gia/" (q.id) "/san-xuat/excel" } { "Tải Excel" }
                }
                button.primary data-print="1" { "In" }
            }
        }
        @if p.boards.is_empty() { div.empty { p { "Chưa có hạng mục nào dùng “Bóc tách cấu tạo” nên chưa có gì để dự trù." } } }
        @else {
            @if !p.without_spec.is_empty() { div.note { "Không nằm trong dự trù này (không bóc tách): " (p.without_spec.join("; ")) "." } }
            section.card {
                h2 { "Ván cần mua" }
                div.scroll { table.rows {
                    thead { tr { th { "Loại ván" } th.r { "Chi tiết" } th.r { "Diện tích tinh" } th.r { "Số tấm" } th.r { "Hao hụt thực" } th.r { "Tiền mua (đ)" } } }
                    tbody { @for b in &p.boards { tr {
                        td { (b.title()) @if !b.board.by_area { small { " " (b.board.sheet_l) "×" (b.board.sheet_w) } } }
                        td.r { (b.rows.iter().map(|r| r.part.qty).sum::<i64>()) }
                        td.r { (fmt_fixed(m2(b.area_mm2), 2)) " m²" }
                        @if b.board.by_area { td.r colspan="2" { "đặt theo m²" } td.r { (fmt_money(to_vnd(m2(b.area_mm2) * Decimal::from(b.board.price)))) } }
                        @else if b.skipped { td.r colspan="3" { "Quá nhiều chi tiết để xếp tự động, hãy tách báo giá" } }
                        @else {
                            td.r { b { (b.sheets()) } }
                            td.r { @if let Some(w) = b.waste_pct() { (fmt_dec(w)) "%" } }
                            td.r { (fmt_money(b.purchase())) }
                        }
                    } } }
                } }
                p { "Giá vốn trong báo giá đang tính " b { (fmt_money(est)) " đ" } " tiền ván (hao hụt " (fmt_dec(r.waste_pct)) "%); mua nguyên tấm theo sơ đồ cắt là " b { (fmt_money(buy)) " đ" } ". "
                    @if buy > est { span.lo { "Chênh " (fmt_money(buy - est)) " đ do ván phải mua chẵn tấm; nên tận dụng tấm dư hoặc tăng % hao hụt cho công trình nhỏ." } } }
            }
            div.two {
                section.card { h2 { "Nẹp dán cạnh" } table.rows { tbody { @for (e, color, mm) in &p.edges { tr {
                    td { (title(&e.name, *color)) }
                    td.r { b { (fmt_fixed(Decimal::from(*mm) / Decimal::ONE_THOUSAND * (Decimal::ONE + r.edge_waste_pct / Decimal::ONE_HUNDRED), 1)) } " m (gồm " (fmt_dec(r.edge_waste_pct)) "% hao hụt)" }
                } } } } }
                section.card { h2 { "Phụ kiện" } table.rows { tbody { @for (h, n) in &p.hardware { tr { td { (h.name) } td.r { b { (n) } " " (h.unit) } } } } } }
            }
            @for b in &p.boards { (board(b)) }
        }
    };
    page(&format!("Vật tư {}", q.code()), if q.id == 0 { Tab::Design } else { Tab::Quotes }, body)
}

fn board(b: &BoardPlan) -> Html {
    let (sl, sw) = (b.board.sheet_l, b.board.sheet_w);
    // Nhiều tấm giống hệt nhau chỉ vẽ một lần.
    #[allow(clippy::type_complexity)]
    let mut groups: Vec<(Vec<(usize, i64, i64, i64, i64)>, usize, i64)> = Vec::new();
    for s in b.plan.iter().flat_map(|p| &p.sheets) {
        let mut key: Vec<_> = s.placed.iter().map(|p| (p.tag, p.x, p.y, p.l, p.w)).collect();
        key.sort();
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1 += 1,
            None => groups.push((key, 1, s.used_mm2() / 100)),
        }
    }
    html! {
        section.card.cut {
            h2 { (b.title()) }
            @if let Some(p) = &b.plan && !p.too_big.is_empty() {
                p.lo { "Không cắt được vì lớn hơn khổ tấm: " (p.too_big.iter().map(|t| format!("{}×{} {}", mm10(b.rows[*t].cut[0]), mm10(b.rows[*t].cut[1]), b.rows[*t].part.name)).collect::<Vec<_>>().join("; ")) }
            }
            div.scroll { table.rows.tight {
                thead { tr { th { "Mã" } th { "Hạng mục" } th { "Chi tiết" } th.r { "Thành phẩm" } th.r { "Cắt dài (vân)" } th.r { "Cắt rộng" } th.r { "SL" } th { "Dán cạnh" } } }
                tbody { @for r in b.rows.iter() { tr {
                    td.ma { (r.code) } td { (r.item) } td { (r.part.name) @if r.part.cnc > 0 || r.part.style != DoorStyle::Flat { small { " · phay CNC theo bản vẽ" } } }
                    td.r { (r.part.l) "×" (r.part.w) } td.r { b { (mm10(r.cut[0])) } } td.r { b { (mm10(r.cut[1])) } } td.r { (r.part.qty) }
                    td { @if b.board.by_area { "—" } @else { (r.part.edge_note()) } }
                } } }
            } }
            div.sheets { @for (n, (pieces, count, used)) in groups.iter().enumerate() {
                figure {
                    figcaption { "Sơ đồ " (n + 1) @if *count > 1 { b { " × " (count) " tấm" } } " · dùng " (used * 100 / (sl * sw)) "%" }
                    svg viewBox={ "0 0 " (sl) " " (sw) } role="img" aria-label={ "Sơ đồ cắt " (n + 1) } {
                        rect.sheet width=(sl) height=(sw) {}
                        @for (tag, x, y, l, w) in pieces {
                            @let [x, y, l, w] = [x, y, l, w].map(|v| *v as f64 / 10.0);
                            rect.pc x=(x) y=(y) width=(l) height=(w) {}
                            @let [nl, nw] = b.rows[*tag].part.notch;
                            // Tấm chữ L: gạch phần khoét bỏ ở góc.
                            @let (a, h) = if (l * 10.0) as i64 == b.rows[*tag].cut[0] { (nl as f64, nw as f64) } else { (nw as f64, nl as f64) };
                            @if nl > 0 {
                                rect.nt x=(x + l - a) y=(y + w - h) width=(a) height=(h) {}
                            }
                            // Chữ chạy theo cạnh dài của chi tiết; chi tiết quá bé thì chỉ ghi mã.
                            @let (long, short) = (l.max(w), l.min(w));
                            @let code = &b.rows[*tag].code;
                            @let label = if long >= 340.0 { format!("{code} · {}×{}", mm10((l * 10.0).round() as i64), mm10((w * 10.0).round() as i64)) } else { code.clone() };
                            @let size = (short * 0.7).min(long * 5.0 / 3.0 / label.chars().count() as f64).min(62.0);
                            @let (cx, cy) = if w > l { (x + (l - a) / 2.0, y + w / 2.0) } else { (x + l / 2.0, y + (w - h) / 2.0) };
                            text x=(cx) y=(cy) font-size=(size) transform=[(w > l).then(|| format!("rotate(-90 {cx} {cy})"))] { (label) }
                        }
                    }
                }
            } }
        }
    }
}

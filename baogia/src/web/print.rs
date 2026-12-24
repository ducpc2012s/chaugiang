//! Bản báo giá gửi khách (in A4 / lưu PDF). Tuyệt đối không chứa giá vốn.

use super::{editor::roman, ui::*};
use crate::{calc::*, model::*, money::*};
use maud::{Html, html};

pub fn quote(q: &Quote, c: &QuoteCalc, s: &Settings) -> Html {
    let co = &s.company;
    let contact: Vec<String> = [("", &co.address), ("ĐT: ", &co.phone), ("Email: ", &co.email), ("MST: ", &co.tax_code)]
        .iter().filter(|(_, v)| !v.is_empty()).map(|(l, v)| format!("{l}{v}")).collect();
    let dims = |i: &Item| [i.w, i.d, i.h].iter().filter(|v| **v > 0).map(|v| v.to_string()).collect::<Vec<_>>().join(" × ");
    let many = q.sections.iter().filter(|s| !s.items.is_empty()).count() > 1;
    let row = |l: &str, v: &str| html! { @if !v.is_empty() { div { dt { (l) } dd { (v) } } } };
    let body = html! {
        div.noprint.printbar {
            a href={ "/bao-gia/" (q.id) } { "← Quay lại soạn" }
            span { "Chọn máy in “Lưu dưới dạng PDF” để gửi qua Zalo / email." }
            button.primary data-print="1" { "In / Lưu PDF" }
        }
        article.paper {
            header {
                img src="/static/favicon.svg" alt="" width="56" height="56";
                div { b { (co.name) } @for l in &contact { p { (l) } } }
            }
            h1 { "BÁO GIÁ NỘI THẤT" }
            p.no { "Số: " b { (q.code()) } " · Ngày " (vn_date(q.date)) " · Hiệu lực đến " (vn_date(q.valid_until())) }
            dl.kh {
                (row("Khách hàng", &q.customer.name))
                (row("Điện thoại", &q.customer.phone))
                (row("Địa chỉ", &q.customer.address))
                (row("Công trình", &q.project))
                (row("Email", &q.customer.email))
                (row("Mã số thuế", &q.customer.tax_code))
            }
            table.bg {
                thead { tr { th { "STT" } th.l { "Hạng mục, quy cách" } th { "Kích thước" br; "D × S × C (mm)" } th { "SL" } th { "ĐVT" } th { "Khối lượng" } th { "Đơn giá" br; "(đ)" } th { "Thành tiền" br; "(đ)" } } }
                @for (n, s) in q.sections.iter().filter(|s| !s.items.is_empty()).enumerate() {
                    tbody {
                        @if many || !s.name.is_empty() { tr.sec { td { (roman(n + 1)) } td colspan="6" { (s.name) } td.r { (fmt_money(c.sections[&s.id])) } } }
                        @for (m, i) in s.items.iter().enumerate() {
                            @let r = &c.items[&i.id];
                            tr {
                                td.c { (m + 1) }
                                td { b { (i.name) } @if !i.desc.is_empty() { div.desc { (i.desc) } } }
                                td.c { (dims(i)) }
                                td.c { (i.count) }
                                td.c { (i.unit.short()) }
                                td.r { @if i.unit.is_measured() { (fmt_fixed(r.qty, q.book.rates.qty_dp)) } @else { (fmt_dec(r.qty)) } }
                                td.r { (fmt_money(r.unit_price)) }
                                td.r { (fmt_money(r.amount)) }
                            }
                        }
                    }
                }
                tbody.tong {
                    tr { td colspan="7" { "Cộng" } td.r { (fmt_money(c.subtotal)) } }
                    @if c.discount > 0 {
                        tr { td colspan="7" { "Giảm giá" @if let Discount::Percent(p) = q.discount { " " (fmt_dec(p)) "%" } } td.r { "−" (fmt_money(c.discount)) } }
                        tr { td colspan="7" { "Sau giảm giá" } td.r { (fmt_money(c.before_vat)) } }
                    }
                    @if let Some(v) = q.vat { tr { td colspan="7" { "Thuế GTGT " (fmt_dec(v)) "%" } td.r { (fmt_money(c.vat)) } } }
                    tr.all { td colspan="7" { "TỔNG CỘNG" @if q.vat.is_none() { " (chưa gồm thuế GTGT)" } } td.r { (fmt_money(c.total)) } }
                }
            }
            p.chu { "Bằng chữ: " i { (money_in_words(c.total)) "." } }
            @if super::editor::vat_notice(q, s).is_some() {
                p.vat { "Thuế suất GTGT " (fmt_dec(s.vat_reduced)) "% áp dụng theo chính sách giảm thuế đến hết ngày " (vn_date(s.vat_reduced_until)) "; phần giá trị xuất hoá đơn sau thời điểm này áp dụng thuế suất theo quy định hiện hành." }
            }
            @if !q.payments.is_empty() {
                section.keep {
                    h2 { "Tiến độ thanh toán" }
                    table.tt { @for (n, p) in q.payments.iter().enumerate() { tr { td { "Đợt " (n + 1) } td { (p.label) } td.r { (fmt_dec(p.pct)) "%" } td.r { (fmt_money(c.payments[n])) " đ" } } } }
                    @if !co.bank.is_empty() { p { "Chuyển khoản: " (co.bank) } }
                }
            }
            @if !q.terms.is_empty() {
                section.keep { h2 { "Điều khoản" } ul { @for l in q.terms.lines().filter(|l| !l.trim().is_empty()) { li { (l) } } } }
            }
            div.ky.keep {
                div { b { "KHÁCH HÀNG" } i { "(Ký, ghi rõ họ tên)" } span { (q.customer.name) } }
                div { b { "ĐẠI DIỆN " (co.name.to_uppercase()) } i { "(Ký, ghi rõ họ tên)" } span { (q.sales) } }
            }
        }
    };
    page(&format!("Báo giá {}", q.code()), Tab::None, body)
}

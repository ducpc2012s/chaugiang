//! Trang danh sách và trang soạn báo giá (Clean, Icon-first & lưới bảng tính Excel).

use super::{icons, ui::*};
use crate::{calc::*, model::*, money::*, store::Row, style::*};
use maud::{Html, html};
use rust_decimal::Decimal;

fn margin_pill_class(m: Decimal, min: Decimal) -> &'static str {
    if m < min {
        "mpill lo"
    } else if m < min + Decimal::from(5) {
        "mpill mid"
    } else {
        "mpill"
    }
}

pub fn list(rows: &[Row], summary: &[(Status, i64, i64); 4], search: &str, status: Option<Status>, trash: bool) -> Html {
    let total_active: i64 = summary.iter().map(|(_, n, _)| *n).sum();
    let on = |x: bool| x.then_some("true");
    let body = html! {
        div.bar {
            div.titled {
                h1 { @if trash { "Thùng rác" } @else { "Báo giá" } }
                span.sub { "(" (rows.len()) ")" }
            }
            div.actions {
                button.primary data-act="new" { (icons::plus()) "Lập báo giá mới" }
            }
        }
        @if !trash && total_active > 0 {
            nav.stats aria-label="Tổng hợp & lọc trạng thái" {
                @for (s, n, t) in summary {
                    @let active = status == Some(*s);
                    @let cls = match s {
                        Status::Won => "stat st-chot",
                        Status::Sent => "stat st-gui",
                        _ => "stat",
                    };
                    @let href = if active { "/".to_string() } else { format!("/?tt={}", s.code()) };
                    a class=(cls) href=(href) aria-current=[on(active)] title=(if active { "Bấm để bỏ lọc trạng thái này" } else { "Lọc theo trạng thái này" }) {
                        span.st-l { (s.label()) }
                        span.st-ic {
                            @match s {
                                Status::Draft => (icons::edit()),
                                Status::Sent => (icons::send()),
                                Status::Won => (icons::check_circle()),
                                Status::Lost => (icons::x_mark()),
                            }
                        }
                        b { (n) }
                        small { (fmt_money(*t)) " đ" }
                    }
                }
            }
        }
        form.filter method="get" action="/" {
            div.search-box {
                (icons::search())
                input type="search" name="q" value=(search) placeholder="Tìm số báo giá, tên khách, điện thoại, công trình…" aria-label="Tìm báo giá";
            }
            @if let Some(s) = status { input type="hidden" name="tt" value=(s.code()); }
            @if trash { input type="hidden" name="tt" value="rac"; }
            nav.pills aria-label="Chế độ xem" {
                a href="/" aria-current=[on(!trash && status.is_none())] { "Tất cả" i { (total_active) } }
                a href="/?tt=rac" aria-current=[on(trash)] { (icons::trash()) "Thùng rác" }
            }
            button.icon-btn type="submit" title="Tìm" aria-label="Tìm" { (icons::search()) }
        }
        @if rows.is_empty() {
            div.empty {
                @if trash { p { "Thùng rác trống." } }
                @else if !search.is_empty() || status.is_some() { p { "Không có báo giá nào khớp. " a href="/" { "Xem tất cả" } } }
                @else { p { "Chưa có báo giá nào. Bấm “Lập báo giá mới” để bắt đầu; trước đó nên cập nhật " a href="/bang-gia" { "bảng giá" } " theo giá nhập thực tế của xưởng." } }
            }
        } @else {
            div.scroll role="region" aria-label="Danh sách báo giá" tabindex="0" { table.rows {
                thead { tr {
                    th scope="col" { "Số BG" }
                    th scope="col" { "Ngày" }
                    th scope="col" { "Khách hàng" }
                    th scope="col" { "Công trình" }
                    th.r scope="col" { "Tổng cộng (đ)" }
                    th.r.von.noibo scope="col" { "Lãi" }
                    th scope="col" { "Trạng thái" }
                    th.r scope="col" { "Thao tác" }
                } }
                tbody { @for r in rows { tr {
                    td {
                        a href={ "/bao-gia/" (r.id) } { b { (r.code) } }
                        @if let Some(did) = r.design {
                            a.badge-3d href={ "/thiet-ke/" (did) } title="Mở thiết kế 3D gắn với báo giá này" { (icons::cube()) "3D" }
                        }
                    }
                    td.mute { (vn_date(r.date)) }
                    td { @if r.customer.is_empty() { span.mute { "chưa nhập" } } @else { (r.customer) } }
                    td { (r.project) }
                    td.r { b { (fmt_money(r.total)) } }
                    td.r.noibo {
                        @match &r.margin {
                            Some(m) => {
                                @let low = m.starts_with('-') || m.parse::<f64>().is_ok_and(|v| v < 15.0);
                                span class=(if low { "mpill lo" } else { "mpill" }) { (m.replace('.', ",")) "%" }
                            }
                            None => span.mute title="Còn hạng mục chưa có giá vốn" { "—" }
                        }
                    }
                    td { span.tag.(r.status.code()) { (r.status.label()) } }
                    td.r {
                        div.row-acts {
                            @if trash {
                                button.icon-btn.sm data-act={ "restore:" (r.id) } title="Khôi phục" aria-label={ "Khôi phục " (r.code) } { (icons::restore()) }
                            } @else {
                                a.btn.icon-btn.sm href={ "/bao-gia/" (r.id) } title="Mở soạn báo giá" aria-label={ "Mở " (r.code) } { (icons::edit()) }
                                a.btn.icon-btn.sm href={ "/bao-gia/" (r.id) "/in" } target="_blank" title="Xem & in PDF" aria-label={ "In PDF " (r.code) } { (icons::printer()) }
                                a.btn.icon-btn.sm href={ "/bao-gia/" (r.id) "/excel" } title="Tải Excel" aria-label={ "Excel " (r.code) } { (icons::excel()) }
                                button.icon-btn.sm.danger data-act={ "trash:" (r.id) } data-confirm={ "Chuyển báo giá " (r.code) " vào thùng rác?" } title="Chuyển vào thùng rác" aria-label={ "Xoá " (r.code) } { (icons::trash()) }
                            }
                        }
                    }
                } } }
            } }
        }
    };
    page("Danh sách", Tab::Quotes, body)
}

pub struct Ctx<'a> {
    pub q: &'a Quote,
    pub c: &'a QuoteCalc,
    pub lib: &'a Library,
    pub set: &'a Settings,
    pub customers: &'a [Customer],
    pub open: Option<u32>,
    pub design_stale: Option<(i64, crate::design::Changes)>,
    pub sheet_compare: Option<(i64, i64)>,
}

fn changes_summary(ch: &crate::design::Changes) -> String {
    let mut parts = Vec::new();
    if ch.added > 0 { parts.push(format!("+{} mới", ch.added)); }
    if ch.updated > 0 { parts.push(format!("~{} sửa", ch.updated)); }
    if ch.removed > 0 { parts.push(format!("−{} bỏ", ch.removed)); }
    parts.join(", ")
}

/// Cảnh báo thuế suất ưu đãi hết hạn.
pub fn vat_notice(q: &Quote, s: &Settings) -> Option<String> {
    if q.vat != Some(s.vat_reduced) || s.vat_reduced == s.vat_standard {
        return None;
    }
    let (r, std, until) = (fmt_dec(s.vat_reduced), fmt_dec(s.vat_standard), s.vat_reduced_until);
    if q.date > until {
        Some(format!("Thuế suất {r}% đã hết hạn ngày {}. Báo giá này nên dùng {std}%.", vn_date(until)))
    } else if q.valid_until() > until {
        Some(format!("Báo giá có hiệu lực đến {}, nhưng thuế suất {r}% chỉ áp dụng đến hết {}. Phần xuất hoá đơn sau ngày đó sẽ tính {std}% nếu chính sách không được gia hạn.", vn_date(q.valid_until()), vn_date(until)))
    } else {
        None
    }
}

pub fn editor(x: &Ctx) -> Html {
    let (q, c) = (x.q, x.c);
    let locked = q.status != Status::Draft;
    let diff = q.book.diff_against(&x.lib.book);
    let manual_changed = crate::edit::changed_manual_items(q, x.lib);
    let mat_changed = diff.has_material_changes();
    let rate_or_manual = diff.has_rate_changes() || !manual_changed.is_empty();
    let open_item = x.open.and_then(|oid| q.sections.iter().flat_map(|s| &s.items).find(|i| i.id == oid));
    let body = html! {
        div.bar {
            div.titled {
                h1 { (q.code()) }
                (select_bare("status", q.status.code(), "Trạng thái", Status::ALL.iter().map(|s| (s.code(), s.label()))))
                @if q.design.is_some() {
                    span.badge-3d title="Gắn với bản vẽ thiết kế 3D" { (icons::cube_sm()) "3D" }
                }
            }
            div.actions {
                @if let Some(d) = q.design {
                    a.btn href={ "/thiet-ke/" (d) } title="Mở bản vẽ 3D" {
                        (icons::cube_sm()) "3D"
                        @if x.design_stale.is_some() { span.dot aria-hidden="true" {} }
                    }
                }
                a.btn.noibo href={ "/bao-gia/" (q.id) "/san-xuat" } title="Vật tư & sơ đồ cắt ván" { (icons::scissors()) "Cắt ván" }
                a.btn.noibo href={ "/bao-gia/" (q.id) "/ban-ve" } title="Bản vẽ sản xuất, lỗ khoan, tem" { (icons::blueprint()) "Bản vẽ SX" }
                span.bar-sep aria-hidden="true" {}
                a.btn href={ "/bao-gia/" (q.id) "/excel" } title="Xuất bảng báo giá Excel cho khách" { (icons::excel()) "Tải Excel" }
                a.btn.primary href={ "/bao-gia/" (q.id) "/in" } target="_blank" title="Xem bản in A4 & lưu PDF gửi khách" { (icons::printer()) "Xem & in PDF" }
                details.menu {
                    summary aria-label="Thao tác khác" title="Thao tác khác" { (icons::more()) }
                    div {
                        button data-act="revise" title="Giữ nguyên bản này, mở bản sửa mới cùng số" { (icons::file_plus()) "Tạo bản điều chỉnh" }
                        button data-act="copy" title="Chép hạng mục sang một báo giá số mới" { (icons::copy()) "Nhân bản báo giá" }
                    }
                }
            }
        }
        @if locked {
            div.note { (icons::lock()) span { "Báo giá đang khoá vì trạng thái là “" (q.status.label()) "”. Chuyển về “Đang soạn” để sửa, hoặc tạo “Bản điều chỉnh” để giữ lại bản đã gửi khách." } }
        }
        @if let Some(n) = vat_notice(q, x.set) { div.note.warn { (icons::alert()) span { (n) } } }
        @if !locked {
            @if let Some((did, ch)) = x.design_stale {
                div.note {
                    (icons::sync())
                    span { "Bản vẽ 3D đã thay đổi so với báo giá này (" b { (changes_summary(&ch)) } ")." }
                    button.primary data-act="sync3d" data-confirm="Cập nhật báo giá theo bản vẽ 3D mới nhất? Các dòng và đơn giá đã sửa tay sẽ được giữ nguyên." { (icons::sync()) "Cập nhật từ bản vẽ 3D" }
                    a.btn href={ "/thiet-ke/" (did) } { (icons::cube_sm()) "Mở bản vẽ 3D" }
                }
            }
            @if mat_changed {
                @let labels = diff.labels();
                div.note.noibo {
                    (icons::alert())
                    span { "Giá nhập đã thay đổi ở " b { (labels.len()) " mục" } " so với lúc lập báo giá này (" (labels.iter().take(3).cloned().collect::<Vec<_>>().join(", ")) @if labels.len() > 3 { "…" } ")." }
                    button data-act="refresh" { (icons::sync()) "Cập nhật giá vốn" }
                    @if rate_or_manual {
                        button data-act="refresh-all" data-confirm="Đồng bộ cả định mức nhân công, lợi nhuận theo nhóm, liên kết và giá vốn nhập tay từ Bảng giá?" { "Đồng bộ toàn bộ bảng giá" }
                    }
                }
            } @else if rate_or_manual {
                @let labels: Vec<String> = diff.labels().into_iter().chain(manual_changed.iter().cloned()).collect();
                div.note.noibo {
                    (icons::alert())
                    span { "Bảng giá xưởng đã thay đổi ở " b { (labels.len()) " mục" } " (" (labels.iter().take(3).cloned().collect::<Vec<_>>().join(", ")) @if labels.len() > 3 { "…" } ")." }
                    button data-act="refresh-all" data-confirm="Đồng bộ định mức, lợi nhuận theo nhóm, liên kết và giá vốn nhập tay từ Bảng giá?" { (icons::sync()) "Đồng bộ toàn bộ bảng giá" }
                }
            }
        }
        fieldset.plain disabled[locked] {
            div.layout {
                div.work {
                    (customer_card(x))
                    (sections_sheet(x))
                    div.addsec {
                        span { "Thêm khu vực:" }
                        @for name in ["Phòng khách", "Phòng bếp", "Phòng ngủ Master", "Phòng ngủ", "Phòng làm việc", "Phòng vệ sinh", "Chi phí khác"] {
                            button data-act={ "secadd:" (name) } { (icons::plus()) (name) }
                        }
                    }
                    (terms_card(q, c))
                }
                (summary(x))
            }
            @if let Some(it) = open_item {
                (bom_sheet(x, it, &c.items[&it.id]))
            }
        }
    };
    page(&q.code(), Tab::Quotes, body)
}

fn customer_card(x: &Ctx) -> Html {
    let (q, u) = (x.q, &x.q.customer);
    let extra_hint = if !u.address.is_empty() {
        format!("Địa chỉ: {} · Hiệu lực {} ngày", u.address, q.valid_days)
    } else {
        format!("Hiệu lực {} ngày · Bấm để nhập địa chỉ, ngày, người lập, email, MST", q.valid_days)
    };
    html! {
        section.cust-wrap {
            div.cust-row {
                div.cust-f.name-f {
                    (icons::user())
                    (input("customer.name", &u.name, "Khách hàng").hint("Tên khách / công ty").list("dskhach").bare())
                }
                div.cust-f {
                    (icons::phone())
                    (input("customer.phone", &u.phone, "Điện thoại").hint("Điện thoại").bare())
                }
                div.cust-f {
                    (icons::building())
                    (input("project", &q.project, "Công trình").hint("Công trình (VD: Vinhomes…)").bare())
                }
                span.cust-meta title="Ngày báo giá" { (icons::calendar()) (vn_date(q.date)) }
                datalist #dskhach { @for c in x.customers { option value=(c.name) { (c.phone) " " (c.address) } } }
            }
            details.cust-extra-toggle {
                summary { (icons::edit()) span { (extra_hint) } (icons::chevron_down()) }
                div.cust-extra-body {
                    div.grid {
                        (input("customer.address", &u.address, "Địa chỉ").class("w2").field())
                        (date("date", q.date, "Ngày báo giá"))
                        (input("valid_days", &q.valid_days.to_string(), "Hiệu lực").num().suffix("ngày").field())
                        (input("sales", &q.sales, "Người lập").field())
                        (input("customer.email", &u.email, "Email").class("w2").field())
                        (input("customer.tax_code", &u.tax_code, "Mã số thuế").field())
                    }
                }
            }
        }
    }
}

fn sections_sheet(x: &Ctx) -> Html {
    let mut groups: Vec<&str> = Vec::new();
    for p in &x.lib.products {
        if !groups.contains(&p.group.as_str()) {
            groups.push(&p.group);
        }
    }
    html! {
        div.sheet-wrap role="region" aria-label="Bảng tính hạng mục báo giá" tabindex="0" {
            table.xl {
                thead {
                    tr {
                        th.rn scope="col" { "#" }
                        th scope="col" { "Hạng mục & Quy cách" }
                        th.r.xl-dim scope="col" { "Dài" }
                        th.r.xl-dim scope="col" { "Sâu" }
                        th.r.xl-dim scope="col" { "Cao" }
                        th.r.xl-sl scope="col" { "SL" }
                        th.r.xl-kl scope="col" { "KL" }
                        th.r.von.noibo.xl-von scope="col" { "Giá vốn" }
                        th.r.bao.xl-bao scope="col" { "Giá báo" }
                        th.r.xl-amt scope="col" { "Thành tiền" }
                        th.r.xl-act scope="col" aria-label="Thao tác" {}
                    }
                }
                @for (n, s) in x.q.sections.iter().enumerate() {
                    @let sid = s.id;
                    tbody id={ "sec" (sid) } {
                        tr.xl-sec {
                            td colspan="7" {
                                div.sec-bar {
                                    b.roman { (roman(n + 1)) }
                                    (input(&format!("sec.{sid}.name"), &s.name, "Tên khu vực").bare())
                                    span.sec-cnt { "(" (s.items.len()) " mục)" }
                                }
                            }
                            td.noibo {}
                            td.r.mute.nho { "Cộng:" }
                            td.r.sec-sum { (fmt_money(x.c.sections[&sid])) " đ" }
                            td.xl-act {
                                details.menu {
                                    summary aria-label="Thao tác với khu vực" title="Thao tác khu vực" { (icons::more()) }
                                    div {
                                        button data-act={ "secup:" (sid) } { (icons::arrow_up()) "Chuyển lên" }
                                        button data-act={ "secdown:" (sid) } { (icons::arrow_down()) "Chuyển xuống" }
                                        button data-act={ "secdup:" (sid) } { (icons::copy()) "Nhân bản khu vực" }
                                        button.danger data-act={ "secdel:" (sid) } data-confirm={ "Xoá khu vực “" (s.name) "” cùng " (s.items.len()) " hạng mục?" } { (icons::trash()) "Xoá khu vực" }
                                    }
                                }
                            }
                        }
                        @for (idx, i) in s.items.iter().enumerate() { (item(x, sid, idx, i)) }
                        tr.xl-add {
                            td colspan="11" {
                                select data-act-select={ "add:" (sid) ":" } aria-label={ "Thêm hạng mục vào " (s.name) } id={ "add" (sid) } {
                                    option value="" { "+ Thêm hạng mục vào " (s.name) "…" }
                                    option value="trong" { "Dòng trống (tự nhập)" }
                                    @for g in &groups { optgroup label=(g) { @for p in x.lib.products.iter().filter(|p| p.group == *g) {
                                        option value=(p.id) { (p.name) @if p.price > 0 { " — " (fmt_money(p.price)) " đ/" (p.unit.short()) } }
                                    } } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn roman(mut n: usize) -> String {
    let mut s = String::new();
    for (v, r) in [(50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

fn item(x: &Ctx, sid: u32, n: usize, i: &Item) -> Html {
    let c = &x.c.items[&i.id];
    let id = i.id;
    let open = x.open == Some(id);
    let k = |f: &str| format!("item.{id}.{f}");
    let min_m = x.q.book.rates.min_margin_pct;
    let auto = i.price_mode == PriceMode::Cost;
    let col0 = x.q.book.color(&i.colors[0]);
    let col1 = x.q.book.color(&i.colors[1]);
    let direct_qty = i.qty.is_some();
    let w_hint = if direct_qty { "—" } else { "mm" };
    let d_hint = if direct_qty || i.spec.shape == Shape::Flat { "—" } else { "mm" };
    let h_hint = if direct_qty { "—" } else { "mm" };
    html! {
        tr.xl-row.open[open] id={ "i" (id) } {
            td.rn { (n + 1) }
            td {
                div.xl-what {
                    div.xl-what-top {
                        (input(&k("name"), &i.name, "Tên hạng mục").hint("Tên hạng mục").bare())
                        @if let Some(col) = col0 { (icons::color_dot(&col.hex, &col.display_name())) }
                        @if let Some(col) = col1 {
                            @if col0.is_none_or(|c0| c0.id != col.id) {
                                (icons::color_dot(&col.hex, &col.display_name()))
                            }
                        }
                    }
                    textarea id=(k("desc")) data-k=(k("desc")) rows="1" aria-label="Quy cách, vật liệu" placeholder="Quy cách, vật liệu (in trên báo giá)" { (i.desc) }
                }
            }
            td.xl-dim { (input(&k("w"), &mm(i.w), "Dài (mm)").num().hint(w_hint).bare()) }
            td.xl-dim { (input(&k("d"), &mm(i.d), "Sâu (mm)").num().hint(d_hint).bare()) }
            td.xl-dim { (input(&k("h"), &mm(i.h), "Cao (mm)").num().hint(h_hint).bare()) }
            td.xl-sl { (input(&k("count"), &i.count.to_string(), "Số lượng").num().bare()) }
            td.r.pad.xl-kl {
                span { (qty_text(i, c, x.q)) }
                small { (i.unit.short()) @if i.qty.is_some() { " · đo" } }
            }
            td.r.pad.von.noibo.xl-von {
                @match c.unit_cost() {
                    Some(v) => {
                        span.val { (fmt_money(v)) }
                        @if let Some(m) = c.margin() {
                            span class=(margin_pill_class(m, min_m)) {
                                @if m.is_sign_negative() { "lỗ " (fmt_dec(-m)) } @else { (fmt_dec(m)) } "%"
                            }
                        }
                    }
                    None => span.mute { "—" }
                }
            }
            td.r.bao.xl-bao {
                div.xl-bao-box {
                    (input(&k("unit_price"), &if auto { String::new() } else { mm(c.unit_price) }, "Giá báo một đơn vị").num().hint(&if auto && c.unit_price > 0 { fmt_money(c.unit_price) } else { "nhập giá".into() }).bare())
                    @if auto && c.unit_price > 0 { span.auto-tag.noibo { "tự tính" } }
                }
            }
            td.r.amt.xl-amt { (fmt_money(c.amount)) }
            td.xl-act {
                div.tools {
                    button.icon-btn.sm.on[open] data-sel=(if open { String::new() } else { id.to_string() }) aria-expanded=(open) title=(if open { "Đóng chi tiết" } else { "Mở chi tiết BOM & cấu tạo" }) aria-label=(if open { "Đóng chi tiết" } else { "Mở chi tiết BOM" }) {
                        @if open { (icons::x_mark()) } @else { (icons::sliders()) }
                    }
                    details.menu {
                        summary aria-label="Thao tác với hạng mục" title="Thao tác hạng mục" { (icons::more()) }
                        div {
                            button data-act={ "dup:" (id) } { (icons::copy()) "Nhân bản" }
                            button data-act={ "up:" (id) } { (icons::arrow_up()) "Chuyển lên" }
                            button data-act={ "down:" (id) } { (icons::arrow_down()) "Chuyển xuống" }
                            @for s in x.q.sections.iter().filter(|s| s.id != sid) { button data-act={ "move:" (id) ":" (s.id) } { (icons::arrow_down()) "Chuyển sang " (s.name) } }
                            button data-act={ "template:" (id) } data-done="Đã lưu vào Bảng giá" { (icons::bookmark()) "Lưu thành sản phẩm mẫu" }
                            button.danger data-act={ "del:" (id) } data-confirm={ "Xoá hạng mục “" (i.name) "”?" } { (icons::trash()) "Xoá" }
                        }
                    }
                }
            }
        }
        @if !c.warnings.is_empty() {
            tr.xl-warn {
                td colspan="11" {
                    ul.warns { @for w in &c.warnings { li.noibo[w.starts_with("Lãi") || w.starts_with("Đang lỗ")] { (w) } } }
                }
            }
        }
    }
}

fn qty_text(i: &Item, c: &ItemCalc, q: &Quote) -> String {
    if i.unit.is_measured() { fmt_fixed(c.qty, q.book.rates.qty_dp) } else { fmt_dec(c.qty) }
}

/// Ngăn trượt bên phải hiển thị chi tiết BOM, giá vốn và cấu tạo hạng mục (3 tab, không làm vỡ bảng Excel).
fn bom_sheet(x: &Ctx, i: &Item, c: &ItemCalc) -> Html {
    let (id, s, b) = (i.id, &i.spec, &x.q.book);
    let ik = |f: &str| format!("item.{id}.{f}");
    let default_profit = b.profit_for(None, &i.group);
    let has_spec = i.cost_mode == CostMode::Spec;
    let dim_txt = if i.w > 0 || i.d > 0 || i.h > 0 {
        format!("{} × {} × {} mm · ", fmt_money(i.w), fmt_money(i.d), fmt_money(i.h))
    } else {
        String::new()
    };
    html! {
        div.bom-backdrop data-sel="" aria-hidden="true" {}
        aside.bom-sheet #bom-sheet data-item=(id) role="region" aria-label={ "Chi tiết " (i.name) } {
            header.bom-hd {
                div.bom-hd-t {
                    h2 { (if i.name.is_empty() { "Hạng mục chưa đặt tên" } else { i.name.as_str() }) }
                    small { (dim_txt) (qty_text(i, c, x.q)) " " (i.unit.short()) " · " b.bao { (fmt_money(c.amount)) " đ" } }
                }
                button.icon-btn.sm type="button" data-sel="" title="Đóng chi tiết (Esc)" aria-label="Đóng chi tiết" { (icons::x_mark()) }
            }
            div.bom-tabs role="tablist" aria-label="Mục chi tiết hạng mục" {
                button.bom-tab type="button" role="tab" id="bom-t-gia" data-bom-tab="gia" aria-selected="true" aria-controls="bom-p-gia" { "Giá & Lợi nhuận" }
                @if has_spec {
                    button.bom-tab type="button" role="tab" id="bom-t-vatlieu" data-bom-tab="vatlieu" aria-selected="false" aria-controls="bom-p-vatlieu" { "Vật liệu & Màu" }
                    button.bom-tab type="button" role="tab" id="bom-t-cautao" data-bom-tab="cautao" aria-selected="false" aria-controls="bom-p-cautao" { "Cấu tạo & Phụ kiện" }
                }
            }
            div.bom-body {
                section.bom-pane #bom-p-gia data-bom-pane="gia" role="tabpanel" aria-labelledby="bom-t-gia" {
                    h3 { "Giá một " (i.unit.short()) }
                    div.gia3.noibo {
                        div.von { span { "Giá vốn" } @match c.unit_cost() { Some(v) => b { (fmt_money(v)) }, None => b { "chưa có" } } }
                        div { label for=(ik("profit_pct")) { "+ Lợi nhuận" } span.box { (input(&ik("profit_pct"), &i.profit_pct.map(fmt_dec).unwrap_or_default(), "Lợi nhuận riêng cho hạng mục này").num().hint(&fmt_dec(default_profit)).bare()) i { "%" } } }
                        div.bao { span { "= Giá báo tự tính" } @match c.suggested { Some(v) => b { (fmt_money(v)) }, None => b { "—" } } }
                        @if i.price_mode == PriceMode::List {
                            div { span { "Đang báo khách" } b { (fmt_money(c.unit_price)) } }
                            @if c.suggested.is_some_and(|s| s != c.unit_price) { button data-act={ "autoprice:" (id) } { (icons::wand()) "Dùng giá tự tính" } }
                        } @else { p.mute { "Đang dùng giá tự tính. Muốn đặt giá khác, gõ vào ô Giá báo ở bảng bên trái." } }
                    }
                    div.grid2 {
                        (select(&ik("unit"), i.unit.code(), "Đơn vị tính", "", Unit::ALL.iter().map(|u| (u.code(), u.label()))))
                        @if i.unit.is_measured() { (input(&ik("qty"), &i.qty.map(fmt_dec).unwrap_or_default(), "Khối lượng đo thẳng").num().hint("theo kích thước").suffix(i.unit.short()).field()) }
                        @if i.unit.is_measured() && i.qty.is_none() { (input(&ik("min_qty"), &fmt_dec(i.min_qty), "Tính tối thiểu mỗi chiếc").num().suffix(i.unit.short()).field()) }
                    }
                    div.noibo {
                        (select(&ik("cost_mode"), i.cost_mode.code(), "Giá vốn lấy từ", "", CostMode::ALL.iter().map(|u| (u.code(), u.label()))))
                        @if i.cost_mode == CostMode::Manual { (input(&ik("manual_cost"), &fmt_money(i.manual_cost), "Giá vốn một đơn vị tính").num().suffix(&format!("đ/{}", i.unit.short())).field()) }
                    }
                    @if has_spec {
                        div.bom-act-row { button data-act={ "mkdesc:" (id) } { (icons::wand()) "Viết lại quy cách theo cấu tạo" } }
                    }
                    @if let Some(cost) = &c.cost { div.noibo { (cost_table_of(cost, c.exploded.as_ref())) } }
                }
                @if has_spec {
                    section.bom-pane #bom-p-vatlieu data-bom-pane="vatlieu" role="tabpanel" aria-labelledby="bom-t-vatlieu" hidden {
                        (spec_materials("", &id.to_string(), s, b, Some(&i.colors), Some(id), x.q.status != Status::Draft))
                    }
                    section.bom-pane #bom-p-cautao data-bom-pane="cautao" role="tabpanel" aria-labelledby="bom-t-cautao" hidden {
                        (spec_structure("", &id.to_string(), s, b))
                    }
                }
            }
        }
    }
}

fn color_surface_meta(s: &str) -> (&'static str, &'static str, &'static str) {
    let s = s.trim();
    if s.eq_ignore_ascii_case("melamine") {
        ("melamine", "Melamine", "MEL")
    } else if s.eq_ignore_ascii_case("laminate") {
        ("laminate", "Laminate", "LAM")
    } else if s.eq_ignore_ascii_case("acrylic") {
        ("acrylic", "Acrylic", "ACR")
    } else if s.eq_ignore_ascii_case("veneer") {
        ("veneer", "Veneer", "VEN")
    } else {
        ("khac", "Khác", "KHÁC")
    }
}

fn valid_tex_hash(tex: &str) -> bool {
    tex.len() == 16 && tex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Nút mở hộp thoại chọn mã màu hãng (thay `<select>` hàng nghìn dòng, chuẩn CSP, hỗ trợ alias mã cũ).
fn color_select(k: &str, cur: &str, label: &str, book: &PriceBook, locked: bool) -> Html {
    let resolved = if cur.is_empty() { "" } else { book.resolve_color_id(cur) };
    let found = book.color(cur);
    let legacy_fallback = if found.is_none() && !cur.is_empty() {
        crate::scene::finish_name(cur)
    } else {
        None
    };

    let (title_text, sub_text, surf_badge, is_warn) = match (cur.is_empty(), found, legacy_fallback) {
        (true, _, _) => (
            "Theo ván mặc định".to_string(),
            if locked { String::new() } else { "Bấm để chọn mã màu hãng".to_string() },
            None,
            false,
        ),
        (false, Some(c), _) => {
            let (sc, sl, ss) = color_surface_meta(&c.surface);
            let mut parts: Vec<String> = vec![sl.to_string()];
            if c.price > 0 {
                parts.push(format!("{} đ", fmt_money(c.price)));
            }
            (c.display_name(), parts.join(" · "), Some((sc, ss)), false)
        }
        (false, None, Some(old_name)) => (
            old_name.to_string(),
            "⚠ không còn trong bảng giá".to_string(),
            None,
            true,
        ),
        (false, None, None) => (
            format!("⚠ không còn trong bảng giá ({cur})"),
            String::new(),
            None,
            true,
        ),
    };

    html! {
        div.f.cp-field data-color-pick="1" {
            span.cp-lbl { (label) }
            input type="hidden" id=(k) data-k=(k) value=(resolved);
            button.cp-trigger type="button" disabled[locked]
                data-cp-open=(k)
                data-cp-label=(label)
                aria-haspopup="dialog"
                aria-label={ (label) ": " (title_text) }
            {
                span.cp-sw aria-hidden="true" {
                    @if let Some(c) = found {
                        @if valid_tex_hash(&c.tex) {
                            img.cp-thumb src={ "/static/tex/" (c.tex) ".webp" } loading="lazy" decoding="async" width="24" height="24" alt="";
                        } @else {
                            (icons::color_swatch(&c.hex, &c.display_name()))
                        }
                    } @else if let Some(old_name) = legacy_fallback {
                        (icons::color_swatch(crate::scene::finish_hex(cur).unwrap_or("#d8d1c5"), old_name))
                    } @else {
                        (icons::color_swatch("#e6dfd4", &title_text))
                    }
                }
                span.cp-meta {
                    b.cp-name.lo[is_warn] { (title_text) }
                    @if !sub_text.is_empty() || surf_badge.is_some() {
                        small.cp-sub {
                            @if let Some((sc, ss)) = surf_badge {
                                span class={ "sbadge surf-" (sc) } { (ss) }
                                " "
                            }
                            (sub_text)
                        }
                    }
                }
                span.cp-chev aria-hidden="true" { (icons::chevron_down()) }
            }
        }
    }
}

/// Phần 1 của cấu tạo: Vật liệu ván, nẹp, mã màu hãng và kiểu cánh/tay nắm.
fn spec_materials(prefix: &str, id: &str, s: &Spec, b: &PriceBook, colors: Option<&[String; 2]>, item_id: Option<u32>, locked: bool) -> Html {
    let sk = |f: &str| format!("{prefix}spec.{id}.{f}");
    let boards = |none: Option<&'static str>| none.map(|n| ("", n)).into_iter().chain(b.boards.iter().map(|b| (b.id.as_str(), b.name.as_str()))).collect::<Vec<_>>();
    let edges = || b.edges.iter().map(|b| (b.id.as_str(), b.name.as_str()));
    let int = |f: &'static str, v: i64, label: &'static str| input(&sk(f), &if v == 0 { String::new() } else { v.to_string() }, label).num().hint("0").field();
    html! {
        div.grid2 {
            (select(&sk("shape"), s.shape.code(), "Kiểu cấu tạo", "", Shape::ALL.iter().map(|u| (u.code(), u.label()))))
            @if s.shape == Shape::Wall { (select(&sk("wall_style"), s.wall_style.code(), "Kiểu vách", "", WallStyle::ALL.iter().map(|u| (u.code(), u.label())))) }
            @if s.shape == Shape::Altar { (select(&sk("altar_style"), s.altar_style.code(), "Kiểu bàn thờ / tủ thờ", "", AltarStyle::ALL.iter().map(|u| (u.code(), u.label())))) }
            @if s.is_cabinet() || matches!(s.shape, Shape::Wall | Shape::Altar) { (select(&sk("carcass"), &s.carcass, if s.shape == Shape::Wall { "Ván cốt / hốc kệ" } else { "Ván thùng" }, "", boards(None))) }
            @if s.shape != Shape::Free { (select(&sk("front"), &s.front, if s.is_cabinet() { "Ván cánh" } else if s.shape == Shape::Altar { "Ván chính / mặt bàn thờ" } else { "Ván ốp chính" }, "", boards(s.is_cabinet().then_some("Không cánh (kệ hở)")))) }
            @if s.is_cabinet() || s.shape == Shape::Altar || (s.shape == Shape::Wall && matches!(s.wall_style, WallStyle::DividerCnc | WallStyle::LayeredNiche)) { (select(&sk("back"), &s.back, "Ván hậu", "", boards(Some("Không có hậu")))) }
            @if s.shape != Shape::Flat { (select(&sk("edge"), &s.edge, if s.is_cabinet() { "Nẹp thùng" } else { "Nẹp ván phụ" }, "", edges())) }
            @if s.shape != Shape::Free { (select(&sk("front_edge"), &s.front_edge, if s.is_cabinet() { "Nẹp cánh" } else { "Nẹp dán cạnh chính" }, "", edges())) }
        }
        @if let (Some(cols), Some(iid)) = (colors, item_id) {
            @if !b.colors.is_empty() {
                div.grid2 {
                    @if s.shape != Shape::Free && (!s.is_cabinet() || !s.front.is_empty()) {
                        (color_select(&format!("item.{iid}.color0"), &cols[0], if s.is_cabinet() { "Mã màu cánh / mặt ngoài" } else if s.shape == Shape::Altar { "Mã màu gỗ bàn thờ" } else { "Mã màu gỗ / mặt chính" }, b, locked))
                    }
                    @if s.is_cabinet() || s.shape == Shape::Free || (s.shape == Shape::Wall && s.wall_style.two_tone()) {
                        (color_select(&format!("item.{iid}.color1"), &cols[1], if s.shape == Shape::Wall { "Mã màu mảng nhấn (đá / nỉ / bê tông)" } else if s.is_cabinet() { "Mã màu thùng" } else { "Mã màu ván" }, b, locked))
                    }
                }
            }
        }
        @if (s.is_cabinet() && !s.front.is_empty()) || (s.shape == Shape::Altar && s.altar_style == AltarStyle::Cabinet) { div.grid2 {
            (select(&sk("style"), s.style.code(), "Kiểu cánh", "", DoorStyle::ALL.iter().map(|u| (u.code(), u.label()))))
            (select(&sk("pull"), s.pull.code(), "Kiểu tay nắm", "", Pull::ALL.iter().map(|u| (u.code(), u.label()))))
            @if !matches!(s.pull, Pull::None | Pull::Push) {
                (select(&sk("pull_pos"), s.pull_pos.code(), "Vị trí đặt tay nắm", "", PullPos::ALL.iter().map(|u| (u.code(), u.label()))))
            }
            @if s.shape == Shape::Corner { (select(&sk("plan"), s.plan.code(), "Mặt bằng tủ góc", "", CornerPlan::ALL.iter().map(|u| (u.code(), u.label())))) }
            @else if s.shape == Shape::Box { (int("recess", s.recess, "Nẹp viền tủ âm tường (0 = đặt nổi)")) }
        } }
    }
}

/// Phần 2 của cấu tạo: Chia khoang, hồi kết thúc, phụ kiện chuẩn, chi tiết ván thêm & phụ kiện gắn thêm.
fn spec_structure(prefix: &str, id: &str, s: &Spec, b: &PriceBook) -> Html {
    let sk = |f: &str| format!("{prefix}spec.{id}.{f}");
    let boards = |none: Option<&'static str>| none.map(|n| ("", n)).into_iter().chain(b.boards.iter().map(|b| (b.id.as_str(), b.name.as_str()))).collect::<Vec<_>>();
    let hws = |kind: HwKind| std::iter::once(("", "Không dùng")).chain(b.hardware.iter().filter(move |h| h.kind == kind).map(|h| (h.id.as_str(), h.name.as_str()))).collect::<Vec<_>>();
    let int = |f: &'static str, v: i64, label: &'static str| input(&sk(f), &if v == 0 { String::new() } else { v.to_string() }, label).num().hint("0").field();
    let auto = |f: &'static str, v: i64, label: &'static str| input(&sk(f), &if v == 0 { String::new() } else { v.to_string() }, label).num().hint("tự chia").field();
    html! {
        @if s.shape == Shape::Flat { div.grid2 { (auto("modules", s.modules, "Số tấm theo chiều dài")) } }
        @if s.shape == Shape::Wall {
            div.grid2 {
                (auto("modules", s.modules, "Số ô / nhịp / tầng đợt"))
                @if matches!(s.wall_style, WallStyle::Headboard | WallStyle::Wainscot | WallStyle::DividerCnc) {
                    (int("plinth", s.plinth, if s.wall_style == WallStyle::Headboard { "Cao mảng bọc nỉ (mm)" } else if s.wall_style == WallStyle::Wainscot { "Cao phào phân tầng (mm)" } else { "Cao bệ tủ (0 = kịch sàn)" }))
                }
            }
            div.checks { (check(&sk("led"), s.led, "Đèn LED hắt sáng vách")) }
            @if s.wall_style == WallStyle::DividerCnc && s.plinth >= 180 {
                div.grid2 {
                    (select(&sk("slide"), &s.slide, "Ray ngăn kéo bệ", "", hws(HwKind::Slide)))
                    (select(&sk("handle"), &s.handle, "Tay nắm bệ", "", hws(HwKind::Handle)))
                }
            }
        }
        @if s.shape == Shape::Altar {
            div.grid2 {
                @if s.altar_style == AltarStyle::Cabinet { (int("plinth", s.plinth, "Chân đế cao (mm)")) }
            }
            div.checks { (check(&sk("led"), s.led, "Kèm tấm chống ám khói trần CNC")) }
            @if matches!(s.altar_style, AltarStyle::Hanging | AltarStyle::Cabinet) {
                div.grid2 {
                    (select(&sk("slide"), &s.slide, "Ray ngăn kéo / khay rút", "", hws(HwKind::Slide)))
                    @if s.altar_style == AltarStyle::Cabinet {
                        (select(&sk("hinge"), &s.hinge, "Bản lề cánh tủ thờ", "", hws(HwKind::Hinge)))
                        (select(&sk("handle"), &s.handle, "Tay nắm tủ thờ", "", hws(HwKind::Handle)))
                    }
                }
            }
        }
        @if s.shape == Shape::Corner {
            div.grid3 {
                (auto("arm", s.arm, "Sâu thân tủ (mm)"))
                (int("shelves", s.shelves, "Số đợt"))
                (int("end_panels", s.end_panels, "Tấm che hồi"))
                (int("plinth", s.plinth, "Chân cao (mm)"))
                (auto("upper_h", s.upper_h, "Thùng kịch trần (mm)"))
            }
            p.mute { "Dài và Sâu là hai cạnh áp tường. Sâu thân tủ tính cả cánh, thường 600 cho tủ dưới và 350 cho tủ treo." }
            div.checks {
                (check(&sk("top_rails"), s.top_rails, "Nóc dùng thanh giằng (có mặt đá)"))
                (check(&sk("wall_mount"), s.wall_mount, "Tủ treo tường (tự tính bát treo)"))
            }
            div.grid2 {
                (select(&sk("hinge"), &s.hinge, "Bản lề góc", "", hws(HwKind::Hinge)))
                (select(&sk("handle"), &s.handle, "Tay nắm", "", hws(HwKind::Handle)))
                (select(&sk("leg"), &s.leg, "Chân tủ", "", hws(HwKind::Leg)))
            }
        }
        @if s.shape == Shape::Box {
            div.grid2 {
                (int("sliding", s.sliding, "Cánh lùa (0 = cánh mở)"))
                @if s.slides() {
                    (select(&sk("slider"), &s.slider, "Bộ cánh lùa", "", hws(HwKind::Slider)))
                    (select(&sk("track"), &s.track, "Ray cánh lùa", "", hws(HwKind::Track)))
                } @else {
                    @let cur_hood = s.cabins.iter().find(|c| !c.hood.is_none()).map(|c| c.hood).unwrap_or_default();
                    (select(&sk("hood"), cur_hood.code(), "Khoang máy hút mùi (tủ bếp trên)", "", crate::cabin::HoodStyle::ALL.iter().map(|u| (u.code(), u.label()))))
                    @let cur_dish = s.cabins.iter().find(|c| !c.dish.is_none()).map(|c| c.dish).unwrap_or_default();
                    (select(&sk("dish"), cur_dish.code(), "Khoang giá bát 2 tầng nâng hạ (tủ bếp trên)", "", crate::cabin::DishRack::ALL.iter().map(|u| (u.code(), u.label()))))
                }
            }
            @let custom = !s.cabins.is_empty();
            @if custom {
                p.mute { "Tủ chia khoang riêng, sửa ở mặt đứng trong Thiết kế 3D. Khoang không ghi số thì chia đều phần còn lại." }
                ol.cabins { @for c in &s.cabins { li { (cabin_text(c)) } } }
                div.bom-act-row { button data-act={ (prefix) "cabreset:" (id) } data-confirm="Bỏ cách chia khoang riêng, quay về khai theo số khoang?" { "Bỏ chia khoang riêng" } }
            }
            @for (e, side) in s.ends.iter().zip(["trái", "phải"]) { @if e.lead() > 0 {
                p.mute { "Đầu " (side) ": " @if e.blind > 0 { "góc khuất " (mm(e.blind)) " mm, " } "nẹp bù " (mm(e.filler)) " mm" }
            } }
            div.grid3 {
                @if custom {} @else {
                    (auto("modules", s.modules, "Số khoang"))
                    (int("drawer_modules", s.drawer_modules, "Khoang ngăn kéo"))
                    (int("drawers_per_module", s.drawers_per_module, "Ngăn kéo / khoang"))
                    (int("open_modules", s.open_modules, "Khoang hở"))
                    (auto("doors_per_module", s.doors_per_module, "Cánh / khoang"))
                    (int("shelves", s.shelves, "Đợt / khoang"))
                    (int("inner_drawers", s.inner_drawers, "Ngăn kéo âm"))
                }
                (int("plinth", s.plinth, "Chân cao (mm)"))
                (auto("upper_h", s.upper_h, "Thùng kịch trần (mm)"))
            }
            div.grid2 {
                (select(&sk("end_l"), s.ends[0].finish.code(), "Hồi đầu trái", "", crate::cabin::EndFinish::ALL.iter().map(|u| (u.code(), u.label()))))
                (select(&sk("end_r"), s.ends[1].finish.code(), "Hồi đầu phải", "", crate::cabin::EndFinish::ALL.iter().map(|u| (u.code(), u.label()))))
            }
            div.checks {
                @if s.ends[0].finish == crate::cabin::EndFinish::Clad { (check(&sk("end_l_wide"), s.ends[0].use_wide_edge(), "Đầu trái chập ván đôi dán nẹp lớn 45mm")) }
                @if s.ends[1].finish == crate::cabin::EndFinish::Clad { (check(&sk("end_r_wide"), s.ends[1].use_wide_edge(), "Đầu phải chập ván đôi dán nẹp lớn 45mm")) }
                (check(&sk("top_rails"), s.top_rails, "Nóc dùng thanh giằng (có mặt đá)"))
                (check(&sk("band_all"), s.band_all, "Dán cạnh 4 mặt cả thùng"))
                (check(&sk("wall_mount"), s.wall_mount, "Tủ treo tường (tự tính bát treo)"))
                (check(&sk("led"), s.led, "Đèn LED thanh trong tủ"))
            }
            div.grid2 {
                (select(&sk("hinge"), &s.hinge, "Bản lề", "", hws(HwKind::Hinge)))
                (select(&sk("slide"), &s.slide, "Ray ngăn kéo", "", hws(HwKind::Slide)))
                (select(&sk("handle"), &s.handle, "Tay nắm", "", hws(HwKind::Handle)))
                (select(&sk("leg"), &s.leg, "Chân tủ", "", hws(HwKind::Leg)))
            }
        }
        h4 { @if s.shape == Shape::Free { "Chi tiết ván" } @else { "Chi tiết ván thêm" } }
        @if !s.parts.is_empty() {
            div.scroll { table.parts {
                thead { tr { th { "Tên" } th { "Ván" } th.r { "Dài (vân)" } th.r { "Rộng" } th.r { "SL" } th.r { "Dán cạnh dài" } th.r { "Dán cạnh ngắn" } th {} } }
                tbody { @for (n, p) in s.parts.iter().enumerate() {
                    @let pk = |f: &str| format!("{prefix}part.{id}.{n}.{f}");
                    tr {
                        td { (input(&pk("name"), &p.name, "Tên chi tiết").bare()) }
                        td { (select_bare(&pk("board"), &p.board, "Ván", boards(None))) }
                        td { (input(&pk("l"), &mm(p.l), "Dài theo vân").num().bare()) }
                        td { (input(&pk("w"), &mm(p.w), "Rộng").num().bare()) }
                        td { (input(&pk("qty"), &p.qty.to_string(), "Số lượng").num().bare()) }
                        td { (input(&pk("edge_l"), &p.edge_l.to_string(), "Số cạnh dài dán nẹp (0–2)").num().bare()) }
                        td { (input(&pk("edge_w"), &p.edge_w.to_string(), "Số cạnh ngắn dán nẹp (0–2)").num().bare()) }
                        td { button.icon-btn.sm.danger data-act={ (prefix) "partdel:" (id) ":" (n) } aria-label="Xoá chi tiết" title="Xoá" { (icons::trash()) } }
                    }
                } }
            } }
        }
        button data-act={ (prefix) "partadd:" (id) } { (icons::plus()) "Thêm chi tiết ván" }
        h4 { "Phụ kiện thêm" }
        div.extras {
            @for (n, e) in s.extras.iter().enumerate() {
                div.extra {
                    span { (b.hw(&e.hw).map_or("⚠ không còn trong bảng giá", |h| h.name.as_str())) }
                    (input(&format!("{prefix}hw.{id}.{n}"), &e.qty.to_string(), "Số lượng phụ kiện").num().bare())
                    small { (b.hw(&e.hw).map_or("", |h| h.unit.as_str())) }
                    button.icon-btn.sm.danger data-act={ (prefix) "hwdel:" (id) ":" (n) } aria-label="Xoá phụ kiện" title="Xoá" { (icons::trash()) }
                }
            }
            select data-act-select={ (prefix) "hwadd:" (id) ":" } aria-label="Thêm phụ kiện" id={ (prefix) "hwadd" (id) } {
                option value="" { "+ Thêm phụ kiện…" }
                @for h in &b.hardware { option value=(h.id) { (h.name) " — " (fmt_money(h.price)) "/" (h.unit) } }
            }
        }
    }
}

/// Khung chỉnh cấu tạo đầy đủ (dùng cho Bảng giá sản phẩm mẫu).
pub fn spec_editor(prefix: &str, id: &str, s: &Spec, b: &PriceBook, colors: Option<&[String; 2]>, item_id: Option<u32>) -> Html {
    html! {
        (spec_materials(prefix, id, s, b, colors, item_id, false))
        (spec_structure(prefix, id, s, b))
    }
}

/// Tóm tắt một khoang cho trang báo giá.
fn cabin_text(c: &crate::cabin::Cabin) -> String {
    let zones = |z: &[crate::cabin::Zone]| z.iter().map(|z| {
        let size = if z.h > 0 { format!(" cao {}", mm(z.h)) } else { String::new() };
        format!("{}{}{size}", if z.n > 1 { format!("{} ", z.n) } else { String::new() }, z.kind.label())
    }).collect::<Vec<_>>().join(", ");
    let body = if c.void {
        "khoang trống chờ thiết bị".into()
    } else if !c.hood.is_none() {
        format!("khoang máy hút mùi ({})", c.hood.label())
    } else if !c.dish.is_none() {
        format!("khoang giá bát 2 tầng ({})", c.dish.short())
    } else {
        zones(&c.zones)
    };
    let up = if c.up.is_empty() { String::new() } else { format!("; tầng kịch trần: {}", zones(&c.up)) };
    format!("{}{body}{up}", if c.w > 0 { format!("{} mm: ", mm(c.w)) } else { String::new() })
}

pub fn cost_table_of(cost: &Cost, exploded: Option<&Exploded>) -> Html {
    html! {
        h3 { "Giá vốn một chiếc" }
        div.khoan-von {
            @for (g, sum) in cost_groups(cost) {
                @if cost.lines.iter().any(|l| l.group == g) { details {
                    summary { span { (g) } b { (fmt_money(sum)) } }
                    table.cost { @for l in cost.lines.iter().filter(|l| l.group == g) { tr { td { (l.label) small { (l.detail) } } td.r { (fmt_money(l.amount)) } } } }
                } } @else { p { span { (g) } b { (fmt_money(sum)) } } }
            }
            p.von { span { "Giá vốn" } b { (fmt_money(cost.total)) } }
        }
        @if let Some(x) = exploded {
            details {
                summary { "Danh sách chi tiết (" (x.parts.iter().map(|p| p.qty).sum::<i64>()) " tấm)" }
                table.cost { @for p in &x.parts { tr { td { (p.name) } td.r { (p.l) " × " (p.w) } td.r { "×" (p.qty) } } } }
            }
        }
    }
}

fn summary(x: &Ctx) -> Html {
    let (q, c, r) = (x.q, x.c, &x.q.book.rates);
    let disc = match q.discount {
        Discount::Percent(p) if p.is_zero() => String::new(),
        Discount::Percent(p) => format!("{}%", fmt_dec(p)),
        Discount::Amount(0) => String::new(),
        Discount::Amount(a) => fmt_money(a),
    };
    let cur = q.vat.map_or("khong".into(), |v| v.normalize().to_string());
    let mut rates: Vec<Decimal> = vec![x.set.vat_reduced, x.set.vat_standard, Decimal::ZERO];
    rates.extend(q.vat);
    rates.sort();
    rates.dedup();
    let vats: Vec<(String, String)> = std::iter::once(("khong".to_string(), "Chưa gồm VAT".to_string()))
        .chain(rates.iter().map(|v| (v.normalize().to_string(), format!("VAT {}%", fmt_dec(*v)))))
        .collect();
    let low = c.margin().is_some_and(|m| m < r.min_margin_pct);
    html! {
        aside.sum {
            section.card {
                h2 { (icons::quote()) "Tổng hợp" }
                dl {
                    dt { "Cộng hạng mục" } dd { (fmt_money(c.subtotal)) }
                    dt { label for="discount" { "Giảm giá" } } dd { (input("discount", &disc, "Giảm giá").num().hint("5% hoặc 2tr").bare()) }
                    @if c.discount > 0 { dt {} dd { "−" (fmt_money(c.discount)) } dt { "Sau giảm giá" } dd { (fmt_money(c.before_vat)) } }
                    dt { (select_bare("vat", &cur, "Thuế GTGT", vats.iter().map(|(a, b)| (a.as_str(), b.as_str())))) } dd { @if q.vat.is_some() { (fmt_money(c.vat)) } @else { "—" } }
                }
                div.total { span { "Tổng cộng" } b { (fmt_money(c.total)) " đ" } }
                p.words { (money_in_words(c.total)) }
            }
            section.card.profit-card.noibo {
                h2 { (icons::trending()) "Xưởng lãi bao nhiêu" }
                dl {
                    dt { "Giá báo (chưa thuế)" } dd { (fmt_money(c.before_vat)) }
                    dt.von { "Giá vốn" } dd.von { "−" (fmt_money(c.cost)) }
                }
                @if let (Some(p), Some(m)) = (c.profit(), c.margin()) {
                    div.total.lo[low] { span { "Lãi " (fmt_dec(m)) "%" } b { (fmt_money(p)) " đ" } }
                }
                @if let Some((est, buy)) = x.sheet_compare {
                    @if buy > 0 {
                        div.sheet-cmp {
                            "Tiền ván dự tính: " b { (fmt_money(est)) " đ" } " · Mua nguyên tấm: " b { (fmt_money(buy)) " đ" } ". "
                            @if buy > est {
                                span.lo { "Chênh +" (fmt_money(buy - est)) " đ do mua chẵn tấm (" a href={ "/bao-gia/" (q.id) "/san-xuat" } { "xem sơ đồ cắt" } ")." }
                            } @else {
                                a href={ "/bao-gia/" (q.id) "/san-xuat" } { "Xem sơ đồ cắt" }
                            }
                        }
                    }
                }
                p.mute.nho { "Khách không thấy phần này trên bản in và Excel." }
                @if c.without_cost > 0 { p.lo.nho { (c.without_cost) " hạng mục chưa có giá vốn nên chưa kết luận được lãi." } }
                details {
                    summary { "Thiết lập riêng cho báo giá này" }
                    details { summary { "Lợi nhuận" } (profit_form(r)) }
                    details { summary { "Nhân công & hao hụt" } (cost_form(r)) }
                    details { summary { "Kiểu cánh & phay" } (craft_form(&q.book.craft)) }
                    details { summary { "Liên kết & khoan" } (join_form(&q.book.join)) }
                }
            }
        }
    }
}

/// Từ giá vốn ra giá báo.
pub fn profit_form(r: &Rates) -> Html {
    let p = |k: &'static str, v: Decimal, l: &'static str| input(&format!("rate.{k}"), &fmt_dec(v), l).num().suffix("%").field();
    let sample = ceil_to(sell_price(Decimal::from(1_000_000), r.profit_pct, r.profit_mode), r.price_round);
    html! {
        div.rates {
            (p("profit_pct", r.profit_pct, "Lợi nhuận muốn có"))
            (select("rate.profit_mode", r.profit_mode.code(), "Tính phần trăm", "", ProfitMode::ALL.iter().map(|u| (u.code(), u.label()))))
            (p("min_margin_pct", r.min_margin_pct, "Báo đỏ khi lãi dưới"))
            (input("rate.price_round", &fmt_money(r.price_round), "Làm tròn giá báo lên").num().suffix("đ").field())
            (select("rate.qty_dp", &r.qty_dp.to_string(), "Số lẻ khối lượng", "", [("2", "2 số lẻ (3,60)"), ("3", "3 số lẻ (3,600)")]))
        }
        p.mute { "Ví dụ với mức này:" } (flow(1_000_000, r.profit_pct, sample, "cái"))
    }
}

/// Các khoản giá vốn ngoài vật tư.
pub fn cost_form(r: &Rates) -> Html {
    let p = |k: &'static str, v: Decimal, l: &'static str| input(&format!("rate.{k}"), &fmt_dec(v), l).num().suffix("%").field();
    let m = |k: &'static str, v: i64, l: &'static str, u: &'static str| input(&format!("rate.{k}"), &fmt_money(v), l).num().suffix(u).field();
    html! {
        h3 { "Nhân công" }
        div.rates {
            (m("labor_per_m2", r.labor_per_m2, "Cắt, khoan, lắp ráp", "đ/m²"))
            (m("edging_per_m", r.edging_per_m, "Dán cạnh", "đ/m"))
            (m("install_per_m2", r.install_per_m2, "Lắp đặt tại công trình", "đ/m²"))
        }
        h3 { "Hao hụt" }
        div.rates {
            (p("waste_pct", r.waste_pct, "Ván"))
            (p("edge_waste_pct", r.edge_waste_pct, "Nẹp"))
        }
        h3 { "Chi phí khác" }
        div.rates {
            (m("aux_per_m2", r.aux_per_m2, "Vật tư phụ (keo, vít)", "đ/m²"))
            (p("overhead_pct", r.overhead_pct, "Chi phí chung (xưởng, quản lý)"))
        }
        h3 { "Xếp tấm khi cắt" }
        div.rates {
            (m("kerf", r.kerf, "Mạch cưa", "mm"))
            (m("trim", r.trim, "Xén mép tấm", "mm"))
        }
    }
}

pub fn craft_form(c: &Craft) -> Html {
    html! {
        div.rates {
            (input("craft.cnc", &fmt_money(c.cnc_per_m), "Phay khoét, bo cong CNC").num().suffix("đ/m").field())
            @for s in DoorStyle::ALL.iter().filter(|s| **s != DoorStyle::Flat) { (input(&format!("craft.{}", s.code()), &fmt_money(c.door(*s)), s.label()).num().suffix("đ/m²").field()) }
        }
        p.mute { "Phụ thu tính trên diện tích cánh, đã gồm phay và hoàn thiện lại bề mặt; chưa gồm kính, gương, mây, tay nắm." }
    }
}

pub fn join_form(j: &Joinery) -> Html {
    let n = |k: &'static str, v: i64, l: &'static str| input(&format!("join.{k}"), &v.to_string(), l).num().suffix("mm").field();
    let t = |k: &'static str, v: i64, l: &'static str| input(&format!("join.{k}"), &fmt_dec(Decimal::new(v, 1)), l).num().suffix("mm").field();
    html! {
        div.rates {
            (select("join.kind", j.kind.code(), "Cách ghép tấm", "", JoinKind::ALL.iter().map(|k| (k.code(), k.label()))))
            (select("join.back", j.back.code(), "Hậu tủ", "", BackMode::ALL.iter().map(|k| (k.code(), k.label()))))
            @if j.kind == JoinKind::Cam { (n("cam_b", j.cam_b, "Tâm ốc cam cách cạnh")) }
            (n("margin", j.margin, "Liên kết đầu cách mép"))
            (n("pitch", j.pitch, "Khoảng cách tối đa"))
            @if j.back == BackMode::Groove { (n("groove_in", j.groove_in, "Rãnh cách lưng tủ")) (n("groove_d", j.groove_d, "Rãnh sâu")) }
            (t("cup", j.cup, "Tâm chén bản lề cách cạnh cánh"))
            (select("join.cup_screws", j.cup_screws.code(), "Lỗ vít chén bản lề", "", CupScrews::ALL.iter().map(|k| (k.code(), k.label()))))
            (t("pilot", j.pilot, "Lỗ mồi đế bản lề, ray: Φ"))
            (n("pilot_d", j.pilot_d, "Lỗ mồi sâu"))
            (input("join.shelf_adj", &j.shelf_adj.to_string(), "Nấc chỉnh đợt mỗi phía").num().suffix("× 32 mm").field())
            (n("handle_cc", j.handle_cc, "Hai lỗ tay nắm cách nhau (0 = không khoan)"))
            (t("premill", j.premill, "Máy dán cạnh phay bớt mỗi cạnh"))
        }
        (check("join.count", j.count, "Tính ốc, chốt, vít thật vào giá vốn"))
        p.mute { @if j.count { "Đang cộng số ốc, chốt đếm từ bản vẽ vào giá vốn. “Vật tư phụ” chỉ nên còn keo, vít vặt, silicon." }
            @else { "Đang tắt: ốc, chốt nằm chung trong “Vật tư phụ”. Khi bật, hãy giảm định mức “Vật tư phụ” để không tính hai lần." } }
    }
}

pub fn payments_form(list: &[Payment], amounts: Option<&[i64]>) -> Html {
    let sum: Decimal = list.iter().map(|p| p.pct).sum();
    html! {
        div.pays {
            @for (n, p) in list.iter().enumerate() {
                div.pay {
                    b { "Đợt " (n + 1) }
                    (input(&format!("pay.{n}.label"), &p.label, "Nội dung đợt").bare())
                    span.box { (input(&format!("pay.{n}.pct"), &fmt_dec(p.pct), "Tỷ lệ").num().bare()) i { "%" } }
                    @if let Some(a) = amounts { span.r { (fmt_money(a[n])) } }
                    button.icon-btn.sm.danger data-act={ "paydel:" (n) } aria-label="Xoá đợt" title="Xoá" { (icons::trash()) }
                }
            }
            button data-act="payadd" { (icons::plus()) "Thêm đợt" }
            @if !list.is_empty() && sum != Decimal::ONE_HUNDRED { p.lo { "Tổng các đợt đang là " (fmt_dec(sum)) "%, cần đúng 100%." } }
        }
    }
}

fn terms_card(q: &Quote, c: &QuoteCalc) -> Html {
    html! {
        section.card {
            h2 { (icons::check_circle()) "Thanh toán và điều khoản" }
            (payments_form(&q.payments, Some(&c.payments)))
            (area("terms", &q.terms, "Điều khoản, ghi chú (mỗi dòng một ý)", 5, ""))
        }
    }
}

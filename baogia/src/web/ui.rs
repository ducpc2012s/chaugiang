//! Khung trang Icon-first (thanh rail dọc 56px + thanh trạng thái Excel) và các ô nhập dùng chung.

use super::icons;
use crate::{calc::Cost, money::fmt_money};
use maud::{DOCTYPE, Html, html};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Quotes,
    Design,
    Library,
    Settings,
    None,
}

pub fn page(title: &str, tab: Tab, body: Html) -> Html {
    page_with(title, tab, body, None)
}

/// Gợi ý ngắn ở thanh trạng thái cuối trang, phù hợp đúng ngữ cảnh từng màn hình.
fn status_hint(tab: Tab, title: &str) -> &'static str {
    match tab {
        Tab::Settings => "Thay đổi được tự động lưu tức thì · Dữ liệu lưu cục bộ trên máy",
        Tab::Design => "Kéo thả mẫu vào phòng · Chuột phải để tuỳ chỉnh · Tự động lưu",
        Tab::Library => "↑↓ chuyển dòng · Enter xác nhận · Để trống Giá báo để tự tính theo giá vốn + lãi",
        Tab::Quotes if title == "Báo giá" => "Bấm thẻ thống kê để lọc nhanh · Gõ tên khách, SĐT hoặc số báo giá để tìm",
        Tab::Quotes if title.starts_with("Vật tư") => "Bấm chi tiết trên sơ đồ hoặc dòng bảng cắt để đối chiếu · Phóng to để xem kích thước xưởng",
        Tab::Quotes if title.starts_with("Bản vẽ") => "Chọn từng tủ ở thanh trên để xem gọn · Bấm Xem tất cả khi cần in trọn bộ",
        Tab::Quotes => "↑↓ chuyển dòng · Enter xác nhận · Tab sang cột · Chuột phải mở menu · Esc đóng bảng chi tiết",
        Tab::None => "",
    }
}

/// `module`: trang có giao diện vẽ riêng nạp thêm một mô-đun JavaScript.
pub fn page_with(title: &str, tab: Tab, body: Html, module: Option<&str>) -> Html {
    let on = |t| if t == tab { Some("page") } else { None };
    let has_shell = tab != Tab::None;
    let hint = status_hint(tab, title);
    html! {
        (DOCTYPE)
        html lang="vi" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) " · Báo giá Châu Giang" }
                link rel="icon" href="/static/favicon.svg";
                link rel="stylesheet" href="/static/app.css";
                script src="/static/early.js" {}
                script src="/static/app.js" defer {}
                @if let Some(m) = module { link rel="stylesheet" href="/static/design.css"; script type="module" src=(m) {} }
            }
            body.has-rail[has_shell] {
                @if has_shell {
                    a.skip-link.visually-hidden href="#app" { "Chuyển tới nội dung chính" }
                    header.rail.top {
                        a.brand href="/" title="Báo giá Châu Giang" aria-label="Báo giá Châu Giang" {
                            img src="/static/favicon.svg" alt="" width="30" height="30";
                        }
                        nav aria-label="Chính" {
                            a href="/" aria-current=[on(Tab::Quotes)] title="Danh sách báo giá" {
                                (icons::quote()) span.nav-t { "Báo giá" }
                            }
                            a href="/thiet-ke" aria-current=[on(Tab::Design)] title="Thiết kế nội thất 3D" {
                                (icons::cube()) span.nav-t { "3D" }
                            }
                            a href="/bang-gia" aria-current=[on(Tab::Library)] title="Bảng giá vật tư & sản phẩm" {
                                (icons::pricebook()) span.nav-t { "Bảng giá" }
                            }
                            a href="/cai-dat" aria-current=[on(Tab::Settings)] title="Cài đặt xưởng & hệ thống" {
                                (icons::settings()) span.nav-t { "Cài đặt" }
                            }
                        }
                        div.rail-foot {
                            (cost_toggle_icon())
                        }
                    }
                }
                main #app tabindex="-1" { (body) }
                @if has_shell {
                    footer.statusbar.noprint {
                        span.sb-left {
                            b { "Châu Giang" }
                            span.sb-sep { "·" }
                            span.sb-hint { (hint) }
                        }
                        span.sb-right {
                            span #upd-slot {}
                            span #saved role="status" {}
                        }
                    }
                }
                div #toast role="alert" hidden {}
            }
        }
    }
}

/// Ô nhập một dòng. `num` = căn phải, bàn phím số.
pub struct Input<'a> {
    pub k: &'a str,
    pub v: &'a str,
    pub label: &'a str,
    pub class: &'a str,
    pub hint: &'a str,
    pub suffix: &'a str,
    pub num: bool,
    pub list: Option<&'a str>,
}

pub fn input<'a>(k: &'a str, v: &'a str, label: &'a str) -> Input<'a> {
    Input { k, v, label, class: "", hint: "", suffix: "", num: false, list: None }
}

impl<'a> Input<'a> {
    pub fn num(mut self) -> Self {
        self.num = true;
        self
    }
    pub fn class(mut self, c: &'a str) -> Self {
        self.class = c;
        self
    }
    pub fn hint(mut self, c: &'a str) -> Self {
        self.hint = c;
        self
    }
    pub fn suffix(mut self, c: &'a str) -> Self {
        self.suffix = c;
        self
    }
    pub fn list(mut self, c: &'a str) -> Self {
        self.list = Some(c);
        self
    }
    /// Chỉ ô nhập, nhãn để cho trình đọc màn hình (dùng trong bảng tính).
    pub fn bare(self) -> Html {
        html! {
            input.num[self.num] id=(self.k) data-k=(self.k) value=(self.v) placeholder=(self.hint) aria-label=(self.label)
                inputmode=[self.num.then_some("decimal")] list=[self.list] autocomplete="off";
        }
    }
    pub fn field(self) -> Html {
        html! {
            label.f.(self.class) {
                span { (self.label) }
                span.box {
                    input.num[self.num] id=(self.k) data-k=(self.k) value=(self.v) placeholder=(self.hint)
                        inputmode=[self.num.then_some("decimal")] list=[self.list] autocomplete="off";
                    @if !self.suffix.is_empty() { i { (self.suffix) } }
                }
            }
        }
    }
}

pub fn area(k: &str, v: &str, label: &str, rows: u8, class: &str) -> Html {
    html! { label.f.(class) { span { (label) } textarea id=(k) data-k=(k) rows=(rows) { (v) } } }
}

pub fn date(k: &str, v: chrono::NaiveDate, label: &str) -> Html {
    html! { label.f { span { (label) } input type="date" id=(k) data-k=(k) value=(v) required; } }
}

/// Ô chọn trần từ danh sách (mã, nhãn).
pub fn select_bare<'a>(k: &str, cur: &str, label: &str, opts: impl IntoIterator<Item = (&'a str, &'a str)>) -> Html {
    let opts: Vec<_> = opts.into_iter().collect();
    let known = opts.iter().any(|(c, _)| *c == cur);
    html! {
        select id=(k) data-k=(k) aria-label=(label) {
            // Vật tư đã bị xoá: hiện rõ thay vì âm thầm nhảy sang dòng đầu.
            @if !known { option value=(cur) selected { "⚠ không còn trong bảng giá" } }
            @for (code, text) in opts { option value=(code) selected[code == cur] { (text) } }
        }
    }
}

pub fn select<'a>(k: &str, cur: &str, label: &str, class: &str, opts: impl IntoIterator<Item = (&'a str, &'a str)>) -> Html {
    html! { label.f.(class) { span { (label) } (select_bare(k, cur, label, opts)) } }
}

pub fn check(k: &str, on: bool, label: &str) -> Html {
    html! { label.chk { input type="checkbox" id=(k) data-k=(k) checked[on]; span { (label) } } }
}

pub fn vn_date(d: chrono::NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// Số nguyên có dấu chấm nghìn; 0 thì để trống.
pub fn mm(v: i64) -> String {
    if v == 0 { String::new() } else { fmt_money(v) }
}

/// Nút che giá vốn và lãi trên thanh rail (hiện trên mọi màn hình, kể cả 3D).
pub fn cost_toggle_icon() -> Html {
    html! {
        button.icon-btn.cost-btn type="button" data-toggle="an-gia-von" title="Ẩn / hiện giá vốn khi ngồi cạnh khách" aria-label="Ẩn hoặc hiện giá vốn" data-tip="Ẩn/hiện giá vốn khi ngồi cạnh khách" {
            span.khi-hien { (icons::eye()) span.nav-t { "Giá vốn" } }
            span.khi-an { (icons::eye_off()) span.nav-t { "Khách xem" } }
        }
    }
}

/// Giá vốn → lợi nhuận → giá báo tự tính, cho một đơn vị.
pub fn flow(cost: i64, profit: rust_decimal::Decimal, auto: i64, unit: &str) -> Html {
    html! { p.phep { span.von { "Giá vốn " b { (fmt_money(cost)) } } span { "+ lợi nhuận " b { (crate::money::fmt_dec(profit)) "%" } } span.bao { "= giá báo tự tính " b { (fmt_money(auto)) } " đ/" (unit) } } }
}

/// Giá vốn gộp theo nhóm: vật liệu, phụ kiện, nhân công, chi phí chung.
pub fn cost_groups(c: &Cost) -> Vec<(&'static str, i64)> {
    let mut out: Vec<(&'static str, i64)> = Vec::new();
    for l in &c.lines {
        match out.iter_mut().find(|g| g.0 == l.group) {
            Some(g) => g.1 += l.amount,
            None => out.push((l.group, l.amount)),
        }
    }
    if c.overhead > 0 {
        out.push(("Chi phí chung", c.overhead));
    }
    out
}

//! Bảng giá, đi theo đúng dòng tiền: giá vốn → lợi nhuận → giá báo.
//! Cả phần mềm chỉ dùng hai tên: “giá vốn” (xưởng bỏ ra) và “giá báo” (khách trả).

use super::{Group, editor::{cost_form, craft_form, join_form, profit_form}, ui::*};
use crate::{calc::*, edit::item_from, model::*, money::*};
use maud::{Html, html};

const COST_TABS: [(&str, &str); 5] = [("van", "Ván"), ("nep", "Nẹp"), ("phu-kien", "Phụ kiện"), ("dinh-muc", "Nhân công & hao hụt"), ("kieu-canh", "Kiểu cánh & phay")];

pub fn library(l: &Library, tab: &str, g: &Group) -> Html {
    if tab == "lien-ket" {
        return joinery(l);
    }
    let r = &l.book.rates;
    let cost = COST_TABS.iter().any(|(k, _)| *k == tab);
    let on = |x: bool| x.then_some("page");
    let body = html! {
        div.bar { h1 { "Bảng giá" } (cost_toggle()) }
        nav.buoc aria-label="Các phần của bảng giá" {
            a.von.noibo href="/bang-gia?nhom=van" aria-current=[on(cost)] { b { "Giá vốn" } span { "Xưởng bỏ ra: vật tư, nhân công" } }
            a.lai.noibo href="/bang-gia?nhom=loi-nhuan" aria-current=[on(tab == "loi-nhuan")] { b { "+ Lợi nhuận " (fmt_dec(r.profit_pct)) "%" } span { "Mức lãi xưởng muốn có" } }
            a.bao href="/bang-gia?nhom=san-pham" aria-current=[on(tab == "san-pham")] { b { i.noibo { "= " } "Giá báo" } span { "Khách trả: " (l.products.len()) " sản phẩm mẫu" } }
        }
        @if cost { nav.tabs.noibo aria-label="Các khoản giá vốn" { @for (k, t) in COST_TABS { a href={ "/bang-gia?nhom=" (k) } aria-current=[on(k == tab)] { (t) } } } }
        section.card.noibo[tab != "san-pham"] id={ "lib-" (tab) } { @match tab {
            "van" => (boards(l)),
            "nep" => (edges(l)),
            "phu-kien" => (hardware(l)),
            "dinh-muc" => (cost_form(r)),
            "kieu-canh" => { (craft_form(&l.book.craft)) p.mute { "Số ban đầu là số mẫu. Hãy thay bằng giá xưởng hoặc giá đơn vị gia công của bạn." } },
            "loi-nhuan" => (profit_form(r)),
            _ => (products(l, g)),
        } }
        @if tab != "san-pham" { p.empty.khi-an { "Giá vốn đang được ẩn. Bấm “Hiện giá vốn” để xem phần này." } }
        p.mute.foot { "Thay đổi ở đây dùng cho báo giá lập mới. Báo giá đã lập giữ giá cũ cho đến khi bạn bấm “Cập nhật giá vốn” trong báo giá đó." }
    };
    page("Bảng giá", Tab::Library, body)
}

/// Quy cách ghép và khoan: không phải giá nên nằm ở phần Cài đặt.
fn joinery(l: &Library) -> Html {
    page("Liên kết & khoan", Tab::Settings, html! {
        div.bar { div.titled { a.btn href="/cai-dat" { "← Cài đặt" } h1 { "Liên kết & khoan" } } }
        section.card #lib-lien-ket {
            p { "Cách xưởng ghép tủ và khoan lỗ, dùng để dựng bản vẽ sản xuất và đếm ốc, chốt. Đây là mặc định cho báo giá mới; mỗi báo giá chỉnh riêng được." }
            (join_form(&l.book.join))
            div.note { "Trước khi khoan hàng loạt, hãy đối chiếu với dưỡng của đúng loại ốc cam, bản lề, ray xưởng đang dùng rồi cắt thử một tủ." }
        }
    })
}

/// Hàng công cụ của một bảng: thêm dòng, và đổi giá đồng loạt cất trong menu.
fn tools(kind: &str, add: &str, what: &str, left: Html) -> Html {
    html! {
        div.libtools {
            (left)
            div.actions {
                button.primary data-act={ "add:" (kind) } { "+ " (add) }
                details.menu { summary aria-label="Thao tác khác" { "⋯" } div.bulk {
                    label for={ "bulk-" (kind) } { "Tăng / giảm mọi " (what) }
                    span.box { input.num id={ "bulk-" (kind) } placeholder="5 hoặc -3"; i { "%" } }
                    button data-act={ "bulk:" (kind) ":" } data-from={ "bulk-" (kind) } data-confirm={ "Đổi toàn bộ " (what) " trong bảng này?" } { "Áp dụng" }
                } }
            }
        }
    }
}

fn del(kind: &str, id: &str, name: &str) -> Html {
    html! { button.link.xoa data-act={ "del:" (kind) ":" (id) } data-confirm={ "Xoá “" (name) "” khỏi bảng giá?" } aria-label={ "Xoá " (name) } title="Xoá" { "✕" } }
}

fn boards(l: &Library) -> Html {
    html! {
        (tools("board", "Thêm loại ván", "giá nhập ván", html! { p.mute { "Giá xưởng mua vào. Giá vốn từng sản phẩm tự tính lại theo giá này." } }))
        div.scroll { table.edit {
            thead { tr { th { "Tên ván" } th.r.von { "Giá nhập (đ)" } th { "Mua theo" } th.r { "Quy ra đ/m²" } th.r { "Dày (mm)" } th.r { "Dài tấm" } th.r { "Rộng tấm" } th.c title="Ván có vân thì không xoay khi cắt" { "Có vân" } th {} } }
            tbody { @for b in &l.book.boards {
                @let k = |f: &str| format!("board.{}.{f}", b.id);
                tr {
                    td.name { (input(&k("name"), &b.name, "Tên ván").bare()) }
                    td.gia { (input(&k("price"), &fmt_money(b.price), "Giá nhập").num().bare()) }
                    td { (select_bare(&k("by_area"), if b.by_area { "1" } else { "0" }, "Mua theo", [("0", "tấm"), ("1", "m²")])) }
                    td.r.mute { (fmt_money(if b.by_area { b.price } else { to_vnd(rust_decimal::Decimal::from(b.price) / m2(b.sheet_l * b.sheet_w)) })) }
                    td { (input(&k("thickness"), &b.thickness.to_string(), "Độ dày").num().bare()) }
                    td { (input(&k("sheet_l"), &b.sheet_l.to_string(), "Dài tấm").num().bare()) }
                    td { (input(&k("sheet_w"), &b.sheet_w.to_string(), "Rộng tấm").num().bare()) }
                    td.c { input type="checkbox" id=(k("grain")) data-k=(k("grain")) checked[b.grain] aria-label="Có vân, không xoay khi cắt"; }
                    td { (del("board", &b.id, &b.name)) }
                }
            } }
        } }
    }
}

fn edges(l: &Library) -> Html {
    html! {
        (tools("edge", "Thêm loại nẹp", "giá nhập nẹp", html! { p.mute { "Giá xưởng mua vào, tính theo mét dài." } }))
        div.scroll { table.edit.gon {
            thead { tr { th { "Tên nẹp" } th.r { "Dày (mm)" } th.r.von { "Giá nhập (đ/m)" } th {} } }
            tbody { @for b in &l.book.edges { tr {
                td.name { (input(&format!("edge.{}.name", b.id), &b.name, "Tên nẹp").bare()) }
                td { (input(&format!("edge.{}.thick", b.id), &fmt_dec(rust_decimal::Decimal::new(b.thick, 1)), "Độ dày nẹp, trừ vào khổ cắt").num().bare()) }
                td.gia { (input(&format!("edge.{}.price", b.id), &fmt_money(b.price), "Giá nhập mỗi mét").num().bare()) }
                td { (del("edge", &b.id, &b.name)) }
            } } }
        } }
    }
}

fn hardware(l: &Library) -> Html {
    html! {
        (tools("hwd", "Thêm phụ kiện", "giá nhập phụ kiện", html! { p.mute { "Giá xưởng mua vào." } }))
        div.scroll { table.edit.gon {
            thead { tr { th { "Tên phụ kiện" } th { "Loại" } th { "ĐVT" } th.r.von { "Giá nhập (đ)" } th {} } }
            tbody { @for b in &l.book.hardware {
                @let k = |f: &str| format!("hwd.{}.{f}", b.id);
                tr {
                    td.name { (input(&k("name"), &b.name, "Tên phụ kiện").bare()) }
                    td { (select_bare(&k("kind"), b.kind.code(), "Loại", HwKind::ALL.iter().map(|k| (k.code(), k.label())))) }
                    td { (input(&k("unit"), &b.unit, "Đơn vị").bare()) }
                    td.gia { (input(&k("price"), &fmt_money(b.price), "Giá nhập").num().bare()) }
                    td { (del("hwd", &b.id, &b.name)) }
                }
            } }
        } }
    }
}

/// Mã hoá chữ có dấu cho địa chỉ trang.
fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn products(l: &Library, g: &Group) -> Html {
    let mut groups: Vec<&str> = Vec::new();
    for p in &l.products {
        if !groups.contains(&p.group.as_str()) {
            groups.push(&p.group);
        }
    }
    let find = g.q.trim().to_lowercase();
    // Dòng đang sửa luôn hiện, kể cả khi vừa đổi nhóm hay đổi tên khỏi bộ lọc.
    let shown = |p: &&Product| p.id == g.sel || if find.is_empty() { g.loai.is_empty() || g.loai == p.group } else { p.name.to_lowercase().contains(&find) || p.desc.to_lowercase().contains(&find) };
    let left = html! {
        form.tim method="get" action="/bang-gia" { input type="hidden" name="nhom" value="san-pham"; input type="search" name="q" value=(g.q) placeholder="Tìm sản phẩm…" aria-label="Tìm sản phẩm"; }
        nav.loc aria-label="Loại sản phẩm" {
            a href="/bang-gia?nhom=san-pham" aria-current=[(g.loai.is_empty() && find.is_empty()).then_some("true")] { "Tất cả" }
            @for x in &groups { a href={ "/bang-gia?nhom=san-pham&loai=" (enc(x)) } aria-current=[(g.loai == *x && find.is_empty()).then_some("true")] { (x) } }
        }
    };
    html! {
        (tools("prod", "Thêm sản phẩm", "giá báo tự nhập", left))
        @if !l.products.iter().any(|p| shown(&p)) { div.empty { p { "Không có sản phẩm nào khớp. " a href="/bang-gia?nhom=san-pham" { "Xem tất cả" } } } }
        @else { div.scroll { table.sp {
            thead { tr { th { "Sản phẩm" } th { "Tính theo" } th.r.von.noibo { "Giá vốn" } th.r.noibo { "Lãi" } th.r.bao { "Giá báo khách" } th {} } }
            @for x in groups.iter().filter(|x| l.products.iter().any(|p| p.group == **x && shown(&p))) { tbody {
                @if g.loai.is_empty() || !find.is_empty() { tr.nhom { th colspan="6" { (x) } } }
                @for p in l.products.iter().filter(|p| p.group == **x).filter(shown) { (product(l, p, p.id == g.sel, &groups)) }
            } }
        } } }
        p.mute.nho.noibo { "Ô giá báo: gõ số để đặt giá cố định, để trống thì phần mềm tự tính từ giá vốn và lợi nhuận." }
    }
}

fn product(l: &Library, p: &Product, open: bool, groups: &[&str]) -> Html {
    let k = |f: &str| format!("prod.{}.{f}", p.id);
    let c = unit_prices(&item_from(p, 0), &l.book);
    let auto = p.price_mode == PriceMode::Cost;
    let low = c.margin().is_some_and(|m| m < l.book.rates.min_margin_pct);
    let hint = match c.auto { Some(a) if auto => fmt_money(a), _ => "chưa có giá".into() };
    let price = if auto { String::new() } else { mm(p.price) };
    html! {
        tr.open[open] id={ "i" (p.id) } {
            td { b { (p.name) } small { (p.desc) } }
            td { (p.unit.short()) }
            td.r.von.noibo data-l="Giá vốn" {
                @if p.cost_mode == CostMode::Spec { @match c.cost { Some(v) => (fmt_money(v)), None => span.lo title="Cấu tạo mẫu thiếu ván hoặc kích thước" { "thiếu" } } }
                @else { (input(&k("cost"), &mm(p.manual_cost), "Giá vốn nhập tay").num().hint("nhập").bare()) }
            }
            td.r.noibo data-l="Lãi" { @match c.margin() { Some(m) => span.lo[low] { (fmt_dec(m)) "%" }, None => span.mute { "—" } } }
            td.r.bao data-l="Giá báo" { (input(&k("price"), &price, "Giá báo khách").num().hint(&hint).bare()) @if auto && c.auto.is_some() { small { "tự tính" } } }
            td.r { button.link data-sel=(if open { "" } else { p.id.as_str() }) aria-expanded=(open) { @if open { "Đóng" } @else { "Sửa" } } }
        }
        @if open { tr.sua id={ "sua" (p.id) } { td colspan="6" { div.khung {
            div.grid {
                (input(&k("name"), &p.name, "Tên sản phẩm").class("w2").field())
                (input(&k("group"), &p.group, "Nhóm").list("dsnhom").field())
                (select(&k("unit"), p.unit.code(), "Tính theo", "", Unit::ALL.iter().map(|k| (k.code(), k.label()))))
                (input(&k("min_qty"), &fmt_dec(p.min_qty), "Tính tối thiểu mỗi chiếc").num().suffix(p.unit.short()).field())
                (input(&k("elev"), &p.elev.to_string(), "Treo cao cách sàn").num().suffix("mm").field())
            }
            datalist #dsnhom { @for x in groups { option value=(x) {} } }
            (area(&k("desc"), &p.desc, "Quy cách (in trên báo giá)", 2, ""))
            div.noibo {
                @if let (Some(v), Some(a)) = (c.cost, c.auto) {
                    div.phep-hang { (flow(v, l.book.rates.profit_pct, a, p.unit.short())) @if !auto { button data-act={ "auto:" (p.id) } { "Dùng giá tự tính" } } }
                }
                @if let Some(d) = &c.detail { @if c.cost.is_some() {
                    p.mute.nho { "Giá vốn một chiếc " (mm(p.w)) " × " (mm(p.d)) " × " (mm(p.h)) " mm gồm: " @for (n, (g, v)) in cost_groups(d).into_iter().enumerate() { @if n > 0 { ", " } (g.to_lowercase()) " " (fmt_money(v)) } "." }
                    p.mute.nho { "Muốn đổi cấu tạo: thêm sản phẩm vào một báo giá, chỉnh trong “Chi tiết” rồi chọn ⋯ → “Lưu thành sản phẩm mẫu”." }
                } }
            }
            button.link.danger data-act={ "del:prod:" (p.id) } data-confirm={ "Xoá “" (p.name) "” khỏi bảng giá?" } { "Xoá sản phẩm này" }
        } } } }
    }
}

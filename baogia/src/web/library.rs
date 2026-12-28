//! Bảng giá phong cách bảng tính Excel + Icon-first, đi theo đúng dòng tiền: giá vốn → lợi nhuận → giá báo.
//! Cả phần mềm chỉ dùng hai tên: “giá vốn” (xưởng bỏ ra) và “giá báo” (khách trả).

use super::{
    Group,
    editor::{cost_form, cost_table_of, craft_form, join_form, profit_form, spec_editor},
    icons,
    ui::*,
};
use crate::{calc::*, edit::item_from, model::*, money::*};
use maud::{Html, html};

const COST_TABS: [(&str, &str); 7] = [
    ("van", "Ván"),
    ("mau-van", "Màu ván hãng"),
    ("nep", "Nẹp"),
    ("phu-kien", "Phụ kiện"),
    ("dinh-muc", "Nhân công & hao hụt"),
    ("kieu-canh", "Kiểu cánh & phay"),
    ("anh-xa", "Vật tư mặc định"),
];

fn tab_icon(k: &str) -> Html {
    match k {
        "van" => icons::layers(),
        "mau-van" => icons::palette(),
        "nep" => icons::ruler(),
        "phu-kien" => icons::wrench(),
        "dinh-muc" => icons::hammer(),
        "kieu-canh" => icons::door(),
        _ => icons::link(),
    }
}

fn margin_pill(m: rust_decimal::Decimal, min: rust_decimal::Decimal) -> &'static str {
    if m < min {
        "mpill lo"
    } else if m < min + rust_decimal::Decimal::from(5) {
        "mpill mid"
    } else {
        "mpill"
    }
}

pub fn library(l: &Library, tab: &str, g: &Group, stale_drafts: usize) -> Html {
    if tab == "lien-ket" {
        return joinery(l);
    }
    let r = &l.book.rates;
    let cost = COST_TABS.iter().any(|(k, _)| *k == tab);
    let on = |x: bool| x.then_some("page");
    let zero_used = zero_price_used(l);
    let body = html! {
        div.bar {
            div.titled {
                h1 { "Bảng giá" }
                nav.stepper aria-label="Các phần của bảng giá" {
                    a.von.noibo href="/bang-gia?nhom=van" aria-current=[on(cost)] {
                        (icons::layers()) "1. Giá vốn"
                    }
                    span.step-sep.noibo aria-hidden="true" { "›" }
                    a.lai.noibo href="/bang-gia?nhom=loi-nhuan" aria-current=[on(tab == "loi-nhuan")] {
                        (icons::percent()) "2. + Lợi nhuận " (fmt_dec(r.profit_pct)) "%"
                    }
                    span.step-sep.noibo aria-hidden="true" { "›" }
                    a.bao href="/bang-gia?nhom=san-pham" aria-current=[on(tab == "san-pham")] {
                        (icons::tag()) span.noibo { "3. = " } "Giá báo " i { "(" (l.products.len()) " SP)" }
                    }
                }
            }
            @if stale_drafts > 0 {
                div.actions {
                    span.sync-pill.noibo title="Báo giá đang soạn chưa cập nhật theo giá mới" {
                        (icons::sync()) (stale_drafts) " báo giá nháp"
                    }
                }
            }
        }
        @if stale_drafts > 0 {
            div.note.noibo {
                (icons::sync())
                span { "Có " b { (stale_drafts) " báo giá đang soạn" } " đang dùng giá cũ hơn Bảng giá hiện tại (báo giá đã gửi khách không bị ảnh hưởng)." }
                button data-act="sync-drafts:materials" data-confirm={ "Cập nhật giá vật tư & mã màu cho " (stale_drafts) " báo giá đang soạn?" } { (icons::sync()) "Cập nhật giá vật tư" }
                button data-act="sync-drafts:all" data-confirm={ "Đồng bộ toàn bộ bảng giá (định mức, lợi nhuận nhóm, giá vốn nhập tay) cho " (stale_drafts) " báo giá đang soạn?" } { "Đồng bộ toàn bộ" }
            }
        }
        @if !zero_used.is_empty() {
            div.note.warn.noibo {
                (icons::alert())
                span { "Vật tư đang được dùng nhưng chưa nhập giá (0 đ): " b { (zero_used.join(", ")) } ". Các sản phẩm dùng vật tư này sẽ báo thiếu giá vốn." }
            }
        }
        @if cost {
            nav.tabs.noibo aria-label="Các khoản giá vốn" {
                @for (k, t) in COST_TABS {
                    a href={ "/bang-gia?nhom=" (k) } aria-current=[on(k == tab)] { (tab_icon(k)) (t) }
                }
            }
        }
        div.noibo[tab != "san-pham"] id={ "lib-" (tab) } { @match tab {
            "van" => (boards(l)),
            "mau-van" => (colors(l, g)),
            "nep" => (edges(l)),
            "phu-kien" => (hardware(l)),
            "dinh-muc" => section.card { (cost_form(r)) },
            "kieu-canh" => section.card { (craft_form(&l.book.craft)) p.mute.nho { "Số ban đầu là số mẫu. Hãy thay bằng giá xưởng hoặc giá đơn vị gia công của bạn." } },
            "anh-xa" => section.card { (bindings(l)) },
            "loi-nhuan" => section.card { (profits(l)) },
            _ => (products(l, g)),
        } }
        @if tab != "san-pham" { p.empty.khi-an { "Giá vốn đang được ẩn. Bấm nút “Khách xem” ở góc dưới thanh điều hướng bên trái để hiện lại." } }
        p.mute.foot { "Thay đổi ở đây áp dụng ngay cho Thiết kế 3D và báo giá lập mới. Báo giá đã gửi giữ nguyên giá cũ; báo giá đang soạn có thể đồng bộ bất cứ lúc nào." }
    };
    page("Bảng giá", Tab::Library, body)
}

/// Tìm các vật tư giá 0 đ đang được ít nhất một sản phẩm bóc tách sử dụng.
fn zero_price_used(l: &Library) -> Vec<String> {
    let mut out = Vec::new();
    let used = |id: &str| l.products.iter().any(|p| p.cost_mode == CostMode::Spec && p.spec.uses_in(id, &l.book));
    for b in &l.book.boards {
        if b.price == 0 && used(&b.id) {
            out.push(b.name.clone());
        }
    }
    for e in &l.book.edges {
        if e.price == 0 && used(&e.id) {
            out.push(e.name.clone());
        }
    }
    for h in &l.book.hardware {
        if h.price == 0 && used(&h.id) {
            out.push(h.name.clone());
        }
    }
    out
}

/// Quy cách ghép và khoan: đã tích hợp vào Cài đặt → Liên kết & khoan CNC (giữ đường dẫn cũ tương thích).
fn joinery(l: &Library) -> Html {
    page("Liên kết & khoan", Tab::Settings, html! {
        div.bar {
            div.titled {
                a.btn.icon-btn href="/cai-dat?muc=lien-ket" title="Mở trong Cài đặt" aria-label="Mở trong Cài đặt" { (icons::arrow_left()) }
                h1 { "Liên kết & khoan" }
            }
            div.actions {
                a.btn href="/cai-dat?muc=lien-ket" { (icons::settings()) "Mở trong Cài đặt" }
            }
        }
        section.card #lib-lien-ket {
            p { "Cách xưởng ghép tủ và khoan lỗ, dùng để dựng bản vẽ sản xuất và đếm ốc, chốt. Đây là mặc định cho báo giá mới; mỗi báo giá chỉnh riêng được." }
            (join_form(&l.book.join))
            div.note { (icons::alert()) span { "Trước khi khoan hàng loạt, hãy đối chiếu với dưỡng của đúng loại ốc cam, bản lề, ray xưởng đang dùng rồi cắt thử một tủ." } }
        }
    })
}

/// Thanh ribbon trên đầu bảng tính Excel: lọc/tìm bên trái, thêm dòng & tăng/giảm % bên phải.
fn tools(kind: &str, add: &str, what: &str, primary_von: bool, left: Html, extra: Option<Html>) -> Html {
    html! {
        div.libtools {
            div.lt-left { (left) }
            div.actions {
                button.primary.von-btn[primary_von] data-act={ "add:" (kind) } { (icons::plus()) (add) }
                details.menu.menu-labeled {
                    summary title={ "Tăng / giảm hàng loạt " (what) } { (icons::percent()) "Đổi % loạt" }
                    div.bulk {
                        label for={ "bulk-" (kind) } { "Tăng / giảm mọi " (what) }
                        span.box { input.num id={ "bulk-" (kind) } placeholder="5 hoặc -3"; i { "%" } }
                        button data-act={ "bulk:" (kind) ":" } data-from={ "bulk-" (kind) } data-confirm={ "Đổi toàn bộ " (what) " trong bảng này?" } { (icons::check()) "Áp dụng" }
                        @if let Some(ex) = extra { (ex) }
                    }
                }
            }
        }
    }
}

fn del(kind: &str, id: &str, name: &str) -> Html {
    html! {
        button.icon-btn.sm.danger.xoa data-act={ "del:" (kind) ":" (id) } data-confirm={ "Xoá “" (name) "” khỏi bảng giá?" } aria-label={ "Xoá " (name) } title="Xoá" {
            (icons::trash())
        }
    }
}

fn boards(l: &Library) -> Html {
    let edges = || std::iter::once(("", "Tự chọn")).chain(l.book.edges.iter().map(|e| (e.id.as_str(), e.name.as_str())));
    html! {
        (tools("board", "Thêm loại ván", "giá nhập ván", true, html! {
            p.mute.nho { "Giá xưởng mua vào. Chọn bề mặt & nẹp mặc định để 3D và Báo giá đồng bộ tự động." }
        }, None))
        div.sheet-wrap role="region" aria-label="Bảng giá ván" tabindex="0" { table.xl.edit {
            thead { tr {
                th.rn scope="col" { "#" }
                th scope="col" { "Tên ván" }
                th scope="col" { "Bề mặt" }
                th scope="col" { "Nẹp mặc định" }
                th.r.von scope="col" { "Giá nhập (đ)" }
                th scope="col" { "Mua theo" }
                th.r scope="col" { "Quy ra đ/m²" }
                th.r scope="col" { "Dày" }
                th.r scope="col" { "Dài tấm" }
                th.r scope="col" { "Rộng tấm" }
                th.c scope="col" title="Ván có vân thì không xoay khi cắt" { "Vân" }
                th scope="col" aria-label="Xoá" {}
            } }
            tbody { @for (idx, b) in l.book.boards.iter().enumerate() {
                @let k = |f: &str| format!("board.{}.{f}", b.id);
                tr.xl-row {
                    td.rn { (idx + 1) }
                    td.name { (input(&k("name"), &b.name, "Tên ván").bare()) }
                    td.col-surf { (select_bare(&k("surface"), b.surface_kind().code(), "Bề mặt ván", BoardSurface::ALL.iter().map(|s| (s.code(), s.label())))) }
                    td.col-edge { (select_bare(&k("default_edge"), &b.default_edge, "Nẹp mặc định", edges())) }
                    td.gia {
                        (input(&k("price"), &fmt_money(b.price), "Giá nhập").num().bare())
                        @if b.price == 0 { small.lo.pad { "chưa có giá" } }
                    }
                    td.col-mode { (select_bare(&k("by_area"), if b.by_area { "1" } else { "0" }, "Mua theo", [("0", "tấm"), ("1", "m²")])) }
                    td.r.pad.mute { (fmt_money(if b.by_area { b.price } else { to_vnd(rust_decimal::Decimal::from(b.price) / m2(b.sheet_l * b.sheet_w)) })) }
                    td.col-dim { (input(&k("thickness"), &b.thickness.to_string(), "Độ dày").num().bare()) }
                    td.col-dim { (input(&k("sheet_l"), &b.sheet_l.to_string(), "Dài tấm").num().bare()) }
                    td.col-dim { (input(&k("sheet_w"), &b.sheet_w.to_string(), "Rộng tấm").num().bare()) }
                    td.c { input type="checkbox" id=(k("grain")) data-k=(k("grain")) checked[b.grain] aria-label="Có vân, không xoay khi cắt"; }
                    td.c { (del("board", &b.id, &b.name)) }
                }
            } }
        } }
    }
}

fn colors(l: &Library, g: &Group) -> Html {
    let mut groups: Vec<&str> = Vec::new();
    for c in &l.book.colors {
        if !groups.contains(&c.group.as_str()) {
            groups.push(&c.group);
        }
    }
    let find = g.q.trim().to_lowercase();
    let shown = |c: &&BoardColor| {
        if find.is_empty() {
            g.loai.is_empty() || g.loai == c.group
        } else {
            c.name.to_lowercase().contains(&find)
                || c.sku.to_lowercase().contains(&find)
                || c.brand.to_lowercase().contains(&find)
                || c.group.to_lowercase().contains(&find)
        }
    };
    let left = html! {
        form.tim method="get" action="/bang-gia" {
            input type="hidden" name="nhom" value="mau-van";
            div.search-box {
                (icons::search())
                input type="search" name="q" value=(g.q) placeholder="Tìm mã màu, hãng, tên…" aria-label="Tìm mã màu ván";
            }
        }
        nav.loc aria-label="Nhóm màu ván" {
            a href="/bang-gia?nhom=mau-van" aria-current=[(g.loai.is_empty() && find.is_empty()).then_some("true")] { "Tất cả (" (l.book.colors.len()) ")" }
            @for x in &groups { a href={ "/bang-gia?nhom=mau-van&loai=" (enc(x)) } aria-current=[(g.loai == *x && find.is_empty()).then_some("true")] { (x) } }
        }
    };
    let patterns = [
        ("", "Màu trơn"),
        ("go", "Vân gỗ"),
        ("goth", "Vân gỗ thẳng"),
        ("da", "Vân đá"),
        ("tra", "Kính / gương màu"),
        ("maicat", "Vân cát"),
        ("betong", "Bê tông"),
        ("vai", "Vân vải"),
        ("kl", "Kim loại"),
    ];
    let board_opts = || std::iter::once(("", "Theo ván của tủ")).chain(l.book.boards.iter().map(|b| (b.id.as_str(), b.name.as_str())));
    let edge_opts = || std::iter::once(("", "Theo nẹp mặc định")).chain(l.book.edges.iter().map(|e| (e.id.as_str(), e.name.as_str())));
    let grain_opts = [("", "Theo ván"), ("1", "Có vân"), ("0", "Không vân")];
    html! {
        (tools("color", "Thêm mã màu", "giá nhập riêng mã màu", true, left, None))
        datalist #dshangs {
            option value="An Cường" {}
            option value="Minh Long" {}
            option value="Mộc Phát" {}
            option value="Ba Thanh" {}
            option value="KES" {}
        }
        datalist #dsnhommau { @for x in &groups { option value=(x) {} } }
        @if !l.book.colors.iter().any(|c| shown(&c)) {
            div.empty { p { "Không có mã màu nào khớp. " a href="/bang-gia?nhom=mau-van" { "Xem tất cả" } } }
        } @else {
            div.sheet-wrap role="region" aria-label="Bảng mã màu ván hãng" tabindex="0" { table.xl.edit.mau {
                thead { tr {
                    th.rn scope="col" { "#" }
                    th.c scope="col" { "Màu" }
                    th scope="col" { "Hãng" }
                    th scope="col" { "Mã hãng" }
                    th scope="col" { "Tên màu" }
                    th scope="col" { "Nhóm" }
                    th scope="col" { "Kiểu vân" }
                    th scope="col" { "Ván mặc định" }
                    th scope="col" { "Nẹp mặc định" }
                    th.r.von scope="col" { "Giá tấm (đ)" }
                    th.r.von scope="col" { "Giá nẹp (đ/m)" }
                    th scope="col" { "Vân" }
                    th scope="col" aria-label="Xoá" {}
                } }
                tbody { @for (idx, c) in l.book.colors.iter().filter(shown).enumerate() {
                    @let k = |f: &str| format!("color.{}.{f}", c.id);
                    @let gval = match c.grain { None => "", Some(true) => "1", Some(false) => "0" };
                    @let is_brand_group = c.group == "Mã màu hãng";
                    @let brand_hint = if is_brand_group { "An Cường" } else { "—" };
                    @let sku_hint = if is_brand_group { "MS 388 EV" } else { "—" };
                    tr.xl-row {
                        td.rn { (idx + 1) }
                        td.c { input.swatch type="color" id=(k("hex")) data-k=(k("hex")) value=(c.hex) aria-label={ "Màu hiển thị " (c.name) }; }
                        td.cbrand { (input(&k("brand"), &c.brand, "Hãng").hint(brand_hint).list("dshangs").bare()) }
                        td.csku { input.sku-in id=(k("sku")) data-k=(k("sku")) value=(c.sku) placeholder=(sku_hint) aria-label="Mã hãng" autocomplete="off"; }
                        td.cname { (input(&k("name"), &c.name, "Tên màu").bare()) }
                        td.cgroup { (input(&k("group"), &c.group, "Nhóm màu").list("dsnhommau").bare()) }
                        td.cpat { (select_bare(&k("pattern"), &c.pattern, "Kiểu vân", patterns)) }
                        td.cboard { (select_bare(&k("board"), &c.board, "Ván mặc định", board_opts())) }
                        td.cedge { (select_bare(&k("edge"), &c.edge, "Nẹp mặc định", edge_opts())) }
                        td.gia { (input(&k("price"), &mm(c.price), "Giá nhập riêng").num().hint("theo ván").bare()) }
                        td.gia { (input(&k("edge_price"), &mm(c.edge_price), "Giá nẹp riêng").num().hint("theo nẹp").bare()) }
                        td.cgrain { (select_bare(&k("grain"), gval, "Chiều vân", grain_opts)) }
                        td.c { (del("color", &c.id, &c.short_label())) }
                    }
                } }
            } }
        }
    }
}

fn edges(l: &Library) -> Html {
    let wide_opts = || std::iter::once(("", "—")).chain(l.book.edges.iter().filter(|e| e.width >= 35).map(|e| (e.id.as_str(), e.name.as_str())));
    html! {
        (tools("edge", "Thêm loại nẹp", "giá nhập nẹp", true, html! { p.mute.nho { "Giá xưởng mua vào theo mét dài. Nẹp khổ lớn (45 mm) dùng tự động khi chập ván đôi ở đầu hồi kết thúc." } }, None))
        div.sheet-wrap role="region" aria-label="Bảng giá nẹp" tabindex="0" { table.xl.edit {
            thead { tr {
                th.rn scope="col" { "#" }
                th scope="col" { "Tên nẹp" }
                th.r scope="col" { "Khổ rộng (mm)" }
                th.r scope="col" { "Dày (mm)" }
                th scope="col" { "Nẹp ván đôi đi kèm" }
                th.r.von scope="col" { "Giá nhập (đ/m)" }
                th scope="col" aria-label="Xoá" {}
            } }
            tbody { @for (idx, b) in l.book.edges.iter().enumerate() { tr.xl-row {
                td.rn { (idx + 1) }
                td.name { (input(&format!("edge.{}.name", b.id), &b.name, "Tên nẹp").bare()) }
                td.col-dim { (input(&format!("edge.{}.width", b.id), &mm(b.width), "Khổ rộng nẹp: 21 mm (ván đơn), 45 mm (ván đôi)").num().bare()) }
                td.col-dim { (input(&format!("edge.{}.thick", b.id), &fmt_dec(rust_decimal::Decimal::new(b.thick, 1)), "Độ dày nẹp, trừ vào khổ cắt").num().bare()) }
                td.col-edge { @if b.width < 35 { (select_bare(&format!("edge.{}.wide_id", b.id), &b.wide_id, "Nẹp ván đôi", wide_opts())) } @else { span.mute.nho.pad { "Nẹp khổ lớn" } } }
                td.gia { (input(&format!("edge.{}.price", b.id), &fmt_money(b.price), "Giá nhập mỗi mét").num().bare()) }
                td.c { (del("edge", &b.id, &b.name)) }
            } } }
        } }
    }
}

fn hardware(l: &Library) -> Html {
    html! {
        (tools("hwd", "Thêm phụ kiện", "giá nhập phụ kiện", true, html! { p.mute.nho { "Giá xưởng mua vào cho bản lề, ray, tay nắm và phụ kiện tủ." } }, None))
        div.sheet-wrap.gon role="region" aria-label="Bảng giá phụ kiện" tabindex="0" { table.xl.edit {
            thead { tr {
                th.rn scope="col" { "#" }
                th scope="col" { "Tên phụ kiện" }
                th scope="col" { "Loại" }
                th scope="col" { "ĐVT" }
                th.r.von scope="col" { "Giá nhập (đ)" }
                th scope="col" aria-label="Xoá" {}
            } }
            tbody { @for (idx, b) in l.book.hardware.iter().enumerate() {
                @let k = |f: &str| format!("hwd.{}.{f}", b.id);
                tr.xl-row {
                    td.rn { (idx + 1) }
                    td.name { (input(&k("name"), &b.name, "Tên phụ kiện").bare()) }
                    td.col-surf { (select_bare(&k("kind"), b.kind.code(), "Loại", HwKind::ALL.iter().map(|k| (k.code(), k.label())))) }
                    td.col-mode { (input(&k("unit"), &b.unit, "Đơn vị").bare()) }
                    td.gia { (input(&k("price"), &fmt_money(b.price), "Giá nhập").num().bare()) }
                    td.c { (del("hwd", &b.id, &b.name)) }
                }
            } }
        } }
    }
}

fn bindings(l: &Library) -> Html {
    let b = &l.book.bindings;
    let boards = || std::iter::once(("", "Không dùng")).chain(l.book.boards.iter().map(|x| (x.id.as_str(), x.name.as_str())));
    let hws = || std::iter::once(("", "Không dùng")).chain(l.book.hardware.iter().map(|x| (x.id.as_str(), x.name.as_str())));
    let prods = || std::iter::once(("", "Không dùng")).chain(l.products.iter().map(|x| (x.id.as_str(), x.name.as_str())));
    html! {
        p.mute.nho { "Khai báo vật tư và sản phẩm mặc định mà phần mềm tự gắn khi bóc tách từ bản vẽ 3D (đèn LED khoang, suốt treo, tay nâng, bát treo, kính/gương/mây ghép cánh, mặt đá và hoàn thiện phòng)." }
        h3 { "Ván & tấm chèn theo kiểu cánh" }
        div.rates {
            (select("bind.paint_board", &b.paint_board, "Ván thay thế khi phay huỳnh/CNC", "", boards()))
            (select("bind.glass_insert", &b.glass_insert, "Tấm kính ghép cánh khung kính", "", boards()))
            (select("bind.rattan_insert", &b.rattan_insert, "Tấm mây đan ghép cánh", "", boards()))
            (select("bind.mirror_insert", &b.mirror_insert, "Tấm gương ghép cánh", "", boards()))
        }
        h3 { "Phụ kiện tự động theo cấu tạo tủ" }
        div.rates {
            (select("bind.led", &b.led, "Đèn LED thanh trong khoang", "", hws()))
            (select("bind.rod", &b.rod, "Suốt treo quần áo", "", hws()))
            (select("bind.lift", &b.lift, "Tay nâng cánh lật", "", hws()))
            (select("bind.wall_bracket", &b.wall_bracket, "Bát treo tủ treo tường", "", hws()))
            (select("bind.stem_rack", &b.stem_rack, "Giá treo ly trong khoang", "", hws()))
            (select("bind.corner_hinge", &b.corner_hinge, "Bản lề tủ góc chữ L", "", hws()))
            (select("bind.diag_hinge", &b.diag_hinge, "Bản lề tủ góc vát 45°", "", hws()))
        }
        h3 { "Phụ kiện theo kiểu tay nắm" }
        div.rates {
            (select("bind.pull_knob", &b.pull_knob, "Núm tròn", "", hws()))
            (select("bind.pull_long", &b.pull_long, "Tay nắm dài", "", hws()))
            (select("bind.pull_cup", &b.pull_cup, "Tay nắm sò", "", hws()))
            (select("bind.pull_lip", &b.pull_lip, "Tay nắm âm / nẹp môi", "", hws()))
            (select("bind.pull_gola", &b.pull_gola, "Thanh nhôm Gola (theo m)", "", hws()))
            (select("bind.pull_push", &b.pull_push, "Nhấn mở (Tip-on)", "", hws()))
        }
        h3 { "Sản phẩm tự tạo từ bản vẽ 3D" }
        div.rates {
            (select("bind.stone_product", &b.stone_product, "Mặt đá tủ bếp mặc định", "", prods()))
            (select("bind.wood_floor_product", &b.wood_floor_product, "Sàn gỗ công nghiệp", "", prods()))
            (select("bind.tile_floor_product", &b.tile_floor_product, "Gạch lát nền", "", prods()))
            (select("bind.skirt_product", &b.skirt_product, "Len chân tường", "", prods()))
            (select("bind.ceiling_product", &b.ceiling_product, "Trần thạch cao phẳng", "", prods()))
            (select("bind.tray_product", &b.tray_product, "Trần thạch cao giật cấp", "", prods()))
            (select("bind.led_ceil_product", &b.led_ceil_product, "Đèn LED hắt khe trần", "", prods()))
            (select("bind.paint_product", &b.paint_product, "Sơn tường", "", prods()))
        }
    }
}

fn profits(l: &Library) -> Html {
    let r = &l.book.rates;
    let mut groups: Vec<&str> = Vec::new();
    for p in &l.products {
        if !groups.contains(&p.group.as_str()) {
            groups.push(&p.group);
        }
    }
    html! {
        (profit_form(r))
        h3 { "Lợi nhuận mặc định theo nhóm sản phẩm" }
        p.mute.nho { "Để trống sẽ dùng mức chung " (fmt_dec(r.profit_pct)) "%. Các sản phẩm tự tính giá báo trong nhóm sẽ tự động áp dụng mức lãi này." }
        div.rates {
            @for grp in groups {
                @let val = l.book.group_profits.get(grp).map(|d| fmt_dec(*d)).unwrap_or_default();
                (input(&format!("gprof.{grp}"), &val, grp).num().hint(&fmt_dec(r.profit_pct)).suffix("%").field())
            }
        }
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
        form.tim method="get" action="/bang-gia" {
            input type="hidden" name="nhom" value="san-pham";
            div.search-box {
                (icons::search())
                input type="search" name="q" value=(g.q) placeholder="Tìm sản phẩm…" aria-label="Tìm sản phẩm";
            }
        }
        nav.loc aria-label="Loại sản phẩm" {
            a href="/bang-gia?nhom=san-pham" aria-current=[(g.loai.is_empty() && find.is_empty()).then_some("true")] { "Tất cả (" (l.products.len()) ")" }
            @for x in &groups { a href={ "/bang-gia?nhom=san-pham&loai=" (enc(x)) } aria-current=[(g.loai == *x && find.is_empty()).then_some("true")] { (x) } }
        }
    };
    let extra = html! {
        button data-act="prodmkdesc:all" data-confirm="Viết lại quy cách mọi sản phẩm bóc tách theo cấu tạo hiện tại?" { (icons::wand()) "Viết lại quy cách mọi mẫu" }
    };
    let mut row_no = 0usize;
    let sections: Vec<(&str, Vec<(usize, &Product)>)> = groups
        .iter()
        .filter_map(|x| {
            let items: Vec<(usize, &Product)> = l
                .products
                .iter()
                .filter(|p| p.group == **x && shown(p))
                .map(|p| {
                    row_no += 1;
                    (row_no, p)
                })
                .collect();
            (!items.is_empty()).then_some((*x, items))
        })
        .collect();
    html! {
        (tools("prod", "Thêm sản phẩm", "giá báo tự nhập", false, left, Some(extra)))
        @if sections.is_empty() { div.empty { p { "Không có sản phẩm nào khớp. " a href="/bang-gia?nhom=san-pham" { "Xem tất cả" } } } }
        @else {
            div.sheet-wrap role="region" aria-label="Bảng giá báo sản phẩm" tabindex="0" { table.xl.sp {
                thead { tr {
                    th.rn scope="col" { "#" }
                    th scope="col" { "Sản phẩm & Quy cách" }
                    th.c scope="col" { "ĐVT" }
                    th scope="col" { "Kích thước chuẩn" }
                    th.r.von.noibo scope="col" { "Giá vốn" }
                    th.r.noibo scope="col" { "Lãi %" }
                    th.r.bao scope="col" { "Giá báo khách" }
                    th.r scope="col" aria-label="Sửa" {}
                } }
                @for (x, items) in &sections {
                    tbody {
                        @if g.loai.is_empty() || !find.is_empty() {
                            tr.nhom { th colspan="8" { (x) } }
                        }
                        @for (no, p) in items {
                            (product(l, p, *no, p.id == g.sel, &groups))
                        }
                    }
                }
            } }
        }
        p.mute.nho.noibo.foot { "Ô giá báo: gõ số để đặt giá cố định, để trống thì phần mềm tự tính từ giá vốn và lợi nhuận." }
    }
}

fn product(l: &Library, p: &Product, row_no: usize, open: bool, groups: &[&str]) -> Html {
    let k = |f: &str| format!("prod.{}.{f}", p.id);
    let sample = item_from(p, 0);
    let c = unit_prices(&sample, &l.book);
    let prof = l.book.profit_for(p.profit_pct, &p.group);
    let group_prof = l.book.profit_for(None, &p.group);
    let auto = p.price_mode == PriceMode::Cost;
    let min_m = l.book.rates.min_margin_pct;
    let hint = match c.auto { Some(a) if auto => fmt_money(a), _ => "chưa có giá".into() };
    let price = if auto { String::new() } else { mm(p.price) };
    let ic = open.then(|| calc_item(&sample, &l.book));
    let dim = if p.w > 0 || p.d > 0 || p.h > 0 {
        format!("{}×{}×{}", p.w, p.d, p.h)
    } else {
        "—".into()
    };
    html! {
        tr.xl-row.open[open] id={ "i" (p.id) } {
            td.rn { (row_no) }
            td.sp-name { b { (p.name) } small { (p.desc) } }
            td.c.pad.mute { (p.unit.short()) }
            td.sp-dim { (dim) }
            td.r.von.noibo {
                @if p.cost_mode == CostMode::Spec {
                    div.pad {
                        @match c.cost {
                            Some(v) => b { (fmt_money(v)) },
                            None => span.lo title="Cấu tạo mẫu thiếu vật tư, giá nhập hoặc kích thước" { "thiếu" }
                        }
                    }
                } @else {
                    (input(&k("cost"), &mm(p.manual_cost), "Giá vốn nhập tay").num().hint("nhập").bare())
                }
            }
            td.r.sp-lai.noibo {
                @match c.margin() {
                    Some(m) => span class=(margin_pill(m, min_m)) { (fmt_dec(m)) "%" },
                    None => span.mute { "—" }
                }
            }
            td.r.bao {
                div.xl-bao-box {
                    @if auto && c.auto.is_some() { span.auto-tag.noibo { "tự tính" } }
                    (input(&k("price"), &price, "Giá báo khách").num().hint(&hint).bare())
                }
            }
            td.r.xl-act {
                button.icon-btn.sm.on[open] data-sel=(if open { "" } else { p.id.as_str() }) aria-expanded=(open) title=(if open { "Đóng" } else { "Sửa thông số & cấu tạo BOM" }) aria-label=(if open { "Đóng" } else { "Sửa sản phẩm" }) {
                    @if open { (icons::x_mark()) } @else { (icons::sliders()) }
                }
            }
        }
        @if open { tr.sua id={ "sua" (p.id) } { td colspan="8" { div.khung {
            div.grid {
                (input(&k("name"), &p.name, "Tên sản phẩm").class("w2").field())
                (input(&k("group"), &p.group, "Nhóm").list("dsnhom").field())
                (select(&k("unit"), p.unit.code(), "Tính theo", "", Unit::ALL.iter().map(|k| (k.code(), k.label()))))
                (input(&k("min_qty"), &fmt_dec(p.min_qty), "Tính tối thiểu mỗi chiếc").num().suffix(p.unit.short()).field())
                (input(&k("elev"), &p.elev.to_string(), "Treo cao cách sàn").num().suffix("mm").field())
                (input(&k("w"), &mm(p.w), "Dài chuẩn").num().suffix("mm").field())
                (input(&k("d"), &mm(p.d), "Sâu chuẩn").num().suffix("mm").field())
                (input(&k("h"), &mm(p.h), "Cao chuẩn").num().suffix("mm").field())
                (select(&k("cost_mode"), p.cost_mode.code(), "Giá vốn lấy từ", "noibo", CostMode::ALL.iter().map(|u| (u.code(), u.label()))))
                (input(&k("profit_pct"), &p.profit_pct.map(fmt_dec).unwrap_or_default(), "Lợi nhuận riêng").class("noibo").num().hint(&fmt_dec(group_prof)).suffix("%").field())
            }
            datalist #dsnhom { @for x in groups { option value=(x) {} } }
            (area(&k("desc"), &p.desc, "Quy cách (in trên báo giá)", 2, ""))
            @if p.cost_mode == CostMode::Spec {
                div.actions { button data-act={ "prodmkdesc:" (p.id) } { (icons::wand()) "Viết quy cách theo cấu tạo" } }
            }
            div.noibo {
                @if let (Some(v), Some(a)) = (c.cost, c.auto) {
                    div.phep-hang { (flow(v, prof, a, p.unit.short())) @if !auto { button data-act={ "auto:" (p.id) } { (icons::wand()) "Dùng giá tự tính" } } }
                }
                @if let Some(ic) = &ic {
                    @if !ic.warnings.is_empty() {
                        ul.warns { @for w in &ic.warnings { li { (w) } } }
                    }
                }
            }
            @if p.cost_mode == CostMode::Spec {
                div.detail {
                    div.col.noibo {
                        @if let Some(ic) = &ic {
                            @if let Some(cost) = &ic.cost {
                                (cost_table_of(cost, ic.exploded.as_ref()))
                            } @else {
                                p.mute { "Nhập đủ kích thước chuẩn và vật tư có giá nhập để xem bảng giá vốn chi tiết." }
                            }
                        }
                    }
                    div.col.wide {
                        h3 { "Cấu tạo mẫu (1 chiếc " (mm(p.w)) " × " (mm(p.d)) " × " (mm(p.h)) " mm)" }
                        (spec_editor("prod", &p.id, &p.spec, &l.book, None, None))
                    }
                }
            }
            button.link.danger data-act={ "del:prod:" (p.id) } data-confirm={ "Xoá “" (p.name) "” khỏi bảng giá?" } { (icons::trash()) "Xoá sản phẩm này" }
        } } } }
    }
}

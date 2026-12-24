use super::{editor::{craft_form, join_form, rates_form}, ui::*};
use crate::{calc::*, edit::item_from, model::*, money::*};
use maud::{Html, html};

pub fn library(l: &Library, tab: &str) -> Html {
    let tabs = [("san-pham", "Đơn giá bán"), ("van", "Ván"), ("nep", "Nẹp"), ("phu-kien", "Phụ kiện"), ("dinh-muc", "Định mức & lợi nhuận"), ("kieu-canh", "Kiểu cánh & phay"), ("lien-ket", "Liên kết & khoan")];
    let body = html! {
        div.bar { h1 { "Bảng giá" } }
        p.mute { "Thay đổi ở đây áp dụng cho báo giá lập mới. Báo giá đã lập giữ nguyên giá cũ cho đến khi bạn bấm “Cập nhật giá vốn” trong báo giá đó. Các con số ban đầu là giá mẫu, hãy thay bằng giá nhập thực tế." }
        nav.tabs aria-label="Nhóm bảng giá" { @for (k, t) in tabs { a href={ "/bang-gia?nhom=" (k) } aria-current=[(k == tab).then_some("page")] { (t) } } }
        section.card id={ "lib-" (tab) } { @match tab {
            "van" => (boards(l)),
            "nep" => (edges(l)),
            "phu-kien" => (hardware(l)),
            "dinh-muc" => { p { "Mặc định cho báo giá mới. Mỗi báo giá có thể chỉnh riêng trong khung “Nội bộ”." } (rates_form(&l.book.rates)) },
            "kieu-canh" => {
                p { "Phụ thu theo kiểu cánh và giá phay khoét, dùng cho báo giá mới. Mỗi báo giá chỉnh riêng được trong khung “Nội bộ”." }
                (craft_form(&l.book.craft))
                div.note { "Số ban đầu là số mẫu để chạy thử, không phải giá thị trường. Hãy thay bằng giá xưởng hoặc giá đơn vị gia công của bạn trước khi báo giá." }
            },
            "lien-ket" => {
                p { "Cách xưởng ghép tủ và khoan lỗ, dùng để dựng bản vẽ sản xuất và đếm ốc, chốt. Đây là mặc định cho báo giá mới; mỗi báo giá chỉnh riêng được trong khung “Nội bộ”." }
                (join_form(&l.book.join))
                div.note { "Số ban đầu theo quy cách phổ biến. Trước khi khoan hàng loạt, hãy đối chiếu với dưỡng của đúng loại ốc cam, bản lề, ray xưởng đang dùng rồi cắt thử một tủ." }
            },
            _ => (products(l)),
        } }
    };
    page("Bảng giá", Tab::Library, body)
}

fn tools(kind: &str, add: &str) -> Html {
    html! {
        div.libtools {
            button.primary data-act={ "add:" (kind) } { "+ " (add) }
            span.bulk {
                "Tăng / giảm đồng loạt"
                input.num id={ "bulk-" (kind) } placeholder="5 hoặc -3" aria-label="Phần trăm thay đổi";
                "%"
                button data-act={ "bulk:" (kind) ":" } data-from={ "bulk-" (kind) } data-confirm="Thay đổi toàn bộ giá trong bảng này?" { "Áp dụng" }
            }
        }
    }
}

fn del(kind: &str, id: &str, name: &str) -> Html {
    html! { button.link data-act={ "del:" (kind) ":" (id) } data-confirm={ "Xoá “" (name) "” khỏi bảng giá?" } aria-label={ "Xoá " (name) } { "✕" } }
}

fn boards(l: &Library) -> Html {
    html! {
        (tools("board", "Thêm loại ván"))
        div.scroll { table.edit {
            thead { tr { th { "Tên ván" } th.r { "Dày (mm)" } th.r { "Dài tấm" } th.r { "Rộng tấm" } th.r { "Giá (đ/tấm hoặc đ/m²)" } th { "Có vân" } th { "Đặt theo m²" } th.r { "Quy ra đ/m²" } th {} } }
            tbody { @for b in &l.book.boards {
                @let k = |f: &str| format!("board.{}.{f}", b.id);
                tr {
                    td.name { (input(&k("name"), &b.name, "Tên ván").bare()) }
                    td { (input(&k("thickness"), &b.thickness.to_string(), "Độ dày").num().bare()) }
                    td { (input(&k("sheet_l"), &b.sheet_l.to_string(), "Dài tấm").num().bare()) }
                    td { (input(&k("sheet_w"), &b.sheet_w.to_string(), "Rộng tấm").num().bare()) }
                    td { (input(&k("price"), &fmt_money(b.price), "Giá").num().bare()) }
                    td { (check(&k("grain"), b.grain, "không xoay khi cắt")) }
                    td { (check(&k("by_area"), b.by_area, "kính, nhôm…")) }
                    td.r { (fmt_money(if b.by_area { b.price } else { to_vnd(rust_decimal::Decimal::from(b.price) / m2(b.sheet_l * b.sheet_w)) })) }
                    td { (del("board", &b.id, &b.name)) }
                }
            } }
        } }
    }
}

fn edges(l: &Library) -> Html {
    html! {
        (tools("edge", "Thêm loại nẹp"))
        div.scroll { table.edit {
            thead { tr { th { "Tên nẹp" } th.r { "Dày (mm)" } th.r { "Giá (đ/m)" } th {} } }
            tbody { @for b in &l.book.edges { tr {
                td.name { (input(&format!("edge.{}.name", b.id), &b.name, "Tên nẹp").bare()) }
                td { (input(&format!("edge.{}.thick", b.id), &fmt_dec(rust_decimal::Decimal::new(b.thick, 1)), "Độ dày nẹp, trừ vào khổ cắt").num().bare()) }
                td { (input(&format!("edge.{}.price", b.id), &fmt_money(b.price), "Giá mỗi mét").num().bare()) }
                td { (del("edge", &b.id, &b.name)) }
            } } }
        } }
    }
}

fn hardware(l: &Library) -> Html {
    html! {
        (tools("hwd", "Thêm phụ kiện"))
        div.scroll { table.edit {
            thead { tr { th { "Tên phụ kiện" } th { "Loại" } th { "ĐVT" } th.r { "Giá (đ)" } th {} } }
            tbody { @for b in &l.book.hardware {
                @let k = |f: &str| format!("hwd.{}.{f}", b.id);
                tr {
                    td.name { (input(&k("name"), &b.name, "Tên phụ kiện").bare()) }
                    td { (select_bare(&k("kind"), b.kind.code(), "Loại", HwKind::ALL.iter().map(|k| (k.code(), k.label())))) }
                    td { (input(&k("unit"), &b.unit, "Đơn vị").bare()) }
                    td { (input(&k("price"), &fmt_money(b.price), "Giá").num().bare()) }
                    td { (del("hwd", &b.id, &b.name)) }
                }
            } }
        } }
    }
}

fn products(l: &Library) -> Html {
    html! {
        (tools("prod", "Thêm sản phẩm"))
        p.mute { "Muốn sửa cấu tạo của sản phẩm mẫu: thêm nó vào một báo giá, chỉnh trong “Chi tiết”, rồi chọn ⋯ → “Lưu thành sản phẩm mẫu” (trùng tên sẽ ghi đè)." }
        div.scroll { table.edit {
            thead { tr { th { "Nhóm" } th { "Tên và quy cách" } th { "ĐVT" } th.r { "Đơn giá bán (đ)" } th.r { "KL tối thiểu" } th.r title="Cao độ đáy khi đặt vào thiết kế 3D, dùng cho tủ treo" { "Treo cao (mm)" } th.r.noibo { "Giá nên bán" } th.r.noibo { "Lãi (cỡ chuẩn)" } th {} } }
            tbody { @for p in &l.products {
                @let k = |f: &str| format!("prod.{}.{f}", p.id);
                @let c = calc_item(&item_from(p, 0), &l.book);
                tr {
                    td { (input(&k("group"), &p.group, "Nhóm").bare()) }
                    td.name { (input(&k("name"), &p.name, "Tên").bare()) textarea id=(k("desc")) data-k=(k("desc")) rows="2" aria-label="Quy cách" { (p.desc) } }
                    td { (select_bare(&k("unit"), p.unit.code(), "Đơn vị tính", Unit::ALL.iter().map(|k| (k.code(), k.label())))) }
                    td { (input(&k("price"), &fmt_money(p.price), "Đơn giá").num().bare()) }
                    td { (input(&k("min_qty"), &fmt_dec(p.min_qty), "Khối lượng tối thiểu").num().bare()) }
                    td { (input(&k("elev"), &p.elev.to_string(), "Cao độ treo trong thiết kế 3D").num().bare()) }
                    td.r.noibo { (c.suggested.map_or("—".into(), fmt_money)) }
                    td.r.noibo { @match c.margin() { Some(m) => span.lo[m < l.book.rates.min_margin_pct] { (fmt_dec(m)) "%" }, None => "—" } }
                    td { (del("prod", &p.id, &p.name)) }
                }
            } }
        } }
    }
}

use super::{icons, ui::*};
use crate::{calc::m2, model::*, money::*, production::*, style::DoorStyle};
use maud::{Html, html};
use rust_decimal::Decimal;

/// Lấy mã màu hex từ bảng giá (trống hoặc không khớp trả chuỗi rỗng để `color_swatch` dùng màu trung tính).
fn swatch_hex<'a>(book: &'a PriceBook, color_id: &str) -> &'a str {
    if color_id.is_empty() {
        ""
    } else {
        book.color(color_id).map_or("", |c| c.hex.as_str())
    }
}

/// Nhãn ngắn gọn cho cạnh dán nẹp trên chip bảng cắt.
fn edge_chip(r: &CutRow, by_area: bool) -> String {
    if by_area || r.part.edge_mm() == 0 {
        "—".into()
    } else if r.part.trim.is_some() {
        format!("{} mm", r.part.edge_mm() / r.part.qty.max(1))
    } else if r.part.notch != [0, 0] {
        "2 cạnh khoét".into()
    } else if r.part.edge_l == 2 && r.part.edge_w == 2 {
        "4 cạnh".into()
    } else {
        match (r.part.edge_l, r.part.edge_w) {
            (l, 0) => format!("{l}D"),
            (0, w) => format!("{w}N"),
            (l, w) => format!("{l}D {w}N"),
        }
    }
}

/// Mô tả gia công CNC / khoan liên kết cho bảng tra chi tiết.
fn cnc_note(r: &CutRow) -> String {
    let mut parts: Vec<String> = Vec::new();
    if r.part.notch != [0, 0] {
        parts.push(format!("Khoét góc L {}×{}", r.part.notch[0], r.part.notch[1]));
    }
    if r.part.cnc > 0 || r.part.style != DoorStyle::Flat {
        parts.push("Phay CNC theo bản vẽ".into());
    }
    if r.has_holes {
        parts.push("Khoan liên kết theo bản vẽ".into());
    }
    if parts.is_empty() { "Cắt thẳng".into() } else { parts.join(" · ") }
}

/// Chuỗi 4 ký tự nhị phân "t r b l" cho cạnh dán nẹp ở trạng thái chưa xoay (dài ngang, rộng dọc).
fn band_mask(band: [bool; 4], by_area: bool) -> String {
    if by_area {
        return "0000".into();
    }
    // `band` = [dưới, trên, trái, phải] → xuất theo [trên, phải, dưới, trái] cho dễ vẽ hình chữ nhật.
    let bits = [band[1], band[3], band[0], band[2]];
    bits.iter().map(|&on| if on { '1' } else { '0' }).collect()
}

/// Lớp màu cho huy hiệu % hao hụt thực tế so với định mức báo giá.
fn waste_class(w: Decimal, target: Decimal) -> &'static str {
    if w <= target {
        "pill pill-ok"
    } else if w <= target + Decimal::from(10) {
        "pill pill-warn"
    } else {
        "pill pill-bad"
    }
}

/// Nhãn ngắn của tủ dùng cho nút lọc theo tủ (lược bớt tiền tố phòng nếu quá dài).
fn short_cabinet_label(c: &Cabinet) -> String {
    let name = c.item.split(" · ").nth(1).unwrap_or(&c.item);
    let clean = name.split_once(". ").map_or(name, |(_, rest)| rest);
    format!("{} · {}", c.code, clean)
}

/// Gom các sơ đồ giống hệt nhau thành `(danh sách chi tiết, số tấm, diện tích dùng mm²)`.
#[allow(clippy::type_complexity)]
fn grouped_sheets(b: &BoardPlan) -> Vec<(Vec<(usize, i64, i64, i64, i64)>, usize, i64)> {
    let mut groups: Vec<(Vec<(usize, i64, i64, i64, i64)>, usize, i64)> = Vec::new();
    for s in b.plan.iter().flat_map(|p| &p.sheets) {
        let mut key: Vec<_> = s.placed.iter().map(|p| (p.tag, p.x, p.y, p.l, p.w)).collect();
        key.sort();
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1 += 1,
            None => groups.push((key, 1, s.used_mm2() / 100)),
        }
    }
    groups
}

pub fn page_of(q: &Quote, p: &Production) -> Html {
    let r = &q.book.rates;
    let (est, buy) = p.board_cost_compare(r);
    let boards_cost = p.total_boards_cost();
    let edges_cost = p.total_edges_cost(r);
    let hw_cost = p.total_hardware_cost();
    let grand_cost = boards_cost + edges_cost + hw_cost;
    let total_sheets = p.total_sheets();
    let total_pieces = p.total_pieces();
    let total_area = m2(p.total_area_mm2());
    let total_edge_m: Decimal = p.edges.iter().map(|e| e.buy_m(r)).sum();
    let eff = p.overall_efficiency_pct();
    let delta = buy - est;
    let supplies_count = p.edges.len() + p.hardware.len();

    let (back_href, back_title, drawings_href, labels_href, excel_href, vt_key) = if q.id == 0 {
        let d = q.design.unwrap_or(0);
        (
            format!("/thiet-ke/{d}"),
            "Quay lại thiết kế 3D",
            format!("/thiet-ke/{d}/ban-ve"),
            format!("/thiet-ke/{d}/tem"),
            format!("/thiet-ke/{d}/vat-tu/excel"),
            format!("d-{d}"),
        )
    } else {
        (
            format!("/bao-gia/{}", q.id),
            "Quay lại báo giá",
            format!("/bao-gia/{}/ban-ve", q.id),
            format!("/bao-gia/{}/tem", q.id),
            format!("/bao-gia/{}/san-xuat/excel", q.id),
            format!("q-{}", q.id),
        )
    };

    let body = html! {
        div.vt-page data-vt-key=(vt_key) data-drawings=(drawings_href) {
            // Định nghĩa mẫu gạch chéo dùng chung cho mọi sơ đồ cắt CAD (CSP-safe, không display:none).
            svg.svg-defs aria-hidden="true" focusable="false" {
                defs {
                    pattern id="cg-hatch-offcut" width="38" height="38" patternUnits="userSpaceOnUse" patternTransform="rotate(45)" {
                        line x1="0" y1="0" x2="0" y2="38" stroke="#cbbda9" stroke-width="5" {}
                    }
                    pattern id="cg-hatch-notch" width="24" height="24" patternUnits="userSpaceOnUse" patternTransform="rotate(-45)" {
                        line x1="0" y1="0" x2="0" y2="24" stroke="#8c5a32" stroke-width="4" stroke-opacity="0.45" {}
                    }
                }
            }

            div.bar.noprint {
                div.titled {
                    @if q.id != 0 || q.design.is_some() {
                        a.btn.icon-btn href=(back_href) title=(back_title) aria-label=(back_title) { (icons::arrow_left()) }
                    }
                    h1 { "Vật tư & cắt ván · " (q.code()) }
                    @if !p.boards.is_empty() {
                        span.vt-meta-pill {
                            (p.units.len()) " tủ · " (total_pieces) " chi tiết"
                            @if total_sheets > 0 { " · " (total_sheets) " tấm ván" }
                        }
                    }
                }
                div.actions {
                    @if q.id != 0 || q.design.is_some() {
                        a.btn href=(drawings_href) { (icons::blueprint()) "Bản vẽ SX" }
                        a.btn href=(labels_href) { (icons::qr()) "Tem QR" }
                        a.btn href=(excel_href) { (icons::excel()) "Tải Excel" }
                    }
                    button.primary type="button" data-print="1" { (icons::printer()) "In phiếu cắt" }
                }
            }

            @if p.boards.is_empty() {
                div.empty { p { "Chưa có hạng mục nào dùng “Bóc tách cấu tạo” nên chưa có gì để dự trù." } }
            } @else {
                @if !p.without_spec.is_empty() {
                    div.note { (icons::info()) span { "Không nằm trong dự trù này (không bóc tách): " (p.without_spec.join("; ")) "." } }
                }

                // Dải 4 thẻ KPI tổng quan
                section.vt-kpis aria-label="Tổng quan vật tư" {
                    div.vt-kpi.noibo {
                        div.vt-kpi-top {
                            span.vt-kpi-lbl { "Tổng tiền mua vật tư" }
                            span.vt-kpi-ic.von { (icons::wallet()) }
                        }
                        div.vt-kpi-val.von { (fmt_money(grand_cost)) " đ" }
                        div.vt-kpi-sub { "Ván " (fmt_money(boards_cost)) " · Nẹp " (fmt_money(edges_cost)) " · PK " (fmt_money(hw_cost)) }
                    }
                    div.vt-kpi {
                        div.vt-kpi-top {
                            span.vt-kpi-lbl { "Tổng ván cần mua" }
                            span.vt-kpi-ic { (icons::layers()) }
                        }
                        div.vt-kpi-val {
                            @if total_sheets > 0 { (total_sheets) " tấm" }
                            @else { (fmt_fixed(total_area, 2)) " m²" }
                        }
                        div.vt-kpi-sub { (p.boards.len()) " nhóm ván/màu · " (fmt_fixed(total_area, 2)) " m² tinh" }
                    }
                    div.vt-kpi {
                        div.vt-kpi-top {
                            span.vt-kpi-lbl { "Hiệu suất xếp tấm TB" }
                            span.vt-kpi-ic.von { (icons::trending()) }
                        }
                        @if let Some(e) = eff {
                            @let waste_avg = (Decimal::ONE_HUNDRED - e).max(Decimal::ZERO);
                            div.vt-kpi-val { (fmt_dec(e)) "%" }
                            progress.pbar value=(e) max="100" aria-label="Hiệu suất tận dụng ván" {}
                            div.vt-kpi-sub { "Phần dư " (fmt_dec(waste_avg)) "% · định mức báo giá " (fmt_dec(r.waste_pct)) "%" }
                        } @else {
                            div.vt-kpi-val { "Theo m²" }
                            div.vt-kpi-sub { "Các loại ván đang đặt gia công theo diện tích" }
                        }
                    }
                    div.vt-kpi.noibo {
                        div.vt-kpi-top {
                            span.vt-kpi-lbl { "So với dự tính báo giá" }
                            span.vt-kpi-ic.warn { (icons::scissors()) }
                        }
                        div.vt-kpi-delta {
                            @if delta > 0 {
                                span.pill.pill-warn { "+" (fmt_money(delta)) " đ" }
                                span.vt-delta-txt.warn { "chênh chẵn tấm" }
                            } @else if delta < 0 {
                                span.pill.pill-ok { "−" (fmt_money(-delta)) " đ" }
                                span.vt-delta-txt.von { "rẻ hơn dự tính" }
                            } @else {
                                span.pill.pill-ok { "Khớp dự tính" }
                            }
                        }
                        div.vt-kpi-sub { "Dự tính " (fmt_money(est)) " đ vs Nguyên tấm " (fmt_money(buy)) " đ" }
                    }
                }

                // Thanh chuyển tab làm việc (tuân thủ ARIA tablist)
                div.vt-tabs.noprint {
                    div.vt-tablist role="tablist" aria-label="Khu vực vật tư và cắt ván" {
                        button.vt-tab id="vt-tab-overview" type="button" role="tab" aria-selected="true" data-vt-tab="overview" {
                            (icons::layers()) span { "Tổng hợp mua hàng" }
                        }
                        button.vt-tab id="vt-tab-cut" type="button" role="tab" aria-selected="false" tabindex="-1" data-vt-tab="cut" {
                            (icons::scissors()) span { "Sơ đồ cắt & Bảng cắt" } span.vt-cnt { (p.boards.len()) }
                        }
                        button.vt-tab id="vt-tab-supplies" type="button" role="tab" aria-selected="false" tabindex="-1" data-vt-tab="supplies" {
                            (icons::wrench()) span { "Nẹp & Phụ kiện" } span.vt-cnt { (supplies_count) }
                        }
                    }
                    div.vt-tab-note { (icons::info()) span { "In A4 tự xuất đủ toàn bộ bảng cắt & sơ đồ" } }
                }

                // ==================== TAB 1: TỔNG HỢP MUA HÀNG ====================
                section.vt-panel id="vt-panel-overview" role="tabpanel" aria-labelledby="vt-tab-overview" {
                    div.vt-panel-in {
                        section.card.vt-card {
                            div.vt-card-hd {
                                h2 { (icons::layers()) "Ván cần mua" }
                                span.vt-card-hint.noprint { "Bấm vào dòng bất kỳ để mở sơ đồ cắt tương ứng" }
                            }
                            div.xl-wrap role="region" aria-label="Bảng ván cần mua" tabindex="0" {
                                table.xl.vt-tbl {
                                    thead {
                                        tr {
                                            th.rn scope="col" { "#" }
                                            th.c scope="col" { "Màu" }
                                            th scope="col" { "Loại ván & Mã hãng" }
                                            th.c scope="col" { "Khổ tấm" }
                                            th.r scope="col" { "Chi tiết" }
                                            th.r scope="col" { "DT tinh" }
                                            th.r.oak-h scope="col" { "Số tấm" }
                                            th.r scope="col" { "Hao hụt thực" }
                                            th.r.von-h.noibo scope="col" { "Đơn giá (đ)" }
                                            th.r.von-h.noibo scope="col" { "Thành tiền mua (đ)" }
                                            th.c.noprint scope="col" { "Sơ đồ" }
                                        }
                                    }
                                    tbody {
                                        @for (idx, b) in p.boards.iter().enumerate() {
                                            @let pieces_n: i64 = b.rows.iter().map(|r| r.part.qty).sum();
                                            @let hex = swatch_hex(&q.book, &b.color_id);
                                            @let color_lbl = b.color.as_deref().unwrap_or("Không khai màu");
                                            tr.vt-open-board data-open-board=(idx) tabindex="0" {
                                                td.rn { (idx + 1) }
                                                td.c { (icons::color_swatch(hex, color_lbl)) }
                                                td {
                                                    b.vt-bname { (b.title()) }
                                                    span.vt-bsub {
                                                        @if b.board.by_area { "Đặt gia công theo m²" }
                                                        @else if b.grain { "Khóa chiều vân dọc " (b.board.sheet_l) " mm · dày " (b.board.thickness) " mm" }
                                                        @else { "Xoay tự do tối ưu tấm · dày " (b.board.thickness) " mm" }
                                                    }
                                                }
                                                td.c {
                                                    @if b.board.by_area { "Theo m²" }
                                                    @else { (b.board.sheet_l) "×" (b.board.sheet_w) }
                                                }
                                                td.r { (pieces_n) }
                                                td.r { (fmt_fixed(m2(b.area_mm2), 2)) " m²" }
                                                @if b.board.by_area {
                                                    td.r colspan="2" { span.pill.pill-mute { "đặt theo m²" } }
                                                    td.r.von-c.noibo { (fmt_money(b.unit_price)) }
                                                    td.r.von-b.noibo { (fmt_money(b.area_cost())) }
                                                } @else if b.skipped {
                                                    td.r colspan="2" { span.pill.pill-bad { "Quá nhiều chi tiết để xếp tự động, hãy tách báo giá" } }
                                                    td.r.von-c.noibo { (fmt_money(b.unit_price)) }
                                                    td.r.von-b.noibo { "—" }
                                                } @else {
                                                    td.r { span.pill.pill-oak { (b.sheets()) " tấm" } }
                                                    td.r {
                                                        @if let Some(w) = b.waste_pct() {
                                                            span class=(waste_class(w, r.waste_pct)) { (fmt_dec(w)) "%" }
                                                        } @else { "—" }
                                                    }
                                                    td.r.von-c.noibo { (fmt_money(b.unit_price)) }
                                                    td.r.von-b.noibo { (fmt_money(b.purchase())) }
                                                }
                                                td.c.noprint {
                                                    button.vt-go type="button" data-open-board=(idx) { "Xem cắt →" }
                                                }
                                            }
                                        }
                                    }
                                    tfoot {
                                        tr {
                                            td.rn { "Σ" }
                                            td colspan="3" { "Tổng cộng ván (" (p.boards.len()) " nhóm)" }
                                            td.r { (total_pieces) }
                                            td.r { (fmt_fixed(total_area, 2)) " m²" }
                                            td.r { @if total_sheets > 0 { span.pill.pill-oak { (total_sheets) " tấm" } } @else { "—" } }
                                            td.r {
                                                @if let Some(e) = eff {
                                                    span.pill.pill-ok { "Dùng " (fmt_dec(e)) "%" }
                                                }
                                            }
                                            td.r.noibo {}
                                            td.r.von-b.noibo { (fmt_money(boards_cost)) " đ" }
                                            td.noprint {}
                                        }
                                    }
                                }
                            }
                            div.vt-cmp.noibo {
                                span {
                                    "Giá vốn trong báo giá đang tính " b { (fmt_money(est)) " đ" }
                                    " tiền ván (hao hụt " (fmt_dec(r.waste_pct)) "%); mua nguyên tấm theo sơ đồ cắt là "
                                    b { (fmt_money(buy)) " đ" } "."
                                }
                                @if buy > est {
                                    span.pill.pill-warn { "Chênh +" (fmt_money(buy - est)) " đ do mua chẵn tấm · nên tận dụng tấm dư hoặc tăng % hao hụt cho công trình nhỏ" }
                                }
                            }
                        }

                        div.two.vt-ov-two {
                            section.card.vt-card {
                                div.vt-card-hd {
                                    h2 { (icons::ruler()) "Nẹp dán cạnh" }
                                    span.vt-card-hint { "Gồm +" (fmt_dec(r.edge_waste_pct)) "% hao hụt dán máy" }
                                }
                                @if p.edges.is_empty() {
                                    p.vt-empty-sub { "Không cần nẹp dán cạnh." }
                                } @else {
                                    div.xl-wrap role="region" aria-label="Bảng nẹp dán cạnh" tabindex="0" {
                                        table.xl.vt-tbl {
                                            thead {
                                                tr {
                                                    th.rn scope="col" { "#" }
                                                    th scope="col" { "Loại nẹp & Màu" }
                                                    th.r scope="col" { "Cần mua" }
                                                    th.r.von-h.noibo scope="col" { "Đơn giá" }
                                                    th.r.von-h.noibo scope="col" { "Thành tiền" }
                                                }
                                            }
                                            tbody {
                                                @for (idx, e) in p.edges.iter().enumerate() {
                                                    @let hex = swatch_hex(&q.book, &e.color_id);
                                                    @let lbl = e.color.as_deref().unwrap_or(&e.edge.name);
                                                    tr {
                                                        td.rn { (idx + 1) }
                                                        td {
                                                            span.vt-inline-sw {
                                                                (icons::color_swatch(hex, lbl))
                                                                b { (e.title()) }
                                                            }
                                                        }
                                                        td.r { b { (fmt_fixed(e.buy_m(r), 1)) " m" } }
                                                        td.r.von-c.noibo { (fmt_money(e.unit_price)) }
                                                        td.r.von-b.noibo { (fmt_money(e.cost(r))) }
                                                    }
                                                }
                                            }
                                            tfoot {
                                                tr {
                                                    td.rn { "Σ" }
                                                    td { "Tổng cộng nẹp" }
                                                    td.r { (fmt_fixed(total_edge_m, 1)) " m" }
                                                    td.r.noibo {}
                                                    td.r.von-b.noibo { (fmt_money(edges_cost)) " đ" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            section.card.vt-card {
                                div.vt-card-hd {
                                    h2 { (icons::wrench()) "Phụ kiện" }
                                    span.vt-card-hint { (p.hardware.len()) " hạng mục" }
                                }
                                @if p.hardware.is_empty() {
                                    p.vt-empty-sub { "Chưa phát sinh phụ kiện trong các mục bóc tách." }
                                } @else {
                                    div.xl-wrap role="region" aria-label="Bảng phụ kiện" tabindex="0" {
                                        table.xl.vt-tbl {
                                            thead {
                                                tr {
                                                    th.rn scope="col" { "#" }
                                                    th scope="col" { "Tên phụ kiện" }
                                                    th.r scope="col" { "SL" }
                                                    th.r.von-h.noibo scope="col" { "Đơn giá" }
                                                    th.r.von-h.noibo scope="col" { "Thành tiền" }
                                                }
                                            }
                                            tbody {
                                                @for (idx, (h, n)) in p.hardware.iter().enumerate() {
                                                    tr {
                                                        td.rn { (idx + 1) }
                                                        td { b { (h.name) } }
                                                        td.r { b { (n) } " " (h.unit) }
                                                        td.r.von-c.noibo { (fmt_money(h.price)) }
                                                        td.r.von-b.noibo { (fmt_money(h.price * *n)) }
                                                    }
                                                }
                                            }
                                            tfoot {
                                                tr {
                                                    td.rn { "Σ" }
                                                    td { "Tổng cộng phụ kiện" }
                                                    td.r { (p.hardware.len()) " loại" }
                                                    td.r.noibo {}
                                                    td.r.von-b.noibo { (fmt_money(hw_cost)) " đ" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // ==================== TAB 2: SƠ ĐỒ CẮT & BẢNG CẮT ====================
                section.vt-panel id="vt-panel-cut" role="tabpanel" aria-labelledby="vt-tab-cut" hidden {
                    div.vt-panel-in {
                        // Dải chọn loại ván & màu hãng
                        div.vt-bpills.noprint role="tablist" aria-label="Chọn nhóm ván" {
                            @for (idx, b) in p.boards.iter().enumerate() {
                                @let hex = swatch_hex(&q.book, &b.color_id);
                                @let lbl = b.color.as_deref().unwrap_or(&b.board.name);
                                button.vt-bpill type="button" role="tab" aria-selected=(if idx == 0 { "true" } else { "false" }) data-vt-board=(idx) {
                                    (icons::color_swatch(hex, lbl))
                                    span.vt-bpill-t { (b.title()) }
                                    span.vt-bpill-s {
                                        @if b.board.by_area { "Theo m²" }
                                        @else if b.skipped { "Chưa xếp" }
                                        @else if let Some(e) = b.efficiency_pct() { (b.sheets()) " tấm · " (fmt_dec(e)) "%" }
                                        @else { (b.sheets()) " tấm" }
                                    }
                                }
                            }
                        }

                        // Thanh lọc tủ, tìm mã chi tiết và chuyển bố cục
                        div.vt-fbar.noprint {
                            div.vt-cpills role="group" aria-label="Lọc theo tủ" {
                                button.vt-cpill.active type="button" data-vt-cab="all" { "Tất cả" }
                                @for u in &p.units {
                                    button.vt-cpill type="button" data-vt-cab=(u.code) { (short_cabinet_label(u)) }
                                }
                            }
                            div.vt-fbar-r {
                                label.vt-search {
                                    (icons::search())
                                    input id="vt-search" type="search" placeholder="Tìm mã T1-01, hồi, cánh…" aria-label="Tìm chi tiết cắt" autocomplete="off";
                                }
                                div.vt-seg role="group" aria-label="Chế độ hiển thị cắt ván" {
                                    button.active type="button" data-vt-mode="split" title="Chia đôi sơ đồ và bảng cắt" { (icons::split_view()) span { "Chia đôi" } }
                                    button type="button" data-vt-mode="cad" title="Xem sơ đồ cắt khổ lớn" { (icons::layout_grid()) span { "Sơ đồ" } }
                                    button type="button" data-vt-mode="tbl" title="Chỉ xem bảng cắt Excel" { (icons::layout_list()) span { "Bảng cắt" } }
                                }
                            }
                        }

                        @for (idx, b) in p.boards.iter().enumerate() {
                            (board_pane(q, b, idx))
                        }
                    }
                }

                // ==================== TAB 3: NẸP & PHỤ KIỆN CHI TIẾT ====================
                section.vt-panel.noprint id="vt-panel-supplies" role="tabpanel" aria-labelledby="vt-tab-supplies" hidden {
                    div.vt-panel-in {
                        @let join_count = p.hardware.iter().filter(|(h, _)| h.id.starts_with("lk-")).count();
                        @let hw_func_count = p.hardware.len() - join_count;
                        div.vt-fbar {
                            div.vt-cpills role="group" aria-label="Lọc nhóm vật tư phụ" {
                                button.vt-cpill.active type="button" data-sup-cat="all" { "Tất cả (" (supplies_count) ")" }
                                @if !p.edges.is_empty() {
                                    button.vt-cpill type="button" data-sup-cat="edge" { "Nẹp dán cạnh (" (p.edges.len()) ")" }
                                }
                                @if hw_func_count > 0 {
                                    button.vt-cpill type="button" data-sup-cat="hw" { "Phụ kiện (" (hw_func_count) ")" }
                                }
                                @if join_count > 0 {
                                    button.vt-cpill type="button" data-sup-cat="join" { "Ốc vít & liên kết (" (join_count) ")" }
                                }
                            }
                            span.vt-card-hint { "Tích ô “Đã đặt” để đánh dấu tiến độ nhập vật tư (lưu trên trình duyệt máy này)" }
                        }

                        section.card.vt-card {
                            div.vt-card-hd {
                                h2 { (icons::wrench()) "Bảng kê đặt mua Nẹp dán cạnh & Phụ kiện" }
                                span.vt-card-hint.noibo { "Tổng nẹp + phụ kiện: " b.von { (fmt_money(edges_cost + hw_cost)) " đ" } }
                            }
                            @if supplies_count == 0 {
                                p.vt-empty-sub { "Chưa có nẹp dán cạnh hoặc phụ kiện nào phát sinh." }
                            } @else {
                                div.xl-wrap role="region" aria-label="Bảng kê đặt mua nẹp và phụ kiện" tabindex="0" {
                                    table.xl.vt-tbl.vt-sup-tbl {
                                        thead {
                                            tr {
                                                th.rn scope="col" { "#" }
                                                th.c scope="col" { "Đã đặt" }
                                                th scope="col" { "Nhóm" }
                                                th scope="col" { "Tên vật tư / Mã màu" }
                                                th.r scope="col" { "Tinh" }
                                                th.r.oak-h scope="col" { "Cần mua" }
                                                th.c scope="col" { "ĐVT" }
                                                th.r.von-h.noibo scope="col" { "Đơn giá (đ)" }
                                                th.r.von-h.noibo scope="col" { "Thành tiền (đ)" }
                                            }
                                        }
                                        tbody {
                                            @for (idx, e) in p.edges.iter().enumerate() {
                                                @let hex = swatch_hex(&q.book, &e.color_id);
                                                @let lbl = e.color.as_deref().unwrap_or(&e.edge.name);
                                                @let buy_key = format!("e:{}:{}", e.edge.id, e.color_id);
                                                tr data-sup-row="edge" {
                                                    td.rn { (idx + 1) }
                                                    td.c.vt-chk {
                                                        input type="checkbox" data-buy-key=(buy_key) aria-label={ "Đã đặt " (e.title()) };
                                                    }
                                                    td { span.pill.pill-edge { "Nẹp cạnh" } }
                                                    td {
                                                        span.vt-inline-sw {
                                                            (icons::color_swatch(hex, lbl))
                                                            b { (e.title()) }
                                                        }
                                                    }
                                                    td.r { (fmt_fixed(e.net_m(), 1)) " m" }
                                                    td.r { b { (fmt_fixed(e.buy_m(r), 1)) } }
                                                    td.c { "m" }
                                                    td.r.von-c.noibo { (fmt_money(e.unit_price)) }
                                                    td.r.von-b.noibo { (fmt_money(e.cost(r))) }
                                                }
                                            }
                                            @for (idx, (h, n)) in p.hardware.iter().enumerate() {
                                                @let is_join = h.id.starts_with("lk-");
                                                @let cat = if is_join { "join" } else { "hw" };
                                                @let buy_key = format!("h:{}", h.id);
                                                tr data-sup-row=(cat) {
                                                    td.rn { (p.edges.len() + idx + 1) }
                                                    td.c.vt-chk {
                                                        input type="checkbox" data-buy-key=(buy_key) aria-label={ "Đã đặt " (h.name) };
                                                    }
                                                    td {
                                                        @if is_join { span.pill.pill-ok { "Liên kết" } }
                                                        @else { span.pill.pill-oak { (h.kind.label()) } }
                                                    }
                                                    td { b { (h.name) } }
                                                    td.r { (n) }
                                                    td.r { b { (n) } }
                                                    td.c { (h.unit) }
                                                    td.r.von-c.noibo { (fmt_money(h.price)) }
                                                    td.r.von-b.noibo { (fmt_money(h.price * *n)) }
                                                }
                                            }
                                        }
                                        tfoot {
                                            tr {
                                                td.rn { "Σ" }
                                                td {}
                                                td colspan="5" { "Tổng cộng Nẹp dán cạnh & Phụ kiện (" (supplies_count) " mục)" }
                                                td.r.noibo {}
                                                td.r.von-b.noibo { (fmt_money(edges_cost + hw_cost)) " đ" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Hộp thoại phóng to sơ đồ cắt xưởng (native <dialog> chuẩn Modern Web Guidance)
                dialog.vt-dlg.noprint id="vt-zoom-dlg" closedby="any" aria-labelledby="vt-zoom-title" {
                    div.vt-dlg-hd {
                        div.vt-dlg-hl {
                            h1 id="vt-zoom-title" { "Sơ đồ cắt xưởng" }
                            span.pill.pill-oak id="vt-zoom-qty" {}
                            span.vt-card-hint id="vt-zoom-dims" {}
                        }
                        div.vt-dlg-hr {
                            button.vt-tog.on type="button" data-zoom-tog="grain" { "→ Chiều vân" }
                            button.vt-tog.on type="button" data-zoom-tog="edge" { "Cạnh dán nẹp" }
                            button.vt-tog.on type="button" data-zoom-tog="offcut" { "Phần dư" }
                            button.btn.icon-btn.sm id="vt-zoom-prev" type="button" title="Sơ đồ trước (←)" aria-label="Sơ đồ trước" { (icons::arrow_left()) }
                            button.btn.icon-btn.sm id="vt-zoom-next" type="button" title="Sơ đồ sau (→)" aria-label="Sơ đồ sau" {
                                svg.ic.ic-sm viewBox="0 0 24 24" aria-hidden="true" {
                                    line x1="5" y1="12" x2="19" y2="12" {}
                                    polyline points="12 5 19 12 12 19" {}
                                }
                            }
                            button.btn.icon-btn.sm type="button" data-zoom-close="1" title="Đóng (Esc)" aria-label="Đóng" autofocus { (icons::x_mark()) }
                        }
                    }
                    div.vt-dlg-body {
                        div.vt-zoom-stage {
                            div.vt-zoom-canvas id="vt-zoom-svg" {}
                            div.vt-legend {
                                span.vt-leg-i { span.vt-leg-edge {} "Cạnh có dán nẹp" }
                                span.vt-leg-i { span.vt-leg-nt {} "Khoét góc chữ L" }
                                span.vt-leg-i { span.vt-leg-off {} "Phần ván dư" }
                                span.vt-leg-i { b.vt-leg-g { "→" } "Chiều vân gỗ" }
                                span.vt-leg-tip { "Bấm vào từng chi tiết trên sơ đồ để tra thông số cắt & dán cạnh · Phím ← / → để chuyển sơ đồ" }
                            }
                        }
                        aside.vt-zoom-side {
                            section.card.vt-card {
                                div.vt-card-hd {
                                    h3 { "Chi tiết đang chọn" }
                                    span.vt-code-tag id="vt-in-code" { "—" }
                                }
                                table.vt-kv {
                                    tbody {
                                        tr { th scope="row" { "Tên chi tiết" } td id="vt-in-name" { "Bấm một chi tiết trên sơ đồ" } }
                                        tr { th scope="row" { "Hạng mục" } td id="vt-in-item" { "—" } }
                                        tr { th scope="row" { "Thành phẩm" } td id="vt-in-fin" { "—" } }
                                        tr { th scope="row" { "Khổ cắt" } td.vt-kv-cut id="vt-in-cut" { "—" } }
                                        tr { th scope="row" { "Số lượng" } td id="vt-in-qty" { "—" } }
                                        tr { th scope="row" { "Dán cạnh" } td id="vt-in-edge" { "—" } }
                                        tr { th scope="row" { "Gia công" } td id="vt-in-cnc" { "—" } }
                                    }
                                }
                                div.vt-mini-wrap {
                                    div.vt-mini-cap { "Minh hoạ 4 cạnh dán nẹp (đỏ cam)" }
                                    svg id="vt-mini-edge" viewBox="0 0 220 92" role="img" aria-label="Minh họa cạnh dán nẹp" {}
                                    @if q.id != 0 || q.design.is_some() {
                                        a.btn.vt-mini-link href=(drawings_href) { (icons::blueprint()) "Mở bản vẽ sản xuất" }
                                    }
                                }
                            }
                            section.card.vt-card {
                                div.vt-card-hd {
                                    h3 { "Danh sách sơ đồ" }
                                    span.vt-card-hint id="vt-zoom-count" {}
                                }
                                div.vt-thumbs id="vt-zoom-thumbs" {}
                            }
                        }
                    }
                }
            }
        }
    };
    page(&format!("Vật tư {}", q.code()), if q.id == 0 { Tab::Design } else { Tab::Quotes }, body)
}

fn board_pane(q: &Quote, b: &BoardPlan, idx: usize) -> Html {
    let r = &q.book.rates;
    let (sl, sw) = (b.board.sheet_l, b.board.sheet_w);
    let groups = grouped_sheets(b);
    let has_sheets = !groups.is_empty();
    let hex = swatch_hex(&q.book, &b.color_id);
    let color_lbl = b.color.as_deref().unwrap_or(&b.board.name);
    let pieces_n: i64 = b.rows.iter().map(|x| x.part.qty).sum();

    html! {
        div.vt-board-pane.cut data-board-idx=(idx) data-board-title=(b.title()) data-sl=(sl) data-sw=(sw) data-grain=(if b.grain { "1" } else { "0" }) hidden[idx > 0] {
            // Tiêu đề khi in A4
            h2.vt-print-hd {
                (b.title())
                @if !b.board.by_area {
                    small { " · " (sl) "×" (sw) " mm · " (b.sheets()) " tấm" }
                }
            }

            // Thanh thông tin nhóm ván đang chọn
            div.vt-bmeta.noprint {
                div.vt-bmeta-l {
                    (icons::color_swatch(hex, color_lbl))
                    b { (b.title()) }
                    @if !b.board.by_area {
                        span.vt-chip { (sl) " × " (sw) " mm" }
                        @if b.grain { span.vt-chip.oak { "→ Vân dọc " (sl) } }
                        @else { span.vt-chip { "↻ Xoay tự do" } }
                    } @else {
                        span.vt-chip { "Đặt theo m²" }
                    }
                }
                div.vt-bmeta-r {
                    span.vt-card-hint {
                        (pieces_n) " chi tiết · " (fmt_fixed(m2(b.area_mm2), 2)) " m²"
                        @if !b.board.by_area { " · mạch cưa " (r.kerf) " mm · xén biên " (r.trim) " mm" }
                    }
                    @if let Some(e) = b.efficiency_pct() {
                        span.pill.pill-ok { "Dùng " (fmt_dec(e)) "%" }
                    }
                }
            }

            @if let Some(plan) = &b.plan && !plan.too_big.is_empty() {
                div.vt-alert {
                    (icons::alert())
                    span {
                        "Không cắt được vì lớn hơn khổ tấm: "
                        (plan.too_big.iter().map(|t| format!("{}×{} {}", mm10(b.rows[*t].cut[0]), mm10(b.rows[*t].cut[1]), b.rows[*t].part.name)).collect::<Vec<_>>().join("; "))
                    }
                }
            }
            @if b.skipped {
                div.vt-alert {
                    (icons::alert())
                    span { "Quá nhiều chi tiết để xếp tự động, hãy tách báo giá." }
                }
            }

            div class=(if has_sheets { "vt-split" } else { "vt-split no-plan" }) {
                // Cột trái: Các sơ đồ cắt CAD
                @if has_sheets {
                    div.vt-cad-col {
                        div.vt-cad-grid.sheets {
                            @for (n, (pieces, count, used)) in groups.iter().enumerate() {
                                @let pct = (*used * 100 / (sl * sw).max(1)).min(100);
                                figure.vt-sheet data-sheet-idx=(n) data-sheet-qty=(count) data-sheet-pct=(pct) data-sheet-pieces=(pieces.len()) {
                                    figcaption.vt-sheet-hd {
                                        div.vt-sheet-hl {
                                            b { "Sơ đồ " (n + 1) }
                                            @if *count > 1 { span.pill.pill-oak { "× " (count) " tấm" } }
                                            small { (sl) "×" (sw) " mm" }
                                        }
                                        div.vt-sheet-hr {
                                            span.vt-util {
                                                "Dùng " (pct) "%"
                                                progress.pbar.sm value=(pct) max="100" aria-label={ "Hiệu suất sơ đồ " (n + 1) } {}
                                            }
                                            button.btn.icon-btn.sm.vt-zoom-btn.noprint type="button" data-zoom-board=(idx) data-zoom-sheet=(n) title={ "Phóng to sơ đồ " (n + 1) } aria-label={ "Phóng to sơ đồ " (n + 1) } {
                                                (icons::zoom_in())
                                            }
                                        }
                                    }
                                    svg.cad-svg viewBox={ "0 0 " (sl) " " (sw) } role="img" aria-label={ "Sơ đồ cắt " (n + 1) } {
                                        rect.sheet width=(sl) height=(sw) rx="6" {}
                                        rect.sheet-hatch width=(sl) height=(sw) rx="6" {}
                                        @for (tag, x, y, l, w) in pieces {
                                            @let [x, y, l, w] = [x, y, l, w].map(|v| *v as f64 / 10.0);
                                            @let row = &b.rows[*tag];
                                            @let unrotated = (l * 10.0).round() as i64 == row.cut[0];
                                            @let (eb_top, eb_bot, eb_left, eb_right) = if b.board.by_area {
                                                (false, false, false, false)
                                            } else if unrotated {
                                                (row.band[1], row.band[0], row.band[2], row.band[3])
                                            } else {
                                                (row.band[2], row.band[3], row.band[0], row.band[1])
                                            };
                                            @let [nl, nw] = row.part.notch;
                                            @let (a, h) = if unrotated { (nl as f64, nw as f64) } else { (nw as f64, nl as f64) };
                                            @let (long, short) = (l.max(w), l.min(w));
                                            @let code = &row.code;
                                            @let label = if long >= 340.0 { format!("{code} · {}×{}", mm10((l * 10.0).round() as i64), mm10((w * 10.0).round() as i64)) } else { code.clone() };
                                            @let size = (short * 0.62).min(long * 1.32 / label.chars().count().max(1) as f64).clamp(18.0, 52.0);
                                            @let (cx, cy) = if w > l { (x + (l - a) / 2.0, y + w / 2.0) } else { (x + l / 2.0, y + (w - h) / 2.0) };
                                            g.pc-g data-code=(code) data-unit=(row.unit_code) data-tag=(tag) tabindex="0" {
                                                rect.pc x=(x) y=(y) width=(l) height=(w) rx="3" {}
                                                @if eb_top { line.eb x1=(x + 3.0) y1=(y + 5.0) x2=(x + l - 3.0) y2=(y + 5.0) {} }
                                                @if eb_bot { line.eb x1=(x + 3.0) y1=(y + w - 5.0) x2=(x + l - 3.0) y2=(y + w - 5.0) {} }
                                                @if eb_left { line.eb x1=(x + 5.0) y1=(y + 3.0) x2=(x + 5.0) y2=(y + w - 3.0) {} }
                                                @if eb_right { line.eb x1=(x + l - 5.0) y1=(y + 3.0) x2=(x + l - 5.0) y2=(y + w - 3.0) {} }
                                                @if nl > 0 {
                                                    rect.nt x=(x + l - a) y=(y + w - h) width=(a) height=(h) {}
                                                }
                                                @if b.grain && w >= 220.0 && l >= 360.0 {
                                                    @let gy = y + w - 38.0;
                                                    path.grain-mark d={ "M" (x + l / 2.0 - 48.0) " " (gy) " h96 m-13 -9 l13 9 l-13 9" } {}
                                                }
                                                text x=(cx) y=(cy) font-size=(size) transform=[(w > l).then(|| format!("rotate(-90 {cx} {cy})"))] { (label) }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div.vt-sel-bar.noprint data-sel-bar=(idx) {
                            span.vt-sel-txt { "Rê chuột hoặc bấm vào chi tiết trên sơ đồ hoặc bảng cắt để đối chiếu trực tiếp." }
                            button.btn.sm.vt-zoom-btn type="button" data-zoom-board=(idx) data-zoom-sheet="0" {
                                (icons::zoom_in()) "Phóng to"
                            }
                        }

                        div.vt-legend.noprint {
                            span.vt-leg-i { span.vt-leg-edge {} "Cạnh dán nẹp" }
                            span.vt-leg-i { span.vt-leg-nt {} "Khoét góc chữ L" }
                            span.vt-leg-i { span.vt-leg-off {} "Phần ván dư" }
                            @if b.grain { span.vt-leg-i { b.vt-leg-g { "→" } "Chiều vân dọc" } }
                        }
                    }
                }

                // Cột phải: Bảng cắt chi tiết kiểu Excel đồng bộ
                div.vt-cut-col {
                    section.card.vt-card.vt-cut-card {
                        div.vt-card-hd.noprint {
                            h3 { "Bảng cắt chi tiết" }
                            span.vt-card-hint { (b.rows.len()) " dòng · " (pieces_n) " tấm" }
                        }
                        div.xl-wrap role="region" aria-label={ "Bảng cắt " (b.title()) } tabindex="0" {
                            table.xl.vt-tbl.vt-cut-tbl {
                                thead {
                                    tr {
                                        th.rn scope="col" { "#" }
                                        th scope="col" { "Mã" }
                                        th scope="col" { "Chi tiết" }
                                        th.r scope="col" { "Thành phẩm" }
                                        th.r.oak-h scope="col" {
                                            "Cắt dài"
                                            @if b.grain { " →" }
                                        }
                                        th.r.oak-h scope="col" { "Cắt rộng" }
                                        th.c scope="col" { "SL" }
                                        th scope="col" { "Dán cạnh" }
                                    }
                                }
                                tbody {
                                    @for (r_idx, row) in b.rows.iter().enumerate() {
                                        @let e_chip = edge_chip(row, b.board.by_area);
                                        @let e_full = if b.board.by_area { "—".to_string() } else { row.part.edge_note() };
                                        @let has_cnc = row.part.cnc > 0 || row.part.style != DoorStyle::Flat;
                                        @let c_note = cnc_note(row);
                                        @let b_mask = band_mask(row.band, b.board.by_area);
                                        @let search_key = format!("{} {} {}", row.code, row.part.name, row.item).to_lowercase();
                                        tr.vt-cut-row
                                            data-code=(row.code)
                                            data-unit=(row.unit_code)
                                            data-name=(row.part.name)
                                            data-item=(row.item)
                                            data-fin={ (row.part.l) "×" (row.part.w) }
                                            data-cut={ (mm10(row.cut[0])) "×" (mm10(row.cut[1])) }
                                            data-qty=(row.part.qty)
                                            data-edge=(e_full)
                                            data-band=(b_mask)
                                            data-cnc=(c_note)
                                            data-search=(search_key)
                                            tabindex="0"
                                        {
                                            td.rn { (r_idx + 1) }
                                            td.ma { span.vt-code-tag { (row.code) } }
                                            td {
                                                b.vt-pname { (row.part.name) }
                                                @if has_cnc { span.pill.pill-cnc { "CNC" } }
                                                @if row.part.notch != [0, 0] { span.pill.pill-cnc { "Chữ L" } }
                                                span.vt-bsub { (row.item) }
                                            }
                                            td.r { (row.part.l) "×" (row.part.w) }
                                            td.r { b { (mm10(row.cut[0])) } }
                                            td.r { b { (mm10(row.cut[1])) } }
                                            td.c { (row.part.qty) }
                                            td {
                                                @if e_chip == "—" { span.mute { "—" } }
                                                @else { span.pill.pill-edge title=(e_full) { (e_chip) } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

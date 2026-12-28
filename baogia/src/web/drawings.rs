//! Bản vẽ sản xuất: hình lắp ráp tách rời, bản khoan từng tấm và tem dán. Mọi hình là SVG
//! dựng ngay trên máy chủ, đơn vị là mm trên giấy A4 ngang.

use super::{icons, ui::*};
use crate::{calc::*, form::{MillKind, bounds}, joinery::*, model::*, production::*};
use maud::{Html, html};
use std::fmt::Write;

/// Chỉ xem một phần: một tủ theo số hiệu, tủ chứa vật 3D, hoặc toàn bộ khi in (`all=1`).
#[derive(Default, serde::Deserialize)]
pub struct Only {
    #[serde(default)]
    pub tu: String,
    #[serde(default)]
    pub vat: String,
    #[serde(default)]
    pub all: Option<u8>,
}

impl Only {
    fn has(&self, u: &Cabinet) -> bool {
        (self.tu.is_empty() || self.tu == u.code) && (self.vat.is_empty() || u.src.iter().any(|s| s.strip_prefix('o') == Some(&self.vat)))
    }
    fn any(&self) -> bool {
        !self.tu.is_empty() || !self.vat.is_empty()
    }
    fn show_all(&self) -> bool {
        self.all == Some(1)
    }
    fn query(&self) -> String {
        match (self.tu.as_str(), self.vat.as_str()) {
            ("", "") => String::new(),
            ("", v) => format!("?vat={}", v.parse::<u32>().unwrap_or(0)),
            (t, _) => format!("?tu=T{}", t.trim_start_matches('T').parse::<u32>().unwrap_or(0)),
        }
    }
}

fn short_cab_name(u: &Cabinet) -> String {
    let name = u.item.split(" · ").nth(1).unwrap_or(&u.item);
    let clean = name.split_once(". ").map_or(name, |(_, rest)| rest);
    format!("{} · {}", u.code, clean)
}

fn home(q: &Quote) -> String {
    match q.design {
        Some(d) if q.id == 0 => format!("/thiet-ke/{d}"),
        _ => format!("/bao-gia/{}", q.id),
    }
}

fn frame(q: &Quote, title: &str, body: Html) -> Html {
    page(&format!("{title} {}", q.code()), if q.id == 0 { Tab::Design } else { Tab::Quotes }, body)
}

pub fn page_of(q: &Quote, p: &Production, only: &Only) -> Html {
    let (base, query) = (home(q), only.query());
    let default_first = !only.any() && !only.show_all() && p.units.len() > 1;
    let units: Vec<&Cabinet> = if default_first {
        p.units.iter().take(1).collect()
    } else {
        p.units.iter().filter(|u| only.has(u)).collect()
    };
    let clash: Vec<String> = units.iter().flat_map(|u| u.drilled.clashes.iter().map(|(k, c)| format!("{} {}: {c}", u.code_of(*k), u.drilled.blanks[*k].name))).collect();
    let cuts = p.units.iter().filter(|u| u.drilled.blanks.iter().any(|b| !b.holes.is_empty() || !b.slots.is_empty())).count();
    frame(q, "Bản vẽ sản xuất", html! {
        div.bar.noprint {
            div.titled {
                a.btn.icon-btn href=(base) title=(if q.id == 0 { "Quay lại thiết kế" } else { "Quay lại báo giá" }) aria-label="Quay lại" { (icons::arrow_left()) }
                h1 { "Bản vẽ sản xuất · " (q.code()) }
            }
            div.actions {
                a.btn href={ (base) (if q.id == 0 { "/vat-tu" } else { "/san-xuat" }) } { (icons::scissors()) "Vật tư & cắt ván" }
                a.btn href={ (base) "/tem" (query) } { (icons::tag()) "Tem dán tấm" }
                a.btn href={ (base) (if q.id == 0 { "/vat-tu" } else { "/san-xuat" }) "/excel" } { (icons::excel()) "Tải Excel" }
                button.primary data-print="1" { (icons::printer()) "In" }
            }
        }
        @if units.is_empty() {
            div.empty { p { "Chưa có tủ, kệ, giường, bàn nào có “Bóc tách cấu tạo” nên chưa có gì để vẽ." } @if only.any() { p { a href={ (base) "/ban-ve" } { "Xem tủ đầu tiên" } } } }
        } @else {
            div.noprint {
                @if !clash.is_empty() { div.note.lo { "Có " (clash.len()) " chỗ lỗ đụng nhau, cần sửa cỡ tủ hoặc quy cách khoan trước khi sản xuất: " (clash.join("; ")) "." } }
                @if !p.without_spec.is_empty() && !only.any() { p.mute { "Không có bản vẽ vì không bóc tách: " (p.without_spec.join("; ")) "." } }
                @if p.units.len() > 1 { nav.tabs.bv-tabs aria-label="Chọn tủ" {
                    @for (idx, u) in p.units.iter().enumerate() {
                        @let active = if default_first { idx == 0 } else { only.any() && only.has(u) };
                        a href={ (base) "/ban-ve?tu=" (u.code) } title=(u.item) aria-current=[active.then_some("page")] { (short_cab_name(u)) }
                    }
                    a.bv-all href={ (base) "/ban-ve?all=1" } aria-current=[only.show_all().then_some("page")] title="Hiển thị toàn bộ các tủ cùng lúc để in một lượt" {
                        (icons::printer()) "Xem tất cả (" (p.units.len()) ") để in"
                    }
                } }
                details.card.doc open[cuts > 0 && units.len() == 1] {
                    summary { "Cách đọc bản vẽ và những việc phải kiểm trước khi khoan" }
                    ul {
                        li { "Góc 0 ở " b { "góc trái dưới" } " của hình, đo trên tấm " b { "đã dán nẹp" } ". Cạnh vẽ nét đậm là cạnh dán nẹp, thường là mép trước của tủ." }
                        li { "Hình nhìn thẳng vào mặt có nhiều lỗ. Lỗ nét liền ở mặt này; lỗ nét đứt ở mặt sau hoặc ở cạnh tấm, tọa độ vẫn đo từ cùng góc 0." }
                        li { "Khổ cắt đã trừ độ dày nẹp" @if q.book.join.premill > 0 { " và cộng phần máy dán cạnh phay bớt " (mm10(q.book.join.premill)) " mm mỗi cạnh" } ". Độ dày nẹp chỉnh ở Bảng giá → Nẹp." }
                        li { "Quy cách khoan đang dùng: " (rules(&q.book.join)) ". Đổi ở " @if q.id == 0 { "Cài đặt → Liên kết & khoan CNC" } @else { "“Thiết lập riêng cho báo giá này” trong báo giá" } "." }
                        li { b { "Trước khi khoan hàng loạt" } ": đối chiếu với dưỡng của đúng loại ốc cam, bản lề, ray đang dùng và cắt thử một tủ." }
                    }
                }
            }
            @for u in units { (unit(q, u)) }
        }
    })
}

fn rules(j: &Joinery) -> String {
    let kind = match j.kind {
        JoinKind::Cam => format!("ốc cam 15 mm, tâm cách cạnh {} mm, kèm chốt gỗ 8 mm", j.cam_b),
        k => k.label().to_lowercase(),
    };
    format!("{kind}; liên kết đầu cách mép {} mm; hậu {}; tâm chén bản lề cách cạnh cánh {} mm", j.margin, j.back.label().to_lowercase(), mm10(j.cup))
}

fn unit(q: &Quote, u: &Cabinet) -> Html {
    let (x, r) = (&u.exploded, &u.drilled);
    let drilled: Vec<usize> = (0..r.blanks.len()).filter(|k| !r.blanks[*k].holes.is_empty() || !r.blanks[*k].slots.is_empty()).collect();
    let mut hw = x.hardware.clone();
    if !q.book.join.count {
        hw.extend(r.hardware.iter().map(|(id, n)| (id.to_string(), *n)));
    }
    let [w, d, h] = u.size;
    html! {
        section.sx id=(u.code) {
            header.sxh {
                b.sxc { (u.code) }
                div { b { (u.item) } p { "Dài " (w) " × sâu " (d) " × cao " (h) " mm · " b { "làm " (u.count) " chiếc" } @if !q.customer.name.is_empty() { " · " (q.customer.name) } } }
                p.r { (q.code()) br; "Tất cả kích thước là mm" }
            }
            @let views = views(u);
            div.lap.nhieu[views.len() > 1] {
                @for (t, svg) in views { figure { figcaption { (t) } (Html::from_already_escaped(svg)) } }
                div.ghi {
                    @if !x.warnings.is_empty() { h3 { "Cảnh báo cấu tạo" } ul.lo { @for w in &x.warnings { li { (w) } } } }
                    @if !hw.is_empty() { h3 { "Phụ kiện cho 1 chiếc" } table.rows { tbody { @for (id, n) in &hw { tr {
                        @let h = q.book.hw(id);
                        td { (h.map_or("Ốc, chốt chưa có trong bảng giá", |h| &h.name)) } td.r { b { (n) } " " (h.map_or("", |h| &h.unit)) }
                    } } } } }
                    @if !r.notes.is_empty() { h3 { "Thợ lưu ý" } ul { @for n in &r.notes { li { (n) } } } }
                }
            }
            table.rows.ds {
                thead { tr { th { "Mã" } th { "Chi tiết" } th.r { "SL" } th { "Ván" } th.r { "Thành phẩm" } th.r { "Khổ cắt (dài theo vân × rộng)" } th { "Dán nẹp" } th.r { "Lỗ" } } }
                tbody { @for (k, b) in r.blanks.iter().enumerate() { tr {
                    td.ma { (u.code_of(k)) }
                    td { (b.name) @if !b.note.is_empty() { small.mute { " · " (b.note) } } }
                    td.r { (b.qty * u.count) }
                    td { (board_title(q, u, b)) }
                    td.r { (b.size[0]) " × " (b.size[1]) " × " (b.size[2]) } td.r { b { (mm10(b.cut[0])) " × " (mm10(b.cut[1])) } }
                    td { (bands(q, b)) }
                    td.r { @if b.holes.is_empty() && b.slots.is_empty() { "—" } @else { (b.holes.len()) @if !b.slots.is_empty() { " + rãnh" } } }
                } } }
            }
            @for k in drilled { (card(q, u, k)) }
        }
    }
}

fn blank_color_id<'a>(u: &'a Cabinet, b: &'a Blank) -> &'a str {
    if !b.color.is_empty() {
        b.color.as_str()
    } else {
        u.color_ids[if b.front { 0 } else { 1 }].as_str()
    }
}

fn board_title(q: &Quote, u: &Cabinet, b: &Blank) -> String {
    q.book.board(&b.board).map_or("⚠ chưa chọn ván".into(), |v| {
        let cid = blank_color_id(u, b);
        let show_color = !v.by_area && !q.book.color(cid).is_some_and(|col| !col.board.is_empty() && col.board != v.id);
        let cname = if !b.color.is_empty() {
            q.book.color(&b.color).map(|c| c.short_label())
        } else {
            u.colors[if b.front { 0 } else { 1 }].clone()
        };
        title(&v.name, if show_color { cname.as_deref() } else { None })
    })
}

fn bands(q: &Quote, b: &Blank) -> String {
    let e = q.book.edge(&b.edge).map_or("", |e| &e.name);
    if b.notch != [0, 0] {
        return format!("2 cạnh khoét · {e}");
    }
    let on: Vec<&str> = b.band.iter().zip(["dưới", "trên", "trái", "phải"]).filter(|(on, _)| **on).map(|(_, n)| n).collect();
    match on.len() {
        0 => "—".into(),
        4 => format!("4 cạnh · {e}"),
        _ => format!("Cạnh {} · {e}", on.join(", ")),
    }
}

// ---------------------------------------------------------------- Bản khoan

/// Một dòng của bảng lỗ: mọi điểm (x, y) trong tích hai danh sách.
struct Row {
    side: String,
    what: &'static str,
    dia: i64,
    depth: Option<i64>,
    xs: Vec<i64>,
    ys: Vec<i64>,
    z: Option<i64>,
}

/// Gom lỗ thành lưới để bảng ngắn mà không mất lỗ nào.
fn hole_rows(b: &Blank) -> Vec<Row> {
    type Key = (Side, Use, i64, i64, bool, i64);
    let mut groups: Vec<(Key, Vec<(i64, i64)>)> = vec![];
    for h in &b.holes {
        let key = (h.side, h.usage, h.dia, h.depth, h.through, h.z);
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push((h.x, h.y)),
            None => groups.push((key, vec![(h.x, h.y)])),
        }
    }
    let mut out: Vec<Row> = vec![];
    for ((side, usage, dia, depth, through, z), pts) in groups {
        let mut cols: Vec<(i64, Vec<i64>)> = vec![];
        for (x, y) in pts {
            match cols.iter_mut().find(|c| c.0 == x) {
                Some(c) => c.1.push(y),
                None => cols.push((x, vec![y])),
            }
        }
        let mut grid: Vec<(Vec<i64>, Vec<i64>)> = vec![];
        for (x, mut ys) in cols {
            ys.sort();
            match grid.iter_mut().find(|g| g.1 == ys) {
                Some(g) => g.0.push(x),
                None => grid.push((vec![x], ys)),
            }
        }
        let edge = !matches!(side, Side::Top | Side::Under);
        for (mut xs, ys) in grid {
            xs.sort();
            let (what, depth, z) = (usage.label(), (!through).then_some(depth), edge.then_some(z));
            // Hai cạnh đối nhau cùng bộ lỗ thì ghi chung một dòng.
            let twin = out.iter_mut().find(|r| edge && r.what == what && r.z == z && r.dia == dia && r.depth == depth && match side {
                Side::Right => r.side == "Cạnh trái" && r.ys == ys,
                Side::Upper => r.side == "Cạnh dưới" && r.xs == xs,
                _ => false,
            });
            match twin {
                Some(r) => {
                    r.side = if side == Side::Right { "Cạnh trái và phải" } else { "Cạnh dưới và trên" }.into();
                    if side == Side::Right { r.xs.extend(xs) } else { r.ys.extend(ys) }
                }
                None => out.push(Row { side: side.label().into(), what, dia, depth, xs, ys, z }),
            }
        }
    }
    out
}

fn letter(n: usize) -> String {
    let c = (b'A' + (n % 26) as u8) as char;
    if n < 26 { c.to_string() } else { format!("{c}{}", n / 26) }
}

fn card(q: &Quote, u: &Cabinet, k: usize) -> Html {
    let b = &u.drilled.blanks[k];
    let rows = hole_rows(b);
    let list = |v: &[i64]| v.iter().map(|v| mm10(*v)).collect::<Vec<_>>().join(" · ");
    let bad: Vec<&str> = u.drilled.clashes.iter().filter(|c| c.0 == k).map(|c| c.1.as_str()).collect();
    html! {
        div.tam {
            h3 { b.sxc { (u.code_of(k)) } " " (b.name) span { "làm " b { (b.qty * u.count) } " tấm · " (board_title(q, u, b)) } }
            p { "Thành phẩm " b { (b.size[0]) " × " (b.size[1]) " × " (b.size[2]) } " · cắt " b { (mm10(b.cut[0])) " × " (mm10(b.cut[1])) } " · nẹp: " (bands(q, b)) @if !b.note.is_empty() { " · ghi chú: " b { (b.note) } } }
            @if !bad.is_empty() { p.lo { "Cần sửa trước khi khoan: " (bad.join("; ")) } }
            div.tamin {
                (Html::from_already_escaped(drill_svg(b, &rows, q.book.effective_board_grain(&b.board, blank_color_id(u, b)))))
                table.lo-khoan { thead { tr { th {} th { "Lỗ" } th.r { "Φ" } th.r { "Sâu" } th { "X từ trái" } th { "Y từ dưới" } } }
                    tbody {
                        @for (n, r) in rows.iter().enumerate() { tr {
                            td { b { (letter(n)) } }
                            td { (r.what) @if r.side != "Mặt vẽ" { small { (r.side.to_lowercase()) @if let Some(z) = r.z { ", cách mặt vẽ " (mm10(z)) } } } }
                            td.r { (mm10(r.dia)) } td.r { (r.depth.map_or("suốt".into(), mm10)) }
                            @let edge = |a: &str| r.side.starts_with(a);
                            td { @if edge("Cạnh trái") || edge("Cạnh phải") { "tại cạnh" } @else { (list(&r.xs)) } }
                            td { @if edge("Cạnh dưới") || edge("Cạnh trên") { "tại cạnh" } @else { (list(&r.ys)) } }
                        } }
                        @for g in &b.slots { tr {
                            @let [x0, y0, x1, y1] = g.rect;
                            td {} td { "Rãnh hậu" small { (if g.top { "mặt vẽ" } else { "mặt sau" }) } } td.r { "—" } td.r { (mm10(g.depth)) }
                            td { (mm10(x0)) " → " (mm10(x1)) } td { (mm10(y0)) " → " (mm10(y1)) }
                        } }
                        @for (what, side, depth, x, y) in form_rows(b) { tr {
                            td {} td { (what) @if !side.is_empty() { small { (side) } } } td.r { "—" } td.r { (depth) } td { (x) } td { (y) }
                        } }
                    }
                }
            }
        }
    }
}

/// Các dòng khoét, bo cong, phay mặt trong bảng của một tấm: việc gì, mặt nào, sâu, X, Y.
pub fn form_rows(b: &Blank) -> Vec<(String, &'static str, String, String, String)> {
    let f = &b.form;
    let span = |a: i64, c: i64| format!("{} → {}", mm10(a), mm10(c));
    let mut out = vec![];
    for h in &f.holes {
        let r = bounds(h);
        let (a, c) = (r[2] - r[0], r[3] - r[1]);
        let round = a == c && h.iter().all(|v| (v.r * 2 - a).abs() <= 1);
        let what = if round { format!("Lỗ khoét Φ{}", mm10(a)) } else { format!("Lỗ khoét {} × {}", mm10(a), mm10(c)) };
        out.push((what, "", "suốt".to_string(), if round { format!("tâm {}", mm10((r[0] + r[2]) / 2)) } else { span(r[0], r[2]) }, if round { format!("tâm {}", mm10((r[1] + r[3]) / 2)) } else { span(r[1], r[3]) }));
    }
    if !f.outline.is_empty() {
        let mut r: Vec<i64> = f.outline.iter().map(|v| v.r.abs()).filter(|r| *r > 0).collect();
        r.sort();
        r.dedup();
        out.push((if r.is_empty() { "Cắt biên theo hình".into() } else { format!("Cắt biên theo hình, R {}", r.iter().map(|v| mm10(*v)).collect::<Vec<_>>().join(" · ")) }, "", "suốt".into(), "xem hình".into(), "xem hình".into()));
    }
    let side = if b.under { "mặt sau" } else { "mặt vẽ" };
    // Rãnh cùng kiểu, cùng cỡ thì ghi chung một dòng.
    let mut seen: Vec<(MillKind, i64, i64, bool)> = vec![];
    for m in &f.mills {
        let r = m.rect;
        if m.kind == MillKind::Flat {
            let what = match m.isle { Some(i) => format!("Phay hạ nền, chừa giữa {} × {}", mm10(i[2] - i[0]), mm10(i[3] - i[1])), None => "Phay hạ nền".into() };
            out.push((what, side, mm10(m.depth), span(r[0], r[2]), span(r[1], r[3])));
            continue;
        }
        let tall = r[2] - r[0] >= r[3] - r[1];
        let wide = if tall { r[3] - r[1] } else { r[2] - r[0] };
        let key = (m.kind, m.depth, wide, tall);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let same: Vec<_> = f.mills.iter().filter(|q| { let t = q.rect[2] - q.rect[0] >= q.rect[3] - q.rect[1]; (q.kind, q.depth, if t { q.rect[3] - q.rect[1] } else { q.rect[2] - q.rect[0] }, t) == key }).collect();
        let kind = match m.kind { MillKind::Vee => "rãnh chữ V", MillKind::Flute => "rãnh lòng máng", _ => "mặt dốc" };
        let lo = |k: usize| same.iter().map(|q| q.rect[k]).min().unwrap_or(0);
        let hi = |k: usize| same.iter().map(|q| q.rect[k]).max().unwrap_or(0);
        out.push((format!("{} {kind} rộng {}", same.len(), mm10(wide)), side, mm10(m.depth), span(lo(0), hi(2)), span(lo(1), hi(3))));
    }
    out
}

/// Giãn các nhãn sát nhau ra ít nhất `gap`, giữ thứ tự và nằm trong [lo, hi].
fn spread(at: &[f64], gap: f64, lo: f64, hi: f64) -> Vec<f64> {
    let mut v = at.to_vec();
    for i in 0..v.len() {
        let min = if i == 0 { lo } else { v[i - 1] + gap };
        v[i] = v[i].max(min);
    }
    for i in (0..v.len()).rev() {
        let max = if i + 1 == v.len() { hi } else { v[i + 1] - gap };
        v[i] = v[i].min(max);
    }
    v
}

fn drill_svg(b: &Blank, rows: &[Row], grain: bool) -> String {
    let (len, wid) = ((b.size[0] * 10) as f64, (b.size[1] * 10) as f64);
    const LEFT: f64 = 13.0;
    const BOX_W: f64 = 138.0;
    const BOX_H: f64 = 58.0;
    let s = (BOX_W / len).min(BOX_H / wid);
    let (pw, ph) = (len * s, wid * s);
    let uniq = |f: &dyn Fn(&Hole) -> i64, end: i64, more: Vec<i64>| {
        let mut v: Vec<i64> = b.holes.iter().map(f).chain(more).chain([0, end]).collect();
        v.sort();
        v.dedup();
        v
    };
    // Mốc của biên dạng: đỉnh đường bao, khung lỗ khoét, khung phần phay hạ nền (rãnh soi đều thì ghi chữ).
    let marks = |k: usize| -> Vec<i64> {
        let at = |v: &crate::form::Vtx| if k == 0 { v.x } else { v.y };
        let mill = b.form.mills.iter().filter(|m| m.kind == MillKind::Flat).take(3).flat_map(|m| [m.rect[k], m.rect[k + 2]]);
        b.form.outline.iter().map(at).chain(b.form.holes.iter().map(|h| bounds(h)).flat_map(|r| [r[k], r[k + 2]])).chain(mill).chain(b.slots.iter().flat_map(|g| [g.rect[k], g.rect[k + 2]])).collect()
    };
    let xs = uniq(&|h| h.x, b.size[0] * 10, marks(0));
    let ys = uniq(&|h| h.y, b.size[1] * 10, marks(1));
    const GAP: f64 = 3.2;
    // Tấm hẹp mà nhiều cao độ thì chữ cần chỗ cao hơn chính tấm.
    let room = (ys.len() as f64 - 1.0) * GAP;
    let pad = ((room - ph) / 2.0).max(0.0) + 2.5;
    let total_w = LEFT + pw.max((xs.len() as f64 - 1.0) * GAP) + 5.5;
    let (ox, oy) = (LEFT, pad + ph); // góc 0 trên giấy
    let high = oy + pad.max(5.5) + 9.0;
    let (px, py) = (|v: i64| ox + v as f64 * s, |v: i64| oy - v as f64 * s);
    let mut o = format!(r#"<svg class="khoan" viewBox="0 0 {total_w:.1} {high:.1}" width="{total_w:.1}mm" height="{high:.1}mm" role="img" aria-label="Bản khoan">"#);

    // Đường bao, có khoét góc với tấm chữ L.
    let (nl, nw) = (b.notch[0] * 10, b.notch[1] * 10);
    let (l, w) = (b.size[0] * 10, b.size[1] * 10);
    let mut pts = vec![(0, 0), (l, 0), (l, w - nw), (l - nl, w - nw), (l - nl, w), (0, w)];
    if nl == 0 {
        pts = vec![(0, 0), (l, 0), (l, w), (0, w)];
    }
    let flip = |(x, y): (i64, i64)| (if b.notch_at[0] { x } else { l - x }, if b.notch_at[1] { y } else { w - y });
    let line: String = pts.iter().map(|p| flip(*p)).map(|(x, y)| format!("{:.2},{:.2} ", px(x), py(y))).collect();
    // Đường khép kín có cung: đi ngược chiều kim đồng hồ trên giấy nên cung dương là cờ quét 0.
    let trace = |p: &[crate::form::Vtx]| -> String {
        let mut d = format!("M{:.2} {:.2}", px(p[0].x), py(p[0].y));
        for i in 0..p.len() {
            let (a, c) = (p[i], p[(i + 1) % p.len()]);
            let _ = if a.r == 0 { write!(d, "L{:.2} {:.2}", px(c.x), py(c.y)) } else { let r = a.r.abs() as f64 * s; write!(d, "A{r:.3} {r:.3} 0 0 {} {:.2} {:.2}", u8::from(a.r < 0), px(c.x), py(c.y)) };
        }
        d + "Z"
    };
    if b.form.outline.is_empty() {
        let _ = write!(o, r#"<polygon class="tb" points="{line}"/>"#);
    } else {
        let _ = write!(o, r#"<rect class="kho" x="{:.2}" y="{:.2}" width="{pw:.2}" height="{ph:.2}"/><path class="tb" d="{}"/>"#, px(0), py(w), trace(&b.form.outline));
    }
    for m in &b.form.mills {
        for r in [Some(m.rect), m.isle].into_iter().flatten() {
            let _ = write!(o, r#"<rect class="phay{}" x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}"/>"#, if b.under { " sau" } else { "" }, px(r[0]), py(r[3]), (r[2] - r[0]) as f64 * s, (r[3] - r[1]) as f64 * s);
        }
    }
    for h in &b.form.holes {
        let _ = write!(o, r#"<path class="khoet" d="{}"/>"#, trace(h));
    }
    if nl > 0 {
        let (a, c, d) = (flip((l, w - nw)), flip((l - nl, w - nw)), flip((l - nl, w)));
        let _ = write!(o, r#"<polyline class="nep" points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}"/>"#, px(a.0), py(a.1), px(c.0), py(c.1), px(d.0), py(d.1));
    }
    if grain && ph > 9.0 {
        let (cx, cy) = (ox + pw / 2.0, oy - ph / 2.0);
        let _ = write!(o, r#"<path class="van" d="M{:.1} {cy:.1}h22m-3 -1.2l3 1.2l-3 1.2m-16 -2.4l-3 1.2l3 1.2"/><text class="vt" x="{cx:.1}" y="{:.1}">chiều vân</text>"#, cx - 11.0, cy - 1.6);
    }
    // Nẹp chạy theo cả đoạn cong, đoạn khoét của cạnh có nẹp.
    for (a, c, on) in b.form.segments(b.band) {
        if on {
            let r = a.r.abs() as f64 * s;
            let to = if a.r == 0 { "L".to_string() } else { format!("A{r:.3} {r:.3} 0 0 {} ", u8::from(a.r < 0)) };
            let _ = write!(o, r#"<path class="nep" d="M{:.2} {:.2}{to}{:.2} {:.2}"/>"#, px(a.x), py(a.y), px(c.x), py(c.y));
        }
    }
    for (on, (x0, y0, x1, y1)) in b.band.iter().zip([(0, 0, l, 0), (0, w, l, w), (0, 0, 0, w), (l, 0, l, w)]) {
        if *on && b.form.outline.is_empty() {
            let _ = write!(o, r#"<line class="nep" x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}"/>"#, px(x0), py(y0), px(x1), py(y1));
        }
    }
    for g in &b.slots {
        let [x0, y0, x1, y1] = g.rect;
        let _ = write!(o, r#"<rect class="ranh{}" x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}"/>"#, if g.top { "" } else { " sau" }, px(x0), py(y1), (x1 - x0) as f64 * s, (y1 - y0) as f64 * s);
    }

    // Lỗ và chữ cái dẫn sang bảng.
    let mut used: Vec<[f64; 4]> = b.holes.iter().map(|h| { let r = (h.dia as f64 * s / 2.0).max(0.5); [px(h.x) - r, py(h.y) - r, px(h.x) + r, py(h.y) + r] }).collect();
    let mut names = String::new();
    for (n, row) in rows.iter().enumerate() {
        let (edge, under) = (row.z.is_some(), row.side == "Mặt sau");
        for h in b.holes.iter().filter(|h| {
            h.usage.label() == row.what && h.dia == row.dia && (!h.through).then_some(h.depth) == row.depth && row.xs.contains(&h.x) && row.ys.contains(&h.y)
                && edge != matches!(h.side, Side::Top | Side::Under) && (edge || (h.side == Side::Under) == under) && row.z.is_none_or(|z| z == h.z)
        }) {
            let (cx, cy) = (px(h.x), py(h.y));
            let r = (h.dia as f64 * s / 2.0).max(0.5);
            let deep = h.depth as f64 * s;
            let _ = match h.side {
                Side::Top | Side::Under => write!(o, r#"<circle class="{}" cx="{cx:.2}" cy="{cy:.2}" r="{r:.2}"/>"#, if under { "sau" } else if h.through { "suot" } else if h.dia >= 120 { "to" } else { "lk" }),
                Side::Left => write!(o, r#"<rect class="canh" x="{cx:.2}" y="{:.2}" width="{deep:.2}" height="{:.2}"/>"#, cy - r, 2.0 * r),
                Side::Right => write!(o, r#"<rect class="canh" x="{:.2}" y="{:.2}" width="{deep:.2}" height="{:.2}"/>"#, cx - deep, cy - r, 2.0 * r),
                Side::Bottom => write!(o, r#"<rect class="canh" x="{:.2}" y="{:.2}" width="{:.2}" height="{deep:.2}"/>"#, cx - r, cy - deep, 2.0 * r),
                Side::Upper => write!(o, r#"<rect class="canh" x="{:.2}" y="{cy:.2}" width="{:.2}" height="{deep:.2}"/>"#, cx - r, 2.0 * r),
            };
            let t = letter(n);
            let tw = 1.5 * t.len() as f64;
            // Lỗ ở cạnh ghi chữ phía ngoài tấm; lỗ mặt thử bốn góc quanh lỗ.
            let spots: Vec<(f64, f64)> = match h.side {
                Side::Right => vec![(cx + 1.6, cy)],
                Side::Left => vec![(cx + deep.max(1.0) + 1.4, cy), (cx + deep.max(1.0) + 3.2, cy)],
                Side::Bottom => vec![(cx + r + 1.2, cy - 1.4)],
                Side::Upper => vec![(cx, cy - 1.4), (cx + r + 1.2, cy + 1.4)],
                _ => vec![(cx + r + 1.0, cy - r - 0.7), (cx - r - 1.0, cy - r - 0.7), (cx + r + 1.0, cy + r + 0.9), (cx - r - 1.0, cy + r + 0.9), (cx, cy - r - 1.4), (cx, cy + r + 1.4)],
            };
            let free = spots.into_iter().map(|(x, y)| (x, y, [x - tw / 2.0, y - 0.95, x + tw / 2.0, y + 0.95])).find(|(.., q)| !used.iter().any(|u| q[0] < u[2] && u[0] < q[2] && q[1] < u[3] && u[1] < q[3]));
            if let Some((x, y, q)) = free {
                used.push(q);
                let _ = write!(names, r#"<text class="ch" x="{x:.2}" y="{y:.2}">{t}</text>"#);
            }
        }
    }
    o += &names;

    // Kích thước cộng dồn từ góc 0.
    let base = oy + pad.max(5.0) - 2.0;
    for (v, at) in xs.iter().zip(spread(&xs.iter().map(|v| px(*v)).collect::<Vec<_>>(), GAP, ox, total_w - 1.5)) {
        let (x, ty) = (px(*v), base + 2.2);
        let _ = write!(o, r#"<path class="kt" d="M{x:.2} {:.2}V{:.2}L{at:.2} {:.2}"/><text class="so" transform="translate({at:.2} {:.2}) rotate(-90)">{}</text>"#, oy + 0.7, base - 0.3, ty - 0.6, ty, mm10(*v));
    }
    let mid = oy - ph / 2.0;
    let half = (room / 2.0).max(ph / 2.0);
    let down: Vec<f64> = ys.iter().rev().map(|v| py(*v)).collect();
    for (v, at) in ys.iter().rev().zip(spread(&down, GAP, mid - half, mid + half)) {
        let _ = write!(o, r#"<path class="kt" d="M{:.2} {:.2}H{:.2}L{:.2} {at:.2}"/><text class="so" x="{:.2}" y="{at:.2}">{}</text>"#, ox - 0.7, py(*v), ox - 1.6, ox - 3.8, ox - 4.2, mm10(*v));
    }
    o + "</svg>"
}

// ---------------------------------------------------------------- Hình lắp ráp

type P3 = [f64; 3];

struct Block {
    lo: P3,
    hi: P3,
    /// Số ghi trong vòng tròn và khoá để không ghi trùng khi quá đông.
    tag: Option<String>,
    class: &'static str,
}

const YAW: f64 = 0.56;
const TILT: f64 = 0.40;

fn project(p: P3) -> (f64, f64) {
    let ((sy, cy), (st, ct)) = (YAW.sin_cos(), TILT.sin_cos());
    (p[0] * cy - p[2] * sy, -(p[1] * ct - (p[0] * sy + p[2] * cy) * st))
}

fn faces(b: &Block) -> [Vec<(f64, f64)>; 3] {
    let ([x0, y0, z0], [x1, y1, z1]) = (b.lo, b.hi);
    [
        vec![[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        vec![[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]],
        vec![[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
    ].map(|f: Vec<P3>| f.into_iter().map(project).collect())
}

fn inside(poly: &[(f64, f64)], p: (f64, f64)) -> bool {
    let side = |i: usize| {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
    };
    let s: Vec<f64> = (0..poly.len()).map(side).collect();
    s.iter().all(|v| *v > 0.0) || s.iter().all(|v| *v < 0.0)
}

/// Xếp từ sau ra trước. Hai hộp rời nhau luôn có một trục tách; hộp nằm sau ở mọi trục tách thì vẽ trước.
fn order(blocks: Vec<Block>) -> Vec<Block> {
    let behind = |a: &Block, b: &Block| (0..3).any(|k| a.hi[k] <= b.lo[k] + 1e-6) && !(0..3).any(|k| b.hi[k] <= a.lo[k] + 1e-6);
    let n = blocks.len();
    let mut wait: Vec<usize> = (0..n).map(|i| (0..n).filter(|j| *j != i && behind(&blocks[*j], &blocks[i])).count()).collect();
    let far = |b: &Block| (0..3).map(|k| b.lo[k] + b.hi[k]).sum::<f64>();
    let mut left: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        let i = (0..n).filter(|i| left[*i].is_some()).min_by(|a, b| wait[*a].cmp(&wait[*b]).then(far(left[*a].as_ref().unwrap()).total_cmp(&far(left[*b].as_ref().unwrap())))).unwrap();
        let b = left[i].take().unwrap();
        for j in 0..n {
            if left[j].as_ref().is_some_and(|o| behind(&b, o)) {
                wait[j] = wait[j].saturating_sub(1);
            }
        }
        out.push(b);
    }
    out
}

fn iso_svg(blocks: Vec<Block>, w: f64, h: f64, label: &str) -> String {
    let blocks = order(blocks);
    let polys: Vec<[Vec<(f64, f64)>; 3]> = blocks.iter().map(faces).collect();
    let (mut a, mut b) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for (x, y) in polys.iter().flatten().flatten() {
        (a, b) = ((a.0.min(*x), a.1.min(*y)), (b.0.max(*x), b.1.max(*y)));
    }
    const M: f64 = 5.0;
    let s = ((w - 2.0 * M) / (b.0 - a.0).max(1.0)).min((h - 2.0 * M) / (b.1 - a.1).max(1.0));
    let (vw, vh) = ((b.0 - a.0) * s + 2.0 * M, (b.1 - a.1) * s + 2.0 * M);
    let at = |(x, y): (f64, f64)| (M + (x - a.0) * s, M + (y - a.1) * s);
    let mut o = format!(r#"<svg class="roi" viewBox="0 0 {vw:.1} {vh:.1}" role="img" aria-label="{label}">"#);
    for (b, f) in blocks.iter().zip(&polys) {
        for (n, poly) in f.iter().enumerate() {
            let pts: String = poly.iter().map(|p| at(*p)).map(|(x, y)| format!("{x:.2},{y:.2} ")).collect();
            let _ = write!(o, r#"<polygon class="{} m{n}" points="{pts}"/>"#, b.class);
        }
    }
    // Số hiệu trỏ vào chỗ nhìn thấy được của tấm.
    let mut circles: Vec<(f64, f64)> = vec![];
    for (i, b) in blocks.iter().enumerate() {
        let Some(t) = &b.tag else { continue };
        let mut spots: Vec<(f64, (f64, f64))> = vec![];
        for f in &polys[i] {
            let (e1, e2) = ((f[1].0 - f[0].0, f[1].1 - f[0].1), (f[3].0 - f[0].0, f[3].1 - f[0].1));
            let area = (e1.0 * e2.1 - e1.1 * e2.0).abs();
            for p in 1..10 {
                for q in 1..10 {
                    let (u, v) = (p as f64 / 10.0, q as f64 / 10.0);
                    let c = (f[0].0 + e1.0 * u + e2.0 * v, f[0].1 + e1.1 * u + e2.1 * v);
                    if !polys[i + 1..].iter().flatten().any(|f| inside(f, c)) {
                        // Ưu tiên mặt lớn, gần tâm, và chưa có số nào sát bên.
                        let (x, y) = at(c);
                        let near = circles.iter().map(|k| (k.0 - x).hypot(k.1 - y)).fold(f64::MAX, f64::min);
                        spots.push(((u - 0.5).hypot(v - 0.5) - (area * s * s).min(400.0) / 200.0 + if near < 6.2 { 6.0 } else { 0.0 }, (x, y)));
                    }
                }
            }
        }
        let hidden = spots.is_empty();
        let (x, y) = spots.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or_else(|| {
            let f = &polys[i][2];
            at(((f[0].0 + f[2].0) / 2.0, (f[0].1 + f[2].1) / 2.0))
        }, |s| s.1);
        // Đẩy vòng tròn ra chỗ trống gần nhất.
        let free = |c: &(f64, f64)| c.0 > 3.0 && c.1 > 3.0 && c.0 < vw - 3.0 && c.1 < vh - 3.0 && circles.iter().all(|k| (k.0 - c.0).hypot(k.1 - c.1) > 6.0);
        let (cx, cy) = std::iter::once((x, y)).chain((1..12).flat_map(|r| (0..12).map(move |a| (r as f64 * 2.2, a as f64 * std::f64::consts::FRAC_PI_6))).map(|(r, a)| (x + r * a.cos(), y + r * a.sin()))).find(|c| free(c)).unwrap_or((x, y));
        circles.push((cx, cy));
        if (cx, cy) != (x, y) {
            let _ = write!(o, r#"<path class="dan" d="M{x:.2} {y:.2}L{cx:.2} {cy:.2}"/><circle class="cham" cx="{x:.2}" cy="{y:.2}" r=".55"/>"#);
        }
        let _ = write!(o, r#"<circle class="so{}" cx="{cx:.2}" cy="{cy:.2}" r="2.7"/><text x="{cx:.2}" y="{cy:.2}">{t}</text>"#, if hidden { " khuat" } else { "" });
    }
    o + "</svg>"
}

fn role_class(p: &Panel) -> &'static str {
    match p.role {
        Role::Front => "mt",
        Role::Back => "hu",
        _ => "th",
    }
}

/// Tách rời một nhóm tấm: giãn tâm từng tấm theo ba trục nên các tấm không bao giờ chồng vào nhau.
fn blocks(u: &Cabinet, ids: &[usize], open: bool, all: bool) -> Vec<Block> {
    let boxes: Vec<(usize, [i64; 3], [i64; 3])> = ids.iter().filter_map(|i| u.exploded.panels[*i].frame().map(|(o, d)| (*i, o, d))).collect();
    let mid: P3 = [0, 1, 2].map(|k| {
        let (a, b) = boxes.iter().fold((i64::MAX, i64::MIN), |(a, b), (_, o, d)| (a.min(o[k]), b.max(o[k] + d[k])));
        (a + b) as f64 / 2.0
    });
    let grow: P3 = if open { [1.35, 1.25, 1.7] } else { [1.0; 3] };
    let mut seen: Vec<usize> = vec![];
    let mut out: Vec<(bool, Block)> = vec![];
    for (i, o, d) in boxes {
        let p = &u.exploded.panels[i];
        let shift: P3 = [0, 1, 2].map(|k| (o[k] as f64 + d[k] as f64 / 2.0 - mid[k]) * (grow[k] - 1.0));
        let blank = u.drilled.of[i];
        let tag = (open && (all || !seen.contains(&blank))).then(|| (blank + 1).to_string());
        seen.push(blank);
        // Tấm chữ L vẽ bằng hai hộp liền nhau.
        let mut parts = vec![(o, d)];
        if let (true, Some((_, l, w))) = (p.notch != [0, 0], p.place) {
            let (l, w) = (l as usize, w as usize);
            let (mut a, mut b, mut bo) = (d, d, o);
            a[w] = d[w] - p.notch[1];
            b[l] = d[l] - p.notch[0];
            b[w] = p.notch[1];
            bo[w] = o[w] + a[w];
            parts = vec![(o, a), (bo, b)];
        }
        for (n, (o, d)) in parts.into_iter().enumerate() {
            let lo: P3 = [0, 1, 2].map(|k| o[k] as f64 + shift[k]);
            out.push((open && matches!(p.motion, Motion::Slide(_)), Block { lo, hi: [0, 1, 2].map(|k| lo[k] + d[k] as f64), tag: if n == 0 { tag.clone() } else { None }, class: role_class(p) }));
        }
    }
    // Ngăn kéo rút hẳn ra trước cánh để không khuất trong thùng.
    let front = out.iter().filter(|b| !b.0).map(|b| b.1.hi[2]).fold(f64::MIN, f64::max);
    let back = out.iter().filter(|b| b.0).map(|b| b.1.lo[2]).fold(f64::MAX, f64::min);
    if front > f64::MIN && back < f64::MAX {
        for (_, b) in out.iter_mut().filter(|b| b.0) {
            b.lo[2] += front + 120.0 - back;
            b.hi[2] += front + 120.0 - back;
        }
    }
    out.into_iter().map(|b| b.1).collect()
}

/// Hình lắp ráp chỉ vẽ tấm vuông góc; tấm đặt xiên thì kể tên.
fn views(u: &Cabinet) -> Vec<(String, String)> {
    let mut v = square_views(u);
    let mut k: Vec<usize> = u.exploded.panels.iter().zip(&u.drilled.of).filter(|(p, _)| p.tilt.is_some()).map(|(_, k)| *k).collect();
    k.sort();
    k.dedup();
    if let (Some(first), false) = (v.first_mut(), k.is_empty()) {
        first.0 += &format!(". Tấm lắp xiên không vẽ ở đây: {}", k.iter().map(|k| format!("{} {}", u.code_of(*k), u.drilled.blanks[*k].name.to_lowercase())).collect::<Vec<_>>().join("; "));
    }
    v
}

/// Tủ nhỏ một hình; dãy nhiều thùng thì một hình chung và mỗi thùng một hình.
fn square_views(u: &Cabinet) -> Vec<(String, String)> {
    let x = &u.exploded;
    let solid: Vec<usize> = (0..x.panels.len()).filter(|i| x.panels[*i].place.is_some() && x.panels[*i].tilt.is_none()).collect();
    if solid.is_empty() {
        return vec![];
    }
    let top = solid.iter().map(|i| x.panels[*i].unit).max().unwrap_or(0);
    if top <= 1 || solid.len() <= 26 {
        return vec![("Hình lắp ráp tách rời (số trong vòng tròn là số cuối của mã tấm)".into(), iso_svg(blocks(u, &solid, true, solid.len() <= 40), 158.0, 128.0, "Hình lắp ráp"))];
    }
    // Thùng giống hệt nhau vẽ một lần.
    #[allow(clippy::type_complexity)] // (dấu nhận dạng, số thùng, các tấm)
    let mut groups: Vec<(Vec<(usize, [i64; 3])>, Vec<usize>, Vec<usize>)> = vec![];
    for n in 1..=top {
        let ids: Vec<usize> = solid.iter().copied().filter(|i| x.panels[*i].unit == n).collect();
        let o = [0, 1, 2].map(|k| ids.iter().map(|i| x.panels[*i].frame().unwrap().0[k]).min().unwrap_or(0));
        let key = ids.iter().map(|i| { let f = x.panels[*i].frame().unwrap().0; (u.drilled.of[*i], [0, 1, 2].map(|k| f[k] - o[k])) }).collect();
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push(n),
            None => groups.push((key, vec![n], ids)),
        }
    }
    let mut whole = blocks(u, &solid, false, false);
    let mut named: Vec<usize> = vec![];
    // Số thùng ghi trên tấm mặt đầu tiên của thùng đó, không có thì trên hồi.
    for want in [Role::Front, Role::Carcass] {
        for (b, i) in whole.iter_mut().zip(&solid) {
            let p = &x.panels[*i];
            if p.unit > 0 && p.role == want && p.notch == [0, 0] && !named.contains(&p.unit) {
                b.tag = Some(p.unit.to_string());
                named.push(p.unit);
            }
        }
    }
    let list = |v: &[usize]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
    let mut out = vec![("Hình lắp ráp cả dãy (số trong vòng tròn là số thùng, đếm từ trái sang)".to_string(), iso_svg(whole, 128.0, 80.0, "Hình lắp ráp cả dãy"))];
    out.extend(groups.into_iter().map(|(_, n, ids)| (format!("Thùng {}", list(&n)), iso_svg(blocks(u, &ids, true, ids.len() <= 40), 128.0, 92.0, "Thùng tách rời"))));
    let rest: Vec<usize> = solid.iter().copied().filter(|i| x.panels[*i].unit == 0).collect();
    if !rest.is_empty() {
        let mut k: Vec<usize> = rest.iter().map(|i| u.drilled.of[*i]).collect();
        k.sort();
        k.dedup();
        out[0].0 += &format!(". Lắp sau khi ghép thùng: {}", k.iter().map(|k| format!("{} {}", u.code_of(*k), u.drilled.blanks[*k].name.to_lowercase())).collect::<Vec<_>>().join("; "));
    }
    out
}

// ---------------------------------------------------------------- Tem dán

/// Mã QR của nội dung `text`, vẽ thành một nét duy nhất cho nhẹ.
fn qr(text: &str) -> String {
    let Ok(c) = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M) else { return String::new() };
    let n = c.width();
    let mut d = String::new();
    for (i, on) in c.to_colors().iter().enumerate() {
        if *on == qrcode::Color::Dark {
            let _ = write!(d, "M{} {}h1v1h-1z", i % n + 2, i / n + 2);
        }
    }
    format!(r#"<svg class="qr" viewBox="0 0 {0} {0}" shape-rendering="crispEdges" aria-hidden="true"><path d="{d}"/></svg>"#, n + 4)
}

/// Nội dung mã QR: chữ không dấu để máy quét nào cũng đọc đúng.
fn qr_text(q: &Quote, u: &Cabinet, k: usize) -> String {
    let b = &u.drilled.blanks[k];
    let name = crate::store::fold(&b.name);
    format!("{}|{}|{}|{}x{}|{}", if q.id == 0 { format!("TK{}", q.design.unwrap_or(0)) } else { q.code() }, u.code_of(k), name, mm10(b.cut[0]).replace(',', "."), mm10(b.cut[1]).replace(',', "."), b.size[2])
}

const PER_SHEET: usize = 24;

pub fn labels(q: &Quote, p: &Production, only: &Only) -> Html {
    let base = home(q);
    let mut tags: Vec<Html> = vec![];
    for u in p.units.iter().filter(|u| only.has(u)) {
        for (k, b) in u.drilled.blanks.iter().enumerate() {
            let total = b.qty * u.count;
            let code = qr(&qr_text(q, u, k));
            for n in 1..=total {
                tags.push(html! {
                    div.tem {
                        (Html::from_already_escaped(code.clone()))
                        div {
                            p { b.sxc { (u.code_of(k)) } " " span { (n) "/" (total) } }
                            p.t { b { (b.name) } }
                            p { "Cắt " b { (mm10(b.cut[0])) "×" (mm10(b.cut[1])) } }
                            p { "TP " (b.size[0]) "×" (b.size[1]) "×" (b.size[2]) }
                            p.n { "Nẹp: " (bands(q, b)) }
                            p.n { (u.item) }
                        }
                    }
                });
            }
        }
    }
    frame(q, "Tem dán tấm", html! {
        div.bar.noprint {
            div.titled { h1 { "Tem dán tấm · " (q.code()) } }
            div.actions {
                a.btn href={ (base) "/ban-ve" (only.query()) } { "← Bản vẽ sản xuất" }
                button.primary data-print="1" { "In" }
            }
        }
        @if tags.is_empty() { div.empty { p { "Chưa có tấm nào để in tem." } } } @else {
            p.noprint { (tags.len()) " tem, " (tags.len().div_ceil(PER_SHEET)) " tờ. Dùng giấy decal A4 bế sẵn 24 tem 70 × 37 mm (3 cột × 8 hàng), khi in chọn lề “Không” và tỷ lệ 100%. Mã QR chứa số hiệu tấm và khổ cắt." }
            @for sheet in tags.chunks(PER_SHEET) { div.temto { @for t in sheet { (t) } } }
        }
    })
}

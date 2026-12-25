//! Các thao tác sửa báo giá / bảng giá. Giao diện chỉ gửi "ô nào, giá trị gì";
//! mọi kiểm tra và tính toán đều nằm ở đây và trong `calc`.

use crate::{cabin::{Cabin, Zone}, calc::{self, LIFT}, form::Cut, model::*, money::*, style::*};
use rust_decimal::Decimal;

type Res<T = ()> = Result<T, String>;

const MAX_MM: i64 = 30_000;

fn text(v: &str, max: usize) -> String {
    v.trim().replace("\r\n", "\n").chars().filter(|c| *c == '\n' || !c.is_control()).take(max).collect()
}
fn mm(v: &str) -> Res<i64> {
    parse_int(v, 0, MAX_MM)
}
fn flag(v: &str) -> bool {
    v == "1"
}
fn unknown(k: &str) -> String {
    format!("Ô dữ liệu không xác định: {k}")
}
fn idx(s: &str, len: usize) -> Res<usize> {
    s.parse().ok().filter(|i| *i < len).ok_or_else(|| "Dòng này không còn tồn tại, hãy tải lại trang".into())
}

pub fn parse_discount(v: &str) -> Res<Discount> {
    let v = v.trim();
    match v.strip_suffix('%') {
        Some(p) => Ok(Discount::Percent(parse_dec(p, 100)?)),
        None => {
            // "5" gần như chắc chắn là 5% bị quên dấu, không phải 5 đồng.
            let a = parse_money(v).map_err(|e| format!("{e}. Gõ 5% hoặc số tiền, ví dụ 2.000.000"))?;
            if a > 0 && a < 1_000 {
                return Err(format!("Giảm {a} đồng? Hãy gõ {a}% nếu là phần trăm"));
            }
            Ok(Discount::Amount(a))
        }
    }
}

pub fn set_rate(r: &mut Rates, k: &str, v: &str) -> Res {
    match k {
        "waste_pct" => r.waste_pct = parse_dec(v, 100)?,
        "edge_waste_pct" => r.edge_waste_pct = parse_dec(v, 100)?,
        "aux_per_m2" => r.aux_per_m2 = parse_money(v)?,
        "labor_per_m2" => r.labor_per_m2 = parse_money(v)?,
        "edging_per_m" => r.edging_per_m = parse_money(v)?,
        "install_per_m2" => r.install_per_m2 = parse_money(v)?,
        "overhead_pct" => r.overhead_pct = parse_dec(v, 200)?,
        "profit_pct" => r.profit_pct = parse_dec(v, if r.profit_mode == ProfitMode::Margin { 90 } else { 500 })?,
        "profit_mode" => {
            r.profit_mode = ProfitMode::from_code(v)?;
            if r.profit_mode == ProfitMode::Margin {
                r.profit_pct = r.profit_pct.min(Decimal::from(90));
            }
        }
        "min_margin_pct" => r.min_margin_pct = parse_dec(v, 90)?,
        "kerf" => r.kerf = parse_int(v, 0, 20)?,
        "trim" => r.trim = parse_int(v, 0, 100)?,
        "price_round" => r.price_round = parse_int(v, 1, 1_000_000)?,
        "qty_dp" => r.qty_dp = parse_int(v, 2, 3)? as u32,
        _ => return Err(unknown(k)),
    }
    Ok(())
}

/// Số mm có thể lẻ đến phần mười (22,5) thành phần mười mm.
fn tenths(v: &str, min: i64, max: i64) -> Res<i64> {
    let n = to_vnd(parse_dec(v, max)? * Decimal::TEN);
    if n < min * 10 { Err(format!("Nhập từ {min} đến {max} mm")) } else { Ok(n) }
}

/// Giá phay khoét CNC và phụ thu theo kiểu cánh.
pub fn set_craft(c: &mut Craft, k: &str, v: &str) -> Res {
    match k {
        "cnc" => c.cnc_per_m = parse_money(v)?,
        _ => { c.doors.insert(DoorStyle::from_code(k)?.code().to_string(), parse_money(v)?); }
    }
    Ok(())
}

/// Quy cách liên kết và khoan.
pub fn set_join(j: &mut Joinery, k: &str, v: &str) -> Res {
    match k {
        "kind" => j.kind = JoinKind::from_code(v)?,
        "count" => j.count = flag(v),
        "cam_b" => j.cam_b = parse_int(v, 20, 60)?,
        "margin" => j.margin = parse_int(v, 30, 120)?,
        "pitch" => j.pitch = parse_int(v, 150, 1_000)?,
        "back" => j.back = BackMode::from_code(v)?,
        "groove_in" => j.groove_in = parse_int(v, 5, 60)?,
        "groove_d" => j.groove_d = parse_int(v, 3, 12)?,
        "cup" => j.cup = tenths(v, 20, 30)?,
        "cup_screws" => j.cup_screws = CupScrews::from_code(v)?,
        "pilot" => j.pilot = tenths(v, 1, 6)?,
        "pilot_d" => j.pilot_d = parse_int(v, 2, 14)?,
        "shelf_adj" => j.shelf_adj = parse_int(v, 0, 5)?,
        "handle_cc" => j.handle_cc = parse_int(v, 0, 1_200)?,
        "premill" => j.premill = tenths(v, 0, 3)?,
        _ => return Err(unknown(k)),
    }
    Ok(())
}

pub fn set_payment(list: &mut [Payment], i: &str, field: &str, v: &str) -> Res {
    let i = idx(i, list.len())?;
    match field {
        "label" => list[i].label = text(v, 200),
        "pct" => list[i].pct = parse_dec(v, 100)?,
        _ => return Err(unknown(field)),
    }
    Ok(())
}

fn find_item<'a>(q: &'a mut Quote, id: &str) -> Res<&'a mut Item> {
    let id: u32 = id.parse().map_err(|_| unknown(id))?;
    q.sections.iter_mut().flat_map(|s| &mut s.items).find(|i| i.id == id).ok_or_else(|| "Hạng mục này đã bị xoá, hãy tải lại trang".into())
}

fn find_section<'a>(q: &'a mut Quote, id: &str) -> Res<&'a mut Section> {
    q.sections.iter_mut().find(|s| s.id.to_string() == id).ok_or_else(|| "Khu vực này đã bị xoá, hãy tải lại trang".into())
}

/// Ghi giá trị `v` vào ô `k` của báo giá.
pub fn set_quote(q: &mut Quote, k: &str, v: &str) -> Res {
    let path: Vec<&str> = k.split('.').collect();
    match path.as_slice() {
        ["project"] => q.project = text(v, 300),
        ["sales"] => q.sales = text(v, 200),
        ["terms"] => q.terms = text(v, 5_000),
        ["date"] => q.date = v.parse().map_err(|_| "Ngày không hợp lệ")?,
        ["valid_days"] => q.valid_days = parse_int(v, 1, 365)?,
        ["customer", f] => {
            let c = &mut q.customer;
            let v = text(v, 300);
            match *f {
                "name" => c.name = v,
                "phone" => c.phone = v,
                "email" => c.email = v,
                "address" => c.address = v,
                "tax_code" => c.tax_code = v,
                _ => return Err(unknown(k)),
            }
        }
        ["discount"] => q.discount = parse_discount(v)?,
        ["vat"] => q.vat = if v == "khong" { None } else { Some(parse_dec(v, 100)?) },
        ["rate", f] => set_rate(&mut q.book.rates, f, v)?,
        ["join", f] => set_join(&mut q.book.join, f, v)?,
        ["craft", f] => set_craft(&mut q.book.craft, f, v)?,
        ["pay", i, f] => set_payment(&mut q.payments, i, f, v)?,
        ["sec", id, "name"] => find_section(q, id)?.name = text(v, 200),
        ["item", id, f] => {
            let suggested = |q: &Quote, i: &Item| calc::calc_item(i, &q.book).unit_price;
            // Chuyển từ "giá vốn + lãi" về "theo đơn giá": giữ con số đang hiện.
            if *f == "price_mode" && v == PriceMode::List.code() {
                let i = find_item(q, id)?.clone();
                if i.price_mode == PriceMode::Cost {
                    let p = suggested(q, &i);
                    find_item(q, id)?.unit_price = p;
                }
            }
            set_item(find_item(q, id)?, f, v)?
        }
        ["spec", id, f] => {
            let book = q.book.clone();
            set_spec(&mut find_item(q, id)?.spec, &book, f, v)?
        }
        ["part", id, n, f] => {
            let book = q.book.clone();
            let parts = &mut find_item(q, id)?.spec.parts;
            let n = idx(n, parts.len())?;
            let p = &mut parts[n];
            match *f {
                "name" => p.name = text(v, 120),
                "board" => p.board = known_board(&book, v)?,
                "l" => p.l = mm(v)?,
                "w" => p.w = mm(v)?,
                "qty" => p.qty = parse_int(v, 0, 500)?,
                "edge_l" => p.edge_l = parse_int(v, 0, 2)?,
                "edge_w" => p.edge_w = parse_int(v, 0, 2)?,
                _ => return Err(unknown(k)),
            }
        }
        ["hw", id, n] => {
            let extras = &mut find_item(q, id)?.spec.extras;
            let n = idx(n, extras.len())?;
            extras[n].qty = parse_int(v, 0, 1_000)?;
        }
        _ => return Err(unknown(k)),
    }
    Ok(())
}

fn set_item(i: &mut Item, f: &str, v: &str) -> Res {
    match f {
        "name" => i.name = text(v, 200),
        "desc" => i.desc = text(v, 2_000),
        "w" => i.w = mm(v)?,
        "d" => i.d = mm(v)?,
        "h" => i.h = mm(v)?,
        "count" => i.count = parse_int(v, 1, 1_000)?,
        "qty" => i.qty = if v.trim().is_empty() { None } else { Some(parse_dec(v, 100_000)?).filter(|q| !q.is_zero()) },
        "unit" => i.unit = Unit::from_code(v)?,
        "min_qty" => i.min_qty = parse_dec(v, 100)?,
        "price_mode" => i.price_mode = PriceMode::from_code(v)?,
        // Gõ số là giá cố định; để trống là tự tính từ giá vốn và lợi nhuận.
        "unit_price" => (i.price_mode, i.unit_price) = if v.trim().is_empty() { (PriceMode::Cost, 0) } else { (PriceMode::List, parse_money(v)?) },
        "cost_mode" => i.cost_mode = CostMode::from_code(v)?,
        "manual_cost" => i.manual_cost = parse_money(v)?,
        "profit_pct" => i.profit_pct = if v.trim().is_empty() { None } else { Some(parse_dec(v, 500)?) },
        _ => return Err(unknown(f)),
    }
    Ok(())
}

fn known_board(book: &PriceBook, v: &str) -> Res<String> {
    if v.is_empty() || book.board(v).is_some() { Ok(v.into()) } else { Err("Loại ván không có trong bảng giá".into()) }
}

/// Bộ bản lề cánh gập đôi trong bảng giá mẫu.
pub const CORNER_HINGE: &str = "bl-goc";

fn set_spec(s: &mut Spec, book: &PriceBook, f: &str, v: &str) -> Res {
    let edge = || if v.is_empty() || book.edge(v).is_some() { Ok(v.to_string()) } else { Err("Loại nẹp không có trong bảng giá".to_string()) };
    let hw = || if v.is_empty() || book.hw(v).is_some() { Ok(v.to_string()) } else { Err("Phụ kiện không có trong bảng giá".to_string()) };
    match f {
        "shape" => {
            s.shape = Shape::from_code(v)?;
            // Tủ góc cần bản lề góc; bản lề thường không mở được cánh gập.
            if s.shape == Shape::Corner && book.hw(CORNER_HINGE).is_some() {
                s.hinge = CORNER_HINGE.into();
            }
        }
        "carcass" => s.carcass = known_board(book, v)?,
        "front" => s.front = known_board(book, v)?,
        "back" => s.back = known_board(book, v)?,
        "edge" => s.edge = edge()?,
        "front_edge" => s.front_edge = edge()?,
        "hinge" => s.hinge = hw()?,
        "slide" => s.slide = hw()?,
        "handle" => s.handle = hw()?,
        "leg" => s.leg = hw()?,
        "modules" => s.modules = parse_int(v, 0, 60)?,
        "drawer_modules" => s.drawer_modules = parse_int(v, 0, 60)?,
        "drawers_per_module" => s.drawers_per_module = parse_int(v, 1, 12)?,
        "open_modules" => s.open_modules = parse_int(v, 0, 60)?,
        "inner_drawers" => s.inner_drawers = parse_int(v, 0, 60)?,
        "shelves" => s.shelves = parse_int(v, 0, 30)?,
        "doors_per_module" => s.doors_per_module = parse_int(v, 0, 6)?,
        "sliding" => {
            s.sliding = parse_int(v, 0, 12)?;
            let first = |k| book.hardware.iter().find(|h| h.kind == k).map(|h| h.id.clone()).unwrap_or_default();
            if s.sliding > 0 && s.slider.is_empty() {
                s.slider = first(HwKind::Slider);
            }
            if s.sliding > 0 && s.track.is_empty() {
                s.track = first(HwKind::Track);
            }
        }
        "slider" => s.slider = hw()?,
        "track" => s.track = hw()?,
        "arm" => s.arm = mm(v)?,
        "plinth" => s.plinth = parse_int(v, 0, 500)?,
        "upper_h" => s.upper_h = mm(v)?,
        "end_panels" => s.end_panels = parse_int(v, 0, 10)?,
        "top_rails" => s.top_rails = flag(v),
        "band_all" => s.band_all = flag(v),
        // Chọn cho cả tủ thì bỏ kiểu riêng của từng ô, từng cánh, giống trang thiết kế.
        "style" => {
            s.style = DoorStyle::from_code(v)?;
            s.leaves.iter_mut().for_each(|l| l.style = None);
            for z in s.cabins.iter_mut().flat_map(|c| c.zones.iter_mut().chain(&mut c.up)) {
                z.style = None;
                z.leaves.iter_mut().for_each(|l| l.style = None);
            }
        }
        "pull" => {
            s.pull = Pull::from_code(v)?;
            s.leaves.iter_mut().for_each(|l| l.pull = None);
            for z in s.cabins.iter_mut().flat_map(|c| c.zones.iter_mut().chain(&mut c.up)) {
                z.pull = None;
                z.leaves.iter_mut().for_each(|l| l.pull = None);
            }
        }
        "plan" => s.plan = CornerPlan::from_code(v)?,
        "recess" => s.recess = parse_int(v, 0, 300)?,
        _ => return Err(unknown(f)),
    }
    Ok(())
}

/// Giới hạn của cấu tạo do trang thiết kế gửi lên (giống giới hạn khi gõ từng ô).
pub fn check_spec(s: &Spec) -> Res {
    let zone = |z: &Zone| (0..=MAX_MM).contains(&z.h) && (0..=12).contains(&z.n) && (0..=2).contains(&z.side) && (0..=30).contains(&z.shelves) && (0..=12).contains(&z.inner);
    let cabin = |c: &Cabin| (0..=MAX_MM).contains(&c.w) && c.zones.len() <= 12 && c.up.len() <= 12 && c.zones.iter().chain(&c.up).all(zone);
    // Nét khoét và kiểu riêng từng cánh.
    let cut = |c: &Cut| {
        let mm = -MAX_MM..=MAX_MM;
        c.on.len() <= 120 && c.at <= 3 && c.from.iter().all(|v| (-1..=1).contains(v)) && c.pos.iter().all(|v| mm.contains(v)) && [c.a, c.b, c.r].iter().all(|v| (0..=MAX_MM).contains(v))
    };
    let cuts = |v: &Vec<Cut>| v.len() <= 200 && v.iter().all(cut);
    let zones = || s.cabins.iter().flat_map(|c| c.zones.iter().chain(&c.up));
    if !cuts(&s.cuts) || !s.cabins.iter().all(|c| cuts(&c.cuts) && c.tip.side <= 2 && (0..=MAX_MM).contains(&c.tip.r)) || !zones().all(|z| cuts(&z.cuts) && z.leaves.len() <= 12 && (0..=MAX_MM).contains(&z.rack_h)) || s.leaves.len() > 12 {
        return Err("Nét khoét hoặc kiểu cánh có con số vượt giới hạn cho phép".into());
    }
    if s.cabins.len() > 60 || !s.cabins.iter().all(cabin) || !s.ends.iter().all(|e| (0..=5_000).contains(&e.blind) && (0..=1_000).contains(&e.filler)) {
        return Err("Khoang tủ có con số vượt giới hạn cho phép (tối đa 60 khoang, mỗi khoang 12 ô)".into());
    }
    let ok = [
        (s.modules, 60), (s.drawer_modules, 60), (s.open_modules, 60), (s.inner_drawers, 60), (s.shelves, 30), (s.doors_per_module, 6),
        (s.plinth, 500), (s.upper_h, MAX_MM), (s.end_panels, 10), (s.drawers_per_module - 1, 11),
        (s.sliding, 12), (s.arm, MAX_MM), (s.recess, 300),
    ].iter().all(|(v, max)| (0..=*max).contains(v));
    let parts = s.parts.len() <= 200 && s.parts.iter().all(|p| (0..=MAX_MM).contains(&p.l) && (0..=MAX_MM).contains(&p.w) && (0..=500).contains(&p.qty) && (0..=2).contains(&p.edge_l) && (0..=2).contains(&p.edge_w));
    let extras = s.extras.len() <= 100 && s.extras.iter().all(|e| (0..=1_000).contains(&e.qty));
    if ok && parts && extras { Ok(()) } else { Err("Cấu tạo có con số vượt giới hạn cho phép".into()) }
}

pub fn item_from(p: &Product, id: u32) -> Item {
    Item {
        id, name: p.name.clone(), desc: p.desc.clone(), w: p.w, d: p.d, h: p.h, count: 1, unit: p.unit, min_qty: p.min_qty,
        price_mode: p.price_mode, unit_price: p.price, cost_mode: p.cost_mode, manual_cost: p.manual_cost, profit_pct: None, spec: p.spec.clone(), qty: None, colors: Default::default(), src: vec![], base: None,
    }
}

/// Mô tả vật liệu sinh từ cấu tạo, để quy cách in ra luôn khớp với thứ đã tính tiền.
pub fn describe(s: &Spec, book: &PriceBook) -> String {
    let b = |id: &str| book.board(id).map(|b| b.name.clone());
    let h = |id: &str| book.hw(id).map(|b| b.name.clone());
    let mut out: Vec<String> = Vec::new();
    match s.shape {
        Shape::Box | Shape::Corner => {
            out.extend(b(&s.carcass).map(|n| format!("Thùng: {n}")));
            let looks: Vec<(DoorStyle, Pull)> = s.looks();
            let kinds: Vec<String> = DoorStyle::ALL.iter().filter(|k| **k != DoorStyle::Flat && looks.iter().any(|l| l.0 == **k)).map(|k| k.label().to_lowercase()).collect();
            let kinds = if kinds.is_empty() { String::new() } else { format!(" ({})", kinds.join(", ")) };
            out.extend(b(&s.front).map(|n| format!("{}{kinds}: {n}", if s.slides() { "Cánh lùa" } else { "Cánh" })));
            out.extend(s.other_fronts().into_iter().filter_map(&b).map(|n| format!("Ô riêng: {n}")));
            out.extend(b(&s.back).map(|n| format!("Hậu: {n}")));
        }
        Shape::Flat | Shape::Bed | Shape::Desk => out.extend(b(&s.front)),
        Shape::Free => {
            let mut names: Vec<String> = s.parts.iter().filter_map(|p| b(&p.board)).collect();
            names.sort();
            names.dedup();
            out.extend(names);
        }
    }
    let edge = if s.front.is_empty() || s.shape == Shape::Free { &s.edge } else { &s.front_edge };
    out.extend(book.edge(edge).map(|e| e.name.clone()));
    if s.is_cabinet() {
        if !s.front.is_empty() {
            if s.slides() {
                out.extend(h(&s.slider));
                out.extend(h(&s.track));
            } else {
                out.extend(h(&s.hinge));
            }
            // Tay nắm ghi theo đúng kiểu đang dùng.
            let looks = s.looks();
            for k in Pull::ALL.iter().filter(|k| looks.iter().any(|l| l.1 == **k)) {
                out.extend(match k.hardware() {
                    _ if *k == Pull::Bar => h(&s.handle),
                    Some((id, _)) => h(id).or_else(|| h(&s.handle)),
                    None => Some(k.label().to_string()),
                });
            }
        }
        if s.has_lift() {
            out.extend(h(LIFT));
        }
        if s.shape == Shape::Box && s.has_drawers() {
            out.extend(h(&s.slide));
        }
    }
    out.extend(s.extras.iter().filter(|e| e.qty > 0).filter_map(|e| h(&e.hw)));
    out.join("; ")
}

fn shift<T>(list: &mut [T], at: usize, up: bool) {
    match up {
        true if at > 0 => list.swap(at, at - 1),
        false if at + 1 < list.len() => list.swap(at, at + 1),
        _ => {}
    }
}

/// Thực hiện một lệnh. Trả về id hạng mục cần mở ra (nếu có).
pub fn act_quote(q: &mut Quote, lib: &mut Library, a: &str) -> Res<Option<u32>> {
    let path: Vec<&str> = a.split(':').collect();
    let locate = |q: &Quote, id: &str| -> Res<(usize, usize)> {
        q.sections.iter().enumerate()
            .find_map(|(s, sec)| sec.items.iter().position(|i| i.id.to_string() == id).map(|i| (s, i)))
            .ok_or_else(|| "Hạng mục này đã bị xoá, hãy tải lại trang".into())
    };
    let sec_at = |q: &Quote, id: &str| q.sections.iter().position(|s| s.id.to_string() == id).ok_or_else(|| "Khu vực này đã bị xoá, hãy tải lại trang".to_string());
    match path.as_slice() {
        ["add", sec, pid] => {
            if q.items().count() >= 500 {
                return Err("Mỗi báo giá tối đa 500 hạng mục".into());
            }
            q.book.merge_missing(&lib.book);
            let id = q.new_id();
            let item = match *pid {
                "trong" => Item {
                    id, name: String::new(), desc: String::new(), w: 0, d: 0, h: 0, count: 1, unit: Unit::Cai, min_qty: Decimal::ZERO,
                    price_mode: PriceMode::List, unit_price: 0, cost_mode: CostMode::None, manual_cost: 0, profit_pct: None, spec: Spec::default(), qty: None, colors: Default::default(), src: vec![], base: None,
                },
                pid => item_from(lib.products.iter().find(|p| p.id == pid).ok_or("Sản phẩm không còn trong bảng giá")?, id),
            };
            find_section(q, sec)?.items.push(item);
        }
        ["dup", id] => {
            let (s, n) = locate(q, id)?;
            let new = q.new_id();
            // Bản sao là dòng nhập tay: cập nhật từ thiết kế 3D không đụng tới nó.
            let copy = Item { id: new, src: vec![], base: None, ..q.sections[s].items[n].clone() };
            q.sections[s].items.insert(n + 1, copy);
        }
        ["del", id] => {
            let (s, n) = locate(q, id)?;
            q.sections[s].items.remove(n);
        }
        ["up" | "down", id] => {
            let (s, n) = locate(q, id)?;
            shift(&mut q.sections[s].items, n, path[0] == "up");
        }
        ["move", id, sec] => {
            let (s, n) = locate(q, id)?;
            let to = sec_at(q, sec)?;
            let item = q.sections[s].items.remove(n);
            q.sections[to].items.push(item);
        }
        ["secadd", name] => {
            let id = q.new_id();
            q.sections.push(Section { id, name: text(name, 200), items: vec![], room: None });
        }
        ["secdup", id] => {
            let at = sec_at(q, id)?;
            let mut copy = q.sections[at].clone();
            copy.id = q.new_id();
            copy.room = None;
            copy.name = format!("{} (bản sao)", copy.name);
            for i in &mut copy.items {
                (i.src, i.base) = (vec![], None);
                i.id = q.new_id();
            }
            q.sections.insert(at + 1, copy);
        }
        ["secdel", id] => {
            let at = sec_at(q, id)?;
            q.sections.remove(at);
        }
        ["secup" | "secdown", id] => {
            let at = sec_at(q, id)?;
            shift(&mut q.sections, at, path[0] == "secup");
        }
        ["payadd"] => q.payments.push(Payment { label: "Đợt thanh toán".into(), pct: Decimal::ZERO }),
        ["paydel", i] => {
            let i = idx(i, q.payments.len())?;
            q.payments.remove(i);
        }
        ["partadd", id] => {
            let i = find_item(q, id)?;
            let board = if i.spec.front.is_empty() { i.spec.carcass.clone() } else { i.spec.front.clone() };
            i.spec.parts.push(CustomPart { name: "Chi tiết".into(), board, l: 0, w: 0, qty: 1, edge_l: 2, edge_w: 2 });
        }
        ["partdel", id, n] => {
            let parts = &mut find_item(q, id)?.spec.parts;
            let n = idx(n, parts.len())?;
            parts.remove(n);
        }
        ["hwadd", id, hw] => {
            if q.book.hw(hw).is_none() {
                return Err("Phụ kiện không có trong bảng giá".into());
            }
            let extras = &mut find_item(q, id)?.spec.extras;
            match extras.iter_mut().find(|e| e.hw == *hw) {
                Some(e) => e.qty += 1,
                None => extras.push(ExtraHw { hw: hw.to_string(), qty: 1 }),
            }
        }
        ["hwdel", id, n] => {
            let extras = &mut find_item(q, id)?.spec.extras;
            let n = idx(n, extras.len())?;
            extras.remove(n);
        }
        ["autoprice", id] => set_item(find_item(q, id)?, "unit_price", "")?,
        ["mkdesc", id] => {
            let d = describe(&find_item(q, id)?.spec.clone(), &q.book);
            find_item(q, id)?.desc = d;
        }
        ["cabreset", id] => {
            let s = &mut find_item(q, id)?.spec;
            (s.cabins, s.ends) = (vec![], Default::default());
        }
        ["refresh"] => q.book.refresh(&lib.book),
        ["template", id] => {
            let i = find_item(q, id)?.clone();
            if i.name.is_empty() {
                return Err("Hãy đặt tên hạng mục trước khi lưu mẫu".into());
            }
            let price = calc::calc_item(&i, &q.book).unit_price;
            keep_product(lib, Item { unit_price: price, ..i }, "Mẫu của xưởng", 0)?;
        }
        _ => return Err(format!("Lệnh không xác định: {a}")),
    }
    Ok(match path[0] {
        "add" | "dup" => Some(q.next_id),
        _ => None,
    })
}

/// Lưu một hạng mục thành sản phẩm mẫu; trùng tên thì ghi đè, giữ mã, nhóm và cao độ treo cũ.
pub fn keep_product(lib: &mut Library, i: Item, group: &str, elev: i64) -> Res<Product> {
    let old = lib.products.iter().position(|p| p.name == i.name);
    let p = Product {
        id: old.map_or_else(|| fresh_id("sp", |id| lib.products.iter().any(|p| p.id == id)), |n| lib.products[n].id.clone()),
        group: old.map_or(group.into(), |n| lib.products[n].group.clone()),
        name: i.name, desc: i.desc, unit: i.unit, price: i.unit_price, min_qty: i.min_qty, w: i.w, d: i.d, h: i.h,
        price_mode: i.price_mode, cost_mode: i.cost_mode, manual_cost: i.manual_cost,
        // Góc khuất, nẹp bù là của công trình này, không thuộc về mẫu.
        spec: Spec { ends: Default::default(), ..i.spec },
        elev: old.map_or(elev, |n| lib.products[n].elev),
    };
    match old {
        Some(n) => lib.products[n] = p.clone(),
        None => lib.products.push(p.clone()),
    }
    Ok(p)
}

/// Mã không bao giờ dùng lại (kể cả sau khi xoá), vì các báo giá cũ vẫn giữ mã
/// này trong bản chụp bảng giá của chúng.
fn fresh_id(prefix: &str, taken: impl Fn(&str) -> bool) -> String {
    let now = chrono::Utc::now().timestamp_millis();
    (now..).map(|n| format!("{prefix}{n:x}")).find(|id| !taken(id)).unwrap()
}

/// Ghi một ô trong bảng giá.
pub fn set_library(l: &mut Library, k: &str, v: &str) -> Res {
    let gone = || "Dòng này không còn tồn tại, hãy tải lại trang".to_string();
    let name = || Some(text(v, 200)).filter(|s| !s.is_empty()).ok_or("Tên không được để trống".to_string());
    match k.split('.').collect::<Vec<_>>().as_slice() {
        ["rate", f] => set_rate(&mut l.book.rates, f, v)?,
        ["join", f] => set_join(&mut l.book.join, f, v)?,
        ["craft", f] => set_craft(&mut l.book.craft, f, v)?,
        ["board", id, f] => {
            let b = l.book.boards.iter_mut().find(|b| b.id == *id).ok_or_else(gone)?;
            match *f {
                "name" => b.name = name()?,
                "thickness" => b.thickness = parse_int(v, 1, 100)?,
                "sheet_l" => b.sheet_l = parse_int(v, 300, 6_000)?,
                "sheet_w" => b.sheet_w = parse_int(v, 300, 3_000)?,
                "price" => b.price = parse_money(v)?,
                "grain" => b.grain = flag(v),
                "by_area" => b.by_area = flag(v),
                _ => return Err(unknown(k)),
            }
        }
        ["edge", id, f] => {
            let e = l.book.edges.iter_mut().find(|b| b.id == *id).ok_or_else(gone)?;
            match *f {
                "name" => e.name = name()?,
                "price" => e.price = parse_money(v)?,
                "thick" => e.thick = tenths(v, 0, 5)?,
                _ => return Err(unknown(k)),
            }
        }
        ["hwd", id, f] => {
            let h = l.book.hardware.iter_mut().find(|b| b.id == *id).ok_or_else(gone)?;
            match *f {
                "name" => h.name = name()?,
                "kind" => h.kind = HwKind::from_code(v)?,
                "unit" => h.unit = text(v, 20),
                "price" => h.price = parse_money(v)?,
                _ => return Err(unknown(k)),
            }
        }
        ["prod", id, f] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            match *f {
                "name" => p.name = name()?,
                "group" => p.group = name()?,
                "desc" => p.desc = text(v, 2_000),
                "unit" => p.unit = Unit::from_code(v)?,
                // Gõ số là giá cố định; để trống là tự tính từ giá vốn và lợi nhuận.
                "price" => {
                    p.price = parse_money(v)?;
                    p.price_mode = if p.price == 0 { PriceMode::Cost } else { PriceMode::List };
                }
                "cost" if p.cost_mode != CostMode::Spec => {
                    p.manual_cost = parse_money(v)?;
                    p.cost_mode = if p.manual_cost == 0 { CostMode::None } else { CostMode::Manual };
                }
                "min_qty" => p.min_qty = parse_dec(v, 100)?,
                "elev" => p.elev = parse_int(v, 0, 5_000)?,
                _ => return Err(unknown(k)),
            }
        }
        _ => return Err(unknown(k)),
    }
    Ok(())
}

pub fn act_library(l: &mut Library, a: &str) -> Res {
    match a.split(':').collect::<Vec<_>>().as_slice() {
        ["add", "board"] => {
            let id = fresh_id("van", |id| l.book.board(id).is_some());
            l.book.boards.push(Board { id, name: "Ván mới".into(), thickness: 17, sheet_l: 2440, sheet_w: 1220, price: 0, grain: true, by_area: false });
        }
        ["add", "edge"] => {
            let id = fresh_id("nep", |id| l.book.edge(id).is_some());
            l.book.edges.push(Edge { id, name: "Nẹp mới".into(), price: 0, thick: 10 });
        }
        ["add", "hwd"] => {
            let id = fresh_id("pk", |id| l.book.hw(id).is_some());
            l.book.hardware.push(Hardware { id, name: "Phụ kiện mới".into(), kind: HwKind::Other, unit: "cái".into(), price: 0 });
        }
        ["add", "prod"] => {
            let id = fresh_id("sp", |id| l.products.iter().any(|p| p.id == id));
            l.products.push(Product {
                id, group: "Mẫu của xưởng".into(), name: "Sản phẩm mới".into(), desc: String::new(), unit: Unit::Cai, price: 0, min_qty: Decimal::ZERO,
                w: 0, d: 0, h: 0, price_mode: PriceMode::List, cost_mode: CostMode::None, manual_cost: 0, spec: Spec::default(), elev: 0,
            });
        }
        ["del", kind, id] => {
            let users: Vec<&str> = l.products.iter().filter(|p| p.cost_mode == CostMode::Spec && p.spec.uses(id)).map(|p| p.name.as_str()).collect();
            if *kind != "prod" && !users.is_empty() {
                return Err(format!("Đang được dùng trong sản phẩm mẫu: {}", users.join(", ")));
            }
            match *kind {
                "board" => l.book.boards.retain(|b| b.id != *id),
                "edge" => l.book.edges.retain(|b| b.id != *id),
                "hwd" => l.book.hardware.retain(|b| b.id != *id),
                "prod" => l.products.retain(|b| b.id != *id),
                _ => return Err(unknown(a)),
            }
        }
        ["auto", id] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or("Dòng này không còn tồn tại, hãy tải lại trang")?;
            (p.price_mode, p.price) = (PriceMode::Cost, 0);
        }
        ["bulk", kind, v] => {
            let v = v.trim();
            let (neg, num) = match v.strip_prefix('-') {
                Some(n) => (true, n),
                None => (false, v.trim_start_matches('+')),
            };
            let p = parse_dec(num, if neg { 90 } else { 500 })?;
            if p.is_zero() {
                return Err("Nhập mức thay đổi, ví dụ 5 hoặc -3".into());
            }
            let f = Decimal::ONE + if neg { -p } else { p } / Decimal::ONE_HUNDRED;
            // Làm tròn 100 đ, riêng nẹp (giá/m rất nhỏ) làm tròn 1 đ.
            let adj = |x: i64, step: i64| (to_vnd(Decimal::from(x) * f / Decimal::from(step)) * step).min(MAX_MONEY);
            match *kind {
                "board" => l.book.boards.iter_mut().for_each(|b| b.price = adj(b.price, 100)),
                "edge" => l.book.edges.iter_mut().for_each(|b| b.price = adj(b.price, 1)),
                "hwd" => l.book.hardware.iter_mut().for_each(|b| b.price = adj(b.price, 100)),
                "prod" => l.products.iter_mut().for_each(|b| b.price = adj(b.price, 1_000)),
                _ => return Err(unknown(a)),
            }
        }
        _ => return Err(format!("Lệnh không xác định: {a}")),
    }
    Ok(())
}

impl Spec {
    /// Cấu tạo này có dùng vật tư `id` không.
    pub fn uses(&self, id: &str) -> bool {
        [&self.carcass, &self.front, &self.back, &self.edge, &self.front_edge, &self.hinge, &self.slide, &self.handle, &self.leg, &self.slider, &self.track].iter().any(|x| *x == id)
            || self.parts.iter().any(|p| p.board == id)
            || self.extras.iter().any(|e| e.hw == id)
            || self.zones().any(|z| z.front == id)
            || (id == LIFT && self.has_lift())
    }
}

pub fn set_settings(s: &mut Settings, k: &str, v: &str) -> Res {
    match k.split('.').collect::<Vec<_>>().as_slice() {
        ["company", f] => {
            let c = &mut s.company;
            let v = text(v, 300);
            match *f {
                "name" => c.name = v,
                "address" => c.address = v,
                "phone" => c.phone = v,
                "email" => c.email = v,
                "tax_code" => c.tax_code = v,
                "bank" => c.bank = v,
                _ => return Err(unknown(k)),
            }
        }
        ["prefix"] => {
            let v = text(v, 10).to_uppercase();
            if v.is_empty() || !v.chars().all(|c| c.is_ascii_alphanumeric()) {
                return Err("Ký hiệu chỉ gồm chữ không dấu và số".into());
            }
            s.prefix = v;
        }
        ["valid_days"] => s.valid_days = parse_int(v, 1, 365)?,
        ["vat_standard"] => s.vat_standard = parse_dec(v, 100)?,
        ["vat_reduced"] => s.vat_reduced = parse_dec(v, 100)?,
        ["vat_reduced_until"] => s.vat_reduced_until = v.parse().map_err(|_| "Ngày không hợp lệ")?,
        ["terms"] => s.terms = text(v, 5_000),
        ["auto_update"] => s.auto_update = v == "1",
        ["pay", i, f] => set_payment(&mut s.payments, i, f, v)?,
        _ => return Err(unknown(k)),
    }
    Ok(())
}

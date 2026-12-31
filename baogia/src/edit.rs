//! Các thao tác sửa báo giá / bảng giá. Giao diện chỉ gửi "ô nào, giá trị gì";
//! mọi kiểm tra và tính toán đều nằm ở đây và trong `calc`.

use crate::{cabin::{Cabin, Zone, ZoneKind}, calc, form::Cut, model::*, money::*, style::*};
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

fn find_item_in<'a>(sections: &'a mut [Section], id: &str) -> Res<&'a mut Item> {
    let id: u32 = id.parse().map_err(|_| unknown(id))?;
    sections.iter_mut().flat_map(|s| &mut s.items).find(|i| i.id == id).ok_or_else(|| "Hạng mục này đã bị xoá, hãy tải lại trang".into())
}

fn find_item<'a>(q: &'a mut Quote, id: &str) -> Res<&'a mut Item> {
    find_item_in(&mut q.sections, id)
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
            // Chuyển từ "giá vốn + lãi" về "theo đơn giá": giữ con số đang hiện.
            if *f == "price_mode" && v == PriceMode::List.code() {
                let i = find_item_in(&mut q.sections, id)?;
                if i.price_mode == PriceMode::Cost {
                    i.unit_price = calc::calc_item(i, &q.book).unit_price;
                }
            }
            if *f == "color0" || *f == "color1" {
                let book = &q.book;
                if !v.is_empty() && !book.has_color(v) {
                    return Err("Mã màu ván không có trong bảng giá".into());
                }
                let idx = usize::from(*f == "color1");
                let i = find_item_in(&mut q.sections, id)?;
                i.colors[idx] = v.to_string();
                // Tự đồng bộ loại ván/nẹp tương ứng bề mặt mã màu (kể cả mã Melamine không gắn ván cứng),
                // nhưng không đè ván kính/mây hoặc ván sơn đang phay CNC.
                if let Some(col) = book.color(v) {
                    if idx == 0 {
                        let cur_b = book.board(&i.spec.front);
                        let is_glass = cur_b.is_some_and(|b| b.is_glass_like());
                        let keep_milled_paint = i.spec.style.milled()
                            && cur_b.is_some_and(|b| b.surface_kind() == BoardSurface::Paint);
                        if !i.spec.front.is_empty() && !is_glass {
                            if let Some(next) = book.board_for_color(col, &i.spec.front) {
                                let blocked = keep_milled_paint
                                    && book.board(&next).is_some_and(|b| b.coated_cannot_mill());
                                if !blocked {
                                    i.spec.front = next;
                                    i.spec.front_edge = book.edge_for_board(&i.spec.front, v, &i.spec.front_edge);
                                }
                            } else if !keep_milled_paint
                                && !col.edge.is_empty()
                                && cur_b.is_some_and(|b| book.board_uses_color(b, &col.id))
                                && book.edge(&col.edge).is_some()
                            {
                                i.spec.front_edge = col.edge.clone();
                            }
                        }
                    } else {
                        let cur_b = book.board(&i.spec.carcass);
                        let is_glass = cur_b.is_some_and(|b| b.is_glass_like());
                        if !i.spec.carcass.is_empty() && !is_glass {
                            if let Some(next) = book.board_for_color(col, &i.spec.carcass) {
                                i.spec.carcass = next;
                                i.spec.edge = book.edge_for_board(&i.spec.carcass, v, &i.spec.edge);
                            } else if !col.edge.is_empty()
                                && cur_b.is_some_and(|b| book.board_uses_color(b, &col.id))
                                && book.edge(&col.edge).is_some()
                            {
                                i.spec.edge = col.edge.clone();
                            }
                        }
                    }
                }
                return Ok(());
            }
            set_item(find_item(q, id)?, f, v)?
        }
        ["spec", id, f] => set_spec(&mut find_item_in(&mut q.sections, id)?.spec, &q.book, f, v)?,
        ["part", id, n, f] => {
            let parts = &mut find_item_in(&mut q.sections, id)?.spec.parts;
            let n = idx(n, parts.len())?;
            let p = &mut parts[n];
            match *f {
                "name" => p.name = text(v, 120),
                "board" => p.board = known_board(&q.book, v)?,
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

fn known_edge(book: &PriceBook, v: &str) -> Res<String> {
    if v.is_empty() || book.edge(v).is_some() { Ok(v.into()) } else { Err("Loại nẹp không có trong bảng giá".into()) }
}

fn known_hw(book: &PriceBook, v: &str) -> Res<String> {
    if v.is_empty() || book.hw(v).is_some() { Ok(v.into()) } else { Err("Phụ kiện không có trong bảng giá".into()) }
}

/// Bộ bản lề cánh gập đôi trong bảng giá mẫu.
pub const CORNER_HINGE: &str = "bl-goc";

fn set_spec(s: &mut Spec, book: &PriceBook, f: &str, v: &str) -> Res {
    match f {
        "shape" => {
            s.shape = Shape::from_code(v)?;
            // Tủ góc cần bản lề góc; bản lề thường không mở được cánh gập.
            let ch = if s.plan == CornerPlan::Cut { &book.bindings.diag_hinge } else { &book.bindings.corner_hinge };
            if s.shape == Shape::Corner && !ch.is_empty() && book.hw(ch).is_some() {
                s.hinge = ch.clone();
            }
        }
        "carcass" => {
            let old_def = book.board(&s.carcass).map(|b| b.default_edge.as_str()).unwrap_or("");
            s.carcass = known_board(book, v)?;
            if s.edge.is_empty() || (!old_def.is_empty() && s.edge == old_def) {
                s.edge = book.edge_for_board(&s.carcass, "", &s.edge);
            }
        }
        "front" => {
            let old_def = book.board(&s.front).map(|b| b.default_edge.as_str()).unwrap_or("");
            s.front = known_board(book, v)?;
            if s.front_edge.is_empty() || (!old_def.is_empty() && s.front_edge == old_def) {
                s.front_edge = book.edge_for_board(&s.front, "", &s.front_edge);
            }
        }
        "back" => s.back = known_board(book, v)?,
        "edge" => s.edge = known_edge(book, v)?,
        "front_edge" => s.front_edge = known_edge(book, v)?,
        "hinge" => s.hinge = known_hw(book, v)?,
        "slide" => s.slide = known_hw(book, v)?,
        "handle" => s.handle = known_hw(book, v)?,
        "leg" => s.leg = known_hw(book, v)?,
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
        "slider" => s.slider = known_hw(book, v)?,
        "track" => s.track = known_hw(book, v)?,
        "arm" => s.arm = mm(v)?,
        "plinth" => s.plinth = parse_int(v, 0, if s.shape == Shape::Wall { 1_600 } else { 500 })?,
        "upper_h" => s.upper_h = mm(v)?,
        "end_panels" => s.end_panels = parse_int(v, 0, 10)?,
        "top_rails" => s.top_rails = flag(v),
        "band_all" => s.band_all = flag(v),
        "wall_mount" => s.wall_mount = flag(v),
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
        "pull_pos" => {
            s.pull_pos = PullPos::from_code(v)?;
            s.leaves.iter_mut().for_each(|l| l.pull_pos = None);
            for z in s.cabins.iter_mut().flat_map(|c| c.zones.iter_mut().chain(&mut c.up)) {
                z.pull_pos = None;
                z.leaves.iter_mut().for_each(|l| l.pull_pos = None);
            }
        }
        "plan" => {
            s.plan = CornerPlan::from_code(v)?;
            if s.shape == Shape::Corner {
                let (want, prev) = if s.plan == CornerPlan::Cut {
                    (&book.bindings.diag_hinge, &book.bindings.corner_hinge)
                } else {
                    (&book.bindings.corner_hinge, &book.bindings.diag_hinge)
                };
                if (s.hinge.is_empty() || s.hinge == *prev) && !want.is_empty() && book.hw(want).is_some() {
                    s.hinge = want.clone();
                }
            }
        }
        "recess" => s.recess = parse_int(v, 0, 300)?,
        "led" => s.led = flag(v),
        "wall_style" => s.wall_style = WallStyle::from_code(v)?,
        "altar_style" => s.altar_style = AltarStyle::from_code(v)?,
        "hood" => {
            let hs = crate::cabin::HoodStyle::from_code(v)?;
            if hs.is_none() {
                for c in &mut s.cabins {
                    c.hood = hs;
                }
            } else {
                if s.cabins.is_empty() {
                    let z = if matches!(hs, crate::cabin::HoodStyle::TWall | crate::cabin::HoodStyle::SlantedGlass) {
                        Zone { kind: ZoneKind::Lift, n: 1, ..Zone::default() }
                    } else {
                        Zone { kind: ZoneKind::Door, n: 2, ..Zone::default() }
                    };
                    s.cabins.push(Cabin { hood: hs, zones: vec![z], ..Cabin::default() });
                } else {
                    let idx = s.cabins.iter().position(|c| !c.hood.is_none()).unwrap_or(s.cabins.len() / 2);
                    s.cabins[idx].hood = hs;
                    s.cabins[idx].dish = crate::cabin::DishRack::None;
                    if matches!(hs, crate::cabin::HoodStyle::TWall | crate::cabin::HoodStyle::SlantedGlass) {
                        if let Some(z) = s.cabins[idx].zones.first_mut() {
                            z.kind = ZoneKind::Lift;
                            z.n = 1;
                        } else {
                            s.cabins[idx].zones.push(Zone { kind: ZoneKind::Lift, n: 1, ..Zone::default() });
                        }
                    }
                }
                if hs == crate::cabin::HoodStyle::SpiceLed {
                    s.led = true;
                }
            }
        }
        "dish" => {
            let dr = crate::cabin::DishRack::from_code(v)?;
            if dr.is_none() {
                for c in &mut s.cabins {
                    c.dish = dr;
                }
            } else {
                let z_kind = if dr == crate::cabin::DishRack::PullDownSwing { ZoneKind::Door } else { ZoneKind::Lift };
                let z_n = if dr == crate::cabin::DishRack::PullDownSwing { 2 } else { 1 };
                if s.cabins.is_empty() {
                    s.cabins.push(Cabin { dish: dr, zones: vec![Zone { kind: z_kind, n: z_n, ..Zone::default() }], ..Cabin::default() });
                } else {
                    let idx = s.cabins.iter().position(|c| !c.dish.is_none())
                        .or_else(|| s.cabins.iter().position(|c| c.hood.is_none()))
                        .unwrap_or(0);
                    s.cabins[idx].dish = dr;
                    s.cabins[idx].hood = crate::cabin::HoodStyle::None;
                    s.cabins[idx].void = false;
                    s.cabins[idx].repeat = false;
                    if let Some(z) = s.cabins[idx].zones.first_mut() {
                        z.kind = z_kind;
                        z.n = z_n;
                    } else {
                        s.cabins[idx].zones.push(Zone { kind: z_kind, n: z_n, ..Zone::default() });
                    }
                }
            }
        }
        "end_l" => s.ends[0].finish = crate::cabin::EndFinish::from_code(v)?,
        "end_r" => s.ends[1].finish = crate::cabin::EndFinish::from_code(v)?,
        "end_l_wide" => s.ends[0].wide_edge = Some(flag(v)),
        "end_r_wide" => s.ends[1].wide_edge = Some(flag(v)),
        _ => return Err(unknown(f)),
    }
    Ok(())
}

/// Giới hạn của cấu tạo do trang thiết kế gửi lên (giống giới hạn khi gõ từng ô).
pub fn check_spec(s: &Spec) -> Res {
    let id_ok = |v: &str| v.len() <= 80 && !v.chars().any(char::is_control);
    let txt_ok = |v: &str, max: usize| v.len() <= max && !v.chars().any(|c| c != '\n' && c.is_control());
    let top_ids_ok = [
        &s.carcass, &s.front, &s.back, &s.edge, &s.front_edge,
        &s.hinge, &s.slide, &s.handle, &s.leg, &s.slider, &s.track,
    ]
    .iter()
    .all(|v| id_ok(v));
    if !top_ids_ok {
        return Err("Mã vật tư hoặc phụ kiện trong cấu tạo vượt giới hạn cho phép".into());
    }
    let zone = |z: &Zone| {
        (0..=MAX_MM).contains(&z.h)
            && (0..=12).contains(&z.n)
            && (0..=2).contains(&z.side)
            && (0..=30).contains(&z.shelves)
            && (0..=12).contains(&z.inner)
            && (0..=500).contains(&z.shelf_inset)
            && id_ok(&z.front)
            && id_ok(&z.front_color)
            && id_ok(&z.box_color)
            && id_ok(&z.slide)
            && id_ok(&z.hinge)
            && z.shelf_ys.len() <= 30
            && z.shelf_ys.iter().all(|v| (0..=MAX_MM).contains(v))
            && z.drawer_hs.len() <= 12
            && z.drawer_hs.iter().all(|v| (0..=MAX_MM).contains(v))
            && z.extras.len() <= 20
            && z.extras.iter().all(|e| (0..=1_000).contains(&e.qty) && id_ok(&e.hw))
    };
    let cabin = |c: &Cabin| (0..=MAX_MM).contains(&c.w) && (0..=MAX_MM).contains(&c.depth) && c.zones.len() <= 12 && c.up.len() <= 12 && c.zones.iter().chain(&c.up).all(zone);
    // Nét khoét và kiểu riêng từng cánh.
    let cut = |c: &Cut| {
        let mm = -MAX_MM..=MAX_MM;
        c.on.len() <= 120
            && !c.on.chars().any(char::is_control)
            && c.at <= 3
            && c.from.iter().all(|v| (-1..=1).contains(v))
            && c.pos.iter().all(|v| mm.contains(v))
            && [c.a, c.b, c.r].iter().all(|v| (0..=MAX_MM).contains(v))
    };
    let cuts = |v: &Vec<Cut>| v.len() <= 200 && v.iter().all(cut);
    let zones = || s.cabins.iter().flat_map(|c| c.zones.iter().chain(&c.up));
    if !cuts(&s.cuts) || !s.cabins.iter().all(|c| cuts(&c.cuts) && c.tip.side <= 2 && (0..=MAX_MM).contains(&c.tip.r)) || !zones().all(|z| cuts(&z.cuts) && z.leaves.len() <= 12 && (0..=MAX_MM).contains(&z.rack_h)) || s.leaves.len() > 12 {
        return Err("Nét khoét hoặc kiểu cánh có con số vượt giới hạn cho phép".into());
    }
    if s.cabins.len() > 60 || !s.cabins.iter().all(cabin) || !s.ends.iter().all(|e| (0..=5_000).contains(&e.blind) && (0..=1_000).contains(&e.filler)) {
        return Err("Khoang tủ có con số vượt giới hạn cho phép (tối đa 60 khoang, mỗi khoang 12 ô)".into());
    }
    let pe_ok = s.panel_edits.len() <= 200
        && s.panel_edits.iter().all(|(k, e)| {
            k.len() <= 160
                && !k.chars().any(char::is_control)
                && id_ok(&e.board)
                && id_ok(&e.color)
                && id_ok(&e.edge)
                && txt_ok(&e.note, 200)
                && e.pad.iter().all(|v| (-MAX_MM..=MAX_MM).contains(v))
                && e.shift.iter().all(|v| (-MAX_MM..=MAX_MM).contains(v))
        });
    let ep_ok = s.extra_panels.len() <= 100
        && s.extra_panels.iter().all(|p| {
            txt_ok(&p.name, 120)
                && txt_ok(&p.note, 200)
                && id_ok(&p.board)
                && id_ok(&p.color)
                && id_ok(&p.edge)
                && p.o.iter().all(|v| (-MAX_MM..=MAX_MM).contains(v))
                && p.size.iter().all(|v| (1..=MAX_MM).contains(v))
                && p.ax.iter().all(|v| *v <= 2)
        });
    if !pe_ok || !ep_ok {
        return Err("Chỉnh sửa riêng từng tấm ván có con số vượt giới hạn cho phép".into());
    }
    let plinth_max = if s.shape == Shape::Wall { 1_600 } else { 500 };
    let ok = (1..=12).contains(&s.drawers_per_module)
        && [
            (s.modules, 60), (s.drawer_modules, 60), (s.open_modules, 60), (s.inner_drawers, 60), (s.shelves, 30), (s.doors_per_module, 6),
            (s.plinth, plinth_max), (s.upper_h, MAX_MM), (s.end_panels, 10),
            (s.sliding, 12), (s.arm, MAX_MM), (s.recess, 300),
        ].iter().all(|(v, max)| (0..=*max).contains(v));
    let parts = s.parts.len() <= 200
        && s.parts.iter().all(|p| {
            p.name.chars().count() <= 120
                && p.name.len() <= 360
                && !p.name.chars().any(|c| c != '\n' && c.is_control())
                && id_ok(&p.board)
                && (0..=MAX_MM).contains(&p.l)
                && (0..=MAX_MM).contains(&p.w)
                && (0..=500).contains(&p.qty)
                && (0..=2).contains(&p.edge_l)
                && (0..=2).contains(&p.edge_w)
        });
    let extras = s.extras.len() <= 100 && s.extras.iter().all(|e| (0..=1_000).contains(&e.qty) && id_ok(&e.hw));
    if ok && parts && extras { Ok(()) } else { Err("Cấu tạo có con số vượt giới hạn cho phép".into()) }
}

/// Kiểm tra và làm sạch bản chụp `Product` gửi từ giao diện 3D (`PUT /thiet-ke/{id}`, `POST /thiet-ke/mau`),
/// áp dụng đúng trần số học như `set_library` (`prod.*`) để chặn tràn `Decimal` và đơn giá âm.
pub fn check_product_snapshot(p: &mut Product) -> Res {
    let clean_line = |s: &mut String, max: usize| {
        *s = s.trim().chars().filter(|c| !c.is_control()).take(max).collect();
    };
    clean_line(&mut p.id, 80);
    clean_line(&mut p.name, 200);
    clean_line(&mut p.group, 200);
    p.desc = text(&p.desc, 2_000);
    if !(0..=MAX_MONEY).contains(&p.price) || !(0..=MAX_MONEY).contains(&p.manual_cost) {
        return Err("Đơn giá hoặc giá vốn sản phẩm mẫu vượt giới hạn cho phép".into());
    }
    let min_qty = p.min_qty.normalize();
    if min_qty < Decimal::ZERO || min_qty > Decimal::from(100) || min_qty.scale() > 4 {
        return Err("Khối lượng tối thiểu của sản phẩm mẫu vượt giới hạn cho phép".into());
    }
    p.min_qty = min_qty;
    if let Some(pct) = p.profit_pct {
        let pct = pct.normalize();
        if pct < Decimal::ZERO || pct > Decimal::from(500) || pct.scale() > 4 {
            return Err("Tỷ lệ lợi nhuận của sản phẩm mẫu vượt giới hạn cho phép".into());
        }
        p.profit_pct = Some(pct);
    }
    if !(0..=MAX_MM).contains(&p.w)
        || !(0..=MAX_MM).contains(&p.d)
        || !(0..=MAX_MM).contains(&p.h)
        || !(0..=5_000).contains(&p.elev)
    {
        return Err("Kích thước hoặc cao độ treo của sản phẩm mẫu vượt giới hạn cho phép".into());
    }
    check_spec(&p.spec)
}

pub fn item_from(p: &Product, id: u32) -> Item {
    Item {
        id,
        name: p.name.clone(),
        desc: p.desc.clone(),
        w: p.w,
        d: p.d,
        h: p.h,
        count: 1,
        unit: p.unit,
        min_qty: p.min_qty,
        price_mode: p.price_mode,
        unit_price: p.price,
        cost_mode: p.cost_mode,
        manual_cost: p.manual_cost,
        profit_pct: p.profit_pct,
        spec: p.spec.clone(),
        qty: None,
        colors: Default::default(),
        src: vec![],
        base: None,
        product_id: p.id.clone(),
        group: p.group.clone(),
    }
}

/// Mô tả vật liệu sinh từ cấu tạo (không kèm mã màu), dùng cho bảng mẫu hoặc nút "Sinh quy cách".
pub fn describe(s: &Spec, book: &PriceBook) -> String {
    describe_with_colors(s, &[String::new(), String::new()], book)
}

/// Mô tả vật tư cấu thành đầy đủ (ván, mã màu hãng, kiểu cánh, vật liệu chèn, nẹp, phụ kiện thực tế).
pub fn describe_with_colors(s: &Spec, colors: &[String; 2], book: &PriceBook) -> String {
    let b = |id: &str| book.board(id).map(|b| b.name.clone());
    let h = |id: &str| book.hw(id).map(|b| b.name.clone());
    let mut out: Vec<String> = Vec::new();
    let mut push_unique = |val: String| {
        if !val.is_empty() && !out.contains(&val) {
            out.push(val);
        }
    };
    let color_note = |board_id: &str, cid: &str| -> String {
        let glass = book.board(board_id).is_some_and(Board::is_glass_like);
        if glass {
            return String::new();
        }
        book.color_label(cid)
            .map(|c| format!(" ({})", if c.contains('·') { c } else { c.to_lowercase() }))
            .unwrap_or_default()
    };
    let looks: Vec<(DoorStyle, Pull)> = s.looks();
    match s.shape {
        Shape::Box | Shape::Corner => {
            if let Some(n) = b(&s.carcass) {
                push_unique(format!("Thùng: {n}{}", color_note(&s.carcass, &colors[1])));
            }
            let kinds: Vec<String> = DoorStyle::ALL.iter().filter(|k| **k != DoorStyle::Flat && looks.iter().any(|l| l.0 == **k)).map(|k| k.label().to_lowercase()).collect();
            let kinds = if kinds.is_empty() { String::new() } else { format!(" ({})", kinds.join(", ")) };
            if let Some(n) = b(&s.front) {
                push_unique(format!("{}{kinds}: {n}{}", if s.slides() { "Cánh lùa" } else { "Cánh" }, color_note(&s.front, &colors[0])));
            }
            for of in s.other_fronts() {
                if let Some(n) = b(of) {
                    push_unique(format!("Ô riêng: {n}"));
                }
            }
            for k in DoorStyle::ALL.iter().filter(|k| looks.iter().any(|l| l.0 == **k)) {
                if let Some((ins_id, _)) = book.bindings.insert_for(*k)
                    && let Some(n) = b(ins_id)
                {
                    push_unique(n);
                }
            }
            if let Some(n) = b(&s.back) {
                push_unique(format!("Hậu: {n}"));
            }
            for c in s.cabins.iter().filter(|c| !c.hood.is_none()) {
                push_unique(format!("Khoang máy hút mùi {} (kèm hộp che ống khói, chưa gồm thiết bị máy)", c.hood.label()));
                if c.hood == crate::cabin::HoodStyle::MantelCanopy && let Some(n) = h("phao-chi") {
                    push_unique(n);
                }
                if c.hood == crate::cabin::HoodStyle::SpiceLed && let Some(n) = h(&book.bindings.led) {
                    push_unique(n);
                }
            }
            for c in s.cabins.iter().filter(|c| !c.dish.is_none()) {
                let mut inc = Vec::new();
                if let Some(id) = c.dish.rack_hw() && let Some(n) = h(id) {
                    inc.push(n);
                }
                if let Some(id) = c.dish.lift_hw(&book.bindings.lift) && let Some(n) = h(id) {
                    inc.push(n);
                }
                if inc.is_empty() {
                    push_unique(format!("Khoang {}", c.dish.label().to_lowercase()));
                } else {
                    push_unique(format!("Khoang giá bát đĩa 2 tầng (kèm {})", inc.join(" + ")));
                }
            }
        }
        Shape::Wall => {
            push_unique(s.wall_style.label().to_string());
            if let Some(n) = b(&s.front) {
                push_unique(format!("Mặt chính: {n}{}", color_note(&s.front, &colors[0])));
            }
            if s.wall_style.two_tone() && !colors[1].is_empty() && let Some(col) = book.color_label(&colors[1]) {
                push_unique(format!("Mảng nhấn: {}", if col.contains('·') { col } else { col.to_lowercase() }));
            }
            match s.wall_style {
                WallStyle::TvMarble => {
                    if let Some(n) = b("pvc-da") { push_unique(n); }
                    if let Some(n) = b("lam-song") { push_unique(n); }
                    if let Some(n) = h("nep-inox") { push_unique(n); }
                }
                WallStyle::FullSlats => {
                    if let Some(n) = b("lam-song") { push_unique(n); }
                    if let Some(n) = h("nep-inox") { push_unique(n); }
                }
                WallStyle::ShadowGap => {
                    if let Some(n) = h("nep-inox") { push_unique(n); }
                }
                WallStyle::Headboard => {
                    if let Some(n) = b("boc-ni") { push_unique(n); }
                    if let Some(n) = h("nep-inox") { push_unique(n); }
                }
                WallStyle::Wainscot => {
                    if let Some(n) = h("phao-chi") { push_unique(n); }
                }
                WallStyle::FlutedArch => {
                    if let Some(n) = b("lam-song") { push_unique(n); }
                }
                WallStyle::MirrorGlass => {
                    if let Some(n) = b("kinh-soc") { push_unique(n); }
                    if let Some(n) = h("nep-inox") { push_unique(n); }
                }
                WallStyle::LayeredNiche => {
                    if let Some(n) = b(&s.carcass) { push_unique(format!("Hốc kệ: {n}")); }
                    if let Some(n) = h("nep-inox") { push_unique(n); }
                }
                WallStyle::DividerCnc => {
                    if let Some(n) = b("mdf-cnc") { push_unique(n); }
                    if s.plinth >= 180 && let Some(n) = h(&s.slide) { push_unique(n); }
                }
                WallStyle::ConcreteWood => {
                    if let Some(n) = b("pvc-da") { push_unique(n); }
                    if let Some(n) = b("lam-song") { push_unique(n); }
                }
                WallStyle::HiddenDoor => {
                    if let Some(n) = h("bl-am") { push_unique(n); }
                    if let Some(n) = h("khoa-cua") { push_unique(n); }
                }
                WallStyle::AltarWall => {
                    if let Some(n) = b("mdf-cnc") { push_unique(n); }
                    if let Some(n) = h("truc-chi") { push_unique(n); }
                }
            }
            if let Some(n) = h("khung-xuong") {
                push_unique(n);
            }
            if s.led && let Some(n) = h(&book.bindings.led) {
                push_unique(n);
            }
        }
        Shape::Altar => {
            push_unique(s.altar_style.label().to_string());
            if let Some(n) = b(&s.front) {
                push_unique(format!("Gỗ chính: {n}{}", color_note(&s.front, &colors[0])));
            }
            if matches!(s.altar_style, AltarStyle::Hanging | AltarStyle::Standing) && let Some(n) = b("mdf-cnc") {
                push_unique(n);
            }
            if matches!(s.altar_style, AltarStyle::Hanging | AltarStyle::Cabinet) && let Some(n) = h(&s.slide) {
                push_unique(n);
            }
            if s.altar_style == AltarStyle::Cabinet {
                if let Some(n) = h(&s.hinge) { push_unique(n); }
                if let Some(n) = h(&s.handle) { push_unique(n); }
            }
            if s.altar_style == AltarStyle::Hanging && let Some(n) = h(&book.bindings.wall_bracket) {
                push_unique(n);
            }
            if s.led && let Some(n) = h("chan-khoi") {
                push_unique(n);
            }
        }
        Shape::Flat | Shape::Bed | Shape::Desk => {
            if let Some(n) = b(&s.front) {
                push_unique(format!("{n}{}", color_note(&s.front, &colors[0])));
            }
        }
        Shape::Free => {
            let mut names: Vec<String> = s.parts.iter().filter_map(|p| b(&p.board)).collect();
            names.sort();
            names.dedup();
            for n in names {
                push_unique(n);
            }
        }
    }
    // Nẹp dán cạnh: ghi đủ cả nẹp thùng và nẹp cánh nếu hai loại khác nhau.
    let front_edge = book.edge(&s.front_edge).map(|e| e.name.clone());
    let carcass_edge = book.edge(&s.edge).map(|e| e.name.clone());
    if s.is_cabinet() && !s.front.is_empty() && !book.board(&s.front).is_some_and(|b| b.by_area) && s.front_edge != s.edge {
        if let Some(e) = carcass_edge {
            push_unique(format!("Nẹp thùng: {e}"));
        }
        if let Some(e) = front_edge {
            push_unique(format!("Nẹp cánh: {e}"));
        }
    } else if let Some(e) = if s.front.is_empty() || s.shape == Shape::Free { carcass_edge } else { front_edge.or(carcass_edge) } {
        push_unique(e);
    }
    if s.is_cabinet() {
        if !s.front.is_empty() {
            if s.slides() {
                if let Some(n) = h(&s.slider) { push_unique(n); }
                if let Some(n) = h(&s.track) { push_unique(n); }
            } else if let Some(n) = h(&s.hinge) {
                push_unique(n);
            }
            // Tay nắm ghi theo đúng kiểu đang dùng.
            for k in Pull::ALL.iter().filter(|k| looks.iter().any(|l| l.1 == **k)) {
                let label = match book.bindings.pull_hw(*k) {
                    _ if *k == Pull::Bar => h(&s.handle),
                    Some((id, _)) => h(id).or_else(|| h(&s.handle)),
                    None if *k != Pull::None => Some(k.label().to_string()),
                    None => None,
                };
                if let Some(n) = label {
                    push_unique(n);
                }
            }
        }
        if s.has_lift() && let Some(n) = h(&book.bindings.lift) {
            push_unique(n);
        }
        if s.shape == Shape::Box && s.has_drawers() && let Some(n) = h(&s.slide) {
            push_unique(n);
        }
        if !s.leg.is_empty() && let Some(n) = h(&s.leg) {
            push_unique(n);
        }
        if s.wall_mount && let Some(n) = h(&book.bindings.wall_bracket) {
            push_unique(n);
        }
        if s.zones().any(|z| z.led) && let Some(n) = h(&book.bindings.led) {
            push_unique(n);
        }
        if s.zones().any(|z| z.rod) && let Some(n) = h(&book.bindings.rod) {
            push_unique(n);
        }
        if s.zones().any(|z| z.rack == Rack::Stems) && let Some(n) = h(&book.bindings.stem_rack) {
            push_unique(n);
        }
        if s.zones().any(|z| matches!(z.rack, Rack::Cells | Rack::Cross)) {
            push_unique("Ô kệ để chai rượu".into());
        }
        if s.recess > 0 {
            push_unique(format!("Nẹp viền âm tường {} mm", s.recess));
        }
    }
    for e in s.extras.iter().filter(|e| e.qty > 0) {
        if let Some(n) = h(&e.hw) {
            push_unique(n);
        }
    }
    out.join("; ")
}

/// Đồng bộ bản chụp giá của báo giá từ Bảng giá hiện hành.
/// Nếu `all == true`, đồng bộ luôn định mức nhân công/hao hụt, lợi nhuận nhóm, quy cách liên kết và giá vốn nhập tay của hạng mục gắn với mẫu.
pub fn sync_quote_from_library(q: &mut Quote, lib: &Library, all: bool) {
    if all {
        q.book.refresh_all(&lib.book);
        for s in &mut q.sections {
            for i in &mut s.items {
                if i.cost_mode == CostMode::Manual
                    && !i.product_id.is_empty()
                    && let Some(p) = lib.products.iter().find(|p| p.id == i.product_id && p.cost_mode == CostMode::Manual)
                {
                    i.manual_cost = p.manual_cost;
                }
            }
        }
    } else {
        q.book.refresh_materials(&lib.book);
    }
}

/// Kiểm tra có hạng mục thuê ngoài nào trong báo giá có `manual_cost` khác với Bảng giá hiện hành không.
pub fn changed_manual_items(q: &Quote, lib: &Library) -> Vec<String> {
    let mut out = Vec::new();
    for i in q.items() {
        if i.cost_mode == CostMode::Manual
            && !i.product_id.is_empty()
            && let Some(p) = lib.products.iter().find(|p| p.id == i.product_id && p.cost_mode == CostMode::Manual)
            && p.manual_cost != i.manual_cost
            && !out.contains(&p.name)
        {
            out.push(p.name.clone());
        }
    }
    out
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
                    product_id: String::new(), group: String::new(),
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
            let it = find_item_in(&mut q.sections, id)?;
            it.desc = describe_with_colors(&it.spec, &it.colors, &q.book);
        }
        ["cabreset", id] => {
            let s = &mut find_item(q, id)?.spec;
            (s.cabins, s.ends) = (vec![], Default::default());
        }
        ["refresh"] => sync_quote_from_library(q, lib, false),
        ["refresh-all"] => sync_quote_from_library(q, lib, true),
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
        profit_pct: i.profit_pct,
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

fn parse_hex(v: &str) -> Res<String> {
    let s = v.trim();
    if s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(s.to_lowercase())
    } else {
        Err("Mã màu HEX phải có dạng #rrggbb, ví dụ #d4bc96".into())
    }
}

/// Ghi một ô trong bảng giá.
pub fn set_library(l: &mut Library, k: &str, v: &str) -> Res {
    let gone = || "Dòng này không còn tồn tại, hãy tải lại trang".to_string();
    let name = || Some(text(v, 200)).filter(|s| !s.is_empty()).ok_or("Tên không được để trống".to_string());
    match k.split('.').collect::<Vec<_>>().as_slice() {
        ["rate", f] => set_rate(&mut l.book.rates, f, v)?,
        ["join", f] => set_join(&mut l.book.join, f, v)?,
        ["craft", f] => set_craft(&mut l.book.craft, f, v)?,
        ["gprof", group] => {
            let group = text(group, 120);
            if group.is_empty() {
                return Err("Nhóm sản phẩm không hợp lệ".into());
            }
            if v.trim().is_empty() {
                l.book.group_profits.remove(&group);
            } else {
                let max = if l.book.rates.profit_mode == ProfitMode::Margin { 90 } else { 500 };
                l.book.group_profits.insert(group, parse_dec(v, max)?);
            }
        }
        ["bind", f] => {
            let known_prod = |id: &str| -> Res<String> {
                if id.is_empty() || l.products.iter().any(|p| p.id == id) { Ok(id.into()) } else { Err("Sản phẩm không có trong bảng giá".into()) }
            };
            match *f {
                "paint_board" => l.book.bindings.paint_board = known_board(&l.book, v)?,
                "glass_insert" => l.book.bindings.glass_insert = known_board(&l.book, v)?,
                "rattan_insert" => l.book.bindings.rattan_insert = known_board(&l.book, v)?,
                "mirror_insert" => l.book.bindings.mirror_insert = known_board(&l.book, v)?,
                "led" => l.book.bindings.led = known_hw(&l.book, v)?,
                "rod" => l.book.bindings.rod = known_hw(&l.book, v)?,
                "lift" => l.book.bindings.lift = known_hw(&l.book, v)?,
                "wall_bracket" => l.book.bindings.wall_bracket = known_hw(&l.book, v)?,
                "stem_rack" => l.book.bindings.stem_rack = known_hw(&l.book, v)?,
                "corner_hinge" => l.book.bindings.corner_hinge = known_hw(&l.book, v)?,
                "diag_hinge" => l.book.bindings.diag_hinge = known_hw(&l.book, v)?,
                "pull_knob" => l.book.bindings.pull_knob = known_hw(&l.book, v)?,
                "pull_long" => l.book.bindings.pull_long = known_hw(&l.book, v)?,
                "pull_cup" => l.book.bindings.pull_cup = known_hw(&l.book, v)?,
                "pull_lip" => l.book.bindings.pull_lip = known_hw(&l.book, v)?,
                "pull_gola" => l.book.bindings.pull_gola = known_hw(&l.book, v)?,
                "pull_push" => l.book.bindings.pull_push = known_hw(&l.book, v)?,
                "stone_product" => l.book.bindings.stone_product = known_prod(v)?,
                "wood_floor_product" => l.book.bindings.wood_floor_product = known_prod(v)?,
                "tile_floor_product" => l.book.bindings.tile_floor_product = known_prod(v)?,
                "skirt_product" => l.book.bindings.skirt_product = known_prod(v)?,
                "ceiling_product" => l.book.bindings.ceiling_product = known_prod(v)?,
                "tray_product" => l.book.bindings.tray_product = known_prod(v)?,
                "led_ceil_product" => l.book.bindings.led_ceil_product = known_prod(v)?,
                "paint_product" => l.book.bindings.paint_product = known_prod(v)?,
                _ => return Err(unknown(k)),
            }
        }
        ["board", id, f] => {
            if *f == "default_edge" {
                let e = known_edge(&l.book, v)?;
                l.book.boards.iter_mut().find(|b| b.id == *id).ok_or_else(gone)?.default_edge = e;
                return Ok(());
            }
            let b = l.book.boards.iter_mut().find(|b| b.id == *id).ok_or_else(gone)?;
            match *f {
                "name" => b.name = name()?,
                "thickness" => b.thickness = parse_int(v, 1, 100)?,
                "sheet_l" => b.sheet_l = parse_int(v, 300, 6_000)?,
                "sheet_w" => b.sheet_w = parse_int(v, 300, 3_000)?,
                "price" => b.price = parse_money(v)?,
                "grain" => b.grain = flag(v),
                "by_area" => b.by_area = flag(v),
                "surface" => b.surface = if v.is_empty() { None } else { Some(BoardSurface::from_code(v)?) },
                _ => return Err(unknown(k)),
            }
        }
        ["color", id, f] => {
            let pos = l.book.colors.iter().position(|c| c.id == *id).ok_or_else(gone)?;
            match *f {
                "sku" => l.book.colors[pos].sku = text(v, 60),
                "name" => l.book.colors[pos].name = name()?,
                "brand" => l.book.colors[pos].brand = text(v, 80),
                "surface" => {
                    let allowed = ["", "melamine", "laminate", "acrylic", "veneer", "khac"];
                    if !allowed.contains(&v) {
                        return Err(format!("Bề mặt không hợp lệ: {v}"));
                    }
                    l.book.colors[pos].surface = v.into();
                }
                "subline" => l.book.colors[pos].subline = text(v, 80),
                "group" => l.book.colors[pos].group = name()?,
                "hex" => l.book.colors[pos].hex = parse_hex(v)?,
                "pattern" => {
                    let allowed = ["", "go", "goth", "da", "tra", "maicat", "betong", "vai", "kl"];
                    if !allowed.contains(&v) {
                        return Err(format!("Kiểu vân không hợp lệ: {v}"));
                    }
                    l.book.colors[pos].pattern = v.into();
                }
                "finish" => {
                    let allowed = ["", "matte", "satin", "gloss", "supermatte", "textured", "metallic", "stone", "fabric", "pearl"];
                    if !allowed.contains(&v) {
                        return Err(format!("Hoàn thiện bề mặt không hợp lệ: {v}"));
                    }
                    l.book.colors[pos].finish = v.into();
                }
                "board" => {
                    let board = known_board(&l.book, v)?;
                    let auto_edge = if !board.is_empty() && l.book.colors[pos].edge.is_empty() {
                        Some(l.book.edge_for_board(&board, "", ""))
                    } else {
                        None
                    };
                    let c = &mut l.book.colors[pos];
                    c.board = board;
                    if let Some(edge) = auto_edge {
                        c.edge = edge;
                    }
                }
                "edge" => {
                    let edge = known_edge(&l.book, v)?;
                    l.book.colors[pos].edge = edge;
                }
                "price" => l.book.colors[pos].price = parse_money(v)?,
                "edge_price" => l.book.colors[pos].edge_price = parse_money(v)?,
                "grain" => {
                    l.book.colors[pos].grain = match v {
                        "" | "auto" => None,
                        "1" => Some(true),
                        "0" => Some(false),
                        _ => return Err(unknown(k)),
                    };
                }
                _ => return Err(unknown(k)),
            }
        }
        ["edge", id, f] => {
            let valid_wide = if *f == "wide_id" && !v.is_empty() { Some(known_edge(&l.book, v)?) } else { None };
            let e = l.book.edges.iter_mut().find(|b| b.id == *id).ok_or_else(gone)?;
            match *f {
                "name" => e.name = name()?,
                "price" => e.price = parse_money(v)?,
                "thick" => e.thick = tenths(v, 0, 5)?,
                "width" => e.width = parse_int(v, 10, 120)?,
                "wide_id" => e.wide_id = valid_wide.unwrap_or_default(),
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
                "w" => p.w = mm(v)?,
                "d" => p.d = mm(v)?,
                "h" => p.h = mm(v)?,
                // Gõ số là giá cố định; để trống là tự tính từ giá vốn và lợi nhuận.
                "price" => {
                    p.price = parse_money(v)?;
                    p.price_mode = if p.price == 0 { PriceMode::Cost } else { PriceMode::List };
                }
                "cost" if p.cost_mode != CostMode::Spec => {
                    p.manual_cost = parse_money(v)?;
                    p.cost_mode = if p.manual_cost == 0 { CostMode::None } else { CostMode::Manual };
                }
                "cost_mode" => {
                    p.cost_mode = CostMode::from_code(v)?;
                    if p.cost_mode == CostMode::Spec
                        && p.spec.carcass.is_empty()
                        && let Some(b) = l.book.boards.first()
                    {
                        p.spec.carcass = b.id.clone();
                        p.spec.front = b.id.clone();
                        p.spec.edge = l.book.edge_for_board(&b.id, "", "pvc1");
                        p.spec.front_edge = p.spec.edge.clone();
                    }
                }
                "profit_pct" => p.profit_pct = if v.trim().is_empty() { None } else { Some(parse_dec(v, 500)?) },
                "min_qty" => p.min_qty = parse_dec(v, 100)?,
                "elev" => p.elev = parse_int(v, 0, 5_000)?,
                _ => return Err(unknown(k)),
            }
        }
        ["prodspec", id, f] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            set_spec(&mut p.spec, &l.book, f, v)?;
        }
        ["prodpart", id, n, f] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            let n = idx(n, p.spec.parts.len())?;
            let part = &mut p.spec.parts[n];
            match *f {
                "name" => part.name = text(v, 120),
                "board" => part.board = known_board(&l.book, v)?,
                "l" => part.l = mm(v)?,
                "w" => part.w = mm(v)?,
                "qty" => part.qty = parse_int(v, 0, 500)?,
                "edge_l" => part.edge_l = parse_int(v, 0, 2)?,
                "edge_w" => part.edge_w = parse_int(v, 0, 2)?,
                _ => return Err(unknown(k)),
            }
        }
        ["prodhw", id, n] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            let n = idx(n, p.spec.extras.len())?;
            p.spec.extras[n].qty = parse_int(v, 0, 1_000)?;
        }
        _ => return Err(unknown(k)),
    }
    Ok(())
}

pub fn act_library(l: &mut Library, a: &str) -> Res {
    let gone = || "Dòng này không còn tồn tại, hãy tải lại trang".to_string();
    match a.split(':').collect::<Vec<_>>().as_slice() {
        ["add", "board"] => {
            let id = fresh_id("van", |id| l.book.board(id).is_some());
            l.book.boards.push(Board {
                id, name: "Ván mới".into(), thickness: 17, sheet_l: 2440, sheet_w: 1220, price: 0, grain: true, by_area: false,
                default_edge: l.book.edges.first().map(|e| e.id.clone()).unwrap_or_default(),
                surface: Some(BoardSurface::Melamine),
            });
        }
        ["add", "color"] => {
            let id = fresh_id("mau", |id| l.book.colors.iter().any(|c| c.id == id));
            let (board, surface) = l.book.boards
                .iter()
                .find(|b| !b.by_area && b.thickness >= 15)
                .map(|b| {
                    let surf = match b.surface_kind() {
                        BoardSurface::Melamine => "melamine",
                        BoardSurface::Laminate => "laminate",
                        BoardSurface::Acrylic => "acrylic",
                        BoardSurface::Veneer => "veneer",
                        _ => "khac",
                    };
                    (b.id.clone(), surf)
                })
                .unwrap_or_else(|| (String::new(), "melamine"));
            let edge = l.book.edge_for_board(&board, "", "");
            l.book.colors.insert(0, BoardColor {
                id,
                sku: "MS mới".into(),
                name: "Mã màu ván mới".into(),
                brand: "An Cường".into(),
                surface: surface.into(),
                subline: String::new(),
                group: "Vân gỗ".into(),
                hex: "#d4bc96".into(),
                pattern: "go".into(),
                finish: "matte".into(),
                tex: String::new(),
                tex_aspect: 0,
                board,
                edge,
                price: 0,
                edge_price: 0,
                grain: None,
            });
        }
        ["add", "edge"] => {
            let id = fresh_id("nep", |id| l.book.edge(id).is_some());
            l.book.edges.push(Edge { id, name: "Nẹp mới".into(), price: 0, thick: 10, width: 21, wide_id: String::new() });
        }
        ["add", "hwd"] => {
            let id = fresh_id("pk", |id| l.book.hw(id).is_some());
            l.book.hardware.push(Hardware { id, name: "Phụ kiện mới".into(), kind: HwKind::Other, unit: "cái".into(), price: 0 });
        }
        ["add", "prod"] => {
            let id = fresh_id("sp", |id| l.products.iter().any(|p| p.id == id));
            l.products.push(Product {
                id, group: "Mẫu của xưởng".into(), name: "Sản phẩm mới".into(), desc: String::new(), unit: Unit::Cai, price: 0, min_qty: Decimal::ZERO,
                w: 0, d: 0, h: 0, price_mode: PriceMode::List, cost_mode: CostMode::None, manual_cost: 0, spec: Spec::default(), elev: 0, profit_pct: None,
            });
        }
        ["del", "color", id] => {
            l.book.colors.retain(|c| c.id != *id);
        }
        ["del", kind, id] => {
            if *kind != "prod" {
                let users: Vec<&str> = l.products.iter().filter(|p| p.cost_mode == CostMode::Spec && p.spec.uses_in(id, &l.book)).map(|p| p.name.as_str()).collect();
                if !users.is_empty() {
                    return Err(format!("Đang được dùng trong sản phẩm mẫu: {}", users.join(", ")));
                }
                if (*kind == "board" && l.book.bindings.uses_board(id)) || (*kind == "hwd" && l.book.bindings.uses_hw(id)) {
                    return Err("Đang được gắn trong mục “Vật tư mặc định”; hãy đổi sang vật tư khác trước khi xoá".into());
                }
                if *kind == "board" || *kind == "edge" {
                    let mut sample: Vec<String> = Vec::with_capacity(5);
                    let mut total: usize = 0;
                    for c in &l.book.colors {
                        if (*kind == "board" && c.board == *id) || (*kind == "edge" && c.edge == *id) {
                            if sample.len() < 5 {
                                sample.push(c.short_label());
                            }
                            total += 1;
                        }
                    }
                    if total > 0 {
                        let list = if total > 5 {
                            format!("{} và {} mã khác", sample.join(", "), total - 5)
                        } else {
                            sample.join(", ")
                        };
                        return Err(format!("Đang được dùng trong mã màu ván: {list}"));
                    }
                }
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
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            (p.price_mode, p.price) = (PriceMode::Cost, 0);
        }
        ["prodpartadd", id] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            let board = if p.spec.front.is_empty() { p.spec.carcass.clone() } else { p.spec.front.clone() };
            p.spec.parts.push(CustomPart { name: "Chi tiết".into(), board, l: 0, w: 0, qty: 1, edge_l: 2, edge_w: 2 });
        }
        ["prodpartdel", id, n] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            let n = idx(n, p.spec.parts.len())?;
            p.spec.parts.remove(n);
        }
        ["prodhwadd", id, hw] => {
            if l.book.hw(hw).is_none() {
                return Err("Phụ kiện không có trong bảng giá".into());
            }
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            match p.spec.extras.iter_mut().find(|e| e.hw == *hw) {
                Some(e) => e.qty += 1,
                None => p.spec.extras.push(ExtraHw { hw: (*hw).to_string(), qty: 1 }),
            }
        }
        ["prodhwdel", id, n] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            let n = idx(n, p.spec.extras.len())?;
            p.spec.extras.remove(n);
        }
        ["prodcabreset", id] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            (p.spec.cabins, p.spec.ends) = (vec![], Default::default());
        }
        ["prodmkdesc", "all"] => {
            for p in &mut l.products {
                if p.cost_mode == CostMode::Spec {
                    p.desc = describe(&p.spec, &l.book);
                }
            }
        }
        ["prodmkdesc", id] => {
            let p = l.products.iter_mut().find(|p| p.id == *id).ok_or_else(gone)?;
            if p.cost_mode == CostMode::Spec {
                p.desc = describe(&p.spec, &l.book);
            }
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
                "color" => l.book.colors.iter_mut().for_each(|c| {
                    if c.price > 0 { c.price = adj(c.price, 100); }
                    if c.edge_price > 0 { c.edge_price = adj(c.edge_price, 1); }
                }),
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
    /// Cấu tạo này có dùng vật tư `id` không (gồm cả vật tư ngầm theo kiểu cánh, tay nắm, LED, suốt treo, bát treo).
    pub fn uses_in(&self, id: &str, book: &PriceBook) -> bool {
        if [&self.carcass, &self.front, &self.back, &self.edge, &self.front_edge, &self.hinge, &self.slide, &self.handle, &self.leg, &self.slider, &self.track].iter().any(|x| *x == id)
            || self.parts.iter().any(|p| p.board == id)
            || self.extras.iter().any(|e| e.hw == id)
            || self.zones().any(|z| z.front == id)
        {
            return true;
        }
        let b = &book.bindings;
        if (id == b.lift && self.has_lift())
            || (id == b.wall_bracket && self.wall_mount && self.is_cabinet())
            || (id == b.led && (self.led || self.zones().any(|z| z.led) || self.cabins.iter().any(|c| c.hood == crate::cabin::HoodStyle::SpiceLed)))
            || (id == "phao-chi" && self.cabins.iter().any(|c| c.hood == crate::cabin::HoodStyle::MantelCanopy))
            || self.cabins.iter().any(|c| c.dish.rack_hw() == Some(id) || c.dish.lift_hw(&b.lift) == Some(id))
            || (id == b.rod && self.zones().any(|z| z.rod))
            || (id == b.stem_rack && self.zones().any(|z| z.rack == Rack::Stems))
        {
            return true;
        }
        let looks = self.looks();
        looks.iter().any(|(st, pl)| {
            b.insert_for(*st).is_some_and(|(ins, _)| ins == id)
                || b.pull_hw(*pl).is_some_and(|(hw, _)| hw == id)
        })
    }

    /// Cấu tạo này có dùng vật tư `id` không (theo ánh xạ mặc định).
    pub fn uses(&self, id: &str) -> bool {
        self.uses_in(id, &PriceBook::default())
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

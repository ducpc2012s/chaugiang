//! Tab thiết kế 3D: danh sách, khung trang vẽ và dữ liệu cho giao diện.

use super::{App, Edit, Err, Res, S, XLSX, download, drawings, goto, icons, production, ui::*};
use crate::{calc::calc_quote, design::*, form::CutKind, model::*, money::fmt_money, production::plan, scene, store::{DesignRow, Store}, style::{DoorStyle, Pull, Rack}};
use axum::{
    Form, Json,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::IntoResponse,
};
use maud::{Html, html};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, Default)]
pub struct Filter {
    #[serde(default)]
    q: String,
    #[serde(default)]
    tt: String,
}

fn list_view(app: &App, f: &Filter) -> Res<Html> {
    let trash = f.tt == "rac";
    Ok(list(&app.store().designs(&f.q, trash)?, &f.q, trash))
}

pub async fn index(State(app): S, Query(f): Query<Filter>) -> Res<Html> {
    list_view(&app, &f)
}

pub async fn index_act(State(app): S, Query(f): Query<Filter>, Form(e): Form<Edit>) -> Res {
    let id = |s: &str| s.parse::<i64>().map_err(|_| Err::NotFound);
    match e.k.split(':').collect::<Vec<_>>().as_slice() {
        ["new"] => {
            let d = Design { name: format!("Thiết kế {}", vn_date(crate::store::today())), ..Design::default() };
            return Ok(goto(format!("/thiet-ke/{}", app.store().add_design(&d)?)));
        }
        ["sample"] => {
            let s = app.store();
            let d = sample(&s.library()?);
            return Ok(goto(format!("/thiet-ke/{}", s.add_design(&d)?)));
        }
        ["copy", i] => {
            let s = app.store();
            let d = load(&s, id(i)?)?.0;
            return Ok(goto(format!("/thiet-ke/{}", s.add_design(&Design { name: format!("{} (bản sao)", d.name), ..d })?)));
        }
        ["trash", i] => app.store().delete_design(id(i)?, true)?,
        ["restore", i] => app.store().delete_design(id(i)?, false)?,
        _ => return Err(Err::User("Lệnh không xác định".into())),
    }
    Ok(list_view(&app, &f)?.into_response())
}

fn load(s: &Store, id: i64) -> Res<(Design, i64)> {
    s.design(id)?.ok_or(Err::NotFound)
}

fn list(rows: &[DesignRow], search: &str, trash: bool) -> Html {
    let on = |x: bool| x.then_some("true");
    let body = html! {
        div.bar {
            div.titled {
                h1 { @if trash { "Thùng rác · 3D" } @else { "Thiết kế 3D" } }
                span.sub { "(" (rows.len()) ")" }
            }
            div.actions {
                button data-act="sample" { (icons::home()) "Mở căn hộ mẫu" }
                button.primary data-act="new" { (icons::plus()) "Thiết kế mới" }
            }
        }
        form.filter method="get" action="/thiet-ke" {
            div.search-box {
                (icons::search())
                input type="search" name="q" value=(search) placeholder="Tìm tên công trình, khách hàng, điện thoại…" aria-label="Tìm thiết kế";
            }
            @if trash { input type="hidden" name="tt" value="rac"; }
            nav.pills aria-label="Trạng thái bản vẽ" {
                a href="/thiet-ke" aria-current=[on(!trash)] { "Đang dùng" }
                a href="/thiet-ke?tt=rac" aria-current=[on(trash)] { (icons::trash()) "Thùng rác" }
            }
            button.icon-btn type="submit" title="Tìm" aria-label="Tìm" { (icons::search()) }
        }
        @if rows.is_empty() {
            div.empty {
                @if trash { p { "Thùng rác trống." } }
                @else if !search.is_empty() { p { "Không có thiết kế nào khớp. " a href="/thiet-ke" { "Xem tất cả" } } }
                @else {
                    p { "Dựng lại căn hộ từ số đo khảo sát, kéo thả nội thất, rồi tạo báo giá và bảng cắt ván từ chính bản vẽ." }
                    p { "Lần đầu dùng, nên mở căn hộ mẫu để xem thử." }
                }
            }
        } @else {
            div.scroll role="region" aria-label="Danh sách thiết kế 3D" tabindex="0" { table.rows {
                thead { tr {
                    th scope="col" { "Công trình" }
                    th scope="col" { "Khách hàng" }
                    th.r scope="col" { "Số phòng" }
                    th.r scope="col" { "Số đồ vật" }
                    th scope="col" { "Sửa lần cuối" }
                    th.r scope="col" { "Thao tác" }
                } }
                tbody { @for r in rows { tr {
                    td { a href={ "/thiet-ke/" (r.id) } { b { @if r.name.is_empty() { "Chưa đặt tên" } @else { (r.name) } } } }
                    td { @if r.customer.is_empty() { span.mute { "chưa nhập" } } @else { (r.customer) } }
                    td.r { (r.rooms) }
                    td.r { (r.objects) }
                    td.mute { (r.updated) }
                    td.r {
                        div.row-acts {
                            @if trash {
                                button.icon-btn.sm data-act={ "restore:" (r.id) } title="Khôi phục" aria-label="Khôi phục" { (icons::restore()) }
                            } @else {
                                a.btn.icon-btn.sm href={ "/thiet-ke/" (r.id) } title="Mở thiết kế 3D" aria-label="Mở thiết kế 3D" { (icons::cube_sm()) }
                                button.icon-btn.sm data-act={ "copy:" (r.id) } title="Nhân bản" aria-label="Nhân bản" { (icons::copy()) }
                                button.icon-btn.sm.danger data-act={ "trash:" (r.id) } data-confirm={ "Chuyển thiết kế “" (r.name) "” vào thùng rác?" } title="Xoá" aria-label="Xoá" { (icons::trash()) }
                            }
                        }
                    }
                } } }
            } }
        }
    };
    page("Thiết kế 3D", Tab::Design, body)
}

/// Khung trang vẽ; nội dung do `design.js` dựng từ dữ liệu ở `/du-lieu`.
pub async fn editor(State(app): S, Path(id): Path<i64>) -> Res<Html> {
    let (d, _) = load(&app.store(), id)?;
    let title = if d.name.is_empty() { "Thiết kế 3D" } else { d.name.as_str() };
    Ok(page_with(title, Tab::Design, html! { div #tk data-id=(id) { p.mute.dang { "Đang mở bản vẽ…" } } }, Some("/static/design.js")))
}

/// Hình khối và danh sách tấm ván (để chọn, khoét) của một vật.
fn geometry(lib: &Library, r: &Shape3) -> (Vec<scene::Prim>, Vec<scene::Piece>) {
    let size = (r.w.clamp(1, 30_000), r.d.clamp(0, 30_000), r.h.clamp(1, 30_000));
    match (&r.spec, r.kind.as_str()) {
        (Some(s), PRODUCT) if crate::edit::check_spec(s).is_ok() => {
            let x = if r.by_spec { crate::calc::explode(s, size.0, size.1, size.2, &lib.book) } else { Default::default() };
            (scene::shapes(&x, s, size, r.stone, r.by_spec, &lib.book), scene::pieces(&x, &lib.book))
        }
        (_, PRODUCT) => (scene::product(&Spec::default(), size, r.stone, false, &lib.book), vec![]),
        (_, k) => (scene::decor_prims(k, size), vec![]),
    }
}

/// Các khoang của tủ, để vẽ mặt đứng và chỉnh tay (hỗ trợ cả tủ cánh mở lẫn khoang trong tủ cánh lùa).
fn cabins(lib: &Library, r: &Shape3) -> Option<Value> {
    let s = r.spec.as_ref().filter(|s| r.kind == PRODUCT && r.by_spec && s.shape == Shape::Box && crate::edit::check_spec(s).is_ok())?;
    let w = r.w.clamp(1, 30_000);
    let h = r.h.clamp(1, 30_000);
    let lua = if s.slides() && !s.front.is_empty() { s.sliding.max(2) } else { 0 };
    let pb = if s.front.is_empty() { s.carcass.as_str() } else { s.front.as_str() };
    let tp = lib.book.board(pb).map_or(0, |b| b.thickness);
    let round = [
        lua == 0 && s.cabins.first().is_some_and(|c| c.tip.side == 1),
        lua == 0 && s.cabins.last().is_some_and(|c| c.tip.side == 2),
    ];
    let end_cfg = if lua > 0 {
        let mut s_lua = s.clone();
        s_lua.ends.iter_mut().for_each(|e| { e.blind = 0; e.filler = 0; e.butt = false; });
        crate::cabin::resolve_ends(&s_lua, [false, false])
    } else {
        crate::cabin::resolve_ends(s, round)
    };
    let clad_t = [0, 1].map(|k| if end_cfg[k].0 == crate::cabin::EndFinish::Clad && tp > 0 { tp } else { 0 });
    let w_body = (w - clad_t[0] - clad_t[1]).max(0);
    let mut lay = if lua > 0 {
        if s.cabins.is_empty() {
            let n = if s.modules > 0 { s.modules } else { lua * ((w_body + lua * 920 - 1) / (lua * 920)).max(1) };
            crate::cabin::layout(&Spec { modules: n, drawer_modules: 0, open_modules: 0, inner_drawers: 0, cabins: vec![], ends: Default::default(), ..s.clone() }, w_body, h)
        } else {
            crate::cabin::layout(&Spec { ends: Default::default(), ..s.clone() }, w_body, h)
        }
    } else {
        crate::cabin::layout(s, w_body, h)
    };
    for b in &mut lay.bays {
        b.x += clad_t[0];
        b.bx += clad_t[0];
    }
    let mut v = json!(lay);
    v["t"] = json!(lib.book.board(&s.carcass).map_or(17, |b| b.thickness));
    v["ends"] = json!(end_cfg.map(|(f, wide)| json!({ "finish": f.code(), "label": f.label(), "wide": wide })));
    v["clad"] = json!(clad_t);
    Some(v)
}

/// Thẻ sản phẩm cho thư viện 3D.
fn card(p: &Product, lib: &Library) -> Value {
    let by_spec = p.cost_mode == CostMode::Spec;
    let prims = scene::product(&p.spec, (p.w, p.d, p.h), p.spec.top_rails, by_spec, &lib.book);
    json!({ "product": p, "price": match crate::calc::unit_prices(&crate::edit::item_from(p, 0), &lib.book).price { 0 => "chưa có giá".into(), v => format!("{} đ/{}", fmt_money(v), p.unit.short()) }, "prims": prims, "wood": lib.book.board(&p.spec.front).is_none_or(|b| b.grain) })
}

/// Lưu một tủ đã chỉnh thành mẫu trong bảng giá để dùng lại. Trùng tên thì ghi đè mẫu cũ của xưởng.
pub async fn keep(State(app): S, Json(mut o): Json<Object>) -> Res<Json<Value>> {
    o.name = o.name.trim().chars().filter(|c| !c.is_control()).take(200).collect();
    o.color = o.color.trim().chars().filter(|c| !c.is_control()).take(80).collect();
    o.color2 = o.color2.trim().chars().filter(|c| !c.is_control()).take(80).collect();
    if o.name.is_empty() {
        return Err(Err::User("Hãy đặt tên cho mẫu tủ".into()));
    }
    if let Some(s) = &o.spec {
        crate::edit::check_spec(s)?;
    }
    if let Some(p) = o.product.as_deref_mut() {
        crate::edit::check_product_snapshot(p)?;
    }
    if o.kind != PRODUCT
        || !(1..=30_000).contains(&o.w)
        || !(0..=30_000).contains(&o.d)
        || !(1..=30_000).contains(&o.h)
        || !(0..=5_000).contains(&o.z)
    {
        return Err(Err::User("Kích thước tủ chưa hợp lệ".into()));
    }
    let s = app.store();
    let mut lib = s.library()?;
    let i = item_of(&o, &lib).ok_or(Err::NotFound)?;
    let desc = crate::edit::describe(&i.spec, &lib.book);
    let p = crate::edit::keep_product(&mut lib, Item { desc, ..i }, "Mẫu của xưởng", o.z)?;
    let out = card(&p, &lib);
    s.save_library(&lib)?;
    Ok(Json(out))
}

/// Lưu một cụm tủ thành Combo của xưởng để kéo thả dùng lại ở các công trình khác.
pub async fn keep_combo(State(app): S, Json(combo): Json<Combo>) -> Res<Json<Value>> {
    let s = app.store();
    let mut lib = s.library()?;
    let saved = crate::combos::normalize_custom_combo(combo, &lib)?;
    if let Some(slot) = lib.combos.iter_mut().find(|x| x.id == saved.id || x.name == saved.name) {
        *slot = saved.clone();
    } else {
        lib.combos.push(saved.clone());
    }
    let card = crate::combos::combo_card(&saved, &lib);
    s.save_library(&lib)?;
    Ok(Json(card))
}

#[derive(Deserialize)]
pub struct DelCombo {
    id: String,
}

/// Xoá một Combo do xưởng tự lưu.
pub async fn del_combo(State(app): S, Json(req): Json<DelCombo>) -> Res<Json<Value>> {
    let s = app.store();
    let mut lib = s.library()?;
    let before = lib.combos.len();
    lib.combos.retain(|c| c.id != req.id);
    if lib.combos.len() != before {
        s.save_library(&lib)?;
    }
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize, Default)]
pub struct DataQuery {
    #[serde(default)]
    slim: String,
}

/// Dữ liệu mở trang: bản vẽ, thư viện, màu sắc, vật tư chọn được.
/// Hỗ trợ `?slim=1` (opt-in) để bỏ qua `finishes` & `colorMeta` trùng lặp khi client đã tải `/api/colors`.
pub async fn data(State(app): S, Path(id): Path<i64>, Query(q): Query<DataQuery>) -> Res<Json<Value>> {
    let slim = matches!(q.slim.trim(), "1" | "true" | "yes");
    let s = app.store();
    let (d, rev) = load(&s, id)?;
    let (lib, set, library_rev) = (s.library()?, s.settings()?, s.library_rev()?);
    let stone_default = lib.book.bindings.stone_product.as_str();
    let products: Vec<Value> = lib.products.iter()
        .filter(|p| p.w > 0 && p.h > 0 && p.id != STONE && p.id != stone_default)
        .map(|p| card(p, &lib))
        .collect();
    let combos: Vec<Value> = crate::combos::builtin_combos(&lib)
        .into_iter()
        .chain(lib.combos.iter().cloned())
        .map(|c| crate::combos::combo_card(&c, &lib))
        .collect();
    let style_presets = crate::combos::style_presets(&lib.book);
    let decor: Vec<Value> = scene::DECOR.iter().map(|e| json!({ "item": e, "prims": scene::decor_prims(e.kind, (e.size[0], e.size[1], e.size[2])) })).collect();
    let named = |v: Vec<(&str, &str)>| -> Vec<Value> { v.into_iter().map(|(id, name)| json!([id, name])).collect() };
    let hw = |k: HwKind| named(lib.book.hardware.iter().filter(|h| h.kind == k).map(|h| (h.id.as_str(), h.name.as_str())).collect());
    let finishes: Vec<Value> = if slim {
        Vec::new()
    } else if lib.book.colors.is_empty() {
        scene::FINISHES
            .iter()
            .map(|f| json!([f.0, f.1, f.2, f.3, f.4, "", "", "", 0u8]))
            .collect()
    } else {
        lib.book
            .colors
            .iter()
            .map(|c| json!([c.id, c.short_label(), c.hex, c.pattern, c.group, c.surface, c.finish, c.tex, c.tex_aspect]))
            .collect()
    };
    let color_meta: serde_json::Map<String, Value> = if slim {
        serde_json::Map::new()
    } else {
        lib.book
            .colors
            .iter()
            .map(|c| {
                (
                    c.id.clone(),
                    json!({
                        "sku": c.sku, "brand": c.brand, "name": c.name, "display": c.display_name(),
                        "board": c.board, "edge": c.edge, "price": c.price, "edge_price": c.edge_price, "grain": c.grain,
                    }),
                )
            })
            .collect()
    };
    let board_meta: serde_json::Map<String, Value> = lib.book.boards.iter().map(|b| {
        (b.id.clone(), json!({
            "default_edge": b.default_edge, "surface": b.surface_kind().code(),
            "coated": b.coated_cannot_mill(), "gloss": b.is_gloss(), "glass": b.is_glass_like(),
            "grain": b.grain, "price": b.price, "thickness": b.thickness, "by_area": b.by_area,
        }))
    }).collect();
    let extras: Vec<Value> = lib.book.hardware.iter().map(|h| json!([h.id, h.name, h.unit, h.price, h.kind.code()])).collect();
    let stone_products: Vec<Value> = lib.products.iter()
        .filter(|p| p.id == stone_default || p.id == STONE || (p.cost_mode != CostMode::Spec && p.unit == Unit::Md && (p.name.to_lowercase().contains("đá") || p.group.to_lowercase().contains("đá"))))
        .map(|p| json!([p.id, p.name, p.price]))
        .collect();
    let b = &lib.book.bindings;
    let bound_finishes = [
        b.wood_floor_product.as_str(), b.tile_floor_product.as_str(), b.skirt_product.as_str(),
        b.ceiling_product.as_str(), b.tray_product.as_str(), b.led_ceil_product.as_str(), b.paint_product.as_str(),
    ];
    let finish_products: Vec<Value> = lib.products.iter()
        .filter(|p| p.group == "Hoàn thiện phòng" || bound_finishes.contains(&p.id.as_str()))
        .map(|p| json!([p.id, p.name, p.unit.code(), p.price]))
        .collect();
    let mut out = json!({
        "design": d, "rev": rev, "library_rev": library_rev, "info": full_info(&s, &d, &lib, &set)?,
        "products": products, "combos": combos, "stylePresets": style_presets, "decor": decor, "finishes": finishes, "colorMeta": color_meta, "floors": scene::FLOORS,
        "boards": named(lib.book.boards.iter().map(|b| (b.id.as_str(), b.name.as_str())).collect()),
        "boardMeta": board_meta,
        "grains": lib.book.boards.iter().filter(|b| b.grain).map(|b| b.id.as_str()).collect::<Vec<_>>(),
        "edges": named(lib.book.edges.iter().map(|b| (b.id.as_str(), b.name.as_str())).collect()),
        "edgeMeta": lib.book.edges.iter().map(|b| (b.id.clone(), json!({ "width": b.width, "wideId": b.wide_id, "price": b.price }))).collect::<serde_json::Map<_, _>>(),
        "endFinishes": crate::cabin::EndFinish::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>(),
        "hinges": hw(HwKind::Hinge), "slides": hw(HwKind::Slide), "handles": hw(HwKind::Handle),
        "legs": hw(HwKind::Leg), "sliders": hw(HwKind::Slider), "tracks": hw(HwKind::Track),
        "extras": extras, "bindings": lib.book.bindings,
        "stoneProducts": stone_products, "finishProducts": finish_products,
        "thick": lib.book.boards.iter().map(|b| (b.id.clone(), json!(b.thickness))).collect::<serde_json::Map<_, _>>(),
    });
    if let Some(m) = out.as_object_mut() {
        m.insert("styles".into(), json!(DoorStyle::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("pulls".into(), json!(Pull::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("pullPositions".into(), json!(crate::style::PullPos::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("wallStyles".into(), json!(WallStyle::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("altarStyles".into(), json!(AltarStyle::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("hoodStyles".into(), json!(crate::cabin::HoodStyle::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("dishRacks".into(), json!(crate::cabin::DishRack::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("racks".into(), json!(Rack::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("cuts".into(), json!(CutKind::ALL.iter().map(|v| (v.code(), v.label())).collect::<Vec<_>>()));
        m.insert("milled".into(), json!(DoorStyle::ALL.iter().filter(|v| v.milled()).map(|v| v.code()).collect::<Vec<_>>()));
        m.insert("cornerHinge".into(), json!(lib.book.bindings.corner_hinge));
        m.insert("diagHinge".into(), json!(lib.book.bindings.diag_hinge));
        m.insert("company".into(), json!(set.company.name));
        m.insert("ai".into(), ai_meta(&set));
        m.insert("colorAliases".into(), json!(crate::catalog::legacy_alias_map()));
        m.insert("defaultColor".into(), json!(crate::catalog::DEFAULT_WOOD_ID));
        m.insert("defaultWhite".into(), json!(crate::catalog::DEFAULT_WHITE_ID));
        m.insert("colorsUrl".into(), json!("/api/colors"));
    }
    Ok(Json(out))
}

fn ai_meta(set: &Settings) -> Value {
    let (key, src) = crate::ai_render::resolve_key(set);
    json!({
        "configured": !key.is_empty(),
        "source": src.code(),
        "model": crate::ai_render::DEFAULT_MODEL,
        "resolution": crate::ai_render::normalize_size(&set.ai33_resolution, crate::ai_render::DEFAULT_MODEL),
        "output_format": crate::ai_render::normalize_output_format(&set.ai33_output_format),
        "models": crate::ai_render::MODELS,
    })
}

/// Số liệu của thiết kế kèm tình trạng báo giá đi cùng.
fn full_info(s: &Store, d: &Design, lib: &Library, set: &Settings) -> Res<Value> {
    let mut v = info(d, lib, set);
    v["quote"] = match s.quote_of_design(d.id)? {
        None => Value::Null,
        Some(q) => {
            let mut next = q.clone();
            let stale = apply(d, lib, &mut next).map_or(true, |c| c.any());
            let price_stale = q.book.diff_against(&lib.book).any() || !crate::edit::changed_manual_items(&q, lib).is_empty();
            let qc = calc_quote(&q);
            json!({
                "id": q.id, "code": q.code(), "subtotal": fmt_money(qc.subtotal), "total": fmt_money(qc.total),
                "locked": q.status != Status::Draft, "status": q.status.label(), "stale": stale, "price_stale": price_stale,
            })
        }
    };
    Ok(v)
}

#[derive(Deserialize)]
pub struct Save {
    rev: i64,
    design: Design,
}

pub async fn save(State(app): S, Path(id): Path<i64>, Json(b): Json<Save>) -> Res {
    let s = app.store();
    let (old, rev) = load(&s, id)?;
    if rev != b.rev {
        return Ok((StatusCode::CONFLICT, "Thiết kế này vừa được sửa ở máy hoặc cửa sổ khác. Tải lại trang để xem bản mới nhất.").into_response());
    }
    let (lib, set) = (s.library()?, s.settings()?);
    let mut d = Design { id, ..b.design };
    crate::design::check_with_book(&mut d, &lib.book)?;
    let info = full_info(&s, &d, &lib, &set)?;
    let rev = if d == old { rev } else { s.put_design(&d)? };
    let library_rev = s.library_rev()?;
    Ok(Json(json!({ "rev": rev, "library_rev": library_rev, "info": info })).into_response())
}

/// Yêu cầu dựng hình một vật.
#[derive(Deserialize)]
pub struct Shape3 {
    key: String,
    kind: String,
    w: i64,
    d: i64,
    h: i64,
    #[serde(default)]
    stone: bool,
    #[serde(default)]
    by_spec: bool,
    #[serde(default)]
    spec: Option<Spec>,
}

pub async fn shapes(State(app): S, Json(list): Json<Vec<Shape3>>) -> Res<Json<Value>> {
    let lib = app.store().library()?;
    let out: serde_json::Map<String, Value> = list.iter().take(500).map(|r| {
        let (prims, panels) = geometry(&lib, r);
        (r.key.clone(), json!({ "prims": prims, "panels": panels, "lay": cabins(&lib, r) }))
    }).collect();
    Ok(Json(Value::Object(out)))
}

pub async fn close_survey(Json(steps): Json<Vec<Step>>) -> Res<Json<Closed>> {
    Ok(Json(close(&steps)?))
}

/// Xem trước các thay đổi sẽ áp vào báo giá khi đồng bộ từ bản vẽ 3D.
pub async fn sync_preview(State(app): S, Path(id): Path<i64>) -> Res<Json<Value>> {
    let s = app.store();
    let (d, _) = load(&s, id)?;
    let lib = s.library()?;
    let Some(q) = s.quote_of_design(id)? else {
        return Ok(Json(Value::Null));
    };
    let p = diff_apply(&d, &lib, &q)?;
    let delta = p.after_subtotal - p.before_subtotal;
    let delta_text = if delta > 0 {
        format!("+{}", fmt_money(delta))
    } else if delta < 0 {
        format!("−{}", fmt_money(-delta))
    } else {
        "0".into()
    };
    Ok(Json(json!({
        "quote_code": q.code(),
        "quote_status": q.status.label(),
        "locked": p.locked,
        "added": p.added,
        "updated": p.updated,
        "removed": p.removed,
        "before_subtotal": fmt_money(p.before_subtotal),
        "after_subtotal": fmt_money(p.after_subtotal),
        "delta": delta_text,
    })))
}

/// Tạo báo giá từ thiết kế, hoặc cập nhật báo giá đã có. Báo giá đã khoá thì mở bản điều chỉnh.
pub async fn to_quote(State(app): S, Path(id): Path<i64>) -> Res {
    let s = app.store();
    let (d, _) = load(&s, id)?;
    let lib = s.library()?;
    if items(&d, &lib).is_empty() {
        return Err(Err::User("Chưa có sản phẩm nào để báo giá. Hãy đặt tủ, kệ, giường… vào phòng trước.".into()));
    }
    let mut q = match s.quote_of_design(id)? {
        Some(q) if q.status == Status::Draft => q,
        Some(q) => {
            let new = s.revise(&q)?;
            s.load(new)?.ok_or(Err::NotFound)?
        }
        None => {
            let new = s.create()?;
            Quote { design: Some(id), ..s.load(new)?.ok_or(Err::NotFound)? }
        }
    };
    apply(&d, &lib, &mut q)?;
    s.save(&q)?;
    Ok(goto(format!("/bao-gia/{}", q.id)))
}

/// Dự trù vật tư và sơ đồ cắt ván tính thẳng từ bản vẽ, không cần tạo báo giá.
async fn design_plan(app: &App, id: i64) -> Res<(Quote, crate::production::Production)> {
    let (d, lib, set) = {
        let s = app.store();
        (load(&s, id)?.0, s.library()?, s.settings()?)
    };
    tokio::task::spawn_blocking(move || {
        let q = preview(&d, &lib, &set);
        let p = plan(&q, &calc_quote(&q));
        (q, p)
    })
    .await
    .map_err(|e| Err::Internal(e.into()))
}

pub async fn materials(State(app): S, Path(id): Path<i64>) -> Res<Html> {
    let (q, p) = design_plan(&app, id).await?;
    Ok(production::page_of(&q, &p))
}

pub async fn drawings_page(State(app): S, Path(id): Path<i64>, Query(only): Query<drawings::Only>) -> Res<Html> {
    let (q, p) = design_plan(&app, id).await?;
    Ok(drawings::page_of(&q, &p, &only))
}

pub async fn labels_page(State(app): S, Path(id): Path<i64>, Query(only): Query<drawings::Only>) -> Res<Html> {
    let (q, p) = design_plan(&app, id).await?;
    Ok(drawings::labels(&q, &p, &only))
}

pub async fn materials_xlsx(State(app): S, Path(id): Path<i64>) -> Res {
    let (q, p) = design_plan(&app, id).await?;
    Ok(download(&format!("Vat-tu-thiet-ke-{id}.xlsx"), XLSX, crate::xlsx::production(&q, &p)?))
}

// ------------------------------------------------------------- Render AI (OpenSpeaker / AI33 · Imagen v3)

fn render_item_json(design_id: i64, it: &crate::ai_render::RenderItem) -> Value {
    let mut v = serde_json::to_value(it).unwrap_or(Value::Null);
    if let Value::Object(m) = &mut v {
        m.insert("url".into(), json!(format!("/thiet-ke/{design_id}/render/{}", it.id)));
    }
    v
}

#[derive(Deserialize, Default)]
pub struct RenderListQuery {
    #[serde(default)]
    room: Option<u32>,
}

pub async fn render_list(State(app): S, Path(id): Path<i64>, Query(q): Query<RenderListQuery>) -> Res<Json<Value>> {
    let (d, lib, set) = {
        let s = app.store();
        (load(&s, id)?.0, s.library()?, s.settings()?)
    };
    let summary = crate::ai_render::scene_summary_for(&d, &lib, q.room);
    let items: Vec<Value> = crate::ai_render::list_renders(&app.dir, id)?
        .iter()
        .map(|it| render_item_json(id, it))
        .collect();
    let mut meta = ai_meta(&set);
    if let Value::Object(m) = &mut meta {
        m.insert("sceneSummary".into(), json!(summary));
        m.insert("items".into(), Value::Array(items));
    }
    Ok(Json(meta))
}

#[derive(Deserialize)]
pub struct RenderReq {
    #[serde(default)]
    image: String,
    #[serde(default)]
    source_render_id: String,
    #[serde(default)]
    room_id: Option<u32>,
    #[serde(default)]
    camera_note: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    size: String,
    #[serde(default)]
    aspect: String,
    #[serde(default)]
    count: u8,
    #[serde(default)]
    output_format: String,
    #[serde(default)]
    seed: Option<u32>,
    #[serde(default)]
    lighting: String,
    #[serde(default)]
    style: String,
    #[serde(default)]
    prompt: String,
}

struct CancelOnDrop(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

pub async fn render_run(State(app): S, Path(id): Path<i64>, Json(req): Json<RenderReq>) -> Res<Json<Value>> {
    let (d, lib, set) = {
        let s = app.store();
        (load(&s, id)?.0, s.library()?, s.settings()?)
    };
    let (api_key, _) = crate::ai_render::resolve_key(&set);
    if api_key.is_empty() {
        return Err(Err::User("Chưa cấu hình API Key OpenSpeaker / AI33. Hãy mở Cài đặt → Render AI để dán khóa trước.".into()));
    }

    let model = crate::ai_render::normalize_model(&req.model).to_string();
    let size = if req.size.trim().is_empty() {
        crate::ai_render::normalize_size(&set.ai33_resolution, &model).to_string()
    } else {
        crate::ai_render::normalize_size(&req.size, &model).to_string()
    };
    let aspect = crate::ai_render::normalize_aspect(&req.aspect).unwrap_or("auto").to_string();
    let count = crate::ai_render::normalize_count(if req.count == 0 { 1 } else { req.count });
    let output_format = if req.output_format.trim().is_empty() {
        crate::ai_render::normalize_output_format(&set.ai33_output_format).to_string()
    } else {
        crate::ai_render::normalize_output_format(&req.output_format).to_string()
    };
    let lighting = match req.lighting.trim() {
        "warm_evening" | "studio" | "golden_hour" => req.lighting.trim().to_string(),
        _ => "daylight".to_string(),
    };
    let style = match req.style.trim() {
        "strict" | "magazine" => req.style.trim().to_string(),
        _ => "photoreal".to_string(),
    };
    let user_prompt: String = req.prompt.trim().chars().take(1200).collect();

    let (image_mime, image_bytes, refined_from) = if !req.source_render_id.trim().is_empty() {
        let rid = req.source_render_id.trim().to_string();
        let Some((bytes, mime)) = crate::ai_render::load_render(&app.dir, id, &rid)? else {
            return Err(Err::User("Không tìm thấy ảnh render gốc để chỉnh sửa tiếp.".into()));
        };
        if bytes.len() > crate::ai_render::MAX_ASSET_BYTES {
            return Err(Err::User("Ảnh render gốc vượt quá giới hạn 5 MB của Imagen v3 nên không thể chỉnh tiếp. Hãy chọn định dạng WebP khi tạo ảnh 4K.".into()));
        }
        (mime, bytes, rid)
    } else {
        let (mime, bytes) = crate::ai_render::parse_data_image_bytes(&req.image)?;
        (mime, bytes, String::new())
    };

    let full_prompt = crate::ai_render::build_prompt_with_camera(
        &d,
        &lib,
        &lighting,
        &style,
        &user_prompt,
        &req.camera_note,
        req.room_id,
        !refined_from.is_empty(),
    );
    let gen_req = crate::ai_render::GenerateReq {
        model: model.clone(),
        prompt: full_prompt,
        image_mime,
        image_bytes,
        aspect_ratio: aspect.clone(),
        image_size: size.clone(),
        generations_count: count,
        output_format,
        seed: req.seed,
    };

    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let _guard = CancelOnDrop(cancel.clone());
    let cancel_bg = cancel.clone();
    let out = tokio::task::spawn_blocking(move || crate::ai_render::generate(&api_key, &gen_req, &cancel_bg))
        .await
        .map_err(|e| Err::Internal(e.into()))?
        .map_err(Err::User)?;

    let mut saved_items: Vec<Value> = Vec::with_capacity(out.images.len());
    let mut first_id = String::new();
    for (idx, img) in out.images.iter().enumerate() {
        let mut note_bits: Vec<String> = Vec::new();
        if let (Some(w), Some(h)) = (img.width, img.height) {
            note_bits.push(format!("{w}×{h}"));
        }
        if let Some(seed) = img.seed {
            note_bits.push(format!("seed {seed}"));
        }
        if out.images.len() > 1 {
            note_bits.push(format!("Phương án {}/{}", idx + 1, out.images.len()));
        }
        let item = crate::ai_render::save_render(
            &app.dir,
            id,
            &img.bytes,
            &img.mime,
            crate::ai_render::SaveMeta {
                model: model.clone(),
                size: size.clone(),
                aspect: aspect.clone(),
                lighting: lighting.clone(),
                style: style.clone(),
                prompt: user_prompt.clone(),
                note: note_bits.join(" · "),
                refined_from: refined_from.clone(),
            },
        )?;
        if first_id.is_empty() {
            first_id = item.id.clone();
        }
        saved_items.push(render_item_json(id, &item));
    }

    let first_item = saved_items.first().cloned().unwrap_or(Value::Null);
    let url = format!("/thiet-ke/{id}/render/{first_id}");
    Ok(Json(json!({
        "item": first_item,
        "items": saved_items,
        "imageUrl": url,
        "task_id": out.task_id,
        "credits_used": out.credits_used,
        "remain_credits": out.remain_credits,
    })))
}

pub async fn render_image(State(app): S, Path((id, rid)): Path<(i64, String)>) -> Res {
    let _ = load(&app.store(), id)?;
    let Some((bytes, mime)) = crate::ai_render::load_render(&app.dir, id, &rid)? else {
        return Err(Err::NotFound);
    };
    let mime_hdr = match mime.as_str() {
        "image/jpeg" => "image/jpeg",
        "image/webp" => "image/webp",
        _ => "image/png",
    };
    Ok(([(header::CONTENT_TYPE, mime_hdr)], bytes).into_response())
}

pub async fn render_delete(State(app): S, Path((id, rid)): Path<(i64, String)>) -> Res<Json<Value>> {
    let _ = load(&app.store(), id)?;
    crate::ai_render::delete_render(&app.dir, id, &rid)?;
    Ok(Json(json!({ "ok": true })))
}

//! Tier 5 adversarial regression suite covering backend gaps B-1..B-10:
//! - B-1: Sticky acr18/lam18/ven18 board & edge revert on non-featured Melamine SKUs
//! - B-2: Milled Paint (son18) door protection & cb-phong-tho Veneer combos
//! - B-3: 9mm mdf9 back panel merging across featured & non-featured Melamine carcass SKUs
//! - B-4: Security headers on all guard() early exits, strict local_host(), restore() session clear
//! - B-5: Nested color/ID/control-char bounds, Object.product.spec check_spec, combo bounds
//! - B-6: Direct non-JS HTTP add:color pinning & X-Sel on p=2 and filtered URLs
//! - B-7: Opt-in /thiet-ke/{id}/du-lieu?slim=1 while preserving default 3,243 finishes contract
//! - B-8: Object.product numeric bounds preventing Decimal overflow panic & negative prices
//! - B-9: Unbound Melamine SKUs cannot hijack Paint/Acrylic/Laminate/Veneer board/edge price or grain
//! - B-10: Per-bay (Zone), per-panel (PanelEdit), and ExtraPanel color overrides resolve boards/edges
//! - B-11..B-13 & I3-1..I3-5: Combo f64 overflow, parse_money tỷ/tỉ overflow, i64::MIN bounds,
//!   merge_spec pull_pos CNC bore sync, explode_colored sheet-fit grain, and d==0 keep() parity

use axum::{
    Router,
    body::Body,
    extract::connect_info::MockConnectInfo,
    http::{HeaderMap, Request, Response, StatusCode},
};
use baogia::{
    cabin::{Cabin, Zone, ZoneKind},
    calc, combos, design, edit,
    form::Cut,
    joinery,
    model::*,
    money::{MAX_MONEY, parse_money},
    production, seed,
    store::Store,
    style::{DoorStyle, Pull, PullPos},
    web,
};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use std::{net::SocketAddr, path::PathBuf};
use tower::ServiceExt;

struct Env {
    dir: PathBuf,
    local: Router,
    lan: Router,
}
impl Env {
    fn store(&self) -> Store {
        Store::open(&self.dir).unwrap()
    }
}
impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn env(name: &str) -> Env {
    let dir = std::env::temp_dir().join(format!("baogia-t5-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let app = web::router(web::App::new(Store::open(&dir).unwrap(), dir.clone(), vec![]));
    let local = app
        .clone()
        .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 51234))));
    let lan = app.layer(MockConnectInfo(SocketAddr::from(([192, 168, 1, 42], 51235))));
    Env { dir, local, lan }
}

async fn call_raw(
    r: &Router,
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: impl Into<Body>,
) -> (Response<()>, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(url);
    if !headers.iter().any(|h| h.0.eq_ignore_ascii_case("host")) {
        req = req.header("host", "localhost:8686");
    }
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let (parts, body) = r
        .clone()
        .oneshot(req.body(body.into()).unwrap())
        .await
        .unwrap()
        .into_parts();
    (
        Response::from_parts(parts, ()),
        body.collect().await.unwrap().to_bytes().to_vec(),
    )
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

async fn post_form(
    r: &Router,
    url: &str,
    fields: &[(&str, &str)],
    extra_headers: &[(&str, &str)],
) -> (Response<()>, Vec<u8>) {
    let body = fields
        .iter()
        .map(|(k, v)| format!("{}={}", enc(k), enc(v)))
        .collect::<Vec<_>>()
        .join("&");
    let mut hdrs = vec![("content-type", "application/x-www-form-urlencoded")];
    hdrs.extend_from_slice(extra_headers);
    call_raw(r, "POST", url, &hdrs, body).await
}

fn hdr<'a>(h: &'a HeaderMap, name: &str) -> &'a str {
    h.get(name).and_then(|v| v.to_str().ok()).unwrap_or("")
}

fn assert_security_headers(h: &HeaderMap, ctx: &str) {
    let csp = hdr(h, "content-security-policy");
    assert!(
        csp.contains("default-src 'self'") && csp.contains("frame-ancestors 'none'"),
        "{ctx}: missing/weak CSP: {csp:?}"
    );
    assert_eq!(
        hdr(h, "x-content-type-options"),
        "nosniff",
        "{ctx}: missing X-Content-Type-Options: nosniff"
    );
    assert_eq!(
        hdr(h, "referrer-policy"),
        "same-origin",
        "{ctx}: missing Referrer-Policy: same-origin"
    );
    assert_eq!(
        hdr(h, "cache-control"),
        "no-store",
        "{ctx}: missing Cache-Control: no-store"
    );
}

fn make_quote_with_product(lib: &Library, prod_id: &str) -> Quote {
    let p = lib
        .products
        .iter()
        .find(|p| p.id == prod_id)
        .unwrap_or_else(|| panic!("missing product {prod_id}"));
    let mut item = edit::item_from(p, 1);
    item.price_mode = PriceMode::Cost;
    Quote {
        id: 1,
        number: "BG-2026-T5".into(),
        revision: 1,
        status: Status::Draft,
        date: baogia::store::today(),
        valid_days: 15,
        customer: Customer::default(),
        project: String::new(),
        sales: String::new(),
        sections: vec![Section {
            id: 1,
            name: "Phòng".into(),
            items: vec![item],
            room: None,
        }],
        discount: Discount::Percent(Default::default()),
        vat: None,
        payments: vec![],
        terms: String::new(),
        book: lib.book.clone(),
        next_id: 2,
        design: None,
    }
}

#[test]
fn sticky_board_reverts_on_non_featured_melamine_and_preserves_same_surface_and_paint() {
    let e = env("b1-sticky");
    let lib = e.store().library().unwrap();

    // Baseline clean Melamine wood wardrobe (tu-ao-kt, 2000x600x2700, PriceMode::Cost)
    let mut q = make_quote_with_product(&lib, "tu-ao-kt");
    edit::set_quote(&mut q, "item.1.color0", "ac-mel-ms-324-t").unwrap();
    let baseline = calc::calc_item(&q.sections[0].items[0], &q.book).amount;
    assert_eq!(q.sections[0].items[0].spec.front, "mdf17v");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "pvc1");

    // 1. Acrylic -> non-featured Melamine wood (board == "")
    edit::set_quote(&mut q, "item.1.color0", "ac-parc01").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "acr18");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "acr");
    let acr_amt = calc::calc_item(&q.sections[0].items[0], &q.book).amount;
    assert!(acr_amt > baseline + 1_000_000, "Acrylic must raise cost");

    edit::set_quote(&mut q, "item.1.color0", "ac-mel-ms-324-t").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "mdf17v");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "pvc1");
    let after_revert = calc::calc_item(&q.sections[0].items[0], &q.book).amount;
    assert_eq!(
        after_revert, baseline,
        "Switching Acrylic -> non-featured Melamine wood must revert price exactly"
    );

    // 2. Laminate -> non-featured Melamine solid (board == "")
    edit::set_quote(&mut q, "item.1.color0", "ac-lk4451").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "lam18");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "lam");
    edit::set_quote(&mut q, "item.1.color0", "ac-mel-ms-021-t").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "mdf17t");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "pvc1");

    // 3. Veneer -> non-featured Melamine wood
    edit::set_quote(&mut q, "item.1.color0", "ac-ven-m03-vnt82").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "ven18");
    edit::set_quote(&mut q, "item.1.color0", "ac-mel-ms-324-t").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "mdf17v");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "pvc1");

    // 4. Carcass (color1): Acrylic -> non-featured Melamine solid
    edit::set_quote(&mut q, "item.1.color1", "ac-parc01").unwrap();
    assert_eq!(q.sections[0].items[0].spec.carcass, "acr18");
    assert_eq!(q.sections[0].items[0].spec.edge, "acr");
    edit::set_quote(&mut q, "item.1.color1", "ac-mel-ms-021-t").unwrap();
    assert_eq!(q.sections[0].items[0].spec.carcass, "mdf17t");
    assert_eq!(q.sections[0].items[0].spec.edge, "pvc1");

    // 5. Same-surface boards (mfc18, ply17, custom mdf15) are preserved on non-featured Melamine
    q.book.boards.push(Board {
        id: "mdf15".into(),
        name: "MDF 15mm Melamine xưởng".into(),
        thickness: 15,
        sheet_l: 2440,
        sheet_w: 1220,
        price: 550_000,
        grain: true,
        by_area: false,
        default_edge: "pvc1".into(),
        surface: Some(BoardSurface::Melamine),
    });
    for same_board in ["mfc18", "ply17", "mdf15"] {
        q.sections[0].items[0].spec.front = same_board.into();
        edit::set_quote(&mut q, "item.1.color0", "ac-mel-ms-324-t").unwrap();
        assert_eq!(
            q.sections[0].items[0].spec.front, same_board,
            "same-surface Melamine board {same_board} must be preserved"
        );
    }

    // 6. Milled Paint door (tu-ao-khung / son18 Shaker) is protected against coated boards
    let mut q_paint = make_quote_with_product(&lib, "tu-ao-khung");
    assert_eq!(q_paint.sections[0].items[0].spec.front, "son18");
    assert!(q_paint.sections[0].items[0].spec.style.milled());
    for cid in ["ac-mel-ms-021-t", "ac-440rl", "ac-parc01"] {
        edit::set_quote(&mut q_paint, "item.1.color0", cid).unwrap();
        assert_eq!(
            q_paint.sections[0].items[0].spec.front, "son18",
            "milled son18 front must not be overwritten by coated SKU {cid}"
        );
    }

    // 7. Glass (by_area) front is protected & clearing color0 keeps current board
    let mut q_glass = make_quote_with_product(&lib, "tu-kinh");
    let glass_front = q_glass.sections[0].items[0].spec.front.clone();
    edit::set_quote(&mut q_glass, "item.1.color0", "ac-parc01").unwrap();
    assert_eq!(q_glass.sections[0].items[0].spec.front, glass_front);

    edit::set_quote(&mut q, "item.1.color0", "ac-parc01").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "acr18");
    edit::set_quote(&mut q, "item.1.color0", "").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "acr18");

    // 8. 3D -> Quote design::item_of() reverts tu-ao-acr (default acr18) when color is non-featured Melamine
    let tu_acr = lib.products.iter().find(|p| p.id == "tu-ao-acr").unwrap().clone();
    let obj_solid = design::Object {
        id: 10,
        kind: design::PRODUCT.into(),
        w: tu_acr.w,
        d: tu_acr.d,
        h: tu_acr.h,
        color: "ac-mel-ms-021-t".into(),
        color2: "ac-101sh".into(),
        product: Some(Box::new(tu_acr.clone())),
        spec: None,
        ..Default::default()
    };
    let item_solid = design::item_of(&obj_solid, &lib).unwrap();
    assert_eq!(item_solid.spec.front, "mdf17t");
    assert_eq!(item_solid.spec.front_edge, "pvc1");

    let obj_wood = design::Object {
        color: "ac-mel-ms-324-t".into(),
        ..obj_solid
    };
    let item_wood = design::item_of(&obj_wood, &lib).unwrap();
    assert_eq!(item_wood.spec.front, "mdf17v");
    assert_eq!(item_wood.spec.front_edge, "pvc1");
}

#[test]
fn builtin_combos_preserve_milled_paint_and_veneer_surfaces() {
    let e = env("b2-combos");
    let store = e.store();
    let lib = store.library().unwrap();
    let set = store.settings().unwrap();
    let all = combos::builtin_combos(&lib);
    assert_eq!(all.len(), 20);

    let mut checked_milled = 0usize;
    let mut checked_veneer = 0usize;
    let mut d = design::Design {
        name: "B-2 Combo Audit".into(),
        rooms: vec![design::Room {
            id: 1,
            name: "Phòng".into(),
            pts: vec![[0, 0], [10000, 0], [10000, 8000], [0, 8000]],
            h: 2700,
            thick: 100,
            floor: "go-soi".into(),
            wall: "#f2efe9".into(),
            ..Default::default()
        }],
        next_id: 100,
        ..Default::default()
    };
    let mut oid = 10u32;

    for cb in &all {
        for pc in &cb.pieces {
            if pc.kind != design::PRODUCT {
                continue;
            }
            let Some(p) = lib.products.iter().find(|x| x.id == pc.product) else {
                panic!("combo {} references missing product {}", cb.id, pc.product);
            };
            oid += 1;
            let obj = design::Object {
                id: oid,
                kind: design::PRODUCT.into(),
                name: pc.name.clone(),
                x: 2000.0 + pc.dx,
                y: 2000.0 + pc.dy,
                z: pc.z,
                rot: pc.rot,
                w: pc.w,
                d: pc.d,
                h: pc.h,
                color: pc.color.clone(),
                color2: pc.color2.clone(),
                product: Some(Box::new(p.clone())),
                spec: pc.spec.clone(),
                stone: pc.stone,
                ..Default::default()
            };
            let item = design::item_of(&obj, &lib).expect("item_of must succeed");
            let calc_res = calc::calc_item(&item, &lib.book);
            assert!(calc_res.amount > 0, "combo {} piece {} had 0 amount", cb.id, pc.product);

            if matches!(
                pc.product.as_str(),
                "ke-tv-lam" | "vach-lam" | "dao-bep-lam" | "tu-lavabo-lam"
            ) {
                checked_milled += 1;
                assert_eq!(
                    item.spec.front, "son18",
                    "combo {} piece {} must preserve milled son18 front",
                    cb.id, pc.product
                );
            }
            if cb.id == "cb-phong-tho" && matches!(pc.product.as_str(), "vach-tho" | "ban-tho-dung")
            {
                checked_veneer += 1;
                assert_eq!(
                    pc.color, "ac-ven-m03-vnt82",
                    "cb-phong-tho {} must use Veneer SKU ac-ven-m03-vnt82",
                    pc.product
                );
                assert_eq!(
                    item.spec.front, "ven18",
                    "cb-phong-tho {} must preserve ven18 Veneer board",
                    pc.product
                );
            }
            d.objects.push(obj);
        }
    }

    assert!(checked_milled >= 5, "expected >= 5 milled son18 combo pieces, got {checked_milled}");
    assert_eq!(checked_veneer, 2, "expected 2 Veneer altar pieces in cb-phong-tho");

    let info = design::info(&d, &lib, &set);
    let warnings = info["warnings"].as_array().unwrap();
    for w in warnings {
        let txt = w["text"].as_str().unwrap_or("");
        assert!(
            !txt.contains("phay vào mặt ván phủ sẵn"),
            "builtin combo emitted coated_cannot_mill warning: {txt}"
        );
    }
}

#[tokio::test]
async fn mdf9_back_panels_merge_across_featured_and_non_featured_melamine_carcass_colors() {
    let e = env("b3-mdf9");
    let store = e.store();
    let lib = store.library().unwrap();

    let mut q = make_quote_with_product(&lib, "tu-ao");
    let p = lib.products.iter().find(|p| p.id == "tu-ao").unwrap();
    let mut item2 = edit::item_from(p, 2);
    item2.price_mode = PriceMode::Cost;
    q.sections[0].items.push(item2);
    q.next_id = 3;

    edit::set_quote(&mut q, "item.1.color0", "ac-388ev").unwrap();
    edit::set_quote(&mut q, "item.1.color1", "ac-101sh").unwrap();
    edit::set_quote(&mut q, "item.2.color0", "ac-388ev").unwrap();
    edit::set_quote(&mut q, "item.2.color1", "ac-mel-ms-324-t").unwrap();

    let qc = calc::calc_quote(&q);
    let prod = production::plan(&q, &qc);
    let mdf9_plans: Vec<_> = prod.boards.iter().filter(|b| b.board.id == "mdf9").collect();
    assert_eq!(
        mdf9_plans.len(),
        1,
        "9mm mdf9 back panels must merge into a single sheet group across featured & non-featured Melamine carcass SKUs"
    );
    assert_eq!(mdf9_plans[0].color_id, "");
    assert!(mdf9_plans[0].color.is_none());

    // Live /san-xuat and /ban-ve?all=1 verification
    let qid = store.create().unwrap();
    q.id = qid;
    store.save(&q).unwrap();
    let (r_sx, b_sx) = call_raw(&e.local, "GET", &format!("/bao-gia/{qid}/san-xuat"), &[], "").await;
    assert_eq!(r_sx.status(), StatusCode::OK);
    let html_sx = String::from_utf8(b_sx).unwrap();
    assert!(
        !html_sx.contains("9mm phủ Melamine (hậu, đáy ngăn kéo) – An Cường MS 324 T"),
        "/san-xuat must not attach non-featured carcass color to 9mm mdf9"
    );

    let (r_bv, b_bv) = call_raw(&e.local, "GET", &format!("/bao-gia/{qid}/ban-ve?all=1"), &[], "").await;
    assert_eq!(r_bv.status(), StatusCode::OK);
    let html_bv = String::from_utf8(b_bv).unwrap();
    assert!(
        !html_bv.contains("9mm phủ Melamine (hậu, đáy ngăn kéo) – An Cường MS 324 T"),
        "/ban-ve must not mislabel 9mm back panel with MS 324 T"
    );

    // Explicit mdf9-bound custom color DOES attach to mdf9
    let mut book = lib.book.clone();
    book.colors.push(BoardColor {
        id: "custom-mdf9-color".into(),
        sku: "H9-01".into(),
        name: "Hậu 9mm riêng".into(),
        brand: "Xưởng".into(),
        surface: "melamine".into(),
        board: "mdf9".into(),
        ..Default::default()
    });
    let mdf9 = book.board("mdf9").unwrap();
    let mdf17v = book.board("mdf17v").unwrap();
    assert!(book.board_uses_color(mdf9, "custom-mdf9-color"));
    assert!(!book.board_uses_color(mdf9, "ac-mel-ms-324-t"));
    assert!(book.board_uses_color(mdf17v, "ac-mel-ms-324-t"));

    // Deleted-target legacy color still attaches to >= 15mm boards, not 9mm
    let mut del_book = lib.book.clone();
    del_book.colors.retain(|c| c.id != "ac-388ev");
    let del_mdf9 = del_book.board("mdf9").unwrap();
    let del_mdf17v = del_book.board("mdf17v").unwrap();
    assert!(del_book.board_uses_color(del_mdf17v, "soi"));
    assert!(!del_book.board_uses_color(del_mdf9, "soi"));
}

#[tokio::test]
async fn guard_security_headers_on_all_early_exits_strict_host_and_restore_session_clear() {
    let e = env("b4-sec");

    // 1. Early 403 exits MUST include all 4 security headers
    let (r_host, _) = call_raw(&e.local, "GET", "/phien-ban", &[("host", "evil.example")], "").await;
    assert_eq!(r_host.status(), StatusCode::FORBIDDEN);
    assert_security_headers(r_host.headers(), "bad Host 403");

    let (r_orig, _) = post_form(
        &e.local,
        "/bang-gia",
        &[("op", "act"), ("k", "add:color"), ("v", "")],
        &[("origin", "http://evil.example")],
    )
    .await;
    assert_eq!(r_orig.status(), StatusCode::FORBIDDEN);
    assert_security_headers(r_orig.headers(), "bad Origin 403");

    let (r_sfs, _) = post_form(
        &e.local,
        "/bang-gia",
        &[("op", "act"), ("k", "add:color"), ("v", "")],
        &[("sec-fetch-site", "cross-site")],
    )
    .await;
    assert_eq!(r_sfs.status(), StatusCode::FORBIDDEN);
    assert_security_headers(r_sfs.headers(), "bad Sec-Fetch-Site 403");

    // 2. Unauthenticated LAN GET (303) & POST (401) MUST include all 4 security headers
    let (r_lan_get, _) = call_raw(&e.lan, "GET", "/", &[("host", "192.168.1.10:8686")], "").await;
    assert_eq!(r_lan_get.status(), StatusCode::SEE_OTHER);
    assert_security_headers(r_lan_get.headers(), "LAN unauth GET 303");

    let (r_lan_post, _) = post_form(
        &e.lan,
        "/bang-gia",
        &[("op", "act"), ("k", "add:color"), ("v", "")],
        &[("host", "192.168.1.10:8686")],
    )
    .await;
    assert_eq!(r_lan_post.status(), StatusCode::UNAUTHORIZED);
    assert_security_headers(r_lan_post.headers(), "LAN unauth POST 401");

    // 3. Strict local_host() validation
    for bad_host in [
        "[::1]evil.example",
        "127.0.0.1:abc",
        "localhost:99999",
        "localhost:0",
        "localhost@evil.com",
        "[::1",
        ".local",
        "evil.example",
    ] {
        let (r, _) = call_raw(&e.local, "GET", "/phien-ban", &[("host", bad_host)], "").await;
        assert_eq!(
            r.status(),
            StatusCode::FORBIDDEN,
            "malformed Host {bad_host:?} must return 403"
        );
        assert_security_headers(r.headers(), bad_host);
    }
    for ok_host in [
        "localhost",
        "localhost:8686",
        "127.0.0.1:8686",
        "[::1]:8686",
        "may-xuong.local:8686",
    ] {
        let (r, _) = call_raw(&e.local, "GET", "/phien-ban", &[("host", ok_host)], "").await;
        assert_eq!(
            r.status(),
            StatusCode::OK,
            "valid local Host {ok_host:?} must return 200"
        );
    }

    // 4. restore() clears active LAN sessions
    let (r_lan_en, _) = post_form(
        &e.local,
        "/cai-dat/mang",
        &[("lan", "1"), ("password", "matkhau12345")],
        &[],
    )
    .await;
    assert_eq!(r_lan_en.status(), StatusCode::OK);

    let (r_login, _) = post_form(
        &e.lan,
        "/dang-nhap",
        &[("password", "matkhau12345")],
        &[("host", "192.168.1.10:8686")],
    )
    .await;
    assert_eq!(r_login.status(), StatusCode::SEE_OTHER);
    let cookie = hdr(r_login.headers(), "set-cookie")
        .split(';')
        .next()
        .unwrap_or("")
        .to_string();
    assert!(cookie.starts_with("phien="), "expected session cookie, got {cookie:?}");

    let (r_authed, _) = call_raw(
        &e.lan,
        "GET",
        "/",
        &[("host", "192.168.1.10:8686"), ("cookie", &cookie)],
        "",
    )
    .await;
    assert_eq!(r_authed.status(), StatusCode::OK);

    let (r_bak, bak_bytes) = call_raw(&e.local, "GET", "/sao-luu", &[], "").await;
    assert_eq!(r_bak.status(), StatusCode::OK);
    assert!(bak_bytes.starts_with(b"SQLite format 3\0"));

    let (r_rst, _) = call_raw(
        &e.local,
        "POST",
        "/phuc-hoi",
        &[("content-type", "application/octet-stream")],
        bak_bytes,
    )
    .await;
    assert_eq!(r_rst.status(), StatusCode::OK);

    // Previously active LAN session must now be invalidated!
    let (r_after, _) = call_raw(
        &e.lan,
        "GET",
        "/",
        &[("host", "192.168.1.10:8686"), ("cookie", &cookie)],
        "",
    )
    .await;
    assert_eq!(
        r_after.status(),
        StatusCode::SEE_OTHER,
        "LAN session token must be invalidated after /phuc-hoi"
    );
}

#[tokio::test]
async fn nested_color_bounds_product_snapshot_check_spec_and_combo_bounds() {
    let e = env("b5-bounds");
    let (r_sample, _) = post_form(&e.local, "/thiet-ke", &[("op", "act"), ("k", "sample"), ("v", "")], &[]).await;
    assert_eq!(r_sample.status(), StatusCode::OK);
    assert_eq!(hdr(r_sample.headers(), "x-goto"), "/thiet-ke/1");

    let (r_data, b_data) = call_raw(&e.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await;
    assert_eq!(r_data.status(), StatusCode::OK);
    let data: Value = serde_json::from_slice(&b_data).unwrap();
    let rev = data["rev"].as_i64().unwrap();
    let base_design: design::Design = serde_json::from_value(data["design"].clone()).unwrap();

    let put_design = |d: &design::Design, r: i64| {
        let payload = serde_json::to_vec(&json!({ "rev": r, "design": d })).unwrap();
        let router = e.local.clone();
        async move {
            call_raw(
                &router,
                "PUT",
                "/thiet-ke/1",
                &[("content-type", "application/json")],
                payload,
            )
            .await
        }
    };

    let long_id = "x".repeat(81);
    let ctrl_id = "ac-388ev\x07";
    let prod_idx = base_design
        .objects
        .iter()
        .position(|o| o.kind == design::PRODUCT)
        .unwrap();

    // 1. Oversized Zone.front_color -> 422
    {
        let mut d = base_design.clone();
        let mut spec = d.objects[prod_idx].product.as_ref().unwrap().spec.clone();
        spec.cabins = vec![Cabin {
            zones: vec![Zone { front_color: long_id.clone(), ..Default::default() }],
            ..Default::default()
        }];
        d.objects[prod_idx].spec = Some(spec);
        let (r, _) = put_design(&d, rev).await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "oversized Zone.front_color must 422");
    }

    // 2. Control char in Zone.box_color -> 422
    {
        let mut d = base_design.clone();
        let mut spec = d.objects[prod_idx].product.as_ref().unwrap().spec.clone();
        spec.cabins = vec![Cabin {
            zones: vec![Zone { box_color: ctrl_id.into(), ..Default::default() }],
            ..Default::default()
        }];
        d.objects[prod_idx].spec = Some(spec);
        let (r, _) = put_design(&d, rev).await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "control-char Zone.box_color must 422");
    }

    // 3. Oversized PanelEdit.color & control char in Cut.on -> 422
    {
        let mut d = base_design.clone();
        let mut spec = d.objects[prod_idx].product.as_ref().unwrap().spec.clone();
        spec.panel_edits.insert("s/Cánh#0".into(), PanelEdit { color: long_id.clone(), ..Default::default() });
        d.objects[prod_idx].spec = Some(spec);
        let (r, _) = put_design(&d, rev).await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "oversized PanelEdit.color must 422");
    }
    {
        let mut d = base_design.clone();
        let mut spec = d.objects[prod_idx].product.as_ref().unwrap().spec.clone();
        spec.extra_panels.push(ExtraPanel {
            name: "Tấm thêm".into(),
            board: "mdf17v".into(),
            color: ctrl_id.into(),
            size: [500, 300],
            ..Default::default()
        });
        d.objects[prod_idx].spec = Some(spec);
        let (r, _) = put_design(&d, rev).await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "control-char ExtraPanel.color must 422");
    }
    {
        let mut d = base_design.clone();
        let mut spec = d.objects[prod_idx].product.as_ref().unwrap().spec.clone();
        spec.cuts.push(Cut { on: "c0\x1b/Hồi".into(), ..Default::default() });
        d.objects[prod_idx].spec = Some(spec);
        let (r, _) = put_design(&d, rev).await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "control-char Cut.on must 422");
    }

    // 4. Forged Object.product.spec with 80 cabins (o.spec == None) -> 422 on PUT /thiet-ke/1 and POST /thiet-ke/mau
    {
        let mut d = base_design.clone();
        d.objects[prod_idx].spec = None;
        let mut forged = (*d.objects[prod_idx].product.as_ref().unwrap().clone()).clone();
        forged.id = "forged-deleted-prod".into();
        forged.spec.cabins = vec![Cabin::default(); 80];
        d.objects[prod_idx].product = Some(Box::new(forged));
        let (r, _) = put_design(&d, rev).await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "forged 80-cabin Object.product.spec must 422");

        let keep_body = serde_json::to_vec(&d.objects[prod_idx]).unwrap();
        let (r_keep, _) = call_raw(
            &e.local,
            "POST",
            "/thiet-ke/mau",
            &[("content-type", "application/json")],
            keep_body,
        )
        .await;
        assert_eq!(r_keep.status(), StatusCode::UNPROCESSABLE_ENTITY, "POST /thiet-ke/mau with forged 80-cabin product.spec must 422");
    }

    // 5. Valid 23-char builtin SKU + legacy alias + oversized decor/floor/group sanitization -> 200 OK
    {
        let mut d = base_design.clone();
        d.rooms[0].floor = format!("go-soi\x07{}", "f".repeat(120));
        d.objects[prod_idx].group = format!("grp\x07{}", "g".repeat(120));
        let mut spec = d.objects[prod_idx].product.as_ref().unwrap().spec.clone();
        spec.cabins = vec![Cabin {
            zones: vec![Zone {
                front_color: "mp-mel-h1288-stp2-egger".into(),
                box_color: "soi".into(),
                ..Default::default()
            }],
            ..Default::default()
        }];
        d.objects[prod_idx].spec = Some(spec);
        if let Some(dec) = d.objects.iter_mut().find(|o| o.kind != design::PRODUCT) {
            dec.color = format!("c\x00{}", "a".repeat(200));
            dec.color2 = format!("d\x1b{}", "b".repeat(200));
        }
        let (r, _) = put_design(&d, rev).await;
        assert_eq!(r.status(), StatusCode::OK, "valid 23-char SKU + legacy alias must pass check_spec");

        let (saved_d, _) = e.store().design(1).unwrap().unwrap();
        assert!(saved_d.rooms[0].floor.len() <= 60 && !saved_d.rooms[0].floor.chars().any(char::is_control));
        assert!(saved_d.objects[prod_idx].group.len() <= 80 && !saved_d.objects[prod_idx].group.chars().any(char::is_control));
        if let Some(dec) = saved_d.objects.iter().find(|o| o.kind != design::PRODUCT) {
            assert!(dec.color.len() <= 80 && !dec.color.chars().any(char::is_control));
            assert!(dec.color2.len() <= 80 && !dec.color2.chars().any(char::is_control));
        }
    }

    // 6. Custom combo bounds on POST /thiet-ke/combo
    let bad_combo = json!({
        "id": format!("cbx-{}", "Z".repeat(5000)),
        "name": "Combo T5\x07Test",
        "desc": "D".repeat(5000),
        "style": "s".repeat(200),
        "pieces": [{
            "kind": "sp",
            "product": "tu-ao",
            "name": "N".repeat(500),
            "dx": 0.0, "dy": 0.0, "z": 0, "rot": 0.0,
            "w": 1600, "d": 600, "h": 2400,
            "color": format!("C\x07{}", "c".repeat(500)),
            "color2": format!("K\x1b{}", "k".repeat(500)),
            "stone": false
        }]
    });
    let (r_cb, b_cb) = call_raw(
        &e.local,
        "POST",
        "/thiet-ke/combo",
        &[("content-type", "application/json")],
        serde_json::to_vec(&bad_combo).unwrap(),
    )
    .await;
    assert_eq!(r_cb.status(), StatusCode::OK);
    let cb_val: Value = serde_json::from_slice(&b_cb).unwrap();
    let saved_cb = &cb_val["combo"];
    let cid = saved_cb["id"].as_str().unwrap();
    assert!(
        cid.starts_with("cbx-") && cid.len() <= 80 && cid.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "combo id not bounded/sanitized: {cid:?}"
    );
    assert!(saved_cb["desc"].as_str().unwrap().len() <= 500);
    assert!(saved_cb["style"].as_str().unwrap().len() <= 40);
    let pc0 = &saved_cb["pieces"][0];
    assert!(pc0["color"].as_str().unwrap().len() <= 80 && !pc0["color"].as_str().unwrap().chars().any(char::is_control));
    assert!(pc0["color2"].as_str().unwrap().len() <= 80 && !pc0["color2"].as_str().unwrap().chars().any(char::is_control));
}

#[tokio::test]
async fn direct_http_add_color_pins_new_row_and_emits_x_sel_on_page2_and_filters() {
    let e = env("b6-add-color");

    for url in [
        "/bang-gia?nhom=mau-van&p=2",
        "/bang-gia?nhom=mau-van&hang=Minh%20Long&bm=acrylic",
        "/bang-gia?nhom=mau-van&q=khongcokhop999",
    ] {
        let (r, body) = post_form(
            &e.local,
            url,
            &[("op", "act"), ("k", "add:color"), ("v", "")],
            &[],
        )
        .await;
        assert_eq!(r.status(), StatusCode::OK, "POST {url} failed");
        let x_sel = hdr(r.headers(), "x-sel");
        assert!(
            x_sel.starts_with("mau") && x_sel.len() > 3,
            "POST {url} missing X-Sel header: {x_sel:?}"
        );
        let html = String::from_utf8(body).unwrap();
        assert!(
            html.contains(&format!("id=\"i{x_sel}\"")),
            "POST {url} did not pin new row id=i{x_sel}"
        );
        assert!(html.contains("MS mới"), "POST {url} missing MS mới row");
        let row_cnt = html.matches("<tr class=\"xl-row").count();
        assert!(
            (1..=50).contains(&row_cnt),
            "POST {url} unexpected row count {row_cnt} (expected 1..=50)"
        );
    }
}

#[tokio::test]
async fn design_data_default_preserves_finishes_and_slim_cuts_payload() {
    let e = env("b7-slim");
    let (r_sample, _) = post_form(&e.local, "/thiet-ke", &[("op", "act"), ("k", "sample"), ("v", "")], &[]).await;
    assert_eq!(r_sample.status(), StatusCode::OK);

    let (r_full, b_full) = call_raw(&e.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await;
    assert_eq!(r_full.status(), StatusCode::OK);
    let v_full: Value = serde_json::from_slice(&b_full).unwrap();
    assert_eq!(v_full["finishes"].as_array().unwrap().len(), 3_243);
    assert_eq!(v_full["colorMeta"].as_object().unwrap().len(), 3_243);

    let (r_slim, b_slim) = call_raw(&e.local, "GET", "/thiet-ke/1/du-lieu?slim=1", &[], "").await;
    assert_eq!(r_slim.status(), StatusCode::OK);
    let v_slim: Value = serde_json::from_slice(&b_slim).unwrap();
    assert!(v_slim["finishes"].as_array().unwrap().is_empty());
    assert!(v_slim["colorMeta"].as_object().unwrap().is_empty());
    assert_eq!(v_slim["colorAliases"].as_object().unwrap().len(), 47);
    assert_eq!(v_slim["defaultColor"], "ac-388ev");
    assert_eq!(v_slim["defaultWhite"], "ac-101sh");
    assert_eq!(v_slim["colorsUrl"], "/api/colors");
    assert_eq!(v_slim["library_rev"], v_full["library_rev"]);
    assert_eq!(
        v_slim["products"].as_array().unwrap().len(),
        v_full["products"].as_array().unwrap().len()
    );
    assert_eq!(
        v_slim["combos"].as_array().unwrap().len(),
        v_full["combos"].as_array().unwrap().len()
    );
    assert!(!v_slim["boardMeta"].as_object().unwrap().is_empty());
    assert!(
        b_slim.len() * 100 < b_full.len() * 60,
        "expected ?slim=1 payload ({}) < 60% of full ({})",
        b_slim.len(),
        b_full.len()
    );
}

#[tokio::test]
async fn product_snapshot_numeric_bounds_prevent_overflow_panic_and_negative_prices() {
    // 0. Every builtin seeded product must pass check_product_snapshot (including Wall headboard/wainscot plinth > 500mm)
    let seeded = seed::library();
    for p in &seeded.products {
        let mut snap = p.clone();
        edit::check_product_snapshot(&mut snap)
            .unwrap_or_else(|err| panic!("builtin product {} failed check_product_snapshot: {err}", p.id));
    }

    let e = env("b8-bounds");

    // Verify signed port like localhost:+8686 is rejected cleanly by local_host()
    let (r_plus, _) = call_raw(&e.local, "GET", "/phien-ban", &[("host", "localhost:+8686")], "").await;
    assert_eq!(r_plus.status(), StatusCode::FORBIDDEN);
    assert_security_headers(r_plus.headers(), "Host=localhost:+8686");

    let (r_sample, _) = post_form(&e.local, "/thiet-ke", &[("op", "act"), ("k", "sample"), ("v", "")], &[]).await;
    assert_eq!(r_sample.status(), StatusCode::OK);
    let (r_data, b_data) = call_raw(&e.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await;
    assert_eq!(r_data.status(), StatusCode::OK);
    let data: Value = serde_json::from_slice(&b_data).unwrap();
    let rev = data["rev"].as_i64().unwrap();
    let base_design: design::Design = serde_json::from_value(data["design"].clone()).unwrap();
    let prod_idx = base_design
        .objects
        .iter()
        .position(|o| o.kind == design::PRODUCT)
        .unwrap();

    let mut base_obj = base_design.objects[prod_idx].clone();
    base_obj.name = "Mẫu kiểm tra B8".into();
    base_obj.spec = None;
    let base_prod = (*base_obj.product.as_ref().unwrap().clone()).clone();

    let bad_cases: Vec<(&str, Box<dyn Fn(&mut Product)>)> = vec![
        ("min_qty=Decimal::MAX", Box::new(|p| {
            p.id = "forged-b8-minqty-max".into();
            p.cost_mode = CostMode::Spec;
            p.price_mode = PriceMode::Cost;
            p.unit = Unit::Md;
            p.min_qty = Decimal::MAX;
        })),
        ("min_qty_scale_5", Box::new(|p| {
            p.id = "forged-b8-minqty-scale".into();
            p.min_qty = dec!(0.00001);
        })),
        ("profit_pct=Decimal::MAX", Box::new(|p| {
            p.id = "forged-b8-profit-max".into();
            p.profit_pct = Some(Decimal::MAX);
        })),
        ("profit_pct=-50", Box::new(|p| {
            p.id = "forged-b8-profit-neg".into();
            p.profit_pct = Some(dec!(-50));
        })),
        ("price=-1", Box::new(|p| {
            p.id = "forged-b8-price-neg".into();
            p.price_mode = PriceMode::List;
            p.price = -1;
        })),
        ("price=MAX_MONEY+1", Box::new(|p| {
            p.id = "forged-b8-price-max".into();
            p.price_mode = PriceMode::List;
            p.price = MAX_MONEY + 1;
        })),
        ("manual_cost=-1", Box::new(|p| {
            p.id = "forged-b8-mcost-neg".into();
            p.cost_mode = CostMode::Manual;
            p.manual_cost = -1;
        })),
        ("manual_cost=MAX_MONEY+1", Box::new(|p| {
            p.id = "forged-b8-mcost-max".into();
            p.cost_mode = CostMode::Manual;
            p.manual_cost = MAX_MONEY + 1;
        })),
        ("elev=99999", Box::new(|p| {
            p.id = "forged-b8-elev".into();
            p.elev = 99_999;
        })),
    ];

    for (label, mutate) in &bad_cases {
        let mut forged_prod = base_prod.clone();
        mutate(&mut forged_prod);

        // 1. PUT /thiet-ke/1 must reject with 422 and NOT panic or poison DB
        let mut d = base_design.clone();
        d.objects[prod_idx].spec = None;
        d.objects[prod_idx].product = Some(Box::new(forged_prod.clone()));
        let put_body = serde_json::to_vec(&json!({ "rev": rev, "design": d })).unwrap();
        let (r_put, _) = call_raw(
            &e.local,
            "PUT",
            "/thiet-ke/1",
            &[("content-type", "application/json")],
            put_body,
        )
        .await;
        assert_eq!(
            r_put.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "PUT /thiet-ke/1 must return 422 for {label}"
        );

        // 2. POST /thiet-ke/mau must reject with 422 and NOT poison library
        let mut keep_obj = base_obj.clone();
        keep_obj.product = Some(Box::new(forged_prod));
        let keep_body = serde_json::to_vec(&keep_obj).unwrap();
        let (r_keep, _) = call_raw(
            &e.local,
            "POST",
            "/thiet-ke/mau",
            &[("content-type", "application/json")],
            keep_body,
        )
        .await;
        assert_eq!(
            r_keep.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "POST /thiet-ke/mau must return 422 for {label}"
        );
    }

    // Also verify POST /thiet-ke/mau rejects o.z > 5_000
    let mut bad_z_obj = base_obj.clone();
    bad_z_obj.z = 9_999;
    let (r_z, _) = call_raw(
        &e.local,
        "POST",
        "/thiet-ke/mau",
        &[("content-type", "application/json")],
        serde_json::to_vec(&bad_z_obj).unwrap(),
    )
    .await;
    assert_eq!(r_z.status(), StatusCode::UNPROCESSABLE_ENTITY, "POST /thiet-ke/mau with z=9999 must 422");

    // 3. Confirm /bang-gia and /thiet-ke/1/du-lieu remain 200 OK (never bricked!)
    let (r_bg, _) = call_raw(&e.local, "GET", "/bang-gia", &[], "").await;
    assert_eq!(r_bg.status(), StatusCode::OK, "/bang-gia must remain 200 OK");
    let (r_dl, _) = call_raw(&e.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await;
    assert_eq!(r_dl.status(), StatusCode::OK, "/thiet-ke/1/du-lieu must remain 200 OK");
}

#[tokio::test]
async fn unbound_melamine_does_not_hijack_paint_acrylic_laminate_veneer_price_or_grain() {
    let e = env("b9-surface");
    let store = e.store();
    let mut lib = store.library().unwrap();

    // Set custom prices on unbound Melamine SKUs (board == "")
    edit::set_library(&mut lib, "color.ac-mel-ms-245-ap.price", "700000").unwrap();
    edit::set_library(&mut lib, "color.ac-mel-ms-245-ap.edge_price", "3500").unwrap();
    edit::set_library(&mut lib, "color.ac-mel-ms-324-t.price", "720000").unwrap();
    edit::set_library(&mut lib, "color.ac-mel-ms-324-t.edge_price", "3500").unwrap();

    // Add universal workshop SKU (surface == "khac", board == "")
    lib.book.colors.push(BoardColor {
        id: "xuong-univ-b9".into(),
        sku: "XUONG-U9".into(),
        name: "Màu đa bề mặt xưởng".into(),
        brand: "Xưởng".into(),
        surface: "khac".into(),
        group: "Màu trơn".into(),
        hex: "#cccccc".into(),
        price: 880_000,
        edge_price: 4_000,
        ..Default::default()
    });
    store.save_library(&lib).unwrap();

    // 1. Cross-surface price protection on Paint, Acrylic, Laminate, Veneer
    assert_eq!(lib.book.effective_board_price("son18", "ac-mel-ms-245-ap"), 1_650_000);
    assert_eq!(lib.book.effective_board_price("acr18", "ac-mel-ms-245-ap"), 1_900_000);
    assert_eq!(lib.book.effective_board_price("lam18", "ac-mel-ms-245-ap"), 1_250_000);
    assert_eq!(lib.book.effective_board_price("ven18", "ac-mel-ms-245-ap"), 1_750_000);
    // Same-surface Melamine boards DO receive the custom Melamine price
    assert_eq!(lib.book.effective_board_price("mdf17t", "ac-mel-ms-245-ap"), 700_000);
    assert_eq!(lib.book.effective_board_price("mdf17v", "ac-mel-ms-245-ap"), 700_000);
    assert_eq!(lib.book.effective_board_price("mfc18", "ac-mel-ms-245-ap"), 700_000);
    assert_eq!(lib.book.effective_board_price("ply17", "ac-mel-ms-245-ap"), 700_000);
    // 9mm mdf9 back board stays protected
    assert_eq!(lib.book.effective_board_price("mdf9", "ac-mel-ms-245-ap"), 430_000);

    // 2. Cross-surface grain protection: woodgrain Melamine must NOT lock grain on solid Paint/Acrylic
    assert!(!lib.book.effective_board_grain("son18", "ac-mel-ms-324-t"));
    assert!(!lib.book.effective_board_grain("acr18", "ac-mel-ms-324-t"));
    assert!(lib.book.effective_board_grain("mdf17t", "ac-mel-ms-324-t"));

    // 3. Universal surface="khac" workshop SKU STILL applies to >= 15mm boards and NOT mdf9
    assert_eq!(lib.book.effective_board_price("mdf17v", "xuong-univ-b9"), 880_000);
    assert_eq!(lib.book.effective_board_price("acr18", "xuong-univ-b9"), 880_000);
    assert_eq!(lib.book.effective_board_price("son18", "xuong-univ-b9"), 880_000);
    assert_eq!(lib.book.effective_board_price("mdf9", "xuong-univ-b9"), 430_000);

    // 4. calc.rs vs production.rs 100% agreement on BOTH board price AND edge price
    let mut q = make_quote_with_product(&lib, "tu-ao");
    q.sections[0].items[0].colors[0] = "ac-mel-ms-245-ap".into();
    edit::set_quote(&mut q, "spec.1.front", "acr18").unwrap();
    assert_eq!(q.sections[0].items[0].spec.front, "acr18");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "acr");

    // Add second item: bep-duoi-phao (son18) with woodgrain ac-mel-ms-324-t
    let phao = lib.products.iter().find(|p| p.id == "bep-duoi-phao").unwrap();
    let mut item2 = edit::item_from(phao, 2);
    item2.price_mode = PriceMode::Cost;
    item2.colors[0] = "ac-mel-ms-324-t".into();
    q.sections[0].items.push(item2);
    q.next_id = 3;

    let qc = calc::calc_quote(&q);
    let prod = production::plan(&q, &qc);

    // Production board plans must keep acr18 at 1_900_000 and son18 at 1_650_000 (grain=false)
    let acr_plan = prod.boards.iter().find(|b| b.board.id == "acr18").expect("missing acr18 plan");
    assert_eq!(acr_plan.unit_price, 1_900_000);
    assert_eq!(acr_plan.color_id, "");

    let son_plan = prod.boards.iter().find(|b| b.board.id == "son18").expect("missing son18 plan");
    assert_eq!(son_plan.unit_price, 1_650_000);
    assert!(!son_plan.grain, "son18 must stay grain=false despite woodgrain Melamine color");
    assert_eq!(son_plan.color_id, "");

    // Production edge plan for acr must be 9_000 (not Melamine 3_500)
    let acr_edge = prod.edges.iter().find(|ep| ep.edge.id == "acr").expect("missing acr edge");
    assert_eq!(acr_edge.unit_price, 9_000);
    assert_eq!(acr_edge.color_id, "");

    // Verify calc::cost_of_colored matches production edge pricing (acr edge uses 9_000, not 3_500!)
    let item1_cost = qc.items[&1].cost.as_ref().expect("item 1 cost");
    let acr_edge_line = item1_cost
        .lines
        .iter()
        .find(|l| l.label.contains("Acrylic"))
        .expect("missing Acrylic line in item1 cost");
    assert!(
        !item1_cost.lines.iter().any(|l| l.label.contains("Nẹp Acrylic") && l.label.contains("MS 245")),
        "calc.rs must not apply Melamine edge override to Acrylic edge: {:?}",
        item1_cost.lines
    );
    let _ = acr_edge_line;
    // Direct check: acr edge amount in calc_item equals expected at 9_000/m, NOT 3_500/m
    let mut q_clean = q.clone();
    q_clean.sections[0].items[0].colors[0].clear();
    let qc_clean = calc::calc_quote(&q_clean);
    assert_eq!(
        qc.items[&1].cost_total, qc_clean.items[&1].cost_total,
        "Unbound Melamine color on acr18 must not alter total cost vs uncolored acr18"
    );

    // Live /bao-gia/{id}/san-xuat rendering check
    let qid = store.create().unwrap();
    q.id = qid;
    store.save(&q).unwrap();
    let (r_sx, b_sx) = call_raw(&e.local, "GET", &format!("/bao-gia/{qid}/san-xuat"), &[], "").await;
    assert_eq!(r_sx.status(), StatusCode::OK);
    let html_sx = String::from_utf8(b_sx).unwrap();
    assert!(html_sx.contains("1.650.000"), "/san-xuat must bill son18 at 1.650.000");
    assert!(html_sx.contains("1.900.000"), "/san-xuat must bill acr18 at 1.900.000");
    assert!(
        !html_sx.contains("sơn bệt 2K hai mặt – An Cường MS 324 T"),
        "/san-xuat must not attach Melamine woodgrain SKU to son18"
    );
}

#[tokio::test]
async fn per_bay_panel_and_extra_panel_color_overrides_resolve_boards_in_pricing_cutlist_and_drawings() {
    let e = env("b10-overrides");
    let store = e.store();
    let lib = store.library().unwrap();

    // 1. Baseline tu-ao (front = mdf17v, carcass = mdf17t) with 2 plain door bays
    let mut q_base = make_quote_with_product(&lib, "tu-ao");
    q_base.sections[0].items[0].spec.cabins = vec![
        Cabin {
            zones: vec![Zone { kind: ZoneKind::Door, n: 2, shelves: 2, ..Default::default() }],
            ..Default::default()
        },
        Cabin {
            zones: vec![Zone { kind: ZoneKind::Door, n: 2, shelves: 2, ..Default::default() }],
            ..Default::default()
        },
    ];
    let base_calc = calc::calc_item(&q_base.sections[0].items[0], &q_base.book);
    let base_cost = base_calc.cost_total.expect("baseline cost");

    // 2. Apply ALL 4 override types with empty explicit board:
    //    - Bay 0 front_color = ac-parc01 (Acrylic -> acr18/acr, 2.05M)
    //    - Bay 0 box_color   = ac-388ev  (Featured Melamine -> mdf17v/pvc1, 740k)
    //    - Bay 1 door #0 PanelEdit color = ac-ven-m03-vnt82 (Veneer -> ven18/pvc1, 1.75M)
    //    - ExtraPanel (board="", front=true) color = ac-lk4451 (Laminate -> lam18/lam, 1.38M)
    let mut q = q_base.clone();
    let item = &mut q.sections[0].items[0];
    item.spec.cabins[0].zones[0].front_color = "ac-parc01".into();
    item.spec.cabins[0].zones[0].box_color = "ac-388ev".into();
    item.spec.panel_edits.insert(
        "z1.0.0/Cánh tủ#0".into(),
        PanelEdit {
            color: "ac-ven-m03-vnt82".into(),
            ..Default::default()
        },
    );
    item.spec.extra_panels.push(ExtraPanel {
        name: "Tấm ốp Laminate".into(),
        board: String::new(),
        edge: String::new(),
        color: "ac-lk4451".into(),
        front: true,
        o: [0, 0, 0],
        size: [600, 1200],
        ax: [0, 1],
        band: [true; 4],
        note: String::new(),
    });

    let ex = calc::explode(&item.spec, item.w, item.d, item.h, &q.book);

    // Assert explode resolved boards & edges cleanly for all 4 overrides
    let bay0_door = ex
        .panels
        .iter()
        .find(|p| p.key == "z0.0.0/Cánh tủ#0")
        .expect("missing Bay 0 door");
    assert_eq!(bay0_door.board, "acr18");
    assert_eq!(bay0_door.edge, "acr");
    assert_eq!(bay0_door.color, "ac-parc01");
    assert_eq!(bay0_door.size[2], 18);

    let bay0_shelf = ex
        .panels
        .iter()
        .find(|p| p.key.starts_with("z0.0.0/Đợt"))
        .expect("missing Bay 0 shelf");
    assert_eq!(bay0_shelf.board, "mdf17v");
    assert_eq!(bay0_shelf.color, "ac-388ev");

    let bay1_veneer_door = ex
        .panels
        .iter()
        .find(|p| p.key == "z1.0.0/Cánh tủ#0")
        .expect("missing Bay 1 PanelEdit door");
    assert_eq!(bay1_veneer_door.board, "ven18");
    assert_eq!(bay1_veneer_door.edge, "pvc1");
    assert_eq!(bay1_veneer_door.color, "ac-ven-m03-vnt82");
    assert_eq!(bay1_veneer_door.size[2], 18);

    let extra_lam = ex
        .panels
        .iter()
        .find(|p| p.name == "Tấm ốp Laminate")
        .expect("missing ExtraPanel");
    assert_eq!(extra_lam.board, "lam18");
    assert_eq!(extra_lam.edge, "lam");
    assert_eq!(extra_lam.color, "ac-lk4451");
    assert_eq!(extra_lam.size[2], 18);

    // Back panels remain 9mm mdf9
    assert!(ex.parts.iter().any(|p| p.board == "mdf9"));

    // Cost must INCREASE substantially and include all 4 surface lines
    let ov_calc = calc::calc_item(item, &q.book);
    let ov_cost = ov_calc.cost_total.expect("override cost");
    assert!(
        ov_cost > base_cost + 1_500_000,
        "Expected override cost ({ov_cost}) > baseline ({base_cost}) + 1.5M"
    );
    let cost_text = ov_calc
        .cost
        .as_ref()
        .unwrap()
        .lines
        .iter()
        .map(|l| format!("{} :: {}", l.label, l.detail))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(cost_text.contains("2.050.000") && cost_text.contains("PARC 01"), "missing Acrylic PARC 01 in cost: {cost_text}");
    assert!(cost_text.contains("1.380.000") && cost_text.contains("LK 4451"), "missing Laminate LK 4451 in cost: {cost_text}");
    assert!(cost_text.contains("Veneer"), "missing Veneer in cost: {cost_text}");
    assert!(cost_text.contains("740.000") && cost_text.contains("MS 388 EV"), "missing MS 388 EV in cost: {cost_text}");

    // Production plan must contain separate sheet groups for all 4 SKUs
    let qc = calc::calc_quote(&q);
    let prod = production::plan(&q, &qc);
    let has_group = |bid: &str, cid: &str| prod.boards.iter().any(|b| b.board.id == bid && b.color_id == cid);
    assert!(has_group("acr18", "ac-parc01"), "production plan missing acr18/ac-parc01");
    assert!(has_group("lam18", "ac-lk4451"), "production plan missing lam18/ac-lk4451");
    assert!(has_group("ven18", "ac-ven-m03-vnt82"), "production plan missing ven18/ac-ven-m03-vnt82");
    assert!(has_group("mdf17v", "ac-388ev"), "production plan missing mdf17v/ac-388ev");

    // Live /thiet-ke/1/vat-tu and /thiet-ke/1/ban-ve?all=1 verification
    let (r_sample, _) = post_form(&e.local, "/thiet-ke", &[("op", "act"), ("k", "sample"), ("v", "")], &[]).await;
    assert_eq!(r_sample.status(), StatusCode::OK);
    let (_, b_dl) = call_raw(&e.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await;
    let dl: Value = serde_json::from_slice(&b_dl).unwrap();
    let rev = dl["rev"].as_i64().unwrap();
    let mut d: design::Design = serde_json::from_value(dl["design"].clone()).unwrap();
    let tu_ao = d
        .objects
        .iter_mut()
        .find(|o| o.product.as_deref().is_some_and(|p| p.id == "tu-ao"))
        .expect("missing tu-ao in sample design");
    tu_ao.spec = Some(q.sections[0].items[0].spec.clone());
    let (r_put, _) = call_raw(
        &e.local,
        "PUT",
        "/thiet-ke/1",
        &[("content-type", "application/json")],
        serde_json::to_vec(&json!({ "rev": rev, "design": d })).unwrap(),
    )
    .await;
    assert_eq!(r_put.status(), StatusCode::OK);

    let (r_vt, b_vt) = call_raw(&e.local, "GET", "/thiet-ke/1/vat-tu", &[], "").await;
    assert_eq!(r_vt.status(), StatusCode::OK);
    let html_vt = String::from_utf8(b_vt).unwrap();
    for needle in ["PARC 01", "LK 4451", "M03 - VNT82", "MS 388 EV"] {
        assert!(html_vt.contains(needle), "/thiet-ke/1/vat-tu missing {needle:?}");
    }

    let (r_bv, b_bv) = call_raw(&e.local, "GET", "/thiet-ke/1/ban-ve?all=1", &[], "").await;
    assert_eq!(r_bv.status(), StatusCode::OK);
    let html_bv = String::from_utf8(b_bv).unwrap();
    for needle in ["PARC 01", "LK 4451", "M03 - VNT82", "MS 388 EV"] {
        assert!(html_bv.contains(needle), "/thiet-ke/1/ban-ve?all=1 missing {needle:?}");
    }

    // 3. Milled Paint (tu-ao-khung, son18 Shaker) with Bay 0 front_color="ac-parc01" must keep son18 & emit 0 coated-mill warnings
    let mut q_milled = make_quote_with_product(&lib, "tu-ao-khung");
    let m_item = &mut q_milled.sections[0].items[0];
    assert_eq!(m_item.spec.front, "son18");
    assert!(m_item.spec.style.milled());
    m_item.spec.cabins = vec![Cabin {
        zones: vec![Zone {
            kind: ZoneKind::Door,
            n: 2,
            front_color: "ac-parc01".into(),
            ..Default::default()
        }],
        ..Default::default()
    }];
    let m_ex = calc::explode(&m_item.spec, m_item.w, m_item.d, m_item.h, &q_milled.book);
    let m_door = m_ex
        .panels
        .iter()
        .find(|p| p.key == "z0.0.0/Cánh tủ#0")
        .expect("missing milled Shaker door");
    assert_eq!(m_door.board, "son18", "milled son18 Shaker bay must NOT switch to coated acr18");
    assert!(
        m_ex.warnings.iter().all(|w| !w.contains("phay vào mặt ván phủ sẵn")),
        "milled son18 Shaker bay emitted coated_cannot_mill warning: {:?}",
        m_ex.warnings
    );
}

#[test]
fn drawer_bottom_mdf9_wide_edge_and_edit_surface_edge_guards() {
    let lib = seed::library();

    // 1. Drawer bays (ZoneKind::Drawer and ZoneKind::Door with inner=2) with box_color bound to >=15mm boards:
    //    "Thành ngăn kéo" & "Đầu ngăn kéo" resolve to acr18/mdf17v, while 9mm "Đáy ngăn kéo" stays mdf9 (9mm, edge="")
    //    and merges into ONE uncolored mdf9 sheet group alongside "Hậu tủ" in production::plan.
    let mut q = make_quote_with_product(&lib, "tu-ao");
    q.sections[0].items[0].spec.cabins = vec![
        Cabin {
            zones: vec![Zone {
                kind: ZoneKind::Drawer,
                n: 3,
                box_color: "ac-parc01".into(),
                ..Default::default()
            }],
            ..Default::default()
        },
        Cabin {
            zones: vec![Zone {
                kind: ZoneKind::Door,
                n: 2,
                inner: 2,
                box_color: "ac-388ev".into(),
                ..Default::default()
            }],
            ..Default::default()
        },
    ];
    let ex = calc::explode(
        &q.sections[0].items[0].spec,
        q.sections[0].items[0].w,
        q.sections[0].items[0].d,
        q.sections[0].items[0].h,
        &q.book,
    );

    let bay0_sides: Vec<_> = ex
        .panels
        .iter()
        .filter(|p| p.key.starts_with("z0.0.0/") && (p.name == "Thành ngăn kéo" || p.name == "Đầu ngăn kéo"))
        .collect();
    assert!(!bay0_sides.is_empty(), "expected Bay 0 drawer sides/fronts");
    for p in &bay0_sides {
        assert_eq!(p.board, "acr18", "Bay 0 {} must resolve to acr18", p.key);
        assert_eq!(p.size[2], 18);
        assert_eq!(p.edge, "acr");
    }

    let bay1_sides: Vec<_> = ex
        .panels
        .iter()
        .filter(|p| p.key.starts_with("z1.0.0/") && (p.name == "Thành ngăn kéo" || p.name == "Đầu ngăn kéo"))
        .collect();
    assert!(!bay1_sides.is_empty(), "expected Bay 1 inner drawer sides/fronts");
    for p in &bay1_sides {
        assert_eq!(p.board, "mdf17v", "Bay 1 {} must resolve to mdf17v", p.key);
        assert_eq!(p.size[2], 17);
        assert_eq!(p.edge, "pvc1");
    }

    let drawer_bottoms: Vec<_> = ex
        .panels
        .iter()
        .enumerate()
        .filter(|(_, p)| p.name == "Đáy ngăn kéo")
        .collect();
    assert_eq!(drawer_bottoms.len(), 5, "expected 3 + 2 = 5 drawer bottoms");
    for (idx, p) in &drawer_bottoms {
        assert_eq!(p.board, "mdf9", "{} must stay 9mm mdf9, not be promoted to >=15mm board", p.key);
        assert_eq!(p.size[2], 9, "{} thickness must remain 9mm", p.key);
        assert_eq!(p.edge, "", "{} must remain edgeless", p.key);
        let placed = ex
            .placed
            .iter()
            .find(|pl| pl.panel == Some(*idx))
            .expect("missing 3D placed box for drawer bottom");
        assert_eq!(placed.d[1], 9, "3D placed height of {} must be 9mm (no drawer collision)", p.key);
    }

    // Production cutlist must merge all mdf9 drawer bottoms + back panels into ONE uncolored mdf9 group
    let qc = calc::calc_quote(&q);
    let prod = production::plan(&q, &qc);
    let mdf9_groups: Vec<_> = prod.boards.iter().filter(|b| b.board.id == "mdf9").collect();
    assert_eq!(mdf9_groups.len(), 1, "all 9mm mdf9 panels must merge into 1 sheet group: {:?}", mdf9_groups.iter().map(|g| &g.color_id).collect::<Vec<_>>());
    assert_eq!(mdf9_groups[0].color_id, "");
    assert_eq!(mdf9_groups[0].unit_price, 430_000);
    assert!(mdf9_groups[0].rows.iter().any(|r| r.part.name == "Đáy ngăn kéo"));
    assert!(mdf9_groups[0].rows.iter().any(|r| r.part.name == "Hậu tủ"));
    assert!(
        prod.boards
            .iter()
            .filter(|b| b.board.id != "mdf9")
            .all(|b| b.rows.iter().all(|r| r.part.name != "Đáy ngăn kéo")),
        "Đáy ngăn kéo must never leak into >=15mm sheet groups"
    );

    // Explicit custom mdf9 color (col.board == "mdf9", col.edge == "pvc1", price == 500_000) still attaches to mdf9
    // WITHOUT inventing a bogus non-empty edge on edgeless "Đáy ngăn kéo".
    let mut q_mdf9_custom = q.clone();
    q_mdf9_custom.book.colors.push(BoardColor {
        id: "xuong-mdf9-rieng".into(),
        sku: "X-MDF9".into(),
        name: "Hậu 9mm màu riêng".into(),
        brand: "Xưởng".into(),
        surface: "melamine".into(),
        group: "Màu trơn".into(),
        hex: "#e5dfd5".into(),
        board: "mdf9".into(),
        edge: "pvc1".into(),
        price: 500_000,
        ..Default::default()
    });
    q_mdf9_custom.sections[0].items[0].spec.cabins[0].zones[0].box_color = "xuong-mdf9-rieng".into();
    let ex_m9 = calc::explode(
        &q_mdf9_custom.sections[0].items[0].spec,
        q_mdf9_custom.sections[0].items[0].w,
        q_mdf9_custom.sections[0].items[0].d,
        q_mdf9_custom.sections[0].items[0].h,
        &q_mdf9_custom.book,
    );
    let b0_bot = ex_m9
        .panels
        .iter()
        .find(|p| p.key.starts_with("z0.0.0/") && p.name == "Đáy ngăn kéo")
        .expect("missing custom-mdf9 Bay 0 drawer bottom");
    assert_eq!(b0_bot.board, "mdf9");
    assert_eq!(b0_bot.size[2], 9);
    assert_eq!(b0_bot.edge, "", "edgeless drawer bottom must never sprout a bogus edge from custom mdf9 color");
    let qc_m9 = calc::calc_quote(&q_mdf9_custom);
    let prod_m9 = production::plan(&q_mdf9_custom, &qc_m9);
    let custom_m9_plan = prod_m9
        .boards
        .iter()
        .find(|b| b.board.id == "mdf9" && b.color_id == "xuong-mdf9-rieng")
        .expect("explicit col.board==mdf9 custom color must still attach to mdf9 sheet group");
    assert_eq!(custom_m9_plan.unit_price, 500_000);

    // 2. Color-only PanelEdit on "Hậu tủ" (mdf9) keeps mdf9 / 9mm / edge="", while explicit PanelEdit.board works.
    let back_key = ex
        .panels
        .iter()
        .find(|p| p.name == "Hậu tủ")
        .expect("missing Hậu tủ")
        .key
        .clone();
    let mut spec_back_col = q.sections[0].items[0].spec.clone();
    spec_back_col.panel_edits.insert(
        back_key.clone(),
        PanelEdit {
            color: "ac-parc01".into(),
            ..Default::default()
        },
    );
    let ex_bc = calc::explode(
        &spec_back_col,
        q.sections[0].items[0].w,
        q.sections[0].items[0].d,
        q.sections[0].items[0].h,
        &q.book,
    );
    let back_col_only = ex_bc.panels.iter().find(|p| p.key == back_key).unwrap();
    assert_eq!(back_col_only.board, "mdf9", "color-only PanelEdit on Hậu tủ must keep mdf9");
    assert_eq!(back_col_only.size[2], 9);
    assert_eq!(back_col_only.edge, "");

    let mut spec_back_explicit = q.sections[0].items[0].spec.clone();
    spec_back_explicit.panel_edits.insert(
        back_key.clone(),
        PanelEdit {
            board: "acr18".into(),
            color: "ac-parc01".into(),
            ..Default::default()
        },
    );
    let ex_be = calc::explode(
        &spec_back_explicit,
        q.sections[0].items[0].w,
        q.sections[0].items[0].d,
        q.sections[0].items[0].h,
        &q.book,
    );
    let back_explicit = ex_be.panels.iter().find(|p| p.key == back_key).unwrap();
    assert_eq!(back_explicit.board, "acr18", "explicit PanelEdit.board on Hậu tủ must still apply");
    assert_eq!(back_explicit.size[2], 18);

    // 3. Double-board wide 45mm edge preservation on PanelEdit.color (pvc45 -> acr45 / lam45, NOT narrow acr/lam)
    let mut q_island = make_quote_with_product(&lib, "dao-bep");
    let island = &mut q_island.sections[0].items[0];
    let ex_island_base = calc::explode(&island.spec, island.w, island.d, island.h, &q_island.book);
    let clad_keys: Vec<String> = ex_island_base
        .panels
        .iter()
        .filter(|p| p.name == "Ốp hồi kết thúc (ván đôi)" && p.edge == "pvc45")
        .map(|p| p.key.clone())
        .collect();
    assert_eq!(clad_keys.len(), 2, "expected 2 wide-edge double-board end panels on dao-bep");
    island.spec.panel_edits.insert(
        clad_keys[0].clone(),
        PanelEdit {
            color: "ac-parc01".into(),
            ..Default::default()
        },
    );
    island.spec.panel_edits.insert(
        clad_keys[1].clone(),
        PanelEdit {
            color: "ac-lk4451".into(),
            ..Default::default()
        },
    );
    let ex_island = calc::explode(&island.spec, island.w, island.d, island.h, &q_island.book);
    let clad0 = ex_island.panels.iter().find(|p| p.key == clad_keys[0]).unwrap();
    assert_eq!(clad0.board, "acr18");
    assert_eq!(clad0.size[2], 18);
    assert_eq!(clad0.edge, "acr45", "double-board pvc45 panel with Acrylic color must upgrade to acr45, not narrow acr");
    let clad1 = ex_island.panels.iter().find(|p| p.key == clad_keys[1]).unwrap();
    assert_eq!(clad1.board, "lam18");
    assert_eq!(clad1.size[2], 18);
    assert_eq!(clad1.edge, "lam45", "double-board pvc45 panel with Laminate color must upgrade to lam45, not narrow lam");

    // Also verify double-layer Altar top ("Mặt bàn thờ"): top layer keeps wide edge (pvc45 -> acr45), bottom stays edgeless ("")
    let mut q_altar = make_quote_with_product(&lib, "ban-tho-dung");
    let altar = &mut q_altar.sections[0].items[0];
    let ex_altar_base = calc::explode(&altar.spec, altar.w, altar.d, altar.h, &q_altar.book);
    let top_key = ex_altar_base
        .panels
        .iter()
        .find(|p| p.name == "Mặt bàn thờ" && p.edge == "pvc45")
        .expect("missing wide-edge Mặt bàn thờ top layer")
        .key
        .clone();
    let bot_key = ex_altar_base
        .panels
        .iter()
        .find(|p| p.name == "Mặt bàn thờ" && p.edge.is_empty())
        .expect("missing edgeless Mặt bàn thờ bottom layer")
        .key
        .clone();
    altar.spec.panel_edits.insert(top_key.clone(), PanelEdit { color: "ac-parc01".into(), ..Default::default() });
    altar.spec.panel_edits.insert(bot_key.clone(), PanelEdit { color: "ac-parc01".into(), ..Default::default() });
    let ex_altar = calc::explode(&altar.spec, altar.w, altar.d, altar.h, &q_altar.book);
    let altar_top = ex_altar.panels.iter().find(|p| p.key == top_key).unwrap();
    let altar_bot = ex_altar.panels.iter().find(|p| p.key == bot_key).unwrap();
    assert_eq!(altar_top.board, "acr18");
    assert_eq!(altar_top.edge, "acr45");
    assert_eq!(altar_bot.board, "acr18");
    assert_eq!(altar_bot.edge, "", "edgeless bottom layer of Mặt bàn thờ must remain edgeless");

    // 4. edit::set_quote color0/color1 surface-match parity when board_for_color returns None
    let mut q_edit = make_quote_with_product(&lib, "tu-ao");
    q_edit.book.colors.push(BoardColor {
        id: "xuong-acr-unbound".into(),
        sku: "X-ACR-U".into(),
        name: "Acrylic không gắn ván".into(),
        brand: "Xưởng".into(),
        surface: "acrylic".into(),
        group: "Màu trơn".into(),
        hex: "#f8f8f8".into(),
        board: String::new(),
        edge: "acr".into(),
        ..Default::default()
    });
    q_edit.book.colors.push(BoardColor {
        id: "xuong-mel-unbound".into(),
        sku: "X-MEL-U".into(),
        name: "Melamine không gắn ván".into(),
        brand: "Xưởng".into(),
        surface: "melamine".into(),
        group: "Màu trơn".into(),
        hex: "#d2b48c".into(),
        board: String::new(),
        edge: "pvc1".into(),
        ..Default::default()
    });
    q_edit.book.colors.push(BoardColor {
        id: "xuong-univ-lam-edge".into(),
        sku: "X-UNIV-E".into(),
        name: "Màu xưởng đa dụng".into(),
        brand: "Xưởng".into(),
        surface: "khac".into(),
        group: "Màu trơn".into(),
        hex: "#cccccc".into(),
        board: String::new(),
        edge: "lam".into(),
        ..Default::default()
    });

    // Flat son18 front + son18 carcass: unbound acrylic SKU (board="", surface="acrylic", edge="acr") must preserve pvc1
    let it = &mut q_edit.sections[0].items[0];
    it.spec.style = DoorStyle::Flat;
    it.spec.front = "son18".into();
    it.spec.front_edge = "pvc1".into();
    it.spec.carcass = "son18".into();
    it.spec.edge = "pvc1".into();
    edit::set_quote(&mut q_edit, "item.1.color0", "xuong-acr-unbound").unwrap();
    assert_eq!(q_edit.sections[0].items[0].spec.front, "son18");
    assert_eq!(
        q_edit.sections[0].items[0].spec.front_edge, "pvc1",
        "color0 on flat son18 with unbound acrylic SKU must preserve son18's pvc1 edge"
    );
    edit::set_quote(&mut q_edit, "item.1.color1", "xuong-acr-unbound").unwrap();
    assert_eq!(q_edit.sections[0].items[0].spec.carcass, "son18");
    assert_eq!(
        q_edit.sections[0].items[0].spec.edge, "pvc1",
        "color1 on son18 with unbound acrylic SKU must preserve son18's pvc1 edge"
    );

    // Positive parity: universal surface="khac" SKU still updates edge on flat son18
    edit::set_quote(&mut q_edit, "item.1.color0", "xuong-univ-lam-edge").unwrap();
    assert_eq!(q_edit.sections[0].items[0].spec.front, "son18");
    assert_eq!(q_edit.sections[0].items[0].spec.front_edge, "lam");

    // color1 on acr18 when no Melamine board exists in book (so board_for_color returns None):
    // unbound Melamine SKU (surface="melamine", edge="pvc1") must preserve acr18's "acr" edge!
    let mut q_acr_only = q_edit.clone();
    q_acr_only
        .book
        .boards
        .retain(|b| b.surface_kind() != BoardSurface::Melamine);
    q_acr_only.sections[0].items[0].spec.carcass = "acr18".into();
    q_acr_only.sections[0].items[0].spec.edge = "acr".into();
    edit::set_quote(&mut q_acr_only, "item.1.color1", "xuong-mel-unbound").unwrap();
    assert_eq!(q_acr_only.sections[0].items[0].spec.carcass, "acr18");
    assert_eq!(
        q_acr_only.sections[0].items[0].spec.edge, "acr",
        "color1 on acr18 with non-matching unbound melamine SKU must preserve acr edge"
    );
}

#[tokio::test]
async fn combo_coords_parse_money_and_i64_min_overflow_guards() {
    let e = env("i3-overflow-guards");

    // --- 1. BUG-B11: Unbounded f64 combo coordinates must return 422 and NEVER corrupt SQLite library ---
    let combo_cases = [
        ("dx=1e308", json!([{"kind": "sp", "product": "bep-duoi", "name": "Bếp", "dx": 1e308, "dy": 0.0, "z": 0, "rot": 0.0, "w": 1200, "d": 600, "h": 810}])),
        ("dy=-1e308", json!([{"kind": "sp", "product": "bep-duoi", "name": "Bếp", "dx": 0.0, "dy": -1e308, "z": 0, "rot": 0.0, "w": 1200, "d": 600, "h": 810}])),
        ("rot=1e308", json!([{"kind": "sp", "product": "bep-duoi", "name": "Bếp", "dx": 0.0, "dy": 0.0, "z": 0, "rot": 1e308, "w": 1200, "d": 600, "h": 810}])),
        ("dual_2e307", json!([
            {"kind": "sp", "product": "bep-duoi", "name": "B1", "dx": -2e307, "dy": 0.0, "z": 0, "rot": 0.0, "w": 1200, "d": 600, "h": 810},
            {"kind": "sp", "product": "bep-duoi", "name": "B2", "dx": 2e307, "dy": 0.0, "z": 0, "rot": 0.0, "w": 1200, "d": 600, "h": 810}
        ])),
        ("over_max_pos", json!([{"kind": "sp", "product": "bep-duoi", "name": "Bếp", "dx": 1_000_001.0, "dy": 0.0, "z": 0, "rot": 0.0, "w": 1200, "d": 600, "h": 810}])),
    ];
    for (tag, pieces) in combo_cases {
        let payload = serde_json::to_vec(&json!({
            "name": format!("Combo Poison {tag}"),
            "pieces": pieces,
        }))
        .unwrap();
        let (r, _) = call_raw(
            &e.local,
            "POST",
            "/thiet-ke/combo",
            &[("content-type", "application/json")],
            payload,
        )
        .await;
        assert_eq!(
            r.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "BUG-B11: POST /thiet-ke/combo ({tag}) must return 422"
        );
    }

    // Valid custom combo inside MAX_POS still saves cleanly (compute-before-commit)
    let ok_combo = serde_json::to_vec(&json!({
        "name": "Combo Hợp Lệ I3",
        "pieces": [{"kind": "sp", "product": "bep-duoi", "name": "Bếp", "dx": 500.0, "dy": -250.0, "z": 0, "rot": 90.0, "w": 1200, "d": 600, "h": 810}],
    }))
    .unwrap();
    let (r_ok_cb, _) = call_raw(
        &e.local,
        "POST",
        "/thiet-ke/combo",
        &[("content-type", "application/json")],
        ok_combo,
    )
    .await;
    assert_eq!(r_ok_cb.status(), StatusCode::OK);

    // SQLite DB must remain 100% reopenable & /api/colors + /bang-gia must return 200 OK
    assert!(Store::open(&e.dir).unwrap().library().is_ok());
    assert_eq!(call_raw(&e.local, "GET", "/api/colors", &[], "").await.0.status(), StatusCode::OK);
    assert_eq!(call_raw(&e.local, "GET", "/bang-gia", &[], "").await.0.status(), StatusCode::OK);

    // --- 2. BUG-B12: parse_money 20-digit tỷ/tỉ overflow must return Err/422 with 0 panic ---
    for raw in ["99999999999999999999 tỷ", "80000000000000000000 tỉ", "99999999999999999999 triệu"] {
        assert!(parse_money(raw).is_err(), "BUG-B12: parse_money({raw:?}) must return Err");
    }

    let (r_pb_ov, _) = post_form(
        &e.local,
        "/bang-gia?nhom=van",
        &[("op", "set"), ("k", "board.mdf17v.price"), ("v", "99999999999999999999 tỷ")],
        &[],
    )
    .await;
    assert_eq!(r_pb_ov.status(), StatusCode::UNPROCESSABLE_ENTITY, "BUG-B12: /bang-gia overflow must 422");

    let (r_new_q, _) = post_form(&e.local, "/", &[("op", "act"), ("k", "new"), ("v", "")], &[]).await;
    assert_eq!(r_new_q.status(), StatusCode::OK);
    let q_path = hdr(r_new_q.headers(), "x-goto").to_string();
    let (r_add_i, _) = post_form(&e.local, &q_path, &[("op", "act"), ("k", "add:1:tu-ao"), ("v", "")], &[]).await;
    assert_eq!(r_add_i.status(), StatusCode::OK);
    let (r_q_ov, _) = post_form(
        &e.local,
        &q_path,
        &[("op", "set"), ("k", "item.2.price"), ("v", "80000000000000000000 tỉ")],
        &[],
    )
    .await;
    assert_eq!(r_q_ov.status(), StatusCode::UNPROCESSABLE_ENTITY, "BUG-B12: /bao-gia overflow must 422");

    // --- 3. BUG-B13: i64::MIN in Room.pts, FreeWall.a/b, Spec.drawers_per_module must NEVER panic ---
    let (r_sample, _) = post_form(&e.local, "/thiet-ke", &[("op", "act"), ("k", "sample"), ("v", "")], &[]).await;
    assert_eq!(r_sample.status(), StatusCode::OK);
    let (_, b_dl) = call_raw(&e.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await;
    let dl: Value = serde_json::from_slice(&b_dl).unwrap();
    let rev = dl["rev"].as_i64().unwrap();
    let base_d: design::Design = serde_json::from_value(dl["design"].clone()).unwrap();
    let prod_idx = base_d.objects.iter().position(|o| o.kind == design::PRODUCT).unwrap();

    // 3a. Room.pts i64::MIN -> 422
    {
        let mut d = base_d.clone();
        d.rooms[0].pts[0][0] = i64::MIN;
        let (r, _) = call_raw(
            &e.local,
            "PUT",
            "/thiet-ke/1",
            &[("content-type", "application/json")],
            serde_json::to_vec(&json!({ "rev": rev, "design": d })).unwrap(),
        )
        .await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "BUG-B13: Room.pts i64::MIN must 422");
    }

    // 3b. FreeWall.a/b i64::MIN -> 422
    {
        let mut d = base_d.clone();
        d.walls.push(design::FreeWall {
            id: 9999,
            a: [i64::MIN, 0],
            b: [1000, 0],
            h: 2700,
            thick: 100,
            arc: 0,
            wall: "#f2efe9".into(),
            openings: vec![],
        });
        let (r, _) = call_raw(
            &e.local,
            "PUT",
            "/thiet-ke/1",
            &[("content-type", "application/json")],
            serde_json::to_vec(&json!({ "rev": rev, "design": d })).unwrap(),
        )
        .await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "BUG-B13: FreeWall.a i64::MIN must 422");
    }

    // 3c. Spec.drawers_per_module == i64::MIN across PUT /thiet-ke/1, POST /thiet-ke/mau, POST /thiet-ke/combo, POST /thiet-ke/hinh
    let mut bad_spec = base_d.objects[prod_idx].product.as_ref().unwrap().spec.clone();
    bad_spec.drawers_per_module = i64::MIN;
    {
        let mut d = base_d.clone();
        d.objects[prod_idx].spec = Some(bad_spec.clone());
        let (r, _) = call_raw(
            &e.local,
            "PUT",
            "/thiet-ke/1",
            &[("content-type", "application/json")],
            serde_json::to_vec(&json!({ "rev": rev, "design": d })).unwrap(),
        )
        .await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY, "BUG-B13: PUT drawers_per_module=i64::MIN must 422");

        let mut keep_o = base_d.objects[prod_idx].clone();
        keep_o.name = "Mẫu Min Drawers".into();
        keep_o.spec = Some(bad_spec.clone());
        let (r_k, _) = call_raw(
            &e.local,
            "POST",
            "/thiet-ke/mau",
            &[("content-type", "application/json")],
            serde_json::to_vec(&keep_o).unwrap(),
        )
        .await;
        assert_eq!(r_k.status(), StatusCode::UNPROCESSABLE_ENTITY, "BUG-B13: /thiet-ke/mau drawers_per_module=i64::MIN must 422");

        let (r_cb, _) = call_raw(
            &e.local,
            "POST",
            "/thiet-ke/combo",
            &[("content-type", "application/json")],
            serde_json::to_vec(&json!({
                "name": "Combo Min Drawers",
                "pieces": [{
                    "kind": "sp", "product": "bep-duoi", "name": "Bếp",
                    "dx": 0.0, "dy": 0.0, "z": 0, "rot": 0.0,
                    "w": 1200, "d": 600, "h": 810,
                    "spec": bad_spec
                }]
            }))
            .unwrap(),
        )
        .await;
        assert_eq!(r_cb.status(), StatusCode::UNPROCESSABLE_ENTITY, "BUG-B13: /thiet-ke/combo drawers_per_module=i64::MIN must 422");

        let (r_hinh, b_hinh) = call_raw(
            &e.local,
            "POST",
            "/thiet-ke/hinh",
            &[("content-type", "application/json")],
            serde_json::to_vec(&json!([{
                "key": "k-min-drw", "kind": "sp", "w": 1200, "d": 600, "h": 2400,
                "stone": false, "by_spec": true, "spec": bad_spec
            }]))
            .unwrap(),
        )
        .await;
        assert_eq!(r_hinh.status(), StatusCode::OK, "BUG-B13: /thiet-ke/hinh drawers_per_module=i64::MIN must fall back safely with 200");
        let hinh_v: Value = serde_json::from_slice(&b_hinh).unwrap();
        assert!(hinh_v["k-min-drw"]["panels"].as_array().unwrap().is_empty());
        assert!(!hinh_v["k-min-drw"]["prims"].as_array().unwrap().is_empty());
    }

    // Confirm server store & routes remain completely healthy after all overflow probes
    assert_eq!(call_raw(&e.local, "GET", "/bang-gia", &[], "").await.0.status(), StatusCode::OK);
    assert_eq!(call_raw(&e.local, "GET", "/api/colors", &[], "").await.0.status(), StatusCode::OK);
    assert_eq!(call_raw(&e.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await.0.status(), StatusCode::OK);
}

#[test]
fn merge_spec_propagates_pull_pos_and_cnc_handle_bores_match() {
    let mut lib = seed::library();
    lib.book.join.handle_cc = 128;
    let set = seed::settings();

    let mut d = design::sample(&lib);
    let tu_ao_idx = d
        .objects
        .iter()
        .position(|o| o.product.as_deref().is_some_and(|p| p.id == "tu-ao"))
        .expect("missing tu-ao in sample design");
    let mut sp = d.objects[tu_ao_idx].product.as_ref().unwrap().spec.clone();
    sp.led = true;
    sp.pull = Pull::Bar;
    sp.pull_pos = PullPos::Auto;
    d.objects[tu_ao_idx].spec = Some(sp);

    let mut q = Quote {
        id: 1,
        number: "BG-I3-1".into(),
        revision: 1,
        status: Status::Draft,
        date: baogia::store::today(),
        valid_days: 15,
        customer: Customer::default(),
        project: String::new(),
        sales: String::new(),
        sections: vec![],
        discount: Discount::Percent(Decimal::ZERO),
        vat: None,
        payments: vec![],
        terms: String::new(),
        book: lib.book.clone(),
        next_id: 1,
        design: Some(1),
    };
    design::apply(&d, &lib, &mut q).unwrap();

    let handle_bores = |it: &Item, book: &PriceBook| -> Vec<(String, i64, i64)> {
        let ex = calc::explode_colored(&it.spec, it.w, it.d, it.h, &it.colors, book);
        let dr = joinery::drill(&ex, book);
        let mut out = Vec::new();
        for b in &dr.blanks {
            for h in &b.holes {
                if h.usage == joinery::Use::Handle {
                    out.push((b.name.clone(), h.x, h.y));
                }
            }
        }
        out.sort();
        out
    };

    let auto_item = q.items().find(|i| i.product_id == "tu-ao").expect("missing tu-ao in quote");
    assert_eq!(auto_item.spec.pull_pos, PullPos::Auto);
    let bores_auto = handle_bores(auto_item, &q.book);
    assert!(!bores_auto.is_empty(), "expected non-empty Handle bores with handle_cc=128");

    // Mutate ONLY pull_pos -> Top in the 3D design
    d.objects[tu_ao_idx].spec.as_mut().unwrap().pull_pos = PullPos::Top;

    let diff = design::diff_apply(&d, &lib, &q).unwrap();
    assert_eq!(diff.updated.len(), 1, "BUG-I3-1: diff_apply must detect pull_pos-only change: {diff:?}");
    assert!(diff.added.is_empty() && diff.removed.is_empty());

    let changes = design::apply(&d, &lib, &mut q).unwrap();
    assert_eq!(changes.updated, 1, "BUG-I3-1: apply() must report updated == 1 for pull_pos change");

    let synced_item = q.items().find(|i| i.product_id == "tu-ao").unwrap();
    assert_eq!(synced_item.spec.pull_pos, PullPos::Top, "BUG-I3-1: Quote item pull_pos did not update to Top");

    let prev_q = design::preview(&d, &lib, &set);
    let preview_item = prev_q.items().find(|i| i.product_id == "tu-ao").unwrap();
    let bores_preview = handle_bores(preview_item, &prev_q.book);
    let bores_synced = handle_bores(synced_item, &q.book);
    assert!(!bores_synced.is_empty(), "expected non-empty Top Handle bores");
    assert_ne!(bores_synced, bores_auto, "PullPos::Top must relocate Handle CNC bores vs Auto");
    assert_eq!(
        bores_synced, bores_preview,
        "BUG-I3-1: Synced Quote CNC Handle bores must match 3D preview identically"
    );
}

#[tokio::test]
async fn explode_colored_sheet_fit_and_keep_zero_depth_products() {
    let e = env("i3-grain-keep");
    let lib = e.store().library().unwrap();

    // --- 1. BUG-I3-4: explode_colored() respects effective_board_grain() ---
    // Case A: vach 1300x0x600 on mdf17v (board grain=true) + solid Melamine ac-mel-ms-245-ap (grain=Some(false))
    //         -> fits rotated (1300 <= 2420 && 600 <= 1200) -> 0 oversize warning AND too_big.is_empty()!
    let mut q_solid = make_quote_with_product(&lib, "vach");
    {
        let it = &mut q_solid.sections[0].items[0];
        it.w = 1300;
        it.d = 0;
        it.h = 600;
        it.spec.modules = 1;
        it.spec.front = "mdf17v".into();
        it.colors = ["ac-mel-ms-245-ap".into(), String::new()];
    }
    let c_solid = calc::calc_item(&q_solid.sections[0].items[0], &q_solid.book);
    assert!(
        c_solid.warnings.iter().all(|w| !w.contains("lớn hơn khổ tấm")),
        "BUG-I3-4: mdf17v + solid Melamine ac-mel-ms-245-ap must NOT emit false oversize warning: {:?}",
        c_solid.warnings
    );
    let qc_solid = calc::calc_quote(&q_solid);
    let prod_solid = production::plan(&q_solid, &qc_solid);
    let mdf17v_plan = prod_solid
        .boards
        .iter()
        .find(|b| b.board.id == "mdf17v")
        .expect("missing mdf17v board plan");
    assert!(!mdf17v_plan.grain, "mdf17v + solid Melamine must have effective grain=false");
    assert!(
        mdf17v_plan.plan.as_ref().unwrap().too_big.is_empty(),
        "mdf17v + solid Melamine 1300x600 must nest with 0 too_big"
    );

    // Case B: vach 1300x0x600 on mdf17t (board grain=false) + woodgrain Melamine ac-mel-ms-324-t (grain=Some(true))
    //         -> MUST emit exactly ONE oversize warning (grain locks orientation: 1300 > 1200)
    let mut q_wood = make_quote_with_product(&lib, "vach");
    {
        let it = &mut q_wood.sections[0].items[0];
        it.w = 1300;
        it.d = 0;
        it.h = 600;
        it.spec.modules = 1;
        it.spec.front = "mdf17t".into();
        it.colors = ["ac-mel-ms-324-t".into(), String::new()];
    }
    let c_wood = calc::calc_item(&q_wood.sections[0].items[0], &q_wood.book);
    let oversize_warns: Vec<_> = c_wood
        .warnings
        .iter()
        .filter(|w| w.contains("lớn hơn khổ tấm"))
        .collect();
    assert_eq!(
        oversize_warns.len(),
        1,
        "BUG-I3-4: mdf17t + woodgrain ac-mel-ms-324-t must emit exactly 1 oversize warning, got: {:?}",
        c_wood.warnings
    );

    // --- 2. BUG-I3-5: POST /thiet-ke/mau accepts d == 0 built-in products & rejects invalid w/h/d ---
    for pid in ["vach", "vach-lam", "kinh-op"] {
        let p = lib.products.iter().find(|x| x.id == pid).unwrap().clone();
        assert_eq!(p.d, 0, "expected built-in {pid} to have d == 0");
        let obj = design::Object {
            id: 1,
            kind: design::PRODUCT.into(),
            name: format!("Mẫu {pid} d=0"),
            w: p.w,
            d: 0,
            h: p.h,
            z: p.elev,
            product: Some(Box::new(p)),
            ..Default::default()
        };
        let (r, _) = call_raw(
            &e.local,
            "POST",
            "/thiet-ke/mau",
            &[("content-type", "application/json")],
            serde_json::to_vec(&obj).unwrap(),
        )
        .await;
        assert_eq!(
            r.status(),
            StatusCode::OK,
            "BUG-I3-5: POST /thiet-ke/mau must accept built-in d==0 product {pid}"
        );
    }
    let updated_lib = e.store().library().unwrap();
    for pid in ["vach", "vach-lam", "kinh-op"] {
        let expected_name = format!("Mẫu {pid} d=0");
        let saved = updated_lib
            .products
            .iter()
            .find(|p| p.name == expected_name)
            .unwrap_or_else(|| panic!("saved template {expected_name:?} not found in library"));
        assert_eq!(saved.d, 0);
    }

    // Invalid dimensions (w == 0, h == 0, d == -1) must still be rejected with 422
    let vach_p = lib.products.iter().find(|x| x.id == "vach").unwrap().clone();
    for (tag, (w, d, h)) in [("w=0", (0, 0, 2700)), ("h=0", (3000, 0, 0)), ("d=-1", (3000, -1, 2700))] {
        let bad = design::Object {
            id: 2,
            kind: design::PRODUCT.into(),
            name: format!("Mẫu lỗi {tag}"),
            w,
            d,
            h,
            product: Some(Box::new(vach_p.clone())),
            ..Default::default()
        };
        let (r, _) = call_raw(
            &e.local,
            "POST",
            "/thiet-ke/mau",
            &[("content-type", "application/json")],
            serde_json::to_vec(&bad).unwrap(),
        )
        .await;
        assert_eq!(
            r.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "BUG-I3-5: POST /thiet-ke/mau ({tag}) must still return 422"
        );
    }
}



//! Kiểm thử giao diện bảng mã màu 4 hãng (/bang-gia?nhom=mau-van) và bộ chọn màu BOM (/bao-gia/{id}).

use axum::{
    Router,
    body::Body,
    extract::connect_info::MockConnectInfo,
    http::{HeaderMap, Request, Response, StatusCode},
};
use baogia::{store::Store, web};
use http_body_util::BodyExt;
use std::{net::SocketAddr, path::PathBuf};
use tower::ServiceExt;

struct Env {
    dir: PathBuf,
    local: Router,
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
    let dir = std::env::temp_dir().join(format!("baogia-uicat-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let app = web::router(web::App::new(Store::open(&dir).unwrap(), dir.clone(), vec![]));
    let local = app.layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000))));
    Env { dir, local }
}

async fn call(
    r: &Router,
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: impl Into<Body>,
) -> (Response<()>, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(url).header("host", "localhost:8686");
    if !headers.iter().any(|h| h.0.eq_ignore_ascii_case("content-type")) {
        req = req.header("content-type", "application/x-www-form-urlencoded");
    }
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let (parts, body) = r.clone().oneshot(req.body(body.into()).unwrap()).await.unwrap().into_parts();
    (Response::from_parts(parts, ()), body.collect().await.unwrap().to_bytes().to_vec())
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

async fn get(e: &Env, url: &str) -> (StatusCode, HeaderMap, String) {
    let (r, b) = call(&e.local, "GET", url, &[], "").await;
    (r.status(), r.headers().clone(), String::from_utf8_lossy(&b).into_owned())
}

async fn send(e: &Env, url: &str, op: &str, k: &str, v: &str) -> (StatusCode, HeaderMap, String) {
    let body = format!("op={op}&k={}&v={}", enc(k), enc(v));
    let (r, b) = call(&e.local, "POST", url, &[], body).await;
    (r.status(), r.headers().clone(), String::from_utf8_lossy(&b).into_owned())
}

fn count_substr(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

fn assert_no_inline_style(html: &str, ctx: &str) {
    assert!(!html.contains(" style=\""), "{ctx}: phát hiện inline style=\" vi phạm CSP");
    assert!(!html.contains(" style='"), "{ctx}: phát hiện inline style=' vi phạm CSP");
}

#[tokio::test]
async fn pricebook_colors_pagination_bounds_thumbnails_badges_and_csp() {
    let e = env("pb-pag");
    let (s, hdrs, p1) = get(&e, "/bang-gia?nhom=mau-van").await;
    assert_eq!(s, StatusCode::OK);
    let csp = hdrs.get("content-security-policy").and_then(|v| v.to_str().ok()).unwrap_or("");
    assert!(csp.contains("style-src 'self'"), "thiếu CSP style-src 'self': {csp}");
    assert_no_inline_style(&p1, "/bang-gia?nhom=mau-van");

    assert!(p1.contains("class=\"xl edit mau\""), "thiếu table.xl.edit.mau");
    assert_eq!(count_substr(&p1, "<tr class=\"xl-row"), 50, "trang 1 phải có đúng 50 dòng");
    assert!(p1.contains("Đang xem 1–50 / 3.243 mã"), "thiếu tổng số mã đúng chuẩn vi-VN");
    assert!(p1.contains("data-total=\"3243\" data-page=\"1\" data-pages=\"65\""));

    // 6 mã nổi bật nằm ở trang 1, kèm id hàng hoá giải morph() theo khoá
    for id in ["ac-388ev", "ac-440rl", "ac-101sh", "ac-parc01", "ac-lk4451", "ml-202sh"] {
        assert!(p1.contains(&format!("id=\"i{id}\"")), "trang 1 thiếu hàng id=i{id}");
    }
    // Mã vân có ảnh WebP lazy, mã trơn không sinh /static/tex/.webp
    assert!(p1.contains("src=\"/static/tex/8b58d7596b88c631.webp\" loading=\"lazy\""));
    assert!(!p1.contains("src=\"/static/tex/.webp\""));
    // Huy hiệu bề mặt hiển thị trên hàng builtin (MEL / LAM / ACR)
    assert!(p1.contains("class=\"sbadge surf-melamine\""));
    assert!(p1.contains("class=\"sbadge surf-laminate\""));
    assert!(p1.contains("class=\"sbadge surf-acrylic\""));

    // Trang 2: đúng 50 dòng (51–100) và không lặp ac-388ev
    let (s2, _, p2) = get(&e, "/bang-gia?nhom=mau-van&p=2").await;
    assert_eq!(s2, StatusCode::OK);
    assert_no_inline_style(&p2, "p=2");
    assert_eq!(count_substr(&p2, "<tr class=\"xl-row"), 50);
    assert!(p2.contains("Đang xem 51–100 / 3.243 mã"));
    assert!(!p2.contains("id=\"iac-388ev\""));

    // Biên dưới / sai định dạng → kẹp về trang 1, HTTP 200
    for bad_p in ["p=0", "p=-1", "p=abc", "p="] {
        let (sb, _, body) = get(&e, &format!("/bang-gia?nhom=mau-van&{bad_p}")).await;
        assert_eq!(sb, StatusCode::OK, "{bad_p} phải trả 200");
        assert_eq!(count_substr(&body, "<tr class=\"xl-row"), 50, "{bad_p} phải hiển thị 50 dòng");
        assert!(body.contains("id=\"iac-388ev\""), "{bad_p} phải về trang 1");
    }

    // Biên trên & tràn số u64/usize → kẹp về trang cuối 65 (43 dòng: 3243 - 64*50)
    for big_p in ["p=9999", "p=99999999999999999999999999999"] {
        let (sb, _, last) = get(&e, &format!("/bang-gia?nhom=mau-van&{big_p}")).await;
        assert_eq!(sb, StatusCode::OK, "{big_p} phải trả 200");
        assert_no_inline_style(&last, big_p);
        assert_eq!(count_substr(&last, "<tr class=\"xl-row"), 43, "{big_p} phải có đúng 43 dòng trang cuối");
        assert!(last.contains("Đang xem 3.201–3.243 / 3.243 mã"));
        assert!(!last.contains("id=\"iac-388ev\""));
    }
}

#[tokio::test]
async fn pricebook_colors_filters_hybrid_diacritic_search_and_link_preservation() {
    let e = env("pb-filt");

    // 4 hãng: tổng 1.818 + 634 + 524 + 267 = 3.243
    for (brand, total) in [
        ("An Cường", 1818usize),
        ("Minh Long", 634),
        ("Mộc Phát", 524),
        ("Ba Thanh", 267),
    ] {
        let (s, _, body) = get(&e, &format!("/bang-gia?nhom=mau-van&hang={}", enc(brand))).await;
        assert_eq!(s, StatusCode::OK);
        assert!(body.contains(&format!("data-total=\"{total}\"")), "hãng {brand} sai tổng");
        assert_eq!(count_substr(&body, "<tr class=\"xl-row"), 50);
    }
    // Hỗ trợ URL không dấu cho hãng
    let (_, _, ac_nodiac) = get(&e, "/bang-gia?nhom=mau-van&hang=An%20Cuong").await;
    assert!(ac_nodiac.contains("data-total=\"1818\""));

    // 4 bề mặt: tổng 1.385 + 1.601 + 150 + 107 = 3.243
    for (bm, total) in [("melamine", 1385usize), ("laminate", 1601), ("acrylic", 150), ("veneer", 107)] {
        let (s, _, body) = get(&e, &format!("/bang-gia?nhom=mau-van&bm={bm}")).await;
        assert_eq!(s, StatusCode::OK);
        assert!(body.contains(&format!("data-total=\"{total}\"")), "bề mặt {bm} sai tổng");
    }
    // Veneer trang 3 có đúng 7 dòng (107 - 100)
    let (_, _, ven_p3) = get(&e, "/bang-gia?nhom=mau-van&bm=veneer&p=3").await;
    assert_eq!(count_substr(&ven_p3, "<tr class=\"xl-row"), 7);

    // 6 nhóm kiểu vân phân hoạch rời nhau, không bỏ sót (1709 + 833 + 97 + 218 + 279 + 107 = 3243)
    let mut pat_sum = 0usize;
    for (van, expected) in [
        ("go", 1709usize),
        ("tr", 833),
        ("da", 97),
        ("vai", 218),
        ("kl", 279),
        ("khac", 107),
    ] {
        let (s, _, body) = get(&e, &format!("/bang-gia?nhom=mau-van&van={van}")).await;
        assert_eq!(s, StatusCode::OK);
        assert!(body.contains(&format!("data-total=\"{expected}\"")), "kiểu vân {van} phải có {expected} mã");
        pat_sum += expected;
    }
    assert_eq!(pat_sum, 3243);

    // Lọc mã có giá riêng trên DB mới → đúng 6 mã nổi bật
    let (_, _, gia) = get(&e, "/bang-gia?nhom=mau-van&gia=1").await;
    assert_eq!(count_substr(&gia, "<tr class=\"xl-row"), 6);
    assert!(gia.contains("id=\"iac-parc01\""));

    // Tìm kiếm không dấu tiếng Việt + lai ghép (contiguous trước, fallback đa từ khi 0 kết quả liền)
    let (_, _, q_nodiac) = get(&e, "/bang-gia?nhom=mau-van&q=soi").await;
    let (_, _, q_diac) = get(&e, &format!("/bang-gia?nhom=mau-van&q={}", enc("Sồi"))).await;
    assert!(q_nodiac.contains("id=\"iac-388ev\""));
    assert_eq!(
        q_nodiac.contains("data-total=\"165\""),
        q_diac.contains("data-total=\"165\""),
        "tìm 'soi' và 'Sồi' phải cho kết quả như nhau"
    );
    assert!(q_nodiac.contains("data-total=\"165\""));

    let (_, _, q_oc_nodiac) = get(&e, "/bang-gia?nhom=mau-van&q=oc%20cho").await;
    let (_, _, q_oc_diac) = get(&e, &format!("/bang-gia?nhom=mau-van&q={}", enc("Óc chó"))).await;
    assert!(q_oc_nodiac.contains("id=\"iac-440rl\""));
    assert!(q_oc_diac.contains("id=\"iac-440rl\""));

    // "van da" khớp đủ 97 mã đá/travertine (gồm đủ 51 mã An Cường), 0 dương tính giả vào "Óc chó đậm"
    let (_, _, q_vanda) = get(&e, "/bang-gia?nhom=mau-van&q=van%20da").await;
    assert!(q_vanda.contains("data-total=\"97\""), "'van da' phải trả đúng 97 mã vân đá");
    assert!(!q_vanda.contains("id=\"iac-440rl\""), "'van da' không được khớp nhầm Óc chó đậm");

    let (_, _, q_ac_vanda) =
        get(&e, &format!("/bang-gia?nhom=mau-van&hang={}&q=van%20da", enc("An Cường"))).await;
    assert!(q_ac_vanda.contains("data-total=\"51\""), "An Cường + 'van da' phải trả đúng 51 mã vân đá");
    assert!(!q_ac_vanda.contains("id=\"iac-440rl\""), "An Cường + 'van da' không được khớp nhầm Óc chó đậm");
    assert!(!q_ac_vanda.contains("Moldau Acacia"), "An Cường + 'van da' không được khớp nhầm Moldau Acacia");

    let (_, _, q_ac_vanda_multi) = get(&e, "/bang-gia?nhom=mau-van&q=an%20cuong%20van%20da").await;
    assert!(q_ac_vanda_multi.contains("data-total=\"51\""), "'an cuong van da' phải trả đúng 51 mã vân đá");
    assert!(!q_ac_vanda_multi.contains("id=\"iac-440rl\""), "'an cuong van da' không được khớp nhầm Óc chó đậm");

    // "kim loai" trả 280 mã (279 kl + mp-acr-mi80), 0 dương tính giả vào Vân vải (MS 024 LU...)
    let (_, _, q_kl) = get(&e, "/bang-gia?nhom=mau-van&q=kim%20loai").await;
    assert!(q_kl.contains("data-total=\"280\""), "'kim loai' phải trả 280 mã kim loại");
    assert!(!q_kl.contains("id=\"iac-mel-ms-024-lu\""), "'kim loai' không được khớp nhầm vân vải MS 024 LU");

    // "don sac" trả đủ toàn bộ 833 mã đơn sắc
    let (_, _, q_ds) = get(&e, "/bang-gia?nhom=mau-van&q=don%20sac").await;
    assert!(q_ds.contains("data-total=\"833\""), "'don sac' phải trả đủ 833 mã đơn sắc");
    assert!(q_ds.contains("id=\"iac-101sh\""));
    assert!(q_ds.contains("id=\"iac-parc01\""));

    // Tìm đa từ khác trường: "an cuong 388" dùng fallback đa từ AND → khớp ac-388ev!
    let (_, _, q_multi) = get(&e, "/bang-gia?nhom=mau-van&q=an%20cuong%20388").await;
    assert!(q_multi.contains("data-total=\"3\""), "'an cuong 388' phải trả đúng 3 mã");
    assert!(q_multi.contains("id=\"iac-388ev\""), "tìm lai 'an cuong 388' phải khớp ac-388ev");

    // Tìm không có kết quả → hộp trống + liên kết Xem tất cả
    let (_, _, q_zero) = get(&e, "/bang-gia?nhom=mau-van&q=khong-ton-tai-xyz999").await;
    assert_eq!(count_substr(&q_zero, "<tr class=\"xl-row"), 0);
    assert!(q_zero.contains("Xem tất cả"));

    // Kết hợp đa bộ lọc + kiểm tra giữ nguyên query trên liên kết phân trang & form tìm kiếm
    let (_, _, combo) = get(
        &e,
        &format!("/bang-gia?nhom=mau-van&hang={}&bm=melamine&van=go&p=2", enc("An Cường")),
    )
    .await;
    assert!(combo.contains("data-total=\"206\" data-page=\"2\" data-pages=\"5\""));
    assert_eq!(count_substr(&combo, "<tr class=\"xl-row"), 50);
    assert!(combo.contains("bm=melamine&amp;van=go&amp;p=3") || combo.contains("bm=melamine&van=go&p=3"));
    assert!(combo.contains("name=\"bm\" value=\"melamine\""));
    assert!(combo.contains("name=\"van\" value=\"go\""));
}

#[tokio::test]
async fn pricebook_add_color_sel_pinning_workshop_filter_and_xss_escaping() {
    let e = env("pb-add-xss");

    // Thêm mã màu ở URL sạch (luồng mặc định của app.js): mã mới hiện ngay ở dòng đầu
    let (s, _, html_added) = send(&e, "/bang-gia?nhom=mau-van", "act", "add:color", "").await;
    assert_eq!(s, StatusCode::OK);
    assert_no_inline_style(&html_added, "add:color");
    assert!(html_added.contains("MS mới"));
    assert_eq!(count_substr(&html_added, "<tr class=\"xl-row"), 50);

    let new_id = e.store().library().unwrap().book.colors[0].id.clone();

    // Cơ chế ghim g.sel ở library.rs: dù đang ở trang 2, lọc hãng khác, hoặc tìm 0 kết quả vẫn thấy mã g.sel và <= 50 dòng
    let (sp2, _, pinned_p2) = get(&e, &format!("/bang-gia?nhom=mau-van&p=2&sel={new_id}")).await;
    assert_eq!(sp2, StatusCode::OK);
    assert!(pinned_p2.contains(&format!("id=\"i{new_id}\"")));
    assert!(count_substr(&pinned_p2, "<tr class=\"xl-row") <= 50);

    let (sf, _, pinned_filt) = get(
        &e,
        &format!("/bang-gia?nhom=mau-van&hang=Minh%20Long&bm=acrylic&van=kl&sel={new_id}"),
    )
    .await;
    assert_eq!(sf, StatusCode::OK);
    assert!(pinned_filt.contains(&format!("id=\"i{new_id}\"")));
    assert!(count_substr(&pinned_filt, "<tr class=\"xl-row") <= 50);

    let (sz, _, pinned_zero) =
        get(&e, &format!("/bang-gia?nhom=mau-van&q=khongcokhop999&sel={new_id}")).await;
    assert_eq!(sz, StatusCode::OK);
    assert!(pinned_zero.contains(&format!("id=\"i{new_id}\"")));
    assert_eq!(count_substr(&pinned_zero, "<tr class=\"xl-row"), 1);

    // Chống XSS trên mã màu xưởng tự nhập và kiểm tra bộ lọc Xưởng + Có giá riêng (gia=1)
    let xss_sku = "<img src=x onerror=alert(1)>";
    let xss_name = "<script>alert('xss')</script> & \"quote\"";
    let (s1, _, _) = send(&e, "/bang-gia?nhom=mau-van", "set", &format!("color.{new_id}.sku"), xss_sku).await;
    assert_eq!(s1, StatusCode::OK);
    let (s2, _, _) = send(&e, "/bang-gia?nhom=mau-van", "set", &format!("color.{new_id}.name"), xss_name).await;
    assert_eq!(s2, StatusCode::OK);
    let (s3, _, _) = send(&e, "/bang-gia?nhom=mau-van", "set", &format!("color.{new_id}.brand"), "Xưởng").await;
    assert_eq!(s3, StatusCode::OK);

    let (_, _, xuong_html) = get(&e, &format!("/bang-gia?nhom=mau-van&hang={}", enc("Xưởng"))).await;
    assert_no_inline_style(&xuong_html, "hang=Xuong");
    assert!(xuong_html.contains("&lt;script&gt;alert"));
    assert!(xuong_html.contains("&lt;img src=x"));
    assert!(!xuong_html.contains("<script>alert"));
    assert!(!xuong_html.contains("<img src=x onerror="));

    // Mã xưởng tự thêm (dù price = 0) vẫn xuất hiện trong gia=1 cùng 6 mã nổi bật
    let (_, _, gia_html) = get(&e, "/bang-gia?nhom=mau-van&gia=1").await;
    assert!(gia_html.contains(&format!("id=\"i{new_id}\"")));
    assert_eq!(count_substr(&gia_html, "<tr class=\"xl-row"), 7);

    // Gán mã XSS đó vào báo giá → HTML /bao-gia/1?sel=2 phải escape tuyệt đối
    let (sn, _, _) = send(&e, "/", "act", "new", "").await;
    assert_eq!(sn, StatusCode::OK);
    let (sa, _, _) = send(&e, "/bao-gia/1", "act", "add:1:tu-ao", "").await;
    assert_eq!(sa, StatusCode::OK);
    let (sc, _, q_html) = send(&e, "/bao-gia/1?sel=2", "set", "item.2.color0", &new_id).await;
    assert_eq!(sc, StatusCode::OK);
    assert_no_inline_style(&q_html, "quote xss color");
    assert!(q_html.contains("&lt;script&gt;alert"));
    assert!(!q_html.contains("<script>alert"));
    assert!(!q_html.contains("<img src=x onerror="));
}

#[tokio::test]
async fn quote_bom_color_trigger_replaces_giant_select_and_handles_legacy_acrylic_empty_and_locked() {
    let e = env("q-bom");
    let (sn, _, _) = send(&e, "/", "act", "new", "").await;
    assert_eq!(sn, StatusCode::OK);
    let (sa, _, _) = send(&e, "/bao-gia/1", "act", "add:1:tu-ao", "").await;
    assert_eq!(sa, StatusCode::OK);

    // Mở ngăn kéo BOM: không còn <select> 3.243 mã, thay bằng trigger + input hidden
    let (s, _, html) = get(&e, "/bao-gia/1?sel=2").await;
    assert_eq!(s, StatusCode::OK);
    assert_no_inline_style(&html, "/bao-gia/1?sel=2");
    assert!(count_substr(&html, "<option") < 500, "quá nhiều <option> trong /bao-gia: {}", count_substr(&html, "<option"));
    let mat_pane = html
        .split("id=\"bom-p-vatlieu\"")
        .nth(1)
        .and_then(|rest| rest.split("id=\"bom-p-cautao\"").next())
        .expect("thiếu #bom-p-vatlieu");
    assert!(count_substr(mat_pane, "<option") < 150, "quá nhiều <option> trong #bom-p-vatlieu: {}", count_substr(mat_pane, "<option"));
    assert!(!html.contains("<select id=\"item.2.color0\""));
    assert!(!html.contains("<select id=\"item.2.color1\""));
    assert!(html.contains("type=\"hidden\" id=\"item.2.color0\" data-k=\"item.2.color0\""));
    assert!(html.contains("type=\"hidden\" id=\"item.2.color1\" data-k=\"item.2.color1\""));
    assert!(html.contains("data-cp-open=\"item.2.color0\""));
    assert!(html.contains("data-cp-open=\"item.2.color1\""));
    assert!(html.contains("aria-haspopup=\"dialog\""));
    assert!(html.contains("Theo ván mặc định"));

    // Chọn Acrylic PARC 01 → cập nhật trigger + đồng bộ ván Acrylic, vẫn không phình DOM
    let (s_acr, _, acr_html) = send(&e, "/bao-gia/1?sel=2", "set", "item.2.color0", "ac-parc01").await;
    assert_eq!(s_acr, StatusCode::OK);
    assert_no_inline_style(&acr_html, "ac-parc01");
    assert!(acr_html.contains("PARC 01") && acr_html.contains("Acrylic"));
    assert!(acr_html.contains("class=\"sbadge surf-acrylic\""));
    assert!(acr_html.contains("data-k=\"item.2.color0\" value=\"ac-parc01\""));
    assert!(count_substr(&acr_html, "<option") < 500);

    // Chọn mã vân ac-388ev → hiển thị ảnh WebP lazy trên trigger
    let (s_wood, _, wood_html) = send(&e, "/bao-gia/1?sel=2", "set", "item.2.color0", "ac-388ev").await;
    assert_eq!(s_wood, StatusCode::OK);
    assert!(wood_html.contains("MS 388 EV"));
    assert!(wood_html.contains("src=\"/static/tex/8b58d7596b88c631.webp\""));

    // Xoá về mặc định ""
    let (s_clr, _, clr_html) = send(&e, "/bao-gia/1?sel=2", "set", "item.2.color0", "").await;
    assert_eq!(s_clr, StatusCode::OK);
    assert!(clr_html.contains("data-k=\"item.2.color0\" value=\"\""));
    assert!(clr_html.contains("Theo ván mặc định"));

    // Báo giá lưu từ bản v12 với mã cũ ["soi", "trang"] → tự ánh xạ sang MS 388 EV & MS 101 SH, không báo mất màu
    let st = e.store();
    let mut q = st.load(1).unwrap().unwrap();
    q.sections[0].items[0].colors = ["soi".into(), "trang".into()];
    st.save(&q).unwrap();

    let (s_leg, _, leg_html) = get(&e, "/bao-gia/1?sel=2").await;
    assert_eq!(s_leg, StatusCode::OK);
    assert_no_inline_style(&leg_html, "legacy quote colors");
    assert!(leg_html.contains("MS 388 EV"), "mã cũ 'soi' phải hiển thị MS 388 EV");
    assert!(leg_html.contains("MS 101 SH"), "mã cũ 'trang' phải hiển thị MS 101 SH");
    assert!(leg_html.contains("src=\"/static/tex/8b58d7596b88c631.webp\""));
    assert!(leg_html.contains("data-k=\"item.2.color0\" value=\"ac-388ev\""));
    assert!(leg_html.contains("data-k=\"item.2.color1\" value=\"ac-101sh\""));
    assert!(!leg_html.contains("không còn trong bảng giá"), "báo giá mã cũ không được báo mất màu");

    // Khoá báo giá (status=gui) → nút trigger disabled và POST sửa màu trả 422
    let (s_lock, _, _) = send(&e, "/bao-gia/1", "set", "status", "gui").await;
    assert_eq!(s_lock, StatusCode::OK);
    let (s_lget, _, locked_html) = get(&e, "/bao-gia/1?sel=2").await;
    assert_eq!(s_lget, StatusCode::OK);
    assert!(locked_html.contains("<fieldset class=\"plain\" disabled>"));
    assert!(locked_html.contains("class=\"cp-trigger\" type=\"button\" disabled data-cp-open=\"item.2.color0\""));

    let (s_rej, _, _) = send(&e, "/bao-gia/1?sel=2", "set", "item.2.color0", "ac-440rl").await;
    assert_eq!(s_rej, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn quote_bom_unknown_color_rejected_422_and_orphaned_color_safe_fallback() {
    let e = env("q-unk");
    let (sn, _, _) = send(&e, "/", "act", "new", "").await;
    assert_eq!(sn, StatusCode::OK);
    let (sa, _, _) = send(&e, "/bao-gia/1", "act", "add:1:tu-ao", "").await;
    assert_eq!(sa, StatusCode::OK);

    // POST mã không tồn tại phải trả 422
    let (s_bad, _, _) = send(&e, "/bao-gia/1?sel=2", "set", "item.2.color0", "khong-ton-tai-999").await;
    assert_eq!(s_bad, StatusCode::UNPROCESSABLE_ENTITY);

    // Báo giá đã lưu chứa mã bị xoá/lạ trong DB vẫn mở 200 OK và báo cảnh báo an toàn (escaped)
    let st = e.store();
    let mut q = st.load(1).unwrap().unwrap();
    q.sections[0].items[0].colors[0] = "deleted-<script>-99".into();
    st.save(&q).unwrap();

    let (s_get, _, html) = get(&e, "/bao-gia/1?sel=2").await;
    assert_eq!(s_get, StatusCode::OK);
    assert_no_inline_style(&html, "orphaned color");
    assert!(html.contains("không còn trong bảng giá"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(!html.contains("<script>-99"));
}

#[tokio::test]
async fn bulk_color_percent_boundaries_and_pricebook_edit_bumps_api_colors_etag() {
    let e = env("pb-bulk");

    for bad in ["0", "-95", "600"] {
        let (s, _, _) = send(&e, "/bang-gia?nhom=mau-van", "act", &format!("bulk:color:{bad}"), "").await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "bulk:color:{bad} phải trả 422");
    }

    let (s1, h1, _) = get(&e, "/api/colors").await;
    assert_eq!(s1, StatusCode::OK);
    let etag1 = h1.get("etag").unwrap().to_str().unwrap().to_string();

    let (sb, _, _) = send(&e, "/bang-gia?nhom=mau-van", "act", "bulk:color:10", "").await;
    assert_eq!(sb, StatusCode::OK);

    let lib = e.store().library().unwrap();
    let c388 = lib.book.color("ac-388ev").unwrap();
    assert_eq!(c388.price, 814_000, "740.000 + 10% = 814.000");
    let zero_unpriced = lib.book.colors.iter().filter(|c| c.price == 0).count();
    assert_eq!(zero_unpriced, 3237, "các mã chưa có giá riêng (0 đ) phải giữ nguyên 0 đ");

    let (s2, h2, _) = get(&e, "/api/colors").await;
    assert_eq!(s2, StatusCode::OK);
    let etag2 = h2.get("etag").unwrap().to_str().unwrap().to_string();
    assert_ne!(etag1, etag2, "sửa giá trong bảng giá phải tăng ETag của /api/colors");
}

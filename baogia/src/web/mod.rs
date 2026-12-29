//! Máy chủ web cục bộ: định tuyến, bảo vệ truy cập, xử lý thao tác.

mod design;
mod drawings;
mod editor;
mod icons;
mod library;
mod print;
mod production;
mod settings;
mod ui;
mod updates;
pub use editor::roman;
pub use updates::watch;

use crate::{calc::calc_quote, edit, model::*, store::Store, update::Updater, xlsx};
use axum::{
    Form, Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::Html;
use serde::Deserialize;
use std::{
    collections::HashSet,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, OnceLock},
};

pub struct App {
    store: Mutex<Store>,
    sessions: Mutex<HashSet<String>>,
    dir: PathBuf,
    lan_urls: Vec<String>,
    pub updater: Updater,
    /// Cửa sổ ứng dụng; trống khi chỉ chạy máy chủ.
    pub shell: OnceLock<Shell>,
}

/// Những việc máy chủ nhờ cửa sổ ứng dụng làm.
pub struct Shell {
    /// Đưa cửa sổ đang mở ra trước mặt.
    pub show: Box<dyn Fn() + Send + Sync>,
    /// Đóng phần mềm rồi chạy tệp cài. Trống khi bản đang chạy không phải bản cài bằng MSI.
    pub install: Option<Box<dyn Fn(PathBuf) + Send + Sync>>,
}

impl App {
    pub fn new(store: Store, dir: PathBuf, lan_urls: Vec<String>) -> Arc<Self> {
        let updater = Updater::new(dir.join("cap-nhat"));
        Arc::new(App { store: Mutex::new(store), sessions: Mutex::default(), dir, lan_urls, updater, shell: OnceLock::new() })
    }
    fn store(&self) -> MutexGuard<'_, Store> {
        // Một yêu cầu lỗi không được làm chết cả phần mềm; SQLite tự bảo toàn dữ liệu.
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub type S = State<Arc<App>>;

/// Lỗi trả về cho giao diện dưới dạng câu tiếng Việt.
pub enum Err {
    /// Người dùng nhập sai hoặc thao tác không hợp lệ.
    User(String),
    NotFound,
    Internal(anyhow::Error),
}
impl From<String> for Err {
    fn from(s: String) -> Self {
        Err::User(s)
    }
}
impl From<anyhow::Error> for Err {
    fn from(e: anyhow::Error) -> Self {
        Err::Internal(e)
    }
}
impl From<rust_xlsxwriter::XlsxError> for Err {
    fn from(e: rust_xlsxwriter::XlsxError) -> Self {
        Err::Internal(e.into())
    }
}
impl IntoResponse for Err {
    fn into_response(self) -> Response {
        match self {
            Err::User(s) => (StatusCode::UNPROCESSABLE_ENTITY, s).into_response(),
            Err::NotFound => (StatusCode::NOT_FOUND, "Không tìm thấy trang này.").into_response(),
            Err::Internal(e) => {
                crate::log::write(&format!("Lỗi: {e:#}"));
                (StatusCode::INTERNAL_SERVER_ERROR, format!("Phần mềm gặp lỗi, thay đổi vừa rồi chưa được lưu: {e:#}")).into_response()
            }
        }
    }
}
pub type Res<T = Response> = Result<T, Err>;

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/", get(home).post(home_act))
        .route("/bao-gia/{id}", get(quote_page).post(quote_edit))
        .route("/bao-gia/{id}/in", get(quote_print))
        .route("/bao-gia/{id}/excel", get(quote_xlsx))
        .route("/bao-gia/{id}/san-xuat", get(production_page))
        .route("/bao-gia/{id}/san-xuat/excel", get(production_xlsx))
        .route("/bao-gia/{id}/ban-ve", get(drawings_page))
        .route("/bao-gia/{id}/tem", get(labels_page))
        .route("/thiet-ke", get(design::index).post(design::index_act))
        .route("/thiet-ke/hinh", post(design::shapes))
        .route("/thiet-ke/khep", post(design::close_survey))
        .route("/thiet-ke/mau", post(design::keep))
        .route("/thiet-ke/combo", post(design::keep_combo))
        .route("/thiet-ke/combo/xoa", post(design::del_combo))
        .route("/thiet-ke/{id}", get(design::editor).put(design::save).layer(DefaultBodyLimit::max(16 * 1024 * 1024)))
        .route("/thiet-ke/{id}/du-lieu", get(design::data))
        .route("/thiet-ke/{id}/xem-dong-bo", get(design::sync_preview))
        .route("/thiet-ke/{id}/bao-gia", post(design::to_quote))
        .route("/thiet-ke/{id}/vat-tu", get(design::materials))
        .route("/thiet-ke/{id}/vat-tu/excel", get(design::materials_xlsx))
        .route("/thiet-ke/{id}/ban-ve", get(design::drawings_page))
        .route("/thiet-ke/{id}/tem", get(design::labels_page))
        .route("/thiet-ke/{id}/render", get(design::render_list).post(design::render_run).layer(DefaultBodyLimit::max(32 * 1024 * 1024)))
        .route("/thiet-ke/{id}/render/{rid}", get(design::render_image))
        .route("/thiet-ke/{id}/render/{rid}/xoa", post(design::render_delete))
        .route("/bang-gia", get(library_page).post(library_edit))
        .route("/cai-dat", get(settings_page).post(settings_edit))
        .route("/cai-dat/mang", post(settings_lan))
        .route("/cai-dat/ai", post(settings_ai))
        .route("/cai-dat/ai-test", post(settings_ai_test))
        .route("/sao-luu", get(backup))
        .route("/phuc-hoi", post(restore).layer(DefaultBodyLimit::max(512 * 1024 * 1024)))
        .route("/dang-nhap", get(|| async { settings::login(false) }).post(login))
        .route("/phien-ban", get(updates::version))
        .route("/cua-so", post(updates::window))
        .route("/cap-nhat", get(updates::status).post(updates::act))
        .route("/static/{file}", get(asset))
        .layer(middleware::from_fn_with_state(app.clone(), guard))
        .with_state(app)
}

async fn asset(Path(file): Path<String>) -> Response {
    let (mime, body): (_, &'static [u8]) = match file.as_str() {
        "app.css" => ("text/css; charset=utf-8", include_bytes!("../../static/app.css")),
        "app.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/app.js")),
        "early.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/early.js")),
        "design.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/design.js")),
        "cabin.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/cabin.js")),
        "craft.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/craft.js")),
        "panel.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/panel.js")),
        "texture.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/texture.js")),
        "menu.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/menu.js")),
        "drawing.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/drawing.js")),
        "elevation.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/elevation.js")),
        "plan.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/plan.js")),
        "view3d.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/view3d.js")),
        "geom.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/geom.js")),
        "camera_director.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/camera_director.js")),
        "camera_pad.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/camera_pad.js")),
        "render_ai.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/render_ai.js")),
        "design.css" => ("text/css; charset=utf-8", include_bytes!("../../static/design.css")),
        "three.js" => ("text/javascript; charset=utf-8", include_bytes!("../../static/three.js")),
        "favicon.svg" => ("image/svg+xml", include_bytes!("../../static/favicon.svg")),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, "no-cache")], body).into_response()
}

/// Tên máy trong thanh địa chỉ phải là IP, localhost hoặc tên máy nội bộ. Chặn
/// trang web lạ trỏ tên miền của họ vào máy này (DNS rebinding).
fn local_host(host: &str) -> bool {
    let name = match host.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    };
    !name.is_empty() && (name.parse::<IpAddr>().is_ok() || !name.contains('.') || name.ends_with(".local"))
}

fn session_of(h: &HeaderMap) -> Option<&str> {
    h.get(header::COOKIE)?.to_str().ok()?.split(';').find_map(|c| c.trim().strip_prefix("phien="))
}

async fn guard(State(app): S, ConnectInfo(peer): ConnectInfo<SocketAddr>, req: Request, next: Next) -> Response {
    let h = req.headers();
    let host = h.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    if !local_host(host) {
        return (StatusCode::FORBIDDEN, "Địa chỉ truy cập không hợp lệ.").into_response();
    }
    if req.method() != Method::GET && req.method() != Method::HEAD {
        let same = match h.get(header::ORIGIN) {
            Some(o) => o.to_str().is_ok_and(|o| o == format!("http://{host}")),
            None => h.get("sec-fetch-site").is_none_or(|v| v == "same-origin"),
        };
        if !same {
            return (StatusCode::FORBIDDEN, "Yêu cầu đến từ trang khác nên bị từ chối.").into_response();
        }
    }
    let path = req.uri().path();
    let open = path == "/dang-nhap" || path.starts_with("/static/");
    if !peer.ip().to_canonical().is_loopback() && !open {
        let ok = session_of(h).is_some_and(|s| app.sessions.lock().is_ok_and(|x| x.contains(s)));
        if !ok {
            return if req.method() == Method::GET { Redirect::to("/dang-nhap").into_response() } else { (StatusCode::UNAUTHORIZED, "Phiên đăng nhập đã hết, hãy tải lại trang.").into_response() };
        }
    }
    let is_static = path.starts_with("/static/");
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'self'; style-src 'self'; img-src 'self' blob: data:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    if !is_static {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    res
}

#[derive(Deserialize)]
struct Login {
    password: String,
}

async fn login(State(app): S, Form(f): Form<Login>) -> Res {
    let hash = app.store().settings()?.password_hash;
    let ok = tokio::task::spawn_blocking(move || check_password(&f.password, &hash)).await.unwrap_or(false);
    if !ok {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        return Ok((StatusCode::UNAUTHORIZED, settings::login(true)).into_response());
    }
    let mut raw = [0u8; 32];
    getrandom::fill(&mut raw).map_err(|e| anyhow::anyhow!("không tạo được phiên: {e}"))?;
    let token: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    app.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(token.clone());
    Ok(([(header::SET_COOKIE, format!("phien={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=2592000"))], Redirect::to("/")).into_response())
}

pub fn hash_password(p: &str) -> anyhow::Result<String> {
    use argon2::password_hash::PasswordHasher;
    argon2::Argon2::default().hash_password(p.as_bytes()).map(|h| h.to_string()).map_err(|e| anyhow::anyhow!("không mã hoá được mật khẩu: {e}"))
}

fn check_password(p: &str, hash: &str) -> bool {
    use argon2::password_hash::{PasswordVerifier, phc::PasswordHash};
    PasswordHash::new(hash).is_ok_and(|h| argon2::Argon2::default().verify_password(p.as_bytes(), &h).is_ok())
}

/// Báo cho giao diện chuyển sang trang khác.
fn goto(url: String) -> Response {
    ([("x-goto", url)], "").into_response()
}

#[derive(Deserialize, Default)]
pub struct Edit {
    #[serde(default)]
    op: String,
    #[serde(default)]
    k: String,
    #[serde(default)]
    v: String,
}

#[derive(Deserialize)]
struct Filter {
    #[serde(default)]
    q: String,
    #[serde(default)]
    tt: String,
}

fn home_view(app: &App, f: &Filter) -> Res<Html> {
    let trash = f.tt == "rac";
    let status = Status::from_code(&f.tt).ok();
    let store = app.store();
    let summary = store.status_summary()?;
    let rows = store.list(&f.q, status, trash)?;
    Ok(editor::list(&rows, &summary, &f.q, status, trash))
}

async fn home(State(app): S, Query(f): Query<Filter>) -> Res<Html> {
    home_view(&app, &f)
}

async fn home_act(State(app): S, Query(f): Query<Filter>, Form(e): Form<Edit>) -> Res {
    let id = |s: &str| s.parse::<i64>().map_err(|_| Err::NotFound);
    match e.k.split(':').collect::<Vec<_>>().as_slice() {
        ["new"] => return Ok(goto(format!("/bao-gia/{}", app.store().create()?))),
        ["trash", i] => app.store().set_deleted(id(i)?, true)?,
        ["restore", i] => app.store().set_deleted(id(i)?, false)?,
        _ => return Err(Err::User("Lệnh không xác định".into())),
    }
    Ok(home_view(&app, &f)?.into_response())
}

#[derive(Deserialize)]
struct Sel {
    sel: Option<u32>,
}

fn load(s: &Store, id: i64) -> Res<Quote> {
    s.load(id)?.ok_or(Err::NotFound)
}

/// Hợp nhất các vật tư, mã màu, phụ kiện liên kết mới từ bảng giá vào bản chụp của báo giá mà không ghi đè giá cũ.
fn prepare_quote_book(q: &mut Quote, lib: &Library) {
    q.book.merge_missing(&lib.book);
}

fn quote_view(s: &Store, q: &Quote, open: Option<u32>) -> Res<Html> {
    let (lib, set, customers) = (s.library()?, s.settings()?, s.customers()?);
    let c = calc_quote(q);
    let design_stale = if q.status == Status::Draft
        && let Some(did) = q.design
        && let Some((d, _)) = s.design(did)?
    {
        let mut next = q.clone();
        crate::design::apply(&d, &lib, &mut next).ok().filter(crate::design::Changes::any).map(|ch| (did, ch))
    } else {
        None
    };
    let pieces: i64 = q
        .items()
        .map(|i| c.items[&i.id].exploded.as_ref().map_or(0, |x| x.parts.iter().map(|p| p.qty).sum::<i64>() * i.count))
        .sum();
    let sheet_compare = if pieces > 0 && pieces <= 500 {
        Some(crate::production::plan(q, &c).board_cost_compare(&q.book.rates))
    } else {
        None
    };
    Ok(editor::editor(&editor::Ctx { q, c: &c, lib: &lib, set: &set, customers: &customers, open, design_stale, sheet_compare }))
}

async fn quote_page(State(app): S, Path(id): Path<i64>, Query(s): Query<Sel>) -> Res<Html> {
    let store = app.store();
    let mut q = load(&store, id)?;
    let lib = store.library()?;
    // Để vật tư mới thêm vào bảng giá cũng chọn được trong báo giá cũ.
    prepare_quote_book(&mut q, &lib);
    quote_view(&store, &q, s.sel)
}

async fn quote_edit(State(app): S, Path(id): Path<i64>, Query(s): Query<Sel>, Form(e): Form<Edit>) -> Res {
    let store = app.store();
    let mut q = load(&store, id)?;
    let mut lib = store.library()?;
    let mut open = s.sel;
    match (e.op.as_str(), e.k.as_str()) {
        ("act", "revise") => return Ok(goto(format!("/bao-gia/{}", store.revise(&q)?))),
        ("act", "copy") => return Ok(goto(format!("/bao-gia/{}", store.duplicate(&q)?))),
        ("set", "status") => q.status = Status::from_code(&e.v)?,
        _ if q.status != Status::Draft => return Err(Err::User(format!("Báo giá đang khoá vì “{}”. Chuyển về “Đang soạn” để sửa.", q.status.label()))),
        ("act", "sync3d") => {
            let did = q.design.ok_or_else(|| Err::User("Báo giá này không gắn với bản vẽ 3D nào.".into()))?;
            let (d, _) = store.design(did)?.ok_or_else(|| Err::User("Không tìm thấy bản vẽ 3D đi kèm.".into()))?;
            prepare_quote_book(&mut q, &lib);
            crate::design::apply(&d, &lib, &mut q)?;
        }
        ("set", k) => {
            prepare_quote_book(&mut q, &lib);
            edit::set_quote(&mut q, k, &e.v)?;
            if k == "customer.name" {
                fill_customer(&store, &mut q)?;
            }
        }
        ("act", a) => {
            prepare_quote_book(&mut q, &lib);
            let before = lib.clone();
            open = edit::act_quote(&mut q, &mut lib, a)?.or(open);
            if lib != before {
                store.save_library(&lib)?;
            }
        }
        _ => return Err(Err::User("Yêu cầu không hợp lệ".into())),
    }
    store.save(&q)?;
    let mut res = quote_view(&store, &q, open)?.into_response();
    if open != s.sel
        && let Some(v) = open.and_then(|o| HeaderValue::from_str(&o.to_string()).ok())
    {
        res.headers_mut().insert("x-sel", v);
    }
    Ok(res)
}

/// Khách cũ: điền sẵn các ô còn trống.
fn fill_customer(s: &Store, q: &mut Quote) -> Res<()> {
    if let Some(old) = s.customers()?.into_iter().find(|c| !c.name.is_empty() && c.name == q.customer.name) {
        let u = &mut q.customer;
        for (cur, was) in [(&mut u.phone, old.phone), (&mut u.email, old.email), (&mut u.address, old.address), (&mut u.tax_code, old.tax_code)] {
            if cur.is_empty() {
                *cur = was;
            }
        }
    }
    Ok(())
}

async fn quote_print(State(app): S, Path(id): Path<i64>) -> Res<Html> {
    let store = app.store();
    let mut q = load(&store, id)?;
    prepare_quote_book(&mut q, &store.library()?);
    Ok(print::quote(&q, &calc_quote(&q), &store.settings()?))
}

fn download(name: &str, mime: &'static str, body: Vec<u8>) -> Response {
    let mut res = ([(header::CONTENT_TYPE, mime)], body).into_response();
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{name}\"")) {
        res.headers_mut().insert(header::CONTENT_DISPOSITION, v);
    }
    res
}
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

async fn quote_xlsx(State(app): S, Path(id): Path<i64>) -> Res {
    let store = app.store();
    let mut q = load(&store, id)?;
    prepare_quote_book(&mut q, &store.library()?);
    Ok(download(&format!("Bao-gia-{}.xlsx", q.code()), XLSX, xlsx::quote(&q, &calc_quote(&q), &store.settings()?)?))
}

/// Xếp ván có thể mất vài trăm mili-giây nên chạy ngoài luồng phục vụ chính.
async fn plan(app: &App, id: i64) -> Res<(Quote, crate::production::Production)> {
    let q = {
        let s = app.store();
        let mut q = load(&s, id)?;
        prepare_quote_book(&mut q, &s.library()?);
        q
    };
    tokio::task::spawn_blocking(move || {
        let p = crate::production::plan(&q, &calc_quote(&q));
        (q, p)
    })
    .await
    .map_err(|e| Err::Internal(e.into()))
}

async fn production_page(State(app): S, Path(id): Path<i64>) -> Res<Html> {
    let (q, p) = plan(&app, id).await?;
    Ok(production::page_of(&q, &p))
}

async fn drawings_page(State(app): S, Path(id): Path<i64>, Query(only): Query<drawings::Only>) -> Res<Html> {
    let (q, p) = plan(&app, id).await?;
    Ok(drawings::page_of(&q, &p, &only))
}

async fn labels_page(State(app): S, Path(id): Path<i64>, Query(only): Query<drawings::Only>) -> Res<Html> {
    let (q, p) = plan(&app, id).await?;
    Ok(drawings::labels(&q, &p, &only))
}

async fn production_xlsx(State(app): S, Path(id): Path<i64>) -> Res {
    let (q, p) = plan(&app, id).await?;
    Ok(download(&format!("Vat-tu-{}.xlsx", q.code()), XLSX, xlsx::production(&q, &p)?))
}

#[derive(Deserialize)]
pub struct Group {
    /// Mục đang xem: ván, nẹp, sản phẩm…
    #[serde(default)]
    pub nhom: String,
    /// Loại sản phẩm (Tủ bếp, Phòng ngủ…), từ khoá tìm và dòng đang mở để sửa.
    #[serde(default)]
    pub loai: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub sel: String,
}

fn count_stale_drafts(store: &Store, lib: &Library) -> Res<usize> {
    let drafts = store.draft_quotes()?;
    Ok(drafts
        .iter()
        .filter(|q| q.book.diff_against(&lib.book).any() || !edit::changed_manual_items(q, lib).is_empty())
        .count())
}

async fn library_page(State(app): S, Query(g): Query<Group>) -> Res<Html> {
    let store = app.store();
    let l = store.library()?;
    let stale = count_stale_drafts(&store, &l)?;
    Ok(library::library(&l, tab(&g.nhom), &g, stale))
}

fn tab(s: &str) -> &str {
    if ["van", "mau-van", "nep", "phu-kien", "dinh-muc", "kieu-canh", "anh-xa", "loi-nhuan", "lien-ket"].contains(&s) { s } else { "san-pham" }
}

async fn library_edit(State(app): S, Query(mut g): Query<Group>, Form(e): Form<Edit>) -> Res {
    let store = app.store();
    let mut l = store.library()?;
    match (e.op.as_str(), e.k.as_str()) {
        ("act", "sync-drafts:materials" | "sync-drafts:all") => {
            let all = e.k.ends_with(":all");
            for mut q in store.draft_quotes()? {
                if q.status != Status::Draft {
                    continue;
                }
                let need = if all {
                    q.book.diff_against(&l.book).any() || !edit::changed_manual_items(&q, &l).is_empty()
                } else {
                    q.book.diff_against(&l.book).has_material_changes()
                };
                if need {
                    edit::sync_quote_from_library(&mut q, &l, all);
                    store.save(&q)?;
                }
            }
        }
        ("act", k) => {
            edit::act_library(&mut l, k)?;
            store.save_library(&l)?;
        }
        _ => {
            edit::set_library(&mut l, &e.k, &e.v)?;
            store.save_library(&l)?;
        }
    }
    // Sản phẩm mới mở sẵn để điền tên, giá.
    let new = l.products.last().filter(|_| e.op == "act" && e.k == "add:prod").map(|p| p.id.clone());
    if let Some(id) = &new {
        g.sel = id.clone();
    }
    let stale = count_stale_drafts(&store, &l)?;
    let page = library::library(&l, tab(&g.nhom), &g, stale);
    Ok(match new {
        Some(id) => ([("x-sel", id)], page).into_response(),
        None => page.into_response(),
    })
}

#[derive(Deserialize, Default)]
struct SetTab {
    #[serde(default)]
    muc: String,
}

fn settings_view(app: &App, s: &Settings, lib: &Library, tab: &str, peer: SocketAddr) -> Html {
    settings::settings(s, lib, tab, &app.dir.display().to_string(), peer.ip().to_canonical().is_loopback(), &app.lan_urls)
}

async fn settings_page(State(app): S, Query(t): Query<SetTab>, ConnectInfo(peer): ConnectInfo<SocketAddr>) -> Res<Html> {
    let store = app.store();
    let (s, lib) = (store.settings()?, store.library()?);
    drop(store);
    Ok(settings_view(&app, &s, &lib, &t.muc, peer))
}

async fn settings_edit(State(app): S, Query(t): Query<SetTab>, ConnectInfo(peer): ConnectInfo<SocketAddr>, Form(e): Form<Edit>) -> Res<Html> {
    let store = app.store();
    let mut s = store.settings()?;
    let mut lib = store.library()?;
    match (e.op.as_str(), e.k.split(':').collect::<Vec<_>>().as_slice()) {
        ("act", ["payadd"]) => {
            s.payments.push(Payment { label: "Đợt thanh toán".into(), pct: Default::default() });
            store.save_settings(&s)?;
        }
        ("act", ["paydel", i]) => {
            if let Some(i) = i.parse().ok().filter(|i: &usize| *i < s.payments.len()) {
                s.payments.remove(i);
            }
            store.save_settings(&s)?;
        }
        ("set", _) if e.k.starts_with("join.") => {
            edit::set_library(&mut lib, &e.k, &e.v)?;
            store.save_library(&lib)?;
        }
        ("set", _) => {
            edit::set_settings(&mut s, &e.k, &e.v)?;
            store.save_settings(&s)?;
        }
        _ => return Err(Err::User("Lệnh không xác định".into())),
    }
    drop(store);
    Ok(settings_view(&app, &s, &lib, &t.muc, peer))
}

#[derive(Deserialize)]
struct Lan {
    lan: String,
    #[serde(default)]
    password: String,
}

fn only_local(peer: SocketAddr) -> Res<()> {
    if peer.ip().to_canonical().is_loopback() { Ok(()) } else { Err(Err::User("Chỉ làm được trên máy đang chạy phần mềm.".into())) }
}

async fn settings_lan(State(app): S, ConnectInfo(peer): ConnectInfo<SocketAddr>, Form(f): Form<Lan>) -> Res<Html> {
    only_local(peer)?;
    let store = app.store();
    let mut s = store.settings()?;
    let lib = store.library()?;
    s.lan = f.lan == "1";
    if s.lan {
        if f.password.chars().count() < 8 {
            return Err(Err::User("Mật khẩu cần ít nhất 8 ký tự".into()));
        }
        s.password_hash = hash_password(&f.password)?;
    }
    store.save_settings(&s)?;
    drop(store);
    // Đổi mật khẩu hoặc tắt: các máy đang đăng nhập phải vào lại.
    app.sessions.lock().unwrap_or_else(|e| e.into_inner()).clear();
    Ok(settings_view(&app, &s, &lib, "he-thong", peer))
}

#[derive(Deserialize)]
struct AiSettingsForm {
    #[serde(default)]
    act: String,
    #[serde(default)]
    api_key: String,
    #[serde(default)]
    resolution: String,
    #[serde(default)]
    output_format: String,
    #[serde(default)]
    model: String,
}

async fn settings_ai(State(app): S, ConnectInfo(peer): ConnectInfo<SocketAddr>, Form(f): Form<AiSettingsForm>) -> Res<Html> {
    only_local(peer)?;
    let store = app.store();
    let mut s = store.settings()?;
    let lib = store.library()?;
    match f.act.as_str() {
        "clear" => {
            s.ai33_api_key.clear();
        }
        _ => {
            if !f.resolution.trim().is_empty() {
                s.ai33_resolution = crate::ai_render::normalize_size(&f.resolution, crate::ai_render::DEFAULT_MODEL).to_string();
            }
            if !f.output_format.trim().is_empty() {
                s.ai33_output_format = crate::ai_render::normalize_output_format(&f.output_format).to_string();
            }
            if !f.api_key.trim().is_empty() {
                s.ai33_api_key = crate::ai_render::validate_api_key(&f.api_key)?;
            }
        }
    }
    store.save_settings(&s)?;
    drop(store);
    Ok(settings_view(&app, &s, &lib, "ai", peer))
}

async fn settings_ai_test(State(app): S, ConnectInfo(peer): ConnectInfo<SocketAddr>, Form(f): Form<AiSettingsForm>) -> Res<axum::Json<serde_json::Value>> {
    only_local(peer)?;
    let (key, model) = {
        let store = app.store();
        let s = store.settings()?;
        let model = crate::ai_render::normalize_model(&f.model).to_string();
        let key = if !f.api_key.trim().is_empty() {
            f.api_key.trim().to_string()
        } else {
            crate::ai_render::resolve_key(&s).0
        };
        (key, model)
    };
    if key.is_empty() {
        return Err(Err::User("Chưa có API Key OpenSpeaker / AI33. Hãy dán khóa vào ô phía trên trước khi kiểm tra.".into()));
    }
    let res = tokio::task::spawn_blocking(move || crate::ai_render::test_key(&key, &model))
        .await
        .map_err(|e| Err::Internal(e.into()))?
        .map_err(Err::User)?;
    let credit_txt = res.credits.map(|c| format!(" · Số dư hiện có: {} credits", fmt_int(c))).unwrap_or_default();
    Ok(axum::Json(serde_json::json!({
        "ok": res.ok,
        "model": res.model,
        "display_name": res.display_name,
        "credits": res.credits,
        "message": format!("Kết nối thành công tới {}{}. Sẵn sàng Render AI!", res.display_name, credit_txt),
    })))
}

fn fmt_int(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

async fn backup(State(app): S) -> Res {
    let tmp = app.dir.join("tai-ve.tmp");
    let store = app.store();
    store.backup_to(&tmp)?;
    let body = std::fs::read(&tmp).map_err(anyhow::Error::from)?;
    let _ = std::fs::remove_file(&tmp);
    Ok(download(&format!("baogia-{}.db", crate::store::today()), "application/octet-stream", body))
}

async fn restore(State(app): S, ConnectInfo(peer): ConnectInfo<SocketAddr>, body: Bytes) -> Res {
    only_local(peer)?;
    app.store().restore(&body).map_err(|e| Err::User(format!("{e:#}")))?;
    Ok(goto("/".into()))
}

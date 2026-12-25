//! Cửa sổ ứng dụng trên Windows. Giao diện do WebView2 (thành phần có sẵn của
//! Windows) vẽ ngay trong cửa sổ này, không mở trình duyệt của người dùng.

use crate::{log, web::{App, Shell}};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};
use tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    platform::{run_return::EventLoopExtRunReturn, windows::IconExtWindows},
    window::{Icon, Window, WindowBuilder, WindowId},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{IDYES, MB_ICONERROR, MB_ICONQUESTION, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_YESNO, MESSAGEBOX_STYLE, MessageBoxW};
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder};

pub const NAME: &str = "Báo giá Châu Giang";
/// Trình cài WebView2 chính thức của Microsoft (Evergreen Bootstrapper).
const WEBVIEW2_SETUP: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
/// Chờ trang lưu nốt thay đổi trước khi đóng.
const FLUSH: &str = "(async () => { let ok = '1'; try { await window.xongViec?.(); } catch { ok = '0'; } window.ipc.postMessage('dong:' + ok); })()";
const FLUSH_WAIT: Duration = Duration::from_secs(6);

fn message(text: &str, style: MESSAGEBOX_STYLE) -> i32 {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, name) = (wide(text), wide(NAME));
    // SAFETY: hai chuỗi UTF-16 kết thúc bằng 0 và sống suốt lời gọi.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), name.as_ptr(), style | MB_SETFOREGROUND) }
}
pub fn error(text: &str) {
    message(text, MB_OK | MB_ICONERROR);
}

/// Thư mục riêng của ứng dụng trong hồ sơ người dùng Windows.
pub fn home() -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").context("Windows không cho biết thư mục dữ liệu của người dùng")?).join("BaoGiaChauGiang"))
}

/// Chạy từ nơi bộ cài MSI đặt vào thì mới tự cập nhật được.
pub fn installed() -> bool {
    let at = |p: &Path| p.canonicalize().ok();
    let want = std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Programs").join("BaoGiaChauGiang"));
    let here = std::env::current_exe().ok().and_then(|p| p.parent().and_then(at));
    here.is_some() && here == want.as_deref().and_then(at)
}

/// Windows 11 và phần lớn Windows 10 có sẵn WebView2; máy thiếu thì xin phép tải về cài.
pub fn ensure_webview() -> Result<()> {
    if wry::webview_version().is_ok() {
        return Ok(());
    }
    let ask = "Máy này thiếu Microsoft Edge WebView2, thành phần Windows dùng để hiển thị phần mềm.\n\nTải và cài từ Microsoft ngay bây giờ? Việc này cần Internet và mất vài phút.";
    if message(ask, MB_YESNO | MB_ICONQUESTION) != IDYES {
        bail!("Phần mềm cần Microsoft Edge WebView2 để hiển thị.");
    }
    let setup = std::env::temp_dir().join(format!("baogia-webview2-{}.exe", std::process::id()));
    crate::update::download(WEBVIEW2_SETUP, &setup, 20 * 1024 * 1024, |_| {}).context("Không tải được WebView2")?;
    let done = Command::new(&setup).args(["/silent", "/install"]).status();
    let _ = std::fs::remove_file(&setup);
    done.context("Không chạy được bộ cài WebView2")?;
    wry::webview_version().map(|_| ()).map_err(|_| anyhow::anyhow!("Cài WebView2 chưa thành công. Hãy cài “WebView2 Runtime” từ trang của Microsoft rồi mở lại phần mềm."))
}

pub enum Msg {
    Show,
    Open(String),
    Title(WindowId, String),
    /// Trang đã lưu xong (hoặc không lưu được) sau khi được yêu cầu đóng.
    Flushed(WindowId, bool),
    Install(PathBuf),
}

/// Vị trí cửa sổ của lần dùng trước, tính bằng điểm ảnh thật.
#[derive(Serialize, Deserialize, Clone, Copy)]
struct Place {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    max: bool,
}

struct Pane {
    // WebView phải được huỷ trước cửa sổ chứa nó.
    view: WebView,
    window: Window,
    main: bool,
    closing: Option<Instant>,
    /// Chỗ đặt gần nhất khi không phóng to.
    place: Option<Place>,
}

struct Desk {
    origin: String,
    home: PathBuf,
    context: WebContext,
    proxy: EventLoopProxy<Msg>,
    panes: HashMap<WindowId, Pane>,
    install: Option<PathBuf>,
}

fn place_of(w: &Window) -> Option<Place> {
    let (p, s) = (w.outer_position().ok()?, w.inner_size());
    (!w.is_maximized() && !w.is_minimized() && s.width > 0).then_some(Place { x: p.x, y: p.y, w: s.width, h: s.height, max: false })
}

impl Desk {
    fn state_file(&self) -> PathBuf {
        self.home.join("cua-so.json")
    }

    fn open(&mut self, target: &EventLoopWindowTarget<Msg>, url: &str, main: bool) -> Result<()> {
        let saved = std::fs::read(self.state_file()).ok().and_then(|b| serde_json::from_slice::<Place>(&b).ok());
        let screen = target.primary_monitor().or_else(|| target.available_monitors().next());
        let area = screen.map_or(PhysicalSize::new(1366, 768), |m| m.size());
        let mut b = WindowBuilder::new().with_title(NAME).with_min_inner_size(tao::dpi::LogicalSize::new(720.0, 480.0)).with_background_color((247, 246, 243, 255));
        if let Ok(i) = Icon::from_resource(1, None) {
            b = b.with_window_icon(Some(i));
        }
        // Màn hình rời đã rút ra thì không mở cửa sổ ngoài tầm nhìn.
        let visible = |p: &Place| {
            target.available_monitors().any(|m| {
                let (o, s) = (m.position(), m.size());
                p.x + 100 < o.x + s.width as i32 && p.x + p.w as i32 > o.x + 100 && p.y >= o.y - 20 && p.y + 40 < o.y + s.height as i32
            })
        };
        b = match saved.filter(visible) {
            Some(p) if main => b.with_inner_size(PhysicalSize::new(p.w, p.h)).with_position(PhysicalPosition::new(p.x, p.y)).with_maximized(p.max),
            _ if main => b.with_inner_size(PhysicalSize::new(area.width * 4 / 5, area.height * 4 / 5)).with_maximized(true),
            _ => b.with_inner_size(PhysicalSize::new((area.width * 3 / 5).max(900), area.height * 4 / 5)),
        };
        let window = b.build(target).context("không tạo được cửa sổ")?;
        let id = window.id();
        let (p1, p2, p3) = (self.proxy.clone(), self.proxy.clone(), self.proxy.clone());
        let (o1, o2) = (self.origin.clone(), self.origin.clone());
        let ours = |url: &str, origin: &str| url.strip_prefix(origin).is_some_and(|r| r.is_empty() || r.starts_with(['/', '?', '#']));
        // Liên kết ra ngoài thuộc về trình duyệt; mọi loại địa chỉ khác bị chặn.
        let outside = |url: &str| {
            if ["https://", "http://", "mailto:", "tel:"].iter().any(|p| url.starts_with(p)) {
                let _ = webbrowser::open(url);
            }
        };
        let view = WebViewBuilder::new_with_web_context(&mut self.context)
            .with_url(url)
            .with_background_color((247, 246, 243, 255))
            .with_hotkeys_zoom(true)
            .with_general_autofill_enabled(false)
            .with_navigation_handler(move |url| {
                let ok = ours(&url, &o1) || url == "about:blank" || url.starts_with(&format!("blob:{o1}/")) || url.starts_with("data:");
                if !ok {
                    outside(&url);
                }
                ok
            })
            .with_new_window_req_handler(move |url, _| {
                if ours(&url, &o2) {
                    let _ = p1.send_event(Msg::Open(url));
                } else {
                    outside(&url);
                }
                NewWindowResponse::Deny
            })
            .with_document_title_changed_handler(move |t| {
                let _ = p2.send_event(Msg::Title(id, t));
            })
            .with_ipc_handler(move |r| {
                if let Some(ok) = r.body().strip_prefix("dong:") {
                    let _ = p3.send_event(Msg::Flushed(id, ok == "1"));
                }
            })
            .build(&window)
            .context("không mở được WebView2")?;
        window.set_focus();
        self.panes.insert(id, Pane { view, window, main, closing: None, place: saved.filter(|_| main) });
        Ok(())
    }

    fn show(&self) {
        if let Some(p) = self.panes.values().find(|p| p.main).or(self.panes.values().next()) {
            p.window.set_minimized(false);
            p.window.set_focus();
        }
    }

    /// Xin trang lưu nốt; cửa sổ chỉ đóng khi trang trả lời hoặc hết giờ chờ.
    fn ask_close(&mut self, id: WindowId) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        if p.closing.is_some() {
            return;
        }
        p.closing = Some(Instant::now() + FLUSH_WAIT);
        if p.view.evaluate_script(FLUSH).is_err() {
            self.close(id);
        }
    }

    fn close(&mut self, id: WindowId) {
        let Some(p) = self.panes.remove(&id) else { return };
        if p.main {
            let max = p.window.is_maximized();
            if let Some(at) = place_of(&p.window).or(p.place)
                && let Ok(b) = serde_json::to_vec(&Place { max, ..at })
            {
                let _ = std::fs::write(self.state_file(), b);
            }
        }
    }

    /// Trang báo không lưu được, hoặc không trả lời.
    fn unsaved(&mut self, app: &App, id: WindowId) {
        if message("Thay đổi vừa rồi chưa lưu được. Vẫn đóng và bỏ thay đổi đó?", MB_YESNO | MB_ICONWARNING) == IDYES {
            return self.close(id);
        }
        if let Some(p) = self.panes.get_mut(&id) {
            p.closing = None;
        }
        if self.install.take().is_some() {
            app.updater.postpone();
        }
    }
}

/// Mở cửa sổ và giữ tới khi người dùng đóng hết. Trả về tệp cài nếu cần cập nhật.
pub fn run(app: Arc<App>, origin: String, updatable: bool) -> Result<Option<PathBuf>> {
    let home = home()?;
    std::fs::create_dir_all(&home)?;
    let mut events = EventLoopBuilder::<Msg>::with_user_event().build();
    let proxy = events.create_proxy();
    let (p1, p2) = (proxy.clone(), proxy.clone());
    let _ = app.shell.set(Shell {
        show: Box::new(move || {
            let _ = p1.send_event(Msg::Show);
        }),
        install: updatable.then(|| -> Box<dyn Fn(PathBuf) + Send + Sync> {
            Box::new(move |msi| {
                let _ = p2.send_event(Msg::Install(msi));
            })
        }),
    });
    let mut desk = Desk { context: WebContext::new(Some(home.join("webview"))), origin, home, proxy, panes: HashMap::new(), install: None };
    let mut failed = None;
    events.run_return(|event, target, flow| {
        match event {
            Event::NewEvents(StartCause::Init) => {
                let url = format!("{}/", desk.origin);
                if let Err(e) = desk.open(target, &url, true) {
                    failed = Some(e);
                }
            }
            Event::UserEvent(Msg::Show) => desk.show(),
            Event::UserEvent(Msg::Open(url)) => {
                if let Err(e) = desk.open(target, &url, false) {
                    log::write(&format!("Không mở được cửa sổ mới: {e:#}"));
                }
            }
            Event::UserEvent(Msg::Title(id, t)) => {
                if let Some(p) = desk.panes.get(&id) {
                    p.window.set_title(if t.is_empty() { NAME } else { &t });
                }
            }
            Event::UserEvent(Msg::Flushed(id, ok)) => {
                if desk.panes.get(&id).is_some_and(|p| p.closing.is_some()) {
                    if ok { desk.close(id) } else { desk.unsaved(&app, id) }
                }
            }
            Event::UserEvent(Msg::Install(msi)) => {
                desk.install = Some(msi);
                let all: Vec<_> = desk.panes.keys().copied().collect();
                all.into_iter().for_each(|id| desk.ask_close(id));
            }
            Event::WindowEvent { window_id, event, .. } => match event {
                WindowEvent::CloseRequested => desk.ask_close(window_id),
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                    if let Some(p) = desk.panes.get_mut(&window_id) {
                        p.place = place_of(&p.window).or(p.place);
                    }
                }
                _ => {}
            },
            _ => {}
        }
        let now = Instant::now();
        let late: Vec<_> = desk.panes.iter().filter(|(_, p)| p.closing.is_some_and(|t| t <= now)).map(|(id, _)| *id).collect();
        late.into_iter().for_each(|id| desk.unsaved(&app, id));
        *flow = if desk.panes.is_empty() {
            ControlFlow::Exit
        } else {
            desk.panes.values().filter_map(|p| p.closing).min().map_or(ControlFlow::Wait, ControlFlow::WaitUntil)
        };
    });
    match failed {
        Some(e) => Err(e),
        None => Ok(desk.install),
    }
}

/// Chạy bộ cài; nó thay bản cũ rồi tự mở lại phần mềm.
pub fn start_installer(msi: &Path) -> Result<()> {
    let log = msi.with_extension("log");
    Command::new("msiexec").arg("/i").arg(msi).args(["/passive", "/norestart", "/l*v"]).arg(log).spawn().context("Không chạy được bộ cài")?;
    Ok(())
}

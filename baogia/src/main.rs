//! Báo giá đồ gỗ nội thất. Trên Windows là ứng dụng có cửa sổ riêng; phần tính
//! toán và lưu trữ chạy trong một máy chủ cục bộ ngay bên trong tiến trình này.
#![cfg_attr(windows, windows_subsystem = "windows")]

use anyhow::{Context, Result, bail};
use baogia::{log, store::Store, update::VERSION, web};
use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::net::TcpListener;

const HELP: &str = "CabiPro — phần mềm thiết kế 3D, bóc tách CNC và báo giá nội thất

Tuỳ chọn:
  --du-lieu <thư mục>   nơi lưu dữ liệu
  --cong <số>           cổng mạng (mặc định 8686)
  --khong-mo            chỉ chạy máy chủ, không mở cửa sổ";

fn main() {
    if let Err(e) = start() {
        let text = format!("Không khởi động được: {e:#}");
        log::write(&text);
        #[cfg(windows)]
        baogia::desktop::error(&text);
        std::process::exit(1);
    }
}

fn start() -> Result<()> {
    let mut port = 8686u16;
    let mut dir: Option<PathBuf> = None;
    let mut open = true;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--cong" => port = args.next().and_then(|v| v.parse().ok()).context("--cong cần một số")?,
            "--du-lieu" => dir = Some(args.next().context("--du-lieu cần một thư mục")?.into()),
            "--khong-mo" => open = false,
            _ => {
                println!("{HELP}\n\nPhiên bản {VERSION}");
                return Ok(());
            }
        }
    }
    // Chỉ tự cập nhật khi dùng dữ liệu mặc định: bộ cài mở lại phần mềm không kèm tuỳ chọn.
    let own_dir = dir.is_some();
    let dir = match dir {
        Some(d) => std::path::absolute(d)?,
        None => default_dir()?,
    };
    std::fs::create_dir_all(&dir).with_context(|| format!("không tạo được thư mục {}", dir.display()))?;
    log::to_file(dir.join("nhat-ky.txt"));

    let rt = tokio::runtime::Runtime::new()?;
    let Some((port, probe)) = rt.block_on(pick_port(port, &dir, open))? else { return Ok(()) };
    #[cfg(windows)]
    if open {
        baogia::desktop::ensure_webview()?;
    }
    let app = rt.block_on(serve(port, probe, &dir))?;
    println!("CabiPro {VERSION} đang chạy tại http://localhost:{port}/\nDữ liệu: {}", dir.display());
    web::watch(app.clone());

    #[cfg(windows)]
    if open {
        let updatable = !own_dir && baogia::desktop::installed();
        let install = baogia::desktop::run(app, format!("http://127.0.0.1:{port}"), updatable)?;
        // Để các yêu cầu cuối cùng ghi xong rồi mới thoát.
        rt.shutdown_timeout(Duration::from_secs(2));
        return install.map_or(Ok(()), |msi| baogia::desktop::start_installer(&msi));
    }
    #[cfg(not(windows))]
    if open {
        let _ = (own_dir, webbrowser::open(&format!("http://localhost:{port}/")));
    }
    drop(app);
    rt.block_on(async {
        let _ = tokio::signal::ctrl_c().await;
    });
    rt.shutdown_timeout(Duration::from_secs(2));
    Ok(())
}

/// Bản chép tay cũ để dữ liệu cạnh phần mềm: thấy thì dùng tiếp. Còn lại, trên
/// Windows dữ liệu nằm trong hồ sơ người dùng, tách khỏi nơi cài đặt.
fn default_dir() -> Result<PathBuf> {
    let beside = std::env::current_exe()?.parent().context("không xác định được thư mục phần mềm")?.join("du-lieu");
    #[cfg(windows)]
    if !beside.join("baogia.db").exists() {
        return Ok(baogia::desktop::home()?.join("du-lieu"));
    }
    Ok(beside)
}

/// Giữ một cổng trước khi mở dữ liệu. `None`: phần mềm đang chạy sẵn với đúng dữ
/// liệu này nên chỉ cần gọi cửa sổ đó ra.
async fn pick_port(first: u16, dir: &Path, open: bool) -> Result<Option<(u16, TcpListener)>> {
    for port in first..=first.saturating_add(9) {
        match TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], port))).await {
            Ok(l) => return Ok(Some((port, l))),
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse || e.kind() == std::io::ErrorKind::PermissionDenied => {
                let dir = dir.display().to_string();
                if open && tokio::task::spawn_blocking(move || call_running(port, &dir)).await.unwrap_or(false) {
                    return Ok(None);
                }
            }
            Err(e) => return Err(e).with_context(|| format!("không mở được cổng {port}")),
        }
    }
    bail!("các cổng từ {first} đều đang bận")
}

/// Nhờ bản đang chạy ở cổng này đưa cửa sổ ra trước; sai phần mềm hoặc khác dữ liệu thì trả về false.
fn call_running(port: u16, dir: &str) -> bool {
    let agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(3))).proxy(None).build().new_agent();
    let at = |p: &str| format!("http://127.0.0.1:{port}{p}");
    let ours = agent.get(at("/phien-ban")).call().ok().and_then(|mut r| r.body_mut().read_to_string().ok()).is_some_and(|t| t.starts_with("baogia "));
    ours && agent.post(at("/cua-so")).send_form([("dir", dir)]).is_ok()
}

async fn serve(port: u16, probe: TcpListener, dir: &Path) -> Result<Arc<web::App>> {
    let store = Store::open(dir)?;
    if let Err(e) = store.daily_backup() {
        log::write(&format!("Cảnh báo: chưa sao lưu được hôm nay: {e:#}"));
    }
    let set = store.settings()?;
    let lan = set.lan && !set.password_hash.is_empty();
    let (listeners, urls) = if lan {
        // Windows cho giữ cả hai, nhờ vậy lần mở thứ hai vẫn thấy cổng bận; hệ khác thì không.
        let mut all = vec![];
        if cfg!(windows) { all.push(probe) } else { drop(probe) }
        all.push(TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await.context("không mở được cổng cho mạng nội bộ")?);
        (all, lan_ip().map(|ip| format!("http://{ip}:{port}")).into_iter().collect())
    } else {
        (vec![probe], vec![])
    };
    let app = web::App::new(store, dir.into(), urls);
    for l in listeners {
        let service = web::router(app.clone()).into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move {
            if let Err(e) = axum::serve(l, service).await {
                log::write(&format!("Máy chủ dừng: {e}"));
            }
        });
    }
    Ok(app)
}

/// Địa chỉ IP của máy trong mạng nội bộ (không gửi gói tin nào).
fn lan_ip() -> Option<std::net::IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.168.255.255:9").ok()?;
    Some(s.local_addr().ok()?.ip()).filter(|ip| !ip.is_loopback() && !ip.is_unspecified())
}

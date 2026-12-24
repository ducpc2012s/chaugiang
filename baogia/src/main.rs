//! Báo giá đồ gỗ nội thất: chạy một máy chủ web cục bộ rồi mở trình duyệt.

use anyhow::{Context, Result};
use baogia::{store::Store, web};
use std::{net::SocketAddr, path::PathBuf};

const HELP: &str = "Báo giá Châu Giang — phần mềm báo giá đồ gỗ nội thất

Cách dùng: baogia [tuỳ chọn]
  --du-lieu <thư mục>   nơi lưu dữ liệu (mặc định: thư mục “du-lieu” cạnh phần mềm)
  --cong <số>           cổng mạng (mặc định 8686)
  --khong-mo            không tự mở trình duyệt";

fn main() -> Result<()> {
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
                println!("{HELP}");
                return Ok(());
            }
        }
    }
    if let Err(e) = run(port, dir, open) {
        eprintln!("\nKhông khởi động được: {e:#}");
        // Bấm đúp trên Windows: giữ cửa sổ để đọc được lỗi.
        if cfg!(windows) {
            eprintln!("Nhấn Enter để đóng.");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        std::process::exit(1);
    }
    Ok(())
}

#[tokio::main]
async fn run(port: u16, dir: Option<PathBuf>, open: bool) -> Result<()> {
    let dir = match dir {
        Some(d) => d,
        None => std::env::current_exe()?.parent().context("không xác định được thư mục phần mềm")?.join("du-lieu"),
    };
    let url = format!("http://localhost:{port}/");
    let local = SocketAddr::from(([127, 0, 0, 1], port));

    // Giữ cổng trước khi mở dữ liệu: nếu phần mềm đang chạy thì chỉ mở lại trình duyệt.
    let probe = match tokio::net::TcpListener::bind(local).await {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            println!("Phần mềm đang chạy sẵn (hoặc cổng {port} đang bận). Mở {url}");
            if open {
                let _ = webbrowser::open(&url);
            }
            return Ok(());
        }
        Err(e) => return Err(e).with_context(|| format!("không mở được cổng {port}")),
    };
    let store = Store::open(&dir)?;
    if let Err(e) = store.daily_backup() {
        eprintln!("Cảnh báo: chưa sao lưu được hôm nay: {e:#}");
    }
    let set = store.settings()?;
    let lan = set.lan && !set.password_hash.is_empty();
    let (listener, urls) = if lan {
        drop(probe);
        let l = tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await.context("không mở được cổng cho mạng nội bộ")?;
        (l, lan_ip().map(|ip| format!("http://{ip}:{port}")).into_iter().collect())
    } else {
        (probe, vec![])
    };

    println!("BÁO GIÁ CHÂU GIANG đang chạy tại {url}");
    urls.iter().for_each(|u: &String| println!("Máy khác trong mạng: {u}"));
    println!("Dữ liệu: {}", dir.display());
    println!("Giữ cửa sổ này mở khi làm việc. Đóng cửa sổ để tắt phần mềm.");
    if open {
        let _ = webbrowser::open(&url);
    }
    let app = web::App::new(store, dir, urls);
    axum::serve(listener, web::router(app).into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

/// Địa chỉ IP của máy trong mạng nội bộ (không gửi gói tin nào).
fn lan_ip() -> Option<std::net::IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.168.255.255:9").ok()?;
    Some(s.local_addr().ok()?.ip()).filter(|ip| !ip.is_loopback() && !ip.is_unspecified())
}

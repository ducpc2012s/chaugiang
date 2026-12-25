//! Cầu nối giữa giao diện, bản phát hành trên GitHub và cửa sổ ứng dụng.

use super::{App, Err, Res, S, only_local};
use crate::update::{Phase, VERSION};
use axum::{
    Form, Json,
    extract::{ConnectInfo, State},
    http::StatusCode,
};
use serde::Deserialize;
use std::{net::SocketAddr, sync::Arc};

/// Để lần mở thứ hai nhận ra phần mềm đang chạy.
pub async fn version() -> String {
    format!("baogia {VERSION}")
}

#[derive(Deserialize)]
pub struct Window {
    dir: String,
}

/// Lần mở thứ hai với cùng dữ liệu: đưa cửa sổ đang có ra trước.
pub async fn window(State(app): S, ConnectInfo(peer): ConnectInfo<SocketAddr>, Form(f): Form<Window>) -> Res<StatusCode> {
    only_local(peer)?;
    Ok(match app.shell.get() {
        Some(s) if f.dir == app.dir.display().to_string() => {
            (s.show)();
            StatusCode::NO_CONTENT
        }
        _ => StatusCode::CONFLICT,
    })
}

fn view(app: &App) -> Json<serde_json::Value> {
    let s = app.updater.status();
    Json(serde_json::json!({
        "version": VERSION, "phase": s.phase, "release": s.release, "percent": s.percent, "error": s.error,
        "installable": app.shell.get().is_some_and(|s| s.install.is_some()), "page": app.updater.page(),
    }))
}

pub async fn status(State(app): S, ConnectInfo(peer): ConnectInfo<SocketAddr>) -> Res<Json<serde_json::Value>> {
    only_local(peer)?;
    Ok(view(&app))
}

#[derive(Deserialize)]
pub struct Act {
    viec: String,
}

pub async fn act(State(app): S, ConnectInfo(peer): ConnectInfo<SocketAddr>, Form(f): Form<Act>) -> Res<Json<serde_json::Value>> {
    only_local(peer)?;
    match f.viec.as_str() {
        "kiem-tra" => check(&app),
        "cai" => {
            if app.shell.get().is_none_or(|s| s.install.is_none()) {
                return Err(Err::User("Bản này không cài bằng bộ cài nên không tự cập nhật được. Hãy tải bộ cài mới từ trang phát hành.".into()));
            }
            if app.updater.begin(Phase::Downloading) {
                let app = app.clone();
                std::thread::spawn(move || {
                    if let Err(e) = install(&app) {
                        app.updater.fail(&e);
                    }
                });
            }
        }
        _ => return Err(Err::User("Lệnh không xác định".into())),
    }
    Ok(view(&app))
}

fn install(app: &App) -> anyhow::Result<()> {
    let msi = app.updater.fetch()?;
    app.store().backup_before_update(VERSION)?;
    app.updater.installing();
    if let Some(go) = app.shell.get().and_then(|s| s.install.as_ref()) {
        go(msi);
    }
    Ok(())
}

pub fn check(app: &Arc<App>) {
    if app.updater.begin(Phase::Checking) {
        let app = app.clone();
        std::thread::spawn(move || app.updater.check());
    }
}

/// Hỏi GitHub ít giây sau khi mở, rồi mỗi 6 giờ, nếu người dùng không tắt.
pub fn watch(app: Arc<App>) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        loop {
            if app.store().settings().is_ok_and(|s| s.auto_update) && app.updater.status().release.is_none() {
                check(&app);
            }
            std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
        }
    });
}

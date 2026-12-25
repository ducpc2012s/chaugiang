//! Nhật ký lỗi. Ứng dụng có cửa sổ thì không còn cửa sổ dòng lệnh để in ra.

use std::{io::Write, path::PathBuf, sync::OnceLock};

static FILE: OnceLock<PathBuf> = OnceLock::new();

/// Ghi vào `path` kể từ bây giờ; tệp cũ quá 1 MB thì bắt đầu lại.
pub fn to_file(path: PathBuf) {
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 1_000_000) {
        let _ = std::fs::remove_file(&path);
    }
    let _ = FILE.set(path);
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        write(&format!("Sự cố: {p}"));
        default(p);
    }));
}

pub fn write(line: &str) {
    eprintln!("{line}");
    if let Some(p) = FILE.get()
        && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p)
    {
        let _ = writeln!(f, "{} {line}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    }
}

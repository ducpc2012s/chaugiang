//! Cập nhật từ bản phát hành trên GitHub: xem có bản mới, tải bộ cài, kiểm tra
//! mã SHA-256. Việc chạy bộ cài do cửa sổ ứng dụng làm sau khi đã đóng.

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::Duration,
};

/// Bản phát hành lấy số từ tag trên GitHub; tự biên dịch thì lấy từ Cargo.toml.
pub const VERSION: &str = match option_env!("BAOGIA_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};
const RELEASES: &str = "https://github.com/ducpc2012s/chaugiang/releases";
/// Chỉ dùng để thử: thư mục mạng chứa `cap-nhat.json` và tệp cài thay cho GitHub.
const SOURCE_ENV: &str = "BAOGIA_NGUON_CAP_NHAT";
const MAX_SIZE: u64 = 300 * 1024 * 1024;

/// Nội dung `cap-nhat.json` đính kèm mỗi bản phát hành.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: String,
    pub file: String,
    pub size: u64,
    pub sha256: String,
    #[serde(default)]
    pub notes: String,
}

pub fn parse_version(s: &str) -> Option<[u32; 3]> {
    let mut it = s.split('.').map(|p| if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) { p.parse().ok() } else { None });
    let v = [it.next()??, it.next()??, it.next()??];
    it.next().is_none().then_some(v)
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self> {
        let m: Manifest = serde_json::from_str(text).context("thông tin bản phát hành không đọc được")?;
        ensure!(parse_version(&m.version).is_some(), "số phiên bản “{}” không hợp lệ", m.version);
        let name = m.file.strip_suffix(".msi").unwrap_or("");
        ensure!(!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b)) && !name.starts_with('.'), "tên tệp cài không hợp lệ");
        ensure!(m.sha256.len() == 64 && m.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "mã kiểm tra không hợp lệ");
        ensure!(m.size > 0 && m.size <= MAX_SIZE, "kích thước tệp cài không hợp lệ");
        Ok(m)
    }
    pub fn newer_than(&self, current: &str) -> bool {
        parse_version(&self.version) > parse_version(current)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    /// Đang dùng bản mới nhất.
    Latest,
    Available,
    Downloading,
    /// Đã tải và kiểm tra xong, đang đóng phần mềm để cài.
    Installing,
    Failed,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    pub phase: Phase,
    pub release: Option<Manifest>,
    pub percent: u8,
    pub error: String,
}

pub struct Updater {
    dir: PathBuf,
    source: Option<String>,
    status: Mutex<Status>,
}

fn agent(limit: Duration) -> ureq::Agent {
    let c = ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(15))).timeout_global(Some(limit)).user_agent("baogia-desktop");
    #[cfg(windows)]
    let c = c.tls_config(
        ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build(),
    );
    c.build().new_agent()
}

/// Tải `url` về `to`, báo số byte đã nhận; trả về mã SHA-256.
pub fn download(url: &str, to: &Path, max: u64, mut progress: impl FnMut(u64)) -> Result<String> {
    let mut res = agent(Duration::from_secs(30 * 60)).get(url).call()?;
    let mut from = res.body_mut().with_config().limit(max + 1).reader();
    let mut file = std::fs::File::create(to).with_context(|| format!("không ghi được {}", to.display()))?;
    let (mut hash, mut done, mut buf) = (Sha256::new(), 0u64, vec![0u8; 64 * 1024]);
    loop {
        let n = from.read(&mut buf).context("mất kết nối khi đang tải")?;
        if n == 0 {
            break;
        }
        done += n as u64;
        ensure!(done <= max, "tệp tải về lớn hơn công bố");
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).context("không ghi được tệp, có thể ổ đĩa đã đầy")?;
        progress(done);
    }
    file.sync_all()?;
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

impl Updater {
    pub fn new(dir: PathBuf) -> Self {
        Self::with_source(dir, std::env::var(SOURCE_ENV).ok().filter(|s| !s.is_empty()))
    }
    pub fn with_source(dir: PathBuf, source: Option<String>) -> Self {
        Updater { dir, source, status: Mutex::default() }
    }
    fn lock(&self) -> MutexGuard<'_, Status> {
        self.status.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn status(&self) -> Status {
        self.lock().clone()
    }
    pub fn page(&self) -> String {
        format!("{RELEASES}/latest")
    }
    /// Địa chỉ luôn do phần mềm tự ghép, không lấy từ tệp thông tin.
    fn url(&self, m: Option<&Manifest>) -> String {
        match (&self.source, m) {
            (Some(s), m) => format!("{}/{}", s.trim_end_matches('/'), m.map_or("cap-nhat.json", |m| &m.file)),
            (None, None) => format!("{RELEASES}/latest/download/cap-nhat.json"),
            (None, Some(m)) => format!("{RELEASES}/download/v{}/{}", m.version, m.file),
        }
    }

    /// Bắt đầu một việc nếu chưa có việc nào đang chạy.
    pub fn begin(&self, phase: Phase) -> bool {
        let mut s = self.lock();
        if matches!(s.phase, Phase::Checking | Phase::Downloading | Phase::Installing) || (phase == Phase::Downloading && s.release.is_none()) {
            return false;
        }
        s.phase = phase;
        s.percent = 0;
        s.error.clear();
        true
    }
    pub fn fail(&self, e: &anyhow::Error) {
        crate::log::write(&format!("Cập nhật: {e:#}"));
        let mut s = self.lock();
        s.phase = Phase::Failed;
        let full = format!("{e:#}");
        let lower = full.to_lowercase();
        s.error = if lower.contains("không kết nối") || lower.contains("dns") || lower.contains("timed out") || lower.contains("connection") || lower.contains("tls") || lower.contains("certificate") || lower.contains("network") || lower.contains("socket") {
            "Không kết nối được máy chủ cập nhật. Kiểm tra mạng Internet hoặc thử lại sau.".into()
        } else {
            e.to_string()
        };
    }

    /// Gọi sau `begin(Checking)`.
    pub fn check(&self) {
        let found = (|| -> Result<Option<Manifest>> {
            let mut res = match agent(Duration::from_secs(30)).get(self.url(None)).call() {
                Ok(r) => r,
                // Chưa phát hành bản nào, hoặc bản mới đang được đóng gói.
                Err(ureq::Error::StatusCode(404)) => return Ok(None),
                Err(ureq::Error::StatusCode(c)) => bail!("Máy chủ cập nhật tạm bận (mã {c}), thử lại sau."),
                Err(e) => return Err(e).context("Không kết nối được máy chủ cập nhật"),
            };
            let m = Manifest::parse(&res.body_mut().with_config().limit(256 * 1024).read_to_string()?)?;
            Ok(m.newer_than(VERSION).then_some(m))
        })();
        match found {
            Ok(m) => {
                let mut s = self.lock();
                s.phase = if m.is_some() { Phase::Available } else { Phase::Latest };
                s.release = m;
            }
            Err(e) => self.fail(&e),
        }
    }

    /// Gọi sau `begin(Downloading)`. Trả về tệp cài đã kiểm tra.
    pub fn fetch(&self) -> Result<PathBuf> {
        let m = self.lock().release.clone().context("chưa có bản mới")?;
        // Bộ cài của các lần trước không còn dùng.
        let _ = std::fs::remove_dir_all(&self.dir);
        std::fs::create_dir_all(&self.dir).with_context(|| format!("không tạo được {}", self.dir.display()))?;
        let tmp = self.dir.join("dang-tai.tmp");
        let got = download(&self.url(Some(&m)), &tmp, m.size, |n| self.lock().percent = (n * 100 / m.size).min(100) as u8).context("không tải được bộ cài")?;
        if !got.eq_ignore_ascii_case(&m.sha256) {
            let _ = std::fs::remove_file(&tmp);
            bail!("bộ cài tải về không khớp mã kiểm tra nên đã bị bỏ, hãy thử lại");
        }
        let to = self.dir.join(&m.file);
        std::fs::rename(&tmp, &to)?;
        Ok(to)
    }
    /// Người dùng chọn ở lại vì còn việc dở.
    pub fn postpone(&self) {
        self.lock().phase = Phase::Available;
    }
    pub fn installing(&self) {
        self.lock().phase = Phase::Installing;
    }
}

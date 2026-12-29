//! Lưu trữ SQLite: mỗi báo giá là một tài liệu JSON kèm các cột để tìm kiếm.

use crate::{calc::calc_quote, design::Design, model::*, seed};
use anyhow::{Context, Result, bail};
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

pub struct Store {
    db: Connection,
    dir: PathBuf,
}

pub struct Row {
    pub id: i64,
    pub code: String,
    pub status: Status,
    pub date: NaiveDate,
    pub customer: String,
    pub project: String,
    pub total: i64,
    pub before_vat: i64,
    pub margin: Option<String>,
    pub design: Option<i64>,
}

pub struct DesignRow {
    pub id: i64,
    pub name: String,
    pub customer: String,
    pub rooms: i64,
    pub objects: i64,
    pub updated: String,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS kv(key TEXT PRIMARY KEY, body TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS quotes(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  number TEXT NOT NULL, revision INTEGER NOT NULL, status TEXT NOT NULL, date TEXT NOT NULL,
  customer TEXT NOT NULL, project TEXT NOT NULL, search TEXT NOT NULL,
  total INTEGER NOT NULL, before_vat INTEGER NOT NULL, margin TEXT,
  deleted INTEGER NOT NULL DEFAULT 0, updated TEXT NOT NULL, body TEXT NOT NULL,
  UNIQUE(number, revision));
CREATE TABLE IF NOT EXISTS designs(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL, customer TEXT NOT NULL, search TEXT NOT NULL, rooms INTEGER NOT NULL, objects INTEGER NOT NULL,
  rev INTEGER NOT NULL DEFAULT 1, deleted INTEGER NOT NULL DEFAULT 0, updated TEXT NOT NULL, body TEXT NOT NULL);
";
/// Tăng khi thư viện sản phẩm mẫu có thêm mẫu mới cần bổ sung vào dữ liệu cũ.
const LIBRARY_VERSION: i64 = 10;
const COLS: &str = "id, number, revision, status, date, customer, project, total, before_vat, margin, json_extract(body,'$.design')";

/// Bỏ dấu tiếng Việt để "chi hoa" tìm được "Chị Hoà".
pub fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => 'e',
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => 'u',
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'đ' => 'd',
            c => c,
        })
        .collect()
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(dir).with_context(|| format!("không tạo được thư mục {}", dir.display()))?;
        let db = Connection::open(dir.join("baogia.db"))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "FULL")?;
        db.execute_batch(SCHEMA)?;
        let s = Store { db, dir: dir.into() };
        if s.get::<Library>("library")?.is_none() {
            s.save_library(&seed::library())?;
            s.put("library_version", &LIBRARY_VERSION)?;
        }
        s.upgrade()?;
        if s.get::<Settings>("settings")?.is_none() {
            s.save_settings(&seed::settings())?;
        }
        Ok(s)
    }

    /// Bổ sung bảng và mẫu mới cho dữ liệu lập từ phiên bản cũ.
    fn upgrade(&self) -> Result<()> {
        self.db.execute_batch(SCHEMA)?;
        let from = self.get::<i64>("library_version")?.unwrap_or(1);
        if from < LIBRARY_VERSION {
            let mut l = self.library()?;
            seed::upgrade(&mut l, from);
            self.save_library(&l)?;
            self.put("library_version", &LIBRARY_VERSION)?;
        }
        Ok(())
    }

    fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let body: Option<String> = self.db.query_row("SELECT body FROM kv WHERE key=?1", [key], |r| r.get(0)).optional()?;
        body.map(|b| serde_json::from_str(&b).with_context(|| format!("dữ liệu “{key}” bị hỏng"))).transpose()
    }
    fn put(&self, key: &str, v: &impl Serialize) -> Result<()> {
        self.db.execute(
            "INSERT INTO kv(key,body) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET body=excluded.body",
            params![key, serde_json::to_string(v)?],
        )?;
        Ok(())
    }
    pub fn library(&self) -> Result<Library> {
        self.get("library")?.context("thiếu bảng giá")
    }
    pub fn library_rev(&self) -> Result<i64> {
        Ok(self.get::<i64>("library_rev")?.unwrap_or(1))
    }
    pub fn save_library(&self, l: &Library) -> Result<()> {
        self.put("library", l)?;
        let rev = self.library_rev().unwrap_or(0) + 1;
        self.put("library_rev", &rev)
    }
    /// Tất cả báo giá đang soạn (chưa khoá, chưa xoá), dùng để đồng bộ giá hàng loạt từ Bảng giá.
    pub fn draft_quotes(&self) -> Result<Vec<Quote>> {
        let mut st = self.db.prepare("SELECT id, body FROM quotes WHERE deleted=0 AND status='nhap' ORDER BY id DESC")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        let mut out = Vec::new();
        for row in rows {
            let (id, body) = row?;
            if let Ok(q) = serde_json::from_str::<Quote>(&body) {
                out.push(Quote { id, ..q });
            }
        }
        Ok(out)
    }
    pub fn settings(&self) -> Result<Settings> {
        self.get("settings")?.context("thiếu cài đặt")
    }
    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        self.put("settings", s)
    }

    /// Lập báo giá trống với số kế tiếp trong năm.
    pub fn create(&self) -> Result<i64> {
        let (set, lib, date) = (self.settings()?, self.library()?, today());
        let head = format!("{}-{}-", set.prefix, date.year());
        // Tính cả báo giá trong thùng rác để không bao giờ cấp trùng số.
        let mut st = self.db.prepare("SELECT number FROM quotes WHERE substr(number,1,?2)=?1")?;
        let last = st
            .query_map(params![head, head.chars().count() as i64], |r| r.get::<_, String>(0))?
            .filter_map(|n| n.ok()?.strip_prefix(&head)?.parse::<i64>().ok())
            .max()
            .unwrap_or(0);
        let q = Quote {
            id: 0,
            number: format!("{head}{:04}", last + 1),
            revision: 1,
            status: Status::Draft,
            date,
            valid_days: set.valid_days,
            customer: Customer::default(),
            project: String::new(),
            sales: String::new(),
            sections: vec![Section { id: 1, name: "Phòng bếp".into(), items: vec![], room: None }],
            discount: Discount::Percent(Default::default()),
            vat: Some(set.vat_on(date)),
            payments: set.payments,
            terms: set.terms,
            book: lib.book,
            next_id: 1,
            design: None,
        };
        self.insert(&q)
    }

    fn insert(&self, q: &Quote) -> Result<i64> {
        self.db.execute(
            "INSERT INTO quotes(number,revision,status,date,customer,project,search,total,before_vat,updated,body)
             VALUES(?1,?2,'nhap','','','','',0,0,'','')",
            params![q.number, q.revision],
        )?;
        let q = Quote { id: self.db.last_insert_rowid(), ..q.clone() };
        self.save(&q)?;
        Ok(q.id)
    }

    pub fn load(&self, id: i64) -> Result<Option<Quote>> {
        let body: Option<String> = self.db.query_row("SELECT body FROM quotes WHERE id=?1", [id], |r| r.get(0)).optional()?;
        let q: Option<Quote> = body.map(|b| serde_json::from_str(&b)).transpose().context("báo giá bị hỏng dữ liệu")?;
        Ok(q.map(|q| Quote { id, ..q }))
    }

    pub fn save(&self, q: &Quote) -> Result<()> {
        let c = calc_quote(q);
        let search = fold(&format!("{} {} {} {} {}", q.code(), q.customer.name, q.customer.phone.replace([' ', '.'], ""), q.project, q.customer.address));
        self.db.execute(
            "UPDATE quotes SET status=?2,date=?3,customer=?4,project=?5,search=?6,total=?7,before_vat=?8,margin=?9,updated=?10,body=?11 WHERE id=?1",
            params![
                q.id, q.status.code(), q.date.to_string(), q.customer.name, q.project, search, c.total, c.before_vat,
                c.margin().map(|m| m.to_string()), Local::now().to_rfc3339(), serde_json::to_string(q)?
            ],
        )?;
        Ok(())
    }

    /// Bản điều chỉnh: cùng số, tăng lần sửa, giữ nguyên bản cũ.
    pub fn revise(&self, q: &Quote) -> Result<i64> {
        let max: i64 = self.db.query_row("SELECT max(revision) FROM quotes WHERE number=?1", [&q.number], |r| r.get(0))?;
        self.insert(&Quote { revision: max + 1, status: Status::Draft, date: today(), ..q.clone() })
    }

    /// Chép nội dung sang một báo giá số mới (khách khác, công trình tương tự).
    pub fn duplicate(&self, q: &Quote) -> Result<i64> {
        let id = self.create()?;
        let new = self.load(id)?.context("vừa tạo")?;
        // Báo giá mới dùng giá vật tư hiện hành; chỉ lấy từ bản cũ những vật tư đã bị xoá khỏi bảng giá.
        let mut book = new.book.clone();
        book.merge_missing(&q.book);
        self.save(&Quote { sections: q.sections.clone(), discount: q.discount, book, next_id: q.next_id, terms: q.terms.clone(), payments: q.payments.clone(), ..new })?;
        Ok(id)
    }

    pub fn set_deleted(&self, id: i64, deleted: bool) -> Result<()> {
        self.db.execute("UPDATE quotes SET deleted=?2 WHERE id=?1", params![id, deleted])?;
        Ok(())
    }

    pub fn status_summary(&self) -> Result<[(Status, i64, i64); 4]> {
        let mut out = [(Status::Draft, 0, 0), (Status::Sent, 0, 0), (Status::Won, 0, 0), (Status::Lost, 0, 0)];
        let mut st = self.db.prepare("SELECT status, COUNT(*), COALESCE(SUM(total), 0) FROM quotes WHERE deleted=0 GROUP BY status")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)))?;
        for row in rows {
            let (code, cnt, sum) = row?;
            if let Ok(s) = Status::from_code(&code)
                && let Some(slot) = out.iter_mut().find(|(st, _, _)| *st == s)
            {
                slot.1 = cnt;
                slot.2 = sum;
            }
        }
        Ok(out)
    }

    pub fn list(&self, search: &str, status: Option<Status>, deleted: bool) -> Result<Vec<Row>> {
        let mut st = self.db.prepare(&format!(
            "SELECT {COLS} FROM quotes WHERE deleted=?1 AND (?2='' OR status=?2) AND instr(search,?3)>0 ORDER BY date DESC, id DESC LIMIT 500"
        ))?;
        let rows = st.query_map(params![deleted, status.map_or("", Status::code), fold(search.trim())], |r| {
            let (number, rev): (String, i64) = (r.get(1)?, r.get(2)?);
            Ok(Row {
                id: r.get(0)?,
                code: if rev > 1 { format!("{number}-R{rev}") } else { number },
                status: Status::from_code(&r.get::<_, String>(3)?).unwrap_or(Status::Draft),
                date: r.get::<_, String>(4)?.parse().unwrap_or_default(),
                customer: r.get(5)?,
                project: r.get(6)?,
                total: r.get(7)?,
                before_vat: r.get(8)?,
                margin: r.get(9)?,
                design: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    // ------------------------------------------------------------ Thiết kế 3D

    pub fn add_design(&self, d: &Design) -> Result<i64> {
        self.db.execute("INSERT INTO designs(name,customer,search,rooms,objects,updated,body) VALUES('','','',0,0,'','')", [])?;
        let id = self.db.last_insert_rowid();
        self.put_design(&Design { id, ..d.clone() })?;
        Ok(id)
    }

    /// Thiết kế và số lần sửa hiện tại.
    pub fn design(&self, id: i64) -> Result<Option<(Design, i64)>> {
        let row: Option<(String, i64)> = self.db.query_row("SELECT body, rev FROM designs WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        row.map(|(b, rev)| Ok((Design { id, ..serde_json::from_str(&b).context("bản thiết kế bị hỏng dữ liệu")? }, rev))).transpose()
    }

    /// Ghi thiết kế, trả về số lần sửa mới.
    pub fn put_design(&self, d: &Design) -> Result<i64> {
        let search = fold(&format!("{} {} {} {}", d.name, d.customer.name, d.customer.phone.replace([' ', '.'], ""), d.customer.address));
        self.db.execute(
            "UPDATE designs SET name=?2,customer=?3,search=?4,rooms=?5,objects=?6,updated=?7,body=?8,rev=rev+1 WHERE id=?1",
            params![d.id, d.name, d.customer.name, search, d.rooms.len() as i64, d.objects.len() as i64, Local::now().to_rfc3339(), serde_json::to_string(d)?],
        )?;
        Ok(self.db.query_row("SELECT rev FROM designs WHERE id=?1", [d.id], |r| r.get(0))?)
    }

    pub fn delete_design(&self, id: i64, deleted: bool) -> Result<()> {
        self.db.execute("UPDATE designs SET deleted=?2 WHERE id=?1", params![id, deleted])?;
        Ok(())
    }

    pub fn designs(&self, search: &str, deleted: bool) -> Result<Vec<DesignRow>> {
        let mut st = self.db.prepare("SELECT id,name,customer,rooms,objects,updated FROM designs WHERE deleted=?1 AND instr(search,?2)>0 ORDER BY updated DESC LIMIT 300")?;
        let rows = st.query_map(params![deleted, fold(search.trim())], |r| {
            Ok(DesignRow { id: r.get(0)?, name: r.get(1)?, customer: r.get(2)?, rooms: r.get(3)?, objects: r.get(4)?, updated: r.get::<_, String>(5)?.chars().take(16).collect::<String>().replace('T', " ") })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Báo giá mới nhất sinh từ thiết kế này.
    pub fn quote_of_design(&self, id: i64) -> Result<Option<Quote>> {
        let q: Option<i64> = self.db.query_row("SELECT id FROM quotes WHERE deleted=0 AND json_extract(body,'$.design')=?1 ORDER BY id DESC LIMIT 1", [id], |r| r.get(0)).optional()?;
        q.map_or(Ok(None), |q| self.load(q))
    }

    /// Khách đã từng báo giá (mới nhất trước), để gợi ý khi nhập.
    pub fn customers(&self) -> Result<Vec<Customer>> {
        let mut st = self.db.prepare("SELECT body FROM quotes WHERE deleted=0 AND customer<>'' ORDER BY id DESC LIMIT 300")?;
        let mut out: Vec<Customer> = Vec::new();
        for b in st.query_map([], |r| r.get::<_, String>(0))? {
            if let Ok(q) = serde_json::from_str::<Quote>(&b?)
                && !out.iter().any(|c| c.name == q.customer.name)
            {
                out.push(q.customer);
            }
        }
        Ok(out)
    }

    /// Ghi một bản sao nhất quán của cơ sở dữ liệu ra `to`.
    pub fn backup_to(&self, to: &Path) -> Result<()> {
        if to.exists() {
            std::fs::remove_file(to)?;
        }
        self.db.execute("VACUUM INTO ?1", [to.to_str().context("đường dẫn không hợp lệ")?])?;
        Ok(())
    }

    /// Sao lưu mỗi ngày một bản, giữ 30 bản gần nhất.
    pub fn daily_backup(&self) -> Result<()> {
        let dir = self.dir.join("sao-luu");
        std::fs::create_dir_all(&dir)?;
        let file = dir.join(format!("baogia-{}.db", today()));
        if !file.exists() {
            self.backup_to(&file)?;
        }
        let mut old: Vec<_> = std::fs::read_dir(&dir)?
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("baogia-2") && n.ends_with(".db")))
            .collect();
        old.sort();
        for p in old.iter().rev().skip(30) {
            std::fs::remove_file(p)?;
        }
        Ok(())
    }

    /// Bản sao riêng trước khi cài bản mới, để quay lại được nếu cần.
    pub fn backup_before_update(&self, version: &str) -> Result<()> {
        let dir = self.dir.join("sao-luu");
        std::fs::create_dir_all(&dir)?;
        self.backup_to(&dir.join(format!("truoc-cap-nhat-tu-{version}.db")))
    }

    /// Thay toàn bộ dữ liệu bằng tệp sao lưu; dữ liệu hiện tại được cất lại trước.
    pub fn restore(&mut self, bytes: &[u8]) -> Result<PathBuf> {
        let tmp = self.dir.join("phuc-hoi.tmp");
        std::fs::write(&tmp, bytes)?;
        let checked = (|| -> Result<Connection> {
            let src = Connection::open(&tmp)?;
            let one = |sql: &str| src.query_row(sql, [], |r| r.get::<_, String>(0));
            if one("PRAGMA integrity_check")? != "ok" {
                bail!("tệp bị hỏng");
            }
            serde_json::from_str::<Library>(&one("SELECT body FROM kv WHERE key='library'")?)?;
            serde_json::from_str::<Settings>(&one("SELECT body FROM kv WHERE key='settings'")?)?;
            src.prepare(&format!("SELECT {COLS}, search, deleted, updated FROM quotes"))?;
            {
                let mut st = src.prepare("SELECT body FROM quotes")?;
                for b in st.query_map([], |r| r.get::<_, String>(0))? {
                    serde_json::from_str::<Quote>(&b?)?;
                }
            }
            // Bản sao lưu cũ chưa có bảng thiết kế.
            if src.query_row("SELECT count(*) FROM sqlite_master WHERE name='designs'", [], |r| r.get::<_, i64>(0))? > 0 {
                let mut st = src.prepare("SELECT body FROM designs")?;
                for b in st.query_map([], |r| r.get::<_, String>(0))? {
                    serde_json::from_str::<Design>(&b?)?;
                }
            }
            Ok(src)
        })();
        let result = checked.context("Tệp không phải bản sao lưu hợp lệ của phần mềm").and_then(|src| {
            let dir = self.dir.join("sao-luu");
            std::fs::create_dir_all(&dir)?;
            let keep = dir.join(format!("truoc-phuc-hoi-{}.db", Local::now().format("%Y%m%d-%H%M%S")));
            self.backup_to(&keep)?;
            rusqlite::backup::Backup::new(&src, &mut self.db)?.run_to_completion(200, std::time::Duration::ZERO, None)?;
            self.upgrade()?;
            Ok(keep)
        });
        let _ = std::fs::remove_file(&tmp);
        result
    }
}

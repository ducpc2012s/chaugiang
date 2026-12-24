//! Chia một dãy tủ thành các khoang (cabin), mỗi khoang gồm nhiều ô xếp từ trên xuống.
//! Tủ khai bằng số đếm (số khoang, khoang ngăn kéo…) cũng được đổi về cùng dạng này,
//! nên bảng cắt, hình 3D và mặt đứng để chỉnh tay đều đi từ một nguồn.

use crate::model::*;
use serde::{Deserialize, Serialize};

/// Bề rộng khoang tối đa khi tự chia.
pub const MAX_MODULE: i64 = 900;
/// Chiều cao thùng tối đa trước khi tách thùng kịch trần (tấm dài 2440).
pub const MAX_BOX_H: i64 = 2400;
/// Bề rộng cánh của khoang góc khi tự chia: đủ thò tay vào góc khuất.
pub const CORNER_FACE: i64 = 450;
/// Khoang hẹp nhất và ô thấp nhất còn đóng được.
pub const MIN_CABIN: i64 = 100;
pub const MIN_ZONE: i64 = 80;

/// Ô mặt trước của khoang.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum ZoneKind {
    #[default]
    #[serde(rename = "canh")]
    Door,
    #[serde(rename = "keo")]
    Drawer,
    #[serde(rename = "ho")]
    Open,
    /// Cánh lật lên, có tay nâng.
    #[serde(rename = "nang")]
    Lift,
    /// Ô chờ lò nướng, lò vi sóng.
    #[serde(rename = "tb")]
    Device,
    /// Mặt giả cố định (trước chậu rửa).
    #[serde(rename = "gia")]
    Fixed,
}

impl ZoneKind {
    pub fn label(self) -> &'static str {
        match self {
            ZoneKind::Door => "cánh mở",
            ZoneKind::Drawer => "ngăn kéo",
            ZoneKind::Open => "hở",
            ZoneKind::Lift => "cánh nâng",
            ZoneKind::Device => "ô thiết bị",
            ZoneKind::Fixed => "mặt giả",
        }
    }
    pub fn has_front(self) -> bool {
        !matches!(self, ZoneKind::Open | ZoneKind::Device)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zone {
    pub kind: ZoneKind,
    /// 0 = chia đều phần còn lại.
    pub h: i64,
    /// Số cánh hoặc số ngăn kéo; 0 = tự chọn.
    pub n: i64,
    /// Bản lề của cánh đơn: 0 = tự chọn, 1 = trái, 2 = phải.
    pub side: i64,
    pub shelves: i64,
    /// Ngăn kéo âm nằm dưới cùng, sau cánh.
    pub inner: i64,
    /// Suốt treo áo.
    pub rod: bool,
    /// Ván mặt riêng (vd cánh kính); rỗng = theo ván cánh của tủ.
    pub front: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cabin {
    /// Bề rộng mặt cánh; 0 = chia đều phần còn lại.
    pub w: i64,
    /// Khoang trống không có thùng: chờ máy rửa bát, máy giặt, tủ lạnh.
    pub void: bool,
    /// Các ô của thùng dưới, từ trên xuống.
    pub zones: Vec<Zone>,
    /// Các ô của thùng kịch trần, từ trên xuống; rỗng = một ô cánh.
    pub up: Vec<Zone>,
}

/// Một đầu dãy tủ (trái hoặc phải, nhìn từ phía trước).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct End {
    /// Phần thùng chạy khuất sau dãy tủ vuông góc, không làm cánh được.
    pub blind: i64,
    /// Nẹp bù để cánh và ngăn kéo mở không vướng.
    pub filler: i64,
    /// Đầu này đâm vào mặt trước của dãy vuông góc.
    pub butt: bool,
}

impl End {
    pub fn lead(&self) -> i64 {
        self.blind + self.filler
    }
    pub fn joined(&self) -> bool {
        self.blind > 0 || self.butt
    }
}

/// Một ô đã có chỗ: cao độ đáy (tính từ chân tủ) và chiều cao.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Slot {
    pub y: i64,
    pub h: i64,
    pub zone: Zone,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Bay {
    /// Mặt cánh: mép trái và bề rộng.
    pub x: i64,
    pub w: i64,
    /// Thùng: rộng hơn mặt cánh ở khoang có góc khuất.
    pub bx: i64,
    pub bw: i64,
    pub cabin: Cabin,
    /// Các ô của từng thùng chồng lên nhau, thùng dưới trước; mỗi thùng từ trên xuống.
    pub tiers: Vec<Vec<Slot>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Layout {
    pub tiers: Vec<i64>,
    pub bays: Vec<Bay>,
    #[serde(skip)]
    pub notes: Vec<String>,
}

/// Chia `total` thành `n` phần nguyên, tổng luôn khớp.
pub fn split_even(total: i64, n: i64) -> Vec<i64> {
    (0..n).map(|i| total / n + i64::from(i < total % n)).collect()
}

/// Chia `total` theo các số đo đã đặt; 0 = chia đều phần còn lại. Trả về `true` nếu phải thu nhỏ số đã đặt.
/// Mọi số đều đã đặt mà lệch tổng thì phần rộng nhất nhận chênh lệch. Giống `fitSizes` trong `cabin.js`.
pub fn fit_sizes(total: i64, want: &[i64], min: i64) -> (Vec<i64>, bool) {
    let fixed: i64 = want.iter().sum();
    let autos = want.iter().filter(|v| **v <= 0).count() as i64;
    let mut out = want.to_vec();
    if autos > 0 && (total - fixed >= autos * min || fixed == 0) {
        let mut parts = split_even(total - fixed, autos).into_iter();
        for v in out.iter_mut().filter(|v| **v <= 0) {
            *v = parts.next().unwrap_or(0);
        }
        return (out, false);
    }
    if autos == 0 {
        let k = (0..want.len()).rev().max_by_key(|k| want[*k]).unwrap_or(0);
        if want.is_empty() || want[k] + total - fixed >= min {
            if let Some(v) = out.get_mut(k) {
                *v += total - fixed;
            }
            return (out, false);
        }
    }
    let weight: Vec<i64> = want.iter().map(|v| if *v > 0 { *v } else { min }).collect();
    let sum: i64 = weight.iter().sum();
    let (mut used, mut acc) = (0, 0);
    for (v, k) in out.iter_mut().zip(&weight) {
        acc += k;
        let edge = total * acc / sum;
        *v = edge - used;
        used = edge;
    }
    (out, true)
}

/// Chiều cao các thùng chồng lên nhau: tủ cao quá khổ tấm thì tách thùng kịch trần.
pub fn tiers(s: &Spec, h: i64) -> Vec<i64> {
    let hc = h - s.plinth;
    let upper = if s.upper_h > 0 && s.upper_h < hc {
        s.upper_h
    } else if hc > MAX_BOX_H {
        (hc - MAX_BOX_H).max(400)
    } else {
        0
    };
    if upper > 0 { vec![hc - upper, upper] } else { vec![hc] }
}

/// Đổi tủ khai bằng số đếm thành danh sách khoang.
fn auto_cabins(s: &Spec, usable: i64, tiers: &[i64], notes: &mut Vec<String>) -> Vec<Cabin> {
    let corner = |i: i64, n: i64| (i == 0 && s.ends[0].blind > 0) || (i + 1 == n && s.ends[1].blind > 0);
    let k = s.ends.iter().filter(|e| e.blind > 0).count() as i64;
    let ceil = |a: i64, b: i64| (a + b - 1) / b;
    let rest = usable - CORNER_FACE * k;
    let n = if s.modules > 0 {
        s.modules
    } else if k > 0 && rest < 300 {
        ceil(usable, 600).max(1)
    } else {
        k + ceil(rest, MAX_MODULE)
    };
    // Khoang góc luôn làm cánh để lấy được đồ trong góc khuất.
    let free: Vec<i64> = (0..n).filter(|i| !corner(*i, n)).collect();
    let room = if k > 0 { free.len() as i64 } else { n };
    let drawers = s.drawer_modules.min(room);
    let bare = s.front.is_empty();
    let open = if bare { n - drawers } else { s.open_modules.min(room - drawers) };
    if s.drawer_modules + s.open_modules > n {
        notes.push(format!("Tủ chỉ có {n} khoang, ít hơn số khoang ngăn kéo + khoang hở đã khai"));
    }
    let order: Vec<i64> = free.into_iter().chain((0..n).filter(|i| corner(*i, n))).collect();
    let hosts = n - drawers;
    if s.inner_drawers > 0 && hosts == 0 {
        notes.push("Không còn khoang nào để đặt ngăn kéo âm".into());
    }
    let mut out = vec![Cabin::default(); n as usize];
    for (at, i) in order.into_iter().enumerate() {
        let (at, c) = (at as i64, &mut out[i as usize]);
        if corner(i, n) && s.modules == 0 && n > k {
            c.w = CORNER_FACE;
        }
        let is_open = at >= drawers && at < drawers + open;
        let front = |shelves, inner, rod| Zone { kind: if is_open { ZoneKind::Open } else { ZoneKind::Door }, n: if is_open { 0 } else { s.doors_per_module }, shelves, inner, rod, ..Zone::default() };
        c.zones = vec![if at < drawers {
            Zone { kind: ZoneKind::Drawer, n: s.drawers_per_module.max(1), ..Zone::default() }
        } else {
            front(s.shelves, (s.inner_drawers + hosts - 1 - (at - drawers)).max(0) / hosts, tiers[0] > 1700 && s.shelves <= 3 && !is_open)
        }];
        if tiers.len() > 1 {
            c.up = vec![front(0, 0, false)];
        }
    }
    out
}

/// Vị trí mọi khoang và ô của tủ thùng cánh mở.
pub fn layout(s: &Spec, w: i64, h: i64) -> Layout {
    let tiers = tiers(s, h);
    let mut notes = Vec::new();
    let usable = w - s.ends[0].lead() - s.ends[1].lead();
    if usable < MIN_CABIN || tiers.iter().any(|t| *t < MIN_ZONE) {
        notes.push(if s.ends.iter().any(|e| e.lead() > 0) {
            format!("Tủ dài {w} mm, trừ góc khuất và nẹp bù chỉ còn {usable} mm nên không làm được cánh: hãy kéo dài tủ hoặc dùng tủ góc L")
        } else {
            format!("Kích thước {w}×{h} mm quá nhỏ cho thùng tủ")
        });
        return Layout { tiers, bays: vec![], notes };
    }
    let cabins = if s.cabins.is_empty() { auto_cabins(s, usable, &tiers, &mut notes) } else { s.cabins.clone() };
    let (widths, tight) = fit_sizes(usable, &cabins.iter().map(|c| c.w).collect::<Vec<_>>(), MIN_CABIN);
    if tight {
        notes.push("Tổng bề rộng các khoang lớn hơn chiều dài tủ nên đã thu nhỏ theo tỉ lệ".into());
    }
    let last = cabins.len() - 1;
    let mut x = s.ends[0].lead();
    let bays = cabins.into_iter().zip(widths).enumerate().map(|(i, (cabin, cw))| {
        let left = if i == 0 && s.ends[0].blind > 0 { s.ends[0].lead() } else { 0 };
        let right = if i == last && s.ends[1].blind > 0 { s.ends[1].lead() } else { 0 };
        let mut y0 = 0;
        let slots = tiers.iter().enumerate().map(|(ti, th)| {
            let zones = match if ti == 0 { &cabin.zones } else { &cabin.up } {
                z if z.is_empty() => vec![Zone { kind: if s.front.is_empty() { ZoneKind::Open } else { ZoneKind::Door }, ..Zone::default() }],
                z => z.clone(),
            };
            let (hs, tight) = fit_sizes(*th, &zones.iter().map(|z| z.h).collect::<Vec<_>>(), MIN_ZONE);
            if tight {
                notes.push(format!("Khoang {}: tổng chiều cao các ô lớn hơn thùng tủ nên đã thu nhỏ theo tỉ lệ", i + 1));
            }
            y0 += th;
            let mut top = y0;
            zones.into_iter().zip(hs).map(|(zone, h)| { top -= h; Slot { y: top, h, zone } }).collect()
        }).collect();
        let b = Bay { x, w: cw, bx: x - left, bw: cw + left + right, cabin, tiers: slots };
        x += cw;
        b
    }).collect();
    Layout { tiers, bays, notes }
}

impl Spec {
    /// Mọi ô khách tự chia.
    pub fn zones(&self) -> impl Iterator<Item = &Zone> {
        self.cabins.iter().flat_map(|c| c.zones.iter().chain(&c.up))
    }
    pub fn has_drawers(&self) -> bool {
        if self.cabins.is_empty() { (self.drawer_modules > 0 && !self.slides()) || self.inner_drawers > 0 } else { self.zones().any(|z| z.kind == ZoneKind::Drawer || z.inner > 0) }
    }
    pub fn has_lift(&self) -> bool {
        !self.slides() && self.zones().any(|z| z.kind == ZoneKind::Lift)
    }
    /// Ván mặt riêng của từng ô, không trùng lặp.
    pub fn other_fronts(&self) -> Vec<&str> {
        let mut v: Vec<&str> = if self.slides() || self.shape != Shape::Box { vec![] } else { self.zones().filter(|z| z.kind.has_front() && !z.front.is_empty() && z.front != self.front).map(|z| z.front.as_str()).collect() };
        v.sort();
        v.dedup();
        v
    }
}

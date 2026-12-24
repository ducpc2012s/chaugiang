//! Thiết kế 3D theo số đo khảo sát: phòng là đa giác kích thước LỌT LÒNG (đúng
//! con số trên thước), đồ gỗ đặt trong phòng là hạng mục có thể sản xuất và báo giá.
//!
//! Toạ độ mặt bằng tính bằng mm, x sang phải, y xuống dưới (như nhìn bản vẽ).

use crate::{calc::*, choices, edit, model::*, money::*, scene};
use rust_decimal::{Decimal, prelude::FromPrimitive};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Res<T = ()> = Result<T, String>;

const MAX_MM: i64 = 30_000;
const MAX_POS: f64 = 1_000_000.0;
/// Tường giữa hai phòng dày tối đa bấy nhiêu thì cửa bên này là cửa của cả bên kia.
const MAX_SHARED_WALL: f64 = 400.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Design {
    #[serde(skip_deserializing)]
    pub id: i64,
    pub name: String,
    pub customer: Customer,
    pub note: String,
    pub rooms: Vec<Room>,
    pub objects: Vec<Object>,
    pub next_id: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Room {
    pub id: u32,
    pub name: String,
    /// Các góc phòng theo mặt trong tường.
    pub pts: Vec<[i64; 2]>,
    pub h: i64,
    /// Bề dày tường, chỉ để dựng hình.
    pub thick: i64,
    pub floor: String,
    pub wall: String,
    pub openings: Vec<Opening>,
    /// Hạng mục hoàn thiện đưa vào báo giá.
    pub finish: Finish,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Finish {
    pub floor: bool,
    pub skirt: bool,
    pub ceiling: bool,
    pub paint: bool,
}

choices!(OpeningKind {
    Door = "di", "Cửa đi";
    Sliding = "lua", "Cửa lùa / ban công";
    Window = "so", "Cửa sổ";
    Hole = "trong", "Ô trống";
});

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    pub id: u32,
    pub kind: OpeningKind,
    /// Tường từ góc `wall` đến góc kế tiếp; `at` là khoảng cách từ góc đó đến mép cửa.
    pub wall: usize,
    pub at: i64,
    pub w: i64,
    pub h: i64,
    pub sill: i64,
    #[serde(default)]
    pub flip: bool,
    #[serde(default)]
    pub out: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Object {
    pub id: u32,
    /// "sp" = sản phẩm gỗ có thể báo giá; còn lại là mã trong `scene::DECOR`.
    pub kind: String,
    pub name: String,
    /// Tâm mặt bằng của vật; `rot` là góc quay theo chiều kim đồng hồ, độ.
    pub x: f64,
    pub y: f64,
    pub z: i64,
    pub rot: f64,
    pub w: i64,
    pub d: i64,
    pub h: i64,
    /// Màu phần chính (cánh) và phần thùng.
    pub color: String,
    pub color2: String,
    /// Bản chụp sản phẩm mẫu lúc đặt, phòng khi mẫu bị xoá khỏi bảng giá.
    pub product: Option<Box<Product>>,
    pub spec: Option<Spec>,
    /// Có mặt đá phía trên.
    pub stone: bool,
    /// Khách tự lo, không đưa vào báo giá.
    pub skip: bool,
}

pub const PRODUCT: &str = "sp";

impl Object {
    fn top(&self) -> i64 {
        self.z + self.h + if self.stone { scene::STONE_T } else { 0 }
    }
    fn label(&self) -> String {
        if !self.name.is_empty() {
            return self.name.clone();
        }
        match &self.product {
            Some(p) => p.name.clone(),
            None => scene::decor(&self.kind).map_or(self.kind.clone(), |d| d.name.into()),
        }
    }
    /// Bốn góc trên mặt bằng, thu vào `inset` mm.
    fn corners(&self, inset: f64) -> [[f64; 2]; 4] {
        let (s, c) = self.rot.to_radians().sin_cos();
        let (a, b) = ((self.w as f64 / 2.0 - inset).max(0.5), (self.d.max(8) as f64 / 2.0 - inset).max(0.5));
        [(-a, -b), (a, -b), (a, b), (-a, b)].map(|(x, z)| [self.x + x * c - z * s, self.y + x * s + z * c])
    }
}

/// Hai hình chữ nhật xoay có chồng lên nhau không (định lý trục phân tách).
fn overlap(a: &[[f64; 2]; 4], b: &[[f64; 2]; 4]) -> bool {
    for q in [a, b] {
        for i in 0..2 {
            let (nx, ny) = (q[i + 1][1] - q[i][1], q[i][0] - q[i + 1][0]);
            let span = |r: &[[f64; 2]; 4]| r.iter().map(|p| p[0] * nx + p[1] * ny).fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
            let ((a0, a1), (b0, b1)) = (span(a), span(b));
            if a1 <= b0 || b1 <= a0 {
                return false;
            }
        }
    }
    true
}

fn dist_to_segment(p: [f64; 2], a: [i64; 2], b: [i64; 2]) -> f64 {
    let (ax, ay, dx, dy) = (a[0] as f64, a[1] as f64, (b[0] - a[0]) as f64, (b[1] - a[1]) as f64);
    let t = (((p[0] - ax) * dx + (p[1] - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
    (p[0] - ax - t * dx).hypot(p[1] - ay - t * dy)
}

/// Số đo một mặt tường: hướng dọc tường, pháp tuyến vào trong phòng, chiều dài.
struct Wall {
    a: [f64; 2],
    u: [f64; 2],
    n: [f64; 2],
    len: f64,
}

/// Một ô mở nhìn từ một mặt tường cụ thể.
struct Hole {
    at: f64,
    w: f64,
    h: i64,
    sill: i64,
}

impl Room {
    fn area2(&self) -> i64 {
        let n = self.pts.len();
        (0..n).map(|i| {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        }).sum()
    }
    fn walls(&self) -> Vec<Wall> {
        let n = self.pts.len();
        let sign = if self.area2() >= 0 { 1.0 } else { -1.0 };
        (0..n).map(|i| {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            let (dx, dy) = ((b[0] - a[0]) as f64, (b[1] - a[1]) as f64);
            let len = dx.hypot(dy).max(1.0);
            let u = [dx / len, dy / len];
            Wall { a: [a[0] as f64, a[1] as f64], u, n: [-u[1] * sign, u[0] * sign], len }
        }).collect()
    }
    fn contains(&self, p: [f64; 2]) -> bool {
        let n = self.pts.len();
        let mut inside = false;
        for i in 0..n {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            let (ay, by) = (a[1] as f64, b[1] as f64);
            if (ay > p[1]) != (by > p[1]) && p[0] < (b[0] - a[0]) as f64 * (p[1] - ay) / (by - ay) + a[0] as f64 {
                inside = !inside;
            }
        }
        inside
    }
    fn edge_dist(&self, p: [f64; 2]) -> f64 {
        let n = self.pts.len();
        (0..n).map(|i| dist_to_segment(p, self.pts[i], self.pts[(i + 1) % n])).fold(f64::MAX, f64::min)
    }
}

/// Diện tích, chu vi… của một phòng.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomSize {
    pub area: Decimal,
    pub perimeter: Decimal,
    /// Diện tích tường đã trừ cửa.
    pub wall: Decimal,
    /// Len chân tường: chu vi trừ các cửa chạm sàn.
    pub skirt: Decimal,
}

/// Cửa trên một mặt tường, gồm cả cửa khai ở phòng bên kia của cùng bức tường.
fn holes(rooms: &[Room], r: usize, wall: usize) -> Vec<Hole> {
    let own = rooms[r].openings.iter().filter(|o| o.wall == wall).map(|o| Hole { at: o.at as f64, w: o.w as f64, h: o.h, sill: o.sill });
    let mut out: Vec<Hole> = own.collect();
    let me = &rooms[r].walls()[wall];
    for (k, other) in rooms.iter().enumerate() {
        if k == r || other.openings.is_empty() {
            continue;
        }
        let ow = other.walls();
        for o in &other.openings {
            let Some(w) = ow.get(o.wall) else { continue };
            // Hai mặt tường quay lưng vào nhau và cách nhau đúng một bề dày tường.
            if w.n[0] * me.n[0] + w.n[1] * me.n[1] > -0.999 {
                continue;
            }
            let gap = (w.a[0] - me.a[0]) * -me.n[0] + (w.a[1] - me.a[1]) * -me.n[1];
            if !(-2.0..=MAX_SHARED_WALL).contains(&gap) {
                continue;
            }
            let s = |t: f64| (w.a[0] + w.u[0] * t - me.a[0]) * me.u[0] + (w.a[1] + w.u[1] * t - me.a[1]) * me.u[1];
            let (p, q) = (s(o.at as f64), s((o.at + o.w) as f64));
            let (lo, hi) = (p.min(q).max(0.0), p.max(q).min(me.len));
            if hi - lo > 1.0 {
                out.push(Hole { at: lo, w: hi - lo, h: o.h, sill: o.sill });
            }
        }
    }
    out
}

pub fn room_size(rooms: &[Room], r: usize) -> RoomSize {
    let room = &rooms[r];
    let mm = |v: f64| Decimal::from_f64(v.round()).unwrap_or_default();
    let (mut per, mut wall, mut skirt) = (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO);
    for (i, w) in room.walls().iter().enumerate() {
        let len = mm(w.len);
        per += len;
        skirt += len;
        wall += len * Decimal::from(room.h);
        for o in holes(rooms, r, i) {
            let ow = mm(o.w);
            wall -= ow * Decimal::from((o.sill + o.h).min(room.h) - o.sill.min(room.h));
            if o.sill == 0 {
                skirt -= ow;
            }
        }
    }
    let k = Decimal::ONE_THOUSAND;
    RoomSize {
        area: round_half_up(Decimal::from(room.area2().abs()) / Decimal::from(2_000_000), 2),
        perimeter: round_half_up(per / k, 2),
        wall: round_half_up((wall / k / k).max(Decimal::ZERO), 2),
        skirt: round_half_up((skirt / k).max(Decimal::ZERO), 2),
    }
}

/// Kiểm tra bản thiết kế giao diện gửi lên trước khi lưu.
pub fn check(d: &mut Design) -> Res {
    let clean = |s: &mut String, max: usize| *s = s.trim().chars().filter(|c| *c == '\n' || !c.is_control()).take(max).collect();
    clean(&mut d.name, 200);
    clean(&mut d.note, 5_000);
    let c = &mut d.customer;
    for s in [&mut c.name, &mut c.phone, &mut c.email, &mut c.address, &mut c.tax_code] {
        clean(s, 300);
    }
    if d.rooms.len() > 60 || d.objects.len() > 1_500 {
        return Err("Mỗi thiết kế tối đa 60 phòng và 1.500 đồ vật".into());
    }
    let size = |v: i64, what: &str| if (1..=MAX_MM).contains(&v) { Ok(()) } else { Err(format!("{what} phải từ 1 đến {MAX_MM} mm")) };
    for r in &mut d.rooms {
        clean(&mut r.name, 100);
        if r.pts.len() < 3 || r.pts.len() > 80 {
            return Err(format!("Phòng “{}” cần từ 3 đến 80 góc", r.name));
        }
        if r.pts.iter().flatten().any(|v| v.abs() > MAX_POS as i64) {
            return Err(format!("Phòng “{}” nằm quá xa", r.name));
        }
        if !(1_000..=12_000).contains(&r.h) || !(30..=600).contains(&r.thick) {
            return Err(format!("Phòng “{}”: trần cao 1.000–12.000 mm, tường dày 30–600 mm", r.name));
        }
        let hex = r.wall.len() == 7 && r.wall.starts_with('#') && r.wall[1..].bytes().all(|b| b.is_ascii_hexdigit());
        if !hex {
            r.wall = "#f2efe9".into();
        }
        for o in &r.openings {
            if o.wall >= r.pts.len() || o.at < -MAX_MM || o.at > MAX_MM * 2 || !(0..=MAX_MM).contains(&o.sill) {
                return Err(format!("Cửa trong “{}” đặt sai vị trí", r.name));
            }
            size(o.w, "Bề rộng cửa")?;
            size(o.h, "Chiều cao cửa")?;
        }
    }
    for o in &mut d.objects {
        clean(&mut o.name, 200);
        if ![o.x, o.y, o.rot].iter().all(|v| v.is_finite() && v.abs() <= MAX_POS) || !(0..=MAX_MM).contains(&o.z) {
            return Err(format!("“{}” đặt sai vị trí", o.label()));
        }
        size(o.w, "Dài")?;
        size(o.h, "Cao")?;
        if !(0..=MAX_MM).contains(&o.d) {
            return Err(format!("Sâu phải từ 0 đến {MAX_MM} mm"));
        }
        if o.kind == PRODUCT {
            if o.product.is_none() {
                return Err("Sản phẩm thiếu dữ liệu mẫu, hãy tải lại trang".into());
            }
            if let Some(s) = &o.spec {
                edit::check_spec(s)?;
            }
        } else if scene::decor(&o.kind).is_none() {
            return Err(format!("Không có mẫu “{}” trong thư viện", o.kind));
        }
    }
    let mut ids: Vec<u32> = d.rooms.iter().flat_map(|r| std::iter::once(r.id).chain(r.openings.iter().map(|o| o.id))).chain(d.objects.iter().map(|o| o.id)).collect();
    ids.sort();
    if ids.windows(2).any(|w| w[0] == w[1]) {
        return Err("Dữ liệu thiết kế bị trùng mã, hãy tải lại trang".into());
    }
    d.next_id = d.next_id.max(ids.last().copied().unwrap_or(0));
    Ok(())
}

// ---------------------------------------------------------------- Khép số đo

#[derive(Clone, Debug, Deserialize)]
pub struct Step {
    /// Chiều dài đo được, mm.
    pub len: i64,
    /// Hướng đi: 0 = phải, 90 = xuống, 180 = trái, 270 = lên.
    pub dir: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Closed {
    pub pts: Vec<[i64; 2]>,
    /// Sai số khép kín trước khi chia, mm.
    pub dx: i64,
    pub dy: i64,
    /// Chiều dài từng tường sau khi chia sai số.
    pub lens: Vec<i64>,
}

/// Chia `total` theo tỷ lệ `weights`, tổng các phần luôn đúng bằng `total`.
fn share(total: i64, weights: &[i64]) -> Vec<i64> {
    let sum: i64 = weights.iter().sum::<i64>().max(1);
    let (mut acc, mut done) = (0, 0);
    weights.iter().map(|w| {
        acc += w;
        let upto = total * acc / sum;
        let part = upto - done;
        done = upto;
        part
    }).collect()
}

/// Khép vòng đo quanh phòng. Tường ngoài thực tế không bao giờ khép đúng từng mm:
/// lệch nhỏ thì chia đều theo chiều dài tường, lệch lớn thì báo để đo lại.
pub fn close(steps: &[Step]) -> Res<Closed> {
    if steps.len() < 3 {
        return Err("Cần đo ít nhất 3 tường".into());
    }
    if steps.len() > 80 || steps.iter().any(|s| !(10..=MAX_MM).contains(&s.len)) {
        return Err(format!("Mỗi tường dài từ 10 đến {MAX_MM} mm"));
    }
    let vec = |s: &Step| -> (i64, i64) {
        match s.dir.rem_euclid(360) {
            0 => (s.len, 0),
            90 => (0, s.len),
            180 => (-s.len, 0),
            270 => (0, -s.len),
            a => {
                let (sin, cos) = (a as f64).to_radians().sin_cos();
                ((s.len as f64 * cos).round() as i64, (s.len as f64 * sin).round() as i64)
            }
        }
    };
    let mut v: Vec<(i64, i64)> = steps.iter().map(vec).collect();
    let (dx, dy) = v.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let per: i64 = steps.iter().map(|s| s.len).sum();
    let limit = (per / 100).clamp(30, 150);
    if dx.abs() > limit || dy.abs() > limit {
        let part = |v: i64, name: &str| (v.abs() > limit).then(|| format!("{name} {} mm", fmt_money(v.abs())));
        let miss = [part(dx, "ngang lệch"), part(dy, "dọc lệch")].into_iter().flatten().collect::<Vec<_>>().join(", ");
        return Err(format!("Các số đo chưa khép kín: {miss} (cho phép {limit} mm). Kiểm tra lại số đo hoặc bấm “Tự khép kín”."));
    }
    // Chỉ chỉnh tường nằm đúng phương cần chỉnh để góc vuông vẫn vuông.
    for (axis, err) in [(0, dx), (1, dy)] {
        let get = |p: &(i64, i64)| if axis == 0 { p.0 } else { p.1 };
        let straight: Vec<usize> = (0..v.len()).filter(|i| get(&v[*i]) != 0 && (if axis == 0 { v[*i].1 } else { v[*i].0 }) == 0).collect();
        let on: Vec<usize> = if straight.is_empty() { (0..v.len()).filter(|i| get(&v[*i]) != 0).collect() } else { straight };
        let w: Vec<i64> = on.iter().map(|i| get(&v[*i]).abs()).collect();
        for (i, part) in on.iter().zip(share(err, &w)) {
            if axis == 0 { v[*i].0 -= part } else { v[*i].1 -= part }
        }
    }
    let mut pts = vec![[0, 0]];
    for p in &v[..v.len() - 1] {
        let l = pts[pts.len() - 1];
        pts.push([l[0] + p.0, l[1] + p.1]);
    }
    let room = Room { pts: pts.clone(), ..Room::default() };
    if room.area2().abs() < 200_000 {
        return Err("Hình khép kín không có diện tích, hãy kiểm tra hướng các tường".into());
    }
    if self_crossing(&pts) {
        return Err("Các tường cắt chéo nhau, hãy kiểm tra hướng đi".into());
    }
    let lens = v.iter().map(|p| ((p.0 as f64).hypot(p.1 as f64)).round() as i64).collect();
    Ok(Closed { pts, dx, dy, lens })
}

fn self_crossing(p: &[[i64; 2]]) -> bool {
    let n = p.len();
    let side = |a: [i64; 2], b: [i64; 2], c: [i64; 2]| ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).signum();
    for i in 0..n {
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]);
            if side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0 {
                return true;
            }
        }
    }
    false
}

// ---------------------------------------------------------------- Hạng mục

/// Vật liệu hoặc chi tiết khác sản phẩm mẫu thì đơn giá niêm yết không còn đúng.
fn same_materials(a: &Spec, b: &Spec) -> bool {
    (a.shape, &a.carcass, &a.front, &a.back, &a.edge, &a.front_edge) == (b.shape, &b.carcass, &b.front, &b.back, &b.edge, &b.front_edge)
        && (&a.hinge, &a.slide, &a.handle, &a.leg, &a.parts, &a.extras) == (&b.hinge, &b.slide, &b.handle, &b.leg, &b.parts, &b.extras)
}

/// Hạng mục báo giá của một sản phẩm đã đặt. Đơn giá lấy theo bảng giá hiện hành.
pub fn item_of(o: &Object, lib: &Library) -> Option<Item> {
    let snap = o.product.as_deref()?;
    let p = lib.products.iter().find(|p| p.id == snap.id).unwrap_or(snap);
    let spec = o.spec.clone().unwrap_or_else(|| p.spec.clone());
    let mut i = Item { w: o.w, d: o.d, h: o.h, spec, name: o.label(), ..edit::item_from(p, 0) };
    if p.cost_mode == CostMode::Spec {
        let other = !same_materials(&i.spec, &p.spec);
        // Bán theo cái mà đổi cỡ, hoặc đổi vật liệu: đơn giá niêm yết không còn đúng, tính từ giá vốn.
        if other || (!p.unit.is_measured() && (o.w, o.d, o.h) != (p.w, p.d, p.h)) {
            i.price_mode = PriceMode::Cost;
        }
        if other {
            i.desc = edit::describe(&i.spec, &lib.book);
        }
        let glass = lib.book.board(&i.spec.front).is_some_and(|b| b.by_area);
        let front = scene::finish_name(&o.color).filter(|_| !i.spec.front.is_empty() && !glass);
        let colors: Vec<String> = match i.spec.shape {
            Shape::Box => [front.map(|c| format!("cánh {}", c.to_lowercase())), scene::finish_name(&o.color2).map(|c| format!("thùng {}", c.to_lowercase()))].into_iter().flatten().collect(),
            _ => front.map(|c| c.to_lowercase()).into_iter().collect(),
        };
        let code = |c: &String| if scene::finish_name(c).is_some() { c.clone() } else { String::new() };
        i.colors = [code(&o.color), code(&o.color2)];
        if !colors.is_empty() {
            i.desc = format!("{}{}Màu: {}", i.desc, if i.desc.is_empty() { "" } else { ". " }, colors.join(", "));
        }
    }
    Some(i)
}

/// Hạng mục báo giá của một phòng.
pub struct RoomItems {
    pub room: Option<u32>,
    pub name: String,
    pub items: Vec<Item>,
}

pub const STONE: &str = "mat-da";
/// (ô chọn, sản phẩm trong bảng giá)
pub const FINISHING: [(&str, &str); 4] = [("floor", "san-go"), ("skirt", "len-chan"), ("ceiling", "tran"), ("paint", "son-tuong")];

fn room_of(d: &Design, o: &Object) -> Option<usize> {
    let p = [o.x, o.y];
    d.rooms.iter().position(|r| r.contains(p)).or_else(|| {
        let near = d.rooms.iter().enumerate().map(|(i, r)| (i, r.edge_dist(p))).min_by(|a, b| a.1.total_cmp(&b.1))?;
        (near.1 <= 600.0).then_some(near.0)
    })
}

/// Gom các vật đã đặt thành hạng mục theo từng phòng; vật giống hệt nhau thành một dòng.
pub fn items(d: &Design, lib: &Library) -> Vec<RoomItems> {
    let mut out: Vec<RoomItems> = d.rooms.iter().map(|r| RoomItems { room: Some(r.id), name: r.name.clone(), items: vec![] }).collect();
    out.push(RoomItems { room: None, name: "Chưa xếp phòng".into(), items: vec![] });
    let mut stone: BTreeMap<usize, (i64, Vec<String>)> = BTreeMap::new();
    for o in d.objects.iter().filter(|o| o.kind == PRODUCT && !o.skip) {
        let Some(new) = item_of(o, lib) else { continue };
        let at = room_of(d, o).unwrap_or(d.rooms.len());
        let src = format!("o{}", o.id);
        let list = &mut out[at].items;
        match list.iter_mut().find(|i| Item { count: 1, src: vec![], ..(**i).clone() } == new) {
            Some(i) => {
                i.count += 1;
                i.src.push(src);
            }
            None => list.push(Item { src: vec![src], ..new }),
        }
        if o.stone {
            let e = stone.entry(at).or_default();
            e.0 += o.w;
            e.1.push(format!("s{}", o.id));
        }
    }
    let direct = |pid: &str, qty: Decimal, src: Vec<String>| {
        let p = lib.products.iter().find(|p| p.id == pid)?;
        Some(Item { w: 0, d: 0, h: 0, qty: Some(qty), src, ..edit::item_from(p, 0) })
    };
    for (at, (w, src)) in stone {
        out[at].items.extend(direct(STONE, Decimal::from(w) / Decimal::ONE_THOUSAND, src));
    }
    for (n, r) in d.rooms.iter().enumerate() {
        let (s, f) = (room_size(&d.rooms, n), &r.finish);
        for ((key, pid), (on, qty)) in FINISHING.iter().zip([(f.floor, s.area), (f.skirt, s.skirt), (f.ceiling, s.area), (f.paint, s.wall)]) {
            if on && !qty.is_zero() {
                out[n].items.extend(direct(pid, qty, vec![format!("r{}.{key}", r.id)]));
            }
        }
    }
    out.retain(|r| !r.items.is_empty());
    out
}

// ------------------------------------------------------- Báo giá từ thiết kế

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Changes {
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
}

impl Changes {
    pub fn any(&self) -> bool {
        *self != Changes::default()
    }
}

/// Đưa thiết kế vào báo giá. Dòng nhập tay giữ nguyên; dòng sinh từ thiết kế chỉ
/// đổi những ô mà THIẾT KẾ đã đổi kể từ lần trước, nên tên, quy cách, đơn giá đã
/// sửa tay trên báo giá không bị ghi đè.
pub fn apply(d: &Design, lib: &Library, q: &mut Quote) -> Res<Changes> {
    let mut done = Changes::default();
    let fresh = q.items().next().is_none();
    q.book.merge_missing(&lib.book);
    if fresh {
        q.sections.clear();
    }
    let mut kept: Vec<u32> = Vec::new();
    for g in items(d, lib) {
        let sec = match q.sections.iter().position(|s| s.room == g.room && (g.room.is_some() || s.name == g.name)) {
            Some(n) => n,
            None => {
                let id = q.new_id();
                q.sections.push(Section { id, name: g.name.clone(), items: vec![], room: g.room });
                q.sections.len() - 1
            }
        };
        if q.sections[sec].name != g.name {
            q.sections[sec].name = g.name.clone();
        }
        for new in g.items {
            let clean = Item { src: vec![], base: None, id: 0, ..new.clone() };
            let old = q.sections.iter().enumerate()
                .flat_map(|(s, sec)| sec.items.iter().enumerate().map(move |(n, i)| (s, n, i)))
                .filter(|(_, _, i)| !kept.contains(&i.id))
                .map(|(s, n, i)| (s, n, i.src.iter().filter(|x| new.src.contains(x)).count()))
                .filter(|x| x.2 > 0)
                .max_by_key(|x| (x.2, std::cmp::Reverse((x.0, x.1))));
            let id = match old {
                Some((s, n, _)) => {
                    let cur = q.sections[s].items[n].clone();
                    let mut m = cur.clone();
                    let base = cur.base.as_deref().cloned().unwrap_or_else(|| clean.clone());
                    macro_rules! follow { ($($f:ident),+) => { $(if clean.$f != base.$f { m.$f = clean.$f.clone(); })+ } }
                    // Đơn giá niêm yết không theo bảng giá mới: báo giá giữ giá lúc lập.
                    follow!(name, desc, w, d, h, count, unit, price_mode, cost_mode, spec, qty, colors);
                    (m.src, m.base) = (new.src.clone(), Some(Box::new(clean)));
                    if (Item { src: vec![], base: None, ..m.clone() }) != (Item { src: vec![], base: None, ..cur }) || s != sec {
                        done.updated += 1;
                    }
                    let id = m.id;
                    if s == sec {
                        q.sections[s].items[n] = m;
                    } else {
                        q.sections[s].items.remove(n);
                        q.sections[sec].items.push(m);
                    }
                    id
                }
                None => {
                    let id = q.new_id();
                    q.sections[sec].items.push(Item { id, base: Some(Box::new(clean)), ..new });
                    done.added += 1;
                    id
                }
            };
            kept.push(id);
        }
    }
    for s in &mut q.sections {
        let n = s.items.len();
        s.items.retain(|i| i.src.is_empty() || kept.contains(&i.id));
        done.removed += n - s.items.len();
    }
    let rooms: Vec<u32> = d.rooms.iter().map(|r| r.id).collect();
    q.sections.retain(|s| !s.items.is_empty() || s.room.is_none_or(|r| rooms.contains(&r)));
    if q.items().count() > 500 {
        return Err("Thiết kế có hơn 500 dòng hạng mục, hãy tách thành nhiều thiết kế".into());
    }
    for (cur, new) in [(&mut q.customer.name, &d.customer.name), (&mut q.customer.phone, &d.customer.phone), (&mut q.customer.address, &d.customer.address), (&mut q.project, &d.name)] {
        if cur.is_empty() {
            *cur = new.clone();
        }
    }
    Ok(done)
}

/// Báo giá tạm trong bộ nhớ, để tính tiền và dự trù vật tư ngay trên thiết kế.
pub fn preview(d: &Design, lib: &Library, set: &Settings) -> Quote {
    let date = crate::store::today();
    let mut q = Quote {
        id: 0, number: d.name.clone(), revision: 1, status: Status::Draft, date, valid_days: set.valid_days, customer: Customer::default(),
        project: String::new(), sales: String::new(), sections: vec![], discount: Discount::Percent(Decimal::ZERO), vat: None, payments: vec![],
        terms: String::new(), book: lib.book.clone(), next_id: 0, design: Some(d.id),
    };
    for g in items(d, lib) {
        let id = q.new_id();
        let items = g.items.into_iter().map(|i| Item { id: q.new_id(), ..i }).collect();
        q.sections.push(Section { id, name: g.name, items, room: g.room });
    }
    q
}

// ---------------------------------------------------------------- Cảnh báo

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Warning {
    /// Mã các vật liên quan, để giao diện tô đỏ và bấm vào là tới.
    pub ids: Vec<u32>,
    pub text: String,
}

pub fn warnings(d: &Design) -> Vec<Warning> {
    let mut out = Vec::new();
    let mut warn = |ids: &[u32], text: String| out.push(Warning { ids: ids.to_vec(), text });
    let near = |a: &Object, b: &Object| (a.x - b.x).hypot(a.y - b.y) < ((a.w + a.d + b.w + b.d) as f64);
    for o in &d.objects {
        let solid = o.kind == PRODUCT || !scene::is_soft(&o.kind);
        let Some(n) = room_of(d, o) else {
            warn(&[o.id], format!("{} nằm ngoài các phòng", o.label()));
            continue;
        };
        let r = &d.rooms[n];
        if o.kind == PRODUCT && o.top() > r.h {
            warn(&[o.id], format!("{} cao hơn trần {} mm", o.label(), o.top() - r.h));
        }
        if o.kind == PRODUCT {
            let through = o.corners(0.0).iter().filter(|c| !r.contains(**c)).map(|c| r.edge_dist(*c)).fold(0.0, f64::max);
            if through > 5.0 {
                warn(&[o.id], format!("{} xuyên tường {} mm", o.label(), through.round()));
            }
            // Cửa bị tủ che.
            let body = o.corners(5.0);
            for (k, w) in r.walls().iter().enumerate() {
                for hole in holes(&d.rooms, n, k) {
                    if o.z >= hole.sill + hole.h - 20 || o.top() <= hole.sill + 20 {
                        continue;
                    }
                    let reach = if hole.sill == 0 { 600.0 } else { 60.0 };
                    let p = |t: f64, m: f64| [w.a[0] + w.u[0] * t + w.n[0] * m, w.a[1] + w.u[1] * t + w.n[1] * m];
                    let zone = [p(hole.at + 10.0, 1.0), p(hole.at + hole.w - 10.0, 1.0), p(hole.at + hole.w - 10.0, reach), p(hole.at + 10.0, reach)];
                    if overlap(&body, &zone) {
                        warn(&[o.id], format!("{} {}", o.label(), if hole.sill == 0 { "chắn lối cửa đi" } else { "che cửa sổ" }));
                    }
                }
            }
        }
        for b in &d.objects {
            if o.kind == PRODUCT && scene::is_point(&b.kind) && near(o, b) && b.z + b.h > o.z && b.z < o.top() {
                // Điểm chờ nằm sát tường nên nới vùng xét ra sau lưng tủ.
                let tip = Object { d: b.d + 60, ..b.clone() };
                if overlap(&o.corners(3.0), &tip.corners(0.0)) {
                    warn(&[o.id, b.id], format!("{} nằm sau {}: cần khoét hậu hoặc dời điểm chờ", b.label(), o.label()));
                }
            }
            let pair = solid && b.id > o.id && (b.kind == PRODUCT || !scene::is_soft(&b.kind)) && (o.kind == PRODUCT || b.kind == PRODUCT);
            if pair && near(o, b) && o.top() > b.z + 2 && b.top() > o.z + 2 && overlap(&o.corners(1.5), &b.corners(1.5)) {
                warn(&[o.id, b.id], format!("{} chồng lên {}", o.label(), b.label()));
            }
        }
    }
    for r in &d.rooms {
        let walls = r.walls();
        for o in &r.openings {
            if o.at < 0 || (o.at + o.w) as f64 > walls[o.wall].len + 1.0 {
                warn(&[o.id], format!("{} trong {} rộng quá bức tường", o.kind.label(), r.name));
            }
            if o.sill + o.h > r.h {
                warn(&[o.id], format!("{} trong {} cao hơn trần", o.kind.label(), r.name));
            }
        }
        if self_crossing(&r.pts) {
            warn(&[r.id], format!("Tường của {} cắt chéo nhau nên diện tích chưa đúng", r.name));
        }
    }
    out
}

/// Mọi số liệu tính được từ thiết kế, cho khung bên phải.
pub fn info(d: &Design, lib: &Library, set: &Settings) -> Value {
    let q = preview(d, lib, set);
    let c = calc_quote(&q);
    let dp = q.book.rates.qty_dp;
    let mut objects = serde_json::Map::new();
    let mut lines = Vec::new();
    for s in &q.sections {
        let rows: Vec<Value> = s.items.iter().map(|i| {
            let k = &c.items[&i.id];
            let own: Vec<u32> = i.src.iter().filter_map(|x| x.strip_prefix('o')?.parse().ok()).collect();
            // Lời nhắc về lãi chỉ hiện ở phần nội bộ.
            let (inner, notes): (Vec<_>, Vec<_>) = k.warnings.iter().cloned().partition(|w| w.starts_with("Lãi") || w.starts_with("Đang lỗ"));
            let row = json!({
                "name": i.name, "count": i.count, "unit": i.unit.short(), "ids": own, "notes": notes, "inner": inner,
                "qty": if i.unit.is_measured() { fmt_fixed(k.qty, dp) } else { fmt_dec(k.qty) },
                "price": fmt_money(k.unit_price), "amount": fmt_money(k.amount), "from_cost": i.price_mode == PriceMode::Cost,
                "margin": k.margin().map(fmt_dec), "low": k.margin().is_some_and(|m| m < q.book.rates.min_margin_pct),
            });
            for id in own {
                objects.insert(id.to_string(), row.clone());
            }
            row
        }).collect();
        lines.push(json!({ "room": s.name, "sum": fmt_money(c.sections[&s.id]), "rows": rows }));
    }
    let rooms: serde_json::Map<String, Value> = d.rooms.iter().enumerate().map(|(n, r)| {
        let s = room_size(&d.rooms, n);
        let f = |v: Decimal| fmt_fixed(v, 2);
        (r.id.to_string(), json!({ "area": f(s.area), "perimeter": f(s.perimeter), "wall": f(s.wall), "skirt": f(s.skirt) }))
    }).collect();
    let area: Decimal = (0..d.rooms.len()).map(|n| room_size(&d.rooms, n).area).sum();
    let missing_stone = d.objects.iter().any(|o| o.stone && !o.skip) && !lib.products.iter().any(|p| p.id == STONE);
    let mut warns = warnings(d);
    if missing_stone {
        warns.push(Warning { ids: vec![], text: "Bảng giá không còn mục “Mặt đá bếp” nên mặt đá chưa được tính tiền".into() });
    }
    json!({ "rooms": rooms, "objects": objects, "lines": lines, "subtotal": fmt_money(c.subtotal), "area": fmt_fixed(area, 2), "warnings": warns, "margin": c.margin().map(fmt_dec) })
}

// ---------------------------------------------------------------- Căn hộ mẫu

/// Căn hộ mẫu để người mới xem thử và tập chỉnh.
pub fn sample(lib: &Library) -> Design {
    let mut d = Design { name: "Căn hộ mẫu 2 phòng ngủ".into(), next_id: 100, ..Design::default() };
    let mut id = 0;
    let mut next = || { id += 1; id };
    let mut room = |name: &str, (x, y, w, l): (i64, i64, i64, i64), floor: &str, wall: &str, doors: &[(OpeningKind, usize, i64, i64, i64, i64)]| {
        let rid = next();
        d.rooms.push(Room {
            id: rid, name: name.into(), pts: vec![[x, y], [x + w, y], [x + w, y + l], [x, y + l]], h: 2700, thick: 100, floor: floor.into(), wall: wall.into(),
            openings: doors.iter().map(|&(kind, wall, at, w, h, sill)| Opening { id: next(), kind, wall, at, w, h, sill, flip: false, out: false }).collect(),
            finish: Finish::default(),
        });
    };
    use OpeningKind::*;
    // Tường 0 = trên, 1 = phải, 2 = dưới, 3 = trái (đi theo chiều kim đồng hồ).
    room("Khách & bếp", (0, 0, 7000, 3800), "go-soi", "#f2eee6", &[(Sliding, 3, 700, 2400, 2300, 0), (Door, 1, 2750, 900, 2150, 0)]);
    room("Phòng ngủ Master", (0, 3900, 3600, 3400), "go-soi", "#e9e4da", &[(Door, 0, 2600, 800, 2150, 0), (Window, 3, 900, 1600, 1400, 900)]);
    room("Phòng ngủ 2", (3700, 3900, 3300, 3400), "go-soi", "#dfe5e1", &[(Door, 0, 100, 800, 2150, 0), (Window, 2, 1000, 1400, 1400, 900)]);
    room("Vệ sinh", (7100, 0, 1900, 2600), "gach-xam", "#e3e6e6", &[(Door, 3, 150, 700, 2100, 0)]);
    let mut oid = 100;
    // (mã, tâm x, tâm y, góc quay, cao độ, dài, sâu, cao, màu cánh)
    let mut put = |kind: &str, x: f64, y: f64, rot: f64, z: Option<i64>, size: Option<[i64; 3]>, color: &str| {
        oid += 1;
        let o = if let Some(e) = scene::decor(kind) {
            let [w, dd, h] = size.unwrap_or(e.size);
            Object { kind: kind.into(), w, d: dd, h, z: z.unwrap_or(e.z), color: if color.is_empty() { e.color.into() } else { color.into() }, ..Object::default() }
        } else {
            let Some(p) = lib.products.iter().find(|p| p.id == kind) else { return };
            let [w, dd, h] = size.unwrap_or([p.w, p.d, p.h]);
            Object {
                kind: PRODUCT.into(), w, d: dd, h, z: z.unwrap_or(p.elev), color: if color.is_empty() { "soi".into() } else { color.into() }, color2: "trang".into(),
                product: Some(Box::new(p.clone())), stone: p.spec.top_rails, ..Object::default()
            }
        };
        d.objects.push(Object { id: oid, x, y, rot, ..o });
    };
    put("bep-duoi", 5500.0, 300.0, 0.0, None, Some([3000, 600, 810]), "xanh-reu");
    put("bep-tren", 5500.0, 175.0, 0.0, None, Some([3000, 350, 800]), "soi");
    put("kinh-op", 5500.0, 4.0, 0.0, None, Some([3000, 0, 600]), "");
    put("tu-lanh", 3530.0, 360.0, 0.0, None, None, "");
    put("bep-tu", 6300.0, 310.0, 0.0, None, None, "");
    put("chau", 4700.0, 310.0, 0.0, None, None, "");
    put("ban-an", 5500.0, 2500.0, 0.0, None, None, "");
    for (x, y, r) in [(5100.0, 1900.0, 0.0), (5900.0, 1900.0, 0.0), (5100.0, 3100.0, 180.0), (5900.0, 3100.0, 180.0)] {
        put("ghe-an", x, y, r, None, None, "");
    }
    put("den-tha", 5500.0, 2500.0, 0.0, None, None, "");
    put("ke-tv", 1700.0, 200.0, 0.0, None, Some([2200, 400, 400]), "oc-cho");
    put("tv", 1700.0, 35.0, 0.0, None, None, "");
    put("tham", 1350.0, 2150.0, 0.0, None, Some([2300, 1500, 12]), "");
    put("sofa", 1300.0, 3250.0, 180.0, None, None, "");
    put("ban-tra", 1350.0, 2100.0, 0.0, None, Some([1000, 550, 400]), "");
    put("tu-giay", 5650.0, 3625.0, 180.0, None, Some([1200, 350, 1200]), "soi");
    put("cay", 300.0, 300.0, 0.0, None, Some([500, 500, 1300]), "");
    put("tu-ao", 1300.0, 7000.0, 180.0, None, Some([2600, 600, 2400]), "soi");
    put("giuong", 2575.0, 5450.0, 90.0, None, None, "oc-cho");
    put("tab", 3400.0, 6500.0, 90.0, None, None, "oc-cho");
    put("rem", 70.0, 5600.0, 270.0, None, Some([2200, 140, 2600]), "");
    put("tu-ao", 6700.0, 6300.0, 90.0, None, Some([2000, 600, 2400]), "xanh-bac");
    put("giuong-12", 4750.0, 6275.0, 180.0, None, None, "tan-bi");
    put("ban", 6300.0, 4200.0, 0.0, None, None, "tan-bi");
    put("ghe-xoay", 6300.0, 4750.0, 180.0, None, None, "");
    put("may-tinh", 6300.0, 4050.0, 0.0, None, None, "");
    put("tu-lavabo", 8750.0, 700.0, 90.0, None, None, "soi");
    put("lavabo", 8800.0, 700.0, 90.0, None, None, "");
    put("bon-cau", 8650.0, 1600.0, 90.0, None, None, "");
    d.next_id = oid;
    d
}

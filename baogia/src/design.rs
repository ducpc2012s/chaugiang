//! Thiết kế 3D theo số đo khảo sát: phòng là đa giác kích thước LỌT LÒNG (đúng
//! con số trên thước), đồ gỗ đặt trong phòng là hạng mục có thể sản xuất và báo giá.
//!
//! Toạ độ mặt bằng tính bằng mm, x sang phải, y xuống dưới (như nhìn bản vẽ).

use crate::{calc::*, catalog, choices, edit, model::*, money::*, scene};
use rust_decimal::{Decimal, prelude::FromPrimitive};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Res<T = ()> = Result<T, String>;

const MAX_MM: i64 = 30_000;
const MAX_POS: f64 = 1_000_000.0;
/// Tường giữa hai phòng dày tối đa bấy nhiêu thì cửa bên này là cửa của cả bên kia.
const MAX_SHARED_WALL: f64 = MAX_THICK as f64;
/// Bề dày tường cho phép.
const MIN_THICK: i64 = 30;
const MAX_THICK: i64 = 600;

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
    /// Tường tự do: vách ngăn, tường lửng… không cần khép thành phòng.
    pub walls: Vec<FreeWall>,
    pub next_id: u32,
}

/// Một đoạn tường tự do theo tim tường. Cửa dùng `wall = 0`, đo từ đầu `a`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FreeWall {
    pub id: u32,
    pub a: [i64; 2],
    pub b: [i64; 2],
    pub h: i64,
    pub thick: i64,
    /// Độ vồng của tường cong tại giữa dây cung `a`–`b`, dương là vồng sang phải khi đi từ `a` tới `b`; 0 = thẳng.
    pub arc: i64,
    /// Màu sơn, như `Room.wall`.
    pub wall: String,
    pub openings: Vec<Opening>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Room {
    pub id: u32,
    pub name: String,
    /// Các góc phòng theo mặt trong tường.
    pub pts: Vec<[i64; 2]>,
    pub h: i64,
    /// Bề dày tường.
    pub thick: i64,
    /// Bề dày riêng từng tường, 0 hoặc thiếu = theo `thick`.
    pub wt: Vec<i64>,
    /// Độ vồng từng tường, như `FreeWall.arc`; 0 hoặc thiếu = thẳng.
    pub arc: Vec<i64>,
    pub floor: String,
    pub wall: String,
    pub openings: Vec<Opening>,
    /// Hạng mục hoàn thiện đưa vào báo giá.
    pub finish: Finish,
    /// Sản phẩm cụ thể cho từng hạng mục hoàn thiện phòng; rỗng = dùng mặc định theo `MaterialBindings` và loại sàn.
    #[serde(default)]
    pub finish_ids: FinishIds,
    pub ceil: Ceil,
}

/// Sản phẩm hoàn thiện gắn riêng cho một phòng (rỗng = tự chọn theo bảng giá & vật liệu sàn).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinishIds {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub floor: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub skirt: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ceiling: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub paint: String,
}

/// Trần giật cấp: viền quanh tường hạ xuống `drop`, rộng `border`. `drop` = 0 là trần phẳng.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ceil {
    pub drop: i64,
    pub border: i64,
    /// Có khe hở và đèn LED hắt chạy theo mép viền.
    pub led: bool,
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
    /// Số cánh; 0 = tự chọn theo bề rộng.
    #[serde(default)]
    pub leaves: u8,
    /// Màu cánh, khung; rỗng = màu mặc định của loại cửa.
    #[serde(default)]
    pub color: String,
}

fn size(v: i64, what: &str) -> Result<(), String> {
    if (1..=MAX_MM).contains(&v) { Ok(()) } else { Err(format!("{what} phải từ 1 đến {MAX_MM} mm")) }
}

impl Opening {
    fn check(&mut self, book: &PriceBook) -> Result<(), String> {
        size(self.w, "Bề rộng cửa")?;
        size(self.h, "Chiều cao cửa")?;
        if self.leaves > 8 {
            return Err("Cửa có tối đa 8 cánh".into());
        }
        if !book.has_color(&self.color) {
            self.color.clear();
        }
        Ok(())
    }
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
    /// Mã sản phẩm mặt đá cụ thể; rỗng = dùng `MaterialBindings::stone_product`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stone_id: String,
    /// Khách tự lo, không đưa vào báo giá.
    pub skip: bool,
    /// Tủ vuông góc đang ghép ở đầu trái, đầu phải; 0 = không ghép. Giao diện tự cập nhật khi dời tủ.
    pub link: [u32; 2],
    /// Bề rộng nẹp bù ở góc; 0 = mức chuẩn.
    pub trim: i64,
    /// Không tự ghép góc với tủ khác.
    pub solo: bool,
    /// Mã nhóm combo nhẹ (rỗng = tủ lẻ). Mọi tủ cùng nhóm vẫn chỉnh độc lập, đồng thời hỗ trợ thao tác cả bộ.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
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
    /// Sâu nhánh nếu là tủ góc chữ L.
    fn arm(&self) -> Option<i64> {
        let p = self.product.as_deref().filter(|p| self.kind == PRODUCT && p.cost_mode == CostMode::Spec)?;
        self.spec.as_ref().unwrap_or(&p.spec).arm_in(self.w, self.d)
    }
    /// Chân đế trên mặt bằng, thu vào `inset` mm: một hình chữ nhật, tủ góc là hai.
    fn feet(&self, inset: f64) -> Vec<[[f64; 2]; 4]> {
        let (s, c) = self.rot.to_radians().sin_cos();
        let (a, b) = (self.w as f64 / 2.0, self.d.max(8) as f64 / 2.0);
        let rects = match self.arm() {
            Some(m) => vec![(-a, -b, a, m as f64 - b), (-a, -b, m as f64 - a, b)],
            None => vec![(-a, -b, a, b)],
        };
        rects.into_iter().map(|(x0, z0, x1, z1)| {
            let (i, j) = (inset.min((x1 - x0) / 2.0 - 0.5), inset.min((z1 - z0) / 2.0 - 0.5));
            [(x0 + i, z0 + j), (x1 - i, z0 + j), (x1 - i, z1 - j), (x0 + i, z1 - j)].map(|(x, z)| [self.x + x * c - z * s, self.y + x * s + z * c])
        }).collect()
    }
    /// Dải 60 mm trước mặt cánh, nơi cánh và tay nắm bắt đầu mở; đã trừ góc khuất và nẹp bù. Chỉ xét tủ cánh mở.
    fn doorway(&self) -> Option<[[f64; 2]; 4]> {
        let p = self.product.as_deref().filter(|p| self.kind == PRODUCT && p.cost_mode == CostMode::Spec)?;
        let s = self.spec.as_ref().unwrap_or(&p.spec);
        if s.shape != Shape::Box || s.slides() || s.front.is_empty() {
            return None;
        }
        let (a, b) = (self.w as f64 / 2.0, self.d as f64 / 2.0);
        let (x0, x1) = (s.ends[0].lead() as f64 - a - 25.0, a + 25.0 - s.ends[1].lead() as f64);
        let (sn, c) = self.rot.to_radians().sin_cos();
        Some([(x0, b), (x1, b), (x1, b + 60.0), (x0, b + 60.0)].map(|(x, z)| [self.x + x * c - z * sn, self.y + x * sn + z * c]))
    }
    /// Tủ âm tường: thân nằm trong hốc tường, chỉ mặt trước quay ra phòng.
    fn sunk(&self) -> bool {
        self.product.as_deref().filter(|p| self.kind == PRODUCT && p.cost_mode == CostMode::Spec).is_some_and(|p| {
            let s = self.spec.as_ref().unwrap_or(&p.spec);
            s.shape == Shape::Box && s.recess > 0
        })
    }
    /// Điểm giữa mặt trước, dời ra `by` mm.
    fn front(&self, by: f64) -> P2 {
        let (s, c) = self.rot.to_radians().sin_cos();
        let z = self.d.max(8) as f64 / 2.0 + by;
        [self.x - z * s, self.y + z * c]
    }
    fn hits(&self, other: &Object, inset: f64) -> bool {
        let b = other.feet(inset);
        self.feet(inset).iter().any(|p| b.iter().any(|q| overlap(p, q)))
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

fn dist_to_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (ax, ay, dx, dy) = (a[0], a[1], b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - ax) * dx + (p[1] - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
    (p[0] - ax - t * dx).hypot(p[1] - ay - t * dy)
}

/// Số đo một mặt tường: hướng dọc tường, pháp tuyến vào trong phòng, chiều dài.
struct Wall {
    /// Số thứ tự tường gốc: tường cong được chia thành nhiều đoạn ngắn cùng số.
    i: usize,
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

type P2 = [f64; 2];

fn poly_contains(poly: &[P2], p: P2) -> bool {
    let n = poly.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}

fn poly_dist(poly: &[P2], p: P2) -> f64 {
    let n = poly.len();
    (0..n).map(|i| dist_to_segment(p, poly[i], poly[(i + 1) % n])).fold(f64::MAX, f64::min)
}

fn whole(p: &[P2]) -> Vec<[i64; 2]> {
    p.iter().map(|q| q.map(|v| v.round() as i64)).collect()
}

fn poly_area(p: &[P2]) -> f64 {
    signed_area2(p).abs() / 2.0
}

fn poly_len(p: &[P2]) -> f64 {
    (0..p.len()).map(|i| (p[(i + 1) % p.len()][0] - p[i][0]).hypot(p[(i + 1) % p.len()][1] - p[i][1])).sum()
}

/// Diện tích phần của `base` (nằm trong `also` nếu có) không bị `cuts` chiếm. Quét ngang từng dải giữa các đỉnh
/// và giao điểm nên đúng tuyệt đối với cạnh thẳng, kể cả khi các hình chồng lên nhau.
fn net_area(base: &[P2], also: Option<&[P2]>, cuts: &[&[P2]]) -> f64 {
    let all: Vec<&[P2]> = std::iter::once(base).chain(also).chain(cuts.iter().copied()).collect();
    let edges: Vec<(P2, P2)> = all.iter().flat_map(|p| (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()]))).collect();
    let mut ys: Vec<f64> = edges.iter().map(|e| e.0[1]).collect();
    for (i, (a, b)) in edges.iter().enumerate() {
        for (c, d) in &edges[i + 1..] {
            let (r, q) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
            let den = r[0] * q[1] - r[1] * q[0];
            if den.abs() > 1e-9 {
                let t = ((c[0] - a[0]) * q[1] - (c[1] - a[1]) * q[0]) / den;
                let v = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den;
                if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&v) {
                    ys.push(a[1] + r[1] * t);
                }
            }
        }
    }
    ys.sort_by(f64::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let spans = |p: &[P2], y: f64| -> Vec<(f64, f64)> {
        let mut xs: Vec<f64> = (0..p.len()).filter_map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            ((a[1] > y) != (b[1] > y)).then(|| (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0])
        }).collect();
        xs.sort_by(f64::total_cmp);
        xs.chunks_exact(2).map(|c| (c[0], c[1])).collect()
    };
    ys.windows(2).map(|w| {
        let y = (w[0] + w[1]) / 2.0;
        let mut keep = spans(base, y);
        if let Some(p) = also {
            keep = keep.iter().flat_map(|k| spans(p, y).into_iter().map(move |s| (k.0.max(s.0), k.1.min(s.1)))).filter(|k| k.1 > k.0).collect();
        }
        for c in cuts {
            for (lo, hi) in spans(c, y) {
                keep = keep.into_iter().flat_map(|(a, b)| [(a, b.min(lo)), (a.max(hi), b)]).filter(|k| k.1 > k.0).collect();
            }
        }
        keep.iter().map(|k| k.1 - k.0).sum::<f64>() * (w[1] - w[0])
    }).sum()
}

/// Chia cung tròn dây `a`–`b`, độ vồng `s` thành các đoạn 1°: trả điểm đầu và các điểm giữa, không gồm `b`.
/// Sai số so với cung thật dưới 0,006 %.
fn arc_points(a: P2, b: P2, s: f64) -> Vec<P2> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let c = dx.hypot(dy);
    if s == 0.0 || c < 1.0 {
        return vec![a];
    }
    let turn = 4.0 * (2.0 * s.abs() / c).atan();
    let radius = (c * c / 4.0 + s * s) / (2.0 * s);
    let n = [-dy / c, dx / c];
    // Tâm nằm trên trung trực, `radius` mang dấu của độ vồng.
    let o = [(a[0] + b[0]) / 2.0 + n[0] * (s - radius), (a[1] + b[1]) / 2.0 + n[1] * (s - radius)];
    let steps = (turn.to_degrees().ceil() as usize).max(2);
    let v = [a[0] - o[0], a[1] - o[1]];
    (0..steps).map(|k| {
        let (sin, cos) = (-s.signum() * turn * k as f64 / steps as f64).sin_cos();
        [o[0] + v[0] * cos - v[1] * sin, o[1] + v[0] * sin + v[1] * cos]
    }).collect()
}

fn signed_area2(p: &[P2]) -> f64 {
    let n = p.len();
    (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum()
}

impl Room {
    fn arc_of(&self, i: usize) -> i64 {
        self.arc.get(i).copied().unwrap_or(0)
    }
    fn thick_of(&self, i: usize) -> f64 {
        self.wt.get(i).copied().filter(|t| *t > 0).unwrap_or(self.thick) as f64
    }
    /// Hai lần diện tích có dấu; phòng tường thẳng thì đúng tuyệt đối.
    fn area2(&self) -> i64 {
        if self.arc.iter().any(|s| *s != 0) {
            return signed_area2(&self.poly()).round() as i64;
        }
        let n = self.pts.len();
        (0..n).map(|i| {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        }).sum()
    }
    /// Đường bao với tường cong chia thành đoạn ngắn, kèm số thứ tự tường bắt đầu tại mỗi đỉnh.
    fn outline(&self) -> Vec<(usize, P2)> {
        let n = self.pts.len();
        let f = |i: usize| self.pts[i % n].map(|v| v as f64);
        (0..n).flat_map(|i| arc_points(f(i), f(i + 1), self.arc_of(i) as f64).into_iter().map(move |p| (i, p))).collect()
    }
    fn poly(&self) -> Vec<P2> {
        self.outline().into_iter().map(|p| p.1).collect()
    }
    /// Các mặt tường, thứ tự khớp với `poly`.
    fn walls(&self) -> Vec<Wall> {
        let p = self.outline();
        let sign = if self.area2() >= 0 { 1.0 } else { -1.0 };
        (0..p.len()).map(|k| Self::side(p[k].0, p[k].1, p[(k + 1) % p.len()].1, sign)).collect()
    }
    /// Tường gốc thứ `i`; tường cong thì là dây cung.
    fn wall(&self, i: usize) -> Option<Wall> {
        let f = |i: usize| self.pts[i % self.pts.len()].map(|v| v as f64);
        (i < self.pts.len()).then(|| Self::side(i, f(i), f(i + 1), if self.area2() >= 0 { 1.0 } else { -1.0 }))
    }
    fn side(i: usize, a: P2, b: P2, sign: f64) -> Wall {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy);
        let len = if len > 0.0 { len } else { 1.0 };
        let u = [dx / len, dy / len];
        Wall { i, a, u, n: [-u[1] * sign, u[0] * sign], len }
    }
    fn contains(&self, p: P2) -> bool {
        poly_contains(&self.poly(), p)
    }
    fn edge_dist(&self, p: P2) -> f64 {
        poly_dist(&self.poly(), p)
    }
    /// Đường bao dời vào trong, mỗi tường một khoảng `by(tường)` mm (âm = nở ra ngoài).
    fn shifted(&self, by: impl Fn(usize) -> f64) -> Vec<P2> {
        let w = self.walls();
        let n = w.len();
        let mut out: Vec<P2> = (0..n).map(|k| {
            let (p, q) = (&w[(k + n - 1) % n], &w[k]);
            let (b0, b1, c) = (by(p.i), by(q.i), p.n[0] * q.n[0] + p.n[1] * q.n[1]);
            let (x, y) = if (b0 - b1).abs() < 1e-9 || 1.0 - c * c < 0.02 {
                let b = if b0.abs() > b1.abs() { b0 } else { b1 };
                let k = b / (1.0 + c).max(if b < 0.0 { 0.35 } else { 0.02 });
                (k, k)
            } else {
                ((b0 - c * b1) / (1.0 - c * c), (b1 - c * b0) / (1.0 - c * c))
            };
            [q.a[0] + p.n[0] * x + q.n[0] * y, q.a[1] + p.n[1] * x + q.n[1] * y]
        }).collect();
        if self.arc.iter().any(|s| *s != 0) {
            self.trim(&w, &mut out, by);
        }
        out
    }
    /// Đường dời của cung có thể ngắn hơn cung gốc: đoạn nào ở đầu cung bị lật thì bỏ, kéo hai đoạn còn lại
    /// tới giao điểm. Số đỉnh giữ nguyên, các đỉnh bị bỏ trùng nhau.
    fn trim(&self, w: &[Wall], out: &mut [P2], by: impl Fn(usize) -> f64) {
        let n = w.len();
        let flipped = |out: &[P2], k: usize| {
            let (a, b) = (out[k], out[(k + 1) % n]);
            (b[0] - a[0]) * w[k].u[0] + (b[1] - a[1]) * w[k].u[1] < 0.0
        };
        let mut live = vec![true; n];
        loop {
            let on: Vec<usize> = (0..n).filter(|k| live[*k]).collect();
            let m = on.len();
            let Some(at) = (0..m).find(|&j| {
                let (k, i) = (on[j], w[on[j]].i);
                self.arc_of(i) != 0 && (w[on[(j + m - 1) % m]].i != i || w[on[(j + 1) % m]].i != i) && flipped(out, k)
            }) else { return };
            if m <= 3 {
                return;
            }
            let (p, q) = (&w[on[(at + m - 1) % m]], &w[on[(at + 1) % m]]);
            let cross = p.u[0] * q.u[1] - p.u[1] * q.u[0];
            if cross.abs() < 1e-6 {
                return;
            }
            let (bp, bq) = (by(p.i), by(q.i));
            let (a, c) = ([p.a[0] + p.n[0] * bp, p.a[1] + p.n[1] * bp], [q.a[0] + q.n[0] * bq, q.a[1] + q.n[1] * bq]);
            let t = ((c[0] - a[0]) * q.u[1] - (c[1] - a[1]) * q.u[0]) / cross;
            let x = [a[0] + p.u[0] * t, a[1] + p.u[1] * t];
            live[on[at]] = false;
            let (mut k, stop) = ((on[(at + m - 1) % m] + 1) % n, on[(at + 1) % m]);
            out[k] = x;
            while k != stop {
                k = (k + 1) % n;
                out[k] = x;
            }
        }
    }
    /// Mép ngoài tường bao.
    fn outer(&self) -> Vec<P2> {
        self.shifted(|i| -self.thick_of(i))
    }
    /// Lòng trần sau khi chừa viền rộng `b`; `None` nếu viền rộng quá nửa phòng.
    fn inset(&self, b: i64) -> Option<Vec<P2>> {
        let p = self.shifted(|_| b as f64);
        let keep = self.walls().iter().enumerate().all(|(i, w)| {
            let q = p[(i + 1) % p.len()];
            // Đoạn cung đã bỏ thì dài bằng 0.
            (q[0] - p[i][0]) * w.u[0] + (q[1] - p[i][1]) * w.u[1] > if self.arc_of(w.i) != 0 { -0.5 } else { 1.0 }
        });
        let whole = whole(&p);
        (keep && !self_crossing(&whole)).then(|| whole.iter().map(|q| q.map(|v| v as f64)).collect())
    }
    /// Cao độ thấp nhất của trần sát tường.
    pub fn low(&self) -> i64 {
        self.h - self.ceil.drop
    }
    /// Lòng trần giật cấp nhìn từ dưới lên; `None` = trần phẳng (hoặc viền không vừa phòng).
    fn tray(&self) -> Option<Vec<P2>> {
        (self.ceil.drop > 0).then(|| self.inset(self.ceil.border)).flatten()
    }
    /// Phòng `c` nằm trọn trong phòng này (được phép chung mặt tường).
    fn holds(&self, c: &Room) -> bool {
        if c.area2().abs() >= self.area2().abs() {
            return false;
        }
        let me = self.poly();
        // Điểm trên cạnh vẫn tính là trong, nên thử thêm một điểm lọt hẳn vào lòng phòng con.
        let w = &c.walls()[0];
        let probe = [w.a[0] + w.u[0] * w.len / 2.0 + w.n[0] * 5.0, w.a[1] + w.u[1] * w.len / 2.0 + w.n[1] * 5.0];
        poly_contains(&me, probe) && c.poly().iter().all(|p| poly_contains(&me, *p) || poly_dist(&me, *p) <= 2.0)
    }
}

impl FreeWall {
    /// Mặt tường bên phải khi đi từ `a` tới `b`; thân tường nằm phía sau mặt này.
    fn face(&self) -> Wall {
        let (dx, dy) = ((self.b[0] - self.a[0]) as f64, (self.b[1] - self.a[1]) as f64);
        let len = dx.hypot(dy).max(1.0);
        let (u, t) = ([dx / len, dy / len], self.thick as f64 / 2.0);
        let n = [-u[1], u[0]];
        Wall { i: 0, a: [self.a[0] as f64 + n[0] * t, self.a[1] as f64 + n[1] * t], u, n, len }
    }
}

/// Chân tường tự do trên mặt bằng: hai đầu nối với tường khác thì kéo dài nửa bề dày cho kín góc.
fn free_poly(all: &[FreeWall], i: usize) -> Vec<P2> {
    let (w, f) = (&all[i], all[i].face());
    let ext = |p: [i64; 2]| all.iter().enumerate()
        .filter(|(k, o)| *k != i && [o.a, o.b].iter().any(|q| (q[0] - p[0]).abs().max((q[1] - p[1]).abs()) <= 2))
        .map(|(_, o)| o.thick as f64 / 2.0).fold(0.0, f64::max);
    if w.arc != 0 {
        return bent(w, ext(w.a), ext(w.b));
    }
    let (lo, hi, t) = (-ext(w.a), f.len + ext(w.b), w.thick as f64);
    [(lo, 0.0), (hi, 0.0), (hi, t), (lo, t)].map(|(s, k)| [f.a[0] + f.u[0] * s - f.n[0] * k, f.a[1] + f.u[1] * s - f.n[1] * k]).to_vec()
}

/// Chân tường cong: hai cung cùng tâm cách tim tường nửa bề dày, hai đầu kéo dài `lo`, `hi` theo tiếp tuyến.
fn bent(w: &FreeWall, lo: f64, hi: f64) -> Vec<P2> {
    let (a, b) = (w.a.map(|v| v as f64), w.b.map(|v| v as f64));
    let mut mid = arc_points(a, b, w.arc as f64);
    mid.push(b);
    let (n, t) = (mid.len(), w.thick as f64 / 2.0);
    let c = (b[0] - a[0]).hypot(b[1] - a[1]);
    let s = w.arc as f64;
    let radius = (c * c / 4.0 + s * s) / (2.0 * s);
    let u = [(b[0] - a[0]) / c, (b[1] - a[1]) / c];
    let o = [(a[0] + b[0]) / 2.0 - u[1] * (s - radius), (a[1] + b[1]) / 2.0 + u[0] * (s - radius)];
    // Pháp tuyến sang phải tại mỗi điểm.
    let right: Vec<P2> = mid.iter().map(|p| [(p[0] - o[0]) / radius, (p[1] - o[1]) / radius]).collect();
    let end = |k: usize, by: f64| [mid[k][0] + right[k][1] * by, mid[k][1] - right[k][0] * by];
    let (first, last) = (end(0, -lo), end(n - 1, hi));
    let (mut line, mut side) = (mid.clone(), right.clone());
    if lo > 0.0 {
        line.insert(0, first);
        side.insert(0, right[0]);
    }
    if hi > 0.0 {
        line.push(last);
        side.push(right[n - 1]);
    }
    let edge = |k: f64| line.iter().zip(&side).map(move |(p, m)| [p[0] + m[0] * k, p[1] + m[1] * k]).collect::<Vec<_>>();
    let mut out = edge(t);
    out.extend(edge(-t).into_iter().rev());
    out
}

/// Khối tường đứng trong lòng một phòng: tường bao của phòng con, hoặc tường tự do.
struct Block {
    poly: Vec<P2>,
    h: i64,
    openings: Vec<Gap>,
}

/// Ô cửa trên một khối tường: hai mép ở mặt tường, bề dày tường tại đó.
struct Gap {
    a: P2,
    b: P2,
    h: i64,
    sill: i64,
    thick: f64,
}

/// Một mặt tường nhìn từ trong phòng, chỉ gồm những đoạn không bị phòng con hay tường khác che.
struct Face {
    wall: Wall,
    h: i64,
    spans: Vec<(f64, f64)>,
    holes: Vec<Hole>,
}

/// Chỉ số phòng con trực tiếp của phòng `r`.
fn children(rooms: &[Room], r: usize) -> Vec<usize> {
    let inside: Vec<usize> = (0..rooms.len()).filter(|c| *c != r && rooms[r].holds(&rooms[*c])).collect();
    inside.iter().copied().filter(|c| !inside.iter().any(|m| m != c && rooms[*m].holds(&rooms[*c]))).collect()
}

fn blocks(rooms: &[Room], free: &[FreeWall], r: usize) -> Vec<Block> {
    let ends = |w: &Wall, o: &Opening, thick: f64| {
        let p = |t: i64| [w.a[0] + w.u[0] * t as f64, w.a[1] + w.u[1] * t as f64];
        Gap { a: p(o.at), b: p(o.at + o.w), h: o.h, sill: o.sill, thick }
    };
    let mut out: Vec<Block> = children(rooms, r).into_iter().map(|c| {
        let room = &rooms[c];
        Block { poly: room.outer(), h: i64::MAX, openings: room.openings.iter().filter_map(|o| Some(ends(&room.wall(o.wall)?, o, room.thick_of(o.wall)))).collect() }
    }).collect();
    let me = rooms[r].poly();
    out.extend((0..free.len()).filter(|i| net_area(&me, Some(&free_poly(free, *i)), &[]) > 1.0).map(|i| {
        let f = free[i].face();
        Block { poly: free_poly(free, i), h: free[i].h, openings: free[i].openings.iter().map(|o| ends(&f, o, free[i].thick as f64)).collect() }
    }));
    out
}

/// Mọi mặt tường của phòng: tường bao và các khối tường đứng bên trong.
fn faces(rooms: &[Room], r: usize, blocks: &[Block]) -> Vec<Face> {
    let me = rooms[r].poly();
    // Dời vào phòng 1 mm rồi xét từng đoạn giữa các giao điểm.
    let spans = |w: &Wall, skip: usize| -> Vec<(f64, f64)> {
        let o = [w.a[0] + w.n[0], w.a[1] + w.n[1]];
        let mut cuts = vec![0.0, w.len];
        for p in std::iter::once(&me).chain(blocks.iter().map(|b| &b.poly)) {
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                let side = |q: P2| (q[0] - o[0]) * w.n[0] + (q[1] - o[1]) * w.n[1];
                let along = |q: P2| (q[0] - o[0]) * w.u[0] + (q[1] - o[1]) * w.u[1];
                // Xét cả lát 1 mm phía sau mặt tường để thấy chỗ hai tường áp phẳng vào nhau.
                for k in [0.0, 2.0] {
                    let (sa, sb) = (side(a) + k, side(b) + k);
                    if (sa > 0.0) != (sb > 0.0) {
                        cuts.push((along(a) + (along(b) - along(a)) * sa / (sa - sb)).clamp(0.0, w.len));
                    }
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        let mut out: Vec<(f64, f64)> = Vec::new();
        for c in cuts.windows(2).filter(|c| c[1] - c[0] > 0.01) {
            let m = (c[0] + c[1]) / 2.0;
            let p = [o[0] + w.u[0] * m, o[1] + w.u[1] * m];
            let behind = [p[0] - 2.0 * w.n[0], p[1] - 2.0 * w.n[1]];
            // Che khuất, hoặc trùng với mặt của tường đứng trước trong danh sách (đã tính ở đó).
            let hidden = |(k, b): (usize, &Block)| k != skip && (poly_contains(&b.poly, p) || skip != usize::MAX && k < skip && poly_contains(&b.poly, behind));
            if poly_contains(&me, p) && !blocks.iter().enumerate().any(hidden) {
                match out.last_mut() {
                    Some(l) if (l.1 - c[0]).abs() < 0.01 => l.1 = c[1],
                    _ => out.push((c[0], c[1])),
                }
            }
        }
        out
    };
    let mut out: Vec<Face> = rooms[r].walls().into_iter()
        .map(|wall| Face { spans: spans(&wall, usize::MAX), h: i64::MAX, holes: holes(rooms, r, wall.i), wall }).collect();
    for (k, b) in blocks.iter().enumerate() {
        let n = b.poly.len();
        let turn = signed_area2(&b.poly).signum();
        for i in 0..n {
            let (a, q) = (b.poly[i], b.poly[(i + 1) % n]);
            let len = (q[0] - a[0]).hypot(q[1] - a[1]);
            if len < 0.01 {
                continue;
            }
            let u = [(q[0] - a[0]) / len, (q[1] - a[1]) / len];
            let wall = Wall { i, a, u, n: [u[1] * turn, -u[0] * turn], len };
            let s = |p: &P2| (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
            let gap = |p: &P2| ((p[0] - a[0]) * wall.n[0] + (p[1] - a[1]) * wall.n[1]).abs();
            // Cửa khoét suốt bề dày nên hiện ở cả hai mặt; hai đầu tường thì không.
            let holes = b.openings.iter().filter(|o| (s(&o.a) - s(&o.b)).abs() > 1.0 && (gap(&o.a) - gap(&o.b)).abs() < 1.0 && gap(&o.a) <= o.thick + 2.0)
                .map(|o| Hole { at: s(&o.a).min(s(&o.b)), w: (s(&o.a) - s(&o.b)).abs(), h: o.h, sill: o.sill }).collect::<Vec<_>>();
            out.push(Face { spans: spans(&wall, k), h: b.h, holes, wall });
        }
    }
    out
}

/// Khối lượng hoàn thiện của một phòng.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomSize {
    /// Diện tích sàn lọt lòng, đã trừ phòng con và chân tường bên trong.
    pub area: Decimal,
    pub perimeter: Decimal,
    /// Diện tích tường tới mép dưới trần, đã trừ cửa.
    pub wall: Decimal,
    /// Len chân tường: chu vi trừ các cửa chạm sàn.
    pub skirt: Decimal,
    /// Diện tích trần khai triển: mặt phẳng, thành đứng và phần khe hắt chồng lên nhau.
    pub ceiling: Decimal,
    /// Chiều dài đèn hắt theo mép giật cấp.
    pub led: Decimal,
}

/// Cửa trên một mặt tường, gồm cả cửa khai ở phòng bên kia của cùng bức tường,
/// hoặc ở phòng lớn bao ngoài khi hai phòng chung mặt tường.
fn holes(rooms: &[Room], r: usize, wall: usize) -> Vec<Hole> {
    if rooms[r].arc_of(wall) != 0 {
        return vec![];
    }
    let own = rooms[r].openings.iter().filter(|o| o.wall == wall).map(|o| Hole { at: o.at as f64, w: o.w as f64, h: o.h, sill: o.sill });
    let mut out: Vec<Hole> = own.collect();
    let Some(me) = rooms[r].wall(wall) else { return out };
    for (k, other) in rooms.iter().enumerate() {
        if k == r || other.openings.is_empty() {
            continue;
        }
        for o in &other.openings {
            let Some(w) = other.wall(o.wall) else { continue };
            let gap = (w.a[0] - me.a[0]) * -me.n[0] + (w.a[1] - me.a[1]) * -me.n[1];
            // Quay lưng vào nhau và cách nhau một bề dày tường, hoặc cùng một mặt tường.
            let dot = w.n[0] * me.n[0] + w.n[1] * me.n[1];
            if !(dot < -0.999 && (-2.0..=MAX_SHARED_WALL).contains(&gap) || dot > 0.999 && gap.abs() <= 2.0 && (other.holds(&rooms[r]) || rooms[r].holds(other))) {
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

/// Phần khe hắt sáng mà viền trần đua ra khỏi thành đứng.
const COVE: i64 = 120;

pub fn room_size(rooms: &[Room], free: &[FreeWall], r: usize) -> RoomSize {
    let room = &rooms[r];
    let mm = |v: f64| Decimal::from_f64(v.round()).unwrap_or_default();
    let blocks = blocks(rooms, free, r);
    // Cộng số thực rồi mới làm tròn, để tường cong gồm nhiều đoạn ngắn không dồn sai số.
    let (mut wall, mut skirt) = (0.0, 0.0);
    for f in faces(rooms, r, &blocks) {
        let top = f.h.min(room.low());
        for (a, b) in &f.spans {
            skirt += b - a;
            wall += (b - a) * top as f64;
            for o in &f.holes {
                let w = ((o.at + o.w).min(*b) - o.at.max(*a)).max(0.0);
                wall -= w * ((o.sill + o.h).min(top) - o.sill.min(top)) as f64;
                if o.sill == 0 {
                    skirt -= w;
                }
            }
        }
    }
    let (wall, skirt) = (mm(wall), mm(skirt));
    let me = room.poly();
    let net = |tall: bool| {
        let cuts: Vec<&[P2]> = blocks.iter().filter(|b| !tall || b.h >= room.low()).map(|b| b.poly.as_slice()).collect();
        if cuts.is_empty() { Decimal::from(room.area2().abs()) / Decimal::TWO } else { mm(net_area(&me, None, &cuts)) }
    };
    let (mut ceiling, mut led) = (net(true), Decimal::ZERO);
    if let Some(edge) = room.tray() {
        // Có khe hắt: thành đứng lùi vào sau mép viền, phần trần trên và viền dưới chồng lên nhau.
        let face = if room.ceil.led { room.inset((room.ceil.border - COVE).max(1)).unwrap_or_else(|| edge.clone()) } else { edge.clone() };
        ceiling += mm(poly_area(&face) - poly_area(&edge)) + mm(poly_len(&face)) * Decimal::from(room.ceil.drop);
        if room.ceil.led {
            led = mm(poly_len(&edge));
        }
    }
    let k = Decimal::ONE_THOUSAND;
    let m2 = |v: Decimal| round_half_up((v / k / k).max(Decimal::ZERO), 2);
    let m = |v: Decimal| round_half_up((v / k).max(Decimal::ZERO), 2);
    RoomSize { area: m2(net(false)), perimeter: m(mm(room.walls().iter().map(|w| w.len).sum())), wall: m2(wall), skirt: m(skirt), ceiling: m2(ceiling), led: m(led) }
}

/// Kiểm tra bản thiết kế giao diện gửi lên trước khi lưu.
pub fn check(d: &mut Design) -> Res {
    check_with_book(d, &PriceBook::default())
}

/// Kiểm tra bản thiết kế với danh mục màu ván hãng trong `book`.
pub fn check_with_book(d: &mut Design, book: &PriceBook) -> Res {
    let clean = |s: &mut String, max: usize| *s = s.trim().chars().filter(|c| *c == '\n' || !c.is_control()).take(max).collect();
    clean(&mut d.name, 200);
    clean(&mut d.note, 5_000);
    let c = &mut d.customer;
    for s in [&mut c.name, &mut c.phone, &mut c.email, &mut c.address, &mut c.tax_code] {
        clean(s, 300);
    }
    if d.rooms.len() > 60 || d.objects.len() > 1_500 || d.walls.len() > 300 {
        return Err("Mỗi thiết kế tối đa 60 phòng, 300 đoạn tường tự do và 1.500 đồ vật".into());
    }
    let paint = |c: &mut String| {
        if !(c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())) {
            *c = "#f2efe9".into();
        }
    };
    let clean_id = |s: &mut String, max: usize| *s = s.trim().chars().filter(|c| !c.is_control()).take(max).collect();
    for r in &mut d.rooms {
        clean(&mut r.name, 100);
        clean_id(&mut r.floor, 60);
        for s in [&mut r.finish_ids.floor, &mut r.finish_ids.skirt, &mut r.finish_ids.ceiling, &mut r.finish_ids.paint] {
            clean(s, 60);
        }
        if r.pts.len() < 3 || r.pts.len() > 80 {
            return Err(format!("Phòng “{}” cần từ 3 đến 80 góc", r.name));
        }
        if r.pts.iter().flatten().any(|v| v.unsigned_abs() > MAX_POS as u64) {
            return Err(format!("Phòng “{}” nằm quá xa", r.name));
        }
        r.wt.truncate(r.pts.len());
        r.arc.truncate(r.pts.len());
        if !(1_000..=12_000).contains(&r.h) || !(MIN_THICK..=MAX_THICK).contains(&r.thick) || r.wt.iter().any(|t| *t != 0 && !(MIN_THICK..=MAX_THICK).contains(t)) {
            return Err(format!("Phòng “{}”: trần cao 1.000–12.000 mm, tường dày 30–600 mm", r.name));
        }
        if r.ceil.drop != 0 && (!(20..=1_000).contains(&r.ceil.drop) || r.low() < 1_000 || !(150..=5_000).contains(&r.ceil.border)) {
            return Err(format!("Phòng “{}”: trần giật cấp hạ 20–1.000 mm, viền rộng 150–5.000 mm", r.name));
        }
        if let Some(w) = (0..r.pts.len()).filter_map(|i| r.wall(i)).find(|w| r.arc_of(w.i).unsigned_abs() as f64 > w.len) {
            return Err(format!("Phòng “{}”: tường {} cong quá mức, độ vồng tối đa bằng dây cung", r.name, w.i + 1));
        }
        paint(&mut r.wall);
        for i in 0..r.openings.len() {
            r.openings[i].check(book)?;
            let o = &r.openings[i];
            if r.arc_of(o.wall) != 0 {
                return Err(format!("Phòng “{}”: chưa đặt được cửa trên tường cong", r.name));
            }
            if o.wall >= r.pts.len() || o.at < -MAX_MM || o.at > MAX_MM * 2 || !(0..=MAX_MM).contains(&o.sill) {
                return Err(format!("Cửa trong “{}” đặt sai vị trí", r.name));
            }
        }
    }
    for w in &mut d.walls {
        if [w.a, w.b].iter().flatten().any(|v| v.unsigned_abs() > MAX_POS as u64) || w.a == w.b {
            return Err("Tường tự do đặt sai vị trí".into());
        }
        size(w.h, "Chiều cao tường")?;
        if !(MIN_THICK..=MAX_THICK).contains(&w.thick) {
            return Err("Tường tự do dày từ 30 đến 600 mm".into());
        }
        if w.arc.unsigned_abs() as f64 > w.face().len {
            return Err("Tường cong quá mức, độ vồng tối đa bằng dây cung".into());
        }
        if w.arc != 0 && !w.openings.is_empty() {
            return Err("Chưa đặt được cửa trên tường cong".into());
        }
        paint(&mut w.wall);
        for o in &mut w.openings {
            o.check(book)?;
            if o.wall != 0 || o.at < -MAX_MM || o.at > MAX_MM * 2 || !(0..=MAX_MM).contains(&o.sill) {
                return Err("Cửa trên tường tự do đặt sai vị trí".into());
            }
        }
    }
    for o in &mut d.objects {
        clean(&mut o.name, 200);
        clean(&mut o.group, 80);
        clean(&mut o.stone_id, 60);
        if ![o.x, o.y, o.rot].iter().all(|v| v.is_finite() && v.abs() <= MAX_POS) || !(0..=MAX_MM).contains(&o.z) {
            return Err(format!("“{}” đặt sai vị trí", o.label()));
        }
        size(o.w, "Dài")?;
        size(o.h, "Cao")?;
        if !(0..=MAX_MM).contains(&o.d) {
            return Err(format!("Sâu phải từ 0 đến {MAX_MM} mm"));
        }
        if o.kind == PRODUCT {
            let Some(p) = o.product.as_deref_mut() else {
                return Err("Sản phẩm thiếu dữ liệu mẫu, hãy tải lại trang".into());
            };
            edit::check_product_snapshot(p)?;
            if !o.color.is_empty() && !book.has_color(&o.color) {
                o.color.clear();
            }
            if !o.color2.is_empty() && !book.has_color(&o.color2) {
                o.color2.clear();
            }
            if let Some(s) = &o.spec {
                edit::check_spec(s)?;
            }
        } else if scene::decor(&o.kind).is_none() {
            return Err(format!("Không có mẫu “{}” trong thư viện", o.kind));
        } else {
            clean_id(&mut o.color, 80);
            clean_id(&mut o.color2, 80);
        }
    }
    let mut ids: Vec<u32> = d.rooms.iter().flat_map(|r| std::iter::once(r.id).chain(r.openings.iter().map(|o| o.id))).chain(d.objects.iter().map(|o| o.id))
        .chain(d.walls.iter().flat_map(|w| std::iter::once(w.id).chain(w.openings.iter().map(|o| o.id)))).collect();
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

/// Sản phẩm đặt trong 3D có còn khớp nguyên mẫu trong Bảng giá để dùng đơn giá niêm yết hay không.
/// Chỉ giữ `PriceMode::List` khi cấu tạo `Spec`, mã màu (không dùng mã giá riêng) và các chiều
/// không đo của đơn vị tính (`d, h` với `md`; `d` và ngưỡng kịch trần 2400 với `m²`) giữ nguyên như mẫu.
fn matches_template(o: &Object, i: &Item, p: &Product, book: &PriceBook) -> bool {
    if i.spec != p.spec {
        return false;
    }
    if i.colors.iter().any(|c| book.color(c).is_some_and(BoardColor::has_custom_price)) {
        return false;
    }
    match p.unit {
        Unit::Md => o.d == p.d && o.h == p.h,
        Unit::M2 => o.d == p.d && (o.h > 2400) == (p.h > 2400),
        Unit::M2Plan => o.h == p.h,
        Unit::Cai | Unit::Bo | Unit::Goi => (o.w, o.d, o.h) == (p.w, p.d, p.h),
    }
}

/// Hạng mục báo giá của một sản phẩm đã đặt. Đơn giá lấy theo bảng giá hiện hành.
pub fn item_of(o: &Object, lib: &Library) -> Option<Item> {
    let snap = o.product.as_deref()?;
    let p = lib.products.iter().find(|p| p.id == snap.id).unwrap_or(snap);
    let mut spec = o.spec.clone().unwrap_or_else(|| p.spec.clone());
    if p.cost_mode == CostMode::Spec && o.spec.is_none() {
        if let Some(col) = lib.book.color(&o.color)
            && !spec.front.is_empty()
        {
            let cur_b = lib.book.board(&spec.front);
            let is_glass = cur_b.is_some_and(|b| b.is_glass_like());
            let keep_milled_paint = spec.style.milled()
                && cur_b.is_some_and(|b| b.surface_kind() == BoardSurface::Paint);
            if !is_glass
                && let Some(next) = lib.book.board_for_color(col, &spec.front)
                && !(keep_milled_paint && lib.book.board(&next).is_some_and(|b| b.coated_cannot_mill()))
            {
                spec.front = next;
                spec.front_edge = lib.book.edge_for_board(&spec.front, &col.id, &spec.front_edge);
            }
        }
        if let Some(col) = lib.book.color(&o.color2)
            && !spec.carcass.is_empty()
            && !lib.book.board(&spec.carcass).is_some_and(|b| b.is_glass_like())
            && let Some(next) = lib.book.board_for_color(col, &spec.carcass)
        {
            spec.carcass = next;
            spec.edge = lib.book.edge_for_board(&spec.carcass, &col.id, &spec.edge);
        }
    }
    let mut i = Item { w: o.w, d: o.d, h: o.h, spec, name: o.label(), ..edit::item_from(p, 0) };
    if p.cost_mode == CostMode::Spec {
        let code = |c: &String| if lib.book.has_color(c) { lib.book.resolve_color_id(c).to_string() } else { String::new() };
        i.colors = [code(&o.color), code(&o.color2)];
        let spec_changed = i.spec != p.spec;
        // Bất kỳ tuỳ biến nào về cấu tạo, kích thước ngoài chiều đo, hoặc mã màu có giá riêng đều tự chuyển sang giá vốn + lợi nhuận.
        if !matches_template(o, &i, p, &lib.book) {
            i.price_mode = PriceMode::Cost;
        }
        if spec_changed {
            i.desc = edit::describe_with_colors(&i.spec, &i.colors, &lib.book);
        } else {
            let glass = lib.book.board(&i.spec.front).is_some_and(|b| b.by_area);
            let label = |c: &str| lib.book.color_label(c).map(|s| if s.contains('·') { s } else { s.to_lowercase() });
            let front = label(&i.colors[0]).filter(|_| !i.spec.front.is_empty() && !glass);
            let colors: Vec<String> = match i.spec.shape {
                Shape::Box | Shape::Corner => [front.map(|c| format!("cánh {c}")), label(&i.colors[1]).map(|c| format!("thùng {c}"))].into_iter().flatten().collect(),
                Shape::Wall if i.spec.wall_style.two_tone() => [front.map(|c| format!("mặt chính {c}")), label(&i.colors[1]).map(|c| format!("mảng nhấn {c}"))].into_iter().flatten().collect(),
                _ => front.into_iter().collect(),
            };
            if !colors.is_empty() {
                i.desc = format!("{}{}Màu: {}", i.desc, if i.desc.is_empty() { "" } else { ". " }, colors.join(", "));
            }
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

fn stone_pid(o: &Object, book: &PriceBook) -> String {
    if !o.stone_id.is_empty() { o.stone_id.clone() } else { book.bindings.stone_product.clone() }
}

/// Hạng mục hoàn thiện của một phòng: (mã ô chọn, sản phẩm trong bảng giá, khối lượng).
fn finishing(d: &Design, n: usize, book: &PriceBook) -> Vec<(&'static str, String, Decimal)> {
    let (r, s) = (&d.rooms[n], room_size(&d.rooms, &d.walls, n));
    let (f, ids, b) = (&r.finish, &r.finish_ids, &book.bindings);
    let step = r.tray().is_some();
    let pick = |own: &str, fallback: &str| if own.is_empty() { fallback.to_string() } else { own.to_string() };
    let floor_default = if r.floor.starts_with("gach-") { &b.tile_floor_product } else { &b.wood_floor_product };
    [
        (f.floor, "floor", pick(&ids.floor, floor_default), s.area),
        (f.skirt, "skirt", pick(&ids.skirt, &b.skirt_product), s.skirt),
        // Mã riêng cho trần giật cấp để đổi kiểu trần thì dòng cũ bị thay, không giữ đơn giá cũ.
        (f.ceiling && !step, "ceiling", pick(&ids.ceiling, &b.ceiling_product), s.ceiling),
        (f.ceiling && step, "tray", pick(&ids.ceiling, &b.tray_product), s.ceiling),
        (f.ceiling && step, "led", b.led_ceil_product.clone(), s.led),
        (f.paint, "paint", pick(&ids.paint, &b.paint_product), s.wall),
    ]
    .into_iter()
    .filter(|x| x.0 && !x.2.is_empty() && !x.3.is_zero())
    .map(|(_, key, pid, qty)| (key, pid, qty))
    .collect()
}

/// Phòng nhỏ nhất chứa vật, để đồ đặt trong phòng con không tính cho phòng bao ngoài.
pub fn room_of(d: &Design, o: &Object) -> Option<usize> {
    let p = if o.sunk() { o.front(30.0) } else { [o.x, o.y] };
    (0..d.rooms.len()).filter(|i| d.rooms[*i].contains(p)).min_by_key(|i| d.rooms[*i].area2().abs()).or_else(|| {
        let near = d.rooms.iter().enumerate().map(|(i, r)| (i, r.edge_dist(p))).min_by(|a, b| a.1.total_cmp(&b.1))?;
        (near.1 <= 600.0).then_some(near.0)
    })
}

/// Bề dày bức tường mà tủ âm đang nằm trong; `None` = mặt trước chưa ngang mặt tường nào.
fn niche_wall(d: &Design, r: &Room, o: &Object) -> Option<f64> {
    let p = o.front(0.0);
    let off = |w: &Wall| {
        let e = [p[0] - w.a[0], p[1] - w.a[1]];
        let s = e[0] * w.u[0] + e[1] * w.u[1];
        (s > 0.0 && s < w.len).then_some(e[0] * w.n[0] + e[1] * w.n[1])
    };
    let mine = r.walls().into_iter().filter(|w| off(w).is_some_and(|k| (0.0..=45.0).contains(&k))).map(|w| r.thick_of(w.i));
    let free = d.walls.iter().filter(|w| w.arc == 0).filter(|w| off(&w.face()).is_some_and(|k| (0.0..=45.0).contains(&k) || (0.0..=45.0).contains(&(-k - w.thick as f64)))).map(|w| w.thick as f64);
    mine.chain(free).next()
}

/// Gom các vật đã đặt thành hạng mục theo từng phòng; vật giống hệt nhau thành một dòng.
pub fn items(d: &Design, lib: &Library) -> Vec<RoomItems> {
    let mut out: Vec<RoomItems> = d.rooms.iter().map(|r| RoomItems { room: Some(r.id), name: r.name.clone(), items: vec![] }).collect();
    out.push(RoomItems { room: None, name: "Chưa xếp phòng".into(), items: vec![] });
    let mut stone: BTreeMap<(usize, String), (i64, Vec<String>)> = BTreeMap::new();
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
            let pid = stone_pid(o, &lib.book);
            if !pid.is_empty() {
                let e = stone.entry((at, pid)).or_default();
                // Tủ góc: hai cạnh tường, phần góc chung chỉ tính một lần.
                e.0 += o.arm().map_or(o.w, |a| o.w + o.d - a);
                e.1.push(format!("s{}", o.id));
            }
        }
    }
    let direct = |pid: &str, qty: Decimal, src: Vec<String>| {
        let p = lib.products.iter().find(|p| p.id == pid)?;
        Some(Item { w: 0, d: 0, h: 0, qty: Some(qty), src, ..edit::item_from(p, 0) })
    };
    for ((at, pid), (w, src)) in stone {
        if let Some(mut item) = direct(&pid, Decimal::from(w) / Decimal::ONE_THOUSAND, src) {
            if pid == STONE
                && out.get(at).is_some_and(|r| {
                    let lo = r.name.to_lowercase();
                    lo.contains("vệ sinh") || lo.contains("tắm") || lo.contains("wc")
                })
            {
                item.name = "Mặt đá lavabo".into();
            }
            out[at].items.push(item);
        }
    }
    for (n, r) in d.rooms.iter().enumerate() {
        for (key, pid, qty) in finishing(d, n, &lib.book) {
            out[n].items.extend(direct(&pid, qty, vec![format!("r{}.{key}", r.id)]));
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

/// Xem trước thay đổi khi đồng bộ từ bản vẽ 3D sang báo giá.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SyncPreview {
    pub added: Vec<String>,
    pub updated: Vec<String>,
    pub removed: Vec<String>,
    pub before_subtotal: i64,
    pub after_subtotal: i64,
    pub locked: bool,
}

/// Gộp cấu tạo 3 chiều theo từng trường: chỉ ghi đè những trường mà bản vẽ 3D đã đổi kể từ lần đồng bộ trước,
/// giữ lại chi tiết ván hoặc phụ kiện thêm mà người dùng tự chỉnh trong Báo giá.
fn merge_spec(cur: &mut Spec, base: &Spec, new: &Spec) {
    macro_rules! follow {
        ($($f:ident),+) => { $(if new.$f != base.$f { cur.$f = new.$f.clone(); })+ };
    }
    follow!(
        shape, carcass, front, back, edge, front_edge,
        modules, drawer_modules, drawers_per_module, open_modules, inner_drawers,
        shelves, doors_per_module, top_rails, band_all, plinth, upper_h, end_panels,
        hinge, slide, handle, leg, sliding, slider, track, arm,
        cabins, ends, parts, extras, style, pull, pull_pos, leaves, cuts, plan, recess, wall_mount,
        led, wall_style, altar_style, panel_edits, extra_panels
    );
}

#[derive(Default)]
struct SyncLog {
    added: Vec<String>,
    updated: Vec<String>,
    removed: Vec<String>,
}

/// Đưa thiết kế vào báo giá. Dòng nhập tay giữ nguyên; dòng sinh từ thiết kế chỉ
/// đổi những ô mà THIẾT KẾ đã đổi kể từ lần trước, nên tên, quy cách, đơn giá,
/// phụ kiện thêm đã sửa tay trên báo giá không bị ghi đè.
pub fn apply(d: &Design, lib: &Library, q: &mut Quote) -> Res<Changes> {
    apply_inner(d, lib, q, None)
}

/// Tính trước các dòng sẽ thêm/sửa/bỏ và chênh lệch tổng tiền trước thuế khi đồng bộ 3D → Báo giá.
pub fn diff_apply(d: &Design, lib: &Library, q: &Quote) -> Res<SyncPreview> {
    let before_subtotal = calc_quote(q).subtotal;
    let mut next = q.clone();
    let mut log = SyncLog::default();
    apply_inner(d, lib, &mut next, Some(&mut log))?;
    let after_subtotal = calc_quote(&next).subtotal;
    Ok(SyncPreview {
        added: log.added,
        updated: log.updated,
        removed: log.removed,
        before_subtotal,
        after_subtotal,
        locked: q.status != Status::Draft,
    })
}

fn apply_inner(d: &Design, lib: &Library, q: &mut Quote, mut log: Option<&mut SyncLog>) -> Res<Changes> {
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
                    follow!(name, desc, w, d, h, count, unit, price_mode, cost_mode, qty, colors, product_id, group);
                    merge_spec(&mut m.spec, &base.spec, &clean.spec);
                    (m.src, m.base) = (new.src.clone(), Some(Box::new(clean)));
                    if (Item { src: vec![], base: None, ..m.clone() }) != (Item { src: vec![], base: None, ..cur }) || s != sec {
                        done.updated += 1;
                        if let Some(l) = log.as_deref_mut() {
                            l.updated.push(m.name.clone());
                        }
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
                    if let Some(l) = log.as_deref_mut() {
                        l.added.push(new.name.clone());
                    }
                    q.sections[sec].items.push(Item { id, base: Some(Box::new(clean)), ..new });
                    done.added += 1;
                    id
                }
            };
            kept.push(id);
        }
    }
    for s in &mut q.sections {
        if let Some(l) = log.as_deref_mut() {
            for i in &s.items {
                if !i.src.is_empty() && !kept.contains(&i.id) {
                    l.removed.push(i.name.clone());
                }
            }
        }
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

/// Thiết bị (tủ lạnh, máy rửa bát, máy giặt/sấy, tủ rượu lạnh, lò) đang nằm gọn trong khoang trống hoặc ô thiết bị của tủ.
fn seated_in_cabinet(cab: &Object, app: &Object) -> bool {
    if cab.kind != PRODUCT || !scene::is_bay_appliance(&app.kind) {
        return false;
    }
    let Some(s) = cab.spec.as_ref().or(cab.product.as_deref().map(|p| &p.spec)) else {
        return false;
    };
    if s.shape != Shape::Box {
        return false;
    }
    let d_rot = (cab.rot - app.rot).rem_euclid(360.0);
    if d_rot.min(360.0 - d_rot) > 12.0 {
        return false;
    }
    let rad = cab.rot.to_radians();
    let (cs, sn) = (rad.cos(), rad.sin());
    let (dx, dy) = (app.x - cab.x, app.y - cab.y);
    let lx = dx * cs + dy * sn + cab.w as f64 / 2.0;
    let lz = -dx * sn + dy * cs + cab.d.max(8) as f64 / 2.0;
    if lz < -40.0 || lz > cab.d.max(8) as f64 + 120.0 {
        return false;
    }
    let lua = if s.slides() && !s.front.is_empty() { s.sliding.max(2) } else { 0 };
    let round = [
        lua == 0 && s.cabins.first().is_some_and(|c| c.tip.side == 1),
        lua == 0 && s.cabins.last().is_some_and(|c| c.tip.side == 2),
    ];
    let end_cfg = if lua > 0 {
        let mut s_lua = s.clone();
        s_lua.ends.iter_mut().for_each(|e| { e.blind = 0; e.filler = 0; e.butt = false; });
        crate::cabin::resolve_ends(&s_lua, [false, false])
    } else {
        crate::cabin::resolve_ends(s, round)
    };
    let clad = [0, 1].map(|k| if end_cfg[k].0 == crate::cabin::EndFinish::Clad { 17 } else { 0 });
    let w_body = (cab.w - clad[0] - clad[1]).max(100);
    let mut lay = if lua > 0 && s.cabins.is_empty() {
        let n = if s.modules > 0 { s.modules } else { lua * ((w_body + lua * 920 - 1) / (lua * 920)).max(1) };
        crate::cabin::layout(&Spec { modules: n, drawer_modules: 0, open_modules: 0, inner_drawers: 0, cabins: vec![], ends: Default::default(), ..s.clone() }, w_body, cab.h)
    } else if lua > 0 {
        crate::cabin::layout(&Spec { ends: Default::default(), ..s.clone() }, w_body, cab.h)
    } else {
        crate::cabin::layout(s, w_body, cab.h)
    };
    for b in &mut lay.bays {
        b.x += clad[0];
        b.bx += clad[0];
    }
    let ax0 = lx - app.w as f64 / 2.0;
    let ax1 = lx + app.w as f64 / 2.0;
    for b in &lay.bays {
        if ax0 < b.x as f64 - 12.0 || ax1 > (b.x + b.w) as f64 + 12.0 {
            continue;
        }
        if b.cabin.void && !lay.tiers.is_empty() {
            let max_top = cab.z + s.plinth + lay.tiers[0] + 15;
            if app.z >= cab.z - 5 && app.z + app.h <= max_top {
                return true;
            }
        }
        for slots in &b.tiers {
            for slot in slots {
                if matches!(slot.zone.kind, crate::cabin::ZoneKind::Device | crate::cabin::ZoneKind::Open) {
                    let y0 = cab.z + s.plinth + slot.y;
                    if app.z >= y0 - 10 && app.z + app.h <= y0 + slot.h + 15 {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub fn warnings(d: &Design) -> Vec<Warning> {
    let mut out = Vec::new();
    let mut warn = |ids: &[u32], text: String| out.push(Warning { ids: ids.to_vec(), text });
    // Tính một lần cho mỗi phòng.
    let trays: Vec<_> = d.rooms.iter().map(Room::tray).collect();
    let inner: Vec<(Vec<Block>, Vec<Face>)> = (0..d.rooms.len()).map(|n| {
        let b = blocks(&d.rooms, &d.walls, n);
        let f = faces(&d.rooms, n, &b);
        (b, f)
    }).collect();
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
        } else if o.kind == PRODUCT && o.top() > r.low() && trays[n].as_ref().is_some_and(|t| o.feet(1.0).iter().flatten().any(|c| !poly_contains(t, *c))) {
            warn(&[o.id], format!("{} cao hơn viền trần giật cấp {} mm: hạ chiều cao tủ, đổi viền trần hoặc khoét trần", o.label(), o.top() - r.low()));
        }
        if o.kind == PRODUCT {
            let feet = o.feet(0.0);
            let through = feet.iter().flatten().filter(|c| !r.contains(**c)).map(|c| r.edge_dist(*c)).fold(0.0, f64::max);
            // Lấn vào phòng con hoặc tường tự do đứng trong phòng.
            let through = inner[n].0.iter().filter(|b| o.z < b.h).fold(through, |m, b| {
                let poke = feet.iter().flatten().filter(|c| poly_contains(&b.poly, **c)).map(|c| poly_dist(&b.poly, *c));
                let wrap = b.poly.iter().flat_map(|v| feet.iter().filter(|f| poly_contains(*f, *v)).map(|f| poly_dist(f, *v)));
                poke.chain(wrap).fold(m, f64::max)
            });
            if let Some(s) = o.spec.as_ref().or(o.product.as_deref().map(|p| &p.spec)).filter(|s| o.sunk() && s.plinth == 0 && o.z < s.recess) {
                warn(&[o.id], format!("Nẹp viền dưới của {} thấp hơn sàn: đặt cách sàn ít nhất {} mm", o.label(), s.recess));
            }
            if let Some(t) = o.sunk().then(|| niche_wall(d, r, o)).flatten() {
                let need = o.d - 17;
                if need as f64 > t + 1.0 {
                    warn(&[o.id], format!("{} cần hốc sâu {need} mm nhưng tường chỉ dày {} mm: dựng vách giả, xây hộp phía sau hoặc giảm chiều sâu tủ", o.label(), t.round()));
                }
            } else if o.sunk() && through <= 5.0 {
                warn(&[o.id], format!("{} là tủ âm tường nhưng chưa nằm trong tường: kéo vào một bức tường, hoặc bỏ nẹp âm tường", o.label()));
            } else if through > 5.0 {
                warn(&[o.id], format!("{} xuyên tường {} mm", o.label(), through.round()));
            } else if inner[n].0.iter().any(|b| o.z < b.h && feet.iter().any(|f| net_area(f, Some(&b.poly), &[]) > 6.0 * (o.w + o.d) as f64)) {
                // Tường mỏng cắt ngang giữa tủ: không góc nào nằm trong tường.
                warn(&[o.id], format!("{} nằm đè lên tường ngăn", o.label()));
            }
            // Cửa bị tủ che.
            let body = o.feet(5.0);
            for f in &inner[n].1 {
                let w = &f.wall;
                for hole in &f.holes {
                    if o.z >= hole.sill + hole.h - 20 || o.top() <= hole.sill + 20 {
                        continue;
                    }
                    let reach = if hole.sill == 0 { 600.0 } else { 60.0 };
                    let p = |t: f64, m: f64| [w.a[0] + w.u[0] * t + w.n[0] * m, w.a[1] + w.u[1] * t + w.n[1] * m];
                    let zone = [p(hole.at + 10.0, 1.0), p(hole.at + hole.w - 10.0, 1.0), p(hole.at + hole.w - 10.0, reach), p(hole.at + 10.0, reach)];
                    if body.iter().any(|b| overlap(b, &zone)) {
                        warn(&[o.id], format!("{} {}", o.label(), if hole.sill == 0 { "chắn lối cửa đi" } else { "che cửa sổ" }));
                    }
                }
            }
        }
        for b in &d.objects {
            if o.kind == PRODUCT && scene::is_point(&b.kind) && near(o, b) && b.z + b.h > o.z && b.z < o.top() {
                // Điểm chờ nằm sát tường nên nới vùng xét ra sau lưng tủ.
                let tip = Object { d: b.d + 60, ..b.clone() };
                if o.hits(&tip, 2.0) {
                    warn(&[o.id, b.id], format!("{} nằm sau {}: cần khoét hậu hoặc dời điểm chờ", b.label(), o.label()));
                }
            }
            let nested = seated_in_cabinet(o, b) || seated_in_cabinet(b, o);
            let square = ((o.rot - b.rot).rem_euclid(180.0) - 90.0).abs() < 1.0;
            if square && !nested && b.id != o.id && (b.kind == PRODUCT || !scene::is_soft(&b.kind)) && near(o, b) && o.top() > b.z + 2 && b.top() > o.z + 2
                && let Some(zone) = o.doorway() && b.feet(2.0).iter().any(|f| overlap(f, &zone)) {
                warn(&[o.id, b.id], format!("Cánh của {} mở vướng {}: {}", o.label(), b.label(), if b.kind == PRODUCT { "chọn tủ để ghép góc, hoặc dời ra" } else { "cần dời ra để có chỗ mở" }));
            }
            let pair = solid && b.id > o.id && (b.kind == PRODUCT || !scene::is_soft(&b.kind)) && (o.kind == PRODUCT || b.kind == PRODUCT);
            if pair && !nested && near(o, b) && o.top() > b.z + 2 && b.top() > o.z + 2 && o.hits(b, 1.5) {
                warn(&[o.id, b.id], format!("{} chồng lên {}", o.label(), b.label()));
            }
        }
    }
    for (n, r) in d.rooms.iter().enumerate() {
        if r.ceil.drop > 0 && trays[n].is_none() {
            warn(&[r.id], format!("Viền trần giật cấp của {} rộng quá nửa phòng nên đang tính như trần phẳng", r.name));
        } else if trays[n].is_some() && inner[n].0.iter().any(|b| b.h >= r.low()) {
            warn(&[r.id], format!("{} có phòng hoặc tường bên trong: viền trần giật cấp chỉ tính theo tường bao ngoài", r.name));
        }
        for q in &d.rooms[n + 1..] {
            if !r.holds(q) && !q.holds(r) && net_area(&r.poly(), Some(&q.poly()), &[]) > 20_000.0 {
                warn(&[r.id, q.id], format!("{} và {} chồng lên nhau nên diện tích bị tính hai lần", r.name, q.name));
            }
        }
        for o in &r.openings {
            if o.at < 0 || r.wall(o.wall).is_none_or(|w| (o.at + o.w) as f64 > w.len + 1.0) {
                warn(&[o.id], format!("{} trong {} rộng quá bức tường", o.kind.label(), r.name));
            }
            if o.sill + o.h > r.low() {
                warn(&[o.id], format!("{} trong {} cao hơn {}", o.kind.label(), r.name, if o.sill + o.h > r.h { "trần" } else { "viền trần giật cấp" }));
            }
        }
        if self_crossing(&whole(&r.poly())) {
            warn(&[r.id], format!("Tường của {} cắt chéo nhau nên diện tích chưa đúng", r.name));
        }
    }
    for w in &d.walls {
        for o in &w.openings {
            if o.at < 0 || (o.at + o.w) as f64 > w.face().len + 1.0 {
                warn(&[o.id], format!("{} trên tường tự do rộng quá bức tường", o.kind.label()));
            }
            if o.sill + o.h > w.h {
                warn(&[o.id], format!("{} trên tường tự do cao hơn tường", o.kind.label()));
            }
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
            let bom = k.cost.as_ref().map(|cost| {
                let mut groups: Vec<(&'static str, i64)> = Vec::new();
                for l in &cost.lines {
                    match groups.iter_mut().find(|g| g.0 == l.group) {
                        Some(g) => g.1 += l.amount,
                        None => groups.push((l.group, l.amount)),
                    }
                }
                if cost.overhead > 0 {
                    groups.push(("Chi phí chung", cost.overhead));
                }
                let blines: Vec<Value> = cost.lines.iter().map(|l| json!({
                    "group": l.group, "label": l.label, "detail": l.detail, "amount": fmt_money(l.amount),
                })).collect();
                let parts: i64 = k.exploded.as_ref().map_or(0, |x| x.parts.iter().map(|p| p.qty).sum());
                json!({
                    "total": fmt_money(cost.total),
                    "overhead": fmt_money(cost.overhead),
                    "groups": groups.into_iter().map(|(g, v)| json!([g, fmt_money(v)])).collect::<Vec<_>>(),
                    "lines": blines,
                    "parts": parts,
                })
            });
            let row = json!({
                "name": i.name, "count": i.count, "unit": i.unit.short(), "ids": own, "notes": notes, "inner": inner,
                "qty": if i.unit.is_measured() { fmt_fixed(k.qty, dp) } else { fmt_dec(k.qty) },
                "price": fmt_money(k.unit_price), "amount": fmt_money(k.amount), "from_cost": i.price_mode == PriceMode::Cost,
                "unit_cost": k.unit_cost().map(fmt_money), "cost_total": k.cost_total.map(fmt_money),
                "missing_cost": i.cost_mode != CostMode::None && k.cost_total.is_none(),
                "bom": bom,
                "margin": k.margin().map(fmt_dec), "low": k.margin().is_some_and(|m| m < q.book.rates.min_margin_pct),
            });
            for id in own {
                objects.insert(id.to_string(), row.clone());
            }
            row
        }).collect();
        lines.push(json!({ "room": s.name, "sum": fmt_money(c.sections[&s.id]), "rows": rows }));
    }
    let mut area = Decimal::ZERO;
    let rooms: serde_json::Map<String, Value> = d.rooms.iter().enumerate().map(|(n, r)| {
        let s = room_size(&d.rooms, &d.walls, n);
        area += s.area;
        let f = |v: Decimal| fmt_fixed(v, 2);
        (r.id.to_string(), json!({ "area": f(s.area), "perimeter": f(s.perimeter), "wall": f(s.wall), "skirt": f(s.skirt), "ceiling": f(s.ceiling), "led": f(s.led) }))
    }).collect();
    let has = |id: &str| lib.products.iter().any(|p| p.id == id);
    let missing_stones: std::collections::BTreeSet<String> = d.objects.iter()
        .filter(|o| o.kind == PRODUCT && o.stone && !o.skip)
        .map(|o| stone_pid(o, &lib.book))
        .filter(|id| !id.is_empty() && !has(id))
        .collect();
    let missing: std::collections::BTreeSet<String> = (0..d.rooms.len()).flat_map(|n| finishing(d, n, &lib.book)).map(|f| f.1).filter(|id| !has(id)).collect();
    let mut warns = warnings(d);
    let seed_prods = if missing_stones.is_empty() && missing.is_empty() { Vec::new() } else { crate::seed::library().products };
    for id in missing_stones {
        let name = seed_prods.iter().find(|p| p.id == id).map_or_else(|| "Mặt đá bếp".into(), |p| p.name.clone());
        warns.push(Warning { ids: vec![], text: format!("Bảng giá không còn mục “{name}” nên mặt đá chưa được tính tiền") });
    }
    for id in missing {
        let name = seed_prods.iter().find(|p| p.id == id).map_or_else(|| id.clone(), |p| p.name.clone());
        warns.push(Warning { ids: vec![], text: format!("Bảng giá không còn mục “{name}” nên phần này chưa vào báo giá") });
    }
    json!({
        "rooms": rooms, "objects": objects, "lines": lines,
        "subtotal": fmt_money(c.subtotal), "cost": fmt_money(c.cost), "without_cost": c.without_cost,
        "profit": c.profit().map(fmt_money), "area": fmt_fixed(area, 2),
        "warnings": warns, "margin": c.margin().map(fmt_dec),
    })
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
            id: rid, name: name.into(), pts: vec![[x, y], [x + w, y], [x + w, y + l], [x, y + l]], h: 2700, wt: vec![], arc: vec![], thick: 100, floor: floor.into(), wall: wall.into(),
            openings: doors.iter().map(|&(kind, wall, at, w, h, sill)| Opening { id: next(), kind, wall, at, w, h, sill, flip: false, out: false, leaves: 0, color: String::new() }).collect(),
            finish: Finish::default(), finish_ids: FinishIds::default(), ceil: Ceil::default(),
        });
    };
    use OpeningKind::*;
    // Tường 0 = trên, 1 = phải, 2 = dưới, 3 = trái (đi theo chiều kim đồng hồ).
    room("Khách & bếp", (0, 0, 7000, 3800), "go-soi", "#f2eee6", &[(Sliding, 3, 700, 2400, 2300, 0), (Door, 1, 2750, 900, 2150, 0)]);
    room("Phòng ngủ Master", (0, 3900, 3600, 3400), "go-soi", "#e9e4da", &[(Door, 0, 2600, 800, 2150, 0), (Window, 3, 900, 1600, 1400, 900)]);
    room("Phòng ngủ 2", (3700, 3900, 3300, 3400), "go-soi", "#dfe5e1", &[(Door, 0, 100, 800, 2150, 0), (Window, 2, 1000, 1400, 1400, 900)]);
    room("Vệ sinh", (7100, 0, 1900, 2600), "gach-xam", "#e3e6e6", &[(Door, 3, 150, 700, 2100, 0)]);
    d.rooms[0].ceil = Ceil { drop: 150, border: 450, led: true };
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
            let col = if color.is_empty() { catalog::DEFAULT_WOOD_ID } else { color };
            let is_solid = lib.book.color(col).is_some_and(|c| !matches!(c.pattern.as_str(), "go" | "goth"));
            let spec = if is_solid && p.spec.front == "mdf17v" && lib.book.board("mdf17t").is_some() {
                let mut s = p.spec.clone();
                s.front = "mdf17t".into();
                Some(s)
            } else {
                None
            };
            Object {
                kind: PRODUCT.into(), w, d: dd, h, z: z.unwrap_or(p.elev), color: col.into(), color2: catalog::DEFAULT_WHITE_ID.into(),
                product: Some(Box::new(p.clone())), spec, stone: p.spec.top_rails, ..Object::default()
            }
        };
        d.objects.push(Object { id: oid, x, y, rot, ..o });
    };
    put("bep-duoi", 5500.0, 300.0, 0.0, None, Some([3000, 600, 810]), "ac-mel-ms-216-zn");
    put("bep-tren", 5500.0, 175.0, 0.0, None, Some([3000, 350, 800]), "ac-388ev");
    put("kinh-op", 5500.0, 4.0, 0.0, None, Some([3000, 0, 600]), "");
    put("tu-lanh", 3530.0, 360.0, 0.0, None, None, "");
    put("bep-tu", 6300.0, 310.0, 0.0, None, None, "");
    put("chau", 4700.0, 310.0, 0.0, None, None, "");
    put("ban-an", 5500.0, 2500.0, 0.0, None, None, "");
    for (x, y, r) in [(5100.0, 1900.0, 0.0), (5900.0, 1900.0, 0.0), (5100.0, 3100.0, 180.0), (5900.0, 3100.0, 180.0)] {
        put("ghe-an", x, y, r, None, None, "");
    }
    put("den-tha", 5500.0, 2500.0, 0.0, None, None, "");
    put("ke-tv", 1700.0, 200.0, 0.0, None, Some([2200, 400, 400]), "ac-440rl");
    put("tv", 1700.0, 35.0, 0.0, None, None, "");
    put("tham", 1350.0, 2150.0, 0.0, None, Some([2300, 1500, 12]), "");
    put("sofa", 1300.0, 3250.0, 180.0, None, None, "");
    put("ban-tra", 1350.0, 2100.0, 0.0, None, Some([1000, 550, 400]), "");
    put("tu-giay", 5650.0, 3625.0, 180.0, None, Some([1200, 350, 1200]), "ac-388ev");
    put("cay", 300.0, 300.0, 0.0, None, Some([500, 500, 1300]), "");
    put("tu-ao", 1300.0, 7000.0, 180.0, None, Some([2600, 600, 2400]), "ac-388ev");
    put("giuong", 2575.0, 5450.0, 90.0, None, None, "ac-440rl");
    put("tab", 3400.0, 6500.0, 90.0, None, None, "ac-440rl");
    put("rem", 70.0, 5600.0, 270.0, None, Some([2200, 140, 2600]), "");
    put("tu-ao-lua", 6675.0, 6300.0, 90.0, None, Some([2000, 650, 2400]), "gml-mel-ml-217");
    put("giuong-12", 4750.0, 6275.0, 180.0, None, None, "mp-mel-mh202");
    put("ban", 6300.0, 4200.0, 0.0, None, None, "mp-mel-mh202");
    put("ghe-xoay", 6300.0, 4750.0, 180.0, None, None, "");
    put("may-tinh", 6300.0, 4050.0, 0.0, None, None, "");
    put("tu-lavabo", 8750.0, 700.0, 90.0, None, None, "ac-388ev");
    put("lavabo", 8800.0, 700.0, 90.0, None, None, "");
    put("bon-cau", 8650.0, 1600.0, 90.0, None, None, "");
    d.next_id = oid;
    d
}

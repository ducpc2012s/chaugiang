//! Biên dạng tấm: đường bao có bo góc, khoét mép; lỗ khoét thủng; phần phay nông trên mặt cánh.
//! Mọi số tính bằng phần mười mm trong mặt tấm: x theo chiều dài (theo vân), y theo chiều rộng.
//! Hình 3D, bản vẽ sản xuất, nẹp và tiền phay đều lấy từ đây nên không thể lệch nhau.

use crate::choices;
use serde::{Deserialize, Serialize};

choices!(/// Nét khoét, bo trên một tấm.
CutKind {
    Round = "tron", "Lỗ tròn";
    Rect = "chunhat", "Lỗ chữ nhật";
    Oval = "bau", "Lỗ bầu dục";
    Arc = "cung", "Khoét cung ở mép";
    Bay = "mang", "Khoét máng ở mép";
    Fillet = "bo", "Bo tròn góc";
    Bevel = "vat", "Vát góc";
    Bow = "vong", "Cong cả cạnh";
});

impl CutKind {
    /// Lỗ nằm lọt trong lòng tấm.
    pub fn inside(self) -> bool {
        matches!(self, CutKind::Round | CutKind::Rect | CutKind::Oval)
    }
}

/// Một nét khoét. Vị trí đo từ đầu, giữa hoặc cuối cạnh nên tấm đổi cỡ thì nét đi theo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cut {
    /// Tấm nào: “tên#số thứ tự” trong khoang hoặc ô chứa nó.
    pub on: String,
    pub kind: CutKind,
    /// Cạnh (khoét mép, cong cả cạnh): 0, 1 = hai cạnh dài phía gốc, phía xa; 2, 3 = hai cạnh ngắn.
    /// Góc (bo, vát): +1 = phía xa theo chiều dài, +2 = phía xa theo chiều rộng.
    pub at: u8,
    /// Mốc đo theo chiều dài, chiều rộng: -1 = đầu, 0 = giữa, 1 = cuối. Khoét mép chỉ dùng số đầu.
    pub from: [i8; 2],
    /// Tâm nét khoét cách mốc, mm (từ đầu và cuối đo vào trong; từ giữa thì dương là về phía cuối).
    pub pos: [i64; 2],
    /// Đường kính, dài, bề rộng miệng, bán kính… / rộng, độ sâu.
    pub a: i64,
    pub b: i64,
    /// Bo góc trong của lỗ chữ nhật và máng.
    pub r: i64,
    /// Ngàm ghép: không dán nẹp.
    #[serde(skip)]
    pub raw: bool,
}

impl Default for Cut {
    fn default() -> Self {
        Cut { on: String::new(), kind: CutKind::Round, at: 0, from: [0, 0], pos: [0, 0], a: 60, b: 0, r: 0, raw: false }
    }
}

/// Đỉnh của đường khép kín, đi ngược chiều kim đồng hồ quanh phần được bao.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(into = "[i64; 3]")]
pub struct Vtx {
    pub x: i64,
    pub y: i64,
    /// Đoạn tới đỉnh kế: 0 = thẳng, khác 0 = cung không quá nửa vòng, tâm nằm bên trái khi dương.
    pub r: i64,
    /// Đoạn này thuộc cạnh nào của khổ bao (bit 0–3) và có phải nét cắt thêm không.
    pub e: u8,
}

impl From<Vtx> for [i64; 3] {
    fn from(v: Vtx) -> Self {
        [v.x, v.y, v.r]
    }
}

const CUT: u8 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MillKind {
    /// Đáy phẳng / rãnh chữ V / rãnh lòng máng.
    Flat,
    Vee,
    Flute,
    /// Đáy dốc, sâu nhất ở cạnh 0–3.
    Slope(u8),
}

/// Phần phay nông trên mặt ngoài cánh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mill {
    /// Trái, dưới, phải, trên.
    pub rect: [i64; 4],
    /// Phần giữ nguyên ở giữa.
    pub isle: Option<[i64; 4]>,
    pub depth: i64,
    pub kind: MillKind,
}

impl Serialize for Mill {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let k = match self.kind {
            MillKind::Flat => 0,
            MillKind::Vee => 1,
            MillKind::Flute => 2,
            MillKind::Slope(e) => 3 + e,
        };
        (self.rect, self.isle, self.depth, k).serialize(s)
    }
}

#[derive(Clone, Debug, Default, PartialEq, PartialOrd, Serialize)]
pub struct Form {
    /// Rỗng = nguyên hình chữ nhật.
    #[serde(rename = "o", skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<Vtx>,
    #[serde(rename = "h", skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<Vtx>>,
    #[serde(rename = "c", skip_serializing_if = "Vec::is_empty")]
    pub mills: Vec<Mill>,
    /// Chiều dài đường cắt ngoài khổ chữ nhật, mm; không gồm phần đã tính trong giá kiểu cánh.
    #[serde(skip)]
    pub cnc: i64,
}

type P = (f64, f64);

fn seg_len(a: Vtx, b: Vtx) -> f64 {
    let c = ((a.x - b.x) as f64).hypot((a.y - b.y) as f64);
    if a.r == 0 { c } else { let r = a.r.abs() as f64; 2.0 * r * (c / 2.0 / r).min(1.0).asin() }
}

/// Bán kính của cung có dây `c` và độ vồng `s`.
fn sagitta(c: i64, s: i64) -> i64 {
    let (c, s) = (c as f64, s.max(1) as f64);
    ((c * c / 4.0 + s * s) / (2.0 * s)).round() as i64
}

fn pairs(p: &[Vtx]) -> impl Iterator<Item = (Vtx, Vtx)> + '_ {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()]))
}

/// Điểm giữa cung, để biết khung bao.
fn arc_points(a: Vtx, b: Vtx, n: usize) -> Vec<P> {
    let (p, q) = ((a.x as f64, a.y as f64), (b.x as f64, b.y as f64));
    if a.r == 0 {
        return (0..n).map(|k| { let t = k as f64 / n as f64; (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t) }).collect();
    }
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let c = dx.hypot(dy).max(1e-9);
    let r = (a.r.abs() as f64).max(c / 2.0);
    let k = (r * r - c * c / 4.0).max(0.0).sqrt() * a.r.signum() as f64;
    let m = ((p.0 + q.0) / 2.0 - dy / c * k, (p.1 + q.1) / 2.0 + dx / c * k);
    let start = (p.1 - m.1).atan2(p.0 - m.0);
    let sweep = 2.0 * (c / 2.0 / r).min(1.0).asin() * a.r.signum() as f64;
    (0..n).map(|k| { let t = start + sweep * k as f64 / n as f64; (m.0 + r * t.cos(), m.1 + r * t.sin()) }).collect()
}

/// Đường khép kín thành các điểm cách nhau không quá 5 mm.
fn flat(p: &[Vtx]) -> Vec<P> {
    pairs(p).flat_map(|(a, b)| arc_points(a, b, ((seg_len(a, b) / 50.0).ceil() as usize).max(1))).collect()
}

fn within(poly: &[P], p: P) -> bool {
    let mut c = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
    }
    c
}

fn dist(a: P, b: P, p: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (a.0 + dx * t - p.0).hypot(a.1 + dy * t - p.1)
}

/// Hộp bao của một đường khép kín: trái, dưới, phải, trên.
pub fn bounds(p: &[Vtx]) -> [i64; 4] {
    flat(p).into_iter().fold([i64::MAX, i64::MAX, i64::MIN, i64::MIN], |b, (x, y)| [b[0].min(x.floor() as i64), b[1].min(y.floor() as i64), b[2].max(x.ceil() as i64), b[3].max(y.ceil() as i64)])
}

/// Lỗ chữ nhật `[trái, dưới, phải, trên]` bo góc `r`; bo hết cỡ thành lỗ bầu dục hoặc tròn.
pub fn ring([x0, y0, x1, y1]: [i64; 4], r: i64) -> Vec<Vtx> {
    let r = r.min((x1 - x0) / 2).min((y1 - y0) / 2).max(0);
    let v = |x, y, r| Vtx { x, y, r, e: CUT };
    let all = if r == 0 {
        vec![v(x0, y0, 0), v(x1, y0, 0), v(x1, y1, 0), v(x0, y1, 0)]
    } else {
        vec![v(x0 + r, y0, 0), v(x1 - r, y0, r), v(x1, y0 + r, 0), v(x1, y1 - r, r), v(x1 - r, y1, 0), v(x0 + r, y1, r), v(x0, y1 - r, 0), v(x0, y0 + r, r)]
    };
    tidy(all)
}

/// Bỏ các đoạn dài bằng 0.
fn tidy(v: Vec<Vtx>) -> Vec<Vtx> {
    let n = v.len();
    (0..n).filter(|i| { let q = v[(i + 1) % n]; (v[*i].x, v[*i].y) != (q.x, q.y) }).map(|i| v[i]).collect()
}

impl Form {
    pub fn plain(&self) -> bool {
        self.outline.is_empty() && self.holes.is_empty() && self.mills.is_empty()
    }

    /// Dựng biên dạng của tấm `l` × `w` mm. Nét nào không vừa tấm thì bỏ và ghi lại lý do.
    pub fn build(l: i64, w: i64, cuts: &[Cut], notes: &mut Vec<String>) -> Form {
        let mut f = Form::default();
        if cuts.is_empty() {
            return f;
        }
        let size = [l * 10, w * 10];
        let spot = |k: usize, c: &Cut| match c.from[k] {
            -1 => c.pos[k] * 10,
            1 => size[k] - c.pos[k] * 10,
            _ => size[k] / 2 + c.pos[k] * 10,
        };
        let name = |c: &Cut| c.kind.label().to_lowercase();
        // Góc: (ăn vào chiều dài, ăn vào chiều rộng, bo tròn).
        let mut corner = [(0i64, 0i64, false); 4];
        let mut bow = [0i64; 4];
        let mut bites: [Vec<(i64, i64, &Cut)>; 4] = Default::default();
        for c in cuts {
            let at = (c.at & 3) as usize;
            match c.kind {
                CutKind::Fillet | CutKind::Bevel if c.a > 0 => {
                    let round = c.kind == CutKind::Fillet;
                    let (a, b) = if round || c.b <= 0 { let r = (c.a * 10).min(size[0]).min(size[1]); (r, r) } else { ((c.a * 10).min(size[0]), (c.b * 10).min(size[1])) };
                    corner[at] = (a, b, round);
                }
                CutKind::Bow if c.b > 0 => bow[at] = (c.b * 10).min(size[usize::from(at < 2)] - 200).min(size[usize::from(at >= 2)] / 2),
                CutKind::Arc | CutKind::Bay if c.a > 0 && c.b > 0 => {
                    let k = usize::from(at >= 2);
                    let mid = spot(k, &Cut { from: [c.from[0]; 2], pos: [c.pos[0]; 2], ..c.clone() });
                    bites[at].push((mid - c.a * 5, mid + c.a * 5, c));
                }
                _ => {}
            }
        }
        // Hai góc chung một cạnh không được ăn vào nhau.
        for (i, j, k) in [(0, 1, 0), (2, 3, 0), (0, 2, 1), (1, 3, 1)] {
            let leg = |c: (i64, i64, bool)| if k == 0 { c.0 } else { c.1 };
            let sum = leg(corner[i]) + leg(corner[j]);
            if sum > size[k] {
                for c in [i, j] {
                    let v = leg(corner[c]) * size[k] / sum;
                    let q = &mut corner[c];
                    if q.2 { (q.0, q.1) = (v, v) } else if k == 0 { q.0 = v } else { q.1 = v }
                }
            }
        }
        for (e, ends) in [[0, 1], [2, 3], [0, 2], [1, 3]].into_iter().enumerate() {
            if bow[e] > 0 {
                ends.iter().for_each(|c| corner[*c] = (0, 0, false));
                if !bites[e].is_empty() {
                    notes.push("đã cong cả cạnh thì không khoét thêm ở cạnh đó".into());
                    bites[e].clear();
                }
            }
        }
        let mut out: Vec<Vtx> = vec![];
        // Đi ngược chiều kim đồng hồ: cạnh 0, 3, 1, 2; mỗi cạnh từ góc `c0` tới góc `c1`.
        for (e, c0, c1, fwd) in [(0usize, 0usize, 1usize, true), (3, 1, 3, true), (1, 3, 2, false), (2, 2, 0, false)] {
            let k = usize::from(e >= 2);
            let len = size[k];
            let deep = size[1 - k];
            // Điểm cách đầu cạnh `s` theo chiều đi, lùi vào trong `d`.
            let at = |s: i64, d: i64| {
                let u = if fwd { s } else { len - s };
                match e { 0 => (u, d), 1 => (u, size[1] - d), 2 => (d, u), _ => (size[0] - d, u) }
            };
            let v = |(x, y): (i64, i64), r: i64, e: u8| Vtx { x, y, r, e };
            let leg = |c: usize| if k == 0 { corner[c].0 } else { corner[c].1 };
            // Cạnh bên cong thì cạnh này ngắn lại.
            let near = |c: usize| { let side = if k == 0 { 2 + (c & 1) } else { c >> 1 }; bow[side] };
            let (s0, s1) = (leg(c0) + near(c0), len - leg(c1) - near(c1));
            let bit = 1u8 << e;
            if bow[e] > 0 {
                let chord = len - near(c0) - near(c1);
                out.push(v(at(near(c0), bow[e]), sagitta(chord, bow[e]), bit | CUT));
                continue;
            }
            out.push(v(at(s0, 0), 0, bit));
            let mut list: Vec<(i64, i64, &Cut)> = bites[e].iter().map(|(a, b, c)| if fwd { (*a, *b, *c) } else { (len - b, len - a, *c) }).collect();
            list.sort_by_key(|b| b.0);
            let mut from = s0;
            for (a, b, c) in list {
                let d = (c.b * 10).min(if c.kind == CutKind::Arc { (b - a) / 2 } else { deep });
                let clear = |a: i64, b: i64| a >= from && b <= s1;
                if !clear(a, b) || d > deep - 200 {
                    notes.push(format!("{} {}×{} mm không vừa cạnh tấm nên đã bỏ", name(c), c.a, c.b));
                    continue;
                }
                let m = if c.raw { CUT } else { bit | CUT };
                if c.kind == CutKind::Arc {
                    out.push(v(at(a, 0), -sagitta(b - a, d), m));
                } else {
                    let r = (c.r * 10).min((b - a) / 2).min(d);
                    out.extend([v(at(a, 0), 0, m), v(at(a, d - r), -r, m), v(at(a + r, d), 0, m), v(at(b - r, d), -r, m), v(at(b, d - r), 0, m)]);
                }
                out.push(v(at(b, 0), 0, bit));
                from = b;
            }
            let (a, b, round) = corner[c1];
            if a > 0 || b > 0 {
                let next = [3, 1, 2, 0][[0, 3, 1, 2].iter().position(|q| *q == e).unwrap()];
                out.push(v(at(s1, 0), if round { a } else { 0 }, bit | 1 << next | CUT));
            }
        }
        let out = tidy(out);
        if out.iter().any(|v| v.e & CUT != 0) {
            f.outline = out;
        }
        // Lỗ khoét.
        for c in cuts.iter().filter(|c| c.kind.inside() && c.a > 0) {
            let (x, y) = (spot(0, c), spot(1, c));
            let (a, b) = if c.kind == CutKind::Round || c.b <= 0 { (c.a, c.a) } else { (c.a, c.b) };
            let r = match c.kind { CutKind::Rect => c.r * 10, _ => i64::MAX };
            let h = ring([x - a * 5, y - b * 5, x + a * 5, y + b * 5], r);
            let area = f.edge_poly(size);
            let ok = flat(&h).iter().all(|p| p.0 >= 0.0 && p.1 >= 0.0 && p.0 <= size[0] as f64 && p.1 <= size[1] as f64 && within(&area, *p) && gap(&area, *p) >= 50.0);
            if !ok {
                notes.push(format!("{} {a}×{b} mm chạm mép tấm nên đã bỏ, hãy dời vào trong hoặc dùng khoét mép", name(c)));
            } else if f.holes.iter().any(|o| { let q = flat(o); flat(&h).iter().any(|p| within(&q, *p) || gap(&q, *p) < 50.0) || q.iter().any(|p| within(&flat(&h), *p)) }) {
                notes.push(format!("{} {a}×{b} mm chồng lên lỗ khác nên đã bỏ", name(c)));
            } else {
                f.holes.push(h);
            }
        }
        f.cnc = f.path_mm();
        f
    }

    /// Đường bao thành đa giác, tấm thường là hình chữ nhật.
    fn edge_poly(&self, [l, w]: [i64; 2]) -> Vec<P> {
        if self.outline.is_empty() { vec![(0.0, 0.0), (l as f64, 0.0), (l as f64, w as f64), (0.0, w as f64)] } else { flat(&self.outline) }
    }

    fn path_mm(&self) -> i64 {
        let cut: f64 = pairs(&self.outline).filter(|(a, _)| a.e & CUT != 0).map(|(a, b)| seg_len(a, b)).sum();
        let holes: f64 = self.holes.iter().flat_map(|h| pairs(h).map(|(a, b)| seg_len(a, b)).collect::<Vec<_>>()).sum();
        ((cut + holes) / 10.0).round() as i64
    }

    /// Chiều dài nẹp của tấm có biên dạng; cạnh cong, cạnh khoét dán nẹp nếu cạnh gốc của nó có nẹp.
    pub fn edge_mm(&self, band: [bool; 4]) -> Option<i64> {
        let on = (0..4).filter(|k| band[*k]).fold(0u8, |m, k| m | 1 << k);
        (!self.outline.is_empty()).then(|| (pairs(&self.outline).filter(|(a, _)| a.e & on != 0).map(|(a, b)| seg_len(a, b)).sum::<f64>() / 10.0).round() as i64)
    }

    /// Các đoạn đường bao kèm “có dán nẹp không”, để vẽ.
    pub fn segments(&self, band: [bool; 4]) -> Vec<(Vtx, Vtx, bool)> {
        let on = (0..4).filter(|k| band[*k]).fold(0u8, |m, k| m | 1 << k);
        pairs(&self.outline).map(|(a, b)| (a, b, a.e & on != 0)).collect()
    }

    /// Phần đã khoét bỏ hoặc sát nét khoét dưới 1 mm có chạm một lỗ khoan chạy từ `p` tới `q`, bán kính `r` không.
    pub fn hits(&self, size: [i64; 2], p: [i64; 2], q: [i64; 2], r: i64) -> bool {
        if self.outline.is_empty() && self.holes.is_empty() {
            return false;
        }
        let area = self.edge_poly(size);
        let holes: Vec<Vec<P>> = self.holes.iter().map(|h| flat(h)).collect();
        let cut: Vec<(P, P)> = pairs(&self.outline).filter(|(a, _)| a.e & CUT != 0).flat_map(|(a, b)| {
            let mut v = arc_points(a, b, ((seg_len(a, b) / 50.0).ceil() as usize).max(1));
            v.push((b.x as f64, b.y as f64));
            v.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()
        }).collect();
        let n = (((p[0] - q[0]).abs() + (p[1] - q[1]).abs()) / 50).max(1);
        let near = r as f64 + 10.0;
        (0..=n).any(|k| {
            // Miệng lỗ ở cạnh nằm đúng trên đường bao: xét điểm nhích vào trong 0,1 mm.
            let at = |i: usize| { let v = p[i] as f64 + (q[i] - p[i]) as f64 * k as f64 / n as f64; v.clamp(1.0, size[i] as f64 - 1.0) };
            let c = (at(0), at(1));
            !within(&area, c) || holes.iter().any(|h| within(h, c) || gap(h, c) < near) || cut.iter().any(|(a, b)| dist(*a, *b, c) < near)
        })
    }

    /// Cạnh ngắn phía gốc (`far` = phía xa) còn lại tới đâu tính theo chiều rộng, phần mười mm.
    pub fn reach(&self, far: bool, [l, w]: [i64; 2]) -> i64 {
        let x = if far { l } else { 0 };
        self.outline.iter().filter(|v| v.x == x).map(|v| v.y).max().unwrap_or(w)
    }

    /// Nét phay hẹp (rãnh V, lòng máng) dừng trước chỗ khoét 6 mm.
    pub fn split_mills(&mut self) {
        let mut stop: Vec<[i64; 4]> = self.holes.iter().map(|h| bounds(h)).collect();
        let n = self.outline.len();
        for i in 0..n {
            let (a, b) = (self.outline[i], self.outline[(i + 1) % n]);
            if a.e & CUT != 0 {
                stop.push(bounds(&[a, Vtx { r: 0, ..b }]));
            }
        }
        for b in stop.iter().map(|b| [b[0] - 60, b[1] - 60, b[2] + 60, b[3] + 60]) {
            self.mills = self.mills.iter().flat_map(|m| {
                let r = m.rect;
                let clear = r[2] <= b[0] || r[0] >= b[2] || r[3] <= b[1] || r[1] >= b[3];
                if clear || !matches!(m.kind, MillKind::Vee | MillKind::Flute) || m.isle.is_some() {
                    return vec![*m];
                }
                [[r[0], r[1], b[0], r[3]], [b[2], r[1], r[2], r[3]]].into_iter().filter(|q| q[2] - q[0] > 200).map(|rect| Mill { rect, ..*m }).collect()
            }).collect();
        }
    }

    /// Lật theo chiều dài, theo chiều rộng, rồi xếp lại đỉnh để hai tấm giống nhau cho cùng một dãy số.
    pub fn flip(&self, fx: bool, fy: bool, [l, w]: [i64; 2]) -> Form {
        let turn = fx != fy;
        let edge = |e: u8| {
            let mut o = e & CUT;
            for k in 0..4u8 {
                if e & (1 << k) != 0 {
                    let far = if k < 2 { fy } else { fx };
                    o |= 1 << if far { k ^ 1 } else { k };
                }
            }
            o
        };
        let path = |p: &Vec<Vtx>| {
            let mut v: Vec<Vtx> = p.iter().map(|q| Vtx { x: if fx { l - q.x } else { q.x }, y: if fy { w - q.y } else { q.y }, r: q.r, e: edge(q.e) }).collect();
            if turn {
                // Lật gương đảo chiều đi: cung và cạnh của đoạn chuyển sang đỉnh đứng trước.
                v.reverse();
                let old = v.clone();
                let n = v.len();
                for i in 0..n {
                    (v[i].r, v[i].e) = (old[(i + 1) % n].r, old[(i + 1) % n].e);
                }
            }
            if let Some(k) = (0..v.len()).min_by_key(|k| v[*k]) {
                v.rotate_left(k);
            }
            v
        };
        let rect = |r: [i64; 4]| {
            let (a, c) = if fx { (l - r[2], l - r[0]) } else { (r[0], r[2]) };
            let (b, d) = if fy { (w - r[3], w - r[1]) } else { (r[1], r[3]) };
            [a, b, c, d]
        };
        let mut holes: Vec<Vec<Vtx>> = self.holes.iter().map(&path).collect();
        holes.sort();
        let mut mills: Vec<Mill> = self.mills.iter().map(|m| Mill {
            rect: rect(m.rect), isle: m.isle.map(rect), depth: m.depth,
            kind: if let MillKind::Slope(e) = m.kind { MillKind::Slope(if if e < 2 { fy } else { fx } { e ^ 1 } else { e }) } else { m.kind },
        }).collect();
        mills.sort();
        Form { outline: path(&self.outline), holes, mills, cnc: self.cnc }
    }
}

/// Khoảng cách từ điểm tới đường khép kín.
fn gap(poly: &[P], p: P) -> f64 {
    (0..poly.len()).map(|i| dist(poly[i], poly[(i + 1) % poly.len()], p)).fold(f64::MAX, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(kind: CutKind, at: u8, a: i64, b: i64) -> Cut {
        Cut { kind, at, a, b, ..Cut::default() }
    }
    fn make(cuts: &[Cut]) -> (Form, Vec<String>) {
        let mut n = vec![];
        (Form::build(600, 300, cuts, &mut n), n)
    }

    #[test]
    fn lengths_match_hand_sums() {
        let pi = std::f64::consts::PI;
        // Bo góc xa R100: cạnh dài 500, cạnh ngắn 200, cung một phần tư.
        let (f, n) = make(&[cut(CutKind::Fillet, 3, 100, 0)]);
        assert!(n.is_empty());
        assert_eq!(f.edge_mm([false, true, false, false]), Some((500.0 + pi * 50.0).round() as i64));
        assert_eq!(f.edge_mm([true, false, false, false]), Some(600));
        assert_eq!(f.cnc, (pi * 50.0).round() as i64);
        // Khoét bán nguyệt 200 giữa mép trước: hai đoạn 200 và nửa vòng tròn R100.
        let (f, _) = make(&[cut(CutKind::Arc, 1, 200, 100)]);
        assert_eq!(f.edge_mm([false, true, false, false]), Some((400.0 + pi * 100.0).round() as i64));
        // Lỗ tròn Φ60 và lỗ bầu dục 110×30.
        let (f, _) = make(&[Cut { pos: [-100, 0], ..cut(CutKind::Round, 0, 60, 0) }, Cut { pos: [100, 0], ..cut(CutKind::Oval, 0, 110, 30) }]);
        assert_eq!(f.cnc, (pi * 60.0 + 160.0 + pi * 30.0).round() as i64);
        assert!(f.edge_mm([true; 4]).is_none());
        // Cong cả cạnh: dây 600, vồng 60.
        let (f, _) = make(&[cut(CutKind::Bow, 1, 0, 60)]);
        let r = (300.0f64 * 300.0 + 3600.0) / 120.0;
        assert!((f.edge_mm([false, true, false, false]).unwrap() as f64 - 2.0 * r * (300.0 / r).asin()).abs() < 1.0);
    }

    #[test]
    fn oversize_cuts_are_dropped_or_clamped() {
        let (f, n) = make(&[cut(CutKind::Round, 0, 400, 0)]);
        assert!(f.holes.is_empty() && n.len() == 1);
        let (f, n) = make(&[cut(CutKind::Arc, 1, 700, 50)]);
        assert!(f.outline.is_empty() && n.len() == 1);
        // Bo góc lớn quá thì thu về vừa tấm.
        let (f, _) = make(&[cut(CutKind::Fillet, 3, 900, 0)]);
        assert_eq!(f.cnc, (std::f64::consts::PI * 150.0).round() as i64);
        let (f, _) = make(&[cut(CutKind::Fillet, 1, 250, 0), cut(CutKind::Fillet, 3, 250, 0)]);
        assert!(f.outline.iter().all(|v| (0..=6000).contains(&v.x) && (0..=3000).contains(&v.y)));
    }

    #[test]
    fn flipping_twice_gives_the_same_form() {
        let (f, _) = make(&[cut(CutKind::Fillet, 3, 100, 0), Cut { pos: [40, 0], ..cut(CutKind::Bay, 0, 120, 30) }, Cut { pos: [40, 20], ..cut(CutKind::Rect, 0, 90, 40) }]);
        let norm = f.flip(false, false, [6000, 3000]);
        for (x, y) in [(true, false), (false, true), (true, true)] {
            let g = f.flip(x, y, [6000, 3000]);
            assert_eq!(g.flip(x, y, [6000, 3000]), norm);
            let b = |k: usize| k == if y { 0 } else { 1 };
            assert_eq!(g.edge_mm([b(0), b(1), false, false]), f.edge_mm([false, true, false, false]));
        }
        assert!(f.hits([6000, 3000], [5950, 2950], [5950, 2950], 25));
        assert!(!f.hits([6000, 3000], [300, 2500], [300, 2500], 25));
        assert!(f.hits([6000, 3000], [3400, 1700], [3400, 1700], 25));
    }
}

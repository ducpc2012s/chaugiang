//! Hệ liên kết: từ chỗ đứng của từng tấm ván, tìm nơi hai tấm giáp nhau rồi đặt ốc cam, chốt,
//! vít; thêm lỗ bản lề, ray, chốt đỡ đợt, rãnh hậu; và quy mọi thứ về mặt phẳng từng tấm
//! để vẽ bản khoan. Mọi vị trí lỗ tính bằng phần mười mm.

use crate::calc::*;
use crate::form::Form;
use crate::model::*;
use crate::style::DoorStyle;

pub const CAM: &str = "lk-cam";
pub const DOWEL: &str = "lk-chot";
pub const SCREW: &str = "lk-vit";
pub const PIN: &str = "lk-dot";

/// Hai lỗ kề nhau phải còn ít nhất 1 mm gỗ.
const WALL: i64 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Use {
    Cam,
    Bolt,
    Dowel,
    Screw,
    Cup,
    CupScrew,
    Plate,
    Slide,
    Pin,
    Rod,
    Handle,
    Front,
}

impl Use {
    pub fn label(self) -> &'static str {
        match self {
            Use::Cam => "Ốc cam",
            Use::Bolt => "Chân ốc cam",
            Use::Dowel => "Chốt gỗ",
            Use::Screw => "Vít liên kết",
            Use::Cup => "Chén bản lề",
            Use::CupScrew => "Vít chén bản lề",
            Use::Plate => "Đế bản lề",
            Use::Slide => "Ray ngăn kéo",
            Use::Pin => "Chốt đỡ đợt",
            Use::Rod => "Tâm suốt treo",
            Use::Handle => "Tay nắm",
            Use::Front => "Vít mặt ngăn kéo",
        }
    }
}

/// Lỗ khoan trong hệ tọa độ của tủ.
#[derive(Clone, Debug, PartialEq)]
pub struct Bore {
    /// Tâm miệng lỗ.
    pub at: [i64; 3],
    pub axis: Axis,
    /// Mũi khoan đi theo chiều dương hay âm của trục.
    pub sign: i64,
    pub dia: i64,
    pub depth: i64,
    pub through: bool,
    pub usage: Use,
    /// Lỗ cùng một liên kết được phép thông nhau (ốc cam và chân của nó).
    pub joint: usize,
}

impl Bore {
    /// Khối gỗ bị khoét, theo hộp bao.
    fn hull(&self) -> [(i64, i64); 3] {
        let r = self.dia / 2;
        let mut b = [0, 1, 2].map(|k| (self.at[k] - r, self.at[k] + r));
        let (k, end) = (self.axis as usize, self.at[self.axis as usize] + self.sign * self.depth);
        b[k] = (self.at[k].min(end), self.at[k].max(end));
        b
    }
    fn hits(&self, o: &Bore) -> bool {
        if self.joint == o.joint && self.joint > 0 {
            return false;
        }
        let (a, b) = (self.hull(), o.hull());
        if (0..3).any(|k| a[k].0 - WALL >= b[k].1 || b[k].0 - WALL >= a[k].1) {
            return false;
        }
        if self.axis != o.axis {
            return true;
        }
        let d2: i64 = (0..3).filter(|k| *k != self.axis as usize).map(|k| (self.at[k] - o.at[k]).pow(2)).sum();
        d2 < ((self.dia + o.dia) / 2 + WALL).pow(2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// Mặt chính: mặt có nhiều lỗ hơn, là mặt được vẽ.
    Top,
    Under,
    Left,
    Right,
    Bottom,
    Upper,
}

impl Side {
    pub fn label(self) -> &'static str {
        match self {
            Side::Top => "Mặt vẽ",
            Side::Under => "Mặt sau",
            Side::Left => "Cạnh trái",
            Side::Right => "Cạnh phải",
            Side::Bottom => "Cạnh dưới",
            Side::Upper => "Cạnh trên",
        }
    }
}

/// Lỗ trên bản vẽ tấm: gốc ở góc trái dưới khi nhìn thẳng vào mặt chính.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hole {
    pub side: Side,
    pub x: i64,
    pub y: i64,
    /// Lỗ ở cạnh: tâm cách mặt chính.
    pub z: i64,
    pub dia: i64,
    pub depth: i64,
    pub through: bool,
    pub usage: Use,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Slot {
    pub top: bool,
    /// Trái, dưới, phải, trên.
    pub rect: [i64; 4],
    pub depth: i64,
}

/// Một loại tấm: cùng khổ, cùng nẹp, cùng lỗ. Mỗi loại một bản vẽ và một mã.
#[derive(Clone, Debug, PartialEq)]
pub struct Blank {
    pub name: String,
    pub board: String,
    pub edge: String,
    pub front: bool,
    pub color: String,
    /// Dài (theo vân), rộng, dày thành phẩm, mm.
    pub size: [i64; 3],
    /// Khổ cắt trước khi dán nẹp, phần mười mm.
    pub cut: [i64; 2],
    /// Nẹp ở cạnh dưới, trên, trái, phải của hình vẽ.
    pub band: [bool; 4],
    pub notch: [i64; 2],
    /// Góc khoét nằm bên phải, nằm phía trên.
    pub notch_at: [bool; 2],
    pub holes: Vec<Hole>,
    pub slots: Vec<Slot>,
    pub qty: i64,
    /// Bo góc, khoét và phần phay, trong hệ của hình vẽ; phay mặt cánh nằm ở mặt không vẽ nếu `under`.
    pub form: Form,
    pub under: bool,
    pub style: DoorStyle,
    pub note: String,
}

impl Blank {
    /// Tấm này trong bảng cắt, theo khổ thành phẩm.
    pub fn part(&self) -> Part {
        let n = |a: bool, b: bool| i64::from(a) + i64::from(b);
        Part {
            name: self.name.clone(), board: self.board.clone(), l: self.size[0], w: self.size[1], qty: self.qty, edge: self.edge.clone(),
            edge_l: n(self.band[0], self.band[1]), edge_w: n(self.band[2], self.band[3]), front: self.front, color: self.color.clone(), notch: self.notch,
            trim: self.form.edge_mm(self.band), cnc: self.form.cnc, style: self.style,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Drilled {
    pub blanks: Vec<Blank>,
    /// Tấm thứ mấy của bản bóc tách thuộc loại nào.
    pub of: Vec<usize>,
    pub bores: Vec<Vec<Bore>>,
    pub hardware: Vec<(&'static str, i64)>,
    /// Lỗ đụng nhau: (loại tấm, mô tả).
    pub clashes: Vec<(usize, String)>,
    /// Phần không khoan sẵn, thợ làm tay.
    pub notes: Vec<String>,
}

/// Hộp của một tấm, phần mười mm.
#[derive(Clone, Copy)]
struct Slab {
    lo: [i64; 3],
    hi: [i64; 3],
    l: usize,
    w: usize,
    t: usize,
}

impl Slab {
    fn mid(&self, k: usize) -> i64 {
        (self.lo[k] + self.hi[k]) / 2
    }
    fn overlap(&self, o: &Slab, k: usize) -> (i64, i64) {
        (self.lo[k].max(o.lo[k]), self.hi[k].min(o.hi[k]))
    }
    /// Mặt của tấm này nhìn về phía `sign`.
    fn face(&self, sign: i64) -> i64 {
        if sign > 0 { self.hi[self.t] } else { self.lo[self.t] }
    }
}

/// Phần gỗ phay bỏ cho rãnh, và mặt tấm mà rãnh mở ra.
type Cut = ([(i64, i64); 3], i64);

const X: usize = 0;
const Y: usize = 1;
const Z: usize = 2;

fn slab(p: &Panel) -> Option<Slab> {
    if p.tilt.is_some() {
        return None;
    }
    own_slab(p)
}

/// Hộp của tấm trong hệ trục trước khi đặt xiên.
fn own_slab(p: &Panel) -> Option<Slab> {
    let (o, d) = p.own_frame()?;
    let (_, l, w) = p.place?;
    let (l, w) = (l as usize, w as usize);
    Some(Slab { lo: o.map(|v| v * 10), hi: [0, 1, 2].map(|k| (o[k] + d[k]) * 10), l, w, t: 3 - l - w })
}

/// Các tấm ghép cứng với nhau. Cánh, đợt, len chân, hậu và đáy ngăn kéo có cách lắp riêng.
fn framed(p: &Panel) -> bool {
    ["Hồi tủ", "Đáy", "Nóc góc", "Giằng", "Vách ngang", "Vách ngăn", "Đợt bo", "Nóc ô chai", "Thành ngăn kéo", "Đầu", "Vai giường", "Đuôi giường", "Thanh đỡ", "Mặt bàn", "Chân hồi", "Yếm bàn"]
        .iter().any(|n| p.name.starts_with(n)) && !p.name.starts_with("Đáy ngăn kéo")
}

struct Shop<'a> {
    x: &'a Exploded,
    j: &'a Joinery,
    slab: Vec<Option<Slab>>,
    /// Ván đặt ngoài theo m² (kính, nhôm) không khoan tại xưởng.
    outside: Vec<bool>,
    bores: Vec<Vec<Bore>>,
    slots: Vec<Vec<Cut>>,
    names: Vec<String>,
    joint: usize,
    notes: Vec<String>,
}

impl Shop<'_> {
    fn note(&mut self, s: impl Into<String>) {
        let s = s.into();
        if !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }
    /// Khoan vào mặt `sign` của tấm `p` tại điểm `at` (tọa độ theo bề dày được thay bằng mặt tấm).
    #[allow(clippy::too_many_arguments)]
    fn face(&mut self, p: usize, sign: i64, mut at: [i64; 3], dia: i64, depth: i64, usage: Use, joint: usize) {
        let Some(s) = self.slab[p].filter(|_| !self.outside[p]) else { return };
        at[s.t] = s.face(sign);
        let t = s.hi[s.t] - s.lo[s.t];
        if (0..3).any(|k| at[k] < s.lo[k] || at[k] > s.hi[k]) {
            self.note("Kích thước không đủ chỗ nên có lỗ rơi ra ngoài tấm và đã bỏ, xem cảnh báo cấu tạo rồi sửa cỡ tủ");
            return;
        }
        // Chốt đỡ hai đợt đối diện qua một vách mỏng dùng chung một lỗ xuyên.
        if usage == Use::Pin
            && let Some(o) = self.bores[p].iter_mut().find(|o| o.usage == usage && o.axis as usize == s.t && o.sign == sign && (0..3).all(|k| k == s.t || o.at[k] == at[k]) && o.depth + depth > t - 20)
        {
            (o.through, o.depth) = (true, t);
            return;
        }
        self.bores[p].push(Bore { at, axis: Axis::ALL[s.t], sign: -sign, dia, depth: depth.min(t), through: depth >= t, usage, joint });
    }
    fn blocked(&self, p: usize, b: &Bore) -> bool {
        self.bores[p].iter().any(|o| o.hits(b))
    }

    /// Mọi mối giáp: cạnh của tấm `e` tì vào mặt tấm `f`.
    fn joints(&mut self) {
        let n = self.x.panels.len();
        let ids: Vec<usize> = (0..n).filter(|i| self.slab[*i].is_some() && !self.outside[*i] && framed(&self.x.panels[*i])).collect();
        let mut sides: Vec<Vec<i64>> = vec![vec![]; n];
        for &e in &ids {
            let (pe, se) = (&self.x.panels[e], self.slab[e].unwrap());
            for (ax, far) in [(se.l, false), (se.l, true), (se.w, false), (se.w, true)] {
                for &f in &ids {
                    let (pf, sf) = (&self.x.panels[f], self.slab[f].unwrap());
                    if e == f || sf.t != ax || pe.unit != pf.unit || pe.motion != pf.motion || (if far { sf.lo[ax] != se.hi[ax] } else { sf.hi[ax] != se.lo[ax] }) {
                        continue;
                    }
                    let along = 3 - ax - se.t;
                    let (mut a, mut b) = se.overlap(&sf, along);
                    // Tấm chữ L: cạnh phía xa ngắn đi phần khoét.
                    if far {
                        b = b.min(se.hi[along] - if along == se.w { pe.notch[1] } else { pe.notch[0] } * 10);
                    }
                    a = a.max(se.lo[along]);
                    let (ta, tb) = se.overlap(&sf, se.t);
                    if b - a < 200 || tb - ta <= 0 {
                        continue;
                    }
                    if tb - ta < se.hi[se.t] - se.lo[se.t] {
                        self.note("Đáy, nóc nối hai tấm ngay dưới vách ngăn: bắt ke góc hoặc bọ đỡ tại mối nối, phần mềm không khoan sẵn");
                        continue;
                    }
                    sides[f].push(if far { -1 } else { 1 });
                    self.join(e, f, ax, if far { -1 } else { 1 }, along, (a, b));
                }
            }
        }
        // Tên gọi theo bên, để thợ không lắp ngược hai tấm đối xứng.
        for i in ids {
            let (p, s) = (&self.x.panels[i], self.slab[i].unwrap());
            let one = |v: i64| !sides[i].is_empty() && sides[i].iter().all(|k| *k == v);
            if s.t == X && !p.name.starts_with("Vách ngăn") {
                if one(1) {
                    self.names[i] = format!("{} trái", p.name);
                } else if one(-1) {
                    self.names[i] = format!("{} phải", p.name);
                }
            }
        }
    }

    /// `sign`: từ mặt tấm `f` đi về phía tấm `e`.
    fn join(&mut self, e: usize, f: usize, ax: usize, sign: i64, along: usize, (a, b): (i64, i64)) {
        let (se, sf) = (self.slab[e].unwrap(), self.slab[f].unwrap());
        let (te, tf) = (se.hi[se.t] - se.lo[se.t], sf.hi[sf.t] - sf.lo[sf.t]);
        if te < 150 || tf < 150 {
            self.note("Ván mỏng dưới 15 mm không đủ dày cho ốc cam và chốt: ghép bằng vít, ke góc");
            return;
        }
        if se.hi[ax] - se.lo[ax] < 900 {
            self.note(format!("{}: ngắn dưới 90 mm, không đủ chỗ khoan liên kết hai đầu, ghép bằng ke góc", self.x.panels[e].name));
            return;
        }
        let cam_face = self.cam_face(e, f);
        let (len, mid, m) = (b - a, (a + b) / 2, self.j.margin * 10);
        let even = |step: i64| -> Vec<i64> {
            let n = ((len - 2 * m) + step - 1) / step.max(1);
            (0..=n.max(1)).map(|k| a + m + k * (len - 2 * m) / n.max(1)).collect()
        };
        // Mối ngắn: hai liên kết sát giữa; mối dài: hai đầu và chia đều phần giữa.
        let short = len < 2 * m + 960;
        let (mains, dowels) = match self.j.kind {
            JoinKind::Dowel if len < 560 => (vec![], vec![mid]),
            JoinKind::Dowel if short => (vec![], vec![mid - 160, mid + 160]),
            JoinKind::Dowel => (vec![], even(1500)),
            JoinKind::Screw if len < 800 => (vec![mid], vec![]),
            JoinKind::Screw if short => (vec![mid - 250, mid + 250], vec![]),
            JoinKind::Screw => (even(self.j.pitch * 10), vec![]),
            JoinKind::Cam if len < 560 => (vec![mid], vec![]),
            JoinKind::Cam if short => (vec![mid - 160], vec![mid + 160]),
            JoinKind::Cam => (even(self.j.pitch * 10), vec![a + m + 320, b - m - 320]),
        };
        let point = |s: i64| {
            let mut p = [0; 3];
            (p[ax], p[along], p[se.t]) = (sf.face(sign), s, se.mid(se.t));
            p
        };
        // Vách có tấm ghép vào cả hai mặt cùng một cao độ: lệch hàng lỗ mặt này 16 mm để hai hàng không xuyên vào nhau.
        let met = mains.iter().chain(&dowels).any(|s| {
            let p = point(*s);
            self.bores[f].iter().any(|h| h.joint > 0 && h.axis as usize == ax && h.at[ax] != p[ax] && (0..3).all(|k| k == ax || (h.at[k] - p[k]).abs() < 80))
        });
        let off = if met { 160 } else { 0 };
        let (mains, dowels) = (mains.into_iter().map(|s| s + off).collect::<Vec<_>>(), dowels.into_iter().map(|s| s + off).collect::<Vec<_>>());
        let axis = Axis::ALL[ax];
        for s in mains {
            self.joint += 1;
            let (id, at) = (self.joint, point(s));
            if self.j.kind == JoinKind::Screw {
                self.face(f, -sign, at, 70, tf, Use::Screw, id);
                self.bores[e].push(Bore { at, axis, sign, dia: 50, depth: 380, through: false, usage: Use::Screw, joint: id });
            } else {
                self.face(f, sign, at, 50, 110, Use::Bolt, id);
                self.bores[e].push(Bore { at, axis, sign, dia: 80, depth: self.j.cam_b * 10, through: false, usage: Use::Bolt, joint: id });
                let mut c = at;
                c[ax] += sign * self.j.cam_b * 10;
                self.face(e, cam_face, c, 150, te / 2 + 45, Use::Cam, id);
            }
        }
        for s in dowels {
            self.joint += 1;
            let (id, at) = (self.joint, point(s));
            self.face(f, sign, at, 80, 120, Use::Dowel, id);
            self.bores[e].push(Bore { at, axis, sign, dia: 80, depth: 200, through: false, usage: Use::Dowel, joint: id });
        }
    }

    /// Ốc cam nằm ở mặt khuất của tấm.
    fn cam_face(&self, e: usize, f: usize) -> i64 {
        let (p, se, sf) = (&self.x.panels[e], self.slab[e].unwrap(), self.slab[f].unwrap());
        let toward = |v: i64| if v >= 0 { 1 } else { -1 };
        match se.t {
            Y if p.name.starts_with("Giằng") => 1,
            // Đáy đặt sát sàn hoặc tủ treo thì úp ốc vào trong, còn có chân thì giấu xuống gầm.
            Y if se.lo[Y] == sf.lo[Y] => if se.lo[Y] > 0 { -1 } else { 1 },
            Y if se.hi[Y] == sf.hi[Y] => if se.hi[Y] >= 17_000 { 1 } else { -1 },
            Y => -1,
            X => {
                let (lo, hi) = self.slab.iter().flatten().fold((i64::MAX, i64::MIN), |(a, b), s| (a.min(s.lo[X]), b.max(s.hi[X])));
                toward((lo + hi) / 2 - se.mid(X))
            }
            // Đầu ngăn kéo quay ốc ra ngoài hộp.
            _ if p.name.starts_with("Đầu ngăn") => toward(se.mid(Z) - sf.mid(Z)),
            _ => -1,
        }
    }

    /// Ray bi bắt vào hồi và thành ngăn kéo: lỗ đầu lùi 37 từ mặt trước hộp, các lỗ sau theo bước 32.
    fn slides(&mut self, under: bool) {
        for i in 0..self.x.panels.len() {
            let Some(s) = self.slab[i].filter(|_| self.x.panels[i].name == "Thành ngăn kéo") else { continue };
            if under {
                self.note("Ray âm: khoan lỗ bắt ray theo dưỡng của hãng, phần mềm không khoan sẵn");
                return;
            }
            let wall = (0..self.x.panels.len()).filter_map(|c| Some((c, self.slab[c]?))).filter(|(c, v)| *c != i && v.t == X && self.x.panels[*c].name != "Thành ngăn kéo").find_map(|(c, v)| {
                let near = |k: usize, a: i64| { let (lo, hi) = v.overlap(&s, k); hi - lo >= a };
                let gap = [(s.lo[X] - v.hi[X], 1), (v.lo[X] - s.hi[X], -1)].into_iter().find(|(g, _)| (1..=200).contains(g))?;
                (near(Y, 300) && near(Z, 1000)).then_some((c, gap.1))
            });
            let Some((c, sign)) = wall else {
                self.note("Có ngăn kéo không nằm sát hồi hay vách nào để bắt ray");
                continue;
            };
            let mut z = s.hi[Z] - 370;
            while z >= s.lo[Z] + 200 {
                let at = [0, s.mid(Y), z];
                self.face(c, sign, at, self.j.pilot, self.j.pilot_d * 10, Use::Slide, 0);
                self.face(i, -sign, at, self.j.pilot, self.j.pilot_d * 10, Use::Slide, 0);
                z -= 1280;
            }
        }
    }

    /// Mặt ngăn kéo bắt vít từ trong hộp ra.
    fn drawer_fronts(&mut self) {
        let named = |n: &'static str| move |p: &Panel| p.name.starts_with(n);
        let find = |f: &dyn Fn(&Panel) -> bool| (0..self.x.panels.len()).filter(|i| f(&self.x.panels[*i])).collect::<Vec<_>>();
        let (fronts, heads) = (find(&named("Mặt ngăn kéo")), find(&named("Đầu ngăn kéo")));
        for h in heads {
            let Some(sh) = self.slab[h] else { continue };
            let Some(f) = fronts.iter().copied().find(|f| self.slab[*f].is_some_and(|sf| sf.lo[Z] == sh.hi[Z] && [X, Y].iter().all(|k| { let (a, b) = sf.overlap(&sh, *k); b - a > 300 }))) else {
                self.names[h] = "Đầu ngăn kéo sau".into();
                continue;
            };
            self.names[h] = "Đầu ngăn kéo trước".into();
            let sf = self.slab[f].unwrap();
            let ((xa, xb), (ya, yb)) = (sf.overlap(&sh, X), sf.overlap(&sh, Y));
            let inset = 800.min((xb - xa) / 3);
            let ys = if yb - ya >= 900 { vec![ya + 250, yb - 250] } else { vec![(ya + yb) / 2] };
            for x in [xa + inset, xb - inset] {
                for &y in &ys {
                    self.face(h, -1, [x, y, 0], 50, i64::MAX, Use::Front, 0);
                    self.face(f, -1, [x, y, 0], self.j.pilot, self.j.pilot_d * 10, Use::Front, 0);
                }
            }
        }
    }

    fn rods(&mut self) {
        for r in self.x.placed.iter().filter(|p| p.role == Role::Rod) {
            let ax = if r.d[0] > r.d[2] { X } else { Z };
            let mut at = [0, 1, 2].map(|k| r.o[k] * 10 + r.d[k] * 5);
            for (end, sign) in [(r.o[ax] * 10, 1), ((r.o[ax] + r.d[ax]) * 10, -1)] {
                at[ax] = end;
                let hit = (0..self.slab.len()).find(|i| self.slab[*i].is_some_and(|s| s.t == ax && s.face(sign) == end && (0..3).all(|k| k == ax || (s.lo[k] < at[k] && at[k] < s.hi[k]))));
                if let Some(i) = hit {
                    self.face(i, sign, at, self.j.pilot, 50, Use::Rod, 0);
                }
            }
        }
    }

    /// Chốt đỡ đợt; `extra` = chỉ khoan các nấc chỉnh thêm, chỗ nào vướng thì bỏ nấc đó.
    fn pins(&mut self, extra: bool) {
        for i in 0..self.x.panels.len() {
            let (p, Some(s)) = (&self.x.panels[i], self.slab[i]) else { continue };
            if p.name.starts_with("Đợt góc") {
                self.note("Đợt tủ góc: khoan chốt đỡ tại chỗ theo ba cạnh tường tủ");
            }
            if p.name != "Đợt" {
                continue;
            }
            for (end, sign) in [(s.lo[X], 1), (s.hi[X], -1)] {
                let hit = (0..self.slab.len()).find(|c| self.slab[*c].is_some_and(|v| v.t == X && v.face(sign) == end && v.lo[Y] < s.lo[Y] && v.hi[Y] > s.hi[Y] && v.hi[Z] > s.hi[Z] - 170));
                let Some(c) = hit else { continue };
                let steps: Vec<i64> = if extra { (1..=self.j.shelf_adj).flat_map(|k| [k * 320, -k * 320]).collect() } else { vec![0] };
                for dy in steps {
                    let y = s.lo[Y] - 25 + dy;
                    // Đợt bo góc thì chốt trước lùi vào tới chỗ cạnh còn thẳng.
                    let front = s.lo[Z] + p.form.reach(sign < 0, [p.size[0] * 10, p.size[1] * 10]).max(600.min(s.hi[Z] - s.lo[Z]));
                    let holes = [front - 170, s.lo[Z] + 370.min(front - s.lo[Z] - 400)].map(|z| [end, y, z]);
                    if extra {
                        // Nấc chỉnh không được rơi vào tấm ngang khác hay lỗ đã có.
                        let tight = self.shelves_at(c, sign).iter().any(|(o, a, b)| *o != i && y > a - 200 && y < b + 200);
                        let bad = holes.iter().any(|at| {
                            let b = Bore { at: *at, axis: Axis::X, sign: -sign, dia: 50, depth: 100, through: false, usage: Use::Pin, joint: 0 };
                            self.bores[c].iter().any(|o| o.hits(&b) && !(o.usage == Use::Pin && o.sign == sign && o.at[1..] == at[1..]))
                        });
                        let v = self.slab[c].unwrap();
                        if tight || bad || y < v.lo[Y] + 100 || y > v.hi[Y] - 100 {
                            continue;
                        }
                    }
                    for at in holes {
                        self.face(c, sign, at, 50, 100, Use::Pin, 0);
                    }
                }
            }
        }
    }

    /// Cao độ các tấm ngang chạm mặt `sign` của tấm đứng `c`: (tấm, đáy, đỉnh).
    fn shelves_at(&self, c: usize, sign: i64) -> Vec<(usize, i64, i64)> {
        let v = self.slab[c].unwrap();
        (0..self.slab.len()).filter_map(|i| Some((i, self.slab[i]?))).filter(|(_, s)| s.t == Y && if sign > 0 { s.lo[X] == v.hi[X] } else { s.hi[X] == v.lo[X] }).map(|(i, s)| (i, s.lo[Y], s.hi[Y])).collect()
    }

    /// Chén trên cánh, đế trên hồi. Bản lề nào rơi vào đợt hay lỗ khác thì tự dời.
    fn hinges(&mut self) {
        for i in 0..self.x.panels.len() {
            let p = &self.x.panels[i];
            let Some(d) = (if p.tilt.is_some() && p.role == Role::Front { own_slab(p) } else { self.slab[i] }) else { continue };
            // Cánh trên mặt chéo: khoan chén như thường, còn đế thì theo dưỡng của bản lề góc.
            self.slab[i] = Some(d);
            // Trục chạy dọc theo các bản lề, trục từ mép bản lề vào giữa cánh.
            let (run, edge, inward) = match p.motion {
                Motion::Swing(_, left, _) if p.role == Role::Front => {
                    if p.name.starts_with("Cánh cửa ẩn") {
                        self.note("Cánh cửa ẩn: phay ổ bản lề âm 3D và khóa từ theo dưỡng phụ kiện");
                        continue;
                    }
                    (Y, if left { d.lo[X] } else { d.hi[X] }, if left { 1 } else { -1 })
                }
                Motion::Lift(..) if p.role == Role::Front => (X, d.hi[Y], -1),
                Motion::LiftFold(..) => {
                    self.note("Cánh dưới gập đôi Blum Aventos HF: bản lề nối cánh giữa khoan theo dưỡng hãng Blum");
                    continue;
                }
                Motion::Fold(..) => {
                    self.note("Cánh góc thứ hai: bản lề gập khoan theo dưỡng của hãng");
                    continue;
                }
                _ => continue,
            };
            let across = X + Y - run;
            let post = (0..self.slab.len()).find(|c| {
                *c != i && p.tilt.is_none() && self.x.panels[*c].unit == p.unit && self.x.panels[*c].role == Role::Carcass && self.slab[*c].is_some_and(|v| {
                    let (a, b) = v.overlap(&d, run);
                    v.t == across && v.hi[Z] == d.lo[Z] && v.lo[across] - 30 <= edge && edge <= v.hi[across] + 30 && b - a >= (d.hi[run] - d.lo[run]) * 8 / 10
                })
            });
            if p.tilt.is_some() {
                self.note("Cánh trên mặt chéo: dùng bản lề góc 45°, đế khoan theo dưỡng của hãng");
            } else if post.is_none() {
                self.note(format!("{}: phía bản lề không có hồi hay vách để bắt đế, cần thêm đố đứng", p.name));
            }
            let len = d.hi[run] - d.lo[run];
            if len < 1500 || d.hi[across] - d.lo[across] < 700 {
                self.note(format!("{} cỡ {}×{} mm quá nhỏ để khoan bản lề", p.name, p.size[0], p.size[1]));
                continue;
            }
            let n = hinges_for(len / 10).max(2);
            // Bản lề đầu cách mép cánh 100, cánh thấp thì sát hơn.
            let first = ((len - 960) / 2).max(len / 5).min(1000);
            for k in 0..n {
                let ideal = d.lo[run] + (first + k * (len - 2 * first) / (n - 1)) / 10 * 10;
                let spot = (0..=12).flat_map(|m| [m * 80, -m * 80]).map(|o| ideal + o).filter(|v| *v >= d.lo[run] + first.min(600) && *v <= d.hi[run] - first.min(600)).find(|v| self.hinge_fits(post, d.lo[Z], run, inward, *v));
                let v = spot.unwrap_or(ideal);
                if spot.is_none() {
                    self.note(format!("{}: không tìm được chỗ trống cho một bản lề, hãy dời đợt hoặc ngăn kéo", p.name));
                }
                let point = |along: i64, deep: i64| { let mut q = [0; 3]; (q[run], q[across], q[Z]) = (along, deep, d.lo[Z]); q };
                let cup = edge + inward * self.j.cup;
                self.face(i, -1, point(v, cup), 350, 130, Use::Cup, 0);
                if let Some((half, off)) = self.j.cup_screws.at() {
                    for h in [-half, half] {
                        self.face(i, -1, point(v + h, cup + inward * off), 25, 100, Use::CupScrew, 0);
                    }
                }
                if let Some(c) = post {
                    for b in self.plate(c, d.lo[Z], run, inward, v) {
                        self.face(c, inward, b, self.j.pilot, self.j.pilot_d * 10, Use::Plate, 0);
                    }
                }
            }
        }
    }
    /// Hai lỗ đế bản lề, lùi 37 từ mép trước tấm đứng.
    fn plate(&self, c: usize, front: i64, run: usize, inward: i64, v: i64) -> [[i64; 3]; 2] {
        let s = self.slab[c].unwrap();
        [v - 160, v + 160].map(|a| { let mut q = [0; 3]; (q[run], q[s.t], q[Z]) = (a, s.face(inward), front - 370); q })
    }
    fn hinge_fits(&self, post: Option<usize>, front: i64, run: usize, inward: i64, v: i64) -> bool {
        let Some(c) = post else { return true };
        // Đế cao hơn 50 mm: không được chạm tấm ngang.
        if run == Y && self.shelves_at(c, inward).iter().any(|(_, a, b)| v > a - 280 && v < b + 280) {
            return false;
        }
        let axis = Axis::ALL[self.slab[c].unwrap().t];
        !self.plate(c, front, run, inward, v).into_iter().any(|at| {
            self.blocked(c, &Bore { at, axis, sign: -inward, dia: self.j.pilot, depth: self.j.pilot_d * 10, through: false, usage: Use::Plate, joint: 0 })
        })
    }

    fn handles(&mut self) {
        for h in self.x.placed.iter().filter(|p| p.role == Role::Knob && p.tilt.is_none()) {
            let c = [0, 1, 2].map(|k| h.o[k] * 10 + h.d[k] * 5);
            let hit = (0..self.slab.len()).find(|i| self.x.panels[*i].role == Role::Front && self.x.panels[*i].motion == h.motion && self.slab[*i].is_some_and(|s| s.t == Z && s.hi[Z] == h.o[2] * 10 && s.lo[X] < c[X] && c[X] < s.hi[X] && s.lo[Y] < c[Y] && c[Y] < s.hi[Y]));
            if let Some(i) = hit {
                self.face(i, 1, c, 50, i64::MAX, Use::Handle, 0);
            }
        }
        // Thanh 24 mm nhô ra là tay nắm bắt vít; loại dẹt là tay nắm âm, nhôm mép cánh.
        let bar = |p: &&Placed| p.role == Role::Handle && (p.d.contains(&24) || p.d[2] == 6) && p.tilt.is_none();
        if self.x.placed.iter().any(|p| p.role == Role::Handle && !p.d.contains(&24) && p.d[2] != 6) {
            self.note("Thanh dài, tay nắm âm, nhôm mép cánh và gola: khoan, phay theo mẫu tay nắm thật");
        }
        let cc = self.j.handle_cc * 10;
        if cc == 0 {
            if self.x.placed.iter().any(|p| bar(&p)) {
                self.note("Tay nắm chưa khoan sẵn: nhập khoảng cách hai lỗ ở Bảng giá → Liên kết & khoan nếu dùng tay nắm bắt vít");
            }
            return;
        }
        for h in self.x.placed.iter().filter(bar) {
            let c = [0, 1, 2].map(|k| h.o[k] * 10 + h.d[k] * 5);
            let run = if h.d[1] > h.d[0].max(h.d[2]) { Y } else if h.d[0] >= h.d[2] { X } else { Z };
            let hit = (0..self.slab.len()).find(|i| {
                let p = &self.x.panels[*i];
                p.role == Role::Front && p.motion == h.motion && self.slab[*i].is_some_and(|s| (0..3).all(|k| k == s.t || (s.lo[k] < c[k] && c[k] < s.hi[k])))
            });
            let Some(i) = hit else { continue };
            let s = self.slab[i].unwrap();
            if run == s.t || matches!(self.x.panels[i].motion, Motion::Shift(_)) || self.x.panels[i].name == "Cánh lùa" {
                continue; // tay nắm âm của cánh lùa phay theo mẫu riêng
            }
            if s.hi[run] - s.lo[run] < cc + 400 {
                self.note(format!("{}: hẹp hơn khoảng cách lỗ tay nắm {} mm nên chưa khoan", self.x.panels[i].name, self.j.handle_cc));
                continue;
            }
            let mid = c[run].clamp(s.lo[run] + cc / 2 + 200, s.hi[run] - cc / 2 - 200);
            for v in [mid - cc / 2, mid + cc / 2] {
                let mut at = c;
                at[run] = v;
                self.face(i, 1, at, 50, i64::MAX, Use::Handle, 0);
            }
        }
    }

    /// Rãnh hậu: chỗ tấm hậu ăn vào tấm nào thì tấm đó phay rãnh.
    fn grooves(&mut self) {
        if self.j.back != BackMode::Groove {
            return;
        }
        let backs: Vec<Slab> = (0..self.slab.len()).filter(|i| self.x.panels[*i].role == Role::Back).filter_map(|i| self.slab[i]).collect();
        for i in 0..self.slab.len() {
            let Some(s) = self.slab[i].filter(|s| self.x.panels[i].role == Role::Carcass && s.t != Z) else { continue };
            for b in &backs {
                let cut = [0, 1, 2].map(|k| s.overlap(b, k));
                if cut.iter().all(|(a, b)| b > a) {
                    let sign = if b.mid(s.t) > s.mid(s.t) { 1 } else { -1 };
                    // Hậu nhiều tấm nối nhau trong một rãnh chạy suốt.
                    let run = 3 - s.t - Z;
                    match self.slots[i].iter_mut().find(|(o, g)| *g == sign && (0..3).all(|k| if k == run { o[k].1 >= cut[k].0 && o[k].0 <= cut[k].1 } else { o[k] == cut[k] })) {
                        Some((o, _)) => o[run] = (o[run].0.min(cut[run].0), o[run].1.max(cut[run].1)),
                        None => self.slots[i].push((cut, sign)),
                    }
                }
            }
        }
    }
}

/// Khoan cả tủ.
pub fn drill(x: &Exploded, book: &PriceBook) -> Drilled {
    let n = x.panels.len();
    let mut s = Shop {
        x, j: &book.join, slab: x.panels.iter().map(slab).collect(), outside: x.panels.iter().map(|p| book.board(&p.board).is_none_or(|b| b.by_area)).collect(),
        bores: vec![vec![]; n], slots: vec![vec![]; n], names: x.panels.iter().map(|p| p.name.clone()).collect(), joint: 0, notes: vec![],
    };
    // Đáy và nóc cùng khổ nhưng ốc cam quay ngược nhau.
    for i in 0..n {
        if x.panels[i].name == "Đáy / nóc tủ" {
            let v = s.slab[i].unwrap();
            let above = s.slab.iter().flatten().any(|o| o.t != Y && o.hi[Y] > v.hi[Y] && o.lo[Y] <= v.lo[Y]);
            s.names[i] = if above { "Đáy tủ" } else { "Nóc tủ" }.into();
        }
    }
    s.joints();
    s.grooves();
    let under = x.hardware.iter().filter_map(|(id, _)| book.hw(id)).any(|h| h.kind == HwKind::Slide && h.name.to_lowercase().split_whitespace().any(|w| w == "âm"));
    s.slides(under);
    s.rods();
    s.pins(false);
    s.hinges();
    if s.j.shelf_adj > 0 {
        s.pins(true);
    }
    s.drawer_fronts();
    s.handles();
    for (name, note) in [
        ("Đáy ngăn kéo", "Đáy ngăn kéo bắn vít từ dưới lên, không khoan sẵn"),
        ("Len chân", "Len chân cài vào chân nhựa hoặc bắn ke, không khoan sẵn"),
        ("Tấm che hồi", "Tấm che hồi bắt vít từ trong lòng tủ, không khoan sẵn"),
        ("Ốp hồi", "Ốp hồi kết thúc (ván đôi) ép chập với hồi trong, bắt vít từ trong lòng tủ và dán nẹp khổ lớn 45mm, không khoan xuyên mặt ngoài"),
        ("Nẹp bù", "Nẹp bù, mặt góc khuất, mặt giả bắt vít từ trong ra, không khoan sẵn"),
        ("Cánh lùa", "Cánh lùa: phay bánh xe, dẫn hướng và tay nắm âm theo mẫu của bộ ray"),
        ("Vách đệm", "Vách đệm ngăn kéo bắt vít thẳng vào hồi hoặc vách bên cạnh"),
        ("Giát phản", "Giát phản thả lên khung, không khoan sẵn"),
        ("Mặt bàn", "Hai lớp mặt bàn dán keo, bắn vít từ mặt dưới, không khoan sẵn"),
        ("Vách chéo", "Ô chéo đựng rượu: vát hai đầu vách theo góc ô, ngàm giữa cắt vuông rồi gọt theo góc chéo"),
        ("Thanh ngang ô chai", "Lưới ô chai: cắm ngàm hai thanh vào nhau rồi đẩy cả lưới vào tủ, không cần khoan"),
        ("Đợt bo", "Đợt ở đầu tủ bo: ghép cứng vào hồi và bắn vít từ hậu vào lưng đợt"),
        ("Nẹp viền", "Nẹp viền tủ âm tường: chừa ô tường rộng và cao hơn tủ 10–20 mm, căn tủ xong mới bắt nẹp"),
        ("Vai giường", "Giường chịu lực lớn: thêm ke sắt góc và nẹp đỡ giát phản ngoài các liên kết này"),
        ("Tấm ốp vách", "Vách ốp tường lắp lên hệ khung xương cố định và bắn keo silicon/Titebond, không khoan lộ mặt"),
        ("Tai cuốn", "Tai cuốn bàn thờ ghép mộng hoặc chốt gỗ + keo dán chặt hai đầu mặt bàn thờ"),
        ("Mặt bàn cơm", "Bàn cơm lồng gọn ghép độc lập để kéo rút gọn dưới gầm bàn thờ đứng"),
        ("Đáy khoang hút mùi", "Khoét lỗ đáy lắp máy hút mùi theo dưỡng máy thực tế và khoét lỗ ống thoát mùi Ø150"),
        ("Đáy tủ trán", "Khoét lỗ tròn Ø150–Ø180 trên đáy và nóc tủ trán để đi ống thoát mùi lên trần"),
        ("Mặt hộp che ống khói", "Hộp chữ U che ống thoát mùi Ø150 lắp tháo nhanh bằng chốt/ốc cam để tiện bảo trì"),
        ("Đáy khoét chụp ống khói", "Chụp ống khói Tân Cổ Điển: khoét đáy lắp máy hút mùi âm chụp và bắn phào chỉ PU hoàn thiện"),
    ] {
        if x.panels.iter().any(|p| p.name.starts_with(name)) {
            s.note(note);
        }
    }
    if x.panels.iter().any(|p| p.role == Role::Back) && s.slots.iter().all(Vec::is_empty) {
        s.note("Hậu ốp bắn vít hoặc ghim quanh mép, không khoan sẵn");
    }

    let styles: std::collections::BTreeSet<&str> = x.panels.iter().filter(|p| p.style.milled()).map(|p| p.style.label()).collect();
    if !styles.is_empty() {
        s.note(format!("Cánh {}: phay theo hình mặt cánh trong bản vẽ, sơn hoặc hút phủ sau khi phay", styles.into_iter().map(str::to_lowercase).collect::<Vec<_>>().join(", ")));
    }
    let count = |u: Use, f: &dyn Fn(&Bore) -> bool| s.bores.iter().flatten().filter(|b| b.usage == u && f(b)).count() as i64;
    let pins = x.panels.iter().filter(|p| p.name == "Đợt").count() as i64 * 4;
    // Mỗi chốt, mỗi vít có hai lỗ: một ở mặt, một ở cạnh.
    let hardware = [(CAM, count(Use::Cam, &|_| true)), (DOWEL, count(Use::Dowel, &|_| true) / 2), (SCREW, count(Use::Screw, &|b| b.through)), (PIN, pins)];

    let mut out = Drilled { hardware: hardware.into_iter().filter(|h| h.1 > 0).collect(), ..Drilled::default() };
    for (i, p) in x.panels.iter().enumerate() {
        let b = blank(p, &s.names[i], s.slab[i].or_else(|| own_slab(p)), &s.bores[i], &s.slots[i], book);
        let k = match out.blanks.iter_mut().position(|o| Blank { qty: b.qty, ..o.clone() } == b) {
            Some(k) => {
                out.blanks[k].qty += b.qty;
                k
            }
            None => {
                let k = out.blanks.len();
                for c in clashes(&s.bores[i], &s.slots[i], s.slab[i], &p.form) {
                    out.clashes.push((k, c));
                }
                out.blanks.push(b);
                k
            }
        };
        out.of.push(k);
    }
    out.bores = s.bores;
    out.notes = s.notes;
    out
}

/// Lỗ đụng nhau hoặc phạm ra ngoài tấm.
fn clashes(bores: &[Bore], slots: &[Cut], slab: Option<Slab>, form: &Form) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut say = |s: String| if !out.contains(&s) { out.push(s) };
    let Some(s) = slab else { return out };
    for (i, a) in bores.iter().enumerate() {
        for b in bores[i + 1..].iter().filter(|b| a.hits(b)) {
            say(format!("lỗ {} đụng lỗ {}", a.usage.label().to_lowercase(), b.usage.label().to_lowercase()));
        }
        let h = a.hull();
        if (0..3).any(|k| h[k].0 < s.lo[k] || h[k].1 > s.hi[k]) {
            say(format!("lỗ {} phạm ra mép tấm", a.usage.label().to_lowercase()));
        }
        let end = { let mut e = a.at; e[a.axis as usize] += a.sign * a.depth; e };
        let on = |p: [i64; 3]| [p[s.l] - s.lo[s.l], p[s.w] - s.lo[s.w]];
        if form.hits([s.hi[s.l] - s.lo[s.l], s.hi[s.w] - s.lo[s.w]], on(a.at), on(end), a.dia / 2) {
            say(format!("lỗ {} rơi vào phần khoét của tấm", a.usage.label().to_lowercase()));
        }
        if !a.through && a.axis as usize == s.t && s.hi[s.t] - s.lo[s.t] - a.depth < 20 {
            say(format!("lỗ {} sâu gần thủng tấm dày {} mm", a.usage.label().to_lowercase(), (s.hi[s.t] - s.lo[s.t]) / 10));
        }
        if slots.iter().any(|(g, _)| (0..3).all(|k| h[k].0 < g[k].1 + WALL && g[k].0 < h[k].1 + WALL)) {
            say(format!("lỗ {} đụng rãnh hậu", a.usage.label().to_lowercase()));
        }
    }
    out
}

/// Đưa một tấm về bản vẽ: nhìn thẳng vào mặt có nhiều lỗ, cạnh trước (dán nẹp) nằm dưới.
fn blank(p: &Panel, name: &str, slab: Option<Slab>, bores: &[Bore], slots: &[Cut], book: &PriceBook) -> Blank {
    let sheet = book.board(&p.board).is_some_and(|b| !b.by_area);
    let raw = if sheet { p.band } else { [false; 4] };
    let e = book.edge(&p.edge).map_or(0, |e| e.thick) - book.join.premill;
    let less = |a: bool, b: bool| e * (i64::from(a) + i64::from(b));
    let mut b = Blank {
        name: name.into(), board: p.board.clone(), edge: if raw.contains(&true) || p.notch != [0, 0] { p.edge.clone() } else { String::new() }, front: p.role == Role::Front, color: p.color.clone(),
        size: p.size, cut: [p.size[0] * 10 - less(raw[2], raw[3]), p.size[1] * 10 - less(raw[0], raw[1])], band: raw, notch: p.notch, notch_at: [true, true], holes: vec![], slots: vec![], qty: p.qty,
        form: p.form.flip(false, false, [p.size[0] * 10, p.size[1] * 10]), under: false, style: p.style, note: p.note.clone(),
    };
    let Some(s) = slab else { return b };
    let score = |sign: i64| bores.iter().filter(|h| h.axis as usize == s.t && h.sign == -sign).count() + 3 * slots.iter().filter(|g| g.1 == sign).count();
    let main: i64 = match (score(1), score(-1)) {
        (a, b) if a != b => if a > b { 1 } else { -1 },
        _ => if p.role == Role::Front { -1 } else { 1 },
    };
    let parity = if (s.l + 1) % 3 == s.w { 1 } else { -1 };
    let fy: i64 = if raw[1] && !raw[0] { -1 } else { 1 };
    let fx = main * parity * fy;
    let (len, wid) = (p.size[0] * 10, p.size[1] * 10);
    let place = |at: [i64; 3]| {
        let (u, v) = (at[s.l] - s.lo[s.l], at[s.w] - s.lo[s.w]);
        (if fx > 0 { u } else { len - u }, if fy > 0 { v } else { wid - v })
    };
    b.form = p.form.flip(fx < 0, fy < 0, [len, wid]);
    b.under = !p.form.mills.is_empty() && main < 0;
    if fy < 0 {
        b.band.swap(0, 1);
    }
    if fx < 0 {
        b.band.swap(2, 3);
    }
    b.notch_at = if p.notch == [0, 0] { [true, true] } else { [fx > 0, fy > 0] };
    b.holes = bores.iter().map(|h| {
        let (x, y) = place(h.at);
        let k = h.axis as usize;
        let side = if k == s.t {
            if h.through || h.sign == -main { Side::Top } else { Side::Under }
        } else if k == s.l {
            if x == 0 { Side::Left } else { Side::Right }
        } else if y == 0 { Side::Bottom } else { Side::Upper };
        Hole { side, x, y, z: if k == s.t { 0 } else { (h.at[s.t] - s.face(main)).abs() }, dia: h.dia, depth: h.depth, through: h.through, usage: h.usage }
    }).collect();
    b.slots = slots.iter().map(|(g, sign)| {
        let (a, c) = (place(g.map(|r| r.0)), place(g.map(|r| r.1)));
        Slot { top: *sign == main, rect: [a.0.min(c.0), a.1.min(c.1), a.0.max(c.0), a.1.max(c.1)], depth: g[s.t].1 - g[s.t].0 }
    }).collect();
    b.holes.sort();
    b.slots.sort();
    // Tấm nẹp đều bốn cạnh xoay nửa vòng vẫn là nó: chọn một chiều để hai cánh đối xứng dùng chung bản vẽ.
    if b.band[0] == b.band[1] && b.band[2] == b.band[3] && p.notch == [0, 0] {
        let mut t = b.clone();
        t.form = b.form.flip(true, true, [len, wid]);
        for h in &mut t.holes {
            (h.x, h.y) = (len - h.x, wid - h.y);
            h.side = match h.side { Side::Left => Side::Right, Side::Right => Side::Left, Side::Bottom => Side::Upper, Side::Upper => Side::Bottom, k => k };
        }
        for g in &mut t.slots {
            let [a, c, d, e] = g.rect;
            g.rect = [len - d, wid - e, len - a, wid - c];
        }
        t.holes.sort();
        t.slots.sort();
        if (&t.holes, &t.slots, &t.form.outline, &t.form.holes, &t.form.mills) < (&b.holes, &b.slots, &b.form.outline, &b.form.holes, &b.form.mills) {
            b = t;
        }
    }
    b
}

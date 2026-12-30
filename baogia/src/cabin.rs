//! Chia một dãy tủ thành các khoang (cabin), mỗi khoang gồm nhiều ô xếp từ trên xuống.
//! Tủ khai bằng số đếm (số khoang, khoang ngăn kéo…) cũng được đổi về cùng dạng này,
//! nên bảng cắt, hình 3D và mặt đứng để chỉnh tay đều đi từ một nguồn.

use crate::form::Cut;
use crate::model::*;
use crate::style::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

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

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
    /// Màu riêng của mặt cánh / mặt ngăn kéo ô này; rỗng = theo màu cánh của tủ.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub front_color: String,
    /// Màu riêng của đợt / vách bên trong ô này; rỗng = theo màu thùng của tủ.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub box_color: String,
    /// Kiểu cánh, tay nắm và vị trí tay nắm riêng của ô; không có = theo tủ.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<DoorStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull: Option<Pull>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull_pos: Option<PullPos>,
    /// Kiểu riêng của từng cánh (từ trái sang) hoặc từng ngăn kéo (từ dưới lên).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub leaves: Vec<Leaf>,
    /// Nét khoét trên đợt, cánh, vách của ô.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<Cut>,
    /// Ô đựng rượu; `rack_h` = chiều cao phần ô chai tính từ đáy, 0 = hết ô.
    pub rack: Rack,
    pub rack_h: i64,
    /// Đèn LED dưới nóc ô.
    pub led: bool,
    /// Cao độ thủ công từng đợt tính từ mặt trên đáy ô (mm); rỗng = chia đều tự động.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shelf_ys: Vec<i64>,
    /// Độ lùi thêm của đợt so với mặc định 20 mm (mm).
    #[serde(skip_serializing_if = "is_zero_i64")]
    pub shelf_inset: i64,
    /// Chiều cao riêng từng mặt ngăn kéo từ dưới lên (mm, 0 = chia đều phần còn lại).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub drawer_hs: Vec<i64>,
    /// Ray ngăn kéo riêng của ô này (rỗng = theo tủ).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub slide: String,
    /// Bản lề riêng của ô này (rỗng = theo tủ).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub hinge: String,
    /// Phụ kiện gắn riêng vào hộc này (vd giá bát, giá xoong nồi, giá gia vị).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extras: Vec<ExtraHw>,
}

impl Default for Zone {
    fn default() -> Self {
        Zone {
            kind: ZoneKind::Door, h: 0, n: 0, side: 0, shelves: 0, inner: 0, rod: false, front: String::new(),
            front_color: String::new(), box_color: String::new(),
            style: None, pull: None, pull_pos: None, leaves: vec![], cuts: vec![], rack: Rack::None, rack_h: 0, led: false,
            shelf_ys: vec![], shelf_inset: 0, drawer_hs: vec![], slide: String::new(), hinge: String::new(), extras: vec![],
        }
    }
}

impl Zone {
    /// Kiểu cánh và tay nắm của cánh thứ `j`.
    pub fn look(&self, s: &Spec, j: usize) -> (DoorStyle, Pull) {
        let l = self.leaves.get(j).copied().unwrap_or_default();
        (l.style.or(self.style).unwrap_or(s.style), l.pull.or(self.pull).unwrap_or(s.pull))
    }
    /// Vị trí đặt tay nắm của cánh / mặt ngăn kéo thứ `j`.
    pub fn pull_pos(&self, s: &Spec, j: usize) -> PullPos {
        let l = self.leaves.get(j).copied().unwrap_or_default();
        l.pull_pos.or(self.pull_pos).unwrap_or(s.pull_pos)
    }
}

crate::choices!(/// Kiểu cấu tạo khoang tủ bếp trên để lắp máy hút mùi (01–06).
HoodStyle {
    None = "khong", "Khoang tủ thường";
    Telescopic = "am-keo", "01 · Hút mùi âm tủ kéo rút";
    Integrated = "am-kin", "02 · Hút mùi âm toàn phần cánh phủ kín";
    TWall = "chu-t", "03 · Hút mùi chữ T áp tường + tủ trán";
    SlantedGlass = "kinh-vat", "04 · Hút mùi kính vát / kính cong + hộp che ống";
    MantelCanopy = "co-dien", "05 · Chụp ống khói Tân Cổ Điển";
    SpiceLed = "ke-led", "06 · Giật cấp kệ gia vị hở LED";
});

impl Default for HoodStyle {
    fn default() -> Self {
        HoodStyle::None
    }
}

impl HoodStyle {
    pub fn is_none(&self) -> bool {
        *self == HoodStyle::None
    }
    /// Nhãn ngắn dùng trên mặt đứng 2D và tóm tắt cấu tạo.
    pub fn short(self) -> &'static str {
        match self {
            HoodStyle::None => "",
            HoodStyle::Telescopic => "Hút mùi âm kéo",
            HoodStyle::Integrated => "Hút mùi âm kín",
            HoodStyle::TWall => "Hút mùi chữ T",
            HoodStyle::SlantedGlass => "Hút mùi kính vát",
            HoodStyle::MantelCanopy => "Chụp cổ điển",
            HoodStyle::SpiceLed => "Hút mùi + kệ LED",
        }
    }
}

crate::choices!(/// Kiểu khoang giá bát đĩa 2 tầng (tủ bếp trên), đi kèm sẵn giá bát inox 304 và thiết bị nâng hạ cánh.
DishRack {
    None = "khong", "Khoang tủ thường";
    PullDownBlumHf = "nh-blum-hf", "Giá bát 2 tầng nâng hạ + Tay nâng gập đôi Blum Aventos HF";
    PullDownBlumHk = "nh-blum-hk", "Giá bát 2 tầng nâng hạ + Tay nâng 1 cánh Blum Aventos HK";
    PullDownPiston = "nh-thuy-luc", "Giá bát 2 tầng nâng hạ + Tay nâng thủy lực";
    PullDownSwing = "nh-canh-mo", "Giá bát 2 tầng nâng hạ + Cánh mở đôi";
    FixedBlumHf = "cd-blum-hf", "Giá bát 2 tầng cố định + Tay nâng gập đôi Blum Aventos HF";
});

#[allow(clippy::derivable_impls)]
impl Default for DishRack {
    fn default() -> Self {
        DishRack::None
    }
}

impl DishRack {
    pub fn is_none(&self) -> bool {
        *self == DishRack::None
    }
    /// Có phải giá bát nâng hạ (kéo xuống được) hay không.
    pub fn is_pulldown(self) -> bool {
        !matches!(self, DishRack::None | DishRack::FixedBlumHf)
    }
    /// Cánh gập đôi nâng lên (Blum Aventos HF).
    pub fn is_bifold(self) -> bool {
        matches!(self, DishRack::PullDownBlumHf | DishRack::FixedBlumHf)
    }
    /// 1 cánh nâng nguyên tấm (Blum Aventos HK / tay nâng thủy lực).
    pub fn is_single_lift(self) -> bool {
        matches!(self, DishRack::PullDownBlumHk | DishRack::PullDownPiston)
    }
    /// Mã phụ kiện giá bát đĩa inox 304 đi kèm trong bảng giá.
    pub fn rack_hw(self) -> Option<&'static str> {
        match self {
            DishRack::None => None,
            DishRack::FixedBlumHf => Some("gia-bat"),
            _ => Some("gia-bat-nh"),
        }
    }
    /// Mã phụ kiện tay nâng cánh đi kèm trong bảng giá.
    pub fn lift_hw<'a>(self, default_lift: &'a str) -> Option<&'a str> {
        match self {
            DishRack::PullDownBlumHf | DishRack::FixedBlumHf => Some("tay-nang-blum"),
            DishRack::PullDownBlumHk => Some("tay-nang-blum-hk"),
            DishRack::PullDownPiston => Some(default_lift),
            DishRack::PullDownSwing | DishRack::None => None,
        }
    }
    /// Nhãn ngắn dùng trên mặt đứng 2D và tóm tắt cấu tạo.
    pub fn short(self) -> &'static str {
        match self {
            DishRack::None => "",
            DishRack::PullDownBlumHf => "Giá bát nâng hạ · Blum HF",
            DishRack::PullDownBlumHk => "Giá bát nâng hạ · Blum HK",
            DishRack::PullDownPiston => "Giá bát nâng hạ · Thủy lực",
            DishRack::PullDownSwing => "Giá bát nâng hạ · 2 cánh",
            DishRack::FixedBlumHf => "Giá bát cố định · Blum HF",
        }
    }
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
    /// Đầu tủ hở bo tròn: mọi ô để hở, bỏ hồi phía ngoài.
    pub tip: Tip,
    /// Nét khoét trên hồi, đáy, nóc, hậu: tên tấm có tiền tố “tầng/”.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<Cut>,
    /// Khoang đàn hồi: tự nhân bản khi kéo tủ dài vượt 900 mm/khoang hoặc gộp bớt khi thu hẹp.
    #[serde(skip_serializing_if = "is_false")]
    pub repeat: bool,
    /// Chiều sâu riêng của khoang (mm; 0 = theo chiều sâu tủ).
    #[serde(skip_serializing_if = "is_zero_i64")]
    pub depth: i64,
    /// Kiểu khoang lắp máy hút mùi (áp dụng cho tủ bếp trên).
    #[serde(default, skip_serializing_if = "HoodStyle::is_none")]
    pub hood: HoodStyle,
    /// Ẩn hình minh hoạ máy hút mùi 3D tích hợp (khi xưởng muốn tự đặt thiết bị rời).
    #[serde(default, skip_serializing_if = "is_false")]
    pub hide_hood: bool,
    /// Kiểu khoang giá bát đĩa 2 tầng (kèm sẵn giá bát inox 304 và tay nâng Blum / thủy lực).
    #[serde(default, skip_serializing_if = "DishRack::is_none")]
    pub dish: DishRack,
}

/// Quy cách tấm ván hồi ở đầu kết thúc tủ (trái hoặc phải).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EndFinish {
    /// Tự động: giáp tường/tủ → Hồi trong; lộ ra ngoài → Chạm sàn (tủ bếp dưới) hoặc theo `end_panels`.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    /// Hồi trong: dừng trên phào chân, ván thùng, nẹp đơn.
    #[serde(rename = "trong")]
    Inner,
    /// Hồi thùng đóng thẳng xuống sàn (ván đơn), khép kín phần chân phào.
    #[serde(rename = "san")]
    Floor,
    /// Ốp hồi kết thúc đồng màu cánh chạy xuống sàn (ván đôi, nằm gọn trong phủ bì).
    #[serde(rename = "op")]
    Clad,
}

impl EndFinish {
    pub const ALL: [EndFinish; 4] = [EndFinish::Auto, EndFinish::Inner, EndFinish::Floor, EndFinish::Clad];
    pub fn is_auto(&self) -> bool {
        *self == EndFinish::Auto
    }
    pub fn code(self) -> &'static str {
        match self {
            EndFinish::Auto => "auto",
            EndFinish::Inner => "trong",
            EndFinish::Floor => "san",
            EndFinish::Clad => "op",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            EndFinish::Auto => "Tự động theo mặt bằng",
            EndFinish::Inner => "Hồi trong (dừng trên chân)",
            EndFinish::Floor => "Hồi chạm sàn (kín chân)",
            EndFinish::Clad => "Ốp hồi đồng màu cánh (ván đôi)",
        }
    }
    pub fn from_code(s: &str) -> Result<Self, String> {
        Self::ALL.into_iter().find(|v| v.code() == s).ok_or_else(|| format!("Không rõ kiểu hồi kết thúc “{s}”"))
    }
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
    /// Quy cách hoàn thiện tấm hồi ở đầu này.
    #[serde(skip_serializing_if = "EndFinish::is_auto")]
    pub finish: EndFinish,
    /// Chập ván đôi dùng nẹp lớn 45mm khi `finish == Clad` (`None` = mặc định bật khi ốp ván đôi).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wide_edge: Option<bool>,
    /// `true` khi đầu này đang áp sát tường hoặc tủ kế bên trên mặt bằng 3D.
    #[serde(skip_serializing_if = "is_false")]
    pub covered: bool,
}

impl End {
    pub fn lead(&self) -> i64 {
        self.blind + self.filler
    }
    pub fn joined(&self) -> bool {
        self.blind > 0 || self.butt
    }
    pub fn use_wide_edge(&self) -> bool {
        self.wide_edge.unwrap_or(true)
    }
}

/// Quy cách đầu hồi thực tế cho hai phía [trái, phải]: `(kiểu hồi, dùng nẹp lớn ván đôi)`.
pub fn resolve_ends(s: &Spec, round: [bool; 2]) -> [(EndFinish, bool); 2] {
    let blocked = [s.ends[0].joined() || round[0], s.ends[1].joined() || round[1]];
    let exposed = [!blocked[0] && !s.ends[0].covered, !blocked[1] && !s.ends[1].covered];
    let mut legacy_left = s.end_panels.max(0);
    let mut out = [(EndFinish::Inner, false); 2];
    for k in 0..2 {
        if blocked[k] {
            continue;
        }
        out[k] = match s.ends[k].finish {
            EndFinish::Inner => (EndFinish::Inner, false),
            EndFinish::Floor => (EndFinish::Floor, false),
            EndFinish::Clad => (EndFinish::Clad, s.ends[k].use_wide_edge()),
            EndFinish::Auto => {
                if !exposed[k] {
                    (EndFinish::Inner, false)
                } else if legacy_left > 0 {
                    legacy_left -= 1;
                    (EndFinish::Clad, s.ends[k].use_wide_edge())
                } else if s.top_rails && s.plinth > 0 {
                    (EndFinish::Floor, false)
                } else {
                    (EndFinish::Inner, false)
                }
            }
        };
    }
    out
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

/// Tự thêm hoặc bớt các khoang đánh dấu `repeat` khi co kéo chiều dài tủ (giống `scaleCabins` trong `cabin.js`).
pub fn scale_cabins(cabins: &[Cabin], usable: i64) -> Vec<Cabin> {
    let templates: Vec<usize> = cabins.iter().enumerate().filter(|(_, c)| c.repeat).map(|(i, _)| i).collect();
    if templates.is_empty() || cabins.is_empty() {
        return cabins.to_vec();
    }
    let mut out = cabins.to_vec();
    let mut next_tpl = 0usize;
    while out.len() < 12 {
        let fixed: i64 = out.iter().filter(|c| c.w > 0).map(|c| c.w).sum();
        let autos = out.iter().filter(|c| c.w <= 0).count() as i64;
        if autos <= 0 || usable - fixed <= autos * MAX_MODULE {
            break;
        }
        let tpl_idx = templates[next_tpl % templates.len()];
        next_tpl += 1;
        let insert_at = out.iter().rposition(|c| c.repeat).map_or(out.len(), |i| i + 1);
        out.insert(insert_at, cabins[tpl_idx].clone());
    }
    while out.len() > 1 {
        let fixed: i64 = out.iter().filter(|c| c.w > 0).map(|c| c.w).sum();
        let autos = out.iter().filter(|c| c.w <= 0).count() as i64;
        let reps = out.iter().filter(|c| c.repeat).count();
        if autos <= 0 || reps <= 1 || usable - fixed >= autos * 420 {
            break;
        }
        if let Some(pos) = out.iter().rposition(|c| c.repeat) {
            out.remove(pos);
        } else {
            break;
        }
    }
    out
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
        let front = |shelves, inner, rod| Zone { kind: if is_open { ZoneKind::Open } else { ZoneKind::Door }, n: if is_open { 0 } else { s.doors_per_module }, shelves, inner, rod, led: s.led, ..Zone::default() };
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

/// Vị trí mọi khoang và ô của tủ thùng.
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
    let cabins = if s.cabins.is_empty() { auto_cabins(s, usable, &tiers, &mut notes) } else { scale_cabins(&s.cabins, usable) };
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
                z if z.is_empty() => vec![Zone { kind: if s.front.is_empty() { ZoneKind::Open } else { ZoneKind::Door }, led: s.led, ..Zone::default() }],
                z => z.clone(),
            };
            let zones: Vec<Zone> = if cabin.tip.side == 0 { zones } else { zones.into_iter().map(|z| if z.kind.has_front() { Zone { kind: ZoneKind::Open, inner: 0, rod: false, ..z } } else { z }).collect() };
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
        !self.slides()
            && (self.zones().any(|z| z.kind == ZoneKind::Lift)
                || self.cabins.iter().any(|c| c.dish == DishRack::PullDownPiston))
    }
    pub fn has_hood(&self) -> bool {
        self.shape == Shape::Box && !self.slides() && self.cabins.iter().any(|c| !c.hood.is_none())
    }
    pub fn has_dish(&self) -> bool {
        self.shape == Shape::Box && !self.slides() && self.cabins.iter().any(|c| !c.dish.is_none())
    }
    /// Các cặp kiểu cánh, tay nắm đang dùng trên tủ.
    pub fn looks(&self) -> Vec<(DoorStyle, Pull)> {
        let mut out: Vec<(DoorStyle, Pull)> = vec![];
        let mut add = |v| if !out.contains(&v) { out.push(v) };
        if self.slides() {
            for k in 0..self.sliding.max(2) as usize {
                let l = self.leaves.get(k).copied().unwrap_or_default();
                add((l.style.unwrap_or(self.style), l.pull.unwrap_or(self.pull)));
            }
        } else if self.cabins.is_empty() || self.shape != Shape::Box {
            add((self.style, self.pull));
        } else {
            for c in self.cabins.iter().filter(|c| c.tip.side == 0) {
                let up = if c.up.is_empty() { vec![Zone::default()] } else { vec![] };
                for z in c.zones.iter().chain(&c.up).chain(&up).filter(|z| z.kind.has_front()) {
                    let n = if z.kind == ZoneKind::Fixed { 1 } else { z.leaves.len().max(1).max(z.n.max(0) as usize) };
                    (0..n).for_each(|j| add(z.look(self, j)));
                }
            }
        }
        out
    }
    /// Mọi kiểu cánh, tay nắm, nét khoét, hồi kết thúc, chỉnh tấm khác mức thường, để biết hai cấu tạo có cùng giá không.
    pub fn custom(&self) -> Vec<String> {
        let mut out = vec![];
        let mut say = |k: &str, v: serde_json::Value| out.push(format!("{k}{v}"));
        let (plain, z0) = (Spec::default(), Zone::default());
        if self.style != plain.style || self.pull != plain.pull || self.pull_pos != plain.pull_pos { say("s", json!((self.style, self.pull, self.pull_pos))); }
        if self.slides() && !self.leaves.is_empty() { say("l", json!(self.leaves)); }
        if !self.cuts.is_empty() { say("c", json!(self.cuts)); }
        if self.shape == Shape::Corner && self.plan != plain.plan { say("p", json!(self.plan)); }
        if self.shape == Shape::Wall && !self.wall_style.is_default() { say("ws", json!(self.wall_style)); }
        if self.shape == Shape::Altar && !self.altar_style.is_default() { say("as", json!(self.altar_style)); }
        if self.recess > 0 { say("r", json!(self.recess)); }
        if self.led { say("led", json!(true)); }
        if self.ends.iter().any(|e| e.finish != EndFinish::Auto || e.wide_edge.is_some() || e.covered) {
            say("ef", json!(self.ends.map(|e| (e.finish, e.wide_edge, e.covered))));
        }
        if !self.panel_edits.is_empty() { say("pe", json!(self.panel_edits)); }
        if !self.extra_panels.is_empty() { say("ep", json!(self.extra_panels)); }
        for (i, c) in self.cabins.iter().enumerate() {
            if c.tip.side > 0 { say(&format!("t{i}"), json!(c.tip)); }
            if c.depth > 0 { say(&format!("d{i}"), json!(c.depth)); }
            if !c.hood.is_none() { say(&format!("h{i}"), json!((c.hood, c.hide_hood))); }
            if !c.dish.is_none() { say(&format!("dr{i}"), json!(c.dish)); }
            if !c.cuts.is_empty() { say(&format!("k{i}"), json!(c.cuts)); }
            for (n, z) in c.zones.iter().chain(&c.up).enumerate() {
                let a_diff = (z.style, z.pull, z.pull_pos, &z.leaves, &z.cuts, z.rack, z.rack_h, z.led)
                    != (z0.style, z0.pull, z0.pull_pos, &z0.leaves, &z0.cuts, z0.rack, z0.rack_h, z0.led);
                let b_diff = (&z.front_color, &z.box_color, &z.shelf_ys, z.shelf_inset, &z.drawer_hs, &z.slide, &z.hinge, &z.extras)
                    != (&z0.front_color, &z0.box_color, &z0.shelf_ys, z0.shelf_inset, &z0.drawer_hs, &z0.slide, &z0.hinge, &z0.extras);
                if a_diff || b_diff {
                    say(&format!("z{i}.{n}"), json!(((z.style, z.pull, z.pull_pos, &z.leaves, &z.cuts, (z.rack, z.rack_h), z.led), (&z.front_color, &z.box_color, &z.shelf_ys, z.shelf_inset, &z.drawer_hs, &z.slide, &z.hinge, &z.extras))));
                }
            }
        }
        out
    }
    /// Ván mặt riêng của từng ô, không trùng lặp.
    pub fn other_fronts(&self) -> Vec<&str> {
        let mut v: Vec<&str> = if self.slides() || self.shape != Shape::Box { vec![] } else { self.zones().filter(|z| z.kind.has_front() && !z.front.is_empty() && z.front != self.front).map(|z| z.front.as_str()).collect() };
        v.sort();
        v.dedup();
        v
    }
}

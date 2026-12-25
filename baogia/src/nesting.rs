//! Xếp chi tiết lên khổ tấm theo đường cắt suốt (guillotine, đúng cách máy cưa
//! bàn trượt / CNC panel saw làm việc), thử nhiều chiến lược và giữ phương án ít tấm nhất.

use crate::model::Board;

#[derive(Clone, Debug)]
pub struct Piece {
    /// Chỉ số do nơi gọi tự đặt để truy ngược về chi tiết.
    pub tag: usize,
    pub l: i64,
    pub w: i64,
}

#[derive(Clone, Debug)]
pub struct Placed {
    pub tag: usize,
    pub x: i64,
    pub y: i64,
    /// Kích thước theo chiều dài / chiều rộng tấm (đã đổi nếu xoay).
    pub l: i64,
    pub w: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub placed: Vec<Placed>,
    free: Vec<Rect>,
}

impl Sheet {
    pub fn used_mm2(&self) -> i64 {
        self.placed.iter().map(|p| p.l * p.w).sum()
    }
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: i64,
    y: i64,
    l: i64,
    w: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub sheets: Vec<Sheet>,
    /// Chi tiết lớn hơn khổ tấm.
    pub too_big: Vec<usize>,
}

/// Số chi tiết tối đa một loại ván để thời gian tính luôn ngắn.
pub const MAX_PIECES: usize = 6_000;

pub fn nest(board: &Board, pieces: &[Piece], kerf: i64, trim: i64) -> Plan {
    let (sl, sw) = (board.sheet_l - 2 * trim, board.sheet_w - 2 * trim);
    let fits = |p: &Piece| (p.l <= sl && p.w <= sw) || (!board.grain && p.w <= sl && p.l <= sw);
    let (ok, big): (Vec<&Piece>, Vec<&Piece>) = pieces.iter().partition(|p| fits(p));
    let too_big = big.iter().map(|p| p.tag).collect();

    type Key = fn(&Piece) -> (i64, i64);
    let orders: [Key; 4] = [|p| (p.l * p.w, p.l), |p| (p.w, p.l), |p| (p.l, p.w), |p| (p.l.max(p.w), p.l.min(p.w))];
    // Đơn rất lớn thì bớt số phương án thử.
    let orders = if ok.len() > 1_500 { &orders[..2] } else { &orders[..] };
    let mut best: Option<Vec<Sheet>> = None;
    for key in orders {
        let mut sorted = ok.clone();
        sorted.sort_by_key(|p| std::cmp::Reverse(key(p)));
        for by_area in [true, false] {
            for split in 0..3 {
                let sheets = pack(&sorted, sl, sw, kerf, trim, !board.grain, by_area, split);
                if best.as_ref().is_none_or(|b| score(&sheets) < score(b)) {
                    best = Some(sheets);
                }
            }
        }
    }
    Plan { sheets: best.unwrap_or_default(), too_big }
}

/// Ít tấm hơn là tốt hơn; bằng nhau thì tấm cuối càng ít dùng càng tốt (dư miếng lớn).
fn score(s: &[Sheet]) -> (usize, i64) {
    (s.len(), s.iter().map(Sheet::used_mm2).min().unwrap_or(0))
}

#[allow(clippy::too_many_arguments)]
fn pack(pieces: &[&Piece], sl: i64, sw: i64, kerf: i64, trim: i64, rotate: bool, by_area: bool, split: u8) -> Vec<Sheet> {
    let mut sheets: Vec<Sheet> = Vec::new();
    for p in pieces {
        // Mỗi chi tiết "đi kèm" một mạch cưa; vùng dùng được cũng nới thêm một mạch.
        let options = [(p.l + kerf, p.w + kerf), (p.w + kerf, p.l + kerf)];
        let options = if rotate && p.l != p.w { &options[..] } else { &options[..1] };
        #[allow(clippy::type_complexity)] // (điểm, tấm, vùng trống, kích thước đặt)
        let mut best: Option<((i64, i64), usize, usize, (i64, i64))> = None;
        for (si, s) in sheets.iter().enumerate() {
            for (fi, f) in s.free.iter().enumerate() {
                for &(l, w) in options {
                    if l <= f.l && w <= f.w {
                        let short = (f.l - l).min(f.w - w);
                        let area = f.l * f.w - l * w;
                        let k = if by_area { (area, short) } else { (short, area) };
                        if best.is_none_or(|b| k < b.0) {
                            best = Some((k, si, fi, (l, w)));
                        }
                    }
                }
            }
        }
        let (si, fi, (l, w)) = match best {
            Some((_, si, fi, o)) => (si, fi, o),
            None => {
                sheets.push(Sheet { placed: vec![], free: vec![Rect { x: trim, y: trim, l: sl + kerf, w: sw + kerf }] });
                let o = *options.iter().find(|(l, w)| *l <= sl + kerf && *w <= sw + kerf).expect("đã lọc chi tiết quá khổ");
                (sheets.len() - 1, 0, o)
            }
        };
        let s = &mut sheets[si];
        let f = s.free.swap_remove(fi);
        s.placed.push(Placed { tag: p.tag, x: f.x, y: f.y, l: l - kerf, w: w - kerf });
        let (rl, rw) = (f.l - l, f.w - w);
        let cut_across = match split {
            0 => rl < rw,
            1 => rl >= rw,
            _ => rl * f.w < rw * f.l,
        };
        let (a, b) = if cut_across {
            // Phần trên chạy hết chiều dài, phần bên phải chỉ cao bằng chi tiết.
            (Rect { x: f.x + l, y: f.y, l: rl, w }, Rect { x: f.x, y: f.y + w, l: f.l, w: rw })
        } else {
            (Rect { x: f.x + l, y: f.y, l: rl, w: f.w }, Rect { x: f.x, y: f.y + w, l, w: rw })
        };
        s.free.extend([a, b].into_iter().filter(|r| r.l > kerf && r.w > kerf));
    }
    sheets
}

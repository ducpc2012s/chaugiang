//! Dự trù vật tư và sơ đồ cắt ván cho cả công trình.

use crate::{calc::*, joinery::*, model::*, nesting::*};
use std::collections::BTreeMap;

pub struct CutRow {
    /// Số hiệu tấm, dùng chung cho bảng cắt, sơ đồ, bản vẽ và tem.
    pub code: String,
    /// Mã tủ gốc (T1, T2…) để lọc nhanh theo hạng mục.
    pub unit_code: String,
    pub item: String,
    /// Khổ thành phẩm (đã dán nẹp).
    pub part: Part,
    /// Khổ cắt, phần mười mm.
    pub cut: [i64; 2],
    /// Nẹp theo đúng 4 cạnh của bản vẽ (dưới, trên, trái, phải).
    pub band: [bool; 4],
    /// Có lỗ khoan liên kết hoặc rãnh hậu trên bản vẽ sản xuất.
    pub has_holes: bool,
}

/// Một hạng mục có bóc tách, kèm mọi thứ để ra bản vẽ sản xuất.
pub struct Cabinet {
    /// T1, T2… theo thứ tự trong báo giá.
    pub code: String,
    pub item: String,
    pub count: i64,
    pub size: [i64; 3],
    pub src: Vec<String>,
    pub color_ids: [String; 2],
    pub colors: [Option<String>; 2],
    pub exploded: Exploded,
    pub drilled: Drilled,
}

impl Cabinet {
    pub fn code_of(&self, blank: usize) -> String {
        format!("{}-{:02}", self.code, blank + 1)
    }
}

/// Phần mười mm ra chữ: 85 → "8,5", 23115 → "2311,5". Không chấm hàng nghìn để thợ khỏi đọc nhầm thành số lẻ.
pub fn mm10(v: i64) -> String {
    if v % 10 == 0 { (v / 10).to_string() } else { format!("{},{}", v / 10, v % 10) }
}

pub struct BoardPlan {
    pub board: Board,
    /// Mã màu chọn trong thiết kế 3D hoặc báo giá; rỗng = không khai màu.
    pub color_id: String,
    /// Tên hiển thị của màu (hoặc Hãng + Mã màu hãng).
    pub color: Option<String>,
    /// Có khóa chiều vân gỗ khi xếp tấm hay không (đã xét riêng theo mã màu hãng).
    pub grain: bool,
    /// Đơn giá thực tế áp dụng cho nhóm ván/màu này (đ/tấm hoặc đ/m²).
    pub unit_price: i64,
    /// Chi tiết đã nhân số lượng chiếc.
    pub rows: Vec<CutRow>,
    pub area_mm2: i64,
    /// `None` khi ván đặt theo m² hoặc quá nhiều chi tiết để xếp.
    pub plan: Option<Plan>,
    /// Số chi tiết không xếp được vì đơn quá lớn.
    pub skipped: bool,
}

/// Một nhóm nẹp dán cạnh cần mua, tách theo loại nẹp và mã màu.
pub struct EdgePlan {
    pub edge: Edge,
    pub color_id: String,
    pub color: Option<String>,
    /// Tổng chiều dài tinh, mm.
    pub mm: i64,
    /// Đơn giá đ/m đã xét giá riêng theo mã màu hãng.
    pub unit_price: i64,
}

impl EdgePlan {
    pub fn title(&self) -> String {
        title(&self.edge.name, self.color.as_deref())
    }
    /// Chiều dài tinh (m), làm tròn 1 chữ số thập phân.
    pub fn net_m(&self) -> rust_decimal::Decimal {
        crate::money::round_half_up(rust_decimal::Decimal::from(self.mm) / rust_decimal::Decimal::ONE_THOUSAND, 1)
    }
    /// Chiều dài cần mua đã cộng % hao hụt nẹp, khớp công thức xuất Excel.
    pub fn buy_m(&self, r: &Rates) -> rust_decimal::Decimal {
        use rust_decimal::Decimal;
        crate::money::round_half_up(
            Decimal::from(self.mm) / Decimal::ONE_THOUSAND * (Decimal::ONE + r.edge_waste_pct / Decimal::ONE_HUNDRED),
            1,
        )
    }
    /// Thành tiền mua nẹp (đ), khớp công thức xuất Excel.
    pub fn cost(&self, r: &Rates) -> i64 {
        crate::money::to_vnd(self.buy_m(r) * rust_decimal::Decimal::from(self.unit_price))
    }
}

/// Tên vật tư kèm màu (giữ nguyên chữ hoa cho mã màu hãng có dấu “·”).
pub fn title(name: &str, color: Option<&str>) -> String {
    color.map_or(name.to_string(), |c| {
        if c.contains('·') {
            format!("{name} – {c}")
        } else {
            format!("{name} – {}", c.to_lowercase())
        }
    })
}

impl BoardPlan {
    pub fn title(&self) -> String {
        title(&self.board.name, self.color.as_deref())
    }
    pub fn sheets(&self) -> usize {
        self.plan.as_ref().map_or(0, |p| p.sheets.len())
    }
    /// Tiền mua ván thực tế (nguyên tấm).
    pub fn purchase(&self) -> i64 {
        self.sheets() as i64 * self.unit_price
    }
    /// Tiền mua ván theo m² (cho loại đặt gia công theo diện tích).
    pub fn area_cost(&self) -> i64 {
        crate::money::to_vnd(m2(self.area_mm2) * rust_decimal::Decimal::from(self.unit_price))
    }
    /// Tiền mua thực tế của nhóm ván này (nguyên tấm hoặc theo m²).
    pub fn cost(&self) -> i64 {
        if self.board.by_area { self.area_cost() } else { self.purchase() }
    }
    /// Tổng diện tích tấm mua nguyên tấm, mm².
    pub fn bought_mm2(&self) -> i64 {
        if self.plan.is_some() { self.sheets() as i64 * self.board.sheet_l * self.board.sheet_w } else { 0 }
    }
    /// Tổng diện tích chi tiết đã xếp trên sơ đồ, mm².
    pub fn used_mm2(&self) -> i64 {
        self.plan.as_ref().map_or(0, |p| p.sheets.iter().map(|s| s.used_mm2() / 100).sum())
    }
    /// Hiệu suất tận dụng ván (% diện tích hữu ích / tổng diện tích tấm mua).
    pub fn efficiency_pct(&self) -> Option<rust_decimal::Decimal> {
        let bought = self.bought_mm2();
        (bought > 0).then(|| {
            crate::money::round_half_up(
                rust_decimal::Decimal::from(self.used_mm2() * 100) / rust_decimal::Decimal::from(bought),
                1,
            )
        })
    }
    /// Hao hụt thực tế so với diện tích tinh, %.
    pub fn waste_pct(&self) -> Option<rust_decimal::Decimal> {
        // Sơ đồ xếp tính bằng phần mười mm.
        let bought = self.sheets() as i64 * self.board.sheet_l * self.board.sheet_w * 100;
        let used: i64 = self.plan.as_ref()?.sheets.iter().map(Sheet::used_mm2).sum();
        (used > 0).then(|| crate::money::round_half_up(rust_decimal::Decimal::from((bought - used) * 100) / rust_decimal::Decimal::from(used), 1))
    }
}

pub struct Production {
    pub units: Vec<Cabinet>,
    pub boards: Vec<BoardPlan>,
    pub edges: Vec<EdgePlan>,
    pub hardware: Vec<(Hardware, i64)>,
    /// Hạng mục có tiền nhưng không có bóc tách.
    pub without_spec: Vec<String>,
}

impl Production {
    /// So sánh tiền ván ước tính theo % hao hụt trong báo giá và tiền mua nguyên tấm theo sơ đồ cắt: `(est, buy)`.
    pub fn board_cost_compare(&self, r: &Rates) -> (i64, i64) {
        use rust_decimal::Decimal;
        let buy: i64 = self.boards.iter().filter(|b| b.plan.is_some()).map(BoardPlan::purchase).sum();
        let est: i64 = self
            .boards
            .iter()
            .filter(|b| b.plan.is_some())
            .map(|b| {
                let sheet = Decimal::from((b.board.sheet_l * b.board.sheet_w).max(1));
                crate::money::to_vnd(Decimal::from(b.area_mm2) * (Decimal::ONE + r.waste_pct / Decimal::ONE_HUNDRED) / sheet * Decimal::from(b.unit_price))
            })
            .sum();
        (est, buy)
    }
    pub fn total_boards_cost(&self) -> i64 {
        self.boards.iter().map(BoardPlan::cost).sum()
    }
    pub fn total_edges_cost(&self, r: &Rates) -> i64 {
        self.edges.iter().map(|e| e.cost(r)).sum()
    }
    pub fn total_hardware_cost(&self) -> i64 {
        self.hardware.iter().map(|(h, n)| h.price * *n).sum()
    }
    pub fn total_sheets(&self) -> usize {
        self.boards.iter().map(BoardPlan::sheets).sum()
    }
    pub fn total_pieces(&self) -> i64 {
        self.boards.iter().flat_map(|b| &b.rows).map(|r| r.part.qty).sum()
    }
    pub fn total_area_mm2(&self) -> i64 {
        self.boards.iter().map(|b| b.area_mm2).sum()
    }
    /// Hiệu suất xếp tấm trung bình toàn công trình (% diện tích chi tiết / tổng diện tích tấm mua).
    pub fn overall_efficiency_pct(&self) -> Option<rust_decimal::Decimal> {
        let bought: i64 = self.boards.iter().map(BoardPlan::bought_mm2).sum();
        let used: i64 = self.boards.iter().map(BoardPlan::used_mm2).sum();
        (bought > 0).then(|| {
            crate::money::round_half_up(rust_decimal::Decimal::from(used * 100) / rust_decimal::Decimal::from(bought), 1)
        })
    }
}

pub fn plan(q: &Quote, c: &QuoteCalc) -> Production {
    let mut rows: BTreeMap<(String, String), Vec<CutRow>> = BTreeMap::new();
    let mut edges: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut hw: BTreeMap<&str, i64> = BTreeMap::new();
    let mut without_spec = Vec::new();
    let mut units: Vec<Cabinet> = Vec::new();
    for s in &q.sections {
        for (n, i) in s.items.iter().enumerate() {
            let Some(x) = c.items[&i.id].exploded.as_ref() else {
                without_spec.push(format!("{} – {}", s.name, i.name));
                continue;
            };
            let color_ids = [0, 1].map(|k| q.book.resolve_color_id(&i.colors[k]).to_string());
            let unit = Cabinet {
                code: format!("T{}", units.len() + 1),
                item: format!("{} · {}. {}", s.name, n + 1, i.name),
                count: i.count,
                size: [i.w, i.d, i.h],
                src: i.src.clone(),
                colors: [0, 1].map(|k| q.book.color_label(&color_ids[k])),
                color_ids,
                exploded: x.clone(),
                drilled: drill(x, &q.book),
            };
            for (k, blank) in unit.drilled.blanks.iter().enumerate() {
                let p = blank.part();
                let mut part = Part { qty: p.qty * i.count, ..p.clone() };
                if !part.color.is_empty() {
                    part.color = q.book.resolve_color_id(&part.color).to_string();
                }
                let board_ref = q.book.board(&p.board);
                let sheet = board_ref.is_some_and(|b| !b.by_area);
                let raw_cid = if !part.color.is_empty() {
                    part.color.as_str()
                } else {
                    unit.color_ids[usize::from(!part.front)].as_str()
                };
                let cid = if board_ref.is_some_and(|b| q.book.board_uses_color(b, raw_cid)) {
                    raw_cid.to_string()
                } else {
                    String::new()
                };
                if part.edge_mm() > 0 && sheet {
                    *edges.entry((p.edge.clone(), cid.clone())).or_default() += part.edge_mm();
                }
                rows.entry((p.board, cid)).or_default().push(CutRow {
                    code: unit.code_of(k),
                    unit_code: unit.code.clone(),
                    item: unit.item.clone(),
                    part,
                    cut: blank.cut,
                    band: blank.band,
                    has_holes: !blank.holes.is_empty() || !blank.slots.is_empty(),
                });
            }
            for (id, n) in &x.hardware {
                *hw.entry(id).or_default() += n * i.count;
            }
            // Ốc, chốt chưa tính vào giá vốn thì vẫn phải có trong danh sách đi mua.
            if !q.book.join.count {
                for (id, n) in &unit.drilled.hardware {
                    *hw.entry(id).or_default() += n * i.count;
                }
            }
            units.push(unit);
        }
    }
    let r = &q.book.rates;
    let boards = q.book.boards.iter().flat_map(|b| {
        let keys: Vec<_> = rows.keys().filter(|k| k.0 == b.id).cloned().collect();
        keys.into_iter().filter_map(|k| Some((b, k.1.clone(), rows.remove(&k)?))).collect::<Vec<_>>()
    }).map(|(b, color_id, rows)| {
        let count: i64 = rows.iter().map(|r| r.part.qty).sum();
        let skipped = !b.by_area && count > MAX_PIECES as i64;
        let grain = q.book.effective_board_grain(&b.id, &color_id);
        let unit_price = q.book.effective_board_price(&b.id, &color_id);
        let color = q.book.color_label(&color_id);
        let plan = (!b.by_area && !skipped).then(|| {
            let pieces: Vec<Piece> = rows.iter().enumerate()
                .flat_map(|(tag, r)| (0..r.part.qty).map(move |_| Piece { tag, l: r.cut[0], w: r.cut[1] }))
                .collect();
            nest(&Board { sheet_l: b.sheet_l * 10, sheet_w: b.sheet_w * 10, grain, ..b.clone() }, &pieces, r.kerf * 10, r.trim * 10)
        });
        BoardPlan { board: b.clone(), color_id, color, grain, unit_price, area_mm2: rows.iter().map(|r| r.part.area_mm2()).sum(), rows, plan, skipped }
    });
    Production {
        units,
        boards: boards.collect(),
        edges: q.book.edges.iter().flat_map(|e| {
            edges.iter().filter(|(k, _)| k.0 == e.id).map(|(k, mm)| EdgePlan {
                edge: e.clone(),
                color_id: k.1.clone(),
                color: q.book.color_label(&k.1),
                mm: *mm,
                unit_price: q.book.effective_edge_price(&e.id, &k.1),
            })
        }).collect(),
        hardware: q.book.hardware.iter().filter_map(|h| Some((h.clone(), *hw.get(h.id.as_str())?))).collect(),
        without_spec,
    }
}

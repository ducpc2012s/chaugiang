//! Dự trù vật tư và sơ đồ cắt ván cho cả công trình.

use crate::{calc::*, model::*, nesting::*};
use std::collections::BTreeMap;

pub struct CutRow {
    pub item: String,
    pub part: Part,
}

pub struct BoardPlan {
    pub board: Board,
    /// Màu chọn trong thiết kế 3D; `None` = báo giá không khai màu.
    pub color: Option<&'static str>,
    /// Chi tiết đã nhân số lượng chiếc.
    pub rows: Vec<CutRow>,
    pub area_mm2: i64,
    /// `None` khi ván đặt theo m² hoặc quá nhiều chi tiết để xếp.
    pub plan: Option<Plan>,
    /// Số chi tiết không xếp được vì đơn quá lớn.
    pub skipped: bool,
}

/// Tên vật tư kèm màu.
pub fn title(name: &str, color: Option<&str>) -> String {
    color.map_or(name.to_string(), |c| format!("{name} – {}", c.to_lowercase()))
}

impl BoardPlan {
    pub fn title(&self) -> String {
        title(&self.board.name, self.color)
    }
    pub fn sheets(&self) -> usize {
        self.plan.as_ref().map_or(0, |p| p.sheets.len())
    }
    /// Tiền mua ván thực tế (nguyên tấm).
    pub fn purchase(&self) -> i64 {
        self.sheets() as i64 * self.board.price
    }
    /// Hao hụt thực tế so với diện tích tinh, %.
    pub fn waste_pct(&self) -> Option<rust_decimal::Decimal> {
        let bought = self.sheets() as i64 * self.board.sheet_l * self.board.sheet_w;
        let used: i64 = self.plan.as_ref()?.sheets.iter().map(Sheet::used_mm2).sum();
        (used > 0).then(|| crate::money::round_half_up(rust_decimal::Decimal::from((bought - used) * 100) / rust_decimal::Decimal::from(used), 1))
    }
}

pub struct Production {
    pub boards: Vec<BoardPlan>,
    /// (nẹp, màu, mm tinh)
    pub edges: Vec<(Edge, Option<&'static str>, i64)>,
    pub hardware: Vec<(Hardware, i64)>,
    /// Hạng mục có tiền nhưng không có bóc tách.
    pub without_spec: Vec<String>,
}

pub fn plan(q: &Quote, c: &QuoteCalc) -> Production {
    let mut rows: BTreeMap<(&str, Option<&'static str>), Vec<CutRow>> = BTreeMap::new();
    let mut edges: BTreeMap<(&str, Option<&'static str>), i64> = BTreeMap::new();
    let mut hw: BTreeMap<&str, i64> = BTreeMap::new();
    let mut without_spec = Vec::new();
    for s in &q.sections {
        for (n, i) in s.items.iter().enumerate() {
            let Some(x) = c.items[&i.id].exploded.as_ref() else {
                without_spec.push(format!("{} – {}", s.name, i.name));
                continue;
            };
            for p in &x.parts {
                let part = Part { qty: p.qty * i.count, ..p.clone() };
                let sheet = q.book.board(&p.board).is_some_and(|b| !b.by_area);
                let color = if sheet { crate::scene::finish_name(&i.colors[if p.front { 0 } else { 1 }]) } else { None };
                if part.edge_mm() > 0 && sheet {
                    *edges.entry((&p.edge, color)).or_default() += part.edge_mm();
                }
                rows.entry((&p.board, color)).or_default().push(CutRow { item: format!("{} · {}. {}", s.name, n + 1, i.name), part });
            }
            for (id, n) in &x.hardware {
                *hw.entry(id).or_default() += n * i.count;
            }
        }
    }
    let r = &q.book.rates;
    let boards = q.book.boards.iter().flat_map(|b| {
        let keys: Vec<_> = rows.keys().filter(|k| k.0 == b.id).cloned().collect();
        keys.into_iter().filter_map(|k| Some((b, k.1, rows.remove(&k)?))).collect::<Vec<_>>()
    }).map(|(b, color, rows)| {
        let count: i64 = rows.iter().map(|r| r.part.qty).sum();
        let skipped = !b.by_area && count > MAX_PIECES as i64;
        let plan = (!b.by_area && !skipped).then(|| {
            let pieces: Vec<Piece> = rows.iter().enumerate()
                .flat_map(|(tag, r)| (0..r.part.qty).map(move |_| Piece { tag, l: r.part.l, w: r.part.w }))
                .collect();
            nest(b, &pieces, r.kerf, r.trim)
        });
        BoardPlan { board: b.clone(), color, area_mm2: rows.iter().map(|r| r.part.area_mm2()).sum(), rows, plan, skipped }
    });
    Production {
        boards: boards.collect(),
        edges: q.book.edges.iter().flat_map(|e| edges.iter().filter(|(k, _)| k.0 == e.id).map(|(k, mm)| (e.clone(), k.1, *mm))).collect(),
        hardware: q.book.hardware.iter().filter_map(|h| Some((h.clone(), *hw.get(h.id.as_str())?))).collect(),
        without_spec,
    }
}

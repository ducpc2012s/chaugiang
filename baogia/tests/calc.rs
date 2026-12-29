//! Kiểm chứng số học bằng các phép tính tay và các bất biến.

use baogia::{calc::*, model::*, money::*, nesting::*, seed};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn item(p: &Product) -> Item {
    Item {
        id: 1, name: p.name.clone(), desc: String::new(), w: p.w, d: p.d, h: p.h, count: 1, unit: p.unit, min_qty: p.min_qty,
        price_mode: p.price_mode, unit_price: p.price, cost_mode: p.cost_mode, manual_cost: p.manual_cost, profit_pct: p.profit_pct, spec: p.spec.clone(), qty: None, colors: Default::default(), src: vec![], base: None,
        product_id: p.id.clone(), group: p.group.clone(),
    }
}

fn quote(items: Vec<Item>, book: PriceBook) -> Quote {
    let items = items.into_iter().enumerate().map(|(n, i)| Item { id: n as u32 + 1, ..i }).collect();
    Quote {
        id: 0, number: "BG-1".into(), revision: 1, status: Status::Draft, date: chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap(), valid_days: 15,
        customer: Customer::default(), project: String::new(), sales: String::new(), sections: vec![Section { id: 900, name: "P".into(), items, room: None }],
        discount: Discount::Percent(Decimal::ZERO), vat: Some(dec!(8)), payments: seed::settings().payments, terms: String::new(), book, next_id: 1000, design: None,
    }
}

fn qty_of(x: &Exploded, name: &str) -> Vec<(i64, i64, i64)> {
    x.parts.iter().filter(|p| p.name == name).map(|p| (p.l, p.w, p.qty)).collect()
}

/// Tủ 800×600×720, 1 khoang, 2 cánh, 1 đợt: tính tay từng chi tiết và từng dòng tiền.
#[test]
fn hand_checked_cabinet() {
    let mut book = seed::library().book;
    book.rates = Rates { waste_pct: dec!(10), edge_waste_pct: dec!(0), overhead_pct: dec!(10), labor_per_m2: 95_000, edging_per_m: 4_000, install_per_m2: 40_000, ..Rates::default() };
    book.join.count = false; // ốc, chốt tính riêng ở phép thử hệ liên kết
    let s = Spec {
        carcass: "mdf17t".into(), front: "mdf17v".into(), back: "mdf9".into(), edge: "pvc1".into(), front_edge: "pvc1".into(),
        hinge: "bl-pt".into(), handle: "tn-nhom".into(), modules: 1, shelves: 1, ..Spec::default()
    };
    let x = explode(&s, 800, 600, 720, &book);
    assert!(x.warnings.is_empty(), "{:?}", x.warnings);
    // sâu hồi = 600 − 17 (cánh) − 9 (hậu) = 574; lọt lòng = 800 − 2×17 = 766
    assert_eq!(qty_of(&x, "Hồi tủ"), [(720, 574, 2)]);
    assert_eq!(qty_of(&x, "Đáy / nóc tủ"), [(766, 574, 2)]);
    assert_eq!(qty_of(&x, "Đợt"), [(766, 554, 1)]);
    assert_eq!(qty_of(&x, "Hậu tủ"), [(720, 800, 1)]);
    assert_eq!(qty_of(&x, "Cánh tủ"), [(717, 397, 2)]);
    assert_eq!(x.hardware, [("bl-pt".to_string(), 4), ("tn-nhom".to_string(), 2)]);

    let c = cost_of(&x, &book);
    let amounts: Vec<i64> = c.lines.iter().map(|l| l.amount).collect();
    // thùng: 826560 + 879368 + 424364 = 2.130.292 mm² ×1,1 ÷ 2.976.800 × 600.000 = 472.316,8
    // cánh:  717×397×2 = 569.298 mm² ×1,1 ÷ 2.976.800 × 680.000 = 143.051,2
    // hậu:   576.000 mm² ×1,1 ÷ 2.976.800 × 430.000 = 91.523,8
    // nẹp:   thùng 720×2+766×2+766 = 3.738; cánh 2×(2×717+2×397) = 4.456 → 8,194 m × 2.500 = 20.485
    // bản lề 4×28.000; tay nắm 2×40.000
    // 3,27559 m²: phụ 12.000 → 39.307; xưởng 95.000 → 311.181; dán cạnh 8,194×4.000 = 32.776; lắp 40.000 → 131.024
    assert_eq!(amounts, [472_317, 143_051, 91_524, 20_485, 112_000, 80_000, 39_307, 311_181, 32_776, 131_024]);
    assert_eq!(c.direct, 1_433_665);
    assert_eq!(c.overhead, 143_367);
    assert_eq!(c.total, 1_577_032);

    let mut i = item(&seed::library().products[0]);
    (i.w, i.d, i.h, i.unit, i.spec, i.price_mode, i.cost_mode) = (800, 600, 720, Unit::Cai, s, PriceMode::Cost, CostMode::Spec);
    // 1.577.032 ÷ 0,75 = 2.102.709,3 → làm tròn lên nghìn
    let r = calc_item(&i, &book);
    assert_eq!((r.cost_total, r.unit_price, r.amount), (Some(1_577_032), 2_103_000, 2_103_000));
    assert_eq!(r.margin(), Some(dec!(25.0)));
    book.rates.profit_mode = ProfitMode::Markup;
    assert_eq!(calc_item(&i, &book).unit_price, 1_972_000); // 1.577.032 × 1,25 = 1.971.290
}

#[test]
fn quantities_by_unit() {
    let mut i = item(&seed::library().products[0]);
    (i.w, i.d, i.h, i.count, i.min_qty) = (2715, 600, 2650, 2, Decimal::ZERO);
    i.unit = Unit::Md;
    assert_eq!(quantity(&i, 2), dec!(5.43));
    i.unit = Unit::M2;
    assert_eq!(quantity(&i, 2), dec!(14.39)); // 7,19475 × 2 = 14,3895 (không làm tròn từng chiếc thành 7,19 × 2 = 14,38)
    i.unit = Unit::M2Plan;
    assert_eq!(quantity(&i, 2), dec!(3.26));
    i.unit = Unit::Cai;
    assert_eq!(quantity(&i, 2), dec!(2));
    (i.unit, i.w, i.min_qty) = (Unit::Md, 700, dec!(1));
    assert_eq!(quantity(&i, 2), dec!(2)); // 0,7 md tính tối thiểu 1 md mỗi chiếc
    i.w = 0;
    assert_eq!(quantity(&i, 2), dec!(0)); // thiếu kích thước thì không tự lấy mức tối thiểu
}

#[test]
fn tall_wardrobe_splits_into_two_boxes() {
    let lib = seed::library();
    let p = lib.products.iter().find(|p| p.id == "tu-ao").unwrap();
    let x = explode(&p.spec, 2000, 600, 2750, &lib.book);
    // 2750 − 80 chân = 2670 → thùng dưới 2270 + thùng kịch trần 400; 3 khoang 667/667/666
    let sides = qty_of(&x, "Hồi tủ");
    assert_eq!(sides.iter().map(|s| (s.0, s.2)).collect::<Vec<_>>(), [(2270, 6), (400, 6)]);
    assert!(x.warnings.is_empty(), "{:?}", x.warnings);
    // mỗi khoang > 600 → 2 cánh; dưới 5 bản lề/cánh, trên 2 bản lề/cánh
    assert_eq!(x.hardware.iter().find(|h| h.0 == "bl-pt").unwrap().1, 6 * 5 + 6 * 2);
    assert_eq!(x.hardware.iter().find(|h| h.0 == "ray-bi").unwrap().1, 2);
}

#[test]
fn quote_totals_vat_discount_payments() {
    let lib = seed::library();
    let mut a = item(&lib.products[0]);
    (a.w, a.unit_price) = (3333, 3_333_333);
    let mut q = quote(vec![a], lib.book);
    q.discount = Discount::Percent(dec!(3.5));
    let c = calc_quote(&q);
    // 3,33 md × 3.333.333 = 11.099.998,89 → 11.099.999; giảm 3,5% = 388.499,97 → 388.500
    assert_eq!((c.subtotal, c.discount, c.before_vat), (11_099_999, 388_500, 10_711_499));
    assert_eq!(c.vat, 856_920); // 856.919,92
    assert_eq!(c.total, 11_568_419);
    assert_eq!(c.payments, [4_627_368, 5_784_210, 1_156_841]);
    assert_eq!(c.payments.iter().sum::<i64>(), c.total);
    q.discount = Discount::Amount(99_000_000);
    assert_eq!(calc_quote(&q).total, 0); // giảm giá không thể làm tổng âm
}

#[test]
fn profit_is_unknown_until_every_line_has_cost() {
    let lib = seed::library();
    let a = item(&lib.products[0]);
    let mut b = a.clone();
    b.cost_mode = CostMode::None;
    let c = calc_quote(&quote(vec![a.clone(), b], lib.book.clone()));
    assert_eq!((c.without_cost, c.profit()), (1, None));
    let c = calc_quote(&quote(vec![a], lib.book));
    assert_eq!(c.profit(), Some(c.before_vat - c.cost));
}

/// Giá thuê ngoài nhập theo đơn vị tính nên tự đổi khi đổi kích thước.
#[test]
fn manual_cost_scales_with_quantity() {
    let lib = seed::library();
    let mut i = item(lib.products.iter().find(|p| p.id == "mat-da").unwrap());
    (i.w, i.count, i.manual_cost) = (4200, 2, 2_300_000);
    assert_eq!(calc_item(&i, &lib.book).cost_total, Some(19_320_000)); // 8,4 md × 2.300.000
}

#[test]
fn missing_board_never_yields_a_cost() {
    let mut lib = seed::library();
    lib.book.boards.retain(|b| b.id != "mdf17v");
    let r = calc_item(&item(&lib.products[0]), &lib.book);
    assert_eq!(r.cost_total, None);
    assert!(r.warnings.iter().any(|w| w.contains("chưa chọn ván")));
}

/// Mọi sản phẩm mẫu phải tính được, không cảnh báo, và lãi hợp lý với giá mẫu.
#[test]
fn seeded_products_are_sane() {
    let lib = seed::library();
    let mut bad = Vec::new();
    for p in &lib.products {
        if p.cost_mode == CostMode::None {
            continue; // hạng mục hoàn thiện: xưởng tự điền giá
        }
        let r = calc_item(&item(p), &lib.book);
        let m = r.margin().unwrap_or_else(|| panic!("{} thiếu giá vốn", p.name));
        println!("{:<30} KL {:>6} vốn {:>12} bán {:>12} lãi {m}% gợi ý {}", p.name, r.qty, fmt_money(r.cost_total.unwrap()), fmt_money(r.amount), fmt_money(r.suggested.unwrap()));
        bad.extend(r.warnings.iter().map(|w| format!("{}: {w}", p.name)));
        if m < dec!(15) || m > dec!(40) {
            bad.push(format!("{}: lãi {m}%", p.name));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

struct Rng(u64);
impl Rng {
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (self.0 % (hi - lo + 1) as u64) as i64
    }
}

/// 2.000 báo giá ngẫu nhiên: mọi con số in ra phải tự cộng/nhân khớp nhau.
#[test]
fn printed_numbers_always_reconcile() {
    let lib = seed::library();
    let mut g = Rng(0x9E37_79B9_7F4A_7C15);
    for _ in 0..2_000 {
        let items: Vec<Item> = (0..g.range(1, 5))
            .map(|_| {
                let mut i = item(&lib.products[g.range(0, lib.products.len() as i64 - 1) as usize]);
                (i.w, i.d, i.h, i.count) = (g.range(150, 6000), g.range(200, 800), g.range(200, 3200), g.range(1, 9));
                i.unit_price = g.range(1, 9_999_999);
                i.price_mode = if g.range(0, 1) == 0 { PriceMode::List } else { PriceMode::Cost };
                i
            })
            .collect();
        let mut q = quote(items, lib.book.clone());
        q.discount = if g.range(0, 1) == 0 { Discount::Percent(Decimal::new(g.range(0, 300), 1)) } else { Discount::Amount(g.range(0, 9_000_000)) };
        let c = calc_quote(&q);
        for r in c.items.values() {
            assert_eq!(r.amount, to_vnd(r.qty * Decimal::from(r.unit_price)));
            if let Some(k) = &r.cost {
                assert_eq!(k.lines.iter().map(|l| l.amount).sum::<i64>() + k.overhead, k.total);
            }
        }
        assert_eq!(c.items.values().map(|r| r.amount).sum::<i64>(), c.subtotal);
        assert_eq!(c.subtotal - c.discount + c.vat, c.total);
        assert_eq!(c.payments.iter().sum::<i64>(), c.total);
        assert!(c.total >= 0);
    }
}

/// Thùng tủ: tổng bề rộng các khoang luôn đúng bằng chiều dài tủ.
#[test]
fn modules_always_add_up_to_width() {
    let lib = seed::library();
    let p = &lib.products[1];
    for w in (300..9000).step_by(37) {
        let x = explode(&p.spec, w, 350, 800, &lib.book);
        assert_eq!(qty_of(&x, "Hậu tủ").iter().map(|(_, mw, q)| mw * q).sum::<i64>(), w);
    }
}

#[test]
fn nesting_never_overlaps_and_loses_nothing() {
    let lib = seed::library();
    let mut g = Rng(42);
    for round in 0..60 {
        let board = &lib.book.boards[(round % 2) as usize]; // không vân, có vân
        let pieces: Vec<Piece> = (0..g.range(1, 60)).map(|t| Piece { tag: t as usize, l: g.range(50, 2500), w: g.range(50, 1250) }).collect();
        let (kerf, trim) = (4, 10);
        let plan = nest(board, &pieces, kerf, trim);
        let mut seen: Vec<usize> = plan.too_big.clone();
        for s in &plan.sheets {
            for (n, a) in s.placed.iter().enumerate() {
                let p = &pieces[a.tag];
                assert!((a.l, a.w) == (p.l, p.w) || (!board.grain && (a.l, a.w) == (p.w, p.l)), "chi tiết có vân bị xoay");
                assert!(a.x >= trim && a.y >= trim && a.x + a.l <= board.sheet_l - trim && a.y + a.w <= board.sheet_w - trim);
                for b in &s.placed[n + 1..] {
                    let apart = a.x + a.l + kerf <= b.x || b.x + b.l + kerf <= a.x || a.y + a.w + kerf <= b.y || b.y + b.w + kerf <= a.y;
                    assert!(apart, "chồng nhau: {a:?} {b:?}");
                }
                seen.push(a.tag);
            }
        }
        seen.sort();
        assert_eq!(seen, (0..pieces.len()).collect::<Vec<_>>());
    }
}

#[test]
fn nesting_finds_the_obvious_layout() {
    let b = &seed::library().book.boards[0];
    // 4 tấm 1200×600 vừa khít 1 tấm 2440×1220 (dư mép 10, mạch 4)
    let p: Vec<Piece> = (0..4).map(|tag| Piece { tag, l: 1200, w: 598 }).collect();
    assert_eq!(nest(b, &p, 4, 10).sheets.len(), 1);
}

#[test]
fn vat_rate_follows_the_cutoff_date() {
    let s = seed::settings();
    let d = |y, m, d| chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap();
    assert_eq!(s.vat_on(d(2026, 12, 31)), dec!(8));
    assert_eq!(s.vat_on(d(2027, 1, 1)), dec!(10));
}

/// Đơn lớn nhất cho phép vẫn phải xếp xong trong thời gian chờ được (chạy với --release --ignored).
#[test]
#[ignore]
fn nesting_worst_case_time() {
    let lib = seed::library();
    let mut g = Rng(7);
    let p: Vec<Piece> = (0..MAX_PIECES).map(|tag| Piece { tag, l: g.range(100, 2400), w: g.range(80, 600) }).collect();
    let t = std::time::Instant::now();
    let plan = nest(&lib.book.boards[0], &p, 4, 10);
    let used: i64 = plan.sheets.iter().map(Sheet::used_mm2).sum();
    println!("{} chi tiết → {} tấm, dùng {}%, {:?}", p.len(), plan.sheets.len(), used * 100 / (plan.sheets.len() as i64 * 2440 * 1220), t.elapsed());
    assert!(t.elapsed().as_secs() < 30);
}

/// Hộp bao của tấm, kể cả tấm đặt xiên (quay bốn góc quanh trục của nó).
fn turned(p: &baogia::calc::Placed) -> baogia::calc::Placed {
    let mut p = p.clone();
    if let Some(t) = p.tilt.take() {
        let k: Vec<usize> = (0..3).filter(|k| *k != t.axis as usize).collect();
        let (s, c) = (t.deg as f64 / 100.0).to_radians().sin_cos();
        // Trục Y: thuận theo trục nghĩa là từ z sang x.
        let s = if t.axis == Axis::Y { -s } else { s };
        let pts = [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(i, j)| {
            let (a, b) = ((p.o[k[0]] + i * p.d[k[0]] - t.at[0]) as f64, (p.o[k[1]] + j * p.d[k[1]] - t.at[1]) as f64);
            [t.at[0] as f64 + a * c - b * s, t.at[1] as f64 + a * s + b * c]
        });
        for n in 0..2 {
            let (lo, hi) = pts.iter().fold((f64::MAX, f64::MIN), |(l, h), q| (l.min(q[n]), h.max(q[n])));
            (p.o[k[n]], p.d[k[n]]) = (lo.ceil() as i64, (hi.floor() - lo.ceil()) as i64);
        }
    }
    p
}

/// Hình 3D dựng từ chính bảng cắt: từng tấm trong hình phải đúng một tấm trong
/// danh sách, và nằm gọn trong kích thước bao của tủ.
#[test]
fn drawing_and_cut_list_are_the_same_boards() {
    let mut lib = seed::library();
    lib.products.retain(|p| p.cost_mode == CostMode::Spec);
    let mut g = Rng(0xC0FF_EE11);
    for _ in 0..3_000 {
        let p = &lib.products[g.range(0, lib.products.len() as i64 - 1) as usize];
        let mut s = p.spec.clone();
        if s.shape == Shape::Box {
            (s.modules, s.drawer_modules, s.open_modules) = (g.range(0, 5), g.range(0, 2), g.range(0, 2));
            (s.shelves, s.inner_drawers, s.end_panels) = (g.range(0, 5), g.range(0, 5), g.range(0, 2));
            (s.drawers_per_module, s.plinth) = (g.range(1, 5), g.range(0, 1) * 80);
            if g.range(0, 2) == 0 {
                (s.sliding, s.slider, s.track) = (g.range(2, 6), "lua-pt".into(), "ray-lua".into());
            }
        }
        if s.shape == Shape::Corner {
            (s.shelves, s.end_panels, s.plinth, s.arm) = (g.range(0, 5), g.range(0, 2), g.range(0, 1) * 80, g.range(0, 1) * 400);
            s.top_rails = g.range(0, 1) == 0;
        }
        let (w, d, h) = (g.range(700, 3200), g.range(420, 700), g.range(500, 2900));
        let d = match s.shape { Shape::Bed => 2050, Shape::Corner => g.range(620, 3200), _ => d };
        let x = explode(&s, w, d, h, &lib.book);
        let mut cut: Vec<(String, Vec<i64>)> = Vec::new();
        // (ván bỏ trống là lỗi khai báo, đã có cảnh báo riêng)
        for p in x.parts.iter().filter(|p| !p.board.is_empty()) {
            // Tấm chữ L cắt một tấm, hình vẽ ghép từ hai hộp: phần liền hết chiều dài cạnh sau và phần nối.
            let [nl, nw] = p.notch;
            let boxes = if nl == 0 { vec![[p.l, p.w]] } else if w >= d { vec![[p.l, p.w - nw], [p.l - nl, nw]] } else { vec![[p.l - nl, p.w], [nl, p.w - nw]] };
            for [a, b] in boxes {
                let mut k = vec![a, b, lib.book.board(&p.board).map_or(0, |b| b.thickness)];
                k.sort();
                cut.extend((0..p.qty).map(|_| (p.board.clone(), k.clone())));
            }
        }
        let mut drawn: Vec<(String, Vec<i64>)> = x.placed.iter().filter(|p| !p.board.is_empty()).map(|p| {
            let mut k = p.d.to_vec();
            k.sort();
            (p.board.clone(), k)
        }).collect();
        cut.sort();
        drawn.sort();
        assert_eq!(cut, drawn, "{} {w}×{d}×{h}", p.name);
        let side = s.end_panels * 20;
        for b in x.placed.iter().filter(|p| !p.board.is_empty()).map(turned) {
            // Thùng 1 khoang không cánh vẫn đủ sâu; tủ ngăn kéo sâu 420 trở lên luôn chứa được ray 250.
            // Gương dán nổi lên mặt trước cánh dày thêm đúng bề dày tấm gương (~5 mm).
            let mirror = if b.role == Role::Insert && b.board == "guong" { b.d[2] } else { 0 };
            let out = if s.shape == Shape::Corner { side } else { 0 } + mirror;
            // Nẹp viền tủ âm tường phủ ra ngoài miệng hốc.
            let (side, g) = (side.max(s.recess), s.recess);
            assert!(b.o[0] >= -side && b.o[0] + b.d[0] <= w + side && b.o[1] >= -g && b.o[2] >= 0 && b.o[2] + b.d[2] <= d.max(20) + out, "{} {b:?} ngoài {w}×{d}×{h}", p.name);
            if b.o[1] + b.d[1] > h + g {
                assert!(x.warnings.iter().any(|w| w.contains("không đủ chỗ")), "{} {b:?} cao hơn {h}", p.name);
            }
        }
    }
}

fn part_spec() -> Spec {
    Spec { carcass: "mdf17t".into(), front: "mdf17v".into(), back: "mdf9".into(), edge: "pvc1".into(), front_edge: "pvc1".into(), hinge: "bl-pt".into(), handle: "tn-nhom".into(), shelves: 1, ..Spec::default() }
}
fn hw_of(x: &Exploded, id: &str) -> i64 {
    x.hardware.iter().filter(|h| h.0 == id).map(|h| h.1).sum()
}

/// Tủ áo cánh lùa 1800×650×2400, hai cánh, hai ngăn kéo âm: tính tay từng tấm.
#[test]
fn hand_checked_sliding_wardrobe() {
    let book = seed::library().book;
    let s = Spec { sliding: 2, slider: "lua-gc".into(), track: "ray-lua".into(), slide: "ray-bi".into(), inner_drawers: 2, ..part_spec() };
    let x = explode(&s, 1800, 650, 2400, &book);
    assert_eq!(x.warnings, Vec::<String>::new());
    // Thùng liền: sâu 650 − 9 (hậu) = 641; lọt lòng 1766 × 2366. Vách lùi 34 (hai cánh) + 46 (khe ray) = 561.
    assert_eq!(qty_of(&x, "Hồi tủ"), [(2400, 641, 2)]);
    assert_eq!(qty_of(&x, "Đáy / nóc tủ"), [(1766, 641, 2)]);
    assert_eq!(qty_of(&x, "Vách ngăn"), [(2366, 561, 1)]);
    assert_eq!(qty_of(&x, "Hậu tủ"), [(2400, 900, 2)]);
    // Hai cánh chồng 40: (1766 + 40) ÷ 2 = 903; cao 2366 − 40 = 2326.
    assert_eq!(qty_of(&x, "Cánh lùa"), [(2326, 903, 2)]);
    // Hai khoang (1766 − 17) ÷ 2 = 875 và 874; đợt lùi 20.
    assert_eq!(qty_of(&x, "Đợt"), [(875, 541, 1), (874, 541, 1)]);
    // Mỗi khoang một ngăn kéo âm, hai vách đệm 17 để kéo ra không chạm cánh: 875 − 34 − 6 = 835.
    assert_eq!(qty_of(&x, "Mặt ngăn kéo âm"), [(835, 180, 1), (834, 180, 1)]);
    assert_eq!(qty_of(&x, "Vách đệm ngăn kéo"), [(561, 183, 4)]);
    // Ray trên + dưới 2 × 1,766 m → 4 m; không còn bản lề.
    assert_eq!((hw_of(&x, "lua-gc"), hw_of(&x, "ray-lua"), hw_of(&x, "tn-nhom"), hw_of(&x, "bl-pt")), (2, 4, 2, 0));
    // Đẩy một cánh sang thì trùm đúng lên cánh kia: 903 − 40 = 863.
    assert!(x.placed.iter().any(|p| p.motion == Motion::Shift(-863)));
}

/// Tủ bếp dưới góc L 900×900×810, thân sâu 600, chân 100: tính tay từng tấm.
#[test]
fn hand_checked_corner_cabinet() {
    let lib = seed::library();
    let s = Spec { shape: Shape::Corner, arm: 600, plinth: 100, top_rails: true, hinge: "bl-goc".into(), leg: "chan".into(), ..part_spec() };
    let x = explode(&s, 900, 900, 810, &lib.book);
    assert_eq!(x.warnings, Vec::<String>::new());
    // Thân 600 − 17 (cánh) − 9 (hậu) = 574, cao 710; lòng 900 − 17 − 9 = 874.
    assert_eq!(qty_of(&x, "Hồi tủ"), [(710, 574, 2)]);
    assert_eq!(qty_of(&x, "Hậu tủ"), [(710, 900, 1), (710, 891, 1)]);
    // Một tấm chữ L cắt từ hình vuông 874, khoét 300; đợt lùi 20 nên khoét 320.
    assert_eq!(qty_of(&x, "Đáy góc, khoét góc 300×300"), [(874, 874, 1)]);
    assert_eq!(qty_of(&x, "Đợt góc, khoét góc 320×320"), [(874, 874, 1)]);
    let floor = x.parts.iter().find(|p| p.name.starts_with("Đáy góc")).unwrap();
    assert_eq!(floor.edge_mm(), 600);
    assert_eq!(qty_of(&x, "Giằng nóc"), [(874, 100, 1), (774, 100, 2), (300, 100, 1)]);
    // Cánh gập đôi: 900 − 583 − 3 = 314 và 900 − 600 − 3 = 297, cao 710 − 3.
    assert_eq!(qty_of(&x, "Cánh góc 1"), [(707, 314, 1)]);
    assert_eq!(qty_of(&x, "Cánh góc 2"), [(707, 297, 1)]);
    assert_eq!(qty_of(&x, "Len chân"), [(377, 100, 1), (360, 100, 1)]);
    assert_eq!((hw_of(&x, "bl-goc"), hw_of(&x, "tn-nhom"), hw_of(&x, "chan")), (2, 1, 5));
    // Bán theo md: hai cạnh tường trừ phần góc chung = 0,9 + 0,9 − 0,6.
    let p = lib.products.iter().find(|p| p.id == "bep-goc-duoi").unwrap();
    let i = Item { unit: Unit::Md, spec: s, ..item(p) };
    assert_eq!(calc_item(&i, &lib.book).qty, dec!(1.20));
    // Quá khổ tấm thì ghép hai tấm và phải báo.
    let x = explode(&Spec { shape: Shape::Corner, arm: 600, ..part_spec() }, 1600, 1500, 800, &lib.book);
    assert_eq!(qty_of(&x, "Đáy góc (tấm chính)").len(), 1);
    assert!(x.warnings.iter().any(|w| w.contains("ghép hai tấm")));
}

/// Giường và bàn đổi cỡ thì vật tư đổi theo.
#[test]
fn beds_and_desks_scale() {
    let lib = seed::library();
    let get = |id: &str| lib.products.iter().find(|p| p.id == id).unwrap();
    let x = explode(&get("giuong").spec, 1840, 2050, 1000, &lib.book);
    assert_eq!(qty_of(&x, "Đầu giường"), [(1840, 1000, 1)]);
    assert_eq!(qty_of(&x, "Vai giường"), [(2016, 300, 2)]); // 2050 − 2×17
    assert_eq!(qty_of(&x, "Giát phản"), [(2016, 903, 2)]); // (1840 − 34) ÷ 2
    let x = explode(&get("ban").spec, 1400, 600, 750, &lib.book);
    assert_eq!(qty_of(&x, "Mặt bàn (2 lớp)"), [(1400, 600, 2)]);
    assert_eq!(qty_of(&x, "Chân hồi"), [(716, 600, 2)]);
    assert_eq!(qty_of(&x, "Yếm bàn"), [(1366, 350, 1)]);
}

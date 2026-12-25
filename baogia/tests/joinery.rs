//! Hệ liên kết, lỗ khoan và khổ cắt.
use baogia::{cabin::*, calc::*, joinery::*, model::*, seed};

struct Rng(u64);
impl Rng {
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (self.0 % (hi - lo + 1) as u64) as i64
    }
}

fn hw(r: &Drilled, id: &str) -> i64 {
    r.hardware.iter().find(|h| h.0 == id).map_or(0, |h| h.1)
}
fn find<'a>(r: &'a Drilled, name: &str) -> &'a Blank {
    r.blanks.iter().find(|b| b.name == name).unwrap_or_else(|| panic!("thiếu {name}: {:?}", r.blanks.iter().map(|b| &b.name).collect::<Vec<_>>()))
}
/// (x, y) của các lỗ một loại trên một mặt.
fn at(b: &Blank, side: Side, usage: Use) -> Vec<(i64, i64)> {
    b.holes.iter().filter(|h| h.side == side && h.usage == usage).map(|h| (h.x, h.y)).collect()
}

/// Kiểm mọi điều phải đúng với bất kỳ tủ nào.
fn sound(x: &Exploded, r: &Drilled, book: &PriceBook, who: &str) {
    let mut joints: std::collections::BTreeMap<usize, Vec<(usize, &Bore)>> = Default::default();
    for (i, list) in r.bores.iter().enumerate() {
        for b in list {
            let (o, d) = x.panels[i].own_frame().unwrap();
            // Miệng lỗ nằm trên mặt tấm, đáy lỗ không lọt ra ngoài.
            for k in 0..3 {
                let (lo, hi) = (o[k] * 10, (o[k] + d[k]) * 10);
                assert!(b.at[k] >= lo && b.at[k] <= hi, "{who}: {} {b:?} ngoài tấm {o:?} {d:?}", x.panels[i].name);
            }
            let k = b.axis as usize;
            let end = b.at[k] + b.sign * b.depth;
            assert!(end >= o[k] * 10 && end <= (o[k] + d[k]) * 10, "{who}: {b:?} khoan lút ra ngoài");
            if b.joint > 0 {
                joints.entry(b.joint).or_default().push((i, b));
            }
        }
    }
    for (_, j) in joints {
        // Hai nửa của một liên kết nằm ở hai tấm khác nhau và cùng một trục.
        let pair: Vec<_> = j.iter().filter(|(_, b)| b.usage != Use::Cam).collect();
        assert_eq!(pair.len(), 2, "{who}: {j:?}");
        let ((a, p), (b, q)) = (pair[0], pair[1]);
        assert_ne!(a, b);
        assert_eq!(p.axis, q.axis, "{who}");
        for k in (0..3).filter(|k| *k != p.axis as usize) {
            assert_eq!(p.at[k], q.at[k], "{who}: lỗ lệch tâm {p:?} {q:?}");
        }
        for (i, cam) in j.iter().filter(|(_, b)| b.usage == Use::Cam) {
            let (_, bolt) = pair.iter().find(|(p, _)| p == i).unwrap();
            let k = bolt.axis as usize;
            assert_eq!((cam.at[k] - bolt.at[k]).abs(), book.join.cam_b * 10, "{who}");
            let side = 3 - k - cam.axis as usize;
            assert_eq!(cam.at[side], bolt.at[side], "{who}: ốc cam lệch trục chân ốc");
        }
    }
    // Bản vẽ gộp lại đúng bằng bảng cắt đã tính tiền.
    let sum = |p: &mut dyn Iterator<Item = Part>| p.fold([0; 3], |[n, a, e], p| [n + p.qty, a + p.area_mm2(), e + if book.board(&p.board).is_some_and(|b| !b.by_area) { p.edge_mm() } else { 0 }]);
    assert_eq!(sum(&mut r.blanks.iter().map(Blank::part)), sum(&mut x.parts.iter().filter(|p| p.qty > 0).cloned()), "{who}");
    assert_eq!(r.of.len(), x.panels.len());
}

/// Tủ 800×600×720 như phép thử giá: tính tay từng lỗ.
#[test]
fn hand_checked_holes() {
    let book = seed::library().book;
    let s = Spec {
        carcass: "mdf17t".into(), front: "mdf17v".into(), back: "mdf9".into(), edge: "pvc1".into(), front_edge: "pvc1".into(),
        hinge: "bl-pt".into(), handle: "tn-nhom".into(), modules: 1, shelves: 1, ..Spec::default()
    };
    let x = explode(&s, 800, 600, 720, &book);
    let r = drill(&x, &book);
    sound(&x, &r, &book, "tay");
    assert!(r.clashes.is_empty(), "{:?}", r.clashes);
    // Hồi 720×574 dán nẹp 1 mm một cạnh dài; cánh dán bốn cạnh.
    let side = find(&r, "Hồi tủ trái");
    assert_eq!((side.size, side.cut, side.qty), ([720, 574, 17], [7200, 5730], 1));
    let door = find(&r, "Cánh tủ");
    assert_eq!((door.size, door.cut), ([717, 397, 17], [7150, 3950]));
    // Mối dài 574: ốc cam cách mép 50 và ở giữa 287; chốt cách ốc đầu 32.
    let mut bolts = at(side, Side::Top, Use::Bolt);
    bolts.sort();
    assert_eq!(bolts, [(85, 500), (85, 2870), (85, 5240), (7115, 500), (7115, 2870), (7115, 5240)]);
    let mut pegs = at(side, Side::Top, Use::Dowel);
    pegs.sort();
    assert_eq!(pegs, [(85, 820), (85, 4920), (7115, 820), (7115, 4920)]);
    // Tâm ốc cam cách cạnh 34; lỗ cạnh nằm giữa bề dày 17.
    let floor = find(&r, "Đáy tủ");
    let mut cams = at(floor, Side::Top, Use::Cam);
    cams.sort();
    assert_eq!(cams, [(340, 500), (340, 2870), (340, 5240), (7320, 500), (7320, 2870), (7320, 5240)]);
    assert!(floor.holes.iter().filter(|h| h.side == Side::Left).all(|h| h.z == 85 && h.dia == 80));
    // Chén bản lề Φ35: cách cạnh cánh 22,5, cách đầu cánh 100; hai cánh đối xứng chung một bản vẽ.
    assert_eq!(door.qty, 2);
    let mut cups = at(door, Side::Top, Use::Cup);
    cups.sort();
    assert_eq!(cups, [(1000, 225), (6170, 225)]);
    // Đế bản lề lùi 37 từ mép trước, hai lỗ cách 32 quanh tâm chén (cánh cao hơn đáy hồi 1 mm hoặc 2 mm).
    let plates = at(side, Side::Top, Use::Plate);
    assert_eq!(plates.len(), 4);
    assert!(plates.iter().all(|p| p.1 == 370));
    // Mỗi đợt 4 chốt đỡ, có thêm một nấc trên và một nấc dưới.
    assert_eq!(at(side, Side::Top, Use::Pin).len(), 6);
    assert_eq!([hw(&r, CAM), hw(&r, DOWEL), hw(&r, PIN), hw(&r, SCREW)], [12, 8, 4, 0]);

    // Đổi cách ghép: vít xuyên hồi, hoặc chỉ chốt và keo.
    let with = |kind| { let mut b = book.clone(); b.join.kind = kind; drill(&explode(&s, 800, 600, 720, &b), &b) };
    let v = with(JoinKind::Screw);
    assert_eq!([hw(&v, CAM), hw(&v, SCREW)], [0, 12]);
    assert!(find(&v, "Hồi tủ trái").holes.iter().filter(|h| h.usage == Use::Screw).all(|h| h.through && h.dia == 70));
    let c = with(JoinKind::Dowel);
    assert_eq!([hw(&c, CAM), hw(&c, SCREW)], [0, 0]);
    assert!(hw(&c, DOWEL) >= 16);
    // Máy dán cạnh phay 0,5 mm mỗi cạnh thì khổ cắt phải chừa thêm.
    let mut b = book.clone();
    b.join.premill = 5;
    assert_eq!(find(&drill(&x, &b), "Cánh tủ").cut, [7160, 3960]);
}

/// Mọi mẫu trong bảng giá, nhiều cỡ, mọi cách ghép và cách đặt hậu: không lỗ nào đụng nhau.
#[test]
fn samples_have_no_clashing_holes() {
    let lib = seed::library();
    for back in BackMode::ALL {
        for kind in JoinKind::ALL {
            let mut book = lib.book.clone();
            (book.join.back, book.join.kind, book.join.handle_cc) = (*back, *kind, 128);
            for p in lib.products.iter().filter(|p| p.cost_mode == CostMode::Spec) {
                for (kw, kh) in [(100, 100), (75, 90), (130, 110), (61, 100), (173, 83), (112, 97)] {
                    let (w, h) = (p.w * kw / 100, p.h * kh / 100);
                    let who = format!("{} {w}×{}×{h} {} {}", p.id, p.d, kind.code(), back.code());
                    let x = explode(&p.spec, w, p.d, h, &book);
                    let r = drill(&x, &book);
                    sound(&x, &r, &book, &who);
                    assert!(r.clashes.is_empty(), "{who}: {:?}", r.clashes.iter().map(|(k, c)| format!("{} {c}", r.blanks[*k].name)).collect::<Vec<_>>());
                    assert!(!r.notes.iter().any(|n| n.contains("không có hồi") || n.contains("không tìm được chỗ") || n.contains("không nằm sát")), "{who}: {:?}", r.notes);
                    // Bao nhiêu bản lề trong bảng phụ kiện thì bấy nhiêu lỗ chén (tủ góc có cánh gập theo dưỡng hãng).
                    if p.spec.shape != Shape::Corner {
                        let cups = r.bores.iter().flatten().filter(|b| b.usage == Use::Cup).count() as i64;
                        let glass = x.panels.iter().any(|q| q.role == Role::Front && book.board(&q.board).is_some_and(|b| b.by_area));
                        let hinges: i64 = x.hardware.iter().filter(|h| h.0 == p.spec.hinge).map(|h| h.1).sum();
                        assert!(cups == hinges || glass, "{who}: {cups} lỗ chén, {hinges} bản lề");
                    }
                }
            }
        }
    }
}

/// Cấu tạo ngẫu nhiên: lỗ luôn nằm trong tấm, hai nửa liên kết luôn trùng tâm, chỗ nào đụng thì phải báo.
#[test]
fn random_cabinets_stay_sound() {
    let lib = seed::library();
    let list: Vec<_> = lib.products.iter().filter(|p| p.cost_mode == CostMode::Spec).collect();
    let mut g = Rng(0x5EED_1234_ABCD);
    let mut bad = 0;
    for _ in 0..1_500 {
        let p = list[g.range(0, list.len() as i64 - 1) as usize];
        let mut s = p.spec.clone();
        if s.shape == Shape::Box {
            (s.modules, s.drawer_modules, s.shelves, s.inner_drawers) = (g.range(0, 4), g.range(0, 2), g.range(0, 5), g.range(0, 4));
            (s.drawers_per_module, s.end_panels) = (g.range(1, 5), g.range(0, 2));
        }
        let mut book = lib.book.clone();
        let j = &mut book.join;
        (j.kind, j.back) = (JoinKind::ALL[g.range(0, 2) as usize], BackMode::ALL[g.range(0, 1) as usize]);
        (j.margin, j.pitch, j.shelf_adj, j.handle_cc, j.cam_b) = (g.range(30, 120), g.range(150, 600), g.range(0, 5), g.range(0, 1) * 160, g.range(24, 34));
        let (w, h) = (g.range(400, 3200), g.range(300, 2900));
        let d = match s.shape { Shape::Bed => 2050, Shape::Corner => g.range(900, 2000), _ => g.range(300, 700) };
        let x = explode(&s, w, d, h, &book);
        let r = drill(&x, &book);
        sound(&x, &r, &book, &format!("{} {w}×{d}×{h}", p.id));
        bad += i32::from(!r.clashes.is_empty());
    }
    println!("{bad} / 1500 tủ ngẫu nhiên có lỗ đụng nhau (đã báo)");
    assert!(bad < 150, "{bad}");
}

/// Hậu lùa rãnh: hậu ăn đúng độ sâu rãnh vào hồi, đáy và nóc, và các tấm khác không chồng nhau.
#[test]
fn grooved_back_fits() {
    let lib = seed::library();
    let mut book = lib.book.clone();
    book.join.back = BackMode::Groove;
    let p = lib.products.iter().find(|p| p.id == "bep-tren").unwrap();
    let x = explode(&p.spec, 800, 350, 700, &book);
    let r = drill(&x, &book);
    let back = x.panels.iter().find(|p| p.role == Role::Back).unwrap();
    // Lọt lòng 766×666, mỗi phía ăn vào rãnh 8 mm; lưng rãnh cách lưng tủ 18 mm.
    assert_eq!(back.size, [682, 782, 9]);
    assert_eq!(back.frame().unwrap().0, [9, 9, 18]);
    for name in ["Hồi tủ trái", "Hồi tủ phải", "Đáy tủ", "Nóc tủ"] {
        let g = &find(&r, name).slots;
        assert_eq!(g.len(), 1, "{name}");
        assert_eq!((g[0].depth, g[0].rect[3] - g[0].rect[1]), (80, 90), "{name}");
    }
    let solid: Vec<_> = x.placed.iter().filter(|p| !p.board.is_empty() && p.role != Role::Back).collect();
    for (i, a) in solid.iter().enumerate() {
        for b in &solid[i + 1..] {
            assert!(!(0..3).all(|k| (a.o[k] + a.d[k]).min(b.o[k] + b.d[k]) - a.o[k].max(b.o[k]) > 1), "{a:?} {b:?}");
        }
    }
}

/// Khoang treo áo không có ngăn kéo: đợt dưới phải chừa ngăn để đồ chứ không nằm sát đáy.
#[test]
fn low_shelf_is_usable() {
    let book = seed::library().book;
    let c = Cabin { zones: vec![Zone { kind: ZoneKind::Door, rod: true, shelves: 2, ..Zone::default() }], ..Cabin::default() };
    let s = Spec { cabins: vec![c], ..seed::library().products.into_iter().find(|p| p.id == "tu-ao").unwrap().spec };
    let x = explode(&s, 900, 600, 2400, &book);
    let floor = x.panels.iter().filter(|p| p.name.starts_with("Đáy")).map(|p| p.frame().unwrap()).map(|(o, d)| o[1] + d[1]).min().unwrap();
    let low = x.panels.iter().filter(|p| p.name == "Đợt").map(|p| p.frame().unwrap().0[1]).min().unwrap();
    assert!(low - floor >= 250, "{low} {floor}");
}

/// Báo giá và bảng giá lưu từ bản cũ không có phần liên kết: đọc được và không tự cộng tiền ốc, chốt.
#[test]
fn old_price_books_keep_their_money() {
    let lib = seed::library();
    let mut j = serde_json::to_value(&lib.book).unwrap();
    j.as_object_mut().unwrap().remove("join");
    for e in j["edges"].as_array_mut().unwrap() {
        e.as_object_mut().unwrap().remove("thick");
    }
    let old: PriceBook = serde_json::from_value(j).unwrap();
    assert!(!old.join.count && old.edges.iter().all(|e| e.thick == 10));
    let p = lib.products.iter().find(|p| p.id == "bep-duoi").unwrap();
    let i = baogia::edit::item_from(p, 1);
    let cost = |b: &PriceBook| calc_item(&i, b).cost.unwrap();
    assert!(!cost(&old).lines.iter().any(|l| l.label.contains("Ốc cam")));
    // Bật lên thì giá vốn tăng đúng bằng số ốc, chốt đếm trên bản vẽ.
    let mut on = old.clone();
    on.join.count = true;
    let r = drill(&explode(&i.spec, i.w, i.d, i.h, &on), &on);
    let extra: i64 = r.hardware.iter().map(|(id, n)| on.hw(id).unwrap().price * n).sum();
    assert_eq!(cost(&on).direct - cost(&old).direct, extra);
}

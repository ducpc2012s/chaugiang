//! Kiểu cánh, tay nắm, khoét tấm, bo cong, ô rượu, tủ góc chéo, tủ âm tường.
use baogia::{cabin::*, calc::*, design::*, edit::set_library, form::*, joinery::*, model::*, seed, style::*};
use rust_decimal::Decimal;

fn spec(id: &str) -> Spec {
    seed::library().products.into_iter().find(|p| p.id == id).unwrap_or_else(|| panic!("thiếu mẫu {id}")).spec
}
fn cut(on: &str, kind: CutKind) -> Cut {
    Cut { on: on.into(), kind, ..Cut::default() }
}
fn total(x: &Exploded, b: &PriceBook) -> i64 {
    cost_of(x, b).lines.iter().map(|l| l.amount).sum()
}

/// Điều phải đúng với mọi tấm: biên dạng nằm trong khổ, tiền và hình lấy cùng một con số.
fn sound(x: &Exploded, r: &Drilled, book: &PriceBook, who: &str) {
    for p in &x.panels {
        let (l, w) = (p.size[0] * 10, p.size[1] * 10);
        let inside = |v: &Vtx| (0..=l).contains(&v.x) && (0..=w).contains(&v.y);
        assert!(p.form.outline.iter().chain(p.form.holes.iter().flatten()).all(inside), "{who}: {} {:?}", p.name, p.form);
        for m in &p.form.mills {
            let r = m.rect;
            assert!(r[0] >= 0 && r[1] >= 0 && r[2] <= l && r[3] <= w && r[0] < r[2] && r[1] < r[3], "{who}: {} {m:?} ngoài {l}×{w}", p.name);
            assert!(m.depth > 0 && m.depth < p.size[2] * 10, "{who}: phay thủng {} {m:?}", p.name);
        }
    }
    assert!(r.clashes.is_empty(), "{who}: {:?}", r.clashes.iter().map(|c| format!("{}: {}", r.blanks[c.0].name, c.1)).collect::<Vec<_>>());
    let sum = |p: &mut dyn Iterator<Item = Part>| p.fold([0; 4], |s, p| [s[0] + p.qty, s[1] + p.area_mm2(), s[2] + if book.board(&p.board).is_some_and(|b| !b.by_area) { p.edge_mm() } else { 0 }, s[3] + p.cnc * p.qty]);
    assert_eq!(sum(&mut r.blanks.iter().map(Blank::part)), sum(&mut x.parts.iter().filter(|p| p.qty > 0).cloned()), "{who}");
}

/// Mọi kiểu cánh ghép với mọi kiểu tay nắm, ở cánh nhỏ, cánh cao và tủ ngăn kéo.
#[test]
fn every_door_style_with_every_pull() {
    let book = seed::library().book;
    for (id, w, d, h) in [("cab-canh", 450, 570, 720), ("tu-ao", 1800, 600, 2400), ("cab-keo", 600, 570, 720), ("cab-canh", 900, 350, 400)] {
        let plain = explode(&spec(id), w, d, h, &book);
        for &style in DoorStyle::ALL {
            for &pull in Pull::ALL {
                let s = Spec { style, pull, ..spec(id) };
                let x = explode(&s, w, d, h, &book);
                let who = format!("{id} {w}×{d}×{h} {} {}", style.label(), pull.label());
                sound(&x, &drill(&x, &book), &book, &who);
                if let Some((board, _)) = style.insert() {
                    assert!(x.parts.iter().any(|p| p.board == board && p.qty > 0) || x.warnings.iter().any(|w| w.contains("quá nhỏ cho kiểu")) || x.parts.iter().all(|p| p.style == DoorStyle::Flat || p.l.min(p.w) < 240), "{who}: thiếu kính, mây hoặc gương");
                }
                if let Some((hw, _)) = pull.hardware() {
                    assert!(x.hardware.iter().any(|q| q.0 == hw && q.1 > 0), "{who}: thiếu {hw}");
                }
                // Chỉ mặt cánh đổi: ván cắt vẫn bấy nhiêu tấm (rãnh gola thì cánh ngắn lại).
                if pull == Pull::Gola {
                    continue;
                }
                assert_eq!(x.parts.iter().filter(|p| book.board(&p.board).is_some_and(|b| !b.by_area)).map(|p| p.area_mm2()).sum::<i64>(), plain.parts.iter().map(|p| p.area_mm2()).sum::<i64>() - plain.parts.iter().filter(|p| book.board(&p.board).is_some_and(|b| b.by_area)).map(|p| p.area_mm2()).sum::<i64>(), "{who}");
            }
        }
    }
}

/// Phụ thu kiểu cánh = diện tích cánh × đơn giá trong bảng.
#[test]
fn door_style_price_is_area_times_rate() {
    let book = seed::library().book;
    let base = explode(&spec("cab-canh"), 800, 570, 720, &book);
    let x = explode(&Spec { style: DoorStyle::Shaker, ..spec("cab-canh") }, 800, 570, 720, &book);
    // Hai cánh, mỗi cánh hụt 3 mm mỗi chiều như tủ thường.
    let doors: i64 = x.parts.iter().filter(|p| p.style == DoorStyle::Shaker).map(|p| p.area_mm2()).sum();
    assert_eq!(doors, base.parts.iter().filter(|p| p.name == "Cánh tủ").map(|p| p.area_mm2()).sum::<i64>());
    let line = |x: &Exploded| cost_of(x, &book).lines.into_iter().find(|l| l.label.contains("khung nổi")).map(|l| l.amount);
    assert_eq!(line(&base), None);
    let want = Decimal::from(doors) * Decimal::from(250_000) / Decimal::from(1_000_000);
    assert_eq!(Decimal::from(line(&x).unwrap()), want.round_dp_with_strategy(0, rust_decimal::RoundingStrategy::MidpointAwayFromZero));
}

/// Bo góc R200 trên đợt kệ: tính tay chiều dài nẹp, đường dao; lỗ tròn Φ60 tính đủ chu vi.
#[test]
fn hand_checked_cuts() {
    let book = seed::library().book;
    let s = Spec {
        carcass: "mdf17t".into(), back: "mdf9".into(), edge: "pvc1".into(), leg: String::new(),
        cabins: vec![Cabin { zones: vec![Zone { kind: ZoneKind::Open, shelves: 1, ..Zone::default() }], ..Cabin::default() }], ..Spec::default()
    };
    let plain = explode(&s, 800, 400, 720, &book);
    let shelf = |x: &Exploded| x.panels.iter().find(|p| p.name.starts_with("Đợt")).unwrap().clone();
    let (p0, k0) = (shelf(&plain), total(&plain, &book));
    // Tên khoá trong một ô: phần sau dấu gạch chéo.
    let on = p0.key.rsplit('/').next().unwrap().to_string();
    let with = |c: Cut| {
        let mut s = s.clone();
        s.cabins[0].zones[0].cuts = vec![c];
        let x = explode(&s, 800, 400, 720, &book);
        sound(&x, &drill(&x, &book), &book, "đợt khoét");
        x
    };
    let part = |x: &Exploded| x.parts.iter().find(|p| p.name.starts_with("Đợt")).unwrap().clone();
    let pi = std::f64::consts::PI;

    let x = with(Cut { a: 60, ..cut(&on, CutKind::Round) });
    assert_eq!(part(&x).cnc, (60.0 * pi).round() as i64);
    assert_eq!(part(&x).edge_mm(), part(&plain).edge_mm(), "lỗ ở lòng tấm không đổi nẹp");
    // Chỉ thêm đúng tiền đường dao, sau khi cộng chi phí chung theo phần trăm.
    let added = cost_of(&x, &book).lines.iter().find(|l| l.label.contains("Phay")).unwrap().amount;
    assert_eq!(added, (188.0 / 1000.0 * 15_000.0) as i64);
    assert!(total(&x, &book) >= k0 + added);

    // Góc phía trước: tìm góc mà nẹp bị cắt bớt đúng (2 − π/2)·R rồi thêm cung.
    let trims: Vec<i64> = (0..4).map(|at| part(&with(Cut { at, a: 200, ..cut(&on, CutKind::Fillet) })).edge_mm()).collect();
    let (l, arc) = (p0.size[0] as f64, 200.0 * pi / 2.0);
    let front = (l - 200.0 + arc).round() as i64;
    assert_eq!(trims.iter().filter(|t| (**t - front).abs() <= 1).count(), 2, "{trims:?} cần {front}");
    assert_eq!(part(&with(Cut { at: 0, a: 200, ..cut(&on, CutKind::Fillet) })).cnc, arc.round() as i64);
    // Kích thước cắt không đổi: phôi vẫn là hình chữ nhật bao ngoài.
    assert_eq!(part(&x).area_mm2(), part(&plain).area_mm2());
}

/// Nét khoét đi theo tấm khi đổi cỡ tủ, và không khi nào rơi ra ngoài tấm.
#[test]
fn cuts_follow_the_board() {
    let book = seed::library().book;
    for id in ["cab-canh", "tu-ao", "tu-ao-khoang", "ke-goc-bo", "bep-duoi"] {
        let base = spec(id);
        for &kind in CutKind::ALL {
            for at in 0..4 {
                let mut s = base.clone();
                let mut keys: Vec<String> = explode(&s, 1800, 570, 2000, &book).panels.iter().map(|p| p.key.clone()).filter(|k| k.starts_with("s/")).collect();
                keys.dedup();
                s.cuts = keys.iter().map(|k| Cut { at, a: 90, b: 60, r: 20, from: [1, -1], pos: [70, 45], ..cut(k.rsplit('/').next().unwrap(), kind) }).collect();
                for (w, d, h) in [(1800, 570, 2000), (900, 400, 700), (3200, 650, 2700)] {
                    let x = explode(&s, w, d, h, &book);
                    let r = drill(&x, &book);
                    let who = format!("{id} {} {at} {w}×{d}×{h}", kind.label());
                    for p in &x.panels {
                        let (l, w) = (p.size[0] * 10, p.size[1] * 10);
                        assert!(p.form.outline.iter().chain(p.form.holes.iter().flatten()).all(|v| (0..=l).contains(&v.x) && (0..=w).contains(&v.y)), "{who}: {}", p.name);
                    }
                    assert_eq!(r.of.len(), x.panels.len());
                }
            }
        }
    }
}

/// Khoét trúng lỗ liên kết thì phải báo, không lặng lẽ cho qua.
#[test]
fn cutting_through_a_joint_is_reported() {
    let book = seed::library().book;
    let mut s = spec("cab-canh");
    let x = explode(&s, 600, 570, 720, &book);
    let side = x.panels.iter().find(|p| p.name.starts_with("Hồi")).unwrap();
    let key = side.key.rsplit('/').next().unwrap().to_string();
    // Bo góc R150 ở đầu trên hồi ăn mất chỗ của ốc cam giằng nóc (đầu dưới hồi bếp lộ ngoài đã chạy xuống sàn dưới đáy).
    let hole = Cut { at: 1, a: 150, ..cut(&key, CutKind::Fillet) };
    let (scope, _) = side.key.split_once('/').unwrap();
    if scope == "s" {
        s.cuts = vec![hole];
    } else {
        s.cabins = vec![Cabin { cuts: vec![Cut { on: format!("0/{key}"), ..hole }], zones: vec![Zone { shelves: 1, ..Zone::default() }], ..Cabin::default() }];
    }
    let x = explode(&s, 600, 570, 720, &book);
    assert!(x.panels.iter().any(|p| !p.form.outline.is_empty()), "chưa khoét được: {}", side.key);
    assert!(!drill(&x, &book).clashes.is_empty());
}

/// Mẫu mới ở nhiều cỡ: tấm nằm trong tủ, lỗ khoan không đụng nét cong.
#[test]
fn new_samples_adapt_to_any_size() {
    let lib = seed::library();
    let ids = ["bep-cheo-duoi", "bep-cheo-tren", "tu-ao-cheo", "tu-goc-kinh", "ke-goc-bo", "ke-goc-vat", "tu-ao-bo", "bep-bo", "ruou-noi", "ruou-am", "ruou-quay", "ruou-vom", "ke-am"];
    for id in ids.iter().filter(|id| lib.products.iter().any(|p| p.id == **id)) {
        let p = lib.products.iter().find(|p| p.id == *id).unwrap();
        for (a, b, c) in [(100, 100, 100), (130, 110, 90), (170, 125, 120), (80, 95, 75)] {
            let (w, d, h) = (p.w * a / 100, p.d * b / 100, p.h * c / 100);
            let x = explode(&p.spec, w, d, h, &lib.book);
            let who = format!("{id} {w}×{d}×{h}");
            assert!(!x.panels.is_empty() || !x.warnings.is_empty(), "{who}: không dựng được mà không báo");
            sound(&x, &drill(&x, &lib.book), &lib.book, &who);
        }
    }
}

/// Ô chai tự thêm bớt theo kích thước: hẹp hơn thì ít ô hơn, không ô nào nhỏ hơn thân chai.
#[test]
fn wine_cells_follow_the_size() {
    let book = seed::library().book;
    let count = |w: i64, rack| {
        let s = Spec { cabins: vec![Cabin { zones: vec![Zone { kind: ZoneKind::Open, rack, ..Zone::default() }], ..Cabin::default() }], ..spec("ruou-noi") };
        let x = explode(&s, w, 380, 1200, &book);
        sound(&x, &drill(&x, &book), &book, &format!("ô chai {w}"));
        x.panels.len()
    };
    for rack in [Rack::Cells, Rack::Cross] {
        assert!(count(400, rack) < count(1000, rack), "{}", rack.label());
    }
}

/// JSON của bản trước không có trường mới vẫn đọc ra đúng tủ cũ, và tủ thường ghi ra không phình thêm.
#[test]
fn old_json_reads_the_same() {
    let book = seed::library().book;
    for id in ["bep-duoi", "tu-ao", "bep-goc-duoi"] {
        let s = spec(id);
        let mut v = serde_json::to_value(&s).unwrap();
        for k in ["style", "pull", "leaves", "cuts", "recess", "plan"] {
            v.as_object_mut().unwrap().remove(k);
        }
        let old: Spec = serde_json::from_value(v).unwrap();
        assert_eq!(old, s, "{id}");
        assert_eq!(explode(&old, 1800, 600, 2000, &book).parts, explode(&s, 1800, 600, 2000, &book).parts);
    }
    let mut b = serde_json::to_value(&book).unwrap();
    b.as_object_mut().unwrap().remove("craft");
    assert_eq!(serde_json::from_value::<PriceBook>(b).unwrap().craft, Craft::default());
}

/// Bảng giá bản 5 nhận mẫu, ván, phụ kiện mới một lần; giá xưởng đã sửa giữ nguyên.
#[test]
fn library_five_gets_the_new_samples_once() {
    let new = seed::library();
    let mut l = seed::library();
    let added = ["ruou-am", "ke-goc-bo", "vach-lam", "ke-am"];
    l.products.retain(|p| !added.contains(&p.id.as_str()));
    l.book.hardware.retain(|h| h.id != "tn-gola");
    l.book.boards.retain(|b| b.id != "may");
    let price = l.book.boards[0].price + 7_000;
    l.book.boards[0].price = price;
    seed::upgrade(&mut l, 5);
    assert_eq!((l.products.len(), l.book.boards.len(), l.book.hardware.len()), (new.products.len(), new.book.boards.len(), new.book.hardware.len()));
    assert_eq!(l.book.boards[0].price, price);
    l.products.retain(|p| p.id != "ruou-am");
    seed::upgrade(&mut l, 6);
    assert!(!l.products.iter().any(|p| p.id == "ruou-am"), "mẫu đã xoá mọc lại");
}

#[test]
fn craft_rates_can_be_edited() {
    let mut l = seed::library();
    set_library(&mut l, "craft.cnc", "22.000").unwrap();
    set_library(&mut l, "craft.khung", "310.000").unwrap();
    assert_eq!((l.book.craft.cnc_per_m, l.book.craft.door(DoorStyle::Shaker)), (22_000, 310_000));
    assert!(set_library(&mut l, "craft.khong-co", "1").is_err());
}

fn wine_wall(y: f64, thick: i64) -> String {
    let lib = seed::library();
    let p = lib.products.iter().find(|p| p.id == "ruou-am").unwrap().clone();
    let o = Object { id: 2, kind: PRODUCT.into(), x: 2000.0, y, rot: 0.0, z: 500, w: p.w, d: p.d, h: p.h, product: Some(Box::new(p)), ..Object::default() };
    let d = Design { rooms: vec![Room { id: 1, name: "Phòng rượu".into(), pts: vec![[0, 0], [4000, 0], [4000, 3000], [0, 3000]], h: 2700, thick, wall: "#ffffff".into(), ..Room::default() }], objects: vec![o], ..Design::default() };
    warnings(&d).into_iter().map(|w| w.text + "\n").collect()
}

/// Tủ âm tường nằm trong tường dày thì không báo xuyên tường; tường mỏng thì nói cần hốc sâu bao nhiêu.
#[test]
fn recessed_cabinet_sits_in_the_wall() {
    // Sâu 380: phần chìm 363, tâm tủ cách mặt tường −173.
    assert_eq!(wine_wall(-173.0, 400), "");
    assert!(wine_wall(-173.0, 200).contains("cần hốc sâu 363 mm"), "{}", wine_wall(-173.0, 200));
    assert!(wine_wall(1500.0, 400).contains("chưa nằm trong tường"));
}

fn hw_qty(x: &Exploded, id: &str) -> i64 {
    x.hardware.iter().filter(|(k, _)| k == id).map(|(_, q)| *q).sum()
}

/// Vị trí đặt tay nắm (trên/dưới/trái/phải): đúng chiều, đúng lùi mép kỹ thuật 39 mm, đồng bộ CNC & cảnh báo trùng bản lề.
#[test]
fn pull_pos_orientation_cnc_and_warnings() {
    let mut book = seed::library().book;
    book.join.handle_cc = 128;
    let base = Spec {
        cabins: vec![Cabin { zones: vec![Zone { kind: ZoneKind::Door, n: 1, side: 1, ..Zone::default() }], ..Cabin::default() }],
        ..spec("bep-duoi")
    };

    // 1. Tay nắm thanh đặt phía trên: thanh nằm ngang, cách mép trên ~39 mm, khoan CNC ngang (2 lỗ cùng cao độ Y, cách nhau 128 mm theo X).
    let top_spec = Spec { pull: Pull::Bar, pull_pos: PullPos::Top, ..base.clone() };
    let x_top = explode(&top_spec, 500, 600, 810, &book);
    let r_top = drill(&x_top, &book);
    sound(&x_top, &r_top, &book, "pull-pos-top");
    let h_top = x_top.placed.iter().find(|p| p.role == Role::Handle).expect("phải có tay nắm");
    assert!(h_top.d[0] > h_top.d[1], "đặt phía trên phải xoay thanh ngang: {:?}", h_top.d);
    let door_top = x_top.panels.iter().enumerate().find(|(_, p)| p.role == Role::Front).unwrap();
    let (d_o, d_dim) = door_top.1.own_frame().unwrap();
    let dist_from_top = (d_o[1] + d_dim[1]) - (h_top.o[1] + h_top.d[1] / 2);
    assert!((dist_from_top - 39).abs() <= 2, "cách mép trên phải ~39 mm, thực tế {dist_from_top}");
    let top_holes: Vec<_> = r_top.bores[door_top.0].iter().filter(|h| h.usage == Use::Handle).collect();
    assert_eq!(top_holes.len(), 2);
    assert_eq!(top_holes[0].at[1], top_holes[1].at[1], "tay nắm ngang: 2 lỗ cùng cao độ Y");
    assert_eq!((top_holes[0].at[0] - top_holes[1].at[0]).abs(), 1280, "tâm lỗ ngang đúng 128 mm");

    // 2. Tay nắm thanh đặt bên phải (cánh bản lề trái): đứng dọc, không cảnh báo, khoan CNC dọc (cùng X, cách nhau 128 mm theo Y).
    let right_spec = Spec { pull: Pull::Bar, pull_pos: PullPos::Right, ..base.clone() };
    let x_right = explode(&right_spec, 500, 600, 810, &book);
    let r_right = drill(&x_right, &book);
    sound(&x_right, &r_right, &book, "pull-pos-right");
    let h_right = x_right.placed.iter().find(|p| p.role == Role::Handle).unwrap();
    assert!(h_right.d[1] > h_right.d[0], "đặt bên phải phải xoay thanh dọc: {:?}", h_right.d);
    assert!(!x_right.warnings.iter().any(|w| w.contains("bản lề")), "{:?}", x_right.warnings);
    let door_r = x_right.panels.iter().enumerate().find(|(_, p)| p.role == Role::Front).unwrap();
    let r_holes: Vec<_> = r_right.bores[door_r.0].iter().filter(|h| h.usage == Use::Handle).collect();
    assert_eq!(r_holes.len(), 2);
    assert_eq!(r_holes[0].at[0], r_holes[1].at[0], "tay nắm dọc: 2 lỗ cùng hoành độ X");
    assert_eq!((r_holes[0].at[1] - r_holes[1].at[1]).abs(), 1280, "tâm lỗ dọc đúng 128 mm");

    // 3. Đặt bên trái trên cánh bản lề trái -> phát cảnh báo kỹ thuật trùng bản lề.
    let left_spec = Spec { pull: Pull::Bar, pull_pos: PullPos::Left, ..base.clone() };
    let x_left = explode(&left_spec, 500, 600, 810, &book);
    assert!(x_left.warnings.iter().any(|w| w.contains("trùng phía bản lề")), "phải cảnh báo trùng bản lề: {:?}", x_left.warnings);

    // 4. Núm tròn đặt phía trên cánh mở bản lề trái -> lệch về góc mở bên phải để đủ lực kéo.
    let knob_top = Spec { pull: Pull::Knob, pull_pos: PullPos::Top, ..base.clone() };
    let x_knob = explode(&knob_top, 500, 600, 810, &book);
    let knob = x_knob.placed.iter().find(|p| p.role == Role::Knob).unwrap();
    assert!(knob.o[0] > 400, "núm đặt cạnh trên cánh bản lề trái phải về góc mở bên phải, o={:?}", knob.o);

    // 5. Gola đặt ngang (Top) vs dọc (Right) trên tủ cao 1400 mm phải tính đúng mét dài nhôm và tách đơn giá trong Spec::custom().
    let gola_top = Spec { pull: Pull::Gola, pull_pos: PullPos::Top, ..base.clone() };
    let gola_right = Spec { pull: Pull::Gola, pull_pos: PullPos::Right, ..base.clone() };
    let run_top = hw_qty(&explode(&gola_top, 500, 600, 1400, &book), "tn-gola");
    let run_right = hw_qty(&explode(&gola_right, 500, 600, 1400, &book), "tn-gola");
    assert!(run_right > run_top, "cánh 500×1297 mm: Gola dọc ({run_right} m) phải nhiều hơn Gola ngang ({run_top} m)");
    assert_ne!(gola_top.custom(), gola_right.custom());

    // 6. Cánh nâng đặt tay nắm cạnh trên -> cảnh báo trùng cạnh bản lề trên.
    let lift_top = Spec {
        pull: Pull::Bar,
        pull_pos: PullPos::Top,
        cabins: vec![Cabin { zones: vec![Zone { kind: ZoneKind::Lift, ..Zone::default() }], ..Cabin::default() }],
        ..spec("bep-tren")
    };
    let x_lift = explode(&lift_top, 800, 350, 400, &book);
    assert!(x_lift.warnings.iter().any(|w| w.contains("cánh nâng") || w.contains("bản lề")), "{:?}", x_lift.warnings);
}

/// Kế thừa vị trí tay nắm (cánh > ô > tủ) và tương thích ngược JSON cũ khi thiếu pull_pos.
#[test]
fn pull_pos_inheritance_and_json_compat() {
    let mut s = spec("bep-duoi");
    s.pull_pos = PullPos::Bottom;
    let z = Zone {
        pull_pos: Some(PullPos::Top),
        leaves: vec![Leaf::default(), Leaf { pull_pos: Some(PullPos::Right), ..Leaf::default() }],
        ..Zone::default()
    };
    assert_eq!(z.pull_pos(&s, 0), PullPos::Top);
    assert_eq!(z.pull_pos(&s, 1), PullPos::Right);
    assert_eq!(Zone::default().pull_pos(&s, 0), PullPos::Bottom);

    let default_s = spec("bep-duoi");
    let json = serde_json::to_value(&default_s).unwrap();
    assert!(json.get("pull_pos").is_none(), "mặc định Auto không được ghi thừa vào JSON");
    let back: Spec = serde_json::from_value(json).unwrap();
    assert_eq!(back.pull_pos, PullPos::Auto);
}

/// Khoang tủ giá bát đũa 2 tầng nâng hạ kèm tay nâng gập đôi Blum Aventos HF:
/// đúng 2 cánh gập đôi (Lift + LiftFold), giá bát nâng hạ (PullDown), tự động cộng đủ BOM giá bát + tay nâng Blum và khoan CNC khớp.
#[test]
fn dish_rack_blum_hf_structure_bom_and_cnc() {
    let mut book = seed::library().book;
    book.join.handle_cc = 128;
    let s = spec("cab-gia-bat-blum");
    let x = explode(&s, 800, 350, 800, &book);
    let r = drill(&x, &book);
    sound(&x, &r, &book, "cab-gia-bat-blum");
    assert!(x.warnings.is_empty(), "khổ chuẩn 800×350×800 không được cảnh báo: {:?}", x.warnings);

    // Đúng 2 cánh ngang gập đôi: trên Motion::Lift, dưới Motion::LiftFold; chỉ cánh dưới có tay nắm.
    let fronts: Vec<_> = x.panels.iter().filter(|p| p.role == Role::Front).collect();
    assert_eq!(fronts.len(), 2, "Blum Aventos HF phải tạo đúng 2 cánh gập đôi");
    assert!(fronts.iter().any(|p| p.name == "Cánh trên gập đôi" && matches!(p.motion, Motion::Lift(..))));
    assert!(fronts.iter().any(|p| p.name == "Cánh dưới gập đôi" && matches!(p.motion, Motion::LiftFold(..))));
    let handles: Vec<_> = x.placed.iter().filter(|p| p.role == Role::Handle).collect();
    assert_eq!(handles.len(), 1, "chỉ cánh dưới gập đôi có tay nắm");
    assert!(matches!(handles[0].motion, Motion::LiftFold(..)));

    // Đủ mô hình giá bát 2 tầng kéo hạ + gốm sứ + hộp lực Blum, chuyển động PullDown.
    assert!(x.placed.iter().any(|p| p.role == Role::MetalLight && matches!(p.motion, Motion::PullDown(..))));
    assert!(x.placed.iter().any(|p| p.role == Role::Ceramic && matches!(p.motion, Motion::PullDown(..))));
    assert!(x.placed.iter().any(|p| p.role == Role::MetalDark && matches!(p.motion, Motion::Fixed)));

    // Đồng bộ BOM & báo giá: tự động cộng 1 bộ giá bát nâng hạ + 1 bộ tay nâng Blum HF + bản lề cánh trên.
    assert_eq!(hw_qty(&x, "gia-bat-nh"), 1);
    assert_eq!(hw_qty(&x, "tay-nang-blum"), 1);
    assert!(hw_qty(&x, &s.hinge) >= 2);
    assert!(total(&x, &book) > 6_350_000, "giá vốn phải bao gồm giá bát (3.2M) + Blum HF (3.15M) + thùng cánh");

    // Cảnh báo kỹ thuật khi khoang quá hẹp hoặc quá nông.
    let x_narrow = explode(&s, 450, 350, 800, &book);
    assert!(x_narrow.warnings.iter().any(|w| w.contains("ngoài khổ phụ kiện chuẩn")), "{:?}", x_narrow.warnings);
    let x_shallow = explode(&s, 800, 240, 800, &book);
    assert!(x_shallow.warnings.iter().any(|w| w.contains("quá nông")), "{:?}", x_shallow.warnings);
}

/// Đủ 5 chế độ khoang giá bát 2 tầng: ánh xạ phụ kiện, 3D scene motion, uses_in và mô tả báo giá.
#[test]
fn dish_rack_variants_bom_and_scene() {
    let book = seed::library().book;
    let base = spec("bep-tren");
    let cases = [
        (DishRack::PullDownBlumHf, "gia-bat-nh", Some("tay-nang-blum"), true, true),
        (DishRack::PullDownBlumHk, "gia-bat-nh", Some("tay-nang-blum-hk"), false, true),
        (DishRack::PullDownPiston, "gia-bat-nh", Some("tay-nang"), false, true),
        (DishRack::PullDownSwing, "gia-bat-nh", None, false, true),
        (DishRack::FixedBlumHf, "gia-bat", Some("tay-nang-blum"), true, false),
    ];
    for (dr, want_rack, want_lift, expect_bifold, expect_pulldown) in cases {
        let s = Spec {
            cabins: vec![Cabin { dish: dr, ..Cabin::default() }],
            ..base.clone()
        };
        let x = explode(&s, 800, 350, 800, &book);
        let r = drill(&x, &book);
        sound(&x, &r, &book, dr.code());
        assert_eq!(hw_qty(&x, want_rack), 1, "{}", dr.code());
        assert!(s.uses_in(want_rack, &book), "uses_in thiếu {want_rack} cho {}", dr.code());
        if let Some(lid) = want_lift {
            assert_eq!(hw_qty(&x, lid), 1, "{}", dr.code());
            assert!(s.uses_in(lid, &book), "uses_in thiếu {lid} cho {}", dr.code());
        }
        let prims = baogia::scene::shapes(&x, &s, (800, 350, 800), false, true, &book);
        assert_eq!(prims.iter().any(|p| p.v.is_some_and(|v| v[0] == 6)), expect_bifold, "{}", dr.code());
        assert_eq!(prims.iter().any(|p| p.v.is_some_and(|v| v[0] == 7)), expect_pulldown, "{}", dr.code());
        let desc = baogia::edit::describe(&s, &book);
        assert!(desc.contains("giá bát"), "{}: {desc}", dr.code());
    }
}

/// Nâng cấp thư viện từ bản 11 lên 12 tự bổ sung tay nâng Blum và mẫu tủ giá bát 2 tầng mà không đụng giá đã sửa.
#[test]
fn library_twelve_upgrade_adds_blum_and_dish_cabinet() {
    let mut l = seed::library();
    l.book.hardware.retain(|h| !["tay-nang-blum", "tay-nang-blum-hk"].contains(&h.id.as_str()));
    l.products.retain(|p| p.id != "cab-gia-bat-blum");
    let custom_price = 999_000;
    l.book.hardware.iter_mut().find(|h| h.id == "gia-bat-nh").unwrap().price = custom_price;
    seed::upgrade(&mut l, 11);
    assert!(l.book.hw("tay-nang-blum").is_some());
    assert!(l.book.hw("tay-nang-blum-hk").is_some());
    assert!(l.products.iter().any(|p| p.id == "cab-gia-bat-blum"));
    assert_eq!(l.book.hw("gia-bat-nh").unwrap().price, custom_price, "giá xưởng đã sửa phải được giữ nguyên");
}


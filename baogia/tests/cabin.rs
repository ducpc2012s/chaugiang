//! Tủ chia khoang và ghép góc: mọi tấm phải nằm đúng chỗ, không tấm nào xuyên tấm nào.
use baogia::{cabin::*, calc::*, design::*, model::*, seed};

fn zone(kind: ZoneKind, h: i64, n: i64) -> Zone {
    Zone { kind, h, n, ..Zone::default() }
}
fn spec(id: &str) -> Spec {
    seed::library().products.into_iter().find(|p| p.id == id).unwrap().spec
}

/// Hai khối cắt nhau quá 1 mm ở cả ba chiều (bỏ qua đồ chỉ để nhìn).
fn clashes(x: &Exploded) -> Vec<String> {
    let solid: Vec<&Placed> = x.placed.iter().filter(|p| !p.board.is_empty()).collect();
    let mut out = vec![];
    for (i, a) in solid.iter().enumerate() {
        for b in &solid[i + 1..] {
            if (0..3).all(|k| (a.o[k] + a.d[k]).min(b.o[k] + b.d[k]) - a.o[k].max(b.o[k]) > 1) {
                out.push(format!("{:?} {:?} × {:?} {:?}", a.o, a.d, b.o, b.d));
            }
        }
    }
    out
}

fn full(ends: [End; 2]) -> Spec {
    use ZoneKind::*;
    let c = |w, zones| Cabin { w, zones, ..Cabin::default() };
    Spec {
        ends,
        cabins: vec![
            c(0, vec![Zone { shelves: 1, inner: 1, ..zone(Door, 0, 0) }]),
            c(600, vec![zone(Drawer, 160, 1), zone(Drawer, 0, 2)]),
            c(600, vec![zone(Device, 300, 0), Zone { shelves: 1, ..zone(Open, 0, 0) }]),
            Cabin { w: 600, void: true, ..Cabin::default() },
            c(0, vec![zone(Drawer, 200, 1), zone(Fixed, 150, 0), Zone { shelves: 1, ..zone(Lift, 0, 0) }]),
        ],
        ..spec("bep-duoi")
    }
}

#[test]
fn every_board_has_its_own_place() {
    let book = seed::library().book;
    let e = |blind, filler, butt| End { blind, filler, butt, ..End::default() };
    for ends in [[End::default(); 2], [e(600, 50, false), End::default()], [End::default(), e(600, 50, false)], [e(0, 50, true), e(600, 50, false)], [e(0, 50, true), e(0, 30, false)]] {
        for (s, h) in [(full(ends), 810), (full(ends), 2700), (Spec { ends, ..spec("bep-duoi") }, 810), (Spec { ends, ..spec("tu-ao-khoang") }, 2400), (Spec { ends, ..spec("tu-ao") }, 2700)] {
            let x = explode(&s, 4200, 600, h, &book);
            assert_eq!(clashes(&x), Vec::<String>::new(), "{ends:?} cao {h}");
            // Mặt trước phủ kín chiều dài: tấm mặt, nẹp và góc khuất không thò ra ngoài.
            for p in x.placed.iter().filter(|p| p.role == Role::Front && p.d[1] > p.o[1].min(1)) {
                assert!(p.o[0] >= 0 && p.o[0] + p.d[0] <= 4200, "{p:?}");
            }
        }
    }
}

#[test]
fn cabins_share_the_width() {
    assert_eq!(fit_sizes(3000, &[0, 600, 0], 100), (vec![1200, 600, 1200], false));
    // Mọi khoang đã đặt số đo: khoang rộng nhất nhận phần chênh.
    assert_eq!(fit_sizes(2100, &[600, 800, 600], 100), (vec![600, 900, 600], false));
    // Quá chật thì thu nhỏ theo tỉ lệ, tổng vẫn đúng.
    let (v, tight) = fit_sizes(1000, &[900, 900, 0], 100);
    assert!(tight && v.iter().sum::<i64>() == 1000 && v.iter().all(|x| *x > 0));
}

#[test]
fn corner_run_keeps_doors_clear_of_the_other_run() {
    let s = Spec { ends: [End { blind: 600, filler: 50, butt: false, ..End::default() }, End::default()], ..spec("bep-duoi") };
    let l = layout(&s, 3000, 810);
    // Khoang góc: thùng 600 + 50 + 450, chỉ làm cánh ở 450 mm lấy được đồ; phần còn lại chia đều.
    assert_eq!((l.bays[0].bx, l.bays[0].bw, l.bays[0].x, l.bays[0].w), (0, 1100, 650, 450));
    assert_eq!(l.bays[0].tiers[0][0].zone.kind, ZoneKind::Door);
    assert_eq!(l.bays.iter().map(|b| b.bw).sum::<i64>(), 3000);
    assert_eq!(l.bays[1].tiers[0][0].zone.kind, ZoneKind::Drawer);
    let x = explode(&s, 3000, 600, 810, &seed::library().book);
    let fronts: Vec<_> = x.placed.iter().filter(|p| p.role == Role::Front).collect();
    assert!(fronts.iter().all(|p| p.o[0] >= 600));
    let part = |n: &str| x.parts.iter().filter(|p| p.name == n).map(|p| (p.l, p.w, p.qty)).collect::<Vec<_>>();
    assert_eq!((part("Mặt góc khuất"), part("Nẹp bù")), (vec![(710, 600, 1)], vec![(710, 50, 1)]));
    // Quá ngắn thì nói rõ, không ra số bậy.
    let x = explode(&s, 700, 600, 810, &seed::library().book);
    assert!(x.warnings.iter().any(|w| w.contains("góc khuất")), "{:?}", x.warnings);
}

#[test]
fn custom_cabins_count_their_hardware() {
    let lib = seed::library();
    let x = explode(&full([End::default(); 2]), 4200, 600, 810, &lib.book);
    let hw = |id: &str| x.hardware.iter().find(|h| h.0 == id).map_or(0, |h| h.1);
    // 1 ngăn kéo âm + 3 ngăn kéo + 1 ngăn kéo; khoang trống không có chân; hai khoang rộng 1.200 làm hai cánh, cánh nâng một tấm.
    assert_eq!((hw("ray-bi"), hw(LIFT), hw("chan")), (5, 1, 16));
    assert_eq!(hw("bl-pt"), 2 * 2 + hinges_for(1197));
    assert_eq!(x.parts.iter().filter(|p| p.name == "Mặt giả").count(), 1);
    // Tủ áo chia khoang: suốt đếm theo ô, không theo số khai chung.
    let x = explode(&spec("tu-ao-khoang"), 2400, 600, 2400, &lib.book);
    assert_eq!(x.hardware.iter().find(|h| h.0 == ROD).unwrap().1, 2);
    // Cánh kính riêng của một ô vào đúng loại ván.
    let x = explode(&spec("cab-kinh"), 800, 350, 800, &lib.book);
    assert!(x.parts.iter().filter(|p| p.name == "Cánh tủ").all(|p| p.board == "kinh"));
    for p in lib.products.iter().filter(|p| p.group.starts_with("Cabin") || p.id == "tu-ao-khoang") {
        let x = explode(&p.spec, p.w, p.d, p.h, &lib.book);
        assert!(x.warnings.is_empty() && clashes(&x).is_empty(), "{}: {:?} {:?}", p.id, x.warnings, clashes(&x));
    }
}

#[test]
fn doors_blocked_by_another_run_are_reported() {
    let lib = seed::library();
    let p = lib.products.iter().find(|p| p.id == "bep-duoi").unwrap();
    let mut d = Design::default();
    d.rooms.push(sample(&lib).rooms[0].clone());
    let run = |id, x, y, rot, w| Object { id, kind: PRODUCT.into(), x, y, rot, w, d: 600, h: 810, product: Some(Box::new(p.clone())), ..Object::default() };
    // Dãy 1 dọc tường trên, vào tận góc trái trên; dãy 2 dọc tường trái, đâm vào mặt trước dãy 1.
    d.objects = vec![run(1, 1500.0, 300.0, 0.0, 3000), run(2, 300.0, 1500.0, 270.0, 1800)];
    let texts = |d: &Design| warnings(d).into_iter().filter(|w| w.text.contains("mở vướng")).count();
    assert_eq!(texts(&d), 2);
    d.objects[0].spec = Some(Spec { ends: [End { blind: 600, filler: 50, butt: false, ..End::default() }, End::default()], ..p.spec.clone() });
    assert_eq!(texts(&d), 1);
    d.objects[1].spec = Some(Spec { ends: [End::default(), End { blind: 0, filler: 50, butt: true, ..End::default() }], ..p.spec.clone() });
    assert_eq!(texts(&d), 0);
}

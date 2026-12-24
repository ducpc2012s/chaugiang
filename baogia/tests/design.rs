//! Kiểm chứng phần thiết kế: số đo khép kín, khối lượng phòng, và việc chuyển sang báo giá.

use baogia::{calc::*, design::*, model::*, seed};
use rust_decimal_macros::dec;

fn steps(v: &[(i64, i64)]) -> Vec<Step> {
    v.iter().map(|&(len, dir)| Step { len, dir }).collect()
}

fn room(id: u32, name: &str, x: i64, y: i64, w: i64, l: i64) -> Room {
    Room { id, name: name.into(), pts: vec![[x, y], [x + w, y], [x + w, y + l], [x, y + l]], h: 2700, thick: 100, wall: "#ffffff".into(), ..Room::default() }
}

fn object(id: u32, lib: &Library, pid: &str, x: f64, y: f64, rot: f64) -> Object {
    let p = lib.products.iter().find(|p| p.id == pid).unwrap();
    Object { id, kind: PRODUCT.into(), x, y, rot, z: p.elev, w: p.w, d: p.d, h: p.h, product: Some(Box::new(p.clone())), stone: p.spec.top_rails, ..Object::default() }
}

#[test]
fn survey_error_is_spread_and_reported() {
    // 3650 × 2800, tường đối diện đo lệch 12 mm ngang và 7 mm dọc.
    let c = close(&steps(&[(3650, 0), (2800, 90), (3638, 180), (2793, 270)])).unwrap();
    assert_eq!((c.dx, c.dy), (12, 7));
    // Chia đều theo chiều dài: 3650−6, 3638+6 → cả hai 3644; 2800−3, 2793+4 → 2797.
    assert_eq!(c.pts, [[0, 0], [3644, 0], [3644, 2797], [0, 2797]]);
    assert_eq!(c.lens, [3644, 2797, 3644, 2797]);
    // Đo khớp thì không được đổi một mm nào.
    let c = close(&steps(&[(5000, 0), (3000, 90), (2000, 180), (1000, 90), (3000, 180), (4000, 270)])).unwrap();
    assert_eq!((c.dx, c.dy, c.pts.len()), (0, 0, 6));
    assert_eq!(c.lens, [5000, 3000, 2000, 1000, 3000, 4000]);
    // Lệch lớn phải bị từ chối, không tự "sửa" thành số khác.
    let e = close(&steps(&[(3650, 0), (2800, 90), (3150, 180), (2800, 270)])).unwrap_err();
    assert!(e.contains("500 mm"), "{e}");
    assert!(close(&steps(&[(3000, 0), (3000, 180), (3000, 0)])).is_err());
}

#[test]
fn room_quantities() {
    let mut a = room(1, "A", 0, 0, 4000, 3000);
    a.openings = vec![
        Opening { id: 2, kind: OpeningKind::Door, wall: 1, at: 500, w: 900, h: 2100, sill: 0, flip: false, out: false },
        Opening { id: 3, kind: OpeningKind::Window, wall: 0, at: 1000, w: 1500, h: 1400, sill: 900, flip: false, out: false },
    ];
    let b = room(4, "B", 4100, 0, 3000, 3000);
    let s = room_size(&[a.clone(), b.clone()], 0);
    assert_eq!((s.area, s.perimeter), (dec!(12.00), dec!(14.00)));
    assert_eq!(s.skirt, dec!(13.10)); // 14 − 0,9
    assert_eq!(s.wall, dec!(33.81)); // 14 × 2,7 − 0,9×2,1 − 1,5×1,4
    // Cửa giữa hai phòng khai ở phòng A cũng là cửa của phòng B.
    let s = room_size(&[a, b], 1);
    assert_eq!(s.skirt, dec!(11.10));
    assert_eq!(s.wall, dec!(30.51)); // 12 × 2,7 − 1,89
    // Phòng chữ L: 5×4 trừ góc 2×1
    let l = Room { pts: vec![[0, 0], [5000, 0], [5000, 3000], [3000, 3000], [3000, 4000], [0, 4000]], h: 2700, ..Room::default() };
    assert_eq!(room_size(&[l], 0).area, dec!(18.00));
}

#[test]
fn placed_furniture_becomes_quote_lines() {
    let lib = seed::library();
    let mut d = Design { name: "CH 12A08".into(), rooms: vec![room(1, "Bếp", 0, 0, 6000, 3000), room(2, "Ngủ", 0, 3100, 4000, 3500)], ..Design::default() };
    d.rooms[1].finish = Finish { floor: true, skirt: true, ..Finish::default() };
    let mut under = object(10, &lib, "bep-duoi", 1500.0, 300.0, 0.0);
    under.w = 2400;
    under.x = 1200.0;
    d.objects = vec![
        under,
        object(11, &lib, "tab", 300.0, 3300.0, 0.0),
        object(12, &lib, "tab", 2700.0, 3300.0, 0.0),
        object(13, &lib, "giuong-18", 1500.0, 4125.0, 0.0),
    ];
    let g = items(&d, &lib);
    assert_eq!(g.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Bếp", "Ngủ"]);
    let bep = &g[0].items;
    assert_eq!((bep[0].name.as_str(), bep[0].w, bep[0].price_mode), ("Tủ bếp dưới", 2400, PriceMode::List));
    // Mặt đá tự cộng theo tủ bếp dưới: 2,4 md × 3.200.000
    assert_eq!(calc_item(&bep[1], &lib.book).amount, 7_680_000);
    let ngu = &g[1].items;
    assert_eq!((ngu[0].name.as_str(), ngu[0].count), ("Tab đầu giường", 2)); // hai chiếc giống nhau gộp một dòng
    assert_eq!(ngu[2].qty, Some(dec!(14.00)));
    assert_eq!(ngu[3].qty, Some(dec!(15.00)));
    assert_eq!(warnings(&d), []);
}

#[test]
fn list_price_is_dropped_when_it_no_longer_applies() {
    let lib = seed::library();
    let mut o = object(1, &lib, "giuong", 0.0, 0.0, 0.0);
    assert_eq!(item_of(&o, &lib).unwrap().price_mode, PriceMode::List);
    o.w = 1840; // giường bán theo cái: rộng hơn mẫu thì không thể giữ giá cũ
    assert_eq!(item_of(&o, &lib).unwrap().price_mode, PriceMode::Cost);
    let mut o = object(1, &lib, "tu-ao", 0.0, 0.0, 0.0);
    o.w = 2600; // tủ áo bán theo m²: đổi cỡ vẫn đúng giá niêm yết
    assert_eq!(item_of(&o, &lib).unwrap().price_mode, PriceMode::List);
    let mut s = o.product.as_ref().unwrap().spec.clone();
    (s.front, s.front_edge) = ("acr18".into(), "acr".into());
    o.spec = Some(s);
    let i = item_of(&o, &lib).unwrap();
    assert_eq!(i.price_mode, PriceMode::Cost);
    assert!(i.desc.contains("Acrylic"), "{}", i.desc);
}

fn quote(d: &Design, lib: &Library) -> Quote {
    let mut q = preview(d, lib, &seed::settings());
    q.sections.clear();
    q.design = None;
    q
}

/// Cập nhật từ thiết kế không được ghi đè phần đã sửa tay trên báo giá.
#[test]
fn updating_keeps_manual_edits() {
    let lib = seed::library();
    let mut d = Design { rooms: vec![room(1, "Ngủ", 0, 0, 5000, 4000)], ..Design::default() };
    d.objects = vec![object(10, &lib, "tu-ao", 1000.0, 300.0, 0.0), object(11, &lib, "ke-tv", 1000.0, 3800.0, 180.0), object(12, &lib, "tab", 4000.0, 200.0, 0.0)];
    let mut q = quote(&d, &lib);
    assert_eq!(apply(&d, &lib, &mut q).unwrap(), Changes { added: 3, updated: 0, removed: 0 });
    assert_eq!(apply(&d, &lib, &mut q).unwrap(), Changes::default(), "chưa đổi gì thì không được báo có thay đổi");

    let tu = q.sections[0].items[0].id;
    let set = |q: &mut Quote, k: &str, v: &str| baogia::edit::set_quote(q, k, v).unwrap();
    set(&mut q, &format!("item.{tu}.name"), "Tủ áo chị Hoà");
    set(&mut q, &format!("item.{tu}.unit_price"), "2.450.000");
    let mut l = lib.clone();
    let sec = q.sections[0].id;
    baogia::edit::act_quote(&mut q, &mut l, &format!("add:{sec}:van-chuyen")).unwrap();

    // Thiết kế: kéo tủ dài 2,4 m, bỏ kệ tivi, thêm tab. Bảng giá cũng vừa tăng.
    d.objects[0].w = 2400;
    d.objects.remove(1);
    d.objects.push(object(20, &lib, "tab", 4500.0, 200.0, 0.0));
    l.products.iter_mut().for_each(|p| p.price *= 2);
    assert_eq!(apply(&d, &l, &mut q).unwrap(), Changes { added: 0, updated: 2, removed: 1 });
    let rows: Vec<(&str, i64, i64, i64)> = q.items().map(|i| (i.name.as_str(), i.w, i.count, i.unit_price)).collect();
    assert_eq!(rows, [("Tủ áo chị Hoà", 2400, 1, 2_450_000), ("Tab đầu giường", 450, 2, 0), ("Vận chuyển, bốc xếp", 0, 1, 1_500_000)]);
}

#[test]
fn collisions_are_found() {
    let lib = seed::library();
    let mut r = room(1, "P", 0, 0, 4000, 3000);
    r.openings = vec![Opening { id: 2, kind: OpeningKind::Door, wall: 3, at: 300, w: 900, h: 2100, sill: 0, flip: false, out: false }];
    let mut d = Design { rooms: vec![r], ..Design::default() };
    let text = |d: &Design| warnings(d).into_iter().map(|w| w.text).collect::<Vec<_>>().join(" | ");
    d.objects = vec![object(10, &lib, "tu-ao", 1000.0, 300.0, 0.0)]; // 2000×600 sát tường trên
    assert_eq!(text(&d), "");
    d.objects.push(object(11, &lib, "tu-ao", 2500.0, 300.0, 0.0));
    assert!(text(&d).contains("chồng lên"));
    d.objects[1].x = 3000.0; // vừa khít cạnh nhau và chạm tường phải
    assert_eq!(text(&d), "");
    d.objects[1].x = 3040.0;
    assert!(text(&d).contains("xuyên tường 40 mm"), "{}", text(&d));
    d.objects[1] = object(11, &lib, "tu-giay", 175.0, 2200.0, 270.0); // cửa ở tường trái, đo từ góc dưới lên
    assert!(text(&d).contains("chắn lối cửa đi"), "{}", text(&d));
    d.objects.truncate(1);
    d.objects[0].h = 2750;
    assert!(text(&d).contains("cao hơn trần 50 mm"));
}

#[test]
fn sample_apartment_is_clean() {
    let lib = seed::library();
    let mut d = sample(&lib);
    check(&mut d).unwrap();
    assert_eq!(warnings(&d), []);
    let q = preview(&d, &lib, &seed::settings());
    let c = calc_quote(&q);
    assert_eq!(c.without_cost, 0);
    for i in q.items() {
        println!("{:<28} {:>5}×{:<4}×{:<5} SL {} KL {:>6} {:>12} {:?}", i.name, i.w, i.d, i.h, i.count, c.items[&i.id].qty, c.items[&i.id].amount, c.items[&i.id].warnings);
    }
    println!("Cộng {}", c.subtotal);
}

/// Mọi mẫu trong thư viện dựng được ở cỡ rất nhỏ và rất lớn, không khối nào văng ra xa.
#[test]
fn library_shapes_stay_inside_their_size() {
    for e in baogia::scene::DECOR {
        for k in [50, 100, 200] {
            let [w, d, h] = e.size.map(|v| (v * k / 100).max(12));
            let p = baogia::scene::decor_prims(e.kind, (w, d, h));
            assert!(!p.is_empty());
            for q in p {
                let slack = 180; // vòi bồn tắm cao hơn thành bồn
                let max = [w, h, d];
                for a in 0..3 {
                    assert!(q.o[a] >= -slack && q.o[a] + q.d[a] <= max[a] + slack, "{} {k}% {q:?} ngoài {max:?}", e.kind);
                }
            }
        }
    }
}

/// Hai tủ cùng loại ván nhưng khác màu cánh: không thể cắt chung một tấm.
#[test]
fn different_colours_are_cut_from_different_sheets() {
    let lib = seed::library();
    let mut d = Design { rooms: vec![room(1, "P", 0, 0, 8000, 4000)], ..Design::default() };
    for (id, x, color) in [(2, 1100.0, "soi"), (3, 4100.0, "oc-cho")] {
        d.objects.push(Object { color: color.into(), color2: "trang".into(), ..object(id, &lib, "tu-ao", x, 300.0, 0.0) });
    }
    let plan = |d: &Design| {
        let q = preview(d, &lib, &seed::settings());
        baogia::production::plan(&q, &calc_quote(&q))
    };
    let front = |p: &baogia::production::Production| p.boards.iter().filter(|b| b.board.id == "mdf17v").map(|b| (b.title(), b.sheets(), b.area_mm2)).collect::<Vec<_>>();
    let two = front(&plan(&d));
    assert_eq!(two.len(), 2, "{two:?}");
    assert!(two.iter().any(|b| b.0.ends_with("vân sồi sáng")) && two.iter().any(|b| b.0.ends_with("vân óc chó")));
    d.objects[1].color = "soi".into();
    let one = front(&plan(&d));
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].2, two.iter().map(|b| b.2).sum::<i64>());
    assert!(one[0].1 <= two.iter().map(|b| b.1).sum());
}

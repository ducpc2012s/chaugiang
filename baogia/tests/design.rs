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
        Opening { id: 2, kind: OpeningKind::Door, wall: 1, at: 500, w: 900, h: 2100, sill: 0, flip: false, out: false, leaves: 0, color: String::new() },
        Opening { id: 3, kind: OpeningKind::Window, wall: 0, at: 1000, w: 1500, h: 1400, sill: 900, flip: false, out: false, leaves: 0, color: String::new() },
    ];
    let b = room(4, "B", 4100, 0, 3000, 3000);
    let s = room_size(&[a.clone(), b.clone()], &[], 0);
    assert_eq!((s.area, s.perimeter), (dec!(12.00), dec!(14.00)));
    assert_eq!(s.skirt, dec!(13.10)); // 14 − 0,9
    assert_eq!(s.wall, dec!(33.81)); // 14 × 2,7 − 0,9×2,1 − 1,5×1,4
    // Cửa giữa hai phòng khai ở phòng A cũng là cửa của phòng B.
    let s = room_size(&[a, b], &[], 1);
    assert_eq!(s.skirt, dec!(11.10));
    assert_eq!(s.wall, dec!(30.51)); // 12 × 2,7 − 1,89
    // Phòng chữ L: 5×4 trừ góc 2×1
    let l = Room { pts: vec![[0, 0], [5000, 0], [5000, 3000], [3000, 3000], [3000, 4000], [0, 4000]], h: 2700, ..Room::default() };
    assert_eq!(room_size(&[l], &[], 0).area, dec!(18.00));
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
    r.openings = vec![Opening { id: 2, kind: OpeningKind::Door, wall: 3, at: 300, w: 900, h: 2100, sill: 0, flip: false, out: false, leaves: 0, color: String::new() }];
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
    assert!(two.iter().any(|b| b.0.contains("MS 388 EV")) && two.iter().any(|b| b.0.contains("MS 440 NWG")), "{two:?}");
    d.objects[1].color = "soi".into();
    let one = front(&plan(&d));
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].2, two.iter().map(|b| b.2).sum::<i64>());
    assert!(one[0].1 <= two.iter().map(|b| b.1).sum());
}

/// Phòng trong phòng: phòng ngoài trừ cả tường bao phòng con, sơn và len chân tường tính thêm mặt ngoài của nó.
#[test]
fn nested_room_is_taken_out() {
    let outer = room(1, "Phòng khách", 0, 0, 6000, 5000);
    let mut wc = room(2, "WC", 2000, 1500, 1500, 1000);
    wc.openings = vec![Opening { id: 3, kind: OpeningKind::Door, wall: 0, at: 300, w: 800, h: 2100, sill: 0, flip: false, out: false, leaves: 0, color: String::new() }];
    let rooms = [outer.clone(), wc];
    let s = room_size(&rooms, &[], 0);
    // 30 − 1,7 × 1,2 = 27,96. Tường: 22 × 2,7 + 5,8 × 2,7 − 0,8 × 2,1.
    assert_eq!((s.area, s.perimeter, s.ceiling), (dec!(27.96), dec!(22.00), dec!(27.96)));
    assert_eq!((s.wall, s.skirt), (dec!(73.38), dec!(27.00)));
    let s = room_size(&rooms, &[], 1);
    assert_eq!((s.area, s.wall, s.skirt), (dec!(1.50), dec!(11.82), dec!(4.20)));
    // Phòng con nằm sát góc, chung hai mặt tường: 1,6 × 1,1 bị chiếm, tường ngoài mất 2,7 m, thêm 2,7 m.
    let rooms = [outer.clone(), room(2, "WC", 0, 0, 1500, 1000)];
    let s = room_size(&rooms, &[], 0);
    assert_eq!((s.area, s.skirt, s.wall), (dec!(28.24), dec!(22.00), dec!(59.40)));
    // Đồ đặt trong phòng con thuộc phòng con, và không bị báo xuyên tường.
    let lib = seed::library();
    let d = Design { rooms: rooms.to_vec(), objects: vec![object(9, &lib, "tab", 300.0, 200.0, 0.0)], ..Design::default() };
    let g = items(&d, &lib);
    assert_eq!((g.len(), g[0].name.as_str(), g[0].items.len()), (1, "WC", 1));
    assert_eq!(warnings(&d), []);
    // Hai phòng đè lên nhau mà không lồng nhau thì phải báo.
    let d = Design { rooms: vec![outer, room(2, "Bếp", 5000, 0, 3000, 3000)], ..Design::default() };
    assert!(text(&d).contains("chồng lên nhau"));
}

/// Tường tự do: không cần khép kín, vẫn trừ sàn, cộng sơn hai mặt; nối góc không tính trùng.
#[test]
fn free_walls_are_measured() {
    let r = [room(1, "Phòng khách", 0, 0, 6000, 5000)];
    let wall = |id, a, b, h| FreeWall { id, a, b, h, thick: 100, arc: 0, wall: "#ffffff".into(), openings: vec![] };
    // Vách cao tới trần dài 2 m đứng giữa phòng.
    let mut w = vec![wall(5, [2000, 2500], [4000, 2500], 2700)];
    let s = room_size(&r, &w, 0);
    assert_eq!((s.area, s.skirt, s.wall), (dec!(29.80), dec!(26.20), dec!(70.74))); // 22 + 2×2 + 2×0,1 = 26,2 m
    // Cửa trên vách trừ ở cả hai mặt.
    w[0].openings = vec![Opening { id: 6, kind: OpeningKind::Door, wall: 0, at: 500, w: 900, h: 2100, sill: 0, flip: false, out: false, leaves: 0, color: String::new() }];
    let s = room_size(&r, &w, 0);
    assert_eq!((s.skirt, s.wall), (dec!(24.40), dec!(66.96))); // −1,8 m; −2 × 1,89 m²
    // Góc chữ L: tim tường 2 m + 1 m, dày 100 → chân tường 2,05×0,1 + 1,05×0,1 − 0,01 = 0,30.
    let w = [wall(5, [2000, 2000], [4000, 2000], 2700), wall(6, [4000, 2000], [4000, 3000], 2700)];
    let s = room_size(&r, &w, 0);
    assert_eq!((s.area, s.skirt), (dec!(29.70), dec!(28.20))); // vòng quanh chữ L: 2,05 + 1,05 + 0,1 + 0,95 + 1,95 + 0,1
    // Tường lửng chỉ trừ sàn, không trừ trần.
    let s = room_size(&r, &[wall(5, [2000, 2500], [4000, 2500], 1200)], 0);
    assert_eq!((s.area, s.ceiling, s.wall), (dec!(29.80), dec!(30.00), dec!(64.44))); // 59,4 + 4,2 × 1,2
    // Tủ đè lên vách thì báo.
    let lib = seed::library();
    let d = Design { rooms: r.to_vec(), walls: vec![wall(5, [2000, 2500], [4000, 2500], 2700)], objects: vec![object(9, &lib, "tu-ao", 3000.0, 2500.0, 0.0)], ..Design::default() };
    assert!(text(&d).contains("tường"));
    let mut d = d;
    d.objects.clear();
    check(&mut d).unwrap();
    let old: Design = serde_json::from_str(r#"{"name":"cũ"}"#).unwrap(); // bản vẽ cũ chưa có trường này
    assert!(old.walls.is_empty());
}

/// Tường cong: đối chiếu với công thức hình tròn.
#[test]
fn curved_walls_are_measured() {
    // Phòng 4 × 3 m, tường phải vồng ra thành nửa hình tròn bán kính 1,5 m; đi xuống nên vồng sang phải bản vẽ là bên trái, độ vồng âm.
    let r = Room { arc: vec![0, -1500, 0, 0], ..room(1, "Khách", 0, 0, 4000, 3000) };
    let s = room_size(std::slice::from_ref(&r), &[], 0);
    // 12 + π·1,5²/2 = 15,534; chu vi 4 + 4 + 3 + π·1,5 = 15,712.
    assert_eq!((s.area, s.ceiling, s.perimeter, s.skirt), (dec!(15.53), dec!(15.53), dec!(15.71), dec!(15.71)));
    assert_eq!(s.wall, dec!(42.42)); // 15,712 × 2,7
    // Lõm vào trong thì trừ đi đúng bấy nhiêu.
    let s = room_size(&[Room { arc: vec![0, 1500], ..r.clone() }], &[], 0);
    assert_eq!((s.area, s.perimeter), (dec!(8.47), dec!(15.71)));
    // Góc phần tư bán kính 2 m: vách tự do dày 100 trong phòng 6 × 5 m.
    let big = [room(1, "Khách", 0, 0, 6000, 5000)];
    let q = FreeWall { id: 5, a: [2000, 2000], b: [4000, 4000], h: 2700, thick: 100, arc: -586, wall: "#ffffff".into(), openings: vec![] };
    let s = room_size(&big, std::slice::from_ref(&q), 0);
    // Dây cung 2.828, tim π/2 × 2 = 3,142 m → chân tường 0,314 m²; hai mặt (1,95 + 2,05) × π/2 + hai đầu 0,2.
    assert_eq!((s.area, s.skirt), (dec!(29.69), dec!(28.48)));
    // Viền trần chạy theo tường cong: đối chiếu với giao của đường tròn và đường thẳng khi tường cong không tiếp tuyến với tường thẳng.
    let mut t = Room { arc: vec![0, -1000], ..r.clone() };
    t.ceil = Ceil { drop: 150, border: 400, led: true };
    let s = room_size(&[t.clone()], &[], 0);
    // Tâm cung cách tường 625, R = 1625 → viền có R 1225, nửa dây cung 1100.
    let half = (1100.0f64 / 1225.0).asin();
    let side = 4000.0 - 625.0 + 1225.0 * half.cos() - 400.0;
    let len = 2.0 * side + 2200.0 + 2.0 * half * 1225.0;
    assert!((s.led.to_string().parse::<f64>().unwrap() - len / 1000.0).abs() < 0.02, "{} {len}", s.led);
    let d = Design { rooms: vec![t], ..Design::default() };
    assert_eq!(warnings(&d), []);
    // Không nhận độ vồng quá mức, không nhận cửa trên tường cong.
    let door = Opening { id: 6, kind: OpeningKind::Door, wall: 1, at: 500, w: 900, h: 2100, sill: 0, flip: false, out: false, leaves: 0, color: String::new() };
    let ok = |r: Room| check(&mut Design { rooms: vec![r], ..Design::default() });
    assert!(ok(r.clone()).is_ok());
    assert!(ok(Room { arc: vec![0, 3100], ..r.clone() }).is_err());
    assert!(ok(Room { openings: vec![door.clone()], ..r.clone() }).is_err());
    assert!(ok(Room { arc: vec![], openings: vec![door], ..r }).is_ok());
}

/// Bề dày riêng từng tường: phòng ngoài trừ đúng chân tường của phòng con.
#[test]
fn each_wall_has_its_own_thickness() {
    let wc = Room { wt: vec![200, 0, 300], ..room(2, "WC", 2000, 1500, 1500, 1000) };
    let s = room_size(&[room(1, "Khách", 0, 0, 6000, 5000), wc.clone()], &[], 0);
    // Ngang 1,5 + 0,1 + 0,1; dọc 1,0 + 0,2 + 0,3 → 30 − 1,7 × 1,5.
    assert_eq!((s.area, s.skirt), (dec!(27.45), dec!(28.40)));
    assert!(check(&mut Design { rooms: vec![Room { wt: vec![10], ..wc }], ..Design::default() }).is_err());
}

/// Trần giật cấp: khối lượng khai triển tính tay, dòng báo giá đổi theo kiểu trần.
#[test]
fn stepped_ceiling() {
    let lib = seed::library();
    let mut r = Room { h: 2800, ..room(1, "Khách", 0, 0, 4000, 3000) };
    r.ceil = Ceil { drop: 150, border: 400, led: false };
    let s = room_size(&[r.clone()], &[], 0);
    // 12 + chu vi lòng trong (3,2 + 2,2) × 2 × 0,15; sơn tường tới mép viền 2,65.
    assert_eq!((s.ceiling, s.led, s.wall), (dec!(13.62), dec!(0), dec!(37.10)));
    r.ceil.led = true;
    let s = room_size(&[r.clone()], &[], 0);
    // Khe hắt 120: thành lùi còn 280 → (3,44 × 2,44 − 3,2 × 2,2) + 11,76 × 0,15 + 12.
    assert_eq!((s.ceiling, s.led), (dec!(15.12), dec!(10.80)));
    r.finish.ceiling = true;
    let mut d = Design { rooms: vec![r], ..Design::default() };
    let src = |d: &Design| items(d, &lib)[0].items.iter().flat_map(|i| i.src.clone()).collect::<Vec<_>>();
    assert_eq!(src(&d), ["r1.tray", "r1.led"]);
    // Tủ kịch trần cao hơn mép viền thì báo; tủ thấp hơn thì thôi.
    d.objects = vec![object(9, &lib, "tu-ao", 1300.0, 300.0, 0.0)];
    d.objects[0].h = 2750;
    assert!(text(&d).contains("viền trần giật cấp 100 mm"));
    d.objects[0].h = 2600;
    assert_eq!(warnings(&d), []);
    // Viền quá rộng: tính như trần phẳng và báo, không ra số sai.
    d.rooms[0].ceil.border = 1600;
    assert_eq!(room_size(&d.rooms, &[], 0).ceiling, dec!(12.00));
    assert!(text(&d).contains("quá nửa phòng"));
    d.rooms[0].ceil = Ceil::default();
    assert!(src(&d).contains(&"r1.ceiling".to_string()) && !src(&d).iter().any(|s| s == "r1.tray"));
}

/// Tủ góc: chân đế là chữ L nên tủ đứng trong phần khuyết không bị báo chồng; mặt đá tính theo hai cạnh.
#[test]
fn corner_cabinet_in_a_room() {
    let lib = seed::library();
    let mut d = Design { rooms: vec![room(1, "Bếp", 0, 0, 4000, 4000)], ..Design::default() };
    d.objects = vec![object(2, &lib, "bep-goc-duoi", 450.0, 450.0, 0.0), object(3, &lib, "bep-duoi", 1800.0, 300.0, 0.0)];
    d.objects[1].w = 1800;
    assert_eq!(warnings(&d), []);
    let stone: rust_decimal::Decimal = items(&d, &lib)[0].items.iter().filter(|i| i.src.iter().any(|s| s.contains("stone")) || i.name.contains("đá")).map(|i| calc_item(i, &lib.book).qty).sum();
    assert_eq!(stone, dec!(3.00)); // 0,9 + 0,9 − 0,6 + 1,8
    // Vật nhỏ trong phần khuyết của chữ L không chạm tủ.
    d.objects[1] = Object { w: 200, d: 200, h: 700, ..object(3, &lib, "tab", 780.0, 780.0, 0.0) };
    assert!(!text(&d).contains("chồng"), "{}", text(&d));
    d.objects[1].x = 500.0;
    d.objects[1].y = 500.0;
    assert_ne!(warnings(&d), []);
}

fn text(d: &Design) -> String {
    warnings(d).into_iter().map(|w| w.text + "\n").collect()
}

#[test]
fn door_leaves_and_color() {
    // Bản vẽ cũ chưa có số cánh và màu vẫn đọc được.
    let old: Opening = serde_json::from_str(r#"{"id":2,"kind":"di","wall":0,"at":500,"w":900,"h":2100,"sill":0}"#).unwrap();
    assert_eq!((old.leaves, old.color.as_str()), (0, ""));
    let with = |leaves, color: &str| {
        let mut r = room(1, "P", 0, 0, 4000, 3000);
        r.openings = vec![Opening { leaves, color: color.into(), ..old.clone() }];
        let mut d = Design { rooms: vec![r], next_id: 9, ..Design::default() };
        check(&mut d).map(|_| d.rooms[0].openings[0].clone())
    };
    assert_eq!(with(2, "trang").map(|o| (o.leaves, o.color)), Ok((2, "trang".into())));
    assert_eq!(with(0, "mau-la").unwrap().color, "", "màu không có trong bảng thì về mặc định");
    assert!(with(9, "").is_err());
}

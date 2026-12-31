use baogia::cabin::{Cabin, Zone, ZoneKind};
use baogia::calc;
use baogia::catalog;
use baogia::design::{self, Design, Object, Opening, OpeningKind, Room};
use baogia::edit;
use baogia::model::*;
use baogia::scene;
use baogia::seed;
use baogia::store::{self, Store};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

fn v12_default_colors() -> Vec<BoardColor> {
    let mut out = vec![
        BoardColor {
            id: "ac-388ev".into(), sku: "MS 388 EV".into(), name: "Sồi tự nhiên".into(),
            brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#c8a06c".into(),
            pattern: "go".into(), board: "mdf17v".into(), edge: "pvc1".into(),
            price: 740_000, edge_price: 3_000, grain: Some(true), ..BoardColor::default()
        },
        BoardColor {
            id: "ac-440rl".into(), sku: "MS 440 RL".into(), name: "Óc chó đậm".into(),
            brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#5a3c2b".into(),
            pattern: "go".into(), board: "mdf17v".into(), edge: "pvc1".into(),
            price: 760_000, edge_price: 3_000, grain: Some(true), ..BoardColor::default()
        },
        BoardColor {
            id: "ac-101sh".into(), sku: "MS 101 SH".into(), name: "Trắng sứ".into(),
            brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#f5f4f0".into(),
            pattern: String::new(), board: "mdf17t".into(), edge: "pvc1".into(),
            price: 640_000, edge_price: 2_500, grain: Some(false), ..BoardColor::default()
        },
        BoardColor {
            id: "ac-parc01".into(), sku: "PARC 01".into(), name: "Acrylic trắng bóng".into(),
            brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#f7f7f5".into(),
            pattern: String::new(), board: "acr18".into(), edge: "acr".into(),
            price: 2_050_000, edge_price: 9_500, grain: Some(false), ..BoardColor::default()
        },
        BoardColor {
            id: "ac-lk4451".into(), sku: "LK 4451 A".into(), name: "Laminate sồi sáng".into(),
            brand: "An Cường".into(), group: "Mã màu hãng".into(), hex: "#cfa978".into(),
            pattern: "goth".into(), board: "lam18".into(), edge: "lam".into(),
            price: 1_380_000, edge_price: 6_500, grain: Some(true), ..BoardColor::default()
        },
        BoardColor {
            id: "ml-202sh".into(), sku: "ML 202".into(), name: "Trắng ấm".into(),
            brand: "Minh Long".into(), group: "Mã màu hãng".into(), hex: "#ece6da".into(),
            pattern: String::new(), board: "mdf17t".into(), edge: "pvc1".into(),
            price: 610_000, edge_price: 2_500, grain: Some(false), ..BoardColor::default()
        },
    ];
    for &(id, name, hex, pattern, group) in scene::FINISHES {
        let wood = matches!(pattern, "go" | "goth");
        out.push(BoardColor {
            id: id.into(),
            name: name.into(),
            group: group.into(),
            hex: hex.into(),
            pattern: pattern.into(),
            grain: if wood { Some(true) } else { None },
            ..BoardColor::default()
        });
    }
    out
}

fn hex_encode_8(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(16);
    for &b in &bytes[..8] {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn make_cbtp(entries: &[([u8; 8], &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"CBTP");
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    let mut offset = (12 + entries.len() * 16) as u32;
    for (key, payload) in entries {
        buf.extend_from_slice(key);
        buf.extend_from_slice(&offset.to_le_bytes());
        buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        offset += payload.len() as u32;
    }
    for (_, payload) in entries {
        buf.extend_from_slice(payload);
    }
    buf
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("baogia-v13-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cbtp_pack_valid_invalid_and_corrupted_lookups() {
    let colors = catalog::builtin_colors();
    let mut solids = 0usize;
    let mut patterned = 0usize;
    let mut unique_tex: HashSet<&str> = HashSet::new();

    for c in colors {
        if c.tex.is_empty() {
            solids += 1;
            assert_eq!(c.tex_aspect, 0, "solid {} must have tex_aspect=0", c.id);
            assert!(catalog::texture(&c.tex).is_none());
        } else {
            patterned += 1;
            assert_eq!(c.tex.len(), 16, "bad tex len for {}", c.id);
            assert!(
                c.tex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
                "non lowercase hex tex for {}: {}",
                c.id,
                c.tex
            );
            assert!(
                c.tex_aspect == 1 || c.tex_aspect == 2,
                "invalid tex_aspect {} for {}",
                c.tex_aspect,
                c.id
            );
            if unique_tex.insert(c.tex.as_str()) {
                let bytes = catalog::texture(&c.tex)
                    .unwrap_or_else(|| panic!("missing texture {} for {}", c.tex, c.id));
                assert!(bytes.len() > 20, "tiny webp for {}", c.id);
                assert_eq!(&bytes[0..4], b"RIFF", "not RIFF for {}", c.id);
                assert_eq!(&bytes[8..12], b"WEBP", "not WEBP for {}", c.id);
                let digest = Sha256::digest(bytes);
                assert_eq!(hex_encode_8(&digest), c.tex, "SHA-256 mismatch for {}", c.id);
            }
        }
    }
    assert_eq!(solids, 833);
    assert_eq!(patterned, 2_410);
    assert_eq!(unique_tex.len(), 2_160);

    // Reject invalid keys cleanly.
    for bad in [
        "",
        "8b58d7596b88c63",          // 15 chars
        "8b58d7596b88c6310",        // 17 chars
        "8B58D7596B88C631",         // uppercase
        "8b58d7596b88c631.webp",    // extension
        "../textures.pack",         // traversal
        "0000000000000000",         // valid hex, absent
        "8b58d7596b88c63g",         // non-hex
        " 8b58d7596b88c631",        // leading space
        "8b58d7596b88c63đ",         // non-ASCII
    ] {
        assert!(catalog::texture(bad).is_none(), "expected None for invalid key {bad:?}");
    }

    // Synthetic valid 2-entry CBTP pack.
    let k1 = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef];
    let k2 = [0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32, 0x10];
    let p1 = b"RIFF\x10\0\0\0WEBPVP8 payload1";
    let p2 = b"RIFF\x12\0\0\0WEBPVP8 payload2!!";
    let pack = make_cbtp(&[(k1, p1), (k2, p2)]);
    assert_eq!(catalog::texture_from_pack(&pack, "0123456789abcdef"), Some(&p1[..]));
    assert_eq!(catalog::texture_from_pack(&pack, "fedcba9876543210"), Some(&p2[..]));
    assert_eq!(catalog::texture_from_pack(&pack, "0123456789abcdee"), None);

    // Corrupted / adversarial CBTP buffers must return None without panicking.
    assert_eq!(catalog::texture_from_pack(&[], "0123456789abcdef"), None);
    assert_eq!(catalog::texture_from_pack(b"CBTP\x01\0", "0123456789abcdef"), None);

    let mut bad_magic = pack.clone();
    bad_magic[0..4].copy_from_slice(b"XXXX");
    assert_eq!(catalog::texture_from_pack(&bad_magic, "0123456789abcdef"), None);

    let mut bad_ver = pack.clone();
    bad_ver[4..8].copy_from_slice(&2u32.to_le_bytes());
    assert_eq!(catalog::texture_from_pack(&bad_ver, "0123456789abcdef"), None);

    let empty_pack = make_cbtp(&[]);
    assert_eq!(catalog::texture_from_pack(&empty_pack, "0123456789abcdef"), None);

    // Count overflow / truncated table.
    let mut overflow_count = Vec::new();
    overflow_count.extend_from_slice(b"CBTP");
    overflow_count.extend_from_slice(&1u32.to_le_bytes());
    overflow_count.extend_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(catalog::texture_from_pack(&overflow_count, "0123456789abcdef"), None);

    let trunc_table = &pack[..12 + 16]; // declares 2 entries, only 1 fits
    assert_eq!(catalog::texture_from_pack(trunc_table, "0123456789abcdef"), None);

    // Offset pointing back into header/table.
    let mut bad_off_low = pack.clone();
    bad_off_low[12 + 8..12 + 12].copy_from_slice(&4u32.to_le_bytes());
    assert_eq!(catalog::texture_from_pack(&bad_off_low, "0123456789abcdef"), None);

    // Zero payload length.
    let mut zero_len = pack.clone();
    zero_len[12 + 12..12 + 16].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(catalog::texture_from_pack(&zero_len, "0123456789abcdef"), None);

    // Offset + len beyond EOF and u32::MAX overflow.
    let mut oob = pack.clone();
    oob[12 + 8..12 + 12].copy_from_slice(&(pack.len() as u32).to_le_bytes());
    assert_eq!(catalog::texture_from_pack(&oob, "0123456789abcdef"), None);

    let mut add_overflow = pack.clone();
    add_overflow[12 + 8..12 + 12].copy_from_slice(&u32::MAX.to_le_bytes());
    add_overflow[12 + 12..12 + 16].copy_from_slice(&10u32.to_le_bytes());
    assert_eq!(catalog::texture_from_pack(&add_overflow, "0123456789abcdef"), None);
}

#[test]
fn catalog_counts_featured_skus_aliases_and_fold_vi() {
    let builtin = catalog::builtin_colors();
    let cloned = catalog::default_colors();
    assert_eq!(builtin.len(), 3_243);
    assert_eq!(cloned.len(), 3_243);
    assert_eq!(cloned.as_slice(), builtin);

    let mut brands: HashMap<&str, usize> = HashMap::new();
    let mut surfaces: HashMap<&str, usize> = HashMap::new();
    let mut ids: HashSet<&str> = HashSet::new();
    for c in builtin {
        assert!(!c.id.is_empty());
        assert!(ids.insert(c.id.as_str()), "duplicate catalog id {}", c.id);
        assert!(
            c.hex.len() == 7 && c.hex.starts_with('#') && c.hex[1..].bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid hex {} for {}",
            c.hex,
            c.id
        );
        *brands.entry(c.brand.as_str()).or_default() += 1;
        *surfaces.entry(c.surface.as_str()).or_default() += 1;
    }
    assert_eq!(brands.get("An Cường"), Some(&1_818));
    assert_eq!(brands.get("Minh Long"), Some(&634));
    assert_eq!(brands.get("Mộc Phát"), Some(&524));
    assert_eq!(brands.get("Ba Thanh"), Some(&267));
    assert_eq!(surfaces.get("melamine"), Some(&1_385));
    assert_eq!(surfaces.get("laminate"), Some(&1_601));
    assert_eq!(surfaces.get("acrylic"), Some(&150));
    assert_eq!(surfaces.get("veneer"), Some(&107));

    // Featured 6 at indices 0..6.
    let expected = [
        ("ac-388ev", "MS 388 EV", "mdf17v", "pvc1", 740_000, 3_000, Some(true), "melamine"),
        ("ac-440rl", "MS 440 NWG", "mdf17v", "pvc1", 760_000, 3_000, Some(true), "melamine"),
        ("ac-101sh", "MS 101 SH", "mdf17t", "pvc1", 640_000, 2_500, Some(false), "melamine"),
        ("ac-parc01", "PARC 01", "acr18", "acr", 2_050_000, 9_500, Some(false), "acrylic"),
        ("ac-lk4451", "LK 4451 A", "lam18", "lam", 1_380_000, 6_500, Some(true), "laminate"),
        ("ml-202sh", "ML 202", "mdf17t", "pvc1", 610_000, 2_500, Some(false), "melamine"),
    ];
    for (idx, &(id, sku, board, edge, price, edge_price, grain, surface)) in expected.iter().enumerate() {
        let c = &builtin[idx];
        assert_eq!(c.id, id);
        assert_eq!(c.sku, sku);
        assert_eq!(c.board, board);
        assert_eq!(c.edge, edge);
        assert_eq!(c.price, price);
        assert_eq!(c.edge_price, edge_price);
        assert_eq!(c.grain, grain);
        assert_eq!(c.surface, surface);
        assert_eq!(catalog::builtin_color(id), Some(c));
        assert!(catalog::has_builtin_id(id));
    }
    assert_eq!(builtin[5].hex, "#cecece");
    assert_eq!(builtin[5].name, "Ghi sáng (SGP)");
    for c in &builtin[6..] {
        assert_eq!(c.price, 0, "non-featured SKU {} should have price=0", c.id);
        assert_eq!(c.edge_price, 0, "non-featured SKU {} should have edge_price=0", c.id);
    }

    assert!(!catalog::has_builtin_id("soi"));
    assert!(!catalog::has_builtin_id("khong-co"));
    assert_eq!(catalog::DEFAULT_WOOD_ID, "ac-388ev");
    assert_eq!(catalog::DEFAULT_WHITE_ID, "ac-101sh");

    // 47 bijective legacy aliases.
    let aliases = catalog::legacy_alias_map();
    assert_eq!(aliases.len(), 47);
    assert_eq!(scene::FINISHES.len(), 47);
    let mut distinct_targets: HashSet<&str> = HashSet::new();
    for &(legacy_id, ..) in scene::FINISHES {
        let target = catalog::legacy_alias(legacy_id)
            .unwrap_or_else(|| panic!("missing legacy alias for {legacy_id}"));
        assert!(catalog::has_builtin_id(target), "alias {legacy_id} -> unknown {target}");
        assert!(distinct_targets.insert(target), "duplicate alias target {target}");
        assert!(!catalog::has_builtin_id(legacy_id), "legacy id {legacy_id} collides with builtin");
    }
    assert_eq!(catalog::legacy_alias("soi"), Some("ac-388ev"));
    assert_eq!(catalog::legacy_alias("oc-cho"), Some("ac-440rl"));
    assert_eq!(catalog::legacy_alias("trang"), Some("ac-101sh"));
    assert_eq!(catalog::legacy_alias("xanh-reu"), Some("ac-mel-ms-216-zn"));
    assert_eq!(catalog::legacy_alias("tan-bi"), Some("mp-mel-mh202"));
    assert_eq!(catalog::legacy_alias("thong"), Some("mp-mel-p1334-stp2-egger"));

    // Vietnamese diacritic folding (NFC, NFD, Đ/đ, mixed).
    assert_eq!(catalog::fold_vi("Gỗ Sồi Trắng — An Cường Đậm"), "go soi trang — an cuong dam");
    assert_eq!(catalog::fold_vi("ĐƯỜNG ĐÈN ĐỎ đầm"), "duong den do dam");
    assert_eq!(catalog::fold_vi("So\u{0302}\u{0300}i"), "soi");
    assert_eq!(catalog::fold_vi("u\u{031B}\u{0301}"), "u");
    assert_eq!(catalog::fold_vi("ĐA\u{0306}\u{0323}C"), "dac");
    assert_eq!(catalog::fold_vi("MS 388 EV"), "ms 388 ev");
    assert_eq!(catalog::fold_vi(""), "");
    assert_eq!(
        catalog::fold_vi("ÁÀẢÃẠĂẰẮẲẴẶÂẦẤẨẪẬÉÈẺẼẸÊỀẾỂỄỆÍÌỈĨỊÓÒỎÕỌÔỒỐỔỖỘƠỜỚỞỠỢÚÙỦŨỤƯỪỨỬỮỰÝỲỶỸỴĐ"),
        "aaaaaaaaaaaaaaaaaeeeeeeeeeeeiiiiiooooooooooooooooouuuuuuuuuuuyyyyyd"
    );
    assert_eq!(store::fold("Chị Hoà — Gỗ Óc Chó"), catalog::fold_vi("Chị Hoà — Gỗ Óc Chó"));
}

#[test]
fn board_color_serde_backward_compat_and_compact_json() {
    let v12_json = r##"{
        "id": "ac-388ev",
        "sku": "MS 388 EV",
        "name": "Sồi tự nhiên",
        "brand": "An Cường",
        "group": "Mã màu hãng",
        "hex": "#c8a06c",
        "pattern": "go",
        "board": "mdf17v",
        "edge": "pvc1",
        "price": 740000,
        "edge_price": 3000,
        "grain": true
    }"##;
    let parsed: BoardColor = serde_json::from_str(v12_json).unwrap();
    assert_eq!(parsed.id, "ac-388ev");
    assert_eq!(parsed.sku, "MS 388 EV");
    assert_eq!(parsed.price, 740_000);
    assert_eq!(parsed.surface, "");
    assert_eq!(parsed.subline, "");
    assert_eq!(parsed.finish, "");
    assert_eq!(parsed.tex, "");
    assert_eq!(parsed.tex_aspect, 0);

    // Compact serialization skips empty/zero sparse fields.
    let solid = BoardColor {
        id: "solid-1".into(),
        name: "Trắng trơn".into(),
        group: "Màu trơn".into(),
        hex: "#ffffff".into(),
        ..BoardColor::default()
    };
    let compact = serde_json::to_string(&solid).unwrap();
    for skipped in ["\"sku\"", "\"brand\"", "\"surface\"", "\"subline\"", "\"pattern\"", "\"finish\"", "\"tex\"", "\"tex_aspect\"", "\"board\"", "\"edge\"", "\"price\"", "\"edge_price\"", "\"grain\""] {
        assert!(!compact.contains(skipped), "expected {skipped} omitted in {compact}");
    }
    let roundtrip: BoardColor = serde_json::from_str(&compact).unwrap();
    assert_eq!(roundtrip, solid);

    // Textured priced SKU roundtrips completely.
    let featured = catalog::builtin_color("ac-388ev").unwrap().clone();
    let json = serde_json::to_string(&featured).unwrap();
    assert!(json.contains("\"tex\":\"8b58d7596b88c631\""));
    assert!(json.contains("\"tex_aspect\":2"));
    assert_eq!(serde_json::from_str::<BoardColor>(&json).unwrap(), featured);
}

#[test]
fn pricebook_alias_resolution_exact_first_check_and_exact_id_sync() {
    let lib = seed::library();
    let book = &lib.book;

    for &(legacy_id, ..) in scene::FINISHES {
        let target = catalog::legacy_alias(legacy_id).unwrap();
        assert_eq!(book.resolve_color_id(legacy_id), target);
        assert_eq!(book.color(legacy_id).map(|c| c.id.as_str()), Some(target));
        assert!(book.color_label(legacy_id).is_some());
        assert!(book.has_color(legacy_id));
    }
    assert_eq!(book.resolve_color_id(""), "");
    assert!(book.color("").is_none());
    assert!(book.color_label("").is_none());
    assert!(!book.has_color(""));
    assert_eq!(book.resolve_color_id("mau-la"), "mau-la");
    assert!(book.color("mau-la").is_none());
    assert!(book.color_label("mau-la").is_none());
    assert!(!book.has_color("mau-la"));

    // Exact-first precedence when workshop customized a legacy color.
    let mut custom_book = book.clone();
    custom_book.colors.insert(
        0,
        BoardColor {
            id: "soi".into(),
            name: "Sồi xưởng riêng".into(),
            group: "Vân gỗ".into(),
            hex: "#b58b55".into(),
            pattern: "go".into(),
            board: "mdf17v".into(),
            edge: "pvc1".into(),
            price: 890_000,
            edge_price: 4_000,
            grain: Some(true),
            ..BoardColor::default()
        },
    );
    assert_eq!(custom_book.resolve_color_id("soi"), "soi");
    assert_eq!(custom_book.color("soi").unwrap().price, 890_000);
    assert_eq!(custom_book.color("ac-388ev").unwrap().price, 740_000);

    // Fallback when target brand SKU was manually deleted.
    let mut deleted_target = book.clone();
    deleted_target.colors.retain(|c| c.id != "ac-388ev");
    assert_eq!(deleted_target.resolve_color_id("soi"), "soi");
    assert!(deleted_target.color("soi").is_none());
    assert_eq!(deleted_target.color_label("soi").as_deref(), Some("Vân sồi sáng"));
    assert!(deleted_target.has_color("soi"));

    // design::check uses empty PriceBook::default(): must accept all 47 legacy + 4-brand builtin IDs, reject unknown.
    let sample_prod = lib.products.iter().find(|p| p.id == "tu-ao").unwrap().clone();
    let make_obj = |id: u32, color: &str, color2: &str| Object {
        id,
        kind: design::PRODUCT.into(),
        product: Some(Box::new(sample_prod.clone())),
        w: 800,
        d: 600,
        h: 2200,
        color: color.into(),
        color2: color2.into(),
        ..Object::default()
    };
    let mut d = Design {
        rooms: vec![Room {
            id: 1,
            name: "P".into(),
            pts: vec![[0, 0], [5000, 0], [5000, 4000], [0, 4000]],
            h: 2700,
            thick: 150,
            openings: vec![
                Opening { id: 2, kind: OpeningKind::Door, wall: 0, at: 500, w: 900, h: 2100, sill: 0, flip: false, out: false, leaves: 1, color: "soi".into() },
                Opening { id: 3, kind: OpeningKind::Door, wall: 0, at: 2000, w: 900, h: 2100, sill: 0, flip: false, out: false, leaves: 1, color: "ac-388ev".into() },
                Opening { id: 4, kind: OpeningKind::Door, wall: 0, at: 3400, w: 900, h: 2100, sill: 0, flip: false, out: false, leaves: 1, color: "mau-khong-co".into() },
            ],
            ..Room::default()
        }],
        objects: Vec::new(),
        ..Design::default()
    };
    let mut oid = 10u32;
    for &(legacy_id, ..) in scene::FINISHES {
        d.objects.push(make_obj(oid, legacy_id, "ac-101sh"));
        oid += 1;
    }
    for brand_id in ["ac-388ev", "ml-202sh", "mp-mel-mh202", "bt-mel-bt-07"] {
        d.objects.push(make_obj(oid, brand_id, "mau-khong-co"));
        oid += 1;
    }
    d.objects.push(make_obj(oid, "mau-khong-co", "trang"));
    design::check(&mut d).unwrap();
    assert_eq!(d.rooms[0].openings[0].color, "soi");
    assert_eq!(d.rooms[0].openings[1].color, "ac-388ev");
    assert_eq!(d.rooms[0].openings[2].color, "");
    for (idx, &(legacy_id, ..)) in scene::FINISHES.iter().enumerate() {
        assert_eq!(d.objects[idx].color, legacy_id);
        assert_eq!(d.objects[idx].color2, "ac-101sh");
    }
    let brand_start = scene::FINISHES.len();
    for (off, brand_id) in ["ac-388ev", "ml-202sh", "mp-mel-mh202", "bt-mel-bt-07"].iter().enumerate() {
        assert_eq!(d.objects[brand_start + off].color, *brand_id);
        assert_eq!(d.objects[brand_start + off].color2, "");
    }
    let last_obj = d.objects.last().unwrap();
    assert_eq!(last_obj.color, "");
    assert_eq!(last_obj.color2, "trang");

    // Exact-ID safety in diff_against / refresh_materials / merge_missing:
    // An old quote snapshot holding legacy "soi" (850k) + "ac-388ev" (740k) MUST NOT confuse "soi" with "ac-388ev".
    let mut old_quote_book = PriceBook {
        boards: book.boards.clone(),
        edges: book.edges.clone(),
        hardware: book.hardware.clone(),
        rates: book.rates.clone(),
        join: book.join.clone(),
        craft: book.craft.clone(),
        bindings: book.bindings.clone(),
        group_profits: book.group_profits.clone(),
        colors: vec![
            BoardColor {
                id: "soi".into(),
                name: "Vân sồi xưởng cũ".into(),
                group: "Vân gỗ".into(),
                hex: "#c99f6b".into(),
                pattern: "go".into(),
                board: "mdf17v".into(),
                edge: "pvc1".into(),
                price: 850_000,
                edge_price: 3_500,
                grain: Some(true),
                ..BoardColor::default()
            },
            book.color("ac-388ev").unwrap().clone(),
        ],
    };
    let diff = old_quote_book.diff_against(book);
    assert!(diff.materials.is_empty(), "legacy 'soi' must not falsely diff against 'ac-388ev': {:?}", diff.materials);

    // Modify ac-388ev in lib to verify refresh_materials updates ac-388ev but does NOT overwrite or duplicate "soi".
    let mut updated_lib_book = book.clone();
    updated_lib_book.colors.iter_mut().find(|c| c.id == "ac-388ev").unwrap().price = 790_000;
    let diff2 = old_quote_book.diff_against(&updated_lib_book);
    assert_eq!(diff2.materials.len(), 1);
    assert!(diff2.materials[0].contains("MS 388 EV"), "{:?}", diff2.materials);

    old_quote_book.refresh_materials(&updated_lib_book);
    assert_eq!(old_quote_book.colors.len(), 3_243 + 1);
    assert_eq!(old_quote_book.color("soi").unwrap().id, "soi");
    assert_eq!(old_quote_book.color("soi").unwrap().price, 850_000);
    assert_eq!(old_quote_book.color("ac-388ev").unwrap().price, 790_000);
    let uniq: HashSet<&str> = old_quote_book.colors.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(uniq.len(), old_quote_book.colors.len(), "refresh_materials created duplicate color IDs");
}

#[test]
fn non_destructive_v12_to_v13_upgrade_multihop_and_sqlite_persistence() {
    assert_eq!(store::LIBRARY_VERSION, 13);

    // Build authentic v12 53-color library with customizations.
    let mut lib = seed::library();
    lib.book.colors = v12_default_colors();
    assert_eq!(lib.book.colors.len(), 53);

    // Customize legacy "thong" (price) and "kem" (name).
    let thong = lib.book.colors.iter_mut().find(|c| c.id == "thong").unwrap();
    thong.price = 880_000;
    thong.edge_price = 4_500;
    lib.book.colors.iter_mut().find(|c| c.id == "kem").unwrap().name = "Kem xưởng đặc biệt".into();

    // Customize featured "ac-388ev" (price), "ac-440rl" (price, untouched v12 sku "MS 440 RL"),
    // and "ac-101sh" (custom sku + custom hex).
    let ac388 = lib.book.colors.iter_mut().find(|c| c.id == "ac-388ev").unwrap();
    ac388.price = 910_000;
    ac388.edge_price = 4_200;
    lib.book.colors.iter_mut().find(|c| c.id == "ac-440rl").unwrap().price = 950_000;
    let ac101 = lib.book.colors.iter_mut().find(|c| c.id == "ac-101sh").unwrap();
    ac101.sku = "MY-101".into();
    ac101.hex = "#fefefe".into();

    // User-added workshop color.
    lib.book.colors.push(BoardColor {
        id: "mau-xuong-01".into(),
        sku: "XR-01".into(),
        name: "Sồi phủ sơn xưởng".into(),
        brand: "Xưởng riêng".into(),
        group: "Vân gỗ".into(),
        hex: "#b28d5b".into(),
        pattern: "go".into(),
        board: "mdf17v".into(),
        edge: "pvc1".into(),
        price: 1_100_000,
        edge_price: 5_000,
        grain: Some(true),
        ..BoardColor::default()
    });
    lib.products.retain(|p| p.id != "tu-giay");

    let v12_snapshot = lib.clone();
    seed::upgrade(&mut lib, 12);

    // 3,243 M1 SKUs + 2 customized legacy ("thong", "kem") + 1 custom workshop ("mau-xuong-01").
    assert_eq!(lib.book.colors.len(), 3_246);
    let unique_ids: HashSet<&str> = lib.book.colors.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(unique_ids.len(), lib.book.colors.len());
    assert!(lib.products.iter().all(|p| p.id != "tu-giay"));

    // 45 unmodified legacy IDs dropped from colors[] (still resolved via alias).
    for &(legacy_id, ..) in scene::FINISHES {
        let exact = lib.book.colors.iter().find(|c| c.id == legacy_id);
        if legacy_id == "thong" || legacy_id == "kem" {
            assert!(exact.is_some(), "customized legacy {legacy_id} must be preserved");
        } else {
            assert!(exact.is_none(), "unmodified legacy {legacy_id} must be dropped");
            assert!(lib.book.color(legacy_id).is_some(), "dropped legacy {legacy_id} must resolve via alias");
        }
    }
    assert_eq!(lib.book.colors.iter().find(|c| c.id == "thong").unwrap().price, 880_000);
    assert_eq!(lib.book.colors.iter().find(|c| c.id == "thong").unwrap().edge_price, 4_500);
    assert_eq!(lib.book.colors.iter().find(|c| c.id == "kem").unwrap().name, "Kem xưởng đặc biệt");
    assert_eq!(lib.book.colors.iter().find(|c| c.id == "mau-xuong-01").unwrap().price, 1_100_000);

    // Featured customizations preserved + new metadata backfilled.
    let u388 = lib.book.color("ac-388ev").unwrap();
    assert_eq!(u388.price, 910_000);
    assert_eq!(u388.edge_price, 4_200);
    assert_eq!(u388.surface, "melamine");
    assert_eq!(u388.subline, "Melamine");
    assert_eq!(u388.finish, "matte");
    assert_eq!(u388.tex, "8b58d7596b88c631");
    assert_eq!(u388.tex_aspect, 2);
    assert_eq!(u388.group, "Vân gỗ");

    let u440 = lib.book.color("ac-440rl").unwrap();
    assert_eq!(u440.price, 950_000);
    assert_eq!(u440.sku, "MS 440 NWG"); // untouched v12 "MS 440 RL" upgraded
    assert_eq!(u440.surface, "melamine");
    assert_eq!(u440.tex, "4be5e6827e766a8b");
    assert_eq!(u440.tex_aspect, 2);

    let u101 = lib.book.color("ac-101sh").unwrap();
    assert_eq!(u101.sku, "MY-101"); // user-edited sku preserved
    assert_eq!(u101.hex, "#fefefe"); // user-edited hex preserved
    assert_eq!(u101.surface, "melamine");
    assert_eq!(u101.finish, "matte");

    let uml = lib.book.color("ml-202sh").unwrap();
    assert_eq!(uml.name, "Ghi sáng (SGP)");
    assert_eq!(uml.hex, "#cecece");
    assert_eq!(uml.subline, "SGP");
    assert_eq!(uml.group, "Màu trơn");
    assert_eq!(uml.price, 610_000);

    // Strict idempotency for from >= 13: user-deleted SKUs stay permanently deleted.
    lib.book.colors.retain(|c| c.id != "ac-lk4451" && c.id != "bt-mel-bt-07");
    assert_eq!(lib.book.colors.len(), 3_244);
    seed::upgrade(&mut lib, 13);
    seed::upgrade(&mut lib, 14);
    assert_eq!(lib.book.colors.len(), 3_244);
    assert!(lib.book.color("ac-lk4451").is_none());
    assert!(lib.book.color("bt-mel-bt-07").is_none());

    // Re-running upgrade(from < 13) on already-v13 seed::library() is bit-for-bit identical.
    let mut fresh = seed::library();
    let expected_colors = fresh.book.colors.clone();
    seed::upgrade(&mut fresh, 12);
    assert_eq!(fresh.book.colors, expected_colors);

    // Multi-hop upgrades: v1 -> v13, v6 -> v13, v7 -> v13.
    for from in [1i64, 6i64] {
        let mut old = seed::library();
        old.book.colors.clear();
        if from == 1 {
            old.book.boards.retain(|b| b.id != "ven18");
        }
        seed::upgrade(&mut old, from);
        assert_eq!(old.book.colors.len(), 3_243, "from={from}");
        assert!(old.book.board("ven18").is_some(), "ven18 missing after from={from}");
        let ids: HashSet<&str> = old.book.colors.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids.len(), 3_243);
    }
    let mut v7 = seed::library();
    v7.book.colors = v12_default_colors();
    seed::upgrade(&mut v7, 7);
    assert_eq!(v7.book.colors.len(), 3_243);

    // Real SQLite persistence: open v12 DB -> upgrades atomically to v13 + bumps library_rev;
    // delete SKU + reopen -> stays deleted; Store::restore(&v12_bytes) upgrades & keeps rev monotonic.
    let dir1 = temp_dir("open");
    let db_path = dir1.join("baogia.db");
    {
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE kv(key TEXT PRIMARY KEY, body TEXT NOT NULL);
             CREATE TABLE quotes(id INTEGER PRIMARY KEY AUTOINCREMENT, number TEXT NOT NULL, revision INTEGER NOT NULL, status TEXT NOT NULL, date TEXT NOT NULL, customer TEXT NOT NULL, project TEXT NOT NULL, search TEXT NOT NULL, total INTEGER NOT NULL, before_vat INTEGER NOT NULL, margin TEXT, deleted INTEGER NOT NULL DEFAULT 0, updated TEXT NOT NULL, body TEXT NOT NULL, UNIQUE(number, revision));",
        )
        .unwrap();
        conn.execute("INSERT INTO kv(key, body) VALUES(?1, ?2)", params!["library", serde_json::to_string(&v12_snapshot).unwrap()]).unwrap();
        conn.execute("INSERT INTO kv(key, body) VALUES(?1, ?2)", params!["settings", serde_json::to_string(&seed::settings()).unwrap()]).unwrap();
        conn.execute("INSERT INTO kv(key, body) VALUES(?1, ?2)", params!["library_version", "12"]).unwrap();
        conn.execute("INSERT INTO kv(key, body) VALUES(?1, ?2)", params!["library_rev", "5"]).unwrap();
    }
    let v12_bytes = std::fs::read(&db_path).unwrap();

    {
        let store = Store::open(&dir1).unwrap();
        assert_eq!(store.library_rev().unwrap(), 6);
        let mut loaded = store.library().unwrap();
        assert_eq!(loaded.book.colors.len(), 3_246);
        assert_eq!(loaded.book.color("thong").unwrap().price, 880_000);
        assert_eq!(loaded.book.color("mau-xuong-01").unwrap().price, 1_100_000);
        assert!(loaded.book.colors.iter().all(|c| c.id != "soi"));

        // Verify library_version == 13 persisted in kv.
        let ver: i64 = {
            let conn = Connection::open(&db_path).unwrap();
            let raw: String = conn.query_row("SELECT body FROM kv WHERE key='library_version'", [], |r| r.get(0)).unwrap();
            serde_json::from_str(&raw).unwrap()
        };
        assert_eq!(ver, 13);

        // Delete a SKU and persist.
        loaded.book.colors.retain(|c| c.id != "ac-lk4451");
        store.save_library(&loaded).unwrap();
        assert_eq!(store.library_rev().unwrap(), 7);
    }

    // Reopen: deleted SKU MUST NOT be resurrected.
    {
        let mut store = Store::open(&dir1).unwrap();
        assert_eq!(store.library_rev().unwrap(), 7);
        assert!(store.library().unwrap().book.color("ac-lk4451").is_none());

        // Restore v12 backup (whose rev is 5 -> upgraded to 6 <= current 7):
        // Store::restore must keep library_rev strictly monotonic (> 7) and upgrade to v13.
        store.restore(&v12_bytes).unwrap();
        assert!(store.library_rev().unwrap() > 7, "restore must bump library_rev monotonically");
        let restored = store.library().unwrap();
        assert_eq!(restored.book.colors.len(), 3_246);
        assert!(restored.book.color("ac-lk4451").is_some());
    }

    let _ = std::fs::remove_dir_all(&dir1);
}

#[test]
fn calc_canonical_color_grouping_merges_alias_and_separates_custom_legacy() {
    let lib = seed::library();
    let base_prod = lib.products.iter().find(|p| p.id == "tu-ao").unwrap();
    let mut item_mixed = edit::item_from(base_prod, 1);
    item_mixed.spec.front = "mdf17v".into();
    item_mixed.spec.carcass = "mdf17v".into();
    item_mixed.spec.front_edge = "pvc1".into();
    item_mixed.spec.edge = "pvc1".into();
    item_mixed.colors = ["soi".into(), "ac-388ev".into()];

    let mut item_brand = item_mixed.clone();
    item_brand.colors = ["ac-388ev".into(), "ac-388ev".into()];

    let c_mixed = calc::calc_item(&item_mixed, &lib.book);
    let c_brand = calc::calc_item(&item_brand, &lib.book);
    assert_eq!(c_mixed.cost_total, c_brand.cost_total);
    assert_eq!(c_mixed.unit_price, c_brand.unit_price);
    let lines_mixed = &c_mixed.cost.as_ref().unwrap().lines;
    let lines_brand = &c_brand.cost.as_ref().unwrap().lines;
    fn snap(ls: &[calc::CostLine]) -> Vec<(&'static str, &str, &str, i64)> {
        ls.iter().map(|l| (l.group, l.label.as_str(), l.detail.as_str(), l.amount)).collect()
    }
    assert_eq!(snap(lines_mixed), snap(lines_brand));

    let board_lines: Vec<_> = lines_mixed.iter().filter(|l| l.label.contains("Melamine vân gỗ")).collect();
    let edge_lines: Vec<_> = lines_mixed.iter().filter(|l| l.label.contains("Nẹp PVC 1mm")).collect();
    assert_eq!(board_lines.len(), 1, "legacy 'soi' + 'ac-388ev' must merge into 1 board line: {board_lines:?}");
    assert!(board_lines[0].label.contains("MS 388 EV"));
    assert!(board_lines[0].detail.contains("740.000"));
    assert_eq!(edge_lines.len(), 1, "legacy 'soi' + 'ac-388ev' must merge into 1 edge line: {edge_lines:?}");
    assert!(edge_lines[0].label.contains("MS 388 EV"));

    // Bay zones + PanelEdit + ExtraPanel overrides mixing legacy "soi" and "ac-388ev".
    let mut bay_spec = item_mixed.spec.clone();
    bay_spec.cabins = vec![
        Cabin {
            w: 800,
            zones: vec![Zone {
                kind: ZoneKind::Door,
                n: 2,
                front_color: "soi".into(),
                box_color: "soi".into(),
                ..Zone::default()
            }],
            ..Cabin::default()
        },
        Cabin {
            w: 800,
            zones: vec![Zone {
                kind: ZoneKind::Door,
                n: 2,
                front_color: "ac-388ev".into(),
                box_color: "ac-388ev".into(),
                ..Zone::default()
            }],
            ..Cabin::default()
        },
    ];
    bay_spec.extra_panels = vec![
        ExtraPanel {
            name: "Vách phụ".into(),
            board: "mdf17v".into(),
            color: "soi".into(),
            edge: "pvc1".into(),
            band: [true, false, false, false],
            o: [0, 0, 0],
            size: [600, 400],
            ax: [1, 2],
            front: true,
            note: String::new(),
        },
        ExtraPanel {
            name: "Vách phụ".into(),
            board: "mdf17v".into(),
            color: "ac-388ev".into(),
            edge: "pvc1".into(),
            band: [true, false, false, false],
            o: [100, 0, 0],
            size: [600, 400],
            ax: [1, 2],
            front: true,
            note: String::new(),
        },
    ];
    // Probe a real panel key and override its color via PanelEdit with legacy "soi".
    let probe = calc::explode(&bay_spec, 1600, 600, 2200, &lib.book);
    let edit_key = probe.panels.iter().find(|p| p.board == "mdf17v").unwrap().key.clone();
    bay_spec.panel_edits = BTreeMap::from([(
        edit_key,
        PanelEdit { color: "soi".into(), ..PanelEdit::default() },
    )]);

    let ex_mixed = calc::explode(&bay_spec, 1600, 600, 2200, &lib.book);
    assert!(ex_mixed.parts.iter().all(|p| p.color != "soi"));
    assert!(ex_mixed.panels.iter().all(|p| p.color != "soi"));
    assert!(ex_mixed.placed.iter().all(|p| p.color != "soi"));
    assert!(ex_mixed.parts.iter().any(|p| p.color == "ac-388ev"));
    // Both extra panels "Vách phụ" merged into 1 Part with qty == 2.
    let merged_extra: Vec<_> = ex_mixed.parts.iter().filter(|p| p.name == "Vách phụ").collect();
    assert_eq!(merged_extra.len(), 1, "extra panels with 'soi' and 'ac-388ev' must merge: {merged_extra:?}");
    assert_eq!(merged_extra[0].qty, 2);
    assert_eq!(merged_extra[0].color, "ac-388ev");

    let cost_bay = calc::cost_of_colored(&ex_mixed, &["soi".into(), "ac-388ev".into()], &lib.book);
    let bay_boards: Vec<_> = cost_bay.lines.iter().filter(|l| l.label.contains("Melamine vân gỗ")).collect();
    let bay_edges: Vec<_> = cost_bay.lines.iter().filter(|l| l.label.contains("Nẹp PVC 1mm")).collect();
    assert_eq!(bay_boards.len(), 1, "{bay_boards:?}");
    assert_eq!(bay_edges.len(), 1, "{bay_edges:?}");

    // Grain-orientation warning on rotated oversized panel (l=1300, w=2300 on non-grain mdf17t)
    // triggered via BOTH item.colors AND per-panel p.color using legacy "tan-bi" (aliased -> mp-mel-mh202, grain=true).
    let mut grain_item_colors = edit::item_from(base_prod, 2);
    grain_item_colors.name = "Tấm lớn".into();
    grain_item_colors.unit = Unit::Cai;
    grain_item_colors.count = 1;
    grain_item_colors.cost_mode = CostMode::Spec;
    grain_item_colors.price_mode = PriceMode::Cost;
    grain_item_colors.colors = ["tan-bi".into(), String::new()];
    grain_item_colors.spec = Spec {
        shape: Shape::Free,
        carcass: "mdf17t".into(),
        front: "mdf17t".into(),
        edge: "pvc1".into(),
        front_edge: "pvc1".into(),
        parts: vec![CustomPart {
            name: "Cánh lớn".into(),
            board: "mdf17t".into(),
            l: 1300,
            w: 2300,
            qty: 1,
            edge_l: 2,
            edge_w: 2,
        }],
        ..Spec::default()
    };
    let gc1 = calc::calc_item(&grain_item_colors, &lib.book);
    assert!(
        gc1.warnings.iter().any(|w| w.contains("theo chiều vân màu đã chọn")),
        "expected grain warning via i.colors legacy 'tan-bi': {:?}",
        gc1.warnings
    );

    grain_item_colors.colors = [String::new(), String::new()];
    grain_item_colors.spec.parts.clear();
    grain_item_colors.spec.extra_panels = vec![ExtraPanel {
        name: "Tấm lớn p.color".into(),
        board: "mdf17t".into(),
        color: "tan-bi".into(),
        edge: "pvc1".into(),
        band: [true, true, true, true],
        o: [0, 0, 0],
        size: [1300, 2300],
        ax: [1, 2],
        front: true,
        note: String::new(),
    }];
    let gc2 = calc::calc_item(&grain_item_colors, &lib.book);
    assert!(
        gc2.warnings.iter().any(|w| w.contains("Tấm lớn p.color") && w.contains("theo chiều vân màu đã chọn")),
        "expected grain warning via per-panel p.color legacy 'tan-bi': {:?}",
        gc2.warnings
    );

    // Customized legacy separation: inserting custom "soi" (880k / 4.5k) separates from "ac-388ev" (740k / 3k).
    let mut custom_book = lib.book.clone();
    custom_book.colors.insert(
        0,
        BoardColor {
            id: "soi".into(),
            name: "Sồi xưởng riêng".into(),
            group: "Vân gỗ".into(),
            hex: "#c8a06c".into(),
            pattern: "go".into(),
            board: "mdf17v".into(),
            edge: "pvc1".into(),
            price: 880_000,
            edge_price: 4_500,
            grain: Some(true),
            ..BoardColor::default()
        },
    );
    let c_sep = calc::calc_item(&item_mixed, &custom_book);
    let c_same = calc::calc_item(&item_brand, &custom_book);
    let sep_lines = &c_sep.cost.as_ref().unwrap().lines;
    let sep_boards: Vec<_> = sep_lines.iter().filter(|l| l.label.contains("Melamine vân gỗ")).collect();
    let sep_edges: Vec<_> = sep_lines.iter().filter(|l| l.label.contains("Nẹp PVC 1mm")).collect();
    assert_eq!(sep_boards.len(), 2, "custom 'soi' and 'ac-388ev' must stay separate: {sep_boards:?}");
    assert!(sep_boards.iter().any(|l| l.detail.contains("880.000")));
    assert!(sep_boards.iter().any(|l| l.detail.contains("740.000")));
    assert_eq!(sep_edges.len(), 2, "custom 'soi' and 'ac-388ev' edges must stay separate: {sep_edges:?}");
    assert!(c_sep.cost_total.unwrap() > c_same.cost_total.unwrap());
}

#[test]
fn edit_delete_board_edge_5_item_cap_and_color_validation() {
    let mut lib = seed::library();

    // Synthetic board referenced by 5, 6, and 15 colors.
    let add_board_with_refs = |lib: &mut Library, board_id: &str, n: usize| {
        lib.book.boards.push(Board {
            id: board_id.into(),
            name: format!("Ván thử {board_id}"),
            thickness: 18,
            sheet_l: 2440,
            sheet_w: 1220,
            price: 700_000,
            grain: false,
            by_area: false,
            default_edge: "pvc1".into(),
            surface: Some(BoardSurface::Melamine),
        });
        for i in 1..=n {
            lib.book.colors.push(BoardColor {
                id: format!("{board_id}-c{i}"),
                sku: format!("T{board_id}-{i:02}"),
                name: format!("Màu {i}"),
                board: board_id.into(),
                ..BoardColor::default()
            });
        }
    };

    add_board_with_refs(&mut lib, "test5", 5);
    let err5 = edit::act_library(&mut lib, "del:board:test5").unwrap_err();
    assert!(!err5.contains("mã khác"), "5 refs must not have overflow suffix: {err5}");
    for i in 1..=5 {
        assert!(err5.contains(&format!("Ttest5-{i:02}")), "missing ref {i} in {err5}");
    }

    add_board_with_refs(&mut lib, "test6", 6);
    let err6 = edit::act_library(&mut lib, "del:board:test6").unwrap_err();
    assert!(err6.ends_with(" và 1 mã khác"), "unexpected 6-ref msg: {err6}");
    assert!(err6.contains("Ttest6-05"));
    assert!(!err6.contains("Ttest6-06"), "6th ref must be omitted: {err6}");

    add_board_with_refs(&mut lib, "test15", 15);
    let err15 = edit::act_library(&mut lib, "del:board:test15").unwrap_err();
    assert!(err15.ends_with(" và 10 mã khác"), "unexpected 15-ref msg: {err15}");
    assert!(err15.len() < 500, "capped error too long: {}", err15.len());

    // Real M1 scale: lam18 & lam are each referenced by 1,601 Laminate SKUs.
    let mut fresh = seed::library();
    let err_lam_board = edit::act_library(&mut fresh, "del:board:lam18").unwrap_err();
    assert!(err_lam_board.ends_with(" và 1596 mã khác"), "unexpected lam18 msg: {err_lam_board}");
    assert!(err_lam_board.len() < 500, "lam18 error too long: {}", err_lam_board.len());

    let err_lam_edge = edit::act_library(&mut fresh, "del:edge:lam").unwrap_err();
    assert!(err_lam_edge.ends_with(" và 1596 mã khác"), "unexpected lam edge msg: {err_lam_edge}");
    assert!(err_lam_edge.len() < 500, "lam edge error too long: {}", err_lam_edge.len());

    // edit::set_quote color0/color1 strict validation + board/edge auto-sync.
    let prod = fresh.products.iter().find(|p| p.id == "tu-ao").unwrap();
    let mut q = Quote {
        id: 1,
        number: "BG-2026-0001".into(),
        revision: 1,
        status: Status::Draft,
        date: store::today(),
        valid_days: 15,
        customer: Customer::default(),
        project: String::new(),
        sales: String::new(),
        sections: vec![Section { id: 1, name: "P".into(), items: vec![edit::item_from(prod, 1)], room: None }],
        discount: Discount::Percent(Default::default()),
        vat: None,
        payments: vec![],
        terms: String::new(),
        book: fresh.book.clone(),
        next_id: 2,
        design: None,
    };
    assert!(edit::set_quote(&mut q, "item.1.color0", "mau-khong-co").is_err());
    edit::set_quote(&mut q, "item.1.color0", "soi").unwrap();
    assert_eq!(q.sections[0].items[0].colors[0], "soi");
    assert_eq!(q.sections[0].items[0].spec.front, "mdf17v");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "pvc1");

    edit::set_quote(&mut q, "item.1.color0", "ac-parc01").unwrap();
    assert_eq!(q.sections[0].items[0].colors[0], "ac-parc01");
    assert_eq!(q.sections[0].items[0].spec.front, "acr18");
    assert_eq!(q.sections[0].items[0].spec.front_edge, "acr");

    // edit::set_library surface/finish/subline validation + add:color new fields.
    edit::act_library(&mut fresh, "add:color").unwrap();
    let added = &fresh.book.colors[0];
    assert_eq!(added.sku, "MS mới");
    assert_eq!(added.group, "Vân gỗ");
    assert_eq!(added.finish, "matte");
    assert!(!added.surface.is_empty());
    assert!(added.tex.is_empty());
    assert_eq!(added.tex_aspect, 0);
    let new_id = added.id.clone();

    edit::set_library(&mut fresh, &format!("color.{new_id}.surface"), "acrylic").unwrap();
    edit::set_library(&mut fresh, &format!("color.{new_id}.finish"), "gloss").unwrap();
    edit::set_library(&mut fresh, &format!("color.{new_id}.subline"), "High Gloss Custom").unwrap();
    assert_eq!(fresh.book.colors[0].surface, "acrylic");
    assert_eq!(fresh.book.colors[0].finish, "gloss");
    assert_eq!(fresh.book.colors[0].subline, "High Gloss Custom");

    assert!(edit::set_library(&mut fresh, &format!("color.{new_id}.surface"), "plastic").is_err());
    assert!(edit::set_library(&mut fresh, &format!("color.{new_id}.finish"), "mirror").is_err());
    assert!(edit::set_library(&mut fresh, &format!("color.{new_id}.tex"), "0123456789abcdef").is_err());
}

#[test]
fn upgrade_v13_duplicate_ids_and_pattern_mismatch_texture_guard() {
    let base_v12 = v12_default_colors();
    let unmod_soi = base_v12.iter().find(|c| c.id == "soi").unwrap().clone();
    let mut custom_soi = unmod_soi.clone();
    custom_soi.price = 950_000;
    custom_soi.name = "Sồi xưởng bản 2".into();
    let mut custom_soi_2 = unmod_soi.clone();
    custom_soi_2.price = 880_000;
    custom_soi_2.name = "Sồi xưởng bản 3".into();

    // Case A/B: [unmodified "soi", customized "soi"] AND [customized "soi", unmodified "soi"]
    // both preserve the customized entry with count 1 and zero duplicate IDs.
    for (label, order) in [
        ("unmodified_first", vec![unmod_soi.clone(), custom_soi.clone()]),
        ("custom_first", vec![custom_soi.clone(), unmod_soi.clone()]),
        ("unmod_custom_custom_unmod", vec![unmod_soi.clone(), custom_soi.clone(), custom_soi_2.clone(), unmod_soi.clone()]),
    ] {
        let mut lib = seed::library();
        lib.book.colors = base_v12.iter().filter(|c| c.id != "soi").cloned().collect();
        lib.book.colors.extend(order);
        seed::upgrade(&mut lib, 12);

        let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == "soi").collect();
        assert_eq!(matches.len(), 1, "{label}: expected 1 customized 'soi', got {}", matches.len());
        assert_eq!(matches[0].price, 950_000, "{label}: customized price lost");
        assert_eq!(matches[0].name, "Sồi xưởng bản 2", "{label}: customized name lost");
        assert_eq!(lib.book.colors[0].id, "soi", "{label}: custom legacy must precede M1 catalog");
        assert_eq!(lib.book.colors[1].id, "ac-388ev", "{label}: M1 catalog order shifted");
        let uniq: HashSet<&str> = lib.book.colors.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(uniq.len(), lib.book.colors.len(), "{label}: duplicate color IDs produced");
        assert_eq!(lib.book.colors.len(), 3_244, "{label}: unexpected color count");
    }

    // Case C: [unmodified v12 "ac-388ev", customized "ac-388ev" (price=999_000)] AND reverse order
    // both preserve price=999_000 with backfilled M1 metadata and count 1.
    let unmod_388 = base_v12.iter().find(|c| c.id == "ac-388ev").unwrap().clone();
    let mut custom_388 = unmod_388.clone();
    custom_388.price = 999_000;
    let mut custom_388_2 = unmod_388.clone();
    custom_388_2.price = 888_000;
    let m1_388 = catalog::builtin_color("ac-388ev").unwrap().clone();

    for (label, order) in [
        ("v12_unmod_first", vec![unmod_388.clone(), custom_388.clone()]),
        ("custom_first", vec![custom_388.clone(), unmod_388.clone()]),
        ("v12_m1_unmod_then_custom", vec![unmod_388.clone(), m1_388.clone(), custom_388.clone(), custom_388_2.clone()]),
    ] {
        let mut lib = seed::library();
        lib.book.colors = base_v12.iter().filter(|c| c.id != "ac-388ev").cloned().collect();
        lib.book.colors.extend(order);
        seed::upgrade(&mut lib, 12);

        let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == "ac-388ev").collect();
        assert_eq!(matches.len(), 1, "{label}: expected 1 'ac-388ev', got {}", matches.len());
        assert_eq!(lib.book.colors[0].id, "ac-388ev", "{label}: featured SKU must stay at canonical index 0");
        assert_eq!(matches[0].price, 999_000, "{label}: customized price lost");
        assert_eq!(matches[0].surface, "melamine", "{label}: surface not backfilled");
        assert_eq!(matches[0].subline, "Melamine", "{label}: subline not backfilled");
        assert_eq!(matches[0].finish, "matte", "{label}: finish not backfilled");
        assert_eq!(matches[0].tex, "8b58d7596b88c631", "{label}: tex not backfilled");
        assert_eq!(matches[0].tex_aspect, 2, "{label}: tex_aspect not backfilled");
        assert_eq!(matches[0].group, "Vân gỗ", "{label}: group not migrated");
        let uniq: HashSet<&str> = lib.book.colors.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(uniq.len(), lib.book.colors.len(), "{label}: duplicate color IDs produced");
        assert_eq!(lib.book.colors.len(), 3_243, "{label}: unexpected color count");
    }

    // Case C non-sample M1 duplicate: [unmodified M1, customized M1] preserves customized entry;
    // Case D duplicate workshop IDs: first occurrence wins with zero duplicates.
    let m1_bt = catalog::builtin_color("bt-mel-bt-07").unwrap().clone();
    let mut custom_bt = m1_bt.clone();
    custom_bt.price = 555_000;
    let custom_ws_1 = BoardColor {
        id: "mau-xuong-dup".into(),
        name: "Màu xưởng 1".into(),
        price: 1_100_000,
        ..BoardColor::default()
    };
    let custom_ws_2 = BoardColor {
        id: "mau-xuong-dup".into(),
        name: "Màu xưởng 2".into(),
        price: 900_000,
        ..BoardColor::default()
    };
    let mut lib_mixed = seed::library();
    lib_mixed.book.colors = base_v12.clone();
    lib_mixed.book.colors.extend([m1_bt, custom_bt, custom_ws_1, custom_ws_2]);
    seed::upgrade(&mut lib_mixed, 12);
    let bt_matches: Vec<_> = lib_mixed.book.colors.iter().filter(|c| c.id == "bt-mel-bt-07").collect();
    assert_eq!(bt_matches.len(), 1);
    assert_eq!(bt_matches[0].price, 555_000);
    let ws_matches: Vec<_> = lib_mixed.book.colors.iter().filter(|c| c.id == "mau-xuong-dup").collect();
    assert_eq!(ws_matches.len(), 1);
    assert_eq!(ws_matches[0].price, 1_100_000);
    assert_eq!(ws_matches[0].name, "Màu xưởng 1");
    let uniq_mixed: HashSet<&str> = lib_mixed.book.colors.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(uniq_mixed.len(), lib_mixed.book.colors.len());
    assert_eq!(lib_mixed.book.colors.len(), 3_244);

    // Texture backfill guard: changing ac-388ev pattern "go" -> "da" OR clearing to ""
    // must NOT backfill mismatched woodgrain tex/tex_aspect, while still backfilling non-texture metadata.
    for new_pattern in ["da", ""] {
        let mut lib = seed::library();
        lib.book.colors = v12_default_colors();
        lib.book.colors.iter_mut().find(|c| c.id == "ac-388ev").unwrap().pattern = new_pattern.into();
        seed::upgrade(&mut lib, 12);

        let c = lib.book.color("ac-388ev").unwrap();
        assert_eq!(c.pattern, new_pattern);
        assert_eq!(c.tex, "", "pattern={new_pattern:?} must not backfill woodgrain tex");
        assert_eq!(c.tex_aspect, 0, "pattern={new_pattern:?} must keep tex_aspect=0");
        assert_eq!(c.surface, "melamine");
        assert_eq!(c.subline, "Melamine");
        assert_eq!(c.finish, "matte");
    }

    // Re-running upgrade(from in 2..=12) on already-v13 seed::library() stays bit-for-bit identical.
    let canonical = seed::library().book.colors;
    for from in 2..=12 {
        let mut fresh = seed::library();
        seed::upgrade(&mut fresh, from);
        assert_eq!(fresh.book.colors, canonical, "from={from} altered already-v13 colors");
    }
}

#[test]
fn upgrade_v13_post_backfill_custom_classification_and_stale_tex_aspect() {
    let base_v12 = v12_default_colors();
    let unmod_388 = base_v12.iter().find(|c| c.id == "ac-388ev").unwrap().clone();
    let m1_388 = catalog::builtin_color("ac-388ev").unwrap().clone();
    assert_eq!(m1_388.tex_aspect, 2);

    let mut custom_388 = unmod_388.clone();
    custom_388.price = 999_000;

    // Repro 1: [v12 "ac-388ev" with tex="" & surface="melamine" pre-set, custom "ac-388ev" price=999_000]
    // Backfilling Entry 1 yields exact m1_388 (zero net customization), so Entry 2's custom price=999_000 wins.
    let mut partial_surface_388 = unmod_388.clone();
    partial_surface_388.surface = "melamine".into();
    partial_surface_388.tex.clear();

    // Repro 2: [pure v12 "ac-388ev" with group="", custom "ac-388ev" price=999_000]
    // Empty group normalizes to m1_388.group, so Entry 1 has zero net customization and Entry 2 wins.
    let mut empty_group_388 = unmod_388.clone();
    empty_group_388.group.clear();

    // Also verify corrupted stale tex_aspect=1 + tex="" backfills to exact m1_388 and doesn't suppress custom duplicate.
    let mut stale_aspect_388 = unmod_388.clone();
    stale_aspect_388.tex.clear();
    stale_aspect_388.tex_aspect = 1;

    for (label, order) in [
        ("surface_preset_then_custom", vec![partial_surface_388.clone(), custom_388.clone()]),
        ("custom_then_surface_preset", vec![custom_388.clone(), partial_surface_388.clone()]),
        ("empty_group_then_custom", vec![empty_group_388.clone(), custom_388.clone()]),
        ("custom_then_empty_group", vec![custom_388.clone(), empty_group_388.clone()]),
        ("stale_tex_aspect_then_custom", vec![stale_aspect_388.clone(), custom_388.clone()]),
    ] {
        let mut lib = seed::library();
        lib.book.colors = base_v12.iter().filter(|c| c.id != "ac-388ev").cloned().collect();
        lib.book.colors.extend(order);
        seed::upgrade(&mut lib, 12);

        let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == "ac-388ev").collect();
        assert_eq!(matches.len(), 1, "{label}: expected 1 'ac-388ev'");
        assert_eq!(lib.book.colors[0].id, "ac-388ev", "{label}: canonical index 0 shifted");
        assert_eq!(matches[0].price, 999_000, "{label}: custom price 999_000 lost");
        assert_eq!(matches[0].surface, "melamine", "{label}: surface not backfilled");
        assert_eq!(matches[0].subline, "Melamine", "{label}: subline not backfilled");
        assert_eq!(matches[0].finish, "matte", "{label}: finish not backfilled");
        assert_eq!(matches[0].group, "Vân gỗ", "{label}: group not normalized");
        assert_eq!(matches[0].tex, m1_388.tex, "{label}: tex not backfilled");
        assert_eq!(matches[0].tex_aspect, 2, "{label}: tex_aspect must match m1.tex_aspect");
        let uniq: HashSet<&str> = lib.book.colors.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(uniq.len(), lib.book.colors.len(), "{label}: duplicate IDs produced");
        assert_eq!(lib.book.colors.len(), 3_243, "{label}: unexpected total color count");
    }

    // Repro 3: [partial non-sample M1 "bt-mel-bt-07" missing tex/tex_aspect/finish/subline, custom price=555_000]
    let m1_bt = catalog::builtin_color("bt-mel-bt-07").unwrap().clone();
    assert!(!m1_bt.tex.is_empty());
    let mut partial_bt = m1_bt.clone();
    partial_bt.tex.clear();
    partial_bt.tex_aspect = 0;
    partial_bt.finish.clear();
    partial_bt.subline.clear();
    let mut custom_bt = m1_bt.clone();
    custom_bt.price = 555_000;

    for (label, order) in [
        ("partial_bt_then_custom", vec![partial_bt.clone(), custom_bt.clone()]),
        ("custom_then_partial_bt", vec![custom_bt.clone(), partial_bt.clone()]),
    ] {
        let mut lib = seed::library();
        lib.book.colors = base_v12.clone();
        lib.book.colors.extend(order);
        seed::upgrade(&mut lib, 12);

        let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == "bt-mel-bt-07").collect();
        assert_eq!(matches.len(), 1, "{label}: expected 1 'bt-mel-bt-07'");
        assert_eq!(matches[0].price, 555_000, "{label}: custom price 555_000 lost");
        assert_eq!(matches[0].tex, m1_bt.tex, "{label}: tex mismatch");
        assert_eq!(matches[0].tex_aspect, m1_bt.tex_aspect, "{label}: tex_aspect mismatch");
        assert_eq!(matches[0].finish, m1_bt.finish, "{label}: finish mismatch");
        assert_eq!(matches[0].subline, m1_bt.subline, "{label}: subline mismatch");
        let uniq: HashSet<&str> = lib.book.colors.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(uniq.len(), lib.book.colors.len(), "{label}: duplicate IDs produced");
        assert_eq!(lib.book.colors.len(), 3_243, "{label}: unexpected total color count");
    }

    // First-genuine-custom-wins preservation:
    // [v12 "ac-388ev" with real custom surface="acrylic", custom "ac-388ev" price=999_000]
    // Entry 1 retains surface="acrylic" (!= m1.surface), so Entry 1 MUST win over Entry 2.
    {
        let mut custom_surface_388 = unmod_388.clone();
        custom_surface_388.surface = "acrylic".into();

        let mut lib = seed::library();
        lib.book.colors = base_v12.iter().filter(|c| c.id != "ac-388ev").cloned().collect();
        lib.book.colors.extend([custom_surface_388, custom_388.clone()]);
        seed::upgrade(&mut lib, 12);

        let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == "ac-388ev").collect();
        assert_eq!(matches.len(), 1);
        assert_eq!(lib.book.colors[0].id, "ac-388ev");
        assert_eq!(matches[0].surface, "acrylic", "first genuine custom surface must win");
        assert_eq!(matches[0].price, 740_000, "second custom entry must not overwrite first custom");
        assert_eq!(matches[0].subline, m1_388.subline);
        assert_eq!(matches[0].finish, m1_388.finish);
        assert_eq!(matches[0].tex, m1_388.tex);
        assert_eq!(matches[0].tex_aspect, 2);
        let uniq: HashSet<&str> = lib.book.colors.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(uniq.len(), lib.book.colors.len());
        assert_eq!(lib.book.colors.len(), 3_243);
    }

    // Stale tex_aspect=1 with empty tex="" on ac-388ev (both unmodified and custom-priced)
    // must reset tex_aspect unconditionally to m1.tex_aspect (2) when assigning fresh m1.tex.
    {
        let mut lib = seed::library();
        lib.book.colors = base_v12.clone();
        let entry = lib.book.colors.iter_mut().find(|c| c.id == "ac-388ev").unwrap();
        entry.tex.clear();
        entry.tex_aspect = 1;
        seed::upgrade(&mut lib, 12);

        let c = lib.book.color("ac-388ev").unwrap();
        assert_eq!(c.tex, m1_388.tex);
        assert_eq!(c.tex_aspect, 2, "stale tex_aspect=1 must be overwritten with m1.tex_aspect=2");
        assert_eq!(c, &m1_388);
    }
    {
        let mut lib = seed::library();
        lib.book.colors = base_v12.clone();
        let entry = lib.book.colors.iter_mut().find(|c| c.id == "ac-388ev").unwrap();
        entry.price = 920_000;
        entry.tex.clear();
        entry.tex_aspect = 1;
        seed::upgrade(&mut lib, 12);

        let c = lib.book.color("ac-388ev").unwrap();
        assert_eq!(c.price, 920_000);
        assert_eq!(c.tex, m1_388.tex);
        assert_eq!(c.tex_aspect, 2, "stale tex_aspect=1 on custom-priced SKU must reset to m1.tex_aspect=2");
    }

    // Two backfill-equivalent duplicates (no custom entry) collapse to single exact M1 entry.
    {
        let mut lib = seed::library();
        lib.book.colors = base_v12.iter().filter(|c| c.id != "ac-388ev").cloned().collect();
        lib.book.colors.extend([partial_surface_388, empty_group_388]);
        seed::upgrade(&mut lib, 12);

        let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == "ac-388ev").collect();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], &m1_388);
        assert_eq!(lib.book.colors.len(), 3_243);
    }
}

#[test]
fn upgrade_v13_tex_aspect_invariant_and_nonsample_normalization() {
    let base_v12 = v12_default_colors();

    // 1. Solid featured SKUs (ac-101sh, ac-parc01, ml-202sh) and non-sample solid SKU (ac-mel-ms-021-t)
    // with tex="" and stale tex_aspect in {1, 2, 99}: standalone resets tex_aspect == 0 (exact M1),
    // and [stale, custom] / [custom, stale] preserve custom price & reset tex_aspect == 0.
    for (sku_id, is_featured, custom_price) in [
        ("ac-101sh", true, 999_000i64),
        ("ac-parc01", true, 999_000i64),
        ("ml-202sh", true, 999_000i64),
        ("ac-mel-ms-021-t", false, 444_000i64),
    ] {
        let m1 = catalog::builtin_color(sku_id).unwrap().clone();
        assert!(m1.tex.is_empty(), "{sku_id} must be solid");
        assert_eq!(m1.tex_aspect, 0, "{sku_id} must have m1.tex_aspect=0");

        let base_entry = if is_featured {
            base_v12.iter().find(|c| c.id == sku_id).unwrap().clone()
        } else {
            m1.clone()
        };

        for stale_aspect in [1u8, 2u8, 99u8] {
            let mut stale = base_entry.clone();
            stale.tex.clear();
            stale.tex_aspect = stale_aspect;

            // Standalone: resets tex_aspect to 0 and collapses to exact M1.
            {
                let mut lib = seed::library();
                lib.book.colors = base_v12.iter().filter(|c| c.id != sku_id).cloned().collect();
                lib.book.colors.push(stale.clone());
                seed::upgrade(&mut lib, 12);

                let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == sku_id).collect();
                assert_eq!(matches.len(), 1, "{sku_id} standalone aspect={stale_aspect}");
                assert_eq!(matches[0].tex, "");
                assert_eq!(matches[0].tex_aspect, 0);
                assert_eq!(matches[0], &m1, "{sku_id} standalone aspect={stale_aspect} must equal M1");
                assert_eq!(lib.book.colors.len(), 3_243);
            }

            // Duplicate [stale, custom] and [custom, stale] (both clean custom and stale-aspect custom):
            // custom price preserved & tex_aspect == 0.
            let mut custom_clean = base_entry.clone();
            custom_clean.price = custom_price;
            let mut custom_stale = custom_clean.clone();
            custom_stale.tex.clear();
            custom_stale.tex_aspect = stale_aspect;

            for (order_label, pair) in [
                ("stale_then_custom_clean", vec![stale.clone(), custom_clean.clone()]),
                ("custom_clean_then_stale", vec![custom_clean, stale.clone()]),
                ("stale_then_custom_stale", vec![stale, custom_stale]),
            ] {
                let mut lib = seed::library();
                lib.book.colors = base_v12.iter().filter(|c| c.id != sku_id).cloned().collect();
                lib.book.colors.extend(pair);
                seed::upgrade(&mut lib, 12);

                let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == sku_id).collect();
                assert_eq!(matches.len(), 1, "{sku_id} {order_label} aspect={stale_aspect}");
                assert_eq!(matches[0].price, custom_price, "{sku_id} {order_label} aspect={stale_aspect} lost custom price");
                assert_eq!(matches[0].tex, "", "{sku_id} {order_label} aspect={stale_aspect}");
                assert_eq!(matches[0].tex_aspect, 0, "{sku_id} {order_label} aspect={stale_aspect}");
                let uniq: HashSet<&str> = lib.book.colors.iter().map(|c| c.id.as_str()).collect();
                assert_eq!(uniq.len(), lib.book.colors.len());
                assert_eq!(lib.book.colors.len(), 3_243);
            }
        }
    }

    // 2. Patterned SKUs (ac-388ev, bt-mel-bt-07, mp-mel-0320) with user-changed pattern != m1.pattern
    // and tex="" + stale tex_aspect in {1, 2, 99}: tex stays "" AND tex_aspect resets to 0.
    for (sku_id, is_featured, expected_aspect) in [
        ("ac-388ev", true, 2u8),
        ("bt-mel-bt-07", false, 2u8),
        ("mp-mel-0320", false, 1u8),
    ] {
        let m1 = catalog::builtin_color(sku_id).unwrap().clone();
        assert!(!m1.tex.is_empty(), "{sku_id} must be patterned");
        assert_eq!(m1.tex_aspect, expected_aspect, "{sku_id} expected m1.tex_aspect={expected_aspect}");

        let base_entry = if is_featured {
            base_v12.iter().find(|c| c.id == sku_id).unwrap().clone()
        } else {
            m1.clone()
        };

        for changed_pattern in ["", "da", "kl"] {
            assert_ne!(changed_pattern, m1.pattern.as_str());
            for stale_aspect in [1u8, 2u8, 99u8] {
                let mut entry = base_entry.clone();
                entry.pattern = changed_pattern.into();
                entry.tex.clear();
                entry.tex_aspect = stale_aspect;

                let mut lib = seed::library();
                lib.book.colors = base_v12.iter().filter(|c| c.id != sku_id).cloned().collect();
                lib.book.colors.push(entry.clone());
                seed::upgrade(&mut lib, 12);

                let c = lib.book.color(sku_id).unwrap();
                assert_eq!(c.pattern, changed_pattern);
                assert_eq!(c.tex, "", "{sku_id} pat={changed_pattern:?} aspect={stale_aspect}: tex must stay empty");
                assert_eq!(c.tex_aspect, 0, "{sku_id} pat={changed_pattern:?} aspect={stale_aspect}: tex_aspect must reset to 0");
                assert_eq!(c.surface, m1.surface);
                assert_eq!(c.subline, m1.subline);
                assert_eq!(c.finish, m1.finish);
                assert_eq!(lib.book.colors.len(), 3_243);

                // Pattern change is a genuine customization -> wins over later custom-priced duplicate,
                // while still keeping tex == "" and tex_aspect == 0.
                let mut later_custom = base_entry.clone();
                later_custom.price = 999_000;
                let mut lib2 = seed::library();
                lib2.book.colors = base_v12.iter().filter(|c| c.id != sku_id).cloned().collect();
                lib2.book.colors.extend([entry, later_custom]);
                seed::upgrade(&mut lib2, 12);

                let c2 = lib2.book.color(sku_id).unwrap();
                assert_eq!(c2.pattern, changed_pattern);
                assert_eq!(c2.price, m1.price);
                assert_eq!(c2.tex, "");
                assert_eq!(c2.tex_aspect, 0);
            }
        }
    }

    // 3. Matching c.tex == m1.tex with stale non-zero tex_aspect != m1.tex_aspect:
    // standalone syncs to m1.tex_aspect, [stale, custom] preserves custom price & syncs tex_aspect;
    // meanwhile custom distinct c.tex != m1.tex keeps its tex and tex_aspect untouched.
    for (sku_id, is_featured, expected_aspect, stale_aspects) in [
        ("ac-388ev", true, 2u8, &[1u8, 99u8][..]),
        ("bt-mel-bt-07", false, 2u8, &[1u8, 99u8][..]),
        ("mp-mel-0320", false, 1u8, &[2u8, 99u8][..]),
    ] {
        let m1 = catalog::builtin_color(sku_id).unwrap().clone();
        assert_eq!(m1.tex_aspect, expected_aspect);
        let base_entry = if is_featured {
            base_v12.iter().find(|c| c.id == sku_id).unwrap().clone()
        } else {
            m1.clone()
        };

        for &stale_aspect in stale_aspects {
            let mut matching_stale = base_entry.clone();
            matching_stale.tex = m1.tex.clone();
            matching_stale.tex_aspect = stale_aspect;

            // Standalone syncs to exact M1.
            {
                let mut lib = seed::library();
                lib.book.colors = base_v12.iter().filter(|c| c.id != sku_id).cloned().collect();
                lib.book.colors.push(matching_stale.clone());
                seed::upgrade(&mut lib, 12);

                let c = lib.book.color(sku_id).unwrap();
                assert_eq!(c.tex, m1.tex);
                assert_eq!(c.tex_aspect, expected_aspect, "{sku_id} matching tex stale={stale_aspect}");
                assert_eq!(c, &m1);
                assert_eq!(lib.book.colors.len(), 3_243);
            }

            // Duplicate [stale, custom] and [custom, stale] preserve custom price=876_000 & sync tex_aspect.
            let mut custom_clean = base_entry.clone();
            custom_clean.price = 876_000;
            let mut custom_stale = custom_clean.clone();
            custom_stale.tex = m1.tex.clone();
            custom_stale.tex_aspect = stale_aspect;

            for (order_label, pair) in [
                ("stale_then_custom_clean", vec![matching_stale.clone(), custom_clean.clone()]),
                ("custom_clean_then_stale", vec![custom_clean, matching_stale.clone()]),
                ("stale_then_custom_stale", vec![matching_stale, custom_stale]),
            ] {
                let mut lib = seed::library();
                lib.book.colors = base_v12.iter().filter(|c| c.id != sku_id).cloned().collect();
                lib.book.colors.extend(pair);
                seed::upgrade(&mut lib, 12);

                let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == sku_id).collect();
                assert_eq!(matches.len(), 1, "{sku_id} {order_label} stale={stale_aspect}");
                assert_eq!(matches[0].price, 876_000, "{sku_id} {order_label} stale={stale_aspect} lost custom price");
                assert_eq!(matches[0].tex, m1.tex);
                assert_eq!(matches[0].tex_aspect, expected_aspect);
                assert_eq!(lib.book.colors.len(), 3_243);
            }
        }

        // Custom distinct c.tex != m1.tex keeps its tex & tex_aspect untouched and wins as first genuine custom.
        let custom_tex = "0123456789abcdef";
        assert_ne!(custom_tex, m1.tex.as_str());
        let custom_aspect = if expected_aspect == 2 { 1u8 } else { 2u8 };
        let mut distinct_tex_entry = base_entry.clone();
        distinct_tex_entry.tex = custom_tex.into();
        distinct_tex_entry.tex_aspect = custom_aspect;
        let mut later_custom_price = base_entry.clone();
        later_custom_price.price = 999_000;

        let mut lib = seed::library();
        lib.book.colors = base_v12.iter().filter(|c| c.id != sku_id).cloned().collect();
        lib.book.colors.extend([distinct_tex_entry, later_custom_price]);
        seed::upgrade(&mut lib, 12);

        let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == sku_id).collect();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].tex, custom_tex, "{sku_id}: custom distinct tex must stay untouched");
        assert_eq!(matches[0].tex_aspect, custom_aspect, "{sku_id}: custom distinct tex_aspect must stay untouched");
        assert_eq!(matches[0].price, m1.price, "{sku_id}: first genuine custom distinct tex must win");
        assert_eq!(lib.book.colors.len(), 3_243);
    }

    // Also verify custom distinct c.tex on solid SKU ac-101sh is untouched.
    {
        let mut distinct_solid = base_v12.iter().find(|c| c.id == "ac-101sh").unwrap().clone();
        distinct_solid.tex = "fedcba9876543210".into();
        distinct_solid.tex_aspect = 1;
        let mut lib = seed::library();
        lib.book.colors = base_v12.iter().filter(|c| c.id != "ac-101sh").cloned().collect();
        lib.book.colors.push(distinct_solid);
        seed::upgrade(&mut lib, 12);

        let c = lib.book.color("ac-101sh").unwrap();
        assert_eq!(c.tex, "fedcba9876543210");
        assert_eq!(c.tex_aspect, 1);
    }

    // 4. Non-sample M1 SKUs with empty group="" (bt-mel-bt-07) and uppercase m1.hex (mp-mel-0320):
    // normalized both standalone and in [normalized, custom] / [custom, normalized] orderings
    // without losing custom prices.
    {
        let m1_bt = catalog::builtin_color("bt-mel-bt-07").unwrap().clone();
        assert!(!m1_bt.group.is_empty());
        let mut empty_grp_bt = m1_bt.clone();
        empty_grp_bt.group.clear();
        let mut custom_bt = m1_bt.clone();
        custom_bt.price = 555_000;

        // Standalone.
        {
            let mut lib = seed::library();
            lib.book.colors = base_v12.clone();
            lib.book.colors.push(empty_grp_bt.clone());
            seed::upgrade(&mut lib, 12);

            let c = lib.book.color("bt-mel-bt-07").unwrap();
            assert_eq!(c.group, m1_bt.group);
            assert_eq!(c, &m1_bt);
            assert_eq!(lib.book.colors.len(), 3_243);
        }

        // Duplicate orderings.
        for (order_label, pair) in [
            ("empty_group_then_custom", vec![empty_grp_bt.clone(), custom_bt.clone()]),
            ("custom_then_empty_group", vec![custom_bt.clone(), empty_grp_bt.clone()]),
        ] {
            let mut lib = seed::library();
            lib.book.colors = base_v12.clone();
            lib.book.colors.extend(pair);
            seed::upgrade(&mut lib, 12);

            let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == "bt-mel-bt-07").collect();
            assert_eq!(matches.len(), 1, "bt-mel-bt-07 {order_label}");
            assert_eq!(matches[0].group, m1_bt.group, "bt-mel-bt-07 {order_label}");
            assert_eq!(matches[0].price, 555_000, "bt-mel-bt-07 {order_label} lost custom price");
            assert_eq!(lib.book.colors.len(), 3_243);
        }

        // Genuine custom non-empty group still wins over later custom price.
        {
            let mut custom_grp_bt = m1_bt.clone();
            custom_grp_bt.group = "Nhóm xưởng riêng".into();
            let mut lib = seed::library();
            lib.book.colors = base_v12.clone();
            lib.book.colors.extend([custom_grp_bt, custom_bt]);
            seed::upgrade(&mut lib, 12);

            let c = lib.book.color("bt-mel-bt-07").unwrap();
            assert_eq!(c.group, "Nhóm xưởng riêng");
            assert_eq!(c.price, 0);
        }
    }

    {
        let m1_mp = catalog::builtin_color("mp-mel-0320").unwrap().clone();
        let upper_hex = m1_mp.hex.to_ascii_uppercase();
        assert_ne!(upper_hex, m1_mp.hex, "mp-mel-0320 hex must contain a-f letters");
        let mut upper_mp = m1_mp.clone();
        upper_mp.hex = upper_hex;
        let mut custom_mp = m1_mp.clone();
        custom_mp.price = 666_000;

        // Standalone.
        {
            let mut lib = seed::library();
            lib.book.colors = base_v12.clone();
            lib.book.colors.push(upper_mp.clone());
            seed::upgrade(&mut lib, 12);

            let c = lib.book.color("mp-mel-0320").unwrap();
            assert_eq!(c.hex, m1_mp.hex);
            assert_eq!(c, &m1_mp);
            assert_eq!(lib.book.colors.len(), 3_243);
        }

        // Duplicate orderings.
        for (order_label, pair) in [
            ("upper_hex_then_custom", vec![upper_mp.clone(), custom_mp.clone()]),
            ("custom_then_upper_hex", vec![custom_mp.clone(), upper_mp.clone()]),
        ] {
            let mut lib = seed::library();
            lib.book.colors = base_v12.clone();
            lib.book.colors.extend(pair);
            seed::upgrade(&mut lib, 12);

            let matches: Vec<_> = lib.book.colors.iter().filter(|c| c.id == "mp-mel-0320").collect();
            assert_eq!(matches.len(), 1, "mp-mel-0320 {order_label}");
            assert_eq!(matches[0].hex, m1_mp.hex, "mp-mel-0320 {order_label}");
            assert_eq!(matches[0].price, 666_000, "mp-mel-0320 {order_label} lost custom price");
            assert_eq!(lib.book.colors.len(), 3_243);
        }

        // Genuine custom hex still wins over later custom price.
        {
            let mut custom_hex_mp = m1_mp.clone();
            custom_hex_mp.hex = "#123456".into();
            let mut lib = seed::library();
            lib.book.colors = base_v12.clone();
            lib.book.colors.extend([custom_hex_mp, custom_mp]);
            seed::upgrade(&mut lib, 12);

            let c = lib.book.color("mp-mel-0320").unwrap();
            assert_eq!(c.hex, "#123456");
            assert_eq!(c.price, 0);
        }
    }
}

#[test]
fn upgrade_v13_sqlite_solid_stale_tex_aspect_duplicate() {
    // End-to-end SQLite Store::open v12->v13 for solid featured SKU ac-101sh:
    // [tex="" & stale tex_aspect=1, custom price=710_000] must preserve price=710_000 and reset tex_aspect=0.
    let base_v12 = v12_default_colors();
    let v12_101 = base_v12.iter().find(|c| c.id == "ac-101sh").unwrap().clone();
    let mut stale_101 = v12_101.clone();
    stale_101.tex.clear();
    stale_101.tex_aspect = 1;
    let mut custom_101 = v12_101;
    custom_101.price = 710_000;

    let mut v12_lib = seed::library();
    v12_lib.book.colors = base_v12.into_iter().filter(|c| c.id != "ac-101sh").collect();
    v12_lib.book.colors.extend([stale_101, custom_101]);

    let dir = temp_dir("solid-stale-aspect");
    let db_path = dir.join("baogia.db");
    {
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE kv(key TEXT PRIMARY KEY, body TEXT NOT NULL);
             CREATE TABLE quotes(id INTEGER PRIMARY KEY AUTOINCREMENT, number TEXT NOT NULL, revision INTEGER NOT NULL, status TEXT NOT NULL, date TEXT NOT NULL, customer TEXT NOT NULL, project TEXT NOT NULL, search TEXT NOT NULL, total INTEGER NOT NULL, before_vat INTEGER NOT NULL, margin TEXT, deleted INTEGER NOT NULL DEFAULT 0, updated TEXT NOT NULL, body TEXT NOT NULL, UNIQUE(number, revision));",
        )
        .unwrap();
        conn.execute("INSERT INTO kv(key, body) VALUES(?1, ?2)", params!["library", serde_json::to_string(&v12_lib).unwrap()]).unwrap();
        conn.execute("INSERT INTO kv(key, body) VALUES(?1, ?2)", params!["settings", serde_json::to_string(&seed::settings()).unwrap()]).unwrap();
        conn.execute("INSERT INTO kv(key, body) VALUES(?1, ?2)", params!["library_version", "12"]).unwrap();
        conn.execute("INSERT INTO kv(key, body) VALUES(?1, ?2)", params!["library_rev", "7"]).unwrap();
    }

    {
        let store = Store::open(&dir).unwrap();
        assert_eq!(store.library_rev().unwrap(), 8);
        let loaded = store.library().unwrap();
        assert_eq!(loaded.book.colors.len(), 3_243);
        let uniq: HashSet<&str> = loaded.book.colors.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(uniq.len(), 3_243);

        let ac101 = loaded.book.color("ac-101sh").unwrap();
        assert_eq!(ac101.price, 710_000);
        assert_eq!(ac101.tex, "");
        assert_eq!(ac101.tex_aspect, 0);
        assert_eq!(ac101.hex, "#ffffff");
        assert_eq!(ac101.surface, "melamine");
        assert_eq!(ac101.group, "Màu trơn");
    }

    // Reopen must be strictly idempotent and keep library_rev == 8.
    {
        let store = Store::open(&dir).unwrap();
        assert_eq!(store.library_rev().unwrap(), 8);
        let ac101 = store.library().unwrap().book.color("ac-101sh").unwrap().clone();
        assert_eq!(ac101.price, 710_000);
        assert_eq!(ac101.tex, "");
        assert_eq!(ac101.tex_aspect, 0);
    }

    let _ = std::fs::remove_dir_all(&dir);
}

// =========================================================================
// Part 2 (M2b): HTTP routes (/static/tex, /api/colors, /thiet-ke/{id}/du-lieu),
// Group query struct, production/drawings/ai_render canonical consumers,
// and Rust presets/combos/DECOR/sample verification.
// =========================================================================

struct HttpEnv {
    dir: PathBuf,
    local: axum::Router,
    lan: axum::Router,
}

impl Drop for HttpEnv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn http_env(name: &str) -> HttpEnv {
    let dir = temp_dir(name);
    let store = Store::open(&dir).unwrap();
    http_env_with_store(dir, store)
}

fn http_env_with_store(dir: PathBuf, store: Store) -> HttpEnv {
    use axum::extract::connect_info::MockConnectInfo;
    use std::net::SocketAddr;

    let app = baogia::web::router(baogia::web::App::new(store, dir.clone(), vec![]));
    let from = |ip: [u8; 4]| app.clone().layer(MockConnectInfo(SocketAddr::from((ip, 5000))));
    HttpEnv {
        dir,
        local: from([127, 0, 0, 1]),
        lan: from([192, 168, 1, 7]),
    }
}

async fn http_call(
    router: &axum::Router,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: impl Into<axum::body::Body>,
) -> (axum::http::Response<()>, Vec<u8>) {
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    let mut req = axum::http::Request::builder()
        .method(method)
        .uri(uri)
        .header("host", "localhost:8686");
    if method != "GET" && method != "HEAD" && !headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("content-type")) {
        req = req.header("content-type", "application/x-www-form-urlencoded");
    }
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let (parts, body) = router
        .clone()
        .oneshot(req.body(body.into()).unwrap())
        .await
        .unwrap()
        .into_parts();
    (
        axum::http::Response::from_parts(parts, ()),
        body.collect().await.unwrap().to_bytes().to_vec(),
    )
}

fn form_enc(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn hdr_str<'a>(res: &'a axum::http::Response<()>, name: &str) -> &'a str {
    res.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or("")
}

fn parse_hex_rgb(hex: &str) -> (u8, u8, u8) {
    assert_eq!(hex.len(), 7, "invalid hex: {hex}");
    assert!(hex.starts_with('#'), "invalid hex: {hex}");
    let r = u8::from_str_radix(&hex[1..3], 16).unwrap();
    let g = u8::from_str_radix(&hex[3..5], 16).unwrap();
    let b = u8::from_str_radix(&hex[5..7], 16).unwrap();
    (r, g, b)
}

#[tokio::test]
async fn static_tex_route_serving_etag_304_404_and_lan_open() {
    use axum::http::StatusCode;

    let env = http_env("static-tex");
    let ac388 = catalog::builtin_color("ac-388ev").unwrap();
    let hash = ac388.tex.as_str();
    assert_eq!(hash, "8b58d7596b88c631");
    let expected_bytes = catalog::texture(hash).unwrap();
    assert!(expected_bytes.len() >= 12);
    assert_eq!(&expected_bytes[0..4], b"RIFF");
    assert_eq!(&expected_bytes[8..12], b"WEBP");
    let etag = format!("\"{hash}\"");

    // 1. Serving both <hash>.webp and <hash> returns 200 OK with immutable cache, ETag & security headers.
    for uri in [format!("/static/tex/{hash}.webp"), format!("/static/tex/{hash}")] {
        let (res, body) = http_call(&env.local, "GET", &uri, &[], "").await;
        assert_eq!(res.status(), StatusCode::OK, "GET {uri}");
        assert_eq!(hdr_str(&res, "content-type"), "image/webp");
        assert_eq!(hdr_str(&res, "cache-control"), "public, max-age=31536000, immutable");
        assert_eq!(hdr_str(&res, "etag"), etag);
        assert_eq!(hdr_str(&res, "x-content-type-options"), "nosniff");
        assert!(hdr_str(&res, "content-security-policy").contains("img-src 'self'"));
        assert_eq!(hdr_str(&res, "referrer-policy"), "same-origin");
        assert_eq!(body.as_slice(), expected_bytes);
    }

    // 2. RFC 9110 §13.1.2 If-None-Match hits -> 304 Not Modified with ETag + Cache-Control + empty body.
    let weak_etag = format!("W/{etag}");
    let comma_list = format!("\"0000000000000000\", {etag}, \"ffffffffffffffff\"");
    let spaced_comma = format!("{etag} , \"ffffffffffffffff\"");
    let quoted_comma_weak = format!("\"a,b\", W/{etag}");
    let star_spaced_comma = "* , \"0000000000000000\"";
    let hit_cases: Vec<Vec<(&str, &str)>> = vec![
        vec![("if-none-match", etag.as_str())],
        vec![("if-none-match", weak_etag.as_str())],
        vec![("if-none-match", comma_list.as_str())],
        vec![("if-none-match", spaced_comma.as_str())],
        vec![("if-none-match", quoted_comma_weak.as_str())],
        vec![("if-none-match", "*")],
        vec![("if-none-match", star_spaced_comma)],
        vec![
            ("if-none-match", "\"0000000000000000\""),
            ("if-none-match", etag.as_str()),
        ],
    ];
    let tex_url = format!("/static/tex/{hash}.webp");
    for hdrs in &hit_cases {
        let (res, body) = http_call(&env.local, "GET", &tex_url, hdrs, "").await;
        assert_eq!(res.status(), StatusCode::NOT_MODIFIED, "expected 304 for {hdrs:?}");
        assert!(body.is_empty(), "304 body must be empty for {hdrs:?}");
        assert_eq!(hdr_str(&res, "etag"), etag);
        assert_eq!(hdr_str(&res, "cache-control"), "public, max-age=31536000, immutable");
        assert_eq!(hdr_str(&res, "x-content-type-options"), "nosniff");
    }

    // 3. RFC 9110 If-None-Match misses (including strict whitespace delimiter rejection) -> 200 OK.
    let lower_weak = format!("w/{etag}");
    let spaced_weak = format!("W/ {etag}");
    let trailing_junk = format!("{etag}junk");
    let spaced_junk = format!("{etag} junk");
    let unclosed = format!("\"{hash}");
    for miss in [
        "\"0000000000000000\"",
        hash,
        lower_weak.as_str(),
        spaced_weak.as_str(),
        trailing_junk.as_str(),
        spaced_junk.as_str(),
        "* junk",
        "*junk",
        unclosed.as_str(),
    ] {
        let (res, body) = http_call(&env.local, "GET", &tex_url, &[("if-none-match", miss)], "").await;
        assert_eq!(res.status(), StatusCode::OK, "expected 200 miss for If-None-Match: {miss}");
        assert_eq!(body.as_slice(), expected_bytes);
    }

    // 4. Invalid / unknown / traversal paths -> 404 Not Found (even with If-None-Match: *).
    let upper = hash.to_ascii_uppercase();
    let bad_urls = [
        "/static/tex/0000000000000000.webp".to_string(),
        format!("/static/tex/{upper}.webp"),
        format!("/static/tex/{hash}.png"),
        format!("/static/tex/{hash}.WEBP"),
        format!("/static/tex/{hash}.webp.webp"),
        "/static/tex/..%2Ftextures.pack".to_string(),
        "/static/tex/../../etc/passwd".to_string(),
        "/static/tex/.webp".to_string(),
        "/static/tex/abc".to_string(),
    ];
    for url in &bad_urls {
        let (res, _) = http_call(&env.local, "GET", url, &[], "").await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "expected 404 for {url}");
    }
    let (res_missing_star, _) = http_call(
        &env.local,
        "GET",
        "/static/tex/0000000000000000.webp",
        &[("if-none-match", "*")],
        "",
    )
    .await;
    assert_eq!(
        res_missing_star.status(),
        StatusCode::NOT_FOUND,
        "missing texture with If-None-Match: * must return 404, not 304"
    );

    // 5. Unauthenticated LAN access to /static/tex/{file} succeeds (inherits /static/ auth bypass).
    let (lan_res, lan_body) = http_call(&env.lan, "GET", &tex_url, &[], "").await;
    assert_eq!(lan_res.status(), StatusCode::OK);
    assert_eq!(lan_body.as_slice(), expected_bytes);
}

#[tokio::test]
async fn api_colors_schema_etag_caching_mutation_and_lan_auth() {
    use axum::http::StatusCode;
    use serde_json::{Value, json};

    let env = http_env("api-colors");

    // 1. Initial GET /api/colors: 200 OK, exact headers, exact 8-key JSON schema & 17-tuple rows.
    let (res, body) = http_call(&env.local, "GET", "/api/colors", &[], "").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(hdr_str(&res, "content-type"), "application/json");
    let cc = hdr_str(&res, "cache-control");
    assert_eq!(cc, "private, max-age=60, must-revalidate");
    assert!(!cc.contains("no-store"));
    assert_eq!(hdr_str(&res, "x-content-type-options"), "nosniff");
    assert!(!hdr_str(&res, "content-security-policy").is_empty());
    assert_eq!(hdr_str(&res, "referrer-policy"), "same-origin");

    let payload: Value = serde_json::from_slice(&body).unwrap();
    let obj = payload.as_object().unwrap();
    let keys: HashSet<&str> = obj.keys().map(String::as_str).collect();
    let expected_keys: HashSet<&str> = [
        "rev",
        "brands",
        "surfaces",
        "patterns",
        "aliases",
        "defaultColor",
        "defaultWhite",
        "colors",
    ]
    .into_iter()
    .collect();
    assert_eq!(keys, expected_keys);

    let rev1 = payload["rev"].as_i64().unwrap();
    let etag1 = format!("\"c-{rev1}\"");
    assert_eq!(hdr_str(&res, "etag"), etag1);
    assert_eq!(
        payload["brands"],
        json!(["An Cường", "Minh Long", "Mộc Phát", "Ba Thanh", "Xưởng"])
    );
    assert_eq!(
        payload["surfaces"],
        json!([
            ["melamine", "Melamine"],
            ["laminate", "Laminate"],
            ["acrylic", "Acrylic"],
            ["veneer", "Veneer"],
            ["khac", "Khác"]
        ])
    );
    assert_eq!(
        payload["patterns"],
        json!([
            ["go", "Vân gỗ"],
            ["", "Đơn sắc"],
            ["da", "Vân đá"],
            ["betong", "Bê tông"],
            ["vai", "Vân vải"],
            ["kl", "Kim loại"]
        ])
    );
    let aliases = payload["aliases"].as_object().unwrap();
    assert_eq!(aliases.len(), 47);
    for (k, v) in catalog::legacy_alias_map() {
        assert_eq!(aliases.get(k).and_then(Value::as_str), Some(v.as_str()));
    }
    assert_eq!(payload["defaultColor"], "ac-388ev");
    assert_eq!(payload["defaultWhite"], "ac-101sh");

    let colors = payload["colors"].as_array().unwrap();
    assert_eq!(colors.len(), 3_243);
    for row in colors {
        let arr = row.as_array().unwrap();
        assert_eq!(arr.len(), 17);
        assert!(arr[3].as_u64().unwrap() < 5);
        assert!(arr[4].as_u64().unwrap() < 5);
        assert!(matches!(arr[9].as_u64().unwrap(), 0..=2));
        assert!(matches!(arr[14].as_i64().unwrap(), -1..=1));
    }
    // Spot-check featured tuples: colors[0] (ac-388ev) and colors[3] (ac-parc01).
    let c0 = colors[0].as_array().unwrap();
    assert_eq!(c0[0], "ac-388ev");
    assert_eq!(c0[1], "MS 388 EV");
    assert_eq!(c0[3], 0);
    assert_eq!(c0[4], 0);
    assert_eq!(c0[5], "go");
    assert_eq!(c0[6], "#988265");
    assert_eq!(c0[7], "matte");
    assert_eq!(c0[8], "8b58d7596b88c631");
    assert_eq!(c0[9], 2);
    assert_eq!(c0[10], "mdf17v");
    assert_eq!(c0[11], "pvc1");
    assert_eq!(c0[12], 740_000);
    assert_eq!(c0[13], 3_000);
    assert_eq!(c0[14], 1);
    assert_eq!(c0[15], "Vân gỗ");
    assert_eq!(c0[16], "Melamine");

    let c3 = colors[3].as_array().unwrap();
    assert_eq!(c3[0], "ac-parc01");
    assert_eq!(c3[3], 0);
    assert_eq!(c3[4], 2); // acrylic
    assert_eq!(c3[7], "gloss");
    assert_eq!(c3[8], "");
    assert_eq!(c3[9], 0);
    assert_eq!(c3[10], "acr18");
    assert_eq!(c3[11], "acr");
    assert_eq!(c3[12], 2_050_000);
    assert_eq!(c3[13], 9_500);
    assert_eq!(c3[14], 0);

    // 2. If-None-Match hits -> 304 Not Modified keeping private cache header (not no-store).
    let weak = format!("W/{etag1}");
    let list = format!("\"c-0\", {etag1}");
    for inm in [etag1.as_str(), weak.as_str(), list.as_str(), "*"] {
        let (r304, b304) = http_call(&env.local, "GET", "/api/colors", &[("if-none-match", inm)], "").await;
        assert_eq!(r304.status(), StatusCode::NOT_MODIFIED, "inm={inm}");
        assert!(b304.is_empty());
        assert_eq!(hdr_str(&r304, "etag"), etag1);
        assert_eq!(hdr_str(&r304, "cache-control"), "private, max-age=60, must-revalidate");
    }

    // Mismatched / malformed If-None-Match -> 200 OK.
    let junk_etag = format!("{etag1} junk");
    for miss in ["\"c-999999\"", junk_etag.as_str(), "* junk"] {
        let (r200, _) = http_call(&env.local, "GET", "/api/colors", &[("if-none-match", miss)], "").await;
        assert_eq!(r200.status(), StatusCode::OK, "expected 200 for {miss}");
    }

    // 3. Mutating library via POST /bang-gia bumps rev & invalidates ETag; empty brand -> idx 4; custom brand -> idx 5.
    let (add_res, _) = http_call(&env.local, "POST", "/bang-gia?nhom=mau-van", &[], "op=act&k=add%3Acolor&v=").await;
    assert_eq!(add_res.status(), StatusCode::OK);

    let (res2, body2) = http_call(&env.local, "GET", "/api/colors", &[("if-none-match", etag1.as_str())], "").await;
    assert_eq!(res2.status(), StatusCode::OK, "old ETag must not return 304 after library mutation");
    let p2: Value = serde_json::from_slice(&body2).unwrap();
    let rev2 = p2["rev"].as_i64().unwrap();
    assert!(rev2 > rev1);
    let etag2 = format!("\"c-{rev2}\"");
    assert_eq!(hdr_str(&res2, "etag"), etag2);
    assert_ne!(etag2, etag1);
    let c2 = p2["colors"].as_array().unwrap();
    assert_eq!(c2.len(), 3_244);
    assert_eq!(p2["brands"].as_array().unwrap().len(), 5);
    let added = c2
        .iter()
        .find(|row| !catalog::has_builtin_id(row[0].as_str().unwrap()))
        .expect("newly added workshop color");
    let new_id = added[0].as_str().unwrap().to_string();
    assert_eq!(added[3], 0, "add:color defaults brand to An Cường (index 0)");
    assert_eq!(added[4], 0, "add:color defaults surface to melamine (index 0)");

    // Clearing brand and surface maps empty brand -> index 4 ("Xưởng") and empty surface -> index 4 ("khac").
    for (field, val) in [("brand", ""), ("surface", "")] {
        let (r_clr, _) = http_call(
            &env.local,
            "POST",
            "/bang-gia?nhom=mau-van",
            &[],
            format!("op=set&k={}&v={}", form_enc(&format!("color.{new_id}.{field}")), form_enc(val)),
        )
        .await;
        assert_eq!(r_clr.status(), StatusCode::OK);
    }
    let (res_empty, body_empty) = http_call(&env.local, "GET", "/api/colors", &[("if-none-match", etag2.as_str())], "").await;
    assert_eq!(res_empty.status(), StatusCode::OK);
    let p_empty: Value = serde_json::from_slice(&body_empty).unwrap();
    let rev_empty = p_empty["rev"].as_i64().unwrap();
    assert!(rev_empty > rev2);
    let etag_empty = format!("\"c-{rev_empty}\"");
    assert_eq!(p_empty["brands"].as_array().unwrap().len(), 5);
    let row_empty = p_empty["colors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row[0] == new_id.as_str())
        .unwrap();
    assert_eq!(row_empty[3], 4, "empty brand must map to index 4 (Xưởng)");
    assert_eq!(row_empty[4], 4, "empty surface must map to index 4 (khac)");

    // Edit brand to custom "KES" and surface to "khac" -> brands[5] == "KES".
    let (ed1, _) = http_call(
        &env.local,
        "POST",
        "/bang-gia?nhom=mau-van",
        &[],
        format!("op=set&k={}&v={}", form_enc(&format!("color.{new_id}.brand")), form_enc("KES")),
    )
    .await;
    assert_eq!(ed1.status(), StatusCode::OK);
    let (ed2, _) = http_call(
        &env.local,
        "POST",
        "/bang-gia?nhom=mau-van",
        &[],
        format!("op=set&k={}&v={}", form_enc(&format!("color.{new_id}.surface")), form_enc("khac")),
    )
    .await;
    assert_eq!(ed2.status(), StatusCode::OK);

    let (res3, body3) = http_call(&env.local, "GET", "/api/colors", &[("if-none-match", etag_empty.as_str())], "").await;
    assert_eq!(res3.status(), StatusCode::OK);
    let p3: Value = serde_json::from_slice(&body3).unwrap();
    assert!(p3["rev"].as_i64().unwrap() > rev_empty);
    assert_eq!(p3["brands"].as_array().unwrap().len(), 6);
    assert_eq!(p3["brands"][5], "KES");
    let edited = p3["colors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row[0] == new_id.as_str())
        .unwrap();
    assert_eq!(edited[3], 5);
    assert_eq!(edited[4], 4);

    // Explicit brand "Xưởng" maps to existing index 4 without duplicating.
    let (ed3, _) = http_call(
        &env.local,
        "POST",
        "/bang-gia?nhom=mau-van",
        &[],
        format!("op=set&k={}&v={}", form_enc(&format!("color.{new_id}.brand")), form_enc("Xưởng")),
    )
    .await;
    assert_eq!(ed3.status(), StatusCode::OK);
    let (_, body4) = http_call(&env.local, "GET", "/api/colors", &[], "").await;
    let p4: Value = serde_json::from_slice(&body4).unwrap();
    assert_eq!(p4["brands"].as_array().unwrap().len(), 5);
    let edited4 = p4["colors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row[0] == new_id.as_str())
        .unwrap();
    assert_eq!(edited4[3], 4);

    // 4. Security & Cache-Control isolation: other routes & 405 keep no-store; LAN auth enforced.
    for path in ["/", "/bang-gia"] {
        let (r, _) = http_call(&env.local, "GET", path, &[], "").await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(hdr_str(&r, "cache-control"), "no-store", "{path} must remain no-store");
    }
    let (post_api, _) = http_call(&env.local, "POST", "/api/colors", &[], "").await;
    assert_eq!(post_api.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(hdr_str(&post_api, "cache-control"), "no-store");

    // Unauthenticated LAN GET /api/colors -> 303 redirect to /dang-nhap.
    let (lan_unauth, _) = http_call(&env.lan, "GET", "/api/colors", &[], "").await;
    assert_eq!(lan_unauth.status(), StatusCode::SEE_OTHER);
    assert_eq!(hdr_str(&lan_unauth, "location"), "/dang-nhap");

    // Enable LAN password, log in over LAN, verify authenticated LAN GET /api/colors succeeds.
    let (set_lan, _) = http_call(&env.local, "POST", "/cai-dat/mang", &[], "lan=1&password=matkhau123").await;
    assert_eq!(set_lan.status(), StatusCode::OK);
    let (login_res, _) = http_call(&env.lan, "POST", "/dang-nhap", &[], "password=matkhau123").await;
    assert_eq!(login_res.status(), StatusCode::SEE_OTHER);
    let cookie = hdr_str(&login_res, "set-cookie")
        .split(';')
        .next()
        .expect("phien cookie");
    assert!(cookie.starts_with("phien="));

    let (lan_ok, lan_body) = http_call(&env.lan, "GET", "/api/colors", &[("cookie", cookie)], "").await;
    assert_eq!(lan_ok.status(), StatusCode::OK);
    assert_eq!(hdr_str(&lan_ok, "cache-control"), "private, max-age=60, must-revalidate");
    let lan_json: Value = serde_json::from_slice(&lan_body).unwrap();
    assert_eq!(hdr_str(&lan_ok, "etag"), format!("\"c-{}\"", lan_json["rev"].as_i64().unwrap()));
}

#[tokio::test]
async fn design_data_route_emits_color_aliases_defaults_and_9_element_finishes() {
    use axum::http::StatusCode;
    use serde_json::{Value, json};

    let env = http_env("design-data");
    let (create_res, _) = http_call(&env.local, "POST", "/thiet-ke", &[], "op=act&k=sample&v=").await;
    assert_eq!(create_res.status(), StatusCode::OK);
    assert_eq!(hdr_str(&create_res, "x-goto"), "/thiet-ke/1");

    let (res, body) = http_call(&env.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(hdr_str(&res, "cache-control"), "no-store");

    let data: Value = serde_json::from_slice(&body).unwrap();
    let aliases = data["colorAliases"].as_object().unwrap();
    assert_eq!(aliases.len(), 47);
    assert_eq!(aliases.get("soi").and_then(Value::as_str), Some("ac-388ev"));
    assert_eq!(aliases.get("trang").and_then(Value::as_str), Some("ac-101sh"));
    assert_eq!(aliases.get("xanh-reu").and_then(Value::as_str), Some("ac-mel-ms-216-zn"));
    for (k, v) in catalog::legacy_alias_map() {
        assert_eq!(aliases.get(k).and_then(Value::as_str), Some(v.as_str()));
    }
    assert_eq!(data["defaultColor"], "ac-388ev");
    assert_eq!(data["defaultWhite"], "ac-101sh");
    assert_eq!(data["colorsUrl"], "/api/colors");

    let finishes = data["finishes"].as_array().unwrap();
    assert_eq!(finishes.len(), 3_243);
    for f in finishes {
        assert_eq!(f.as_array().unwrap().len(), 9);
    }
    assert_eq!(
        finishes[0],
        json!([
            "ac-388ev",
            "MS 388 EV · Sồi tự nhiên · Santana Oak",
            "#988265",
            "go",
            "Vân gỗ",
            "melamine",
            "matte",
            "8b58d7596b88c631",
            2
        ])
    );
    let ac101 = finishes.iter().find(|f| f[0] == "ac-101sh").unwrap();
    assert_eq!(ac101[5], "melamine");
    assert_eq!(ac101[6], "matte");
    assert_eq!(ac101[7], "");
    assert_eq!(ac101[8], 0);

    // Sample apartment objects in /du-lieu must all use genuine M1 brand SKUs.
    let objects = data["design"]["objects"].as_array().unwrap();
    assert!(!objects.is_empty());
    let mut saw_bep_duoi = false;
    for o in objects {
        let c = o["color"].as_str().unwrap();
        assert!(catalog::has_builtin_id(c), "non-builtin color in sample: {c}");
        assert!(catalog::legacy_alias(c).is_none(), "legacy color in sample: {c}");
        let c2 = o["color2"].as_str().unwrap_or("");
        if !c2.is_empty() {
            assert!(catalog::has_builtin_id(c2), "non-builtin color2 in sample: {c2}");
            assert!(catalog::legacy_alias(c2).is_none(), "legacy color2 in sample: {c2}");
        }
        if o["product"]["id"].as_str() == Some("bep-duoi") {
            assert_eq!(c, "ac-mel-ms-216-zn");
            assert_eq!(c2, "ac-101sh");
            saw_bep_duoi = true;
        }
    }
    assert!(saw_bep_duoi);

    // Empty-book fallback in /du-lieu also emits 9-element finishes tuples cleanly.
    let empty_dir = temp_dir("design-data-empty-book");
    let store = Store::open(&empty_dir).unwrap();
    let mut lib = store.library().unwrap();
    lib.book.colors.clear();
    store.save_library(&lib).unwrap();
    let empty_env = http_env_with_store(empty_dir, store);
    let (cr2, _) = http_call(&empty_env.local, "POST", "/thiet-ke", &[], "op=act&k=sample&v=").await;
    assert_eq!(cr2.status(), StatusCode::OK);
    let (r_empty, b_empty) = http_call(&empty_env.local, "GET", "/thiet-ke/1/du-lieu", &[], "").await;
    assert_eq!(r_empty.status(), StatusCode::OK);
    let d_empty: Value = serde_json::from_slice(&b_empty).unwrap();
    let f_empty = d_empty["finishes"].as_array().unwrap();
    assert_eq!(f_empty.len(), 47);
    for f in f_empty {
        let arr = f.as_array().unwrap();
        assert_eq!(arr.len(), 9);
        assert_eq!(arr[5], "");
        assert_eq!(arr[6], "");
        assert_eq!(arr[7], "");
        assert_eq!(arr[8], 0);
    }
}

#[tokio::test]
async fn group_query_deserialization_and_library_route_compat() {
    use axum::{extract::Query, http::{StatusCode, Uri}};
    use baogia::web::Group;

    let parse = |uri: &str| -> Group {
        let u: Uri = uri.parse().unwrap();
        Query::<Group>::try_from_uri(&u).unwrap().0
    };

    // 1. Legacy query params: new fields default to empty / 0.
    let g1 = parse("/bang-gia?nhom=mau-van&loai=V%C3%A2n%20g%E1%BB%97&q=soi&sel=ac-388ev");
    assert_eq!(g1.nhom, "mau-van");
    assert_eq!(g1.loai, "Vân gỗ");
    assert_eq!(g1.q, "soi");
    assert_eq!(g1.sel, "ac-388ev");
    assert_eq!(g1.hang, "");
    assert_eq!(g1.bm, "");
    assert_eq!(g1.van, "");
    assert_eq!(g1.gia, "");
    assert_eq!(g1.p, 0);

    // 2. Full new filter + pagination query params.
    let g2 = parse("/bang-gia?nhom=mau-van&hang=An%20C%C6%B0%E1%BB%9Dng&bm=melamine&van=go&gia=1&p=3");
    assert_eq!(g2.nhom, "mau-van");
    assert_eq!(g2.hang, "An Cường");
    assert_eq!(g2.bm, "melamine");
    assert_eq!(g2.van, "go");
    assert_eq!(g2.gia, "1");
    assert_eq!(g2.p, 3);

    // 3. Tolerant p deserialization: zero, empty, negative, garbage, large, overflow -> NEVER 400.
    assert_eq!(parse("/bang-gia?p=0").p, 0);
    assert_eq!(parse("/bang-gia?p=").p, 0);
    assert_eq!(parse("/bang-gia?p=-5").p, 0);
    assert_eq!(parse("/bang-gia?p=abc").p, 0);
    assert_eq!(parse("/bang-gia?p=9999").p, 9999);
    assert_eq!(parse("/bang-gia?p=99999999999999999999999999999").p, usize::MAX);

    // 4. Live router /bang-gia accepts all new and malformed p query strings with 200 OK.
    let env = http_env("group-query");
    for uri in [
        "/bang-gia?nhom=mau-van&hang=An%20C%C6%B0%E1%BB%9Dng&bm=melamine&van=go&gia=1&p=",
        "/bang-gia?nhom=mau-van&hang=An%20C%C6%B0%E1%BB%9Dng&bm=melamine&van=go&gia=1&p=abc",
        "/bang-gia?nhom=mau-van&p=-1",
        "/bang-gia?nhom=mau-van&p=2",
        "/bang-gia?nhom=mau-van&p=99999999999999999999999999999",
    ] {
        let (res, _) = http_call(&env.local, "GET", uri, &[], "").await;
        assert_eq!(res.status(), StatusCode::OK, "GET {uri}");
    }
}

#[tokio::test]
async fn production_plan_canonical_merging_and_web_production_drawings_aliases() {
    use axum::http::StatusCode;
    use baogia::{production, xlsx};
    use calamine::{Data, Reader, Xlsx};

    let lib = seed::library();
    let tu_ao = lib.products.iter().find(|p| p.id == "tu-ao").unwrap();

    // Build a raw saved Quote (bypassing design::item_of) mixing legacy "soi"/"trang" and canonical "ac-388ev"/"ac-101sh",
    // including Cabin Zone override, PanelEdit override, and ExtraPanel override.
    let mut item1 = edit::item_from(tu_ao, 10);
    item1.name = "Tủ áo legacy".into();
    item1.colors = ["soi".into(), "trang".into()];
    item1.spec.front = "mdf17v".into();
    item1.spec.carcass = "mdf17t".into();
    item1.spec.back = "mdf9".into();
    item1.spec.edge = "pvc1".into();
    item1.spec.front_edge = "pvc1".into();
    item1.spec.cabins = vec![
        Cabin {
            w: 900,
            zones: vec![Zone {
                kind: ZoneKind::Door,
                n: 2,
                front_color: "soi".into(),
                ..Zone::default()
            }],
            ..Cabin::default()
        },
        Cabin {
            repeat: true,
            zones: vec![Zone {
                kind: ZoneKind::Door,
                n: 2,
                ..Zone::default()
            }],
            ..Cabin::default()
        },
    ];
    let x_pre = calc::explode(&item1.spec, item1.w, item1.d, item1.h, &lib.book);
    let door_key = x_pre
        .panels
        .iter()
        .find(|p| p.name == "Cánh tủ")
        .expect("door panel")
        .key
        .clone();
    item1.spec.panel_edits.insert(
        door_key,
        PanelEdit {
            board: "mdf17v".into(),
            color: "ac-388ev".into(),
            edge: "pvc1".into(),
            band: None,
            pad: [0; 4],
            shift: [0; 3],
            flip_grain: false,
            omit: false,
            note: "Cánh sửa màu hãng".into(),
        },
    );
    item1.spec.extra_panels.push(ExtraPanel {
        name: "Tấm nẹp bổ sung legacy".into(),
        board: "mdf17v".into(),
        color: "soi".into(),
        edge: "pvc1".into(),
        band: [true, true, false, false],
        o: [-50, 0, 500],
        size: [2000, 80],
        ax: [1, 0],
        front: true,
        note: "Nẹp legacy soi".into(),
    });

    let mut item2 = edit::item_from(tu_ao, 11);
    item2.name = "Tủ áo hãng".into();
    item2.colors = ["ac-388ev".into(), "ac-101sh".into()];
    item2.spec.front = "mdf17v".into();
    item2.spec.carcass = "mdf17t".into();
    item2.spec.back = "mdf9".into();
    item2.spec.edge = "pvc1".into();
    item2.spec.front_edge = "pvc1".into();

    let dir = temp_dir("prod-drawings-http");
    let store = Store::open(&dir).unwrap();
    let persist_quote = |sections: Vec<Section>, book: PriceBook| -> (i64, Quote) {
        let id = store.create().unwrap();
        let mut q = store.load(id).unwrap().unwrap();
        q.sections = sections;
        q.book = book;
        q.next_id = 20;
        store.save(&q).unwrap();
        (id, q)
    };

    let (id_merged, q) = persist_quote(
        vec![Section {
            id: 1,
            name: "Phòng ngủ".into(),
            items: vec![item1.clone(), item2.clone()],
            room: None,
        }],
        lib.book.clone(),
    );

    // 1. Canonical merging in production::plan + xlsx::production.
    let qc = calc::calc_quote(&q);
    let prod = production::plan(&q, &qc);
    assert_eq!(prod.units.len(), 2);
    assert_eq!(prod.units[0].color_ids, ["ac-388ev", "ac-101sh"]);
    assert_eq!(prod.units[1].color_ids, ["ac-388ev", "ac-101sh"]);

    let mdf17v: Vec<_> = prod.boards.iter().filter(|b| b.board.id == "mdf17v").collect();
    assert_eq!(mdf17v.len(), 1, "legacy soi + canonical ac-388ev must merge into 1 mdf17v BoardPlan");
    assert_eq!(mdf17v[0].color_id, "ac-388ev");
    assert!(mdf17v[0].title().contains("An Cường MS 388 EV"), "{}", mdf17v[0].title());
    assert_eq!(mdf17v[0].unit_price, 740_000);
    assert!(mdf17v[0].grain);

    let mdf17t: Vec<_> = prod.boards.iter().filter(|b| b.board.id == "mdf17t").collect();
    assert_eq!(mdf17t.len(), 1, "legacy trang + canonical ac-101sh must merge into 1 mdf17t BoardPlan");
    assert_eq!(mdf17t[0].color_id, "ac-101sh");
    assert!(mdf17t[0].title().contains("An Cường MS 101 SH"), "{}", mdf17t[0].title());
    assert_eq!(mdf17t[0].unit_price, 640_000);
    assert!(!mdf17t[0].grain);

    let mdf9: Vec<_> = prod.boards.iter().filter(|b| b.board.id == "mdf9").collect();
    assert_eq!(mdf9.len(), 1);
    assert_eq!(mdf9[0].color_id, "");
    assert_eq!(mdf9[0].color, None);

    let pvc1: Vec<_> = prod.edges.iter().filter(|e| e.edge.id == "pvc1").collect();
    assert_eq!(pvc1.len(), 2, "expected exactly 2 merged EdgePlans (ac-101sh and ac-388ev)");
    let e388 = pvc1.iter().find(|e| e.color_id == "ac-388ev").expect("merged ac-388ev edge");
    let e101 = pvc1.iter().find(|e| e.color_id == "ac-101sh").expect("merged ac-101sh edge");
    assert_eq!(e388.unit_price, 3_000);
    assert_eq!(e101.unit_price, 2_500);

    // xlsx::production produces exactly 1 MS 388 EV board row and 1 MS 101 SH board row in Vật tư sheet.
    let xlsx_bytes = xlsx::production(&q, &prod).unwrap();
    let mut wb: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(xlsx_bytes)).unwrap();
    let sheet = wb.worksheet_range("Vật tư").unwrap();
    let board_rows_matching = |needle: &str| -> Vec<(i64, i64)> {
        sheet
            .rows()
            .filter(|r| {
                let c0 = r[0].to_string();
                c0.contains("MDF") && c0.contains(needle)
            })
            .map(|r| {
                let num = |c: &Data| match c {
                    Data::Float(f) => *f as i64,
                    Data::Int(i) => *i,
                    other => panic!("unexpected xlsx cell {other:?}"),
                };
                (num(&r[3]), num(&r[4]))
            })
            .collect()
    };
    assert_eq!(board_rows_matching("MS 388 EV"), vec![(740_000, mdf17v[0].purchase())]);
    assert_eq!(board_rows_matching("MS 101 SH"), vec![(640_000, mdf17t[0].purchase())]);

    // 2. Exact-first custom legacy "soi" stays separate from "ac-388ev" in both BoardPlan & EdgePlan.
    let mut custom_book = lib.book.clone();
    custom_book.colors.insert(
        0,
        BoardColor {
            id: "soi".into(),
            name: "Sồi xưởng riêng".into(),
            group: "Vân gỗ".into(),
            hex: "#b58b55".into(),
            pattern: "go".into(),
            board: "mdf17v".into(),
            edge: "pvc1".into(),
            price: 880_000,
            edge_price: 4_500,
            grain: Some(true),
            ..BoardColor::default()
        },
    );
    let (id_custom, q_custom) = persist_quote(q.sections.clone(), custom_book);
    let qc_custom = calc::calc_quote(&q_custom);
    let prod_custom = production::plan(&q_custom, &qc_custom);
    let mdf17v_custom: Vec<_> = prod_custom.boards.iter().filter(|b| b.board.id == "mdf17v").collect();
    assert_eq!(mdf17v_custom.len(), 2, "custom legacy soi must stay separate from ac-388ev");
    assert_eq!(
        mdf17v_custom.iter().find(|b| b.color_id == "soi").unwrap().unit_price,
        880_000
    );
    assert_eq!(
        mdf17v_custom.iter().find(|b| b.color_id == "ac-388ev").unwrap().unit_price,
        740_000
    );
    let e_soi = prod_custom.edges.iter().find(|e| e.edge.id == "pvc1" && e.color_id == "soi").unwrap();
    let e_388c = prod_custom.edges.iter().find(|e| e.edge.id == "pvc1" && e.color_id == "ac-388ev").unwrap();
    assert_eq!(e_soi.unit_price, 4_500);
    assert_eq!(e_388c.unit_price, 3_000);

    // 3. HTTP /bao-gia/{id}/san-xuat & /bao-gia/{id}/ban-ve (normal merged, custom legacy, deleted target, grain arrows).
    let make_single_sections = |board: &str, color: &str| -> Vec<Section> {
        let mut it = edit::item_from(tu_ao, 10);
        it.colors = [color.into(), color.into()];
        it.spec.front = board.into();
        it.spec.carcass = board.into();
        it.spec.back = "mdf9".into();
        vec![Section {
            id: 1,
            name: "Test".into(),
            items: vec![it],
            room: None,
        }]
    };

    // Deleted target quote in isolated Store where workshop deleted ac-388ev from BOTH library and quote book.
    let del_dir = temp_dir("prod-drawings-deleted-target");
    let del_store = Store::open(&del_dir).unwrap();
    let mut del_lib = del_store.library().unwrap();
    del_lib.book.colors.retain(|c| c.id != "ac-388ev");
    del_store.save_library(&del_lib).unwrap();
    let mut del_sections = make_single_sections("mdf17v", "soi");
    del_sections[0].items[0].spec.extra_panels.push(ExtraPanel {
        name: "Nẹp soi dự phòng".into(),
        board: "mdf17v".into(),
        color: "soi".into(),
        edge: "pvc1".into(),
        band: [true, true, false, false],
        o: [-50, 0, 500],
        size: [1800, 80],
        ax: [1, 0],
        front: true,
        note: String::new(),
    });
    let id_deleted = del_store.create().unwrap();
    let mut q_del = del_store.load(id_deleted).unwrap().unwrap();
    q_del.sections = del_sections;
    q_del.book = del_lib.book.clone();
    q_del.next_id = 20;
    del_store.save(&q_del).unwrap();
    let del_env = http_env_with_store(del_dir, del_store);

    let (id_tb_leg, _) = persist_quote(make_single_sections("mdf17t", "tan-bi"), lib.book.clone());
    let (id_tb_sku, _) = persist_quote(make_single_sections("mdf17t", "mp-mel-mh202"), lib.book.clone());
    let (id_xr_leg, _) = persist_quote(make_single_sections("mdf17v", "xanh-reu"), lib.book.clone());
    let (id_xr_sku, _) = persist_quote(make_single_sections("mdf17v", "ac-mel-ms-216-zn"), lib.book.clone());

    let env = http_env_with_store(dir, store);

    // Merged normal quote /san-xuat & /ban-ve
    let (r_sp, b_sp) = http_call(&env.local, "GET", &format!("/bao-gia/{id_merged}/san-xuat"), &[], "").await;
    assert_eq!(r_sp.status(), StatusCode::OK);
    let html_sp = String::from_utf8(b_sp).unwrap();
    assert!(html_sp.contains("#988265"), "must render live ac-388ev hex swatch");
    assert!(html_sp.contains("An Cường MS 388 EV"));
    assert!(html_sp.contains("data-buy-key=\"e:pvc1:ac-388ev\""));
    assert!(!html_sp.contains("data-buy-key=\"e:pvc1:soi\""));
    assert!(!html_sp.contains("Vân sồi sáng"));

    let (r_bv, b_bv) = http_call(&env.local, "GET", &format!("/bao-gia/{id_merged}/ban-ve?all=1"), &[], "").await;
    assert_eq!(r_bv.status(), StatusCode::OK);
    let html_bv = String::from_utf8(b_bv).unwrap();
    assert!(html_bv.contains("An Cường MS 388 EV"));
    // Per-panel ExtraPanel ("Tấm nẹp bổ sung legacy") must also render full brand SKU title ("An Cường MS 388 EV"), not short_label without brand.
    let extra_idx = html_bv.find("Tấm nẹp bổ sung legacy").expect("extra panel row in drawings");
    let extra_row_end = html_bv[extra_idx..].find("</tr>").unwrap();
    assert!(
        html_bv[extra_idx..extra_idx + extra_row_end].contains("An Cường MS 388 EV"),
        "per-panel override row must display full brand SKU display_name"
    );

    // Custom legacy quote /san-xuat shows BOTH swatches & BOTH edge buy-keys.
    let (r_cs, b_cs) = http_call(&env.local, "GET", &format!("/bao-gia/{id_custom}/san-xuat"), &[], "").await;
    assert_eq!(r_cs.status(), StatusCode::OK);
    let html_cs = String::from_utf8(b_cs).unwrap();
    assert!(html_cs.contains("#b58b55"));
    assert!(html_cs.contains("#988265"));
    assert!(html_cs.contains("data-buy-key=\"e:pvc1:soi\""));
    assert!(html_cs.contains("data-buy-key=\"e:pvc1:ac-388ev\""));

    // Deleted target quote /san-xuat & /ban-ve gracefully fall back to scene::finish_hex & scene::finish_name.
    let (r_ds, b_ds) = http_call(&del_env.local, "GET", &format!("/bao-gia/{id_deleted}/san-xuat"), &[], "").await;
    assert_eq!(r_ds.status(), StatusCode::OK);
    let html_ds = String::from_utf8(b_ds).unwrap();
    assert!(html_ds.contains("#c8a06c"), "deleted target must fall back to scene::finish_hex(\"soi\")");
    assert!(html_ds.contains("vân sồi sáng"), "deleted target must fall back to scene::finish_name(\"soi\")");

    let (r_dbv, b_dbv) = http_call(&del_env.local, "GET", &format!("/bao-gia/{id_deleted}/ban-ve?all=1"), &[], "").await;
    assert_eq!(r_dbv.status(), StatusCode::OK);
    let html_dbv = String::from_utf8(b_dbv).unwrap();
    assert!(html_dbv.contains("vân sồi sáng"));
    let nep_idx = html_dbv.find("Nẹp soi dự phòng").expect("deleted-target extra panel row");
    let nep_end = html_dbv[nep_idx..].find("</tr>").unwrap();
    assert!(html_dbv[nep_idx..nep_idx + nep_end].contains("vân sồi sáng"));

    // Grain arrow parity in drill_svg ("chiều vân"):
    let (_, b_tb_leg) = http_call(&env.local, "GET", &format!("/bao-gia/{id_tb_leg}/ban-ve?all=1"), &[], "").await;
    let (_, b_tb_sku) = http_call(&env.local, "GET", &format!("/bao-gia/{id_tb_sku}/ban-ve?all=1"), &[], "").await;
    let h_tb_leg = String::from_utf8(b_tb_leg).unwrap();
    let h_tb_sku = String::from_utf8(b_tb_sku).unwrap();
    assert!(h_tb_leg.contains("chiều vân"), "tan-bi on mdf17t must enable grain arrow");
    assert!(h_tb_sku.contains("chiều vân"), "mp-mel-mh202 on mdf17t must enable grain arrow");
    assert_eq!(h_tb_leg.matches("chiều vân").count(), h_tb_sku.matches("chiều vân").count());

    let (_, b_xr_leg) = http_call(&env.local, "GET", &format!("/bao-gia/{id_xr_leg}/ban-ve?all=1"), &[], "").await;
    let (_, b_xr_sku) = http_call(&env.local, "GET", &format!("/bao-gia/{id_xr_sku}/ban-ve?all=1"), &[], "").await;
    let h_xr_leg = String::from_utf8(b_xr_leg).unwrap();
    let h_xr_sku = String::from_utf8(b_xr_sku).unwrap();
    assert!(!h_xr_leg.contains("chiều vân"), "xanh-reu on mdf17v must suppress grain arrow");
    assert!(!h_xr_sku.contains("chiều vân"), "ac-mel-ms-216-zn on mdf17v must suppress grain arrow");
}

#[test]
fn ai_render_resolves_legacy_aliases_to_brand_sku_labels() {
    use baogia::ai_render;

    let lib = seed::library();
    let make_obj = |id: u32, pid: &str, name: &str, x: f64, color: &str, color2: &str| {
        let p = lib.products.iter().find(|p| p.id == pid).unwrap().clone();
        Object {
            id,
            kind: design::PRODUCT.into(),
            name: name.into(),
            x,
            y: 1000.0,
            w: p.w,
            d: p.d,
            h: p.h,
            color: color.into(),
            color2: color2.into(),
            product: Some(Box::new(p)),
            ..Object::default()
        }
    };
    let room = Room {
        id: 1,
        name: "Phòng thử".into(),
        pts: vec![[0, 0], [6000, 0], [6000, 4000], [0, 4000]],
        h: 2700,
        thick: 100,
        floor: "go-soi".into(),
        wall: "#f2efe9".into(),
        ..Room::default()
    };

    // 1. Mixed legacy & canonical objects: dedup color/color2 ("soi" vs "ac-388ev"), brand labels, acrylic surface prompt.
    let d = Design {
        name: "Nhà thử AI".into(),
        rooms: vec![room.clone()],
        objects: vec![
            make_obj(10, "tu-ao", "Tủ áo chính", 1000.0, "soi", "ac-388ev"),
            make_obj(11, "bep-duoi", "Bếp dưới", 3000.0, "xanh-reu", "trang"),
            make_obj(12, "bep-tren", "Tủ trên acrylic", 4500.0, "ac-parc01", "ac-101sh"),
        ],
        next_id: 20,
        ..Design::default()
    };
    let summary = ai_render::scene_summary(&d, &lib);
    assert!(summary.contains("An Cường MS 388 EV") && summary.contains("#988265"), "{summary}");
    assert!(summary.contains("MS 216 ZN"), "{summary}");
    assert!(summary.contains("MS 101 SH") && summary.contains("#ffffff"), "{summary}");
    assert!(summary.contains("PARC 01"), "{summary}");
    assert!(!summary.contains("Vân sồi sáng"), "{summary}");

    // Canonical dedup: Tủ áo chính has color="soi" and color2="ac-388ev" -> must NOT repeat ", thùng:".
    let line_tu_ao = summary.lines().find(|l| l.contains("Tủ áo chính")).unwrap();
    assert!(!line_tu_ao.contains(", thùng:"), "canonical duplicate color2 must be omitted: {line_tu_ao}");
    // Bếp dưới has distinct colors -> keeps ", thùng:".
    let line_bep = summary.lines().find(|l| l.contains("Bếp dưới")).unwrap();
    assert!(line_bep.contains(", thùng:") && line_bep.contains("MS 101 SH"), "{line_bep}");

    // build_prompt parity between legacy "soi" and canonical "ac-388ev", plus acrylic surface description on default mdf17v spec.
    let d_leg = Design {
        name: "Parity".into(),
        rooms: vec![room.clone()],
        objects: vec![make_obj(10, "tu-ao", "Tủ áo", 1000.0, "soi", "trang")],
        next_id: 20,
        ..Design::default()
    };
    let d_sku = Design {
        name: "Parity".into(),
        rooms: vec![room.clone()],
        objects: vec![make_obj(10, "tu-ao", "Tủ áo", 1000.0, "ac-388ev", "ac-101sh")],
        next_id: 20,
        ..Design::default()
    };
    assert_eq!(
        ai_render::build_prompt(&d_leg, &lib, "daylight", "photoreal", "", false),
        ai_render::build_prompt(&d_sku, &lib, "daylight", "photoreal", "", false)
    );
    let prompt = ai_render::build_prompt(&d, &lib, "daylight", "photoreal", "", false);
    assert!(
        prompt.contains("high-gloss mirror-finish acrylic lacquer"),
        "ac-parc01 on mdf17v spec must describe acrylic finish: {prompt}"
    );

    // 2. Customized legacy "soi" + color2 "ac-388ev" must NOT deduplicate (shows both!).
    let mut lib_custom = lib.clone();
    lib_custom.book.colors.insert(
        0,
        BoardColor {
            id: "soi".into(),
            name: "Sồi xưởng riêng".into(),
            hex: "#b58b55".into(),
            pattern: "go".into(),
            group: "Vân gỗ".into(),
            ..BoardColor::default()
        },
    );
    let sum_custom = ai_render::scene_summary(&d, &lib_custom);
    let custom_line = sum_custom.lines().find(|l| l.contains("Tủ áo chính")).unwrap();
    assert!(custom_line.contains("Sồi xưởng riêng (#b58b55)"), "{custom_line}");
    assert!(
        custom_line.contains(", thùng: An Cường MS 388 EV") && custom_line.contains("#988265"),
        "{custom_line}"
    );

    // 3. Deleted target ("ac-388ev" removed) falls back to scene::finish_name + scene::finish_hex for "soi".
    let mut lib_del = lib.clone();
    lib_del.book.colors.retain(|c| c.id != "ac-388ev");
    let sum_del = ai_render::scene_summary(&d_leg, &lib_del);
    assert!(sum_del.contains("Vân sồi sáng (#c8a06c)"), "{sum_del}");
}

#[test]
fn ai_render_surface_prompt_accuracy_and_full_catalog_invariants() {
    use baogia::ai_render;

    let lib = seed::library();
    let base_prod = lib.products.iter().find(|p| p.id == "tu-ao").unwrap().clone();
    let room = Room {
        id: 1,
        name: "P".into(),
        pts: vec![[0, 0], [6000, 0], [6000, 4000], [0, 4000]],
        h: 2700,
        thick: 100,
        floor: "go-soi".into(),
        wall: "#f2efe9".into(),
        ..Room::default()
    };

    let make_probe_obj = |id: u32, name: &str, front_board: &str, color: &str| Object {
        id,
        kind: design::PRODUCT.into(),
        name: name.into(),
        x: 1000.0,
        y: 1000.0,
        w: 800,
        d: 600,
        h: 2200,
        color: color.into(),
        color2: "ac-101sh".into(),
        product: Some(Box::new(base_prod.clone())),
        spec: Some(Spec {
            front: front_board.into(),
            carcass: "mdf17t".into(),
            ..Spec::default()
        }),
        stone: false,
        ..Object::default()
    };

    let extract_surface = |prompt: &str, label: &str| -> String {
        let prefix = format!("- {label}: ");
        let line = prompt
            .lines()
            .find(|l| l.starts_with(&prefix))
            .unwrap_or_else(|| panic!("missing prompt line for {label} in:\n{prompt}"));
        let open = line
            .rfind('(')
            .unwrap_or_else(|| panic!("missing surface parens in line: {line}"));
        assert!(line.ends_with(')'), "unexpected trailing text after surface in line: {line}");
        line[open + 1..line.len() - 1].to_string()
    };

    let surface_for = |book_lib: &Library, front_board: &str, color: &str| -> (String, String) {
        let d = Design {
            name: "SurfaceProbe".into(),
            rooms: vec![room.clone()],
            objects: vec![make_probe_obj(10, "Probe", front_board, color)],
            next_id: 20,
            ..Design::default()
        };
        let prompt = ai_render::build_prompt(&d, book_lib, "daylight", "photoreal", "", false);
        let surf = extract_surface(&prompt, "Probe");
        (prompt, surf)
    };

    // 1. Blocking Defect #1 regressions: concrete (betong) and travertine (tra) MUST NOT be shadowed by finish="stone".
    for (color_id, label) in [
        ("ac-lam-lf-8830-hn", "laminate betong+stone"),
        ("gml-mel-ml-2146", "melamine betong+stone"),
        ("ac-mel-ms-lux458-mtl", "melamine betong+satin"),
        ("da-travertine", "legacy alias da-travertine -> ac-lam-lk-pf4421-d"),
        ("ac-lam-lk-pf4421-d", "direct laminate tra+stone"),
        ("ac-lam-lk-492-a2", "direct laminate tra+stone #2"),
    ] {
        let (prompt, surf) = surface_for(&lib, "mdf17v", color_id);
        assert_eq!(
            surf, "matte textured concrete / travertine architectural finish",
            "{label} ({color_id}) misclassified: {prompt}"
        );
        assert!(!surf.contains("veined stone") && !surf.contains("marble"), "{color_id}: {surf}");
        if color_id == "da-travertine" {
            assert!(prompt.contains("LK PF4421 D"), "da-travertine must resolve to LK PF4421 D: {prompt}");
        }
    }
    // High Gloss Acrylic with concrete pattern (ac-acr-arc-84, Light Concrete): glossy acrylic + concrete, neither marble nor matte.
    let (_, arc84_surf) = surface_for(&lib, "mdf17v", "ac-acr-arc-84");
    assert_eq!(arc84_surf, "high-gloss concrete / travertine-effect acrylic lacquer");

    // 2. Blocking Defect #2 regressions: Matte Acrylic vs High Gloss Acrylic vs Metallic/Pearl Acrylic vs High-Gloss Laminate.
    let (_, matte_acr_surf) = surface_for(&lib, "mdf17v", "ac-acr-arc-2388");
    assert_eq!(matte_acr_surf, "matte woodgrain acrylic panel");
    assert!(!matte_acr_surf.contains("high-gloss"));

    let (_, parc01_surf) = surface_for(&lib, "mdf17v", "ac-parc01");
    assert_eq!(parc01_surf, "high-gloss mirror-finish acrylic lacquer");

    for metallic_acr in ["mp-acr-mi80", "ac-acr-parc-25", "ac-acr-barc-510"] {
        let (_, surf) = surface_for(&lib, "mdf17v", metallic_acr);
        assert_eq!(surf, "high-gloss metallic acrylic lacquer", "{metallic_acr}");
    }

    // High-gloss laminates must NEVER be mislabeled as "acrylic lacquer".
    for (sku, expected) in [
        ("ac-lam-lk-007-t", "high-gloss architectural laminate"),
        ("ac-lam-lk-2014-t", "high-gloss woodgrain architectural laminate"),
        ("ac-lam-lk-5200-a", "high-gloss veined stone / marble architectural laminate"),
        ("ac-lam-lk-2600-t", "high-gloss veined stone / marble architectural laminate"),
        ("gml-lam-mt-8104", "high-gloss metallic architectural laminate"),
    ] {
        let (_, surf) = surface_for(&lib, "mdf17v", sku);
        assert_eq!(surf, expected, "{sku}");
        assert!(!surf.contains("acrylic"), "{sku} must not mention acrylic: {surf}");
    }

    // Custom/synthetic solid matte acrylic, supermatte solid acrylic, and non-acrylic non-laminate gloss panel.
    let mut custom_lib = lib.clone();
    custom_lib.book.colors.extend([
        BoardColor {
            id: "custom-matte-acr-solid".into(),
            name: "Acrylic mờ đơn sắc".into(),
            hex: "#e5e5e5".into(),
            surface: "acrylic".into(),
            finish: "matte".into(),
            pattern: String::new(),
            ..BoardColor::default()
        },
        BoardColor {
            id: "custom-supermatte-acr-solid".into(),
            name: "Acrylic siêu mờ".into(),
            hex: "#dcdcdc".into(),
            surface: "acrylic".into(),
            finish: "supermatte".into(),
            pattern: String::new(),
            ..BoardColor::default()
        },
        BoardColor {
            id: "custom-gloss-mel".into(),
            name: "Melamine bóng".into(),
            hex: "#ffffff".into(),
            surface: "melamine".into(),
            finish: "gloss".into(),
            pattern: String::new(),
            ..BoardColor::default()
        },
    ]);
    assert_eq!(
        surface_for(&custom_lib, "mdf17v", "custom-matte-acr-solid").1,
        "ultra-matte acrylic cabinetry panel"
    );
    assert_eq!(
        surface_for(&custom_lib, "mdf17v", "custom-supermatte-acr-solid").1,
        "ultra-matte acrylic cabinetry panel"
    );
    assert_eq!(
        surface_for(&custom_lib, "mdf17v", "custom-gloss-mel").1,
        "high-gloss mirror-finish architectural panel"
    );

    // 3. Remaining surface/pattern categories & structural board priority overrides (Glass / Rattan / Paint).
    for (board, color, expected) in [
        ("mdf17v", "mp-mel-0136", "veined stone / marble architectural panel"),
        ("mdf17v", "ac-mel-ms-d001-nwm", "veined stone / marble architectural panel"),
        ("mdf17v", "ac-mel-ms-024-lu", "fine woven textile-textured cabinetry panel"),
        ("mdf17v", "ac-mel-ms-lq104", "ultra-matte velvet soft-touch finish"),
        ("mdf17v", "ac-ven-m01-vht30", "natural wood veneer with matte PU clear coat"),
        ("mdf17v", "ac-mel-ms-275-sh", "brushed metallic architectural laminate"),
        ("mdf17v", "ac-lam-lf-d1990", "brushed metallic architectural laminate"),
        ("mdf17v", "ac-lam-lf-7377-hg", "brushed metallic architectural laminate"),
        ("mdf17v", "ac-lk4451", "textured woodgrain satin laminate"),
        ("mdf17v", "ac-lam-lf-0029", "textured satin laminate"),
        ("mdf17t", "ac-388ev", "matte woodgrain melamine"),
        ("mdf17v", "ac-101sh", "matte solid-color melamine"),
        ("kinh", "ac-parc01", "tinted/clear tempered glass in slim anodized aluminum frame"),
        ("may", "ac-mel-ms-275-sh", "natural woven cane rattan insert"),
        ("son18", "ac-parc01", "smooth satin 2K painted MDF"),
    ] {
        let (_, surf) = surface_for(&lib, board, color);
        assert_eq!(surf, expected, "board={board}, color={color}");
    }

    // 4. Full 3,243-SKU catalog invariant sweep through real ai_render::build_prompt (batched to stay well below 1,600-char mat_hints cap).
    let mut checked = 0usize;
    let mut tra_count = 0usize;
    let mut betong_count = 0usize;
    let mut matte_acrylic_count = 0usize;
    let mut gloss_laminate_count = 0usize;
    let mut veneer_count = 0usize;
    let mut supermatte_count = 0usize;

    for chunk in lib.book.colors.chunks(6) {
        let objects: Vec<Object> = chunk
            .iter()
            .enumerate()
            .map(|(i, c)| make_probe_obj(10 + i as u32, &format!("S{i}"), "mdf17v", &c.id))
            .collect();
        let d = Design {
            name: "Sweep".into(),
            rooms: vec![room.clone()],
            objects,
            next_id: 30,
            ..Design::default()
        };
        let prompt = ai_render::build_prompt(&d, &lib, "daylight", "photoreal", "", false);
        for (i, c) in chunk.iter().enumerate() {
            let surf = extract_surface(&prompt, &format!("S{i}"));
            checked += 1;

            if c.pattern == "tra" {
                tra_count += 1;
                assert_eq!(
                    surf, "matte textured concrete / travertine architectural finish",
                    "tra SKU {} failed",
                    c.id
                );
            }
            if c.pattern == "betong" {
                betong_count += 1;
                assert!(
                    surf.contains("concrete") && surf.contains("travertine") && !surf.contains("marble"),
                    "betong SKU {} must emit concrete/travertine, got: {surf}",
                    c.id
                );
                if c.surface == "acrylic" && c.finish == "gloss" {
                    assert_eq!(surf, "high-gloss concrete / travertine-effect acrylic lacquer", "{}", c.id);
                } else {
                    assert_eq!(surf, "matte textured concrete / travertine architectural finish", "{}", c.id);
                }
            }
            if c.surface == "acrylic" && matches!(c.finish.as_str(), "matte" | "supermatte") {
                matte_acrylic_count += 1;
                assert!(
                    !surf.contains("high-gloss") && surf.contains("matte") && surf.contains("acrylic"),
                    "Matte Acrylic SKU {} must not emit high-gloss, got: {surf}",
                    c.id
                );
            }
            if c.surface == "acrylic" && c.finish == "gloss" {
                assert!(
                    surf.contains("high-gloss") && surf.contains("acrylic") && !surf.contains("matte"),
                    "High Gloss Acrylic SKU {} misclassified: {surf}",
                    c.id
                );
            }
            if c.surface != "acrylic" {
                assert!(
                    !surf.contains("acrylic"),
                    "non-acrylic SKU {} ({}/{}/{}) must not be described as acrylic: {surf}",
                    c.id,
                    c.surface,
                    c.finish,
                    c.pattern
                );
            }
            if c.surface == "laminate" && c.finish == "gloss" {
                gloss_laminate_count += 1;
                assert!(
                    surf.contains("high-gloss") && surf.contains("laminate") && !surf.contains("acrylic"),
                    "gloss laminate SKU {} misclassified: {surf}",
                    c.id
                );
            }
            if c.finish == "gloss" {
                assert!(
                    surf.contains("high-gloss") && !surf.contains("matte"),
                    "gloss SKU {} misclassified: {surf}",
                    c.id
                );
            }
            if c.surface == "veneer" {
                veneer_count += 1;
                assert_eq!(surf, "natural wood veneer with matte PU clear coat", "{}", c.id);
            }
            if c.finish == "supermatte" {
                supermatte_count += 1;
                assert_eq!(surf, "ultra-matte velvet soft-touch finish", "{}", c.id);
            }
            if c.pattern == "kl" || c.finish == "metallic" {
                assert!(surf.contains("metallic"), "metallic/kl SKU {} misclassified: {surf}", c.id);
            }
            if c.pattern == "da" {
                assert!(surf.contains("stone / marble"), "da SKU {} misclassified: {surf}", c.id);
            }
        }
    }

    assert_eq!(checked, 3_243);
    assert_eq!(tra_count, 2);
    assert_eq!(betong_count, 43);
    assert_eq!(matte_acrylic_count, 12);
    assert_eq!(gloss_laminate_count, 38);
    assert_eq!(veneer_count, 107);
    assert_eq!(supermatte_count, 89);
}

#[test]
fn presets_combos_decor_and_sample_use_verified_m1_brand_skus() {
    use baogia::combos;

    let lib = seed::library();

    // 1. scene::DECOR (all 71 entries) use verified M1 brand SKUs and zero legacy IDs; FINISHES (47) & finish_hex intact.
    assert_eq!(scene::DECOR.len(), 71);
    for d in scene::DECOR {
        assert!(catalog::has_builtin_id(d.color), "DECOR {} has non-builtin color {}", d.kind, d.color);
        assert!(catalog::legacy_alias(d.color).is_none(), "DECOR {} still uses legacy color {}", d.kind, d.color);
    }
    assert_eq!(scene::FINISHES.len(), 47);
    assert_eq!(scene::finish_hex("soi"), Some("#c8a06c"));

    // 2. combos::style_presets (all 6 presets): genuine M1 SKUs, warm-white/cream japandi & tancodien (NOT grey ml-202sh).
    let presets = combos::style_presets(&lib.book);
    assert_eq!(presets.len(), 6);
    for p in &presets {
        let pid = p["id"].as_str().unwrap();
        for field in ["color", "upperColor", "color2"] {
            let cid = p[field].as_str().unwrap();
            assert!(catalog::has_builtin_id(cid), "preset {pid}.{field} non-builtin: {cid}");
            assert!(catalog::legacy_alias(cid).is_none(), "preset {pid}.{field} legacy: {cid}");
        }
        if pid == "japandi" || pid == "tancodien" {
            for field in ["color", "upperColor", "color2"] {
                assert_ne!(p[field].as_str().unwrap(), "ml-202sh", "preset {pid}.{field} must not use grey ml-202sh");
            }
            for sw in p["swatches"].as_array().unwrap() {
                assert_ne!(sw.as_str().unwrap().to_ascii_lowercase(), "#cecece", "preset {pid} must not have grey swatch");
            }
        }
    }
    let japandi = presets.iter().find(|p| p["id"] == "japandi").unwrap();
    assert_eq!(japandi["upperColor"], "ac-mel-ms-9205-s");
    assert_eq!(japandi["color2"], "ac-mel-ms-245-ap");
    let (jr, jg, jb) = parse_hex_rgb(japandi["swatches"][0].as_str().unwrap());
    assert!(jr > jb && (jr as u16 + jg as u16 + jb as u16) / 3 > 200, "japandi upper swatch must be warm white");

    let tancodien = presets.iter().find(|p| p["id"] == "tancodien").unwrap();
    assert_eq!(tancodien["color"], "ac-mel-ms-245-ap");
    assert_eq!(tancodien["upperColor"], "ac-mel-ms-245-ap");
    let (tr, tg, tb) = parse_hex_rgb(tancodien["swatches"][0].as_str().unwrap());
    assert!(tr > tb && (tr as u16 + tg as u16 + tb as u16) / 3 > 200, "tancodien swatch must be warm cream");

    // pick_color fallback when primary SKU deleted from book, AND empty PriceBook::default().
    let mut trimmed_book = lib.book.clone();
    trimmed_book.colors.retain(|c| c.id != "ac-parc01");
    let trimmed_presets = combos::style_presets(&trimmed_book);
    let hiendai_trimmed = trimmed_presets.iter().find(|p| p["id"] == "hiendai").unwrap();
    assert_eq!(
        hiendai_trimmed["upperColor"], "ac-101sh",
        "pick_color must skip deleted ac-parc01 and fall back to ac-101sh"
    );

    let empty_presets = combos::style_presets(&PriceBook::default());
    assert_eq!(empty_presets.len(), 6);
    for p in &empty_presets {
        for field in ["color", "upperColor", "color2"] {
            let cid = p[field].as_str().unwrap();
            assert!(catalog::has_builtin_id(cid), "empty book preset field {field} must still be M1 SKU: {cid}");
            assert!(catalog::legacy_alias(cid).is_none(), "empty book preset must never emit legacy ID: {cid}");
        }
        for sw in p["swatches"].as_array().unwrap() {
            assert!(sw.as_str().unwrap().starts_with('#'));
        }
    }

    // 3. combos::builtin_combos (all 20 combos): zero legacy IDs across all pieces + combo_card canonicalization.
    let all_combos = combos::builtin_combos(&lib);
    assert_eq!(all_combos.len(), 20);
    for cb in &all_combos {
        for pc in &cb.pieces {
            assert!(catalog::has_builtin_id(&pc.color), "combo {} piece {} non-builtin color {}", cb.id, pc.kind, pc.color);
            assert!(catalog::legacy_alias(&pc.color).is_none(), "combo {} piece {} legacy color {}", cb.id, pc.kind, pc.color);
            if !pc.color2.is_empty() {
                assert!(catalog::has_builtin_id(&pc.color2), "combo {} piece {} non-builtin color2 {}", cb.id, pc.kind, pc.color2);
                assert!(catalog::legacy_alias(&pc.color2).is_none(), "combo {} piece {} legacy color2 {}", cb.id, pc.kind, pc.color2);
            }
        }
    }
    let legacy_combo = Combo {
        id: "cbx-v12".into(),
        group: "Combo của xưởng".into(),
        name: "Combo v12".into(),
        desc: String::new(),
        style: String::new(),
        pieces: vec![ComboPiece {
            kind: design::PRODUCT.into(),
            product: "tu-ao".into(),
            name: String::new(),
            dx: 0.0,
            dy: 0.0,
            z: 0,
            rot: 0.0,
            w: 1600,
            d: 600,
            h: 2200,
            color: "soi".into(),
            color2: "trang".into(),
            spec: None,
            stone: false,
        }],
        custom: true,
    };
    let card = combos::combo_card(&legacy_combo, &lib);
    assert_eq!(card["preview"][0]["color"], "ac-388ev");
    assert_eq!(card["preview"][0]["color2"], "ac-101sh");

    // 4. design::sample(&lib): zero legacy IDs across all 31 objects, bep-duoi check, check() preserves all colors.
    let mut sample = design::sample(&lib);
    assert_eq!(sample.objects.len(), 31);
    let before_colors: Vec<(String, String)> = sample
        .objects
        .iter()
        .map(|o| (o.color.clone(), o.color2.clone()))
        .collect();
    let mut saw_bep_duoi = false;
    for o in &sample.objects {
        assert!(catalog::has_builtin_id(&o.color), "sample obj {} non-builtin color {}", o.id, o.color);
        assert!(catalog::legacy_alias(&o.color).is_none(), "sample obj {} legacy color {}", o.id, o.color);
        if !o.color2.is_empty() {
            assert!(catalog::has_builtin_id(&o.color2), "sample obj {} non-builtin color2 {}", o.id, o.color2);
            assert!(catalog::legacy_alias(&o.color2).is_none(), "sample obj {} legacy color2 {}", o.id, o.color2);
        }
        if o.product.as_ref().is_some_and(|p| p.id == "bep-duoi") {
            assert_eq!(o.color, "ac-mel-ms-216-zn");
            assert_eq!(o.color2, "ac-101sh");
            saw_bep_duoi = true;
        }
    }
    assert!(saw_bep_duoi);
    for r in &sample.rooms {
        for op in &r.openings {
            if !op.color.is_empty() {
                assert!(catalog::has_builtin_id(&op.color));
                assert!(catalog::legacy_alias(&op.color).is_none());
            }
        }
    }
    assert!(design::check(&mut sample).is_ok());
    let after_colors: Vec<(String, String)> = sample
        .objects
        .iter()
        .map(|o| (o.color.clone(), o.color2.clone()))
        .collect();
    assert_eq!(before_colors, after_colors, "design::check must preserve all M1 brand colors in sample()");

    // 5. design::items canonical merging: two identical cabinets with "soi"+"trang" vs "ac-388ev"+"ac-101sh" merge into count=2.
    let tu_ao = lib.products.iter().find(|p| p.id == "tu-ao").unwrap();
    let d_merge = Design {
        name: "Gộp màu design::items".into(),
        rooms: vec![Room {
            id: 1,
            name: "Phòng ngủ".into(),
            pts: vec![[0, 0], [6000, 0], [6000, 4000], [0, 4000]],
            h: 2700,
            thick: 100,
            floor: "go-soi".into(),
            wall: "#f2efe9".into(),
            ..Room::default()
        }],
        objects: vec![
            Object {
                id: 10,
                kind: design::PRODUCT.into(),
                x: 1000.0,
                y: 1000.0,
                w: tu_ao.w,
                d: tu_ao.d,
                h: tu_ao.h,
                color: "soi".into(),
                color2: "trang".into(),
                product: Some(Box::new(tu_ao.clone())),
                ..Object::default()
            },
            Object {
                id: 11,
                kind: design::PRODUCT.into(),
                x: 3500.0,
                y: 1000.0,
                w: tu_ao.w,
                d: tu_ao.d,
                h: tu_ao.h,
                color: "ac-388ev".into(),
                color2: "ac-101sh".into(),
                product: Some(Box::new(tu_ao.clone())),
                ..Object::default()
            },
        ],
        next_id: 20,
        ..Design::default()
    };
    let room_items = design::items(&d_merge, &lib);
    assert_eq!(room_items.len(), 1);
    assert_eq!(room_items[0].items.len(), 1, "identical legacy + canonical cabinets must merge into 1 line");
    assert_eq!(room_items[0].items[0].count, 2);
    assert_eq!(room_items[0].items[0].colors, ["ac-388ev", "ac-101sh"]);

    // 6. False-positive guard: DoorStyle::Lines code remains "soi".
    assert_eq!(baogia::style::DoorStyle::Lines.code(), "soi");
}

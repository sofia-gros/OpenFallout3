//! Phase 10b 実データ統合テスト: 環境系レコード群 (WTHR / CLMT / WATR /
//! PWAT / REGN / LGTM / GRAS / TREE) を、原典 Fallout 3 GOTY の実 ESM に
//! 対して検証する。
//!
//! データが無い環境ではスキップする (既存の real_*_test.rs と同じ流儀)。
//! 期待値は全て実測:
//! - 型別総数・サブレコード出現数は Phase 0 census および diff-harness の
//!   esm モード実測値 (6 ESM 合計)。
//! - 参照解決 census はロードオーダー全体空間で実施する。

use std::collections::HashSet;
use std::path::PathBuf;

use fo3_esm::load_order::LoadOrder;
use fo3_esm::master::EsmMasterContext;
use fo3_esm::reader::{EsmEntry, EsmReader};
use fo3_esm::records::{CellRecord, WorldRecord};
use fo3_esm::types::{
    FormId, FourCC, REC_CELL, REC_CLMT, REC_LTEX, REC_PWAT, REC_REGN, REC_STAT, REC_TREE,
    REC_WATR, REC_WRLD,
};
use fo3_esm::{RecordHeader, Subrecord};

fn data_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data");
    if dir.join("Fallout3.esm").exists() {
        Some(dir)
    } else {
        None
    }
}

const ESM_FILES: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

fn load_order() -> Option<LoadOrder> {
    let dir = data_dir()?;
    let paths: Vec<PathBuf> = ESM_FILES.iter().map(|f| dir.join(f)).collect();
    LoadOrder::from_paths(&paths).ok()
}

/// 1 ファイルを平坦に歩き、指定タイプのレコードを全て返す。
fn walk_typed(
    file: &str,
    sig: FourCC,
) -> Option<Vec<(RecordHeader, Vec<Subrecord>)>> {
    let dir = data_dir()?;
    let mut reader = EsmReader::open(dir.join(file)).ok()?;
    let mut out = Vec::new();
    while let Ok(Some(entry)) = reader.read_next_entry() {
        if let EsmEntry::Record(header, subs) = entry {
            if header.type_id == sig {
                out.push((header, subs));
            }
        }
    }
    Some(out)
}

/// 参照 1 件の解決を検証する (0 = null 参照は対象外)。
fn check_ref<T>(
    order: &LoadOrder,
    plugin: usize,
    target: FormId,
    map: &std::collections::HashMap<FormId, T>,
    what: &str,
) {
    if target.0 == 0 {
        return;
    }
    let g = order
        .globalize(plugin, target)
        .unwrap_or_else(|| panic!("{what}: cannot globalize {target}"));
    assert!(map.contains_key(&g), "{what}: unresolved ref {target} -> {g}");
}

/// 型別総数 (6 ESM 合計) が census 実測と一致する。
#[test]
fn environment_record_totals_match_census() {
    let Some(dir) = data_dir() else { return };
    let (mut wthr, mut clmt, mut watr, mut pwat, mut regn, mut lgtm, mut gras, mut tree) =
        (0, 0, 0, 0, 0, 0, 0, 0);
    for file in ESM_FILES {
        let Ok(mut reader) = EsmReader::open(dir.join(file)) else {
            continue;
        };
        let Ok(maps) = reader.read_environment_maps() else {
            continue;
        };
        wthr += maps.0.len();
        clmt += maps.1.len();
        watr += maps.2.len();
        pwat += maps.3.len();
        regn += maps.4.len();
        lgtm += maps.5.len();
        gras += maps.6.len();
        tree += maps.7.len();
    }
    assert_eq!(wthr, 45, "WTHR total");
    assert_eq!(clmt, 29, "CLMT total");
    assert_eq!(watr, 62, "WATR total");
    assert_eq!(pwat, 65, "PWAT total");
    assert_eq!(regn, 170, "REGN total");
    assert_eq!(lgtm, 24, "LGTM total");
    assert_eq!(gras, 16, "GRAS total");
    assert_eq!(tree, 9, "TREE total");
    // LTEX は Phase 0 で型付け済み (本レーンで再検証)。
    let mut ltex = 0;
    for file in ESM_FILES {
        ltex += walk_typed(file, REC_LTEX).map(|v| v.len()).unwrap_or(0);
    }
    assert_eq!(ltex, 76, "LTEX total");
}

/// 気候の天候選択: 分布が WLST の chance と一致し、全ての天候参照が
/// 解決できる。実測の人口事実 (28 気候が 1 エントリ、合計 chance 2799)
/// も固定する。
#[test]
fn climate_weather_selection_matches_weights() {
    let Some(order) = load_order() else { return };
    let Some(ctx) = EsmMasterContext::load_from_load_order(&order).ok() else {
        return;
    };
    let mut climates_with_list = 0usize;
    let mut total_chance_sum = 0i32;
    for (plugin, file) in ESM_FILES.iter().enumerate() {
        let Some(records) = walk_typed(file, REC_CLMT) else {
            continue;
        };
        for (header, subs) in records {
            let rec = fo3_esm::ClmtRecord::from_record(&header, &subs).unwrap();
            if rec.weather_list.is_empty() {
                continue;
            }
            climates_with_list += 1;
            total_chance_sum += rec.total_chance();
            // 分布の合計は total_chance / 100 と一致する。
            let dist = rec.weather_distribution();
            let sum: f64 = dist.iter().map(|(_, p)| p).sum();
            assert!((sum - rec.total_chance() as f64 / 100.0).abs() < 1e-9);
            assert!(sum <= 1.0 + 1e-9, "distribution exceeds 1: {sum}");
            // 決定的スイープ: 各天候の出現頻度が chance/100 と一致する。
            let n = 10_000u32;
            for (weather, expected) in &dist {
                let hits = (0..n)
                    .filter(|&i| rec.pick_weather(i as f64 / n as f64) == Some(*weather))
                    .count();
                let freq = hits as f64 / n as f64;
                assert!(
                    (freq - expected).abs() <= 1.0 / n as f64 + 1e-9,
                    "climate {} weather {weather}: freq {freq} vs expected {expected}",
                    rec.edid
                );
                // 参照解決 (全体空間)。
                let global = order.globalize(plugin, *weather).unwrap();
                assert!(
                    ctx.weather_map.contains_key(&global),
                    "climate {} weather {weather} unresolved",
                    rec.edid
                );
            }
            // TNAM の時刻順序 (実測: 全件 begin < end)。
            assert!(rec.sunrise_begin < rec.sunrise_end);
            assert!(rec.sunrise_end <= rec.sunset_begin);
            assert!(rec.sunset_begin < rec.sunset_end);
        }
    }
    assert_eq!(climates_with_list, 28);
    assert_eq!(total_chance_sum, 2799);
}

/// リージョン: 面積・頂点数の人口事実、ポリゴン内外判定の健全性、
/// RDAT エントリの人口事実を検証する。
#[test]
fn region_membership_and_population_facts() {
    let Some(dir) = data_dir() else { return };
    let (mut areas, mut points, mut entries, mut prio50) = (0usize, 0usize, 0usize, 0usize);
    let mut max_rdsd_chance = 0u32;
    for file in ESM_FILES {
        let Ok(mut reader) = EsmReader::open(dir.join(file)) else {
            continue;
        };
        let Ok(maps) = reader.read_environment_maps() else {
            continue;
        };
        for rec in maps.4.values() {
            areas += rec.areas.len();
            entries += rec.data_entries.len();
            for e in &rec.data_entries {
                if e.priority == 50 {
                    prio50 += 1;
                }
                for s in &e.sounds {
                    assert!(s.chance_fraction() <= 1.0, "RDSD chance over 100%");
                    max_rdsd_chance = max_rdsd_chance.max(s.chance);
                }
            }
            for area in &rec.areas {
                points += area.points.len();
                if area.points.len() < 3 {
                    continue;
                }
                // バウンディングボックス上の格子で内点が少なくとも 1 つ
                // 見つかること、外側に膨らませた四隅は外点であること。
                let (mut minx, mut miny) = (f32::MAX, f32::MAX);
                let (mut maxx, mut maxy) = (f32::MIN, f32::MIN);
                for p in &area.points {
                    minx = minx.min(p[0]);
                    miny = miny.min(p[1]);
                    maxx = maxx.max(p[0]);
                    maxy = maxy.max(p[1]);
                }
                if maxx - minx < 1.0 || maxy - miny < 1.0 {
                    continue;
                }
                let mut found_inside = false;
                for gx in 0..32 {
                    for gy in 0..32 {
                        let x = minx + (maxx - minx) * (gx as f32 + 0.5) / 32.0;
                        let y = miny + (maxy - miny) * (gy as f32 + 0.5) / 32.0;
                        if area.contains(x, y) {
                            found_inside = true;
                        }
                    }
                }
                assert!(found_inside, "region {} area has no interior grid point", rec.edid);
                let pad = (maxx - minx).max(maxy - miny);
                for (ox, oy) in [
                    (minx - pad, miny - pad),
                    (maxx + pad, miny - pad),
                    (minx - pad, maxy + pad),
                    (maxx + pad, maxy + pad),
                ] {
                    assert!(!area.contains(ox, oy), "region {} outside point inside", rec.edid);
                }
            }
        }
    }
    assert_eq!(areas, 259, "REGN areas");
    assert_eq!(points, 1993, "REGN polygon points");
    assert_eq!(entries, 120, "REGN RDAT entries");
    assert_eq!(prio50, 79, "REGN entries with priority 50");
    assert_eq!(max_rdsd_chance, 10_000_000, "RDSD chance max = 100%");
}

/// 参照解決 census: CELL / WRLD / PWAT / REGN / LTEX が環境系レコードへ
/// 張る参照は、ロードオーダー全体空間で 100% 解決できる。
#[test]
fn environment_reference_census_resolves() {
    let Some(order) = load_order() else { return };
    let Some(ctx) = EsmMasterContext::load_from_load_order(&order).ok() else {
        return;
    };
    // RDOT の解決先集合 (STAT / TREE / LTEX の全体空間 ID)。
    let mut object_ids: HashSet<FormId> = HashSet::new();
    for (plugin, file) in ESM_FILES.iter().enumerate() {
        for sig in [REC_STAT, REC_TREE, REC_LTEX] {
            for (header, _) in walk_typed(file, sig).unwrap_or_default() {
                if let Some(g) = order.globalize(plugin, header.form_id) {
                    object_ids.insert(g);
                }
            }
        }
    }
    let mut xclr_unresolved: std::collections::BTreeMap<FormId, usize> = Default::default();
    let mut ltmp_refs = 0usize;
    let mut ltmp_null = 0usize;
    let mut lnam_without_ltmp = 0usize;
    let mut ltmp_without_lnam = 0usize;
    for (plugin, file) in ESM_FILES.iter().enumerate() {
        for (header, subs) in walk_typed(file, REC_CELL).unwrap_or_default() {
            let cell = CellRecord::from_record(&header, &subs).unwrap();
            match cell.lighting_template {
                Some(t) => {
                    ltmp_refs += 1;
                    if t.0 == 0 {
                        ltmp_null += 1;
                    }
                    check_ref(&order, plugin, t, &ctx.lighting_template_map, "CELL LTMP");
                    if cell.lighting_template_flags.is_none() {
                        ltmp_without_lnam += 1;
                    }
                }
                None => {
                    if cell.lighting_template_flags.is_some() {
                        lnam_without_ltmp += 1;
                    }
                }
            }
            for r in &cell.regions {
                // XCLR は原典データ自体に宙ぶらりん参照が実在する
                // (削除されたリージョン)。解決失敗は集計して最後に
                // 実測集合と照合する。
                if r.0 != 0 {
                    let g = order.globalize(plugin, *r).unwrap();
                    if !ctx.region_map.contains_key(&g) {
                        *xclr_unresolved.entry(g).or_default() += 1;
                    }
                }
            }
            if let Some(w) = cell.water_type {
                check_ref(&order, plugin, w, &ctx.water_map, "CELL XCWT");
            }
            if let Some(c) = cell.climate {
                check_ref(&order, plugin, c, &ctx.climate_map, "CELL XCCM");
            }
        }
        for (header, subs) in walk_typed(file, REC_WRLD).unwrap_or_default() {
            let wrld = WorldRecord::from_subrecords(header.form_id, &subs);
            if let Some(c) = wrld.climate {
                check_ref(&order, plugin, c, &ctx.climate_map, "WRLD CNAM");
            }
            if let Some(w) = wrld.water {
                check_ref(&order, plugin, w, &ctx.water_map, "WRLD NAM2");
            }
        }
        for (header, subs) in walk_typed(file, REC_PWAT).unwrap_or_default() {
            let pwat = fo3_esm::PwatRecord::from_record(&header, &subs).unwrap();
            check_ref(&order, plugin, pwat.water, &ctx.water_map, "PWAT DNAM");
        }
        for (header, subs) in walk_typed(file, REC_REGN).unwrap_or_default() {
            let regn = fo3_esm::RegnRecord::from_record(&header, &subs).unwrap();
            for e in &regn.data_entries {
                for w in &e.weathers {
                    check_ref(&order, plugin, w.weather, &ctx.weather_map, "REGN RDWT");
                }
                for o in &e.objects {
                    let g = order.globalize(plugin, o.object).unwrap();
                    assert!(object_ids.contains(&g), "REGN RDOT object unresolved: {g}");
                }
                for g in &e.grasses {
                    check_ref(&order, plugin, g.grass, &ctx.grass_map, "REGN RDGS");
                }
            }
        }
        for (header, subs) in walk_typed(file, REC_LTEX).unwrap_or_default() {
            let ltex = fo3_esm::LtexRecord::read(&header, &subs).unwrap();
            for g in &ltex.grass {
                check_ref(&order, plugin, *g, &ctx.grass_map, "LTEX GNAM");
            }
        }
    }
    eprintln!(
        "LTMP refs: {ltmp_refs} (null {ltmp_null}), LTMP without LNAM: {ltmp_without_lnam}, LNAM without LTMP: {lnam_without_ltmp}"
    );
    assert_eq!(ltmp_refs, 14_747, "CELL LTMP occurrences (census)");
    // 宙ぶらりん参照は原典データ自体の欠陥 (削除されたリージョンへの
    // 参照)。実測集合は 3 件のみで、全て Fallout3.esm 内:
    // 0x0006D4AB は現在 REFR が占有、0x0003E52F はレコード不在、
    // 0x0101883F はマスター範囲外の値で自ファイルの 0x0001883F へ
    // 倒れるがそれも不在。これ以外は 100% 解決しなければならない。
    let expected_dangling: std::collections::BTreeMap<FormId, usize> = [
        (FormId(0x0001_883F), 108),
        (FormId(0x0003_E52F), 12),
        (FormId(0x0006_D4AB), 133),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        xclr_unresolved, expected_dangling,
        "unresolved XCLR targets differ from the measured dangling set"
    );
}

/// 天候・水・植生の人口事実 (実測不変量)。
#[test]
fn weather_water_vegetation_population_facts() {
    let Some(dir) = data_dir() else { return };
    let mut classification = std::collections::HashMap::new();
    let mut legacy_visuals = 0usize;
    for file in ESM_FILES {
        let Ok(mut reader) = EsmReader::open(dir.join(file)) else {
            continue;
        };
        let Ok(maps) = reader.read_environment_maps() else {
            continue;
        };
        for w in maps.0.values() {
            assert_eq!(w.inam_raw.len(), 304, "WTHR INAM is 304 bytes when present");
            assert_eq!(w.lnam_unknown, 4, "WTHR LNAM is always 4");
            *classification.entry(w.params.classification).or_insert(0usize) += 1;
        }
        for w in maps.2.values() {
            assert!(w.visuals.is_some(), "every WATR has visual data");
            assert_eq!(w.related, [FormId(0); 3], "WATR GNAM is all zero");
            assert!(w.material_id.is_empty(), "WATR MNAM is empty");
        }
        for (_, subs) in walk_typed(file, REC_WATR).unwrap_or_default() {
            for sub in &subs {
                let legacy = (sub.type_id == fo3_esm::types::SUB_DNAM && sub.data.len() == 184)
                    || (sub.type_id == fo3_esm::types::SUB_DATA && sub.data.len() == 186);
                if legacy {
                    legacy_visuals += 1;
                }
            }
        }
        for g in maps.6.values() {
            assert!(g.water_type <= 7, "GRAS water type in enum range");
            assert_eq!(g.flags, 0x06, "GRAS flags are uniformly 0x06");
        }
        for t in maps.7.values() {
            assert!(
                [64, 128, 512].contains(&t.shadow_radius),
                "TREE shadow radius is a power of two: {}",
                t.shadow_radius
            );
            assert!(!t.seeds.is_empty(), "TREE has at least one seed");
        }
    }
    assert_eq!(classification.get(&1), Some(&28), "Pleasant weathers");
    assert_eq!(classification.get(&2), Some(&13), "Cloudy weathers");
    assert_eq!(classification.get(&8), Some(&1), "Snowy weathers");
    assert_eq!(classification.get(&0), Some(&3), "Unclassified weathers");
    assert_eq!(legacy_visuals, 12, "46-slot legacy visual layouts (11 DATA + 1 DNAM)");
}

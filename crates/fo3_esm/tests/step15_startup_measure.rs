//! Step 15 起動計測ハーネス (実データ専用・通常スイートでは自己スキップ)。
//!
//! 起動経路のフェーズ別内訳を実 ESM で測るための計測専用テスト。
//! 製品コードの振る舞いは変えない。実行方法:
//!   cargo test -p fo3_esm --release --test step15_startup_measure \
//!       -- --ignored --nocapture --test-threads=1
//!
//! 実データは VM 上のスクラッチコピー (本体 + DLC 5 本) を使う。

use std::path::{Path, PathBuf};
use std::time::Instant;

use fo3_esm::{EsmMasterContext, EsmReader, LoadOrder};

const SCRATCH_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";

fn scratch() -> Option<PathBuf> {
    let dir = Path::new(SCRATCH_DIR);
    if dir.join("Fallout3.esm").exists() {
        Some(dir.to_path_buf())
    } else {
        eprintln!("measure skipped: real ESM data not found at {}", SCRATCH_DIR);
        None
    }
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// Fallout3.esm 単体で `load_from_reader` の各パスを個別に計測する。
/// パスは製品コードと同じ順序・同じリーダーで実行する (ページキャッシュ
/// 条件も製品のプリロードに揃える)。
#[test]
#[ignore]
fn measure_per_pass_fallout3() {
    let Some(dir) = scratch() else { return };
    let path = dir.join("Fallout3.esm");
    let total = Instant::now();
    let mut reader = EsmReader::open(&path).expect("open Fallout3.esm");
    println!("[MEASURE] EsmReader::open (TES4 header): {:.1} ms", ms(total));

    macro_rules! pass {
        ($name:expr, $call:expr) => {{
            let t = Instant::now();
            let out = $call;
            let n = out.len();
            println!("[MEASURE] {:<28} {:>9.1} ms  ({} records)", $name, ms(t), n);
        }};
    }

    pass!("read_all_models_map", reader.read_all_models_map().unwrap());
    let t = Instant::now();
    let (npc, armor, outfit, hair, lvli) = reader.read_npc_and_armor_map().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (npc={} armor={} outfit={} hair={} lvli={})",
        "read_npc_and_armor_map",
        ms(t),
        npc.len(),
        armor.len(),
        outfit.len(),
        hair.len(),
        lvli.len()
    );
    pass!("read_light_map", reader.read_light_map().unwrap());
    pass!("read_all_scripts_map", reader.read_all_scripts_map().unwrap());
    pass!("read_glob_map", reader.read_glob_map().unwrap());
    pass!("read_all_quests_map", reader.read_all_quests_map().unwrap());
    pass!("read_all_packages_map", reader.read_all_packages_map().unwrap());
    pass!("read_all_idles_map", reader.read_all_idles_map().unwrap());
    pass!("read_all_messages_map", reader.read_all_messages_map().unwrap());
    pass!("read_all_sounds_map", reader.read_all_sounds_map().unwrap());
    let t = Instant::now();
    let (topics, infos) = reader.read_all_dialogues_map().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (topics={} infos={})",
        "read_all_dialogues_map",
        ms(t),
        topics.len(),
        infos.len()
    );
    pass!(
        "read_talking_activator_map",
        reader.read_talking_activator_map().unwrap()
    );
    pass!(
        "read_all_navmeshes_map",
        reader.read_all_navmeshes_map().unwrap()
    );
    let t = Instant::now();
    let (crea, lv, rgdl) = reader.read_creature_maps().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (crea={} lvlc={} rgdl={})",
        "read_creature_maps",
        ms(t),
        crea.len(),
        lv.len(),
        rgdl.len()
    );
    let t = Instant::now();
    let combat = reader.read_combat_maps().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (proj={} expl={} ipct={} ipds={} csty={} bptd={})",
        "read_combat_maps",
        ms(t),
        combat.0.len(),
        combat.1.len(),
        combat.2.len(),
        combat.3.len(),
        combat.4.len(),
        combat.5.len()
    );
    pass!("read_gmst_map", reader.read_gmst_map().unwrap());
    let t = Instant::now();
    let (weap, ammo) = reader.read_weapon_maps().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (weap={} ammo={})",
        "read_weapon_maps",
        ms(t),
        weap.len(),
        ammo.len()
    );
    let t = Instant::now();
    let (imgs, imad) = reader.read_image_space_maps().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (imgs={} imad={})",
        "read_image_space_maps",
        ms(t),
        imgs.len(),
        imad.len()
    );
    let t = Instant::now();
    let ch = reader.read_character_maps().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (race={} avif={} perk={} fact={} clas={} eyes={} hdpt={} vtyp={})",
        "read_character_maps",
        ms(t),
        ch.0.len(),
        ch.1.len(),
        ch.2.len(),
        ch.3.len(),
        ch.4.len(),
        ch.5.len(),
        ch.6.len(),
        ch.7.len()
    );
    let t = Instant::now();
    let ef = reader.read_effect_maps().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (spel={} mgef={} ench={} efsh={} alch={} ingr={})",
        "read_effect_maps",
        ms(t),
        ef.0.len(),
        ef.1.len(),
        ef.2.len(),
        ef.3.len(),
        ef.4.len(),
        ef.5.len()
    );
    let t = Instant::now();
    let env = reader.read_environment_maps().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (wthr={} clmt={} watr={} pwat={} regn={} lgtm={} gras={} tree={})",
        "read_environment_maps",
        ms(t),
        env.0.len(),
        env.1.len(),
        env.2.len(),
        env.3.len(),
        env.4.len(),
        env.5.len(),
        env.6.len(),
        env.7.len()
    );
    let t = Instant::now();
    let media = reader.read_media_maps().unwrap();
    println!(
        "[MEASURE] {:<28} {:>9.1} ms  (musc={} note={} tact={} aspc={})",
        "read_media_maps",
        ms(t),
        media.0.len(),
        media.1.len(),
        media.2.len(),
        media.3.len()
    );
    println!("[MEASURE] per-pass sum done: {:.1} ms total wall", ms(total));
}

/// NAVM 走査の内訳診断: エントリ数と、ヘッダー走査のみ / NAVM 本体
/// パースの時間配分を分離して測る (製品の read_all_navmeshes_map と
/// 同じ走査順序を公開 API で再現)。
#[test]
#[ignore]
fn measure_navmesh_walk_breakdown() {
    use fo3_esm::header::GroupHeader;
    use fo3_esm::types::{REC_CELL, REC_NAVM, REC_WRLD};
    use fo3_esm::EsmEntryHeader;
    use std::io::SeekFrom;

    let Some(dir) = scratch() else { return };
    let path = dir.join("Fallout3.esm");
    let mut reader = EsmReader::open(&path).expect("open Fallout3.esm");
    let start_pos = 24 + reader.header_record.data_size as u64;
    reader.seek(SeekFrom::Start(start_pos)).unwrap();

    let total = Instant::now();
    let mut groups = 0u64;
    let mut records = 0u64;
    let mut navm_parse = std::time::Duration::ZERO;
    let mut navms = 0u64;
    let mut group_ends: Vec<u64> = Vec::new();
    loop {
        let pos = reader.stream_position().unwrap();
        while group_ends.last().is_some_and(|&end| pos >= end) {
            group_ends.pop();
        }
        let Some(entry) = reader.read_next_entry_header().unwrap() else {
            break;
        };
        match entry {
            EsmEntryHeader::Group(group) => {
                groups += 1;
                let group_end = reader.stream_position().unwrap()
                    + (group.group_size as u64 - GroupHeader::SIZE as u64);
                if group_ends.is_empty() {
                    match group.target_record_type() {
                        Some(t) if t == REC_CELL || t == REC_WRLD || t == REC_NAVM => {
                            group_ends.push(group_end);
                        }
                        _ => {
                            let remaining =
                                group_end.saturating_sub(reader.stream_position().unwrap());
                            reader.seek(SeekFrom::Current(remaining as i64)).unwrap();
                        }
                    }
                } else {
                    group_ends.push(group_end);
                }
            }
            EsmEntryHeader::Record(rec) => {
                records += 1;
                if rec.type_id == REC_NAVM {
                    let t = Instant::now();
                    let subs = reader.read_record_data(&rec).unwrap();
                    if fo3_esm::records::navm::NavMeshRecord::from_record(&rec, &subs).is_ok() {
                        navms += 1;
                    }
                    navm_parse += t.elapsed();
                } else {
                    reader.skip_record_data(&rec).unwrap();
                }
            }
        }
    }
    println!(
        "[MEASURE] navmesh walk: total {:.1} ms, groups={}, records={}, navm={}, navm parse+data {:.1} ms",
        ms(total),
        groups,
        records,
        navms,
        navm_parse.as_secs_f64() * 1000.0
    );
}

/// プラグイン別の `open_and_load` と、ロードオーダー全体の
/// `load_from_load_order` (製品のプリロードそのもの) を計測する。
#[test]
#[ignore]
fn measure_full_startup_esm() {
    let Some(dir) = scratch() else { return };

    let t = Instant::now();
    let order = LoadOrder::discover(&dir).expect("discover load order");
    println!(
        "[MEASURE] LoadOrder::discover: {:.1} ms ({} plugins)",
        ms(t),
        order.plugins().len()
    );
    for p in order.plugins() {
        println!("[MEASURE]   plugin: {}", p.file_name);
    }

    for p in order.plugins() {
        let t = Instant::now();
        let ctx = EsmMasterContext::open_and_load(&p.path).expect("open_and_load");
        println!(
            "[MEASURE] open_and_load {:<18} {:>9.1} ms ({} keyed records)",
            p.file_name,
            ms(t),
            ctx.total_records()
        );
    }

    for run in 1..=2 {
        let t = Instant::now();
        let ctx = EsmMasterContext::load_from_load_order(&order).expect("load_from_load_order");
        println!(
            "[MEASURE] load_from_load_order run{}: {:.1} ms (models={} npcs={} packs={} quests={} scripts={})",
            run,
            ms(t),
            ctx.model_map.len(),
            ctx.npc_map.len(),
            ctx.pack_map.len(),
            ctx.quest_map.len(),
            ctx.script_map.len()
        );
    }
}

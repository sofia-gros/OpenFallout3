//! Step 14 の実 ESM 統合テスト: スケジュール瞬間の正典化 (監査 A7 の
//! 解消) と、パッケージ Idle の CTDA 条件フィルタ (S12-8 の一部解消) を
//! Fallout3.esm の実レコードで検証する。
//!
//! 正典:
//! - GameClock の GLOB 初期値 (FUN_006e28b0 が進行させる 6 グローバル。
//!   実測: GameMonth 7 / GameDay 17 / GameHour 12 / GameDaysPassed 5)。
//! - 曜日: FUN_006e2b60 = (unsigned)GameDaysPassed % 7 → 5 % 7 = 5。
//! - センサス (Step 14 実測、Fallout3.esm 単体): PACK 3,266 件、
//!   IDLA 持ち 126 件、IDLE 参照 114 件、そのうち CTDA 条件付き 22 件。
//!
//! 実 ESM が無い環境ではスキップする (clock_glob_test と同じ方式)。

use fo3_engine::action::resolve_idle_kf_from_pack_filtered;
use fo3_engine::ai::schedule_instant_from_vm;
use fo3_esm::{EsmMasterContext, EsmReader};
use fo3_script::{ConditionContext, ScriptVm};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

fn load_master() -> Option<EsmMasterContext> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    Some(EsmMasterContext::load_from_reader(&mut reader).expect("load master"))
}

#[test]
fn schedule_instant_from_real_globs_matches_canon_clock() {
    let Some(master) = load_master() else { return };
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let inst = schedule_instant_from_vm(&vm);
    assert_eq!(inst.month, 7, "GameMonth GLOB 実値");
    assert_eq!(inst.day_of_month, 17, "GameDay GLOB 実値");
    assert_eq!(inst.hour, 12.0, "GameHour GLOB 実値");
    assert_eq!(inst.day_of_week, 5, "FUN_006e2b60: 5 % 7 = 5");
    assert_eq!(inst.abs_day, 5, "GameDaysPassed GLOB 実値");
}

#[test]
fn pack_idle_census_and_filtered_resolution_on_real_data() {
    let Some(master) = load_master() else { return };
    assert_eq!(master.pack_map.len(), 3266, "Fallout3.esm の PACK 件数");

    let mut referenced = std::collections::HashSet::new();
    let mut with_idla = 0usize;
    for p in master.pack_map.values() {
        if let Some(col) = &p.idle_collection {
            if !col.animation_form_ids.is_empty() {
                with_idla += 1;
                for f in &col.animation_form_ids {
                    referenced.insert(*f);
                }
            }
        }
    }
    assert_eq!(with_idla, 126, "IDLA を持つ PACK 件数");
    assert_eq!(referenced.len(), 114, "パッケージから参照される IDLE 件数");
    let with_cond = referenced
        .iter()
        .filter(|f| {
            master
                .idle_map
                .get(f)
                .map(|i| !i.conditions.is_empty())
                .unwrap_or(false)
        })
        .count();
    assert_eq!(with_cond, 22, "参照 IDLE のうち CTDA 条件付きの件数");

    // 条件フィルタ付き解決が全 IDLA パッケージで破綻せず、
    // 無条件 Idle のみを持つパッケージでは無条件解決と一致すること。
    let vm = ScriptVm::new();
    let cond_ctx = ConditionContext::default();
    for p in master.pack_map.values() {
        let Some(col) = &p.idle_collection else { continue };
        if col.animation_form_ids.is_empty() {
            continue;
        }
        let filtered = resolve_idle_kf_from_pack_filtered(&master, p, &cond_ctx, &vm);
        let unfiltered = fo3_engine::action::resolve_idle_kf_from_pack(&master, p);
        assert!(
            filtered.len() <= unfiltered.len(),
            "フィルタ結果は無条件解決の部分集合であること: {:?}",
            p.editor_id
        );
        let all_unconditioned = col.animation_form_ids.iter().all(|f| {
            master
                .idle_map
                .get(f)
                .map(|i| i.conditions.is_empty())
                .unwrap_or(true)
        });
        if all_unconditioned {
            assert_eq!(
                filtered, unfiltered,
                "条件なしパッケージでは解決が一致すること: {:?}",
                p.editor_id
            );
        }
    }
}

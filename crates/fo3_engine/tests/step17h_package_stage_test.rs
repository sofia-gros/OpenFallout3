//! Step 17H の回帰テスト: CG00 出産シーンのパッケージ選択が
//! クエストステージの進行に追随すること (実データ)。
//!
//! 実測した正典データ (STEP17H-FACING-REPORT §1.3): 父・母・
//! Dr. Li の CG00 パッケージは全て Travel + Must Complete で、
//! Section 群の CTDA は GetStage >= 閾値 (Section0 = 8、
//! Section1 = 10、Section2 = 20、Section3 = 40、Section4 = 60、
//! Section5 = 80)。ステージ 5 時点ではどの Section も通らず、
//! 無条件の Start / Default パッケージが正典の状態である。
//!
//! 乖離: AiManager の Must Complete 保持が Travel の完了を
//! 考慮せず、無条件の Start が一度選ばれると永久に固定され、
//! ステージが 8 / 10 / 20 へ進んでも Section へ切り替わらな
//! かった (同一マネージャを持続させた実測で再現)。Travel の
//! 完了 (経路なし = 到着済み) で保持を解く是正後は、ステージ
//! 進行に伴い Section0 -> Section1 -> Section2 と進む。
//!
//! あわせて EvaluatePackage の即時経路が使う解決器
//! (`resolve_pack_for_actor`) が CTDA を評価することも固定する:
//! ステージ 5 では Start、ステージ 8 では Section0 が返る。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use std::path::Path;

use fo3_engine::ai::AiManager;
use fo3_esm::{EsmMasterContext, FormId, LoadOrder};
use fo3_script::{ConditionContext, ScriptVm};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const CG00: FormId = FormId(0x0001F388);
const TRIO: [(&str, FormId, FormId, &str); 3] = [
    ("Dad", FormId(0x000290A7), FormId(0x000290A6), "CG00DadStart"),
    ("Mom", FormId(0x0005EDE0), FormId(0x0005EDDF), "CG00MomDefault"),
    ("Li", FormId(0x000290A5), FormId(0x000290A3), "CG00DoctorLiStart"),
];

fn load() -> Option<EsmMasterContext> {
    let dir = Path::new(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", dir);
        return None;
    }
    let order = LoadOrder::discover(dir).expect("load order discover");
    Some(EsmMasterContext::load_from_load_order(&order).expect("load merged"))
}

/// 本番の setstage 経路と同じく、両ストア (vm.quest_stages と
/// QuestManager) へステージを書く。
fn set_stage(vm: &mut ScriptVm, stage: u32) {
    vm.quest_stages.insert(CG00, stage);
    vm.quest_manager.set_stage(CG00, stage as u16, None);
}

fn current_edid(ai: &AiManager, master: &EsmMasterContext, refr: FormId) -> Option<String> {
    ai.actors
        .get(&refr)
        .and_then(|s| s.current_package)
        .and_then(|id| master.pack_map.get(&id))
        .and_then(|p| p.editor_id.clone())
}

#[test]
fn cg00_sections_advance_with_quest_stage() {
    let Some(master) = load() else { return };
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut ai = AiManager::new();
    for (_, refr, base, _) in TRIO {
        ai.register_actor(refr, base, &master);
    }
    let nav = fo3_navigation::NavGraph::new();
    let positions = std::collections::HashMap::new();

    // (ステージ, 期待するパッケージ: Start の EDID または Section 番号)
    let expectations: [(u32, Option<u32>); 6] = [
        (0, None),
        (5, None),
        (8, Some(0)),
        (10, Some(1)),
        (20, Some(2)),
        (22, Some(2)),
    ];
    for (stage, section) in expectations {
        set_stage(&mut vm, stage);
        ai.update(&mut vm, &master, &nav, &positions);
        for (name, refr, _, start_edid) in TRIO {
            let edid = current_edid(&ai, &master, refr)
                .unwrap_or_else(|| panic!("{}: パッケージが選択されていること", name));
            match section {
                None => assert_eq!(
                    edid, start_edid,
                    "ステージ {} では {} は Start/Default が正典",
                    stage, name
                ),
                Some(n) => assert!(
                    edid.ends_with(&format!("Section{}", n)),
                    "ステージ {} では {} は Section{} のはず (実際: {})",
                    stage, name, n, edid
                ),
            }
        }
    }
}

#[test]
fn evp_resolution_evaluates_stage_ctda() {
    let Some(master) = load() else { return };
    // process_package_requests の EVP 経路と同じ cond_ctx 構築で
    // 解決器を検証する (父)。
    let (_, dad_refr, dad_base, _) = TRIO[0];
    for (stage, expected_suffix) in [(5u32, "CG00DadStart"), (8, "Section0"), (10, "Section1")] {
        let mut vm = ScriptVm::new();
        vm.initialize_from_master(&master);
        set_stage(&mut vm, stage);
        let mut cond_ctx = ConditionContext::default();
        cond_ctx.speaker = Some(dad_base);
        cond_ctx.target = Some(dad_refr);
        cond_ctx.quest_stages = vm.quest_stages.clone();
        cond_ctx.quest_stage_history = vm.quest_manager.get_stage_history_u32();
        let now = fo3_engine::ai::schedule_instant_from_vm(&vm);
        let chosen = fo3_engine::action::resolve_pack_for_actor(
            &master,
            dad_base,
            &cond_ctx,
            &vm,
            &now,
        )
        .and_then(|p| p.editor_id.clone())
        .expect("EVP 解決でパッケージが返ること");
        assert!(
            chosen.ends_with(expected_suffix),
            "ステージ {} の EVP 解決は {} のはず (実際: {})",
            stage,
            expected_suffix,
            chosen
        );
    }
}


//! AiManager のパッケージ意味論テスト (Phase 8): スケジュールゲート、
//! Begin/End セクション発火、Must Complete の粘着性を合成データで検証する。
//! 実データ側の検証は diff-harness の pack-eval モードが担う。

use crate::ai::AiManager;
use fo3_esm::types::FormId;
use fo3_esm::{EsmMasterContext, FourCC, PackRecord, RecordHeader, Subrecord};
use fo3_script::ScriptVm;
use std::collections::HashMap;

fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
    Subrecord { type_id: FourCC(*sig), data }
}
fn pkdt(pack_type: u8, flags: u32) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&flags.to_le_bytes());
    v.push(pack_type);
    v.push(0);
    v.extend_from_slice(&0u16.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v
}
fn psdt(time: u8, duration: u32) -> Vec<u8> {
    let mut v = vec![255u8, 255, 0, time];
    v.extend_from_slice(&duration.to_le_bytes());
    v
}
fn schr() -> Vec<u8> {
    let mut v = vec![0u8; 20];
    v[19] = 1;
    v
}
fn getscriptvar_eq(quest: u32, var_index: u32, value: f32) -> Vec<u8> {
    // CTDA: operator 0 = AND + ==, function 53 = GetScriptVariable,
    // param1 = 対象 FormID, param2 = 変数インデックス
    let mut v = vec![0u8; 28];
    v[4..8].copy_from_slice(&value.to_le_bytes());
    v[8..10].copy_from_slice(&53u16.to_le_bytes());
    v[12..16].copy_from_slice(&quest.to_le_bytes());
    v[16..20].copy_from_slice(&var_index.to_le_bytes());
    v
}
fn getstage_ge(quest: u32, stage: f32) -> Vec<u8> {
    // CTDA: operator 3 = >=, function 58 = GetStage, param1 = quest
    let mut v = vec![0u8; 28];
    v[0] = 3;
    v[4..8].copy_from_slice(&stage.to_le_bytes());
    v[8..10].copy_from_slice(&58u16.to_le_bytes());
    v[12..16].copy_from_slice(&quest.to_le_bytes());
    v
}
fn pack(id: u32, edid: &str, subs: Vec<Subrecord>) -> PackRecord {
    let mut all = vec![sub(b"EDID", format!("{edid}\0").into_bytes())];
    all.extend(subs);
    PackRecord::parse(FormId(id), 0, &all).unwrap()
}
fn world(packs: Vec<PackRecord>, npc_id: u32, pack_ids: &[u32]) -> EsmMasterContext {
    let mut ctx = EsmMasterContext::new();
    for p in packs {
        ctx.pack_map.insert(p.form_id, p);
    }
    let header = RecordHeader {
        type_id: FourCC(*b"NPC_"),
        data_size: 0,
        flags: 0,
        form_id: FormId(npc_id),
        vc_info: 0,
        form_version: 0,
        vc_info2: 0,
    };
    let mut subs = vec![sub(b"EDID", b"TestNpc\0".to_vec())];
    for pid in pack_ids {
        subs.push(sub(b"PKID", pid.to_le_bytes().to_vec()));
    }
    let npc = fo3_esm::NpcRecord::from_record(&header, &subs).unwrap();
    ctx.npc_map.insert(FormId(npc_id), npc);
    ctx
}
fn run(
    ai: &mut AiManager,
    vm: &mut ScriptVm,
    ctx: &EsmMasterContext,
    hour: f32,
) -> Option<FormId> {
    vm.globals.insert("GameHour".to_string(), hour);
    let nav = fo3_navigation::NavGraph::default();
    ai.update(vm, ctx, &nav, &HashMap::new());
    ai.actors[&FormId(0x9000)].current_package
}

#[test]
fn schedule_gates_package_selection() {
    let sleep = pack(0x1001, "SleepP", vec![
        sub(b"PKDT", pkdt(6, 0)),
        sub(b"PSDT", psdt(22, 8)),
    ]);
    let day = pack(0x1002, "DayP", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
    ]);
    let ctx = world(vec![sleep, day], 0x8000, &[0x1001, 0x1002]);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1002)));
    assert_eq!(run(&mut ai, &mut vm, &ctx, 23.0), Some(FormId(0x1001)));
    assert_eq!(run(&mut ai, &mut vm, &ctx, 5.0), Some(FormId(0x1001)));
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1002)));
}

#[test]
fn begin_and_end_sections_fire_on_switch() {
    let mut sleep_subs = vec![
        sub(b"PKDT", pkdt(6, 0)),
        sub(b"PSDT", psdt(22, 8)),
        sub(b"POBA", vec![]),
        sub(b"INAM", 0xAAAAu32.to_le_bytes().to_vec()),
        sub(b"SCHR", schr()),
        sub(b"POEA", vec![]),
        sub(b"INAM", 0xBBBBu32.to_le_bytes().to_vec()),
        sub(b"SCHR", schr()),
        sub(b"POCA", vec![]),
    ];
    let sleep = pack(0x1001, "SleepS", std::mem::take(&mut sleep_subs));
    let day = pack(0x1002, "DayS", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
    ]);
    let ctx = world(vec![sleep, day], 0x8000, &[0x1001, 0x1002]);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    run(&mut ai, &mut vm, &ctx, 23.0);
    // Begin section fired: its idle marker is recorded
    assert_eq!(
        ai.actors[&FormId(0x9000)].current_idle_marker,
        Some(FormId(0xAAAA))
    );
    run(&mut ai, &mut vm, &ctx, 12.0);
    // End section of the old package fired on switch-away
    assert_eq!(
        ai.actors[&FormId(0x9000)].current_idle_marker,
        Some(FormId(0xBBBB))
    );
}

#[test]
fn script_variable_conditions_resolve_by_index() {
    // 監査 A4 の回帰テスト: パッケージ条件の GetScriptVariable は
    // (対象, 変数インデックス) で解決されなければならない。旧実装は
    // AiManager が vm.globals の "EDID.変数名" キーを全て index 0 に
    // 潰して条件コンテキストへ投入していたため、index 0 の条件が
    // 別変数の値で真になり得た。ここでは index 2 の変数だけに値を入れ、
    // index 1 の条件が偽・index 2 の条件が真になることを検証する。
    use fo3_esm::{QuestRecord, ScptRecord, ScriptHeader, ScriptLocalVar, ScriptType};
    let quest_id = FormId(0x3000);
    let script_id = FormId(0x3001);
    let wrong = pack(0x1001, "WrongVarP", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"CTDA", getscriptvar_eq(0x3000, 1, 5.0)),
    ]);
    let right = pack(0x1002, "RightVarP", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"CTDA", getscriptvar_eq(0x3000, 2, 5.0)),
    ]);
    let ctx = world(vec![wrong, right], 0x8000, &[0x1001, 0x1002]);
    let mut vm = ScriptVm::default();
    let mut quest = QuestRecord::default();
    quest.form_id = quest_id;
    quest.script_form_id = Some(script_id);
    vm.quest_manager.quests.insert(quest_id, quest);
    vm.scripts.insert(script_id, ScptRecord {
        form_id: script_id,
        edid: "TestQuestScript".to_string(),
        header: ScriptHeader {
            ref_count: 0,
            compiled_size: 0,
            variable_count: 2,
            script_type: ScriptType::Quest,
            flags: 0,
        },
        bytecode: Vec::new(),
        source_text: None,
        // SLSD の変数インデックスは実データでは 1 始まり
        // (CG00SCRIPT で timer=1, runTimer=2 と裏取り済み)
        local_vars: vec![
            ScriptLocalVar { index: 1, var_type: 0, name: "firstvar".to_string() },
            ScriptLocalVar { index: 2, var_type: 0, name: "secondvar".to_string() },
        ],
        ref_objects: Vec::new(),
        ref_vars: Vec::new(),
    });
    // 実ストアには index 2 (secondvar) だけ値を入れる
    vm.set_quest_script_variable(quest_id, "secondvar", 5.0);
    // 旧実装の毒入れ元: テキスト経路が globals へ書く "EDID.変数名" 鏡キー
    vm.edid_map.insert("TESTQUEST".to_string(), quest_id);
    vm.globals.insert("testquest.secondvar".to_string(), 5.0);

    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    // index 1 の条件 (先行パッケージ) は偽、index 2 の条件が真 → 後者が選ばれる
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1002)));
    // index 1 自身に値が入れば、先行パッケージの条件も正しく真になる
    vm.set_quest_script_variable(quest_id, "firstvar", 5.0);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1001)));
}

#[test]
fn must_complete_holds_until_own_window_closes() {
    let gated = pack(0x2001, "GatedB", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"CTDA", getstage_ge(0x3000, 10.0)),
    ]);
    let sticky = pack(0x2002, "StickyA", vec![
        sub(b"PKDT", pkdt(5, fo3_esm::FLAG_MUST_COMPLETE)),
        sub(b"PSDT", psdt(8, 2)),
    ]);
    let ctx = world(vec![gated, sticky], 0x8000, &[0x2001, 0x2002]);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    // 08:30, quest stage 0: B gated off -> A runs
    assert_eq!(run(&mut ai, &mut vm, &ctx, 8.5), Some(FormId(0x2002)));
    // Stage 10 at 09:00: B now qualifies and is first in list, but A is
    // Must Complete and its window is still open -> A stays
    vm.quest_stages.insert(FormId(0x3000), 10);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 9.0), Some(FormId(0x2002)));
    // 11:00: A's window closed -> selection falls through to B
    assert_eq!(run(&mut ai, &mut vm, &ctx, 11.0), Some(FormId(0x2001)));
}

fn getstage_ge_real(quest: u32, stage: f32) -> Vec<u8> {
    // 実データの CTDA 形式: operator 0x60 = AND + >= (bits 5..7 = 3)、
    // function 58 = GetStage、param1 = quest (CG00 Section 群の実測形式)
    let mut v = vec![0u8; 28];
    v[0] = 0x60;
    v[4..8].copy_from_slice(&stage.to_le_bytes());
    v[8..10].copy_from_slice(&58u16.to_le_bytes());
    v[12..16].copy_from_slice(&quest.to_le_bytes());
    v
}

#[test]
fn travel_must_complete_releases_when_completed_and_stage_advances() {
    // Step 17H: CG00 と同形の合成データ (全パッケージが Travel +
    // Must Complete、Section は GetStage >= 10 の CTDA、Start は
    // 無条件)。Travel は目標到着で完了するため、無条件の Start が
    // 選ばれても保持は解け、ステージ到達後に Section へ進む。
    // 対照: Wander の Must Complete は従来どおり保持される
    // (must_complete_holds_until_own_window_closes)。
    let section = pack(0x2001, "SectionLike", vec![
        sub(b"PKDT", pkdt(6, fo3_esm::FLAG_MUST_COMPLETE)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"CTDA", getstage_ge_real(0x3000, 10.0)),
    ]);
    let start = pack(0x2002, "StartLike", vec![
        sub(b"PKDT", pkdt(6, fo3_esm::FLAG_MUST_COMPLETE)),
        sub(b"PSDT", psdt(255, 0)),
    ]);
    let ctx = world(vec![section, start], 0x8000, &[0x2001, 0x2002]);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    // ステージ 0: Section は条件不成立のため Start
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x2002)));
    // 繰り返し評価しても Start のまま (他に候補が無い)
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x2002)));
    // ステージ 5 (閾値未満): まだ Start
    vm.quest_stages.insert(FormId(0x3000), 5);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x2002)));
    // ステージ 10: Travel 完了で保持が解け、Section へ進む
    vm.quest_stages.insert(FormId(0x3000), 10);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x2001)));
}

fn pldt(form: u32, radius: i32) -> Vec<u8> {
    // PLDT: 種別 0 (特定参照) + 参照 FormID + 半径
    let mut v = Vec::new();
    v.extend_from_slice(&0i32.to_le_bytes());
    v.extend_from_slice(&form.to_le_bytes());
    v.extend_from_slice(&radius.to_le_bytes());
    v
}

#[test]
fn completed_travel_packages_do_not_reactivate_while_conditions_hold() {
    // F-7 回帰 (CG02 Andy の CutCake⇄Patrol 振動): 同一マーカーへの
    // Travel が 2 段重なり、両方の条件が成立し続けるスタックでは、
    // 完了したパッケージは後続の完了後も再選択されてはならない。
    // 旧実装は完了を現在のパッケージ専用の単一ビットでしか保持
    // しなかったため、先行パッケージが再選択され、切替のたびに
    // 経路が再算出された (実測: run38 で 2,952 回)。
    let marker = 0x4000u32;
    let cut = pack(0x2001, "CutLike", vec![
        sub(b"PKDT", pkdt(6, fo3_esm::FLAG_MUST_COMPLETE)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"CTDA", getstage_ge(0x3000, 10.0)),
        sub(b"PLDT", pldt(marker, 1)),
    ]);
    let patrol = pack(0x2002, "PatrolLike", vec![
        sub(b"PKDT", pkdt(6, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"CTDA", getstage_ge(0x3000, 10.0)),
        sub(b"PLDT", pldt(marker, 0)),
    ]);
    // 現在位置に留まる Travel (PLDT 種別 3・参照なし): 到着判定の
    // 対象が無く、完了しない末尾パッケージ。
    let mut hold_pldt = Vec::new();
    hold_pldt.extend_from_slice(&3i32.to_le_bytes());
    hold_pldt.extend_from_slice(&0u32.to_le_bytes());
    hold_pldt.extend_from_slice(&0i32.to_le_bytes());
    let hold = pack(0x2003, "HoldLike", vec![
        sub(b"PKDT", pkdt(6, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"PLDT", hold_pldt),
    ]);
    let ctx = world(vec![cut, patrol, hold], 0x8000, &[0x2001, 0x2002, 0x2003]);
    let mut vm = ScriptVm::default();
    vm.globals.insert("GameHour".to_string(), 12.0);
    vm.quest_stages.insert(FormId(0x3000), 10);
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    ai.refr_positions.insert(FormId(marker), glam::Vec3::ZERO);
    let nav = fo3_navigation::NavGraph::default();
    let positions =
        HashMap::from([(FormId(0x9000), glam::Vec3::ZERO)]);
    let cur = |ai: &AiManager| ai.actors[&FormId(0x9000)].current_package;
    // 1: Cut が選ばれ、目標位置に居るため即到着完了する
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(cur(&ai), Some(FormId(0x2001)));
    // 2: 完了済みの Cut は飛ばされ、Patrol が選ばれて完了する
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(cur(&ai), Some(FormId(0x2002)));
    assert_eq!(ai.completed_events.len(), 2);
    // 3: 両方完了済みのため末尾の Hold へ進む (Cut の再選択ではない)
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(cur(&ai), Some(FormId(0x2003)));
    // 4: Hold に留まり、完了イベントは増えない
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(cur(&ai), Some(FormId(0x2003)));
    assert_eq!(ai.completed_events.len(), 2);
    // ステージが進んでも (条件は成立し続ける) 再武装しない
    vm.quest_stages.insert(FormId(0x3000), 20);
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(cur(&ai), Some(FormId(0x2003)));
    assert_eq!(ai.completed_events.len(), 2);
    // 条件が一度不成立になれば再武装し、再成立で再び選ばれる
    vm.quest_stages.insert(FormId(0x3000), 5);
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(cur(&ai), Some(FormId(0x2003)));
    vm.quest_stages.insert(FormId(0x3000), 10);
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(cur(&ai), Some(FormId(0x2001)));
}

fn ptdt(target: u32, distance: i32) -> Vec<u8> {
    // PTDT: 対象種別 0 (特定参照) + 対象 FormID + 会話距離 + 末尾
    let mut v = Vec::new();
    v.extend_from_slice(&0i32.to_le_bytes());
    v.extend_from_slice(&target.to_le_bytes());
    v.extend_from_slice(&distance.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v
}

#[test]
fn must_complete_dialogue_releases_after_conversation_starts() {
    // F-9 回帰: Must Complete の Dialogue パッケージは、会話開始
    // (= 手続き完了、package_completed) でピン留めが解けなければ
    // ならない。旧実装の解放条件は Travel / Escort の到着しか
    // 数えておらず、条件に上限の無い Dialogue パッケージ
    // (実測: CG02DadTowardsPlayerInDiner 0x000309A5) が
    // 会話開始後も永遠に保持され、CG02 の後続パッケージが
    // 一切有効化されなかった (run46 で実測)。
    let greet = pack(0x2001, "GreetLike", vec![
        sub(b"PKDT", pkdt(15, fo3_esm::FLAG_MUST_COMPLETE)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"PTDT", ptdt(0x4000, 100)),
    ]);
    let idle = pack(0x2002, "IdleLike", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
    ]);
    let ctx = world(vec![greet, idle], 0x8000, &[0x2001, 0x2002]);
    let mut vm = ScriptVm::default();
    vm.globals.insert("GameHour".to_string(), 12.0);
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    ai.refr_positions.insert(FormId(0x4000), glam::Vec3::ZERO);
    let nav = fo3_navigation::NavGraph::default();
    let positions = HashMap::from([(FormId(0x9000), glam::Vec3::ZERO)]);
    // 1: Dialogue が選ばれ、相手位置に居るため会話が開始して完了する
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(
        ai.actors[&FormId(0x9000)].current_package,
        Some(FormId(0x2001))
    );
    assert_eq!(ai.dialogue_events.len(), 1);
    // 2: 完了した Dialogue はピン留めされず、次候補へ進む
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(
        ai.actors[&FormId(0x9000)].current_package,
        Some(FormId(0x2002))
    );
}

#[test]
fn dialogue_talk_distance_is_measured_on_the_floor_plane() {
    // F-11 回帰: 会話相手が床から浮いた配置 (壁面 TACT) の場合、
    // 会話距離は水平距離で測らなければ開始できない。実測:
    // CG02Intercom REFR は床から +110 単位に原点があり、
    // TalkToJonas の PTDT 距離は 60 — 3D 距離では床の
    // どこからも届かない (run48 で Dad が同パッケージに
    // 固定され、射撃場以降のパッケージが全て止まった)。
    let greet = pack(0x2001, "GreetTactLike", vec![
        sub(b"PKDT", pkdt(15, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"PTDT", ptdt(0x4000, 60)),
    ]);
    let ctx = world(vec![greet], 0x8000, &[0x2001]);
    let mut vm = ScriptVm::default();
    vm.globals.insert("GameHour".to_string(), 12.0);
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    // 相手は真上 110 単位 (3D 距離 110 > 60、水平距離 0)
    ai.refr_positions
        .insert(FormId(0x4000), glam::Vec3::new(0.0, 0.0, 110.0));
    let nav = fo3_navigation::NavGraph::default();
    let positions = HashMap::from([(FormId(0x9000), glam::Vec3::ZERO)]);
    ai.update(&mut vm, &ctx, &nav, &positions);
    assert_eq!(ai.dialogue_events.len(), 1);
    assert!(ai.actors[&FormId(0x9000)].package_completed);
}

#[test]
fn package_idle_work_resolves_kf_and_tracks_applied() {
    // パッケージ Idle 適用の回帰テスト (NPC が T ポーズのままになる不具合)。
    // AiManager が選択したパッケージの IDLA→IDLE→MODL が KF パスへ解決され、
    // 適用済み記録の後は再収集されないことを検証する。
    // (S8-3 で `action` の移送に合わせ、ビューアー側 ai_tests から合流)
    let idle = fo3_esm::IdleRecord::parse(
        FormId(0x2001),
        0,
        &[
            sub(b"EDID", b"TestIdle\0".to_vec()),
            sub(b"MODL", b"Characters\\_Male\\IdleAnims\\TestIdle.kf\0".to_vec()),
        ],
    )
    .unwrap();
    let pack_with_idle = pack(0x1001, "IdleP", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"IDLF", vec![0]),
        sub(b"IDLC", vec![1]),
        sub(b"IDLT", 5.0f32.to_le_bytes().to_vec()),
        sub(b"IDLA", 0x2001u32.to_le_bytes().to_vec()),
    ]);
    let mut ctx = world(vec![pack_with_idle], 0x8000, &[0x1001]);
    ctx.idle_map.insert(FormId(0x2001), idle);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1001)));

    let work = crate::action::collect_package_idle_work(&ai, &ctx);
    assert_eq!(work.len(), 1);
    assert_eq!(work[0].0, FormId(0x9000));
    assert_eq!(work[0].1, Some(FormId(0x1001)));
    assert_eq!(
        work[0].2,
        vec!["meshes\\characters\\_male\\idleanims\\testidle.kf".to_string()]
    );

    ai.actors.get_mut(&FormId(0x9000)).unwrap().applied_idle_pack = Some(FormId(0x1001));
    assert!(crate::action::collect_package_idle_work(&ai, &ctx).is_empty());
}

#[test]
fn schedule_instant_uses_canon_clock_globs() {
    // Step 14: 監査 A7 の解消検証。スケジュール瞬間は原典 GameClock の
    // GLOB 実値 (FUN_006e28b0) から作り、曜日は FUN_006e2b60 の
    // (unsigned)GameDaysPassed % 7、時刻フォールバックは FUN_006e2a90 の
    // DAT_00db99e8 = 12.0 に一致しなければならない。
    let mut vm = ScriptVm::default();
    // Fallout3.esm の実初期値 (Step 13 実測): 月 7 / 日 17 / 12 時 /
    // GameDaysPassed 5 → 曜日 = 5 % 7 = 5
    vm.globals.insert("GameMonth".to_string(), 7.0);
    vm.globals.insert("GameDay".to_string(), 17.0);
    vm.globals.insert("GameHour".to_string(), 12.0);
    vm.globals.insert("GameDaysPassed".to_string(), 5.0);
    let inst = crate::ai::schedule_instant_from_vm(&vm);
    assert_eq!(inst.month, 7);
    assert_eq!(inst.day_of_month, 17);
    assert_eq!(inst.day_of_week, 5);
    assert_eq!(inst.hour, 12.0);
    assert_eq!(inst.abs_day, 5);

    // GLOB 不在時: 時刻は 12.0 (旧近似の 8.0 ではない)、曜日は
    // フォールバック GameDaysPassed 1.0 → 1 % 7 = 1
    let vm2 = ScriptVm::default();
    let inst2 = crate::ai::schedule_instant_from_vm(&vm2);
    assert_eq!(inst2.hour, 12.0);
    assert_eq!(inst2.day_of_week, 1);
}

#[test]
fn dead_actor_stops_package_evaluation() {
    // Step 14: 死亡伝播。mark_dead されたアクターはパッケージ評価の
    // 対象から外れ、現在のパッケージ・経路が破棄される。
    let p = pack(0x1001, "DeadP", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
    ]);
    let ctx = world(vec![p], 0x8000, &[0x1001]);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1001)));

    ai.mark_dead(FormId(0x9000));
    assert!(ai.is_dead(FormId(0x9000)));
    let state = ai.actors.get(&FormId(0x9000)).unwrap();
    assert_eq!(state.current_package, None);
    assert!(state.current_path.is_none());

    // 死亡後は評価してもパッケージが再選択されない。
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), None);
}


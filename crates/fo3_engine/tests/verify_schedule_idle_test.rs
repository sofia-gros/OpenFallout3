//! Step 14 残件の実データ検証: 時刻/曜日ゲート付きスケジュール
//! パッケージの切り替わりと、CTDA 条件付き IDLE の選択可否を、
//! Fallout3.esm の実レコードと本番評価経路 (AiManager::update /
//! resolve_idle_kf_from_pack_filtered) で端から端まで検証する。
//!
//! 正典・実データ根拠:
//! - 暦: GameClock の GLOB (FUN_006e28b0)、曜日は FUN_006e2b60 =
//!   (unsigned)GameDaysPassed % 7 (0=日曜..6=土曜)。
//! - PSDT 窓意味論: time=H, duration=D は [H, H+D) の窓で、深夜跨ぎは
//!   前日の暦ゲートで開いた窓が続く (fo3_esm::PackSchedule)。
//! - MegatonSettler04 (0x000043CA) の PKID 9 件は全て CTDA なし:
//!   Sleep8x8 [8,16) / Eat6x2 [6,8) / Eat18x2 [18,20) /
//!   PatrolUpper10x4 [10,14) / PatrolMid14x4 [14,18) /
//!   PatrolLower18x4 [18,22) / MensRoom16x2 [16,18) / Default (常時) /
//!   DEMOHugoFoxMoveToGate (常時・末尾)。
//! - AllistairTenpenny (0x000156E0) の AllistairTenpennySleep
//!   (0x0001926C) は PSDT dow=6 (土曜)・[20,28) の曜日ゲート付き。
//!   上位の MS12 系 3 件はクエスト条件で不成立 (GetQuestVariable
//!   MQ11 前身クエスト 0x00014E9F idx39 > 0 / idx34 == 1 /
//!   GetStage 0x00014E9E != 200 かつ >= 40) であり、初期 VM では全て偽。
//! - LooseSmokingStanding (0x00083518) の CTDA 7 件の先頭は
//!   GetIsID(0x00019CEF) != 1 (0x00019CEF = NPC "MQDad")。残り 6 件は
//!   戦闘中/手順/装備/武器抜き/走行の実行時状態で、レコード由来
//!   subject (既定状態) では全て成立する。
//! - LPpylonShake (0x0008F7BD) の CTDA は
//!   GetQuestVariable(0x0006023F, idx 9) == 1。0x0006023F = QUST
//!   "MQ11LD"、そのスクリプト MQ11LDSCRIPT の idx 9 = "PrimeAnimVar"。
//!
//! 実 ESM が無い環境ではスキップする (step14_real_data_test と同じ方式)。

use fo3_engine::action::resolve_idle_kf_from_pack_filtered;
use fo3_engine::ai::AiManager;
use fo3_engine::actor_state::subject_for_base;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::{ConditionContext, ScriptVm};
use std::collections::HashMap;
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

/// 時計グローバルを進めて AiManager を 1 回評価し、対象アクターの
/// 現在のパッケージを返す。曜日は GameDaysPassed % 7 (FUN_006e2b60)。
fn drive_with(
    ai: &mut AiManager,
    vm: &mut ScriptVm,
    master: &EsmMasterContext,
    refr: FormId,
    days_passed: f32,
    hour: f32,
) -> Option<FormId> {
    vm.globals.insert("GameDaysPassed".to_string(), days_passed);
    vm.globals.insert("GameHour".to_string(), hour);
    let nav = fo3_navigation::NavGraph::default();
    ai.update(vm, master, &nav, &HashMap::new());
    ai.actors[&refr].current_package
}

#[test]
fn settler04_time_gated_packages_switch_at_gate_instants() {
    let Some(master) = load_master() else { return };
    let base = FormId(0x000043CA); // MegatonSettler04
    let refr = FormId(0x0A00_0001); // テスト用 REFR (実配置参照ではない)
    let default_pkg = FormId(0x000043DB); // MegSettlerDefaultPackage
    let eat6 = FormId(0x000043E3); // MegSettler4EatBrassLantern6x2 [6,8)
    let sleep = FormId(0x000043E4); // MegSettler4Sleep8x8 [8,16)
    let patrol_mid = FormId(0x00019455); // MegSettler4PatrolMid14x4 [14,18)
    let eat18 = FormId(0x0001F527); // MegSettler4EatBrassLantern18x2 [18,20)
    let patrol_lower = FormId(0x00019454); // MegSettler4PatrolLower18x4 [18,22)

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut ai = AiManager::new();
    ai.register_actor(refr, base, &master);

    // 曜日は全パッケージ Any のため GameDaysPassed は固定 (5 → 金曜)。
    let at = |ai: &mut AiManager, vm: &mut ScriptVm, hour: f32| {
        drive_with(ai, vm, &master, refr, 5.0, hour)
    };
    // ゲート前: どの窓も開いておらず Default のまま (切り替わらない)。
    assert_eq!(at(&mut ai, &mut vm, 5.0), Some(default_pkg));
    assert_eq!(at(&mut ai, &mut vm, 5.99), Some(default_pkg));
    // 06:00 ちょうどで Eat 窓が開き切り替わる。
    assert_eq!(at(&mut ai, &mut vm, 6.0), Some(eat6));
    assert_eq!(at(&mut ai, &mut vm, 7.99), Some(eat6));
    // 08:00 で Eat 窓が閉じ、リスト先頭の Sleep 窓が開く。
    assert_eq!(at(&mut ai, &mut vm, 8.0), Some(sleep));
    // 12:00 は PatrolUpper [10,14) も開いているが、リスト順で Sleep が優先。
    assert_eq!(at(&mut ai, &mut vm, 12.0), Some(sleep));
    assert_eq!(at(&mut ai, &mut vm, 15.99), Some(sleep));
    // 16:00 で Sleep が閉じ、PatrolMid [14,18) へ (MensRoom [16,18) は後順)。
    assert_eq!(at(&mut ai, &mut vm, 16.0), Some(patrol_mid));
    assert_eq!(at(&mut ai, &mut vm, 17.99), Some(patrol_mid));
    // 18:00 で PatrolMid が閉じ、リスト順が上の Eat18 へ。
    assert_eq!(at(&mut ai, &mut vm, 18.0), Some(eat18));
    // 20:00 で Eat18 が閉じ、PatrolLower [18,22) へ。
    assert_eq!(at(&mut ai, &mut vm, 20.0), Some(patrol_lower));
    assert_eq!(at(&mut ai, &mut vm, 21.99), Some(patrol_lower));
    // 22:00 で全窓が閉じ Default へ戻る。
    assert_eq!(at(&mut ai, &mut vm, 22.0), Some(default_pkg));
    assert_eq!(at(&mut ai, &mut vm, 23.5), Some(default_pkg));
}

#[test]
fn tenpenny_saturday_gated_sleep_switches_across_weekday_gate() {
    let Some(master) = load_master() else { return };
    let base = FormId(0x000156E0); // AllistairTenpenny
    let refr = FormId(0x0A00_0002); // テスト用 REFR
    let eat12 = FormId(0x000A01E0); // AllistairTenpennyEat12x2 [12,14)
    let eat21 = FormId(0x000273B8); // AllistairTenpennyEat21x1 [21,22)
    let sleep_sat = FormId(0x0001926C); // AllistairTenpennySleep dow=6 [20,28)
    let sandbox = FormId(0x00019269); // AllistairTenpennySandboxHome (常時)

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut ai = AiManager::new();
    ai.register_actor(refr, base, &master);

    // GameDaysPassed: 5=金曜, 6=土曜, 7=日曜 (dow = days % 7)。
    let at = |ai: &mut AiManager, vm: &mut ScriptVm, days: f32, hour: f32| {
        drive_with(ai, vm, &master, refr, days, hour)
    };
    // 金曜 12:30: Eat12 (上位の MS12 系条件は全て不成立であることの裏付け)。
    assert_eq!(at(&mut ai, &mut vm, 5.0, 12.5), Some(eat12));
    // 金曜 21:30: Eat21。
    assert_eq!(at(&mut ai, &mut vm, 5.0, 21.5), Some(eat21));
    // 金曜 22:30: Sleep の曜日ゲート (土曜) が閉じているため Sandbox。
    // ゲートを跨ぐ前は切り替わらない。
    assert_eq!(at(&mut ai, &mut vm, 5.0, 22.5), Some(sandbox));
    // 土曜 21:30: リスト順が上の Eat21 が開いている間はそちら。
    assert_eq!(at(&mut ai, &mut vm, 6.0, 21.5), Some(eat21));
    // 土曜 22:30: Eat21 が閉じ、曜日ゲートが開いた Sleep へ切り替わる。
    assert_eq!(at(&mut ai, &mut vm, 6.0, 22.5), Some(sleep_sat));
    assert_eq!(at(&mut ai, &mut vm, 6.0, 23.99), Some(sleep_sat));
    // 日曜 02:00: 土曜に開いた窓 [20,28) の深夜跨ぎで Sleep が続く。
    assert_eq!(at(&mut ai, &mut vm, 7.0, 2.0), Some(sleep_sat));
    assert_eq!(at(&mut ai, &mut vm, 7.0, 3.99), Some(sleep_sat));
    // 日曜 04:00: 窓が閉じ Sandbox へ戻る。
    assert_eq!(at(&mut ai, &mut vm, 7.0, 4.0), Some(sandbox));
    // 日曜 12:30: 通常ローテーション (Eat12) に戻る。
    assert_eq!(at(&mut ai, &mut vm, 7.0, 12.5), Some(eat12));
}

/// Balcony ゲート: subject 構築が NPC の所持品を投入することの証明。
///
/// AllistairTenpennyBalconyC9x12 の唯一の条件は
/// GetItemCount(0x00004353) >= 1 で、Tenpenny の NPC レコードは
/// 0x00004353 (WEAP) を 1 個所持する。原典ではこの条件はアクターの
/// 実所持品で評価される。以前は subject_for_base が所持品・装備を
/// 投入せず AI 評価経路では常に偽だった (旧テスト
/// documented_gap_balcony_gate_blocked_by_subject_inventory が固定)。
/// subject 構築が CNTO / アウトフィット / WNAM から所持品を導出
/// するようになり、本番経路の subject で真になることを示す。
/// 対照として、持たない NPC (Walter) の subject では偽のまま。
#[test]
fn balcony_gate_opens_with_subject_inventory() {
    let Some(master) = load_master() else { return };
    let base = FormId(0x000156E0); // AllistairTenpenny
    let balcony_c = master
        .pack_map
        .values()
        .find(|p| p.editor_id.as_deref() == Some("AllistairTenpennyBalconyC9x12"))
        .expect("BalconyC record");
    // スケジュール自体は金曜 15:00 で有効 ([9,21) の窓)。
    let friday_15 = fo3_esm::ScheduleInstant {
        month: 7,
        day_of_week: 5,
        day_of_month: 17,
        hour: 15.0,
        abs_day: 5,
    };
    assert!(balcony_c.schedule_active(&friday_15, None));

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);

    // 本番経路の subject に CNTO 実値が投入されている。
    let subject = subject_for_base(&master, base);
    assert_eq!(subject.inventory.get(&FormId(0x0000_4353)), Some(&1));
    assert_eq!(subject.inventory.get(&FormId(0x0007_47D4)), Some(&1));
    assert_eq!(subject.inventory.get(&FormId(0x0009_6CB7)), Some(&1));
    // CNTO の 0x0002964A は LVLI "ClipSniperRifle5" (flags & 0x04 =
    // 全エントリ付与): リスト自体ではなく解決先 0x0006B53C x5 が
    // CNTO 個数 2 倍の x10 で入る。
    assert!(!subject.inventory.contains_key(&FormId(0x0002_964A)));
    assert_eq!(subject.inventory.get(&FormId(0x0006_B53C)), Some(&10));

    let ctx = ConditionContext {
        speaker: Some(FormId(0x0A00_0002)),
        subject,
        quest_stages: vm.quest_stages.clone(),
        ..Default::default()
    };
    assert!(
        fo3_script::evaluate_conditions(&balcony_c.conditions, &ctx, &vm),
        "所持品を投入した subject では BalconyC の条件は真になる"
    );

    // 対照: 0x00004353 を持たない NPC (Walter Brennan) の subject では偽。
    let walter = FormId(0x0000_0A64);
    let walter_subject = subject_for_base(&master, walter);
    assert!(!walter_subject.inventory.contains_key(&FormId(0x0000_4353)));
    let walter_ctx = ConditionContext {
        speaker: Some(FormId(0x0A00_0003)),
        subject: walter_subject,
        quest_stages: vm.quest_stages.clone(),
        ..Default::default()
    };
    assert!(
        !fo3_script::evaluate_conditions(&balcony_c.conditions, &walter_ctx, &vm),
        "対象アイテムを持たない NPC では BalconyC の条件は偽のまま"
    );
}

/// 装備導出の実データ証明: MQDad の Pip-Boy と Tenpenny の武器。
/// - IDLE 0x00022C10 は GetEquipped(0x000236D8) == 1 でゲートされる。
///   0x000236D8 は ARMO "PipBoyNPC" (スロット = Pip-Boy) で、
///   MQDad (0x00019CEF) は CNTO に 1 個持ち、原典では装備して現れる。
/// - Tenpenny の CNTO の武器 0x00004353 は「出現順の最初の武器」
///   規則 (戦闘装備解決と同じ) で装備集合に入る。
#[test]
fn subject_equipment_matches_real_records() {
    let Some(master) = load_master() else { return };
    let pipboy = FormId(0x0002_36D8);
    let mqdad = subject_for_base(&master, FormId(0x0001_9CEF));
    assert!(
        mqdad.equipped.contains(&pipboy),
        "MQDad の subject は Pip-Boy を装備している"
    );
    // 持っていない Walter の subject では装備に入らない。
    let walter = subject_for_base(&master, FormId(0x0000_0A64));
    assert!(!walter.equipped.contains(&pipboy));

    // IDLE 0x00022C10 の GetEquipped 条件だけを取り出して評価する。
    let idle = master.idle_map.get(&FormId(0x0002_2C10)).expect("idle");
    let equip_conds: Vec<_> = idle.conditions.iter().filter(|c| c.function_index == 182).cloned().collect();
    assert_eq!(equip_conds.len(), 1);
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let ctx_for = |subject| ConditionContext {
        subject,
        quest_stages: vm.quest_stages.clone(),
        ..Default::default()
    };
    assert!(
        fo3_script::evaluate_conditions(&equip_conds, &ctx_for(mqdad), &vm),
        "MQDad では GetEquipped(PipBoyNPC) == 1 が成立する"
    );
    assert!(
        !fo3_script::evaluate_conditions(&equip_conds, &ctx_for(walter), &vm),
        "Walter では GetEquipped(PipBoyNPC) == 1 が成立しない"
    );

    // Tenpenny: CNTO の武器が装備集合に入る。
    let tenpenny = subject_for_base(&master, FormId(0x0001_56E0));
    assert!(
        tenpenny.equipped.contains(&FormId(0x0000_4353)),
        "Tenpenny の subject は CNTO の武器を装備している"
    );
}

/// LVLI 解決の実データ証明 (flags & 0x04 = 全エントリ付与経路)。
/// CNTO が flags & 0x04 の LVLI を参照する NPC を実データから探し、
/// その LVLI のレベル以下エントリが全て subject の所持品に現れる
/// ことを確認する (WithAmmo 系リストが供給元)。走査順は FormID 昇順。
#[test]
fn subject_inventory_resolves_use_all_leveled_lists() {
    let Some(master) = load_master() else { return };
    let mut npc_ids: Vec<FormId> = master.npc_map.keys().copied().collect();
    npc_ids.sort_by_key(|f| f.0);
    let mut checked = 0;
    for base in npc_ids {
        let npc = &master.npc_map[&base];
        let level = npc.base_data.map(|b| b.level as i32).unwrap_or(0).max(1);
        for inv in &npc.inventory {
            let Some(lvli) = master.lvli_map.get(&inv.item) else {
                continue;
            };
            if lvli.flags & 0x04 == 0 {
                continue;
            }
            let expected: Vec<FormId> = lvli
                .entries
                .iter()
                .filter(|e| e.level as i32 <= level && !master.lvli_map.contains_key(&e.item))
                .map(|e| e.item)
                .collect();
            if expected.is_empty() {
                continue;
            }
            let subject = subject_for_base(&master, base);
            for item in &expected {
                assert!(
                    subject.inventory.get(item).copied().unwrap_or(0) > 0,
                    "NPC {:08X} の subject に LVLI 全付与エントリ {:08X} が無い",
                    base.0,
                    item.0
                );
            }
            checked += 1;
            if checked >= 3 {
                return;
            }
        }
    }
    assert!(checked > 0, "flags & 0x04 の LVLI を CNTO に持つ NPC が見つかる");
}

/// apply_active_package_idles と同一レシピの条件コンテキストを構築する。
fn idle_ctx(
    master: &EsmMasterContext,
    vm: &ScriptVm,
    refr: FormId,
    base: FormId,
) -> ConditionContext {
    let mut ctx = ConditionContext {
        speaker: Some(refr),
        target: None,
        speaker_pos: glam::Vec3::ZERO,
        player_pos: glam::Vec3::ZERO,
        quest_stages: vm.quest_stages.clone(),
        quest_stage_history: HashMap::new(),
        inventory: vm.inventory.clone(),
        is_female: vm.player_is_female,
        speaker_voice_type: None,
        script_vars: Default::default(),
        subject: subject_for_base(master, base),
        faction_combat_reactions: master.build_faction_combat_reactions(),
        ..Default::default()
    };
    let instant = fo3_engine::ai::schedule_instant_from_vm(vm);
    ctx.world.game_hour = instant.hour;
    ctx.world.day_of_week = instant.day_of_week as u32;
    ctx
}

#[test]
fn smoking_idle_excluded_for_mqdad_included_for_walter() {
    let Some(master) = load_master() else { return };
    let pack = master
        .pack_map
        .get(&FormId(0x0001953C)) // MegWalterBreak10x1
        .expect("MegWalterBreak10x1");
    let smoking = "meshes\\characters\\_male\\idleanims\\smokingstanding.kf".to_string();

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);

    // 無条件解決ではどちらのアクターでも候補に現れる。
    let unfiltered = fo3_engine::action::resolve_idle_kf_from_pack(&master, pack);
    assert_eq!(unfiltered, vec![smoking.clone()]);

    // 条件を満たすアクター (Walter, 0x00000A64): GetIsID(MQDad) != 1 が
    // 成立し、残りの実行時状態条件も既定状態で成立 → 候補に残る。
    let walter_ctx = idle_ctx(&master, &vm, FormId(0x0A00_0003), FormId(0x00000A64));
    let walter = resolve_idle_kf_from_pack_filtered(&master, pack, &walter_ctx, &vm);
    assert_eq!(walter, vec![smoking.clone()], "Walter では喫煙 Idle が選ばれる");

    // 条件を満たさないアクター (MQDad, 0x00019CEF): GetIsID(MQDad) != 1 が
    // 偽 → 条件付き Idle は決して選ばれない。
    let dad_ctx = idle_ctx(&master, &vm, FormId(0x0A00_0004), FormId(0x00019CEF));
    let dad = resolve_idle_kf_from_pack_filtered(&master, pack, &dad_ctx, &vm);
    assert!(dad.is_empty(), "MQDad では喫煙 Idle が除外される: {:?}", dad);
}

#[test]
fn pylon_shake_idle_follows_prime_anim_var() {
    let Some(master) = load_master() else { return };
    let pack = master
        .pack_map
        .get(&FormId(0x00060C1D)) // MQ11PrimeShutDownGate
        .expect("MQ11PrimeShutDownGate");
    let shake = "meshes\\creatures\\libertyprime\\idleanims\\pilonshake.kf".to_string();
    let prime_base = FormId(0x0005FD26); // MQ11LibertyPrime (CREA)

    // クエスト変数が未設定 (GetQuestVariable(MQ11LD, PrimeAnimVar) = 0)
    // の間は条件が偽で、候補から外れる。
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let ctx = idle_ctx(&master, &vm, FormId(0x0A00_0005), prime_base);
    let off = resolve_idle_kf_from_pack_filtered(&master, pack, &ctx, &vm);
    assert!(off.is_empty(), "PrimeAnimVar=0 では pilonShake は選ばれない: {:?}", off);

    // クエストスクリプト変数 PrimeAnimVar (idx 9) を 1 にすると
    // 条件が真になり、同じパッケージ・同じアクターで候補に現れる。
    vm.set_quest_script_variable(FormId(0x0006023F), "PrimeAnimVar", 1.0);
    let ctx = idle_ctx(&master, &vm, FormId(0x0A00_0005), prime_base);
    let on = resolve_idle_kf_from_pack_filtered(&master, pack, &ctx, &vm);
    assert_eq!(on, vec![shake], "PrimeAnimVar=1 で pilonShake が選ばれる");
}

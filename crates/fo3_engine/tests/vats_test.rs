//! V.A.T.S. 状態機械の実データ回帰テスト (S-PLR-7)。
//!
//! CG02 の BB 銃練習の文脈を再現する: 実 ESM から BB 銃と
//! ラッドローチ (敵対クリーチャー) を引き、配置したローチへ
//! V.A.T.S. 入場 → 部位選択 → 2 発予約 (AP は仮想プールから
//! 正典費用で減る) → 確定 → 再生 (原典間隔で発火し、実 AP が
//! 消費され、命中抽選は種付き RNG で決定的) までを通す。
//! あわせて取消し (予約 1 件戻しと全取消し) で実 AP が
//! 触れられないことを確認する。
//!
//! 実 ESM が無い環境ではスキップする (既存テストと同じ方式)。

use std::collections::HashMap;
use std::sync::Arc;

use fo3_combat::{CombatRng, CombatSettings, GlobalRng};
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::types::GameTarget;
use fo3_engine::vats::{VatsPhase, VatsState};
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

fn find_esm_path() -> Option<std::path::PathBuf> {
    if let Ok(dir) = std::env::var("FO3_DATA_DIR") {
        let p = std::path::PathBuf::from(dir).join("Fallout3.esm");
        if p.exists() {
            return Some(p);
        }
    }
    [
        r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm",
        ESM_PATH,
    ]
    .iter()
    .map(std::path::PathBuf::from)
    .find(|p| p.exists())
}

const PLAYER: FormId = FormId(0x0000_0014);
/// テスト用の配置参照 FormID (実在の配置と衝突しない値)。
const ROACH_REF: u32 = 0x00F0_0D01;
/// 命中抽選の種 (決定論の検証用)。
const SEED: u32 = 0x00C0_FFEE;

fn build_game() -> Option<GameState> {
    let path = find_esm_path()?;
    let mut reader = EsmReader::open(&path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(0.0, 0.0, 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    Some(GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: String::new(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: HashMap::new(),
        markers_by_cell: HashMap::new(),
        refrs_by_cell: HashMap::new(),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: fo3_engine::ai::AiManager::new(),
        combat,
        inventory: fo3_engine::inventory::PlayerInventory::new(),
        interactables: Vec::new(),
        focused_interactable: None,
        refr_bindings: HashMap::new(),
        animators: HashMap::new(),
        player,
        anim,
        streamer: None,
        stream_loader: None,
        sound_engine: fo3_engine::sound::SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    })
}

/// プレイヤー AV を種付けする (AGI 5 → 最大 AP 75、Small Guns 50、
/// 部位コンディション満タン)。
fn seed_player_avs(game: &mut GameState) {
    let mut avs: HashMap<u16, f64> = HashMap::new();
    avs.insert(10, 5.0); // Agility
    avs.insert(41, 50.0); // Small Guns
    avs.insert(16, 100.0); // Health
    for idx in 25..=31u16 {
        avs.insert(idx, 100.0); // 部位コンディション
    }
    game.vm.actor_values_by_index.insert(PLAYER, avs);
}

fn player_ap(game: &GameState) -> f32 {
    fo3_engine::hud_state::player_vitals(game).ap_current
}

#[test]
fn vats_bb_gun_vs_radroach_full_cycle() {
    let Some(mut game) = build_game() else {
        return;
    };
    let master = game.master_context.clone();

    // 実レコード: BB 銃 (CG02 練習用の CG02WeapBBGun を優先、
    // 無ければ汎用の WeapBBGun。どちらも実 ESM で実測) と
    // 敵対ラッドローチ。
    let bb_gun = master
        .weapon_map
        .values()
        .find(|w| w.editor_id.as_deref() == Some("CG02WeapBBGun"))
        .or_else(|| {
            master
                .weapon_map
                .values()
                .find(|w| w.editor_id.as_deref() == Some("WeapBBGun"))
        })
        .map(|w| w.form_id);
    let Some(bb_gun) = bb_gun else {
        panic!("BBGun が実 ESM に無い");
    };
    // 対象は CG02 の練習ラッドローチを優先する (実測: AIDT
    // 攻撃性 0 / ファクション反応は中立だが、原典では正規の
    // V.A.T.S. 対象。戦闘開始モデルでは対象にならないことは
    // vats_is_targetable の根拠として実測済み)。
    let roach = master
        .creature_map
        .values()
        .filter(|c| c.edid.to_ascii_lowercase().contains("radroach"))
        .min_by_key(|c| {
            if c.edid == "CG02Radroach" {
                0
            } else if c.body_part_data.is_some() {
                1
            } else {
                2
            }
        })
        .map(|c| (c.form_id, c.edid.clone(), c.name.clone()));
    let Some((roach_base, roach_edid, roach_name)) = roach else {
        panic!("ラッドローチが実 ESM に無い");
    };
    eprintln!("BB gun: {:?}, roach: {} ({})", bb_gun, roach_edid, roach_name);

    // 配置: プレイヤー (原点) の 300 単位先にローチを置く。
    game.player.player_camera.current_eye = Vec3::new(0.0, 0.0, 118.0);
    game.interactables.push(InteractableObject {
        cell_id: None,
        form_id: ROACH_REF,
        base_id: roach_base.0,
        edid: roach_edid,
        name: roach_name,
        position: Vec3::new(300.0, 0.0, 0.0),
        height: 40.0,
        radius: 45.0,
        kind: InteractableKind::Actor {
            form_id: ROACH_REF,
            base_form_id: roach_base.0,
            is_dead: false,
        },
    });
    seed_player_avs(&mut game);

    // BB 銃と弾薬を所持して装備する (原典 V.A.T.S. 弾薬消費検証用)。
    game.add_player_item(bb_gun, 1);
    let bb_ammo = game
        .master_context
        .weapon_map
        .get(&bb_gun)
        .and_then(|w| w.ammo_id)
        .expect("BB 銃に ammo_id が必要");
    game.add_player_item(bb_ammo, 50);
    let equipped = game
        .combat
        .equip_player_weapon(&game.inventory, &game.master_context, bb_gun);
    assert!(equipped, "BB 銃を装備できない");
    let weapon = game
        .combat
        .player_weapon_attack(&game.inventory, &game.master_context)
        .expect("装備武器の解決");
    let settings = CombatSettings::from_gmst_map(&master.gmst_map);
    let cost = fo3_combat::attack_ap_cost(&weapon, &settings);
    assert!(cost > 0.0, "BB 銃の AP 費用が 0");
    let ap_max = fo3_combat::max_action_points(5.0, &settings);
    assert_eq!(ap_max, 75.0, "最大 AP = 65 + 2*AGI(5)");
    assert_eq!(player_ap(&game), 75.0);
    eprintln!("BB gun AP cost: {cost}");

    let subject = fo3_engine::actor_state::subject_for_base(&master, roach_base);
    let roach_max_health = subject
        .base_actor_values
        .get(&fo3_combat::av::HEALTH)
        .copied()
        .unwrap_or(0.0);
    assert!(roach_max_health > 0.0);

    let mut vats = VatsState::new();
    vats.seed_rng(SEED);

    // --- 取消しの往復 (実 AP は一切動かない) ---
    assert!(game.vats_enter(&mut vats), "V.A.T.S. へ入場できない");
    assert_eq!(vats.phase, VatsPhase::Selecting);
    assert_eq!(vats.targets.len(), 1, "対象はローチ 1 体のはず");
    let target = &vats.targets[0];
    assert_eq!(target.ref_id, ROACH_REF);
    assert!(
        target.parts.len() >= 2,
        "BPTD 部位が解決できていない: {} 件",
        target.parts.len()
    );
    assert!(!target.parts_unresolved);
    for part in &target.parts {
        assert!(
            part.chance > 0.0 && part.chance <= 0.95,
            "部位 {} の命中率が範囲外: {}",
            part.name,
            part.chance
        );
        eprintln!(
            "  part {} (node {}) chance {:.2} cond {:.2}",
            part.name, part.node_name, part.chance, part.condition_percent
        );
    }
    assert!(game.vats_queue_current(&mut vats));
    assert_eq!(vats.queue.len(), 1);
    assert!((vats.ap_override - (75.0 - cost)).abs() < 0.01);
    assert_eq!(player_ap(&game), 75.0, "予約だけでは実 AP は減らない");
    // 1 件戻し → 仮想プールが復元する。
    game.vats_cancel_step(&mut vats);
    assert_eq!(vats.queue.len(), 0);
    assert!((vats.ap_override - 75.0).abs() < 0.01);
    assert!(vats.is_selecting());
    // 空で戻す → 退出する。実 AP は不変。
    game.vats_cancel_step(&mut vats);
    assert_eq!(vats.phase, VatsPhase::Inactive);
    assert_eq!(player_ap(&game), 75.0);

    // --- 本番: 2 発予約 → 確定 → 再生 ---
    assert!(game.vats_enter(&mut vats));
    // 胴 (無ければ命中率最大の部位) を狙う。
    let torso_idx = vats.targets[0]
        .parts
        .iter()
        .position(|p| p.name.to_ascii_lowercase().contains("torso"))
        .unwrap_or_else(|| {
            vats.targets[0]
                .parts
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.chance.partial_cmp(&b.1.chance).unwrap())
                .map(|(i, _)| i)
                .unwrap_or(0)
        });
    vats.current_part = torso_idx;
    let queued_chance = vats.targets[0].parts[torso_idx].chance;
    assert!(game.vats_queue_current(&mut vats));
    assert!(game.vats_queue_current(&mut vats));
    assert_eq!(vats.queue.len(), 2);
    assert!(
        (vats.ap_override - (75.0 - 2.0 * cost)).abs() < 0.01,
        "仮想 AP: {} (期待 {})",
        vats.ap_override,
        75.0 - 2.0 * cost
    );
    game.vats_accept(&mut vats);
    assert_eq!(vats.phase, VatsPhase::Playback);
    // 再生中の被ダメージ倍率は ESM 実測 0.1。
    let mult = game.vats_player_damage_mult(&vats);
    assert!((mult - 0.1).abs() < 0.001, "fVATSPlayerDamageMult = {mult}");
    // 世界時間スケールは 1/6。
    let scale = game.vats_world_time_scale(&vats);
    assert!((scale - 1.0 / 6.0).abs() < 0.001, "時間スケール = {scale}");

    // 再生を駆動する (間隔 0.17 秒に対し dt 0.05)。
    let mut frames = 0;
    while vats.phase != VatsPhase::Inactive && frames < 200 {
        let directive = game.vats_frame(&mut vats, 0.05);
        assert_eq!(directive, fo3_engine::vats_control::VatsFrameDirective::SlowWorld);
        frames += 1;
    }
    assert_eq!(vats.phase, VatsPhase::Inactive, "再生が終わらない");
    assert_eq!(vats.resolved.len(), 2, "解決結果は 2 件のはず");

    // 命中抽選は種付き RNG の列と一致する (決定的)。
    let mut expect_rng = GlobalRng::seeded(SEED);
    let mut total_damage = 0.0f32;
    for (i, result) in vats.resolved.iter().enumerate() {
        let roll = expect_rng.next_f32();
        assert_eq!(
            result.hit,
            roll < result.chance,
            "発 {i}: 抽選 {roll} vs 命中率 {}",
            result.chance
        );
        assert!(
            (result.chance - queued_chance).abs() < 0.001,
            "発 {i}: 発火時命中率 {} が表示値 {queued_chance} とずれる",
            result.chance
        );
        if result.hit {
            assert!(result.damage > 0.0, "命中したのにダメージ 0");
        } else {
            assert_eq!(result.damage, 0.0);
        }
        total_damage += result.damage;
    }
    // 実 AP は 2 発分消費された。
    let ap_after = player_ap(&game);
    assert!(
        (ap_after - (75.0 - 2.0 * cost)).abs() < 0.01,
        "再生後の AP {ap_after} (期待 {})",
        75.0 - 2.0 * cost
    );
    // V.A.T.S. 発射ごとに弾薬が両ストアで消費された (50 -> 48)。
    assert_eq!(game.inventory.get_count(bb_ammo), 48, "V.A.T.S. 2 発後の inventory 残弾");
    assert_eq!(game.vm.get_item_count(bb_ammo), 48, "V.A.T.S. 2 発後の VM 残弾");
    // 体力は解決ダメージの合計だけ減っている (全弾外れなら
    // 戦闘状態に体力は未記録 = 最大のまま)。
    let health_after = game
        .combat
        .actor_state_mut(ROACH_REF)
        .health
        .unwrap_or(roach_max_health);
    let expected_health = (roach_max_health - total_damage).max(0.0);
    assert!(
        (health_after - expected_health).abs() < 0.01,
        "ローチ体力 {health_after} (期待 {expected_health})"
    );
    eprintln!(
        "resolved: {:?}, AP 75 -> {ap_after}, health {roach_max_health} -> {health_after}",
        vats.resolved
    );
}

/// 近接 (Baseball Bat) の再生: 命中率 100% 帯 (距離 <=
/// fVATSMeleeMaxDistance) で命中・ダメージ・死亡反映までを通す。
/// BB 銃テスト (全弾外れ側) と対になる命中側の固定。
#[test]
fn vats_baseball_bat_melee_hits_and_kills() {
    let Some(mut game) = build_game() else {
        return;
    };
    let master = game.master_context.clone();
    let bat = master
        .weapon_map
        .values()
        .find(|w| {
            w.editor_id
                .as_deref()
                .map(|e| e.to_ascii_lowercase().contains("baseballbat"))
                .unwrap_or(false)
        })
        .map(|w| w.form_id);
    let Some(bat) = bat else {
        panic!("Baseball Bat が実 ESM に無い");
    };
    let roach = master
        .creature_map
        .values()
        .filter(|c| c.edid.to_ascii_lowercase().contains("radroach"))
        .min_by_key(|c| if c.edid == "CG02Radroach" { 0 } else { 1 })
        .map(|c| (c.form_id, c.edid.clone(), c.name.clone()));
    let Some((roach_base, roach_edid, roach_name)) = roach else {
        panic!("ラッドローチが実 ESM に無い");
    };
    game.player.player_camera.current_eye = Vec3::new(0.0, 0.0, 118.0);
    game.interactables.push(InteractableObject {
        cell_id: None,
        form_id: ROACH_REF,
        base_id: roach_base.0,
        edid: roach_edid,
        name: roach_name,
        position: Vec3::new(300.0, 0.0, 0.0),
        height: 40.0,
        radius: 45.0,
        kind: InteractableKind::Actor {
            form_id: ROACH_REF,
            base_form_id: roach_base.0,
            is_dead: false,
        },
    });
    seed_player_avs(&mut game);
    game.inventory.add_item(bat, 1, "Baseball Bat");
    assert!(game
        .combat
        .equip_player_weapon(&game.inventory, &game.master_context, bat));
    let weapon = game
        .combat
        .player_weapon_attack(&game.inventory, &game.master_context)
        .expect("装備武器の解決");
    assert!(
        weapon.weapon_type <= 2,
        "バットは近接種別のはず: {}",
        weapon.weapon_type
    );
    let settings = CombatSettings::from_gmst_map(&master.gmst_map);
    let cost = fo3_combat::attack_ap_cost(&weapon, &settings);
    assert!(cost > 0.0);
    let subject = fo3_engine::actor_state::subject_for_base(&master, roach_base);
    let roach_max_health = subject
        .base_actor_values
        .get(&fo3_combat::av::HEALTH)
        .copied()
        .unwrap_or(0.0);
    assert!(roach_max_health > 0.0);

    let mut vats = VatsState::new();
    vats.seed_rng(SEED);
    assert!(game.vats_enter(&mut vats));
    // 近接の命中率は距離 300 (上限) で原典式の上限:
    // 近接分岐の odds 100 が fVATSMaxChance 95 でクランプされ
    // 0.95 になる (原典でも V.A.T.S. 命中率は 95% を超えない)。
    let part = vats.current_part().expect("フォーカス部位");
    assert!(
        (part.chance - 0.95).abs() < 0.001,
        "近接の命中率 {} (期待 0.95)",
        part.chance
    );
    assert!(game.vats_queue_current(&mut vats));
    assert!(game.vats_queue_current(&mut vats));
    game.vats_accept(&mut vats);
    let mut frames = 0;
    while vats.phase != VatsPhase::Inactive && frames < 200 {
        game.vats_frame(&mut vats, 0.05);
        frames += 1;
    }
    assert_eq!(vats.phase, VatsPhase::Inactive);
    assert_eq!(vats.resolved.len(), 2);
    // 1 発目は必ず命中してダメージが入る。
    assert!(vats.resolved[0].hit, "近接 1 発目が外れた: {:?}", vats.resolved[0]);
    assert!(vats.resolved[0].damage > 0.0);
    let total_damage: f32 = vats.resolved.iter().map(|r| r.damage).sum();
    // 体力台帳は解決ダメージの合計と一致する (0 でクランプ)。
    let health_after = game
        .combat
        .actor_state_mut(ROACH_REF)
        .health
        .expect("命中したので体力が記録されている");
    assert!(
        (health_after - (roach_max_health - total_damage).max(0.0)).abs() < 0.01,
        "体力 {health_after} (期待 {})",
        (roach_max_health - total_damage).max(0.0)
    );
    // 実 AP は 2 件分消費される (空振りでも実行時点で消費)。
    let ap_after = player_ap(&game);
    assert!(
        (ap_after - (75.0 - 2.0 * cost)).abs() < 0.01,
        "AP {ap_after} (期待 {})",
        75.0 - 2.0 * cost
    );
    // 倒し切った場合は死亡反映 (配置フラグ) まで届いている。
    if vats.resolved.iter().any(|r| r.killed) {
        let obj = game
            .interactables
            .iter()
            .find(|o| o.form_id == ROACH_REF)
            .expect("配置");
        match &obj.kind {
            InteractableKind::Actor { is_dead, .. } => {
                assert!(*is_dead, "死亡が配置フラグへ反映されていない")
            }
            _ => panic!("種別が変わっている"),
        }
        assert_eq!(health_after, 0.0);
    }
    eprintln!(
        "melee resolved: {:?}, AP 75 -> {ap_after}, health {roach_max_health} -> {health_after}",
        vats.resolved
    );
}

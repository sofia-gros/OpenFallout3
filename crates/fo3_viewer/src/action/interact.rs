//! # インタラクション & オブジェクト操作アクション
//!
//! ドア遷移、コンテナ開閉、アイテム拾得、NPC 会話開始、ターミナル起動アクション。
//! 参照元:
//! - Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`
//! - `menus/dialog/dialog_menu.xml`, `menus/terminal/terminal_menu.xml`

use crate::app::ViewerState;
use crate::interact::{InteractableKind, InteractableObject};
use crate::interactive_anim::InteractiveAnimator;
use crate::ui::{DialogChoice, DialogState, HackingUiState, LockpickUiState, TerminalState, ViewerMode};
use fo3_esm::records::refr::LockData;
use fo3_esm::{DialRecord, EsmMasterContext, FormId, InfoRecord, TermRecord};
use fo3_script::{evaluate_conditions, ConditionContext, ScriptVm};
use std::collections::HashMap;

/// 施錠対象に対するプレイヤーのアクセス結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LockAccess {
    /// そのまま作動を続行できる (解錠済み、または鍵で解錠した)。
    Proceed,
    /// 作動を中止する (施錠中。ロックピック画面へ遷移した場合を含む)。
    Blocked,
}

/// 施錠されたドア・コンテナへのプレイヤー作動を、原典のドアアクセス
/// 判定の構造で処理する: 既に解錠済みなら通過し、錠前の鍵を所持して
/// いればその場で解錠して通過する。鍵が無くても、開錠可能な錠前
/// (Impossible バンド以外) かつボビーピンを所持していれば、スキル
/// ゲートを経てロックピック画面へ遷移する。どれにも当てはまらなけ
/// れば施錠されたまま作動できない。
fn player_lock_access(
    app: &mut ViewerState,
    target_form_id: u32,
    lock: &LockData,
    target_name: &str,
) -> LockAccess {
    let target = FormId(target_form_id);
    if app.vm.is_unlocked(target) {
        return LockAccess::Proceed;
    }
    if let Some(key) = lock.key {
        if app.vm.get_item_count(key) > 0 {
            app.vm.unlock(target);
            println!("  - 鍵を使って解錠しました。");
            return LockAccess::Proceed;
        }
    }
    let settings = fo3_ui::UiSettings::from_gmst_map(&app.master_context.gmst_map);
    let band = fo3_ui::lock_band(lock.lock_level as i32, &settings);
    if band >= 5 {
        println!(
            "  - この錠前は鍵でしか開きません (難易度: {})。",
            lock.lock_level
        );
        return LockAccess::Blocked;
    }
    let pins = app
        .vm
        .get_item_count(FormId(crate::ui::lockpick::BOBBY_PIN_FORM_ID));
    if pins == 0 {
        println!("  - 開錠にはボビーピンが必要です。");
        return LockAccess::Blocked;
    }
    let skill = player_actor_value(&app.vm, "Lockpick") as i32;
    match fo3_ui::gate(lock.lock_level as i32, skill, &settings) {
        fo3_ui::LockGate::SkillTooLow { required, .. } => {
            // 原典のスキル不足メッセージ (ゲーム内では英語原文で表示される)
            println!(
                "  - You need a lockpick skill of {} to pick this lock.",
                required
            );
            LockAccess::Blocked
        }
        fo3_ui::LockGate::Allowed { .. } => {
            let mut rng = fo3_ui::XorShiftRng::new(seed_rng());
            let state = LockpickUiState::new(
                target_form_id,
                target_name.to_string(),
                lock.lock_level,
                skill,
                settings,
                pins,
                &mut rng,
            );
            println!("  - ロックピック画面へ遷移します。");
            app.set_viewer_mode(ViewerMode::Lockpick(state), None);
            LockAccess::Blocked
        }
    }
}

/// フォーカス中オブジェクトに対するインタラクトアクション (`E` キー) を実行する。
pub fn perform_interact(app: &mut ViewerState) {
    let focused = match &app.focused_interactable {
        Some(f) => f.clone(),
        None => {
            println!("[インタラクト] 正面に操作可能なオブジェクトがありません。");
            return;
        }
    };

    println!("[インタラクト実行] {}", focused.prompt_text());

    // Phase 10: オブジェクトスクリプト (OnActivate) の実行とアクティベート抑制判定
    // 参照元: references/openmw/apps/openmw/mwworld/refdata.cpp (Flag_SuppressActivate)
    let target_id = FormId(focused.form_id);
    let player_id = FormId(0x00000014);
    if let Ok(suppressed) = app
        .dispatcher
        .dispatch_activate(target_id, player_id, &mut app.vm)
    {
        if suppressed {
            println!("  - スクリプト (OnActivate) によりアクティベートが抑制・処理されました。");
            return;
        }
    }

    match &focused.kind {
        InteractableKind::Door {
            teleport,
            lock,
            is_open,
        } => {
            if let Some(l) = lock {
                if player_lock_access(app, focused.form_id, l, &focused.name)
                    == LockAccess::Blocked
                {
                    return;
                }
            }
            if let Some(ref tp) = teleport {
                super::door::handle_door_transition(app, tp);
                return;
            } else {
                let currently_open = *is_open;
                let target_open = !currently_open;
                println!(
                    "  - 通常ドア開閉アニメーション起動: {} (現在: {})",
                    if target_open { "開く" } else { "閉じる" },
                    if currently_open { "開" } else { "閉" }
                );
                let form_id = focused.form_id;
                if let Some(binding) = app.refr_bindings.get(&form_id) {
                    let anim = app.animators.entry(form_id).or_insert_with(|| {
                        InteractiveAnimator::from_binding(binding, currently_open)
                    });
                    anim.toggle();
                }

                // インタラクティブ対象の状態を更新
                if let Some(obj) = app.interactables.iter_mut().find(|o| o.form_id == form_id) {
                    if let InteractableKind::Door {
                        ref mut is_open, ..
                    } = obj.kind
                    {
                        *is_open = target_open;
                    }
                }
                if let Some(ref mut obj) = app.focused_interactable {
                    if obj.form_id == form_id {
                        if let InteractableKind::Door {
                            ref mut is_open, ..
                        } = obj.kind
                        {
                            *is_open = target_open;
                        }
                    }
                }
            }
        }
        InteractableKind::Container {
            form_id: _,
            lock,
            is_open,
        } => {
            if let Some(l) = lock {
                if player_lock_access(app, focused.form_id, l, &focused.name)
                    == LockAccess::Blocked
                {
                    return;
                }
            }
            let currently_open = *is_open;
            let target_open = !currently_open;
            println!(
                "  - コンテナ開閉アニメーション起動: \"{}\" -> {}",
                focused.name,
                if target_open { "開く" } else { "閉じる" }
            );
            let form_id = focused.form_id;
            if let Some(binding) = app.refr_bindings.get(&form_id) {
                let anim = app
                    .animators
                    .entry(form_id)
                    .or_insert_with(|| InteractiveAnimator::from_binding(binding, currently_open));
                anim.toggle();
            }

            // インタラクティブ対象の状態を更新
            if let Some(obj) = app.interactables.iter_mut().find(|o| o.form_id == form_id) {
                if let InteractableKind::Container {
                    ref mut is_open, ..
                } = obj.kind
                {
                    *is_open = target_open;
                }
            }
            if let Some(ref mut obj) = app.focused_interactable {
                if obj.form_id == form_id {
                    if let InteractableKind::Container {
                        ref mut is_open, ..
                    } = obj.kind
                    {
                        *is_open = target_open;
                    }
                }
            }
        }
        InteractableKind::Item {
            form_id: base_form_id,
        } => {
            // アイテムをプレイヤーインベントリおよび VM 所持品へ追加
            app.inventory
                .add_item(FormId(*base_form_id), 1, &focused.name);
            app.vm.add_item(FormId(*base_form_id), 1);
            let total = app.inventory.get_count(FormId(*base_form_id));
            println!(
                "  - アイテム取得: \"{}\" (FormID: 0x{:08X}) をインベントリに追加 (所持数: {})",
                focused.name, base_form_id, total
            );

            // 物理ワールドから剛体を削除
            if let Some(binding) = app.refr_bindings.get(&focused.form_id) {
                for rb in &binding.static_rigid_bodies {
                    app.controller.physics_world.remove_rigid_body(*rb);
                }
                for part in &binding.moving_parts {
                    for rb in &part.rigid_bodies {
                        app.controller.physics_world.remove_rigid_body(*rb);
                    }
                }
                // GPU メッシュをスケール 0 にして不可視化
                let mut all_meshes = binding.static_mesh_indices.clone();
                for part in &binding.moving_parts {
                    all_meshes.extend_from_slice(&part.mesh_indices);
                }
                for mesh_idx in all_meshes {
                    if let Some(mesh) = app.scene.meshes.get(mesh_idx) {
                        app.queue.write_buffer(
                            &mesh.model_uniform_buffer,
                            0,
                            bytemuck::cast_slice(&[[[0.0f32; 4]; 4]]),
                        );
                    }
                }
            }

            // インタラクト候補から削除
            app.interactables
                .retain(|obj| obj.form_id != focused.form_id);
            app.focused_interactable = None;
        }
        InteractableKind::Actor {
            form_id: actor_form_id,
            base_form_id,
            is_dead,
        } => {
            if *is_dead {
                println!("  - アクター \"{}\" の所持品を調べます。", focused.name);
                return;
            }
            println!(
                "  - アクター \"{}\" (Base: 0x{:08X}, REFR: 0x{:08X}) との会話を開始します...",
                focused.name, base_form_id, actor_form_id
            );

            let cond_ctx = ConditionContext {
                speaker: Some(FormId(*base_form_id)),
                target: Some(FormId(0x00000014)), // Player FormID
                speaker_pos: focused.position,
                player_pos: app.controller.camera.target,
                quest_stages: app.vm.quest_stages.clone(),
                quest_stage_history: app.vm.quest_manager.get_stage_history_u32(),
                inventory: app.vm.inventory.clone(),
                is_female: app.vm.player_is_female,
                speaker_voice_type: app
                    .master_context
                    .npc_map
                    .get(&FormId(*base_form_id))
                    .and_then(|npc| npc.voice_type),
                script_vars: Default::default(),
                ..Default::default()
            };

            let esm_path = std::path::Path::new(&app.data_dir).join("Fallout3.esm");
            if let Ok(mut reader) = fo3_esm::EsmReader::open(&esm_path) {
                match reader.find_npc_dialogue(FormId(*base_form_id)) {
                    Ok((greeting_candidates, topics)) => {
                        // 挨拶: CTDA を満たす候補から選択する (Phase 11a)。
                        // 旧実装は無条件に最初の候補を使っていた。
                        let mut rng = seed_rng();
                        let passing_greetings: Vec<&InfoRecord> = greeting_candidates
                            .iter()
                            .filter(|info| {
                                info.conditions.is_empty()
                                    || evaluate_conditions(&info.conditions, &cond_ctx, &app.vm)
                            })
                            .collect();
                        let greeting = pick_dialogue_info(&passing_greetings, &mut rng)
                            .map(|g| g.response_text.as_str())
                            .unwrap_or("何か用か？");

                        // TCLT / TCLF のリンク先はマスターコンテキスト (全 ESM)
                        // から FormID で解決する。
                        let master_topics: HashMap<FormId, (&DialRecord, &Vec<InfoRecord>)> =
                            app.master_context
                                .topic_map
                                .values()
                                .map(|(d, infos)| (d.form_id, (d, infos)))
                                .collect();

                        let choices: Vec<DialogChoice> = topics
                            .iter()
                            .filter_map(|(dial, infos)| {
                                build_dialog_choice(
                                    dial,
                                    infos,
                                    &cond_ctx,
                                    &app.vm,
                                    &app.master_context,
                                    &master_topics,
                                    0,
                                    &mut rng,
                                )
                            })
                            .collect();

                        let mut dialog_state = DialogState::new(&focused.name, greeting, choices);

                        // VFS から実機 menus/dialog/dialog_menu.xml をロードして MenuRuntime を構築
                        if let Ok(xml_bytes) = app.vfs.read("menus/dialog/dialog_menu.xml") {
                            let xml_str = String::from_utf8_lossy(&xml_bytes);
                            let top_bracket = app
                                .vfs
                                .read("menus/prefabs/top_bracket.xml")
                                .ok()
                                .map(|b| String::from_utf8_lossy(&b).to_string());
                            let bottom_bracket = app
                                .vfs
                                .read("menus/prefabs/bottom_bracket.xml")
                                .ok()
                                .map(|b| String::from_utf8_lossy(&b).to_string());
                            let list_box = app
                                .vfs
                                .read("menus/prefabs/list_box.xml")
                                .ok()
                                .map(|b| String::from_utf8_lossy(&b).to_string());

                            let loader = |prefab_name: &str| -> Option<String> {
                                let clean = prefab_name.to_lowercase();
                                if clean.contains("top_bracket") {
                                    top_bracket.clone()
                                } else if clean.contains("bottom_bracket") {
                                    bottom_bracket.clone()
                                } else if clean.contains("list_box") {
                                    list_box.clone()
                                } else {
                                    None
                                }
                            };
                            let parser = fo3_render::MenuXmlParser::new(Some(&loader));
                            if let Ok(root) = parser.parse(&xml_str) {
                                let mut runtime = fo3_render::MenuRuntime::new(root);
                                if let Ok(tai_bytes) =
                                    app.vfs.read("textures/interface/interfaceshared.tai")
                                {
                                    let tai_str = String::from_utf8_lossy(&tai_bytes);
                                    runtime.atlas = Some(fo3_render::TextureAtlas::parse(&tai_str));
                                }
                                dialog_state.menu_runtime = Some(runtime);
                                println!("  - 実機 Menu XML (menus/dialog/dialog_menu.xml) ランタイム初期化完了");
                            }
                        }

                        println!(
                            "  - 会話UIモードへ遷移: 挨拶「{}」 (有効選択肢: {} 件)",
                            greeting,
                            dialog_state.choices.len()
                        );
                        app.mode = ViewerMode::Dialog(dialog_state);
                    }
                    _ => {
                        println!(
                            "  - アクター \"{}\" には利用可能な会話データがありません。",
                            focused.name
                        );
                    }
                }
            }
        }
        InteractableKind::Terminal {
            form_id: term_form_id,
            lock,
        } => {
            if let Some(l) = lock {
                if !app.vm.is_unlocked(FormId(focused.form_id)) {
                    // 施錠ターミナル: 鍵/パスワードノートで解錠するか、
                    // ハッキング画面へ遷移する。どちらでもなければ作動できない。
                    let esm_path = std::path::Path::new(&app.data_dir).join("Fallout3.esm");
                    let term_rec = fo3_esm::EsmReader::open(&esm_path)
                        .ok()
                        .and_then(|mut reader| {
                            reader.find_terminal(FormId(*term_form_id)).ok()
                        })
                        .and_then(|rec| rec);
                    match term_rec {
                        Some(rec) => {
                            if !try_terminal_access(app, &focused, l, &rec) {
                                return;
                            }
                        }
                        None => {
                            println!("  - このターミナルは施錠されています (難易度: {})。ハッキングまたは開錠が必要です。", l.lock_level);
                            return;
                        }
                    }
                }
            }
            println!(
                "  - ターミナル \"{}\" (FormID: 0x{:08X}) を起動します...",
                focused.name, term_form_id
            );
            let esm_path = std::path::Path::new(&app.data_dir).join("Fallout3.esm");
            if let Ok(mut reader) = fo3_esm::EsmReader::open(&esm_path) {
                match reader.find_terminal(FormId(*term_form_id)) {
                    Ok(Some(term_rec)) => {
                        let term_state = TerminalState::from_record(&term_rec);
                        println!(
                            "  - ターミナルUIモードへ遷移: \"{}\" (項目: {} 件)",
                            term_state.title,
                            term_state.menu_items.len()
                        );
                        app.set_viewer_mode(ViewerMode::Terminal(term_state), Some(*term_form_id));
                    }
                    _ => {
                        println!("  - ターミナルデータが見つかりませんでした。");
                    }
                }
            }
        }
        InteractableKind::Activator { .. } => {
            println!(
                "  - アクティベーター \"{}\" を作動させました。",
                focused.name
            );
        }
    }
}
/// 施錠ターミナルへのアクセスを試みる。戻り値が true のとき呼び出し側は
/// そのままターミナルを開いてよい (鍵またはパスワードノートで解錠済み)。
/// false のときは作動を中止する (ハッキング画面へ遷移した場合を含む)。
///
/// 手順は原典のターミナル作動の構造に従う: 錠前の鍵を所持していれば
/// その場で解錠し、TERM レコードのパスワードノート (PNAM) を所持して
/// いればそれでログインする。どちらも無ければハッキングへ進むが、
/// 鍵でしか開かない錠前 (Impossible バンド) はハッキングできない。
/// ハッキングの難易度ティアは `fo3_ui::difficulty_tier` (配置側バンドを
/// 対象ティア、TERM の DNAM をフォールバックとする) で決め、スキル
/// ゲートは exe 内蔵 INI 既定値から構築する。
fn try_terminal_access(
    app: &mut ViewerState,
    focused: &InteractableObject,
    lock: &LockData,
    term_rec: &TermRecord,
) -> bool {
    let target = FormId(focused.form_id);
    if let Some(key) = lock.key {
        if app.vm.get_item_count(key) > 0 {
            app.vm.unlock(target);
            println!("  - 鍵を使ってログインしました。");
            return true;
        }
    }
    if let Some(note) = term_rec.password_note {
        if app.vm.get_item_count(note) > 0 {
            app.vm.unlock(target);
            println!("  - パスワードノートを使ってログインしました。");
            return true;
        }
    }
    let settings = fo3_ui::UiSettings::from_gmst_map(&app.master_context.gmst_map);
    let band = fo3_ui::lock_band(lock.lock_level as i32, &settings);
    if band >= 5 {
        println!(
            "  - このターミナルはパスワードでしか開きません (難易度: {})。",
            lock.lock_level
        );
        return false;
    }
    let tier = fo3_ui::difficulty_tier(
        Some(band as i8),
        term_rec.difficulty as i8,
        false,
        0,
        0,
    ) as u8;
    let gate = crate::ui::hacking::hacking_gate_from_exe_defaults();
    let science = player_actor_value(&app.vm, "Science");
    if !gate.allows(science, tier) {
        // ロックピック側のスキル不足メッセージと同じ書式 (原典の表示は英語原文)
        println!(
            "  - You need a science skill of {} to hack this terminal.",
            gate.min_skill[tier as usize] as i32
        );
        return false;
    }
    let dict_bytes = match app.vfs.read("menus/falloutdict.txt") {
        Ok(bytes) => bytes,
        Err(_) => {
            println!("  - ハッキング用辞書 (Menus/FalloutDict.txt) が見つかりません。");
            return false;
        }
    };
    let mut rng = fo3_ui::XorShiftRng::new(seed_rng());
    let session = match crate::ui::hacking::build_session(
        &dict_bytes,
        tier,
        science,
        gate.min_skill[tier as usize],
        &settings,
        &mut rng,
    ) {
        Some(session) => session,
        None => {
            println!("  - ハッキングの単語候補を構築できませんでした。");
            return false;
        }
    };
    let state = HackingUiState::new(focused.form_id, focused.name.clone(), tier, session);
    println!("  - ハッキング画面へ遷移します。");
    app.set_viewer_mode(ViewerMode::Hacking(state), Some(focused.form_id));
    false
}

/// 対話用の軽量 RNG シード (xorshift64 用)。
fn seed_rng() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x2545F4914F6CDD1D)
        | 1
}

/// xorshift64 で [0, n) のインデックスを引く。
fn rand_below(state: &mut u64, n: usize) -> usize {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    if n == 0 {
        0
    } else {
        (x % n as u64) as usize
    }
}

/// 条件を満たした INFO 候補から 1 件を選ぶ。
///
/// 原典の意味論 (Phase 11a): Random フラグ付き候補があればその中から
/// 無作為に選び、無ければ先頭 (ファイル順 = 優先順) を選ぶ。
fn pick_dialogue_info<'a>(
    candidates: &[&'a InfoRecord],
    rng: &mut u64,
) -> Option<&'a InfoRecord> {
    if candidates.is_empty() {
        return None;
    }
    let randoms: Vec<&InfoRecord> = candidates
        .iter()
        .filter(|i| i.is_random())
        .copied()
        .collect();
    if !randoms.is_empty() {
        let idx = rand_below(rng, randoms.len());
        return Some(randoms[idx]);
    }
    candidates.first().copied()
}

/// プレイヤーのアクター値を VM のインデックスストアから引く。
/// chargen 経路がこのストアをまだ埋めていない場合は中立値 50 を返す
/// (Phase 11a seam: プレイヤー AV ストアの統合はキャラクター系の課題)。
fn player_actor_value(vm: &ScriptVm, av_edid: &str) -> f32 {
    let index = match fo3_esm::actor_values::av_index_of(av_edid) {
        Some(i) => i as u16,
        None => return 50.0,
    };
    vm.actor_values_by_index
        .get(&FormId(0x00000014))
        .and_then(|m| m.get(&index))
        .map(|v| *v as f32)
        .unwrap_or(50.0)
}

/// スピーチチャレンジの成功率 (%) を算出する。
///
/// 難易度閾値は GMST `iSpeechChallengeDifficulty*` (実データ値:
/// VeryEasy=10, Easy=40, Average=55, Hard=70, VeryHard=80) を使い、
/// 対象スキルは `KNAM` の AVIF (無ければ Speech) を引く。
/// `fSpeechAutoSuccessThreshold` = 0.9 の解釈として、スキルが
/// 閾値 / 0.9 以上なら自動成功とする。
///
/// 注意 (seam): 成功率の正確な式は原典の会話メニューコード内部にあり
/// 未確定 (GMST `fSpeechChallengeSpeechBase` 等はデータに存在せず
/// エンジン内蔵デフォルト依存)。ここでは閾値ベースの近似式を使う。
fn speech_challenge_chance(master: &EsmMasterContext, vm: &ScriptVm, info: &InfoRecord) -> f32 {
    const LEVEL_GMSTS: [&str; 5] = [
        "iSpeechChallengeDifficultyVeryEasy",
        "iSpeechChallengeDifficultyEasy",
        "iSpeechChallengeDifficultyAverage",
        "iSpeechChallengeDifficultyHard",
        "iSpeechChallengeDifficultyVeryHard",
    ];
    const FALLBACK_THRESHOLDS: [f32; 5] = [10.0, 40.0, 55.0, 70.0, 80.0];
    let level = info.speech_challenge.unwrap_or(0);
    let threshold = if (1..=5).contains(&level) {
        let idx = (level - 1) as usize;
        match master.gmst_map.get(LEVEL_GMSTS[idx]) {
            Some(fo3_esm::GmstValue::Int(v)) => *v as f32,
            Some(fo3_esm::GmstValue::Float(v)) => *v,
            _ => FALLBACK_THRESHOLDS[idx],
        }
    } else {
        FALLBACK_THRESHOLDS[2]
    };
    let skill = match info
        .check_ref
        .and_then(|fid| master.actor_value_map.get(&fid))
    {
        Some(av) => player_actor_value(vm, &av.edid),
        None => player_actor_value(vm, "AVSpeech"),
    };
    if skill >= threshold / 0.9 {
        return 100.0;
    }
    (50.0 + skill - threshold).clamp(5.0, 95.0)
}

/// 1 トピック分の選択肢を構築する (TCLT/TCLF を再帰的に解決)。
#[allow(clippy::too_many_arguments)]
fn build_dialog_choice(
    dial: &DialRecord,
    infos: &[InfoRecord],
    cond_ctx: &ConditionContext,
    vm: &ScriptVm,
    master: &EsmMasterContext,
    master_topics: &HashMap<FormId, (&DialRecord, &Vec<InfoRecord>)>,
    depth: usize,
    rng: &mut u64,
) -> Option<DialogChoice> {
    let passing: Vec<&InfoRecord> = infos
        .iter()
        .filter(|info| {
            info.conditions.is_empty() || evaluate_conditions(&info.conditions, cond_ctx, vm)
        })
        .collect();
    let info = pick_dialogue_info(&passing, rng)?;

    let prompt = info
        .prompt_override
        .clone()
        .or_else(|| dial.prompt.clone())
        .unwrap_or_else(|| dial.edid.clone());

    let challenge_chance = if info.is_speech_challenge() {
        Some(speech_challenge_chance(master, vm, info))
    } else {
        None
    };

    let mut added_choices = Vec::new();
    let mut failure_choices = Vec::new();
    if depth < 3 {
        for target in &info.choices {
            if let Some((d2, infos2)) = master_topics.get(target) {
                if let Some(c) = build_dialog_choice(
                    d2,
                    infos2,
                    cond_ctx,
                    vm,
                    master,
                    master_topics,
                    depth + 1,
                    rng,
                ) {
                    added_choices.push(c);
                }
            }
        }
        for target in &info.forced_choices {
            if let Some((d2, infos2)) = master_topics.get(target) {
                if let Some(c) = build_dialog_choice(
                    d2,
                    infos2,
                    cond_ctx,
                    vm,
                    master,
                    master_topics,
                    depth + 1,
                    rng,
                ) {
                    failure_choices.push(c);
                }
            }
        }
    }
    let failure_response = failure_choices.first().map(|c| c.response.clone());

    Some(DialogChoice {
        prompt,
        response: info.response_text.clone(),
        is_goodbye: info.is_goodbye(),
        result_script: info.result_script_source.clone(),
        info_form_id: Some(info.form_id),
        say_once: info.is_say_once(),
        challenge_chance,
        failure_response,
        added_choices,
        failure_choices,
    })
}

//! # インタラクション & オブジェクト操作アクション
//!
//! ドア遷移、コンテナ開閉、アイテム拾得、NPC 会話開始、ターミナル起動アクション。
//!
//! 殻側への要求 (UI モード遷移・ドア遷移) は [`InteractRequest`] として
//! 戻り値で返し、実際のモード適用とシーン再構築は殻が行う。描画シーンと
//! GPU キューは列挙済みの継ぎ目として明示引数で受け取る (Phase 3
//! Step 8 S8-7 で `fo3_viewer` から移送。UI 状態モデルの中核移送により
//! 移送可能になった)。
//!
//! 参照元:
//! - Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`
//! - `menus/dialog/dialog_menu.xml`, `menus/terminal/terminal_menu.xml`

use fo3_esm::records::refr::{LockData, TeleportDoor};
use fo3_esm::{DialRecord, EsmMasterContext, FormId, InfoRecord, TermRecord};
use fo3_script::{evaluate_conditions, ConditionContext, ScriptVm};
use std::collections::HashMap;

use crate::interact::{InteractableKind, InteractableObject};
use crate::renderer_backend::RendererBackend;
use crate::interactive_anim::InteractiveAnimator;
use crate::ui::{DialogChoice, DialogState, HackingUiState, LockpickUiState, TerminalState};
use crate::GameState;

/// フォーカス作動の結果として殻側へ要求する遷移。
///
/// 中核は UI モードの適用 (RTT バインドを含む) とドア遷移に伴う
/// シーン再構築を持たないため、構築した状態を要求として返し、
/// 殻が従来どおりの適用方法 (会話は直接代入、それ以外は
/// `set_viewer_mode` 経由) で実行する。
pub enum InteractRequest {
    /// 遷移なし。
    None,
    /// ドア (XTEL) 遷移。殻がシーンを再構築する。
    DoorTransition(TeleportDoor),
    /// 会話モードへ遷移する。
    OpenDialog(DialogState),
    /// ターミナルモードへ遷移する (対象 REFR へ UI をバインドする)。
    OpenTerminal { state: TerminalState, form_id: u32 },
    /// ロックピックモードへ遷移する。
    OpenLockpick(LockpickUiState),
    /// ハッキングモードへ遷移する (対象 REFR へ UI をバインドする)。
    OpenHacking { state: HackingUiState, form_id: u32 },
}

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
    game: &mut GameState,
    target_form_id: u32,
    lock: &LockData,
    target_name: &str,
    request: &mut InteractRequest,
) -> LockAccess {
    let target = FormId(target_form_id);
    if game.vm.is_unlocked(target) {
        return LockAccess::Proceed;
    }
    if let Some(key) = lock.key {
        if game.vm.get_item_count(key) > 0 {
            game.vm.unlock(target);
            println!("  - 鍵を使って解錠しました。");
            return LockAccess::Proceed;
        }
    }
    let settings = fo3_ui::UiSettings::from_gmst_map(&game.master_context.gmst_map);
    let band = fo3_ui::lock_band(lock.lock_level as i32, &settings);
    if band >= 5 {
        println!(
            "  - この錠前は鍵でしか開きません (難易度: {})。",
            lock.lock_level
        );
        return LockAccess::Blocked;
    }
    let pins = game.vm
        .get_item_count(FormId(crate::ui::lockpick::BOBBY_PIN_FORM_ID));
    if pins == 0 {
        println!("  - 開錠にはボビーピンが必要です。");
        return LockAccess::Blocked;
    }
    let skill = player_actor_value(&game.vm, "Lockpick") as i32;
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
            *request = InteractRequest::OpenLockpick(state);
            LockAccess::Blocked
        }
    }
}

/// フォーカス中オブジェクトに対するインタラクトアクション (`E` キー) を実行する。
/// 殻側への遷移要求は戻り値の [`InteractRequest`] で返す。
pub fn perform_interact(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    queue: &wgpu::Queue,
    player_pos: glam::Vec3,
) -> InteractRequest {
    let mut request = InteractRequest::None;
    let focused = match &game.focused_interactable {
        Some(f) => f.clone(),
        None => {
            println!("[インタラクト] 正面に操作可能なオブジェクトがありません。");
            return request;
        }
    };

    println!("[インタラクト実行] {}", focused.prompt_text());

    // Phase 10: オブジェクトスクリプト (OnActivate) の実行とアクティベート抑制判定
    // 参照元: references/openmw/apps/openmw/mwworld/refdata.cpp (Flag_SuppressActivate)
    let target_id = FormId(focused.form_id);
    let player_id = FormId(0x00000014);
    if let Ok(suppressed) = game.dispatcher
        .dispatch_activate(target_id, player_id, &mut game.vm)
    {
        if suppressed {
            println!("  - スクリプト (OnActivate) によりアクティベートが抑制・処理されました。");
            return request;
        }
    }

    match &focused.kind {
        InteractableKind::Door {
            teleport,
            lock,
            is_open,
        } => {
            if let Some(l) = lock {
                if player_lock_access(game, focused.form_id, l, &focused.name, &mut request)
                    == LockAccess::Blocked
                {
                    return request;
                }
            }
            if let Some(ref tp) = teleport {
                request = InteractRequest::DoorTransition(tp.clone());
                return request;
            } else {
                let currently_open = *is_open;
                let target_open = !currently_open;
                println!(
                    "  - 通常ドア開閉アニメーション起動: {} (現在: {})",
                    if target_open { "開く" } else { "閉じる" },
                    if currently_open { "開" } else { "閉" }
                );
                let form_id = focused.form_id;
                if let Some(binding) = game.refr_bindings.get(&form_id) {
                    let anim = game.animators.entry(form_id).or_insert_with(|| {
                        InteractiveAnimator::from_binding(binding, currently_open)
                    });
                    anim.toggle();
                }

                // インタラクティブ対象の状態を更新
                if let Some(obj) = game.interactables.iter_mut().find(|o| o.form_id == form_id) {
                    if let InteractableKind::Door {
                        ref mut is_open, ..
                    } = obj.kind
                    {
                        *is_open = target_open;
                    }
                }
                if let Some(ref mut obj) = game.focused_interactable {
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
                if player_lock_access(game, focused.form_id, l, &focused.name, &mut request)
                    == LockAccess::Blocked
                {
                    return request;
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
            if let Some(binding) = game.refr_bindings.get(&form_id) {
                let anim = game
                    .animators
                    .entry(form_id)
                    .or_insert_with(|| InteractiveAnimator::from_binding(binding, currently_open));
                anim.toggle();
            }

            // インタラクティブ対象の状態を更新
            if let Some(obj) = game.interactables.iter_mut().find(|o| o.form_id == form_id) {
                if let InteractableKind::Container {
                    ref mut is_open, ..
                } = obj.kind
                {
                    *is_open = target_open;
                }
            }
            if let Some(ref mut obj) = game.focused_interactable {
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
            game.inventory
                .add_item(FormId(*base_form_id), 1, &focused.name);
            game.vm.add_item(FormId(*base_form_id), 1);
            let total = game.inventory.get_count(FormId(*base_form_id));
            println!(
                "  - アイテム取得: \"{}\" (FormID: 0x{:08X}) をインベントリに追加 (所持数: {})",
                focused.name, base_form_id, total
            );

            // 物理ワールドから剛体を削除
            if let Some(binding) = game.refr_bindings.get(&focused.form_id) {
                for rb in &binding.static_rigid_bodies {
                    game.player.physics_mut().remove_rigid_body(*rb);
                }
                for part in &binding.moving_parts {
                    for rb in &part.rigid_bodies {
                        game.player.physics_mut().remove_rigid_body(*rb);
                    }
                }
                // GPU メッシュをスケール 0 にして不可視化
                let mut all_meshes = binding.static_mesh_indices.clone();
                for part in &binding.moving_parts {
                    all_meshes.extend_from_slice(&part.mesh_indices);
                }
                for mesh_idx in all_meshes {
                    if let Some(mesh) = scene.meshes().get(mesh_idx) {
                        queue.write_buffer(
                            &mesh.model_uniform_buffer,
                            0,
                            bytemuck::cast_slice(&[[[0.0f32; 4]; 4]]),
                        );
                    }
                }
            }

            // インタラクト候補から削除
            game.interactables
                .retain(|obj| obj.form_id != focused.form_id);
            game.focused_interactable = None;
        }
        InteractableKind::Actor {
            form_id: actor_form_id,
            base_form_id,
            is_dead,
        } => {
            if *is_dead {
                println!("  - アクター \"{}\" の所持品を調べます。", focused.name);
                return request;
            }
            println!(
                "  - アクター \"{}\" (Base: 0x{:08X}, REFR: 0x{:08X}) との会話を開始します...",
                focused.name, base_form_id, actor_form_id
            );

            let cond_ctx = ConditionContext {
                speaker: Some(FormId(*base_form_id)),
                target: Some(FormId(0x00000014)), // Player FormID
                speaker_pos: focused.position,
                player_pos,
                quest_stages: game.vm.quest_stages.clone(),
                quest_stage_history: game.vm.quest_manager.get_stage_history_u32(),
                inventory: game.vm.inventory.clone(),
                is_female: game.vm.player_is_female,
                speaker_voice_type: game.master_context
                    .npc_map
                    .get(&FormId(*base_form_id))
                    .and_then(|npc| npc.voice_type),
                script_vars: Default::default(),
                ..Default::default()
            };

            let esm_path = std::path::Path::new(&game.data_dir).join("Fallout3.esm");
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
                                    || evaluate_conditions(&info.conditions, &cond_ctx, &game.vm)
                            })
                            .collect();
                        let greeting = pick_dialogue_info(&passing_greetings, &mut rng)
                            .map(|g| g.response_text.as_str())
                            .unwrap_or("何か用か？");

                        // TCLT / TCLF のリンク先はマスターコンテキスト (全 ESM)
                        // から FormID で解決する。
                        let master_topics: HashMap<FormId, (&DialRecord, &Vec<InfoRecord>)> =
                            game.master_context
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
                                    &game.vm,
                                    &game.master_context,
                                    &master_topics,
                                    0,
                                    &mut rng,
                                )
                            })
                            .collect();

                        let mut dialog_state = DialogState::new(&focused.name, greeting, choices);
                        // チャレンジ失敗時の好感度適用先として話者を保持する
                        dialog_state.speaker = cond_ctx.speaker;

                        // VFS から実機 menus/dialog/dialog_menu.xml をロードして MenuRuntime を構築
                        if let Ok(xml_bytes) = game.vfs.read("menus/dialog/dialog_menu.xml") {
                            let xml_str = String::from_utf8_lossy(&xml_bytes);
                            let top_bracket = game.vfs
                                .read("menus/prefabs/top_bracket.xml")
                                .ok()
                                .map(|b| String::from_utf8_lossy(&b).to_string());
                            let bottom_bracket = game.vfs
                                .read("menus/prefabs/bottom_bracket.xml")
                                .ok()
                                .map(|b| String::from_utf8_lossy(&b).to_string());
                            let list_box = game.vfs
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
                                    game.vfs.read("textures/interface/interfaceshared.tai")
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
                        request = InteractRequest::OpenDialog(dialog_state);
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
                if !game.vm.is_unlocked(FormId(focused.form_id)) {
                    // 施錠ターミナル: 鍵/パスワードノートで解錠するか、
                    // ハッキング画面へ遷移する。どちらでもなければ作動できない。
                    let esm_path = std::path::Path::new(&game.data_dir).join("Fallout3.esm");
                    let term_rec = fo3_esm::EsmReader::open(&esm_path)
                        .ok()
                        .and_then(|mut reader| {
                            reader.find_terminal(FormId(*term_form_id)).ok()
                        })
                        .and_then(|rec| rec);
                    match term_rec {
                        Some(rec) => {
                            if !try_terminal_access(game, &focused, l, &rec, &mut request) {
                                return request;
                            }
                        }
                        None => {
                            println!("  - このターミナルは施錠されています (難易度: {})。ハッキングまたは開錠が必要です。", l.lock_level);
                            return request;
                        }
                    }
                }
            }
            println!(
                "  - ターミナル \"{}\" (FormID: 0x{:08X}) を起動します...",
                focused.name, term_form_id
            );
            let esm_path = std::path::Path::new(&game.data_dir).join("Fallout3.esm");
            if let Ok(mut reader) = fo3_esm::EsmReader::open(&esm_path) {
                match reader.find_terminal(FormId(*term_form_id)) {
                    Ok(Some(term_rec)) => {
                        let term_state = TerminalState::from_record(&term_rec);
                        println!(
                            "  - ターミナルUIモードへ遷移: \"{}\" (項目: {} 件)",
                            term_state.title,
                            term_state.menu_items.len()
                        );
                        request = InteractRequest::OpenTerminal {
                            state: term_state,
                            form_id: *term_form_id,
                        };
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
    request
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
    game: &mut GameState,
    focused: &InteractableObject,
    lock: &LockData,
    term_rec: &TermRecord,
    request: &mut InteractRequest,
) -> bool {
    let target = FormId(focused.form_id);
    if let Some(key) = lock.key {
        if game.vm.get_item_count(key) > 0 {
            game.vm.unlock(target);
            println!("  - 鍵を使ってログインしました。");
            return true;
        }
    }
    if let Some(note) = term_rec.password_note {
        if game.vm.get_item_count(note) > 0 {
            game.vm.unlock(target);
            println!("  - パスワードノートを使ってログインしました。");
            return true;
        }
    }
    let settings = fo3_ui::UiSettings::from_gmst_map(&game.master_context.gmst_map);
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
    let science = player_actor_value(&game.vm, "Science");
    if !gate.allows(science, tier) {
        // ロックピック側のスキル不足メッセージと同じ書式 (原典の表示は英語原文)
        println!(
            "  - You need a science skill of {} to hack this terminal.",
            gate.min_skill[tier as usize] as i32
        );
        return false;
    }
    let dict_bytes = match game.vfs.read("menus/falloutdict.txt") {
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
    *request = InteractRequest::OpenHacking {
        state,
        form_id: focused.form_id,
    };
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

/// GMST を f32 で引く。データにレコードが無い場合は exe の .data
/// 初期値 (コンパイル時デフォルト) を使う — 原典の Setting オブジェクトは
/// レコードが無ければ初期値を保持し続ける。
fn gmst_f32(master: &EsmMasterContext, name: &str, exe_default: f32) -> f32 {
    // gmst_map のキーは EDID を大文字正規化してある
    // (fo3_esm::reader::read_gmst_map)。UiSettings と同じ規約で引く。
    match master.gmst_map.get(&name.to_ascii_uppercase()) {
        Some(fo3_esm::GmstValue::Int(v)) => *v as f32,
        Some(fo3_esm::GmstValue::Float(v)) => *v,
        _ => exe_default,
    }
}

/// スピーチチャレンジ系 GMST の解決済み値セット。
/// exe デフォルトは Fallout3.exe の .data にある Setting オブジェクトの
/// 初期値 (実測)。`speech_base` は実データの GMST レコードに存在しない
/// (全 6 ESM の生バイト実測、Phase 12-F) ため常に exe デフォルトが
/// 有効値になるが、`speech_mult` は Fallout3.esm に f32 2.0 のレコードが
/// あり、そちらが優先される (exe デフォルト 1.0 は影になる)。
struct SpeechSettings {
    speech_base: f32,
    speech_mult: f32,
    disp_base: f32,
    disp_mult: f32,
    auto_threshold: f32,
    failure_base: f32,
    failure_mult: f32,
}

fn resolve_speech_settings(master: &EsmMasterContext) -> SpeechSettings {
    SpeechSettings {
        speech_base: gmst_f32(master, "fSpeechChallengeSpeechBase", 50.0),
        speech_mult: gmst_f32(master, "fSpeechChallengeMultiplier", 1.0),
        disp_base: gmst_f32(master, "fSpeechChallengeDispositionBase", 50.0),
        disp_mult: gmst_f32(master, "fSpeechChallengeDispositionMultiplier", 2.0),
        auto_threshold: gmst_f32(master, "fSpeechAutoSuccessThreshold", 0.8),
        failure_base: gmst_f32(master, "fSpeechChallengeFailureBase", 10.0),
        failure_mult: gmst_f32(master, "fSpeechChallengeFailureMultiplier", 50.0),
    }
}

/// INFO の DNAM から難易度値を引く。原典 `FUN_00565d50`:
/// DNAM 1..5 → iSpeechChallengeDifficulty{VE,E,A,H,VH}、それ以外は -1。
fn speech_difficulty(master: &EsmMasterContext, dnam: u32) -> f32 {
    const LEVEL_GMSTS: [&str; 5] = [
        "iSpeechChallengeDifficultyVeryEasy",
        "iSpeechChallengeDifficultyEasy",
        "iSpeechChallengeDifficultyAverage",
        "iSpeechChallengeDifficultyHard",
        "iSpeechChallengeDifficultyVeryHard",
    ];
    // exe .data 初期値 (ESM レコードがあればそちらが優先)
    const LEVEL_DEFAULTS: [f32; 5] = [0.0, 25.0, 50.0, 75.0, 100.0];
    if (1..=5).contains(&dnam) {
        let idx = (dnam - 1) as usize;
        gmst_f32(master, LEVEL_GMSTS[idx], LEVEL_DEFAULTS[idx])
    } else {
        -1.0
    }
}

/// スピーチチャレンジの成功率 (整数 %)。原典 `FUN_00585330` の式そのもの:
///
///   t1 = (skill − SpeechBase) × SpeechMult / 100 + 1
///   t2 = (disp − DispositionBase) × DispositionMult / 100 + 1
///   p  = (100 − difficulty) / 100
///   x  = t1 × t2 × p
///   x > AutoSuccessThreshold なら 100、そうでなければ (int)(x × 100 + 0.5)
///
/// 中間値は原典通り f32 で計算し、最終スケールのみ f64 で行う
/// (原典の定数 100.0 / 0.5 は .rdata の double)。
fn speech_percent(skill: f32, disposition: f32, difficulty: f32, s: &SpeechSettings) -> i32 {
    let t1 = (skill - s.speech_base) * s.speech_mult / 100.0 + 1.0;
    let t2 = (disposition - s.disp_base) * s.disp_mult / 100.0 + 1.0;
    let p = (100.0 - difficulty) / 100.0;
    let x = t1 * t2 * p;
    if x > s.auto_threshold {
        return 100;
    }
    (x as f64 * 100.0 + 0.5) as i32
}

/// スピーチチャレンジ失敗時の好感度変化。原典 `FUN_005853d0`:
/// `-FailureBase − (1 − chance/100) × FailureMultiplier`。
/// 原典は失敗時に話者へ ModDisposition として適用する。
fn speech_failure_disposition(chance: i32, s: &SpeechSettings) -> f32 {
    -s.failure_base - (1.0 - chance as f32 / 100.0) * s.failure_mult
}

/// 話者のプレイヤーに対する好感度。原典は話者の GetDisposition を引く
/// (非アクター話者では DispositionBase 自身がフォールバック)。
/// 本ポートに NPC 好感度の計算系は無いため、スクリプト層の
/// GetDisposition と同じ VM ストア (`{話者}.disposition`、デフォルト
/// 50.0) を引く。話者が特定できない場合は原典の非アクターフォール
/// バック (DispositionBase) を使う。
fn speaker_disposition(master: &EsmMasterContext, vm: &ScriptVm, speaker: Option<FormId>) -> f32 {
    match speaker {
        Some(sp) => {
            let key = format!("{:08X}.disposition", sp.0);
            vm.locals.get(&key).copied().unwrap_or(50.0)
        }
        None => gmst_f32(master, "fSpeechChallengeDispositionBase", 50.0),
    }
}

/// スピーチチャレンジの成功率 (%) を算出する。
///
/// skill は常にプレイヤーの Speech AV。原典の両呼び出し箇所
/// (会話メニューの "[Speech, NN%]" 表示と MenuTopicManager のロール
/// 判定) は AV インデックス 0x2B (= Speech) を固定で引く。KNAM の
/// AV はラベル表示専用で、成功率には使われない。
fn speech_challenge_chance(
    master: &EsmMasterContext,
    vm: &ScriptVm,
    info: &InfoRecord,
    disposition: f32,
) -> f32 {
    let settings = resolve_speech_settings(master);
    let difficulty = speech_difficulty(master, info.speech_challenge.unwrap_or(0));
    let skill = player_actor_value(vm, "Speech");
    speech_percent(skill, disposition, difficulty, &settings) as f32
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
        let disposition = speaker_disposition(master, vm, cond_ctx.speaker);
        Some(speech_challenge_chance(master, vm, info, disposition))
    } else {
        None
    };
    let challenge_failure_disposition = challenge_chance.map(|c| {
        let settings = resolve_speech_settings(master);
        speech_failure_disposition(c as i32, &settings)
    });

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
        challenge_failure_disposition,
        failure_response,
        added_choices,
        failure_choices,
    })
}

#[cfg(test)]
mod speech_formula_tests {
    use super::*;

    fn esm_settings() -> SpeechSettings {
        // 実データの GMST 値で解決したセット (Phase 12-F 生バイト実測:
        // speech_base はレコード不在で exe 値 50、speech_mult は
        // Fallout3.esm のレコード値 2.0)
        SpeechSettings {
            speech_base: 50.0,
            speech_mult: 2.0,
            disp_base: 30.0,
            disp_mult: 1.0,
            auto_threshold: 0.9,
            failure_base: 5.0,
            failure_mult: 20.0,
        }
    }

    fn exe_settings() -> SpeechSettings {
        // exe .data 初期値のみのセット (GMST レコード皆無の場合)
        SpeechSettings {
            speech_base: 50.0,
            speech_mult: 1.0,
            disp_base: 50.0,
            disp_mult: 2.0,
            auto_threshold: 0.8,
            failure_base: 10.0,
            failure_mult: 50.0,
        }
    }

    #[test]
    fn percent_matches_fun_00585330_listing() {
        let s = esm_settings();
        // t1=(50-50)/100+1=1, t2=(50-30)/100+1=1.2, p=(100-55)/100=0.45
        // x=0.54 -> (int)(54.0+0.5)=54
        assert_eq!(speech_percent(50.0, 50.0, 55.0, &s), 54);
        // 自動成功: t1=1.5, t2=1.7, p=0.9 -> x=2.295 > 0.9
        assert_eq!(speech_percent(100.0, 100.0, 10.0, &s), 100);
        // DNAM 範囲外 (difficulty=-1): t1=0.4, t2=1.2, p=1.01 -> x=0.4848
        assert_eq!(speech_percent(20.0, 50.0, -1.0, &s), 48);
        // 旧近似式の [5,95] クランプは存在しない: 低スキルでは 5 未満になる
        // t1=0.0, t2=0.7, p=0.2 -> x=0.0 -> 0
        assert_eq!(speech_percent(0.0, 0.0, 80.0, &s), 0);
        let e = exe_settings();
        // exe デフォルト: t1=1, t2=1, p=0.5 -> x=0.5 -> 50
        assert_eq!(speech_percent(50.0, 50.0, 50.0, &e), 50);
        // 負の x は 0 方向へ切り捨て: t1=0.5, t2=-2, p=1 -> x=-1
        // (int)(-100.0+0.5) = -99
        assert_eq!(speech_percent(0.0, -100.0, 0.0, &e), -99);
    }

    #[test]
    fn difficulty_matches_fun_00565d50() {
        let mut master = EsmMasterContext::default();
        // レコード皆無 -> exe デフォルト 0/25/50/75/100、範囲外は -1
        assert_eq!(speech_difficulty(&master, 1), 0.0);
        assert_eq!(speech_difficulty(&master, 3), 50.0);
        assert_eq!(speech_difficulty(&master, 5), 100.0);
        assert_eq!(speech_difficulty(&master, 0), -1.0);
        assert_eq!(speech_difficulty(&master, 6), -1.0);
        // ESM レコードがあればそちらが優先 (実データ値)
        // gmst_map のキーは大文字正規化されている (read_gmst_map)
        master.gmst_map.insert(
            "ISPEECHCHALLENGEDIFFICULTYAVERAGE".to_string(),
            fo3_esm::GmstValue::Int(55),
        );
        assert_eq!(speech_difficulty(&master, 3), 55.0);
    }

    #[test]
    fn failure_disposition_matches_fun_005853d0() {
        let s = esm_settings();
        // -5 - (1-0.54)*20 = -14.2
        let d = speech_failure_disposition(54, &s);
        assert!((d - (-14.2)).abs() < 1e-5, "got {d}");
        // chance=100 では -FailureBase そのもの
        assert_eq!(speech_failure_disposition(100, &s), -5.0);
        let e = exe_settings();
        assert_eq!(speech_failure_disposition(50, &e), -35.0);
    }

    #[test]
    fn real_data_gmst_resolution() {
        // 実データが無い環境ではスキップ (streaming_tests と同じ流儀)
        let data_dir = "A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data";
        if !std::path::Path::new(data_dir).join("Fallout3.esm").exists() {
            return;
        }
        let master = crate::init::initialize_master_context(data_dir);
        // 実データの GMST 値 (Phase 11a 実測)
        assert_eq!(speech_difficulty(&master, 1), 10.0);
        assert_eq!(speech_difficulty(&master, 2), 40.0);
        assert_eq!(speech_difficulty(&master, 3), 55.0);
        assert_eq!(speech_difficulty(&master, 4), 70.0);
        assert_eq!(speech_difficulty(&master, 5), 80.0);
        let s = resolve_speech_settings(&master);
        assert_eq!(s.disp_base, 30.0);
        assert_eq!(s.disp_mult, 1.0);
        assert_eq!(s.auto_threshold, 0.9);
        assert_eq!(s.failure_base, 5.0);
        assert_eq!(s.failure_mult, 20.0);
        // Phase 12-F 生バイト実測 (全 6 ESM): fSpeechChallengeSpeechBase の
        // GMST レコードは存在せず exe デフォルト 50 が残る。一方
        // fSpeechChallengeMultiplier は Fallout3.esm に f32 2.0 のレコードが
        // あり、解決値は 2.0 (11a 記録の「レコード不在」は Multiplier については誤り)
        assert!(!master.gmst_map.contains_key("FSPEECHCHALLENGESPEECHBASE"));
        assert_eq!(s.speech_base, 50.0);
        assert_eq!(s.speech_mult, 2.0);
        // 実データ設定での代表値: skill=50, disp=50, Average -> 54%
        assert_eq!(speech_percent(50.0, 50.0, 55.0, &s), 54);
    }
}

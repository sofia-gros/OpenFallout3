//! AI パッケージ評価・スクリプトパッケージ適用モジュール。
//!
//! 参照元: Gamebryo 2.6 AI パッケージシステム,
//!         `references/bevyout/src/vsa/openmw_esm4/actor_support.rs:L659-745` (decode_package_idle_collection),
//!         `references/openmw/components/esm4/loadnpc.cpp` (PKID)

use fo3_esm::{EsmMasterContext, FormId, PackRecord, ScheduleInstant};
use fo3_script::{evaluate_conditions, ConditionContext};

use crate::interact::InteractableKind;
use crate::renderer_backend::RendererBackend;
use crate::GameState;

/// PACK レコードの Idle Collection (IDLA->IDLE->MODL) からロード可能な KF ファイルパス一覧を解決する。
///
/// チェーン: PACK `IDLA` (IDLE FormID リスト) -> IDLE レコード -> `MODL` (KF 相対パス C-String)。
/// 戻り値は VFS 読み取り用に小文字化 + `meshes\` プレフィックス正規化済み。
/// IDLE 自身の CTDA 条件は評価しない (条件付き解決は
/// [`resolve_idle_kf_from_pack_filtered`])。
pub fn resolve_idle_kf_from_pack(ctx: &EsmMasterContext, pkg: &PackRecord) -> Vec<String> {
    resolve_idle_kf_impl(ctx, pkg, None)
}

/// 条件評価付きの Idle KF 解決 (Step 14 で S12-8 の一部を解消)。
///
/// IDLE レコードは PACK と同じ CTDA 形式の適用条件を持ち
/// (実データ: Fallout3.esm の IDLE 全 1,247 件中 856 件が条件付き、
/// パッケージから参照される 114 件中 22 件)、条件を満たさない
/// Idle は候補から外れる。評価はパッケージ条件と同じ評価器・
/// 同じコンテキスト規則 (対象アクターを subject とする) で行う。
/// IDLT 切替タイマーによる周期/ランダム切替と IDLF フラグの
/// 意味論は未同定のため未実装 (シーム S12-8 残件)。
pub fn resolve_idle_kf_from_pack_filtered(
    ctx: &EsmMasterContext,
    pkg: &PackRecord,
    cond_ctx: &ConditionContext,
    vm: &fo3_script::ScriptVm,
) -> Vec<String> {
    resolve_idle_kf_impl(ctx, pkg, Some((cond_ctx, vm)))
}

fn resolve_idle_kf_impl(
    ctx: &EsmMasterContext,
    pkg: &PackRecord,
    cond: Option<(&ConditionContext, &fo3_script::ScriptVm)>,
) -> Vec<String> {
    let mut paths = Vec::new();
    if let Some(col) = &pkg.idle_collection {
        for fid in &col.animation_form_ids {
            if let Some(idle) = ctx.idle_map.get(fid) {
                if let Some((cond_ctx, vm)) = cond {
                    if !idle.conditions.is_empty()
                        && !evaluate_conditions(&idle.conditions, cond_ctx, vm)
                    {
                        continue;
                    }
                }
                if let Some(model) = &idle.model_path {
                    let mut lower = model.to_ascii_lowercase().replace('/', "\\");
                    if !lower.starts_with("meshes\\") {
                        lower = format!("meshes\\{}", lower);
                    }
                    if !lower.ends_with(".kf") {
                        lower.push_str(".kf");
                    }
                    paths.push(lower);
                }
            }
        }
    }
    paths
}

/// NPC レコードの AI パッケージリスト (PKID) から、スケジュールと CTDA 条件を
/// 満たす最初の PACK を選択する (AiManager の選択規則と同一)。
pub fn resolve_pack_for_actor<'a>(
    ctx: &'a EsmMasterContext,
    base_npc: FormId,
    cond_ctx: &ConditionContext,
    vm: &fo3_script::ScriptVm,
    now: &ScheduleInstant,
) -> Option<&'a PackRecord> {
    let npc = ctx.npc_map.get(&base_npc)?;
    for pkid in &npc.ai_packages {
        if let Some(pkg) = ctx.pack_map.get(pkid) {
            if pkg.schedule_active(now, None) && evaluate_conditions(&pkg.conditions, cond_ctx, vm) {
                return Some(pkg);
            }
        }
    }
    None
}

/// PACK の Idle Collection からロード済み (nif, clip) を組み立てる共通適用処理。
/// 複数 KF 候補を先頭から順に試し、初めて正常に NIF+クリップ化できた候補を返す。
/// 家具着席 (`crate::furniture`) の着席アイドル適用も同じ規則を使う。
pub(crate) fn load_first_clip(
    game: &mut GameState,
    kf_paths: &[String],
) -> Option<(
    String,
    std::sync::Arc<fo3_nif::NifFile>,
    std::sync::Arc<fo3_render::AnimationClip>,
)> {
    for path in kf_paths {
        if let Ok(bytes) = game.vfs.read(path) {
            let mut cursor = std::io::Cursor::new(bytes);
            if let Ok(kf) = fo3_nif::NifFile::read(&mut cursor) {
                if let Some(clip) = fo3_render::AnimationClip::from_kf(&kf) {
                    // 原典 NiControllerSequence::cycle_type をそのまま尊重する:
                    // Clamp (2) の単発モーション (GivePipBoy.kf, bdayclapcheera.kf 等) を
                    // 強制ループ (0) へ書き換えると、拍手や Pip-Boy 授与が無限ループする。
                    // 終端到達後の通常 Idle 復帰は npc_locomotion 側が担う。
                    return Some((
                        path.clone(),
                        std::sync::Arc::new(kf),
                        std::sync::Arc::new(clip),
                    ));
                }
            }
        }
    }
    None
}

/// AddScriptPackage 要求のパッケージ指定を PACK レコードへ解決する。
///
/// 要求文字列は生産経路で 2 形式ある: テキスト経路 (ステージ Result
/// Script 等のソース表記) は EDID 名、SCDA 経路 (idx 151) と関数経路は
/// `{:08X}` の FormID 16 進文字列で届く。原典では AddScriptPackage の
/// 引数は PACK フォーム参照そのものであり (ScriptFunction テーブル
/// idx 151、実行ハンドラ FUN_005282c0)、パッケージの同一性は FormID
/// で決まる。そのため 16 進 8 桁で実在する FormID は FormID として
/// 解決し、それ以外は EDID 一致 (大文字小文字を区別しない) で解決する。
/// 旧実装は EDID 一致のみだったため、SCDA / 関数経路の要求は実在する
/// パッケージ (例: CG00PlayerSection1 = 0x00038EA3、IDLA -> IDLE
/// 0x00069EF9 -> MODL `Characters\_Male\IdleAnims\CG00PlayerSection01.kf`)
/// でも常に未検出になっていた。
pub fn resolve_script_package<'a>(
    ctx: &'a EsmMasterContext,
    name: &str,
) -> Option<&'a PackRecord> {
    if name.len() == 8 {
        if let Ok(raw) = u32::from_str_radix(name, 16) {
            if let Some(pkg) = ctx.pack_map.get(&FormId(raw)) {
                return Some(pkg);
            }
        }
    }
    ctx.pack_map.values().find(|p| {
        p.editor_id
            .as_deref()
            .map(|e| e.eq_ignore_ascii_case(name))
            .unwrap_or(false)
    })
}

/// AI マネージャの選択結果から、パッケージ Idle の適用が必要なアクターを収集する。
///
/// 戻り値: (アクター REFR FormID, アクティブパッケージ, 解決済み KF パス候補)。
/// アクティブパッケージが `applied_idle_pack` と一致するアクターは含まない。
/// 純粋なデータ解決のみを行い、VFS 読み込みや描画適用は行わない。
pub fn collect_package_idle_work(
    ai: &crate::ai::AiManager,
    master: &EsmMasterContext,
) -> Vec<(FormId, Option<FormId>, Vec<String>)> {
    let mut work = Vec::new();
    for state in ai.actors.values() {
        if state.current_package == state.applied_idle_pack {
            continue;
        }
        let paths = state
            .current_package
            .and_then(|pid| master.pack_map.get(&pid))
            .map(|pack| resolve_idle_kf_from_pack(master, pack))
            .unwrap_or_default();
        work.push((state.form_id, state.current_package, paths));
    }
    work
}

/// アクティブパッケージの Idle Collection をシーンアクターへ適用する。
///
/// 原典では AI パッケージの実行中、そのパッケージの Idle Collection
/// (IDLA→IDLE→MODL の KF) がアクターの現在アニメーションとして再生される
/// (`knowledge/phase11_ai_package_and_quest_progression.md` セクション 4.1 の
/// 実機フロー: EvaluatePackage と同じ解決チェーン)。
/// 従来はスクリプトの EvaluatePackage / AddScriptPackage 要求時にしか
/// 適用されず、通常のパッケージ評価 (AiManager) では NPC がバインドポーズ
/// (T ポーズ) のままになっていたため、毎フレームの AI 更新後に差分を適用する。
///
/// 候補の選択は既存の EvaluatePackage 経路と同一規則 (先頭から順に試し、
/// 最初に読み込めた KF を採用)。IDLE 自身の CTDA 条件は評価する
/// (Step 14、シーム S12-8 の一部解消)。IDLT 切替タイマーによる
/// ランダム/周期切替は未実装 (シーム S12-8 残件)。
pub fn apply_active_package_idles(game: &mut GameState, scene: &mut dyn RendererBackend) {
    // 1. パッケージ手続きセクション (Begin/End/Change) の INAM アイドルを優先消化する。
    // 実例: CG02AndyCutCake (0x0009F64C) の INAM = 0x0009E687 (SpecialIdle_CutCake.kf)。
    // 消費後は None に戻し、同一パッケージで再発火した時だけ再適用する。
    let section_idles: Vec<(FormId, FormId)> = game
        .ai
        .actors
        .values_mut()
        .filter_map(|s| s.current_idle_marker.take().map(|idle| (s.form_id, idle)))
        .collect();
    for (fid, idle_id) in section_idles {
        if let Some((kf, clip)) = crate::furniture_idles::load_idle_clip(game, idle_id) {
            if let Some(actor) = scene
                .actors_mut()
                .iter_mut()
                .find(|a| a.form_id == fid.0)
            {
                actor.set_animation(kf, clip);
                println!(
                    "[AI] アクター 0x{:08X} にセクション Idle 0x{:08X} を適用",
                    fid.0, idle_id.0
                );
            }
            if let Some(state) = game.ai.actors.get_mut(&fid) {
                state.package_clip_applied = true;
                state.locomotion = None;
            }
        }
    }

    let work = collect_package_idle_work(&game.ai, &game.master_context);
    let faction_combat_reactions = game.master_context.build_faction_combat_reactions();
    let instant = crate::ai::schedule_instant_from_vm(&game.vm);
    for (fid, pack_id, unfiltered_paths) in work {
        // このパッケージのクリップが体を所有したか。ロコモーション層
        // (`crate::npc_locomotion`) の所有権判定に使う: クリップを
        // 適用できた場合のみ true。IDLA が無い/読み込めないパッケージ
        // では false となり、体はロコモーション (立位/歩行) が駆動
        // する (原典では IDLA は手続き用 Idle の指定に過ぎず、通常の
        // 姿勢は移動状態から決まる)。
        let mut clip_applied = false;
        if let Some(pack_id) = pack_id {
            // 条件付き Idle を除外するため、アクターの条件コンテキストで
            // 再解決する (AiManager のパッケージ条件評価と同一の規則:
            // speaker = アクター REFR、subject = ベースから構築、
            // inventory / is_female は VM 側のプレイヤー状態、世界時刻は
            // スケジュール瞬間)。
            let paths = match (
                game.ai.actors.get(&fid).map(|s| s.base_form_id),
                game.master_context.pack_map.get(&pack_id),
            ) {
                (Some(base_form_id), Some(pack)) => {
                    let mut cond_ctx = ConditionContext {
                        speaker: Some(fid),
                        target: None,
                        speaker_pos: glam::Vec3::ZERO,
                        player_pos: glam::Vec3::ZERO,
                        quest_stages: game.vm.quest_stages.clone(),
                        dead_counts: game.vm.dead_counts.clone(),
                        quest_stage_history: game.vm.quest_manager.get_stage_history_u32(),
                        inventory: game.vm.inventory.clone(),
                        is_female: game.vm.player_is_female,
                        speaker_voice_type: None,
                        script_vars: Default::default(),
                        subject: crate::actor_state::subject_for_base(
                            &game.master_context,
                            base_form_id,
                        ),
                        faction_combat_reactions: faction_combat_reactions.clone(),
                        ..Default::default()
                    };
                    cond_ctx.world.game_hour = instant.hour;
                    cond_ctx.world.day_of_week = instant.day_of_week as u32;
                    resolve_idle_kf_from_pack_filtered(
                        &game.master_context,
                        pack,
                        &cond_ctx,
                        &game.vm,
                    )
                }
                _ => unfiltered_paths,
            };
            let mut paths = paths;
            if paths.len() > 1 {
                let idx = game.ai.actors.get(&fid).map(|s| s.idle_index).unwrap_or(0);
                let rot = (idx + (fid.0 as usize)) % paths.len();
                paths.rotate_left(rot);
            }
            match load_first_clip(game, &paths) {
                Some((path, kf, clip)) => {
                    if let Some(actor) = scene
                        .actors_mut()
                        .iter_mut()
                        .find(|a| a.form_id == fid.0)
                    {
                        actor.set_animation(kf, clip);
                        clip_applied = true;
                        println!(
                            "[AI] アクター 0x{:08X} にパッケージ 0x{:08X} の Idle \"{}\" を適用",
                            fid.0, pack_id.0, path
                        );
                    }
                }
                None => {
                    if !paths.is_empty() {
                        println!(
                            "[AI] アクター 0x{:08X} のパッケージ Idle KF が読み込めません: {:?}",
                            fid.0, paths
                        );
                    }
                }
            }
        }
        // 適用成否によらず記録する (失敗時に毎フレーム再試行して
        // VFS 読み込みを繰り返さないため。パッケージが変われば再適用される)
        if let Some(state) = game.ai.actors.get_mut(&fid) {
            state.applied_idle_pack = pack_id;
            state.package_clip_applied = clip_applied;
            if clip_applied {
                // パッケージのクリップが体を所有したため、ロコモー
                // ション側の適用記録は手放す (再開はクリップの無い
                // パッケージへ移った時点でロコモーション層が行う)。
                state.locomotion = None;
            }
        }
    }
}

/// EvaluatePackage 要求の消化 & AddScriptPackage 要求の消化 (パッケージアニメーション適用)。
///
/// `player_actor_index` はプレイヤーの三人称アクターのシーン内
/// インデックス、`player_arms_actor_index` は一人称腕アクターの
/// インデックス (殻側コントローラの `player_actor` から供給される。
/// プレイヤー未構築時は None)。コントローラ自体は S8-4 まで殻側に
/// 残るための継ぎ目。
pub fn process_package_requests(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    player_actor_index: Option<usize>,
    player_arms_actor_index: Option<usize>,
) {
    let mut add_pkgs = Vec::new();
    std::mem::swap(&mut add_pkgs, &mut game.vm.script_package_requests);

    let mut evp_requests = Vec::new();
    std::mem::swap(&mut evp_requests, &mut game.vm.evaluate_package_requests);

    // 1. AddScriptPackage 要求の消化
    for (subject_opt, pkg_name) in add_pkgs {
        let target_fid = subject_opt.unwrap_or(FormId(0x00000014));

        let mut kf_paths = Vec::new();

        // 1a. PACK レコードを解決し (FormID / EDID の二段規則は
        // resolve_script_package 参照)、Idle Collection (IDLA->IDLE->MODL)
        // から KF を取得
        if let Some(pkg) = resolve_script_package(&game.master_context, &pkg_name) {
            if let Some(actor_state) = game.ai.actors.get_mut(&target_fid) {
                if !actor_state.script_packages.contains(&pkg.form_id) {
                    actor_state.script_packages.insert(0, pkg.form_id); // 高優先度
                }
            }

            // 一回性の即時適用経路: CTDA 条件は評価しない
            // (条件付き解決は AiManager 経路と EvaluatePackage 経路のみ。
            // シーム S12-8 残件として記録)。
            kf_paths.extend(resolve_idle_kf_from_pack(&game.master_context, pkg));
        }

        if let Some((path, kf, clip)) = load_first_clip(game, &kf_paths) {
            if target_fid == FormId(0x00000014) {
                if let Some(idx) = player_actor_index {
                    if idx < scene.actors().len() {
                        scene
                            .actors_mut()[idx]
                            .set_animation(kf.clone(), clip.clone());
                        println!("[Package] プレイヤーにアニメーション \"{}\" を適用", path);
                    }
                }
                // 一人称腕アクターへも同じクリップを適用する (S17-5 是正)。
                // 実 Meshes BSA の全数センサス (KF 1,730 件) では、
                // スクリプトパッケージの出生セクション KF
                // (cg00playersection00〜05) が動かすノードは
                // {Bip, Bip01 Neck1, Bip01 NonAccum, Camera1st} で、
                // カメラノード Camera1st は一人称スケルトン側にしか
                // 存在しない (Camera3rd を動かす KF は出荷データに
                // 0 件)。三人称側だけへ適用すると Camera1st チャンネルが
                // 同名ノード不在で無言で落ち、出生シーンのカメラ
                // モーションが不活性になっていた (不備)。原典でも
                // 三人称側では対象ノード不在で不活性なのは同じで、
                // クリップ自体は両モデルへ載るのが正しい形。
                if let Some(idx) = player_arms_actor_index {
                    if idx < scene.actors().len() {
                        scene.actors_mut()[idx].set_animation(kf, clip);
                        println!(
                            "[Package] プレイヤー一人称腕にアニメーション \"{}\" を適用",
                            path
                        );
                    }
                }
            } else if let Some(actor) = scene
                .actors_mut()
                .iter_mut()
                .find(|a| a.form_id == target_fid.0)
            {
                actor.set_animation(kf, clip);
                println!(
                    "[Package] アクター 0x{:08X} にアニメーション \"{}\" を適用",
                    target_fid.0, path
                );
                // 即時適用したクリップが体を所有する。AiManager 経路が
                // 別のパッケージを選んだ場合はそちらが所有権を取り直す
                // (apply_active_package_idles の作業収集は
                // current != applied の差分で駆動される)。
                if let Some(state) = game.ai.actors.get_mut(&target_fid) {
                    state.package_clip_applied = true;
                    state.locomotion = None;
                }
            }
        } else {
            println!(
                "[Package] アニメーション KF が見つかりません: package=\"{}\"",
                pkg_name
            );
        }
    }

    // 2. EvaluatePackage (evp) 要求の消化
    for subject_opt in evp_requests {
        let target_fid = subject_opt.unwrap_or(FormId(0x00000014));

        // REFR FormID -> NPC ベース FormID への解決
        let base_npc = game.interactables.iter().find_map(|it| match it.kind {
            InteractableKind::Actor {
                form_id,
                base_form_id,
                ..
            } if form_id == target_fid.0 => Some(fo3_esm::FormId(base_form_id)),
            _ => None,
        });
        let Some(base_npc) = base_npc else { continue };

        let (pkg_id, pkg_edid, kf_paths) = {
            let mut cond_ctx = ConditionContext::default();
            cond_ctx.speaker = Some(base_npc);
            cond_ctx.target = Some(target_fid);
            cond_ctx.quest_stages = game.vm.quest_stages.clone();
            cond_ctx.quest_stage_history = game.vm.quest_manager.get_stage_history_u32();
            let now = crate::ai::schedule_instant_from_vm(&game.vm);
            match resolve_pack_for_actor(&game.master_context, base_npc, &cond_ctx, &game.vm, &now) {
                Some(p) => (
                    Some(p.form_id),
                    p.editor_id.clone().unwrap_or_default(),
                    resolve_idle_kf_from_pack_filtered(
                        &game.master_context,
                        p,
                        &cond_ctx,
                        &game.vm,
                    ),
                ),
                None => (None, String::new(), Vec::new()),
            }
        };

        // EVP は強制再評価であり、解決結果 (CTDA 評価済み) を
        // AiManager の現在パッケージへ同期する (Step 17H で是正)。
        // 従来は EVP がクリップを直接適用するだけで AiManager 側の
        // 状態が旧パッケージのまま残り、両経路の状態が乖離していた
        // (STEP17H-FACING-REPORT §2.3)。ステージ 5 のように
        // Section の CTDA (GetStage >= 8) を満たさない時点では
        // Start パッケージが解決され、Idle を持たないため
        // クリップ適用は起きないのが正典の状態である。
        if let Some(pkg_id) = pkg_id {
            if let Some(state) = game.ai.actors.get_mut(&target_fid) {
                if state.current_package != Some(pkg_id) {
                    // パッケージの差し替えは新しい有効化である:
                    // AiManager の切替時と同じく完了状態と経路を
                    // 初期化する。これを欠くと、旧パッケージの完了
                    // 記録が残って新パッケージの経路算出と到着判定が
                    // 永遠に抑止される (EVP は AiManager の切替分岐を
                    // 通らないため、ここで揃える必要がある)。
                    state.package_completed = false;
                    state.end_section_fired = false;
                    state.path_for = None;
                    state.current_path = None;
                    state.path_exhausted = false;
                }
                state.current_package = Some(pkg_id);
            }
        }

        if let Some((path, kf, clip)) = load_first_clip(game, &kf_paths) {
            if let Some(actor) = scene
                .actors_mut()
                .iter_mut()
                .find(|a| a.form_id == target_fid.0)
            {
                actor.set_animation(kf, clip);
                println!("[AI/EVP] アクター 0x{:08X} (\"{}\") に PACK \"{}\" 由来のアニメーション \"{}\" を適用",
                    target_fid.0, actor.name, pkg_edid, path);
                // 適用済みとして記録し、AiManager 経路の Idle 適用が
                // 同じクリップを再適用しないようにする。
                if let Some(pkg_id) = pkg_id {
                    if let Some(state) = game.ai.actors.get_mut(&target_fid) {
                        state.applied_idle_pack = Some(pkg_id);
                        // このクリップが体を所有する (ロコモーション
                        // 層の所有権判定、apply_active_package_idles
                        // と同じ規則)。
                        state.package_clip_applied = true;
                        state.locomotion = None;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::{FourCC, IdleRecord, Subrecord};

    fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
        Subrecord { type_id: FourCC(*sig), data }
    }

    /// 実データの CG00PlayerSection1 と同形の合成 PACK + IDLE を用意する。
    /// PACK 0x00038EA3: IDLA = [0x00069EF9]
    /// IDLE 0x00069EF9: MODL = Characters\_Male\IdleAnims\CG00PlayerSection01.kf
    fn cg00_ctx() -> EsmMasterContext {
        let mut pkdt = Vec::new();
        pkdt.extend_from_slice(&0u32.to_le_bytes());
        pkdt.push(5); // Wander
        pkdt.push(0);
        pkdt.extend_from_slice(&0u16.to_le_bytes());
        pkdt.extend_from_slice(&0u32.to_le_bytes());
        let pack = PackRecord::parse(
            FormId(0x00038EA3),
            0,
            &[
                sub(b"EDID", b"CG00PlayerSection1\0".to_vec()),
                sub(b"PKDT", pkdt),
                sub(b"IDLF", vec![1]),
                sub(b"IDLC", vec![1]),
                sub(b"IDLT", 0f32.to_le_bytes().to_vec()),
                sub(b"IDLA", 0x00069EF9u32.to_le_bytes().to_vec()),
            ],
        )
        .unwrap();
        let mut ctx = EsmMasterContext::new();
        ctx.pack_map.insert(pack.form_id, pack);
        ctx.idle_map.insert(
            FormId(0x00069EF9),
            IdleRecord {
                form_id: FormId(0x00069EF9),
                model_path: Some(
                    "Characters\\_Male\\IdleAnims\\CG00PlayerSection01.kf".to_string(),
                ),
                ..Default::default()
            },
        );
        ctx
    }

    #[test]
    fn script_package_resolves_by_form_id_hex() {
        // SCDA / 関数経路が積む "00038EA3" 形式 (回帰: 旧実装は EDID
        // 一致のみで常に未検出だった)
        let ctx = cg00_ctx();
        let pkg = resolve_script_package(&ctx, "00038EA3").expect("FormID で解決できること");
        assert_eq!(pkg.form_id, FormId(0x00038EA3));
    }

    #[test]
    fn script_package_resolves_by_edid() {
        let ctx = cg00_ctx();
        let pkg =
            resolve_script_package(&ctx, "cg00playersection1").expect("EDID で解決できること");
        assert_eq!(pkg.form_id, FormId(0x00038EA3));
        assert!(resolve_script_package(&ctx, "NoSuchPackage").is_none());
        assert!(resolve_script_package(&ctx, "00099999").is_none());
    }

    #[test]
    fn script_package_idle_chain_yields_normalized_kf_path() {
        let ctx = cg00_ctx();
        let pkg = resolve_script_package(&ctx, "00038EA3").unwrap();
        let paths = resolve_idle_kf_from_pack(&ctx, pkg);
        assert_eq!(
            paths,
            vec!["meshes\\characters\\_male\\idleanims\\cg00playersection01.kf".to_string()]
        );
    }

    #[test]
    fn filtered_idle_resolution_skips_condition_failing_idles() {
        // Step 14: IDLE 自身の CTDA 条件で候補が絞られること。
        // 先頭 Idle は GetStage(QUEST) >= 10 の条件付き (ステージ未到達
        // では除外)、2 番目は無条件 (残る)。ステージ到達後は先頭が残る。
        let mut ctx = cg00_ctx();
        let mut ctda = vec![0u8; 28];
        ctda[0] = 3; // AND + >=
        ctda[4..8].copy_from_slice(&10.0f32.to_le_bytes());
        ctda[8..10].copy_from_slice(&58u16.to_le_bytes()); // GetStage
        ctda[12..16].copy_from_slice(&0x3000u32.to_le_bytes());
        let cond_idle = IdleRecord::parse(
            FormId(0x2002),
            0,
            &[
                sub(b"EDID", b"CondIdle\0".to_vec()),
                sub(b"MODL", b"Characters\\_Male\\IdleAnims\\Cond.kf\0".to_vec()),
                sub(b"CTDA", ctda),
            ],
        )
        .unwrap();
        ctx.idle_map.insert(FormId(0x2002), cond_idle);
        // IDLA を [条件付き Idle, CG00 の Idle] の順に差し替える
        let pack = PackRecord::parse(
            FormId(0x00038EA3),
            0,
            &[
                sub(b"EDID", b"CondPack\0".to_vec()),
                sub(b"PKDT", {
                    let mut v = Vec::new();
                    v.extend_from_slice(&0u32.to_le_bytes());
                    v.push(5);
                    v.push(0);
                    v.extend_from_slice(&0u16.to_le_bytes());
                    v.extend_from_slice(&0u32.to_le_bytes());
                    v
                }),
                sub(b"IDLF", vec![0]),
                sub(b"IDLC", vec![2]),
                sub(b"IDLT", 0f32.to_le_bytes().to_vec()),
                sub(b"IDLA", 0x2002u32.to_le_bytes().to_vec()),
                sub(b"IDLA", 0x00069EF9u32.to_le_bytes().to_vec()),
            ],
        )
        .unwrap();
        ctx.pack_map.insert(pack.form_id, pack);
        let pkg = ctx.pack_map.get(&FormId(0x00038EA3)).unwrap();

        let mut vm = fo3_script::ScriptVm::default();
        let cond_ctx = ConditionContext::default();
        let paths = resolve_idle_kf_from_pack_filtered(&ctx, pkg, &cond_ctx, &vm);
        assert_eq!(
            paths,
            vec!["meshes\\characters\\_male\\idleanims\\cg00playersection01.kf".to_string()],
            "ステージ未到達では条件付き Idle が除外されること"
        );

        vm.quest_stages.insert(FormId(0x3000), 10);
        let mut cond_ctx2 = ConditionContext::default();
        cond_ctx2.quest_stages = vm.quest_stages.clone();
        let paths2 = resolve_idle_kf_from_pack_filtered(&ctx, pkg, &cond_ctx2, &vm);
        assert_eq!(paths2.len(), 2, "ステージ到達後は条件付き Idle も残ること");
        assert!(paths2[0].ends_with("cond.kf"));
    }
}

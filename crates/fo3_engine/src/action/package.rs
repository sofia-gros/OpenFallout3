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
pub fn resolve_idle_kf_from_pack(ctx: &EsmMasterContext, pkg: &PackRecord) -> Vec<String> {
    let mut paths = Vec::new();
    if let Some(col) = &pkg.idle_collection {
        for fid in &col.animation_form_ids {
            if let Some(idle) = ctx.idle_map.get(fid) {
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
fn load_first_clip(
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
/// 最初に読み込めた KF を採用)。IDLE 自身の CTDA 条件や IDLT 切替タイマーに
/// よるランダム/周期切替は未実装 (シーム: 解決規則が同定され次第ここへ足す)。
pub fn apply_active_package_idles(game: &mut GameState, scene: &mut dyn RendererBackend) {
    let work = collect_package_idle_work(&game.ai, &game.master_context);
    for (fid, pack_id, paths) in work {
        if let Some(pack_id) = pack_id {
            match load_first_clip(game, &paths) {
                Some((path, kf, clip)) => {
                    if let Some(actor) = scene
                        .actors_mut()
                        .iter_mut()
                        .find(|a| a.form_id == fid.0)
                    {
                        actor.set_animation(kf, clip);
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
        }
    }
}

/// EvaluatePackage 要求の消化 & AddScriptPackage 要求の消化 (パッケージアニメーション適用)。
///
/// `player_actor_index` はプレイヤーの三人称アクターのシーン内
/// インデックス (殻側コントローラの `player_actor` から供給される。
/// プレイヤー未構築時は None)。コントローラ自体は S8-4 まで殻側に
/// 残るための継ぎ目。
pub fn process_package_requests(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    player_actor_index: Option<usize>,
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

            kf_paths.extend(resolve_idle_kf_from_pack(&game.master_context, pkg));
        }

        if let Some((path, kf, clip)) = load_first_clip(game, &kf_paths) {
            if target_fid == FormId(0x00000014) {
                if let Some(idx) = player_actor_index {
                    if idx < scene.actors().len() {
                        scene.actors_mut()[idx].set_animation(kf, clip);
                        println!("[Package] プレイヤーにアニメーション \"{}\" を適用", path);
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

        let (pkg_edid, kf_paths) = {
            let mut cond_ctx = ConditionContext::default();
            cond_ctx.speaker = Some(base_npc);
            cond_ctx.target = Some(target_fid);
            cond_ctx.quest_stages = game.vm.quest_stages.clone();
            cond_ctx.quest_stage_history = game.vm.quest_manager.get_stage_history_u32();
            let now = crate::ai::schedule_instant_from_vm(&game.vm);
            match resolve_pack_for_actor(&game.master_context, base_npc, &cond_ctx, &game.vm, &now) {
                Some(p) => (
                    p.editor_id.clone().unwrap_or_default(),
                    resolve_idle_kf_from_pack(&game.master_context, p),
                ),
                None => (String::new(), Vec::new()),
            }
        };

        if let Some((path, kf, clip)) = load_first_clip(game, &kf_paths) {
            if let Some(actor) = scene
                .actors_mut()
                .iter_mut()
                .find(|a| a.form_id == target_fid.0)
            {
                actor.set_animation(kf, clip);
                println!("[AI/EVP] アクター 0x{:08X} (\"{}\") に PACK \"{}\" 由来のアニメーション \"{}\" を適用",
                    target_fid.0, actor.name, pkg_edid, path);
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
}

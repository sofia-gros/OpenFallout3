//! 実行時 Enable / Disable の実体化 (S19-9)。
//!
//! 原典では Enable された配置はその場に存在し、AI パッケージで
//! 位置へ着く (根拠: CG01 ステージ 5 Result Script の実文コメント
//! "; enable CG02 NPCs now so they can get in position"、出荷データ
//! 実測)。逆に Disable された配置は処理対象から外れる (原典の
//! 意味論はディスパッチャ側の `disabled_objects` ゲートが既に担う:
//! fo3_script event.rs の GameMode 駆動)。
//!
//! 本モジュールはその物理側を担う:
//! - 状態 ([`MaterializationState`]) は殻 (`fo3_game::GameSession`)
//!   が所有し、フレーム継ぎ目 ([`crate::frame::FrameSeams`]) で
//!   中核へ渡る。`GameState` のフィールドにしないのは、世界の
//!   置換点 (初期ロード／ドア遷移／ロード再構築／ストリーミング)
//!   が全て殻か継ぎ目経由で揃うためである。
//! - 保持データはローダーが初期無効の配置について記録した
//!   [`DisabledRefrBuild`] (S19-9 の不足部品 1)。有効な配置は
//!   ローダーが構築済みのため保持対象に含まない。
//! - 消費者 ([`GameState::sync_refr_materialization`]) は
//!   `GameState::update` のスクリプト駆動後に毎フレーム照合する
//!   (不足部品 2)。新規構築は初期ロードと同じ経路
//!   (`try_resolve_actor` → `build_scene_actors`) を使い、
//!   非実体化は Gamebryo 2.6 の AppCulled 相当 (メッシュ可視性)
//!   + AI 登録解除 + インタラクト対象の退避で行う。退避した
//!   インタラクト対象は再 Enable 時にそのまま戻すため、
//!   無効→有効の往復でアクターが二重化することはない。
//!
//! 境界 (扱わないもの):
//! - アクター (NPC_) でない配置 (静的物・クリーチャー): 単体
//!   配置のメッシュ追加と物理バインディングは描画／物理側の
//!   一括構築経路にしか無く、本消費者は構築しない。保持データ
//!   は用意済みで、残件は台帳 S19-9 に残る。
//! - XESP (有効化親) の実行時連動: Enable / Disable の全実行
//!   経路 (fo3_script の state.rs / vm.rs / scda.rs) は対象配置
//!   本人だけを集合へ出し入れし、子の連動はモデル化されて
//!   いない。本消費者は VM の集合を正として追随する。

use std::collections::{HashMap, HashSet};

use fo3_esm::FormId;
use fo3_gamebryo_core::NiTransform;
use fo3_render::{NifCache, RenderActorInstance, RenderContext, RenderMesh};

use crate::interact::{InteractableKind, InteractableObject};
use crate::loader::{
    build_scene_actors, register_marker, try_resolve_actor, try_resolve_creature,
    DisabledRefrBuild,
};
use crate::renderer_backend::RendererBackend;
use crate::GameState;

/// 実体化の実行時状態 (殻が所有し、継ぎ目で中核へ渡る)。
#[derive(Default)]
pub struct MaterializationState {
    /// 初期無効な配置の構築保持データ (配置 FormID → 保持データ)。
    /// 現在の世界にロードされたセル分だけを保持する (取り込みと
    /// 除去は世界の取り込み／除去と同じ点で行う)。
    pub builds: HashMap<u32, DisabledRefrBuild>,
    /// 非実体化中のアクター (配置 FormID → 退避したインタラクト
    /// 対象)。体はシーンに残りメッシュがカリングされている。
    /// 再 Enable 時に退避分をそのまま戻す。
    pub dematerialized: HashMap<u32, Option<InteractableObject>>,
}

impl MaterializationState {
    /// 保持データを追加取り込みする (初期ロード／ストリーミングの
    /// マージ用。同一配置の再取り込みは同じレコードで上書きされ
    /// 冪等)。ロード結果は殻側でフィールド単位に移動されるため、
    /// 受け取りは `LoadedSceneResult::disabled_builds` のスライス
    /// で行う。
    pub fn absorb_builds(&mut self, builds: &[DisabledRefrBuild]) {
        for build in builds {
            self.builds.insert(build.refr.form_id.0, build.clone());
        }
    }

    /// 世界の丸ごと置換 (ドア遷移／ロード再構築) に合わせて
    /// 保持データと非実体化状態を新しい世界のものへ入れ替える。
    pub fn replace_builds(&mut self, builds: &[DisabledRefrBuild]) {
        self.builds.clear();
        self.dematerialized.clear();
        self.absorb_builds(builds);
    }

    /// 指定配置分の保持・非実体化状態を除去する
    /// (ストリーミングのアンロード用)。
    pub fn prune_refrs(&mut self, refr_ids: &[u32]) {
        for id in refr_ids {
            self.builds.remove(id);
            self.dematerialized.remove(id);
        }
    }
}

/// アクターの全メッシュ (スキン + 剛体アタッチメント) の可視性を
/// 一括で切り替える。Gamebryo 2.6 の AppCulled 相当
/// (`RenderMesh::is_visible`)。
fn set_actor_meshes_visible(
    actor: &RenderActorInstance,
    meshes: &mut [RenderMesh],
    visible: bool,
) {
    let indices = actor
        .anim_skin_meshes
        .iter()
        .map(|m| m.mesh_index)
        .chain(actor.anim_rigid_meshes.iter().map(|m| m.mesh_index));
    for idx in indices {
        if let Some(mesh) = meshes.get_mut(idx) {
            mesh.is_visible = visible;
        }
    }
}

impl GameState {
    /// Enable / Disable の実行時状態を物理側へ同期する。
    ///
    /// `vm.disabled_objects` の現在状態と、シーン／AI／インタラクト
    /// 登録の実在を毎フレーム照合する (遷移の検出ではなく状態の
    /// 一致で駆動するため、セーブ復元やセル再入場を跨いでも
    /// 巻き戻らない)。呼び出し点は `GameState::update` の
    /// スクリプト駆動直後 (Enable を発行した Result Script と
    /// 同じフレームで体が現れる)。
    pub fn sync_refr_materialization(
        &mut self,
        scene: &mut dyn RendererBackend,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        nif_cache: &mut NifCache,
        state: &mut MaterializationState,
    ) {
        // シーンに居ないアクターの非実体化記録は、所属セルの
        // アンロード等で実体ごと消えているため掃除する
        // (再ロード時はローダー／保持データ側が存在を再確立する)。
        let present: HashSet<u32> = scene.actors().iter().map(|a| a.form_id).collect();
        state.dematerialized.retain(|fid, _| present.contains(fid));

        // 1. 実体化: 保持データがあり、所属セルがロード済みで、
        //    無効集合から外れ、シーンにまだアクターが居ない配置を
        //    初期ロードと同じ経路で構築する。
        let to_build: Vec<DisabledRefrBuild> = state
            .builds
            .values()
            .filter(|b| self.refrs_by_cell.contains_key(&b.cell_id))
            .filter(|b| !self.vm.disabled_objects.contains(&b.refr.form_id))
            .filter(|b| !present.contains(&b.refr.form_id.0))
            .cloned()
            .collect();
        for build in &to_build {
            self.materialize_actor(scene, device, queue, context, nif_cache, build);
        }

        // 1.5 セル跨ぎ MoveTo の実体化 (F-25): 移動先セルが
        //    ロード済みで、保留中の移動がある常駐アクターを
        //    移動先へ構築する。原典では MoveTo は参照の所属
        //    セル自体を移すため、移動先セルにその配置が
        //    無くてもアクターは現れる (実測: CG04 ステージ
        //    142 の CG04AmataREF.moveto は Vault101a に
        //    Amata の配置が無いのに彼女を入口へ立たせる)。
        //    構築データは常駐配置の正本
        //    (persistent_refr_map) から合成する。
        let relocations: Vec<(FormId, u32)> = self
            .ai
            .pending_moveto
            .iter()
            .filter(|(_, (_, _, cell))| self.refrs_by_cell.contains_key(cell))
            .map(|(fid, (_, _, cell))| (*fid, *cell))
            .collect();
        for (fid, cell) in relocations {
            if scene.actors().iter().any(|a| a.form_id == fid.0)
                || self.vm.disabled_objects.contains(&fid)
            {
                continue;
            }
            if let Some(rec) = self.master_context.persistent_refr_map.get(&fid) {
                let build = DisabledRefrBuild {
                    cell_id: cell,
                    refr: rec.clone(),
                    model_path: String::new(),
                };
                self.materialize_actor(scene, device, queue, context, nif_cache, &build);
            }
        }

        // 2. 非実体化 / 再実体化: シーン内アクターの可視と登録を
        //    無効集合へ一致させる。プレイヤーアクターはセルに
        //    所属しない (cell_id = None) ため対象外。
        let mut to_dematerialize: Vec<u32> = Vec::new();
        let mut to_rematerialize: Vec<(u32, u32)> = Vec::new();
        {
            let (actors, meshes) = scene.actors_and_meshes_mut();
            for actor in actors.iter_mut() {
                if actor.cell_id.is_none() {
                    continue;
                }
                let fid = actor.form_id;
                let disabled = self.vm.disabled_objects.contains(&FormId(fid));
                if disabled && !state.dematerialized.contains_key(&fid) {
                    set_actor_meshes_visible(actor, meshes, false);
                    to_dematerialize.push(fid);
                } else if !disabled && state.dematerialized.contains_key(&fid) {
                    set_actor_meshes_visible(actor, meshes, true);
                    to_rematerialize.push((fid, actor.base_id));
                }
            }
        }
        for fid in to_dematerialize {
            self.ai.actors.remove(&FormId(fid));
            let stash = self
                .interactables
                .iter()
                .position(|o| o.form_id == fid)
                .map(|i| self.interactables.remove(i));
            if self.focused_interactable.as_ref().map(|o| o.form_id) == Some(fid) {
                self.focused_interactable = None;
            }
            state.dematerialized.insert(fid, stash);
        }
        for (fid, base_id) in to_rematerialize {
            // AI 登録の復元は NPC／クリーチャーのベースを持つ
            // アクターだけが対象。シーンのアクター一覧には
            // アニメーション対象のドア・端末等の配置も混在し、
            // それらは初期ロードでも AI へ登録されない
            // (register_interactable_actors_ai はアクター種別の
            // インタラクト対象からのみ登録する)。
            if self.master_context.npc_map.contains_key(&FormId(base_id))
                || self.master_context.creature_map.contains_key(&FormId(base_id))
            {
                self.ai
                    .register_actor(FormId(fid), FormId(base_id), &self.master_context);
            }
            if let Some(stash) = state.dematerialized.remove(&fid).flatten() {
                if !self.interactables.iter().any(|o| o.form_id == fid) {
                    self.interactables.push(stash);
                }
            }
        }
    }

    /// 初期無効だった配置 1 件をアクターとして構築する。
    /// 構築の値は初期ロード (loader/cell.rs のアクター分岐) と
    /// 同一: 解決は `try_resolve_actor`、シーン追加は
    /// `build_scene_actors`、インタラクト対象は高さ 125 /
    /// 半径 45 のアクター種別、マーカーは EDID 付き配置の規則。
    /// アクターでない配置 (静的物・クリーチャー) は構築しない
    /// (モジュール冒頭の境界参照)。
    fn materialize_actor(
        &mut self,
        scene: &mut dyn RendererBackend,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        nif_cache: &mut NifCache,
        build: &DisabledRefrBuild,
    ) {
        let refr = &build.refr;
        // 未実体化の間に届いた MoveTo は参照の位置への操作であり、
        // 構築位置はレコード位置ではなく保留された配置が正
        // (action::teleport の保留側参照)。
        let (pos, rot) = match self.ai.pending_moveto.remove(&refr.form_id) {
            Some((p, r, _)) => {
                println!(
                    "[Materialize] アクター 0x{:08X} の保留 MoveTo を構築位置へ適用 (pos={:?})",
                    refr.form_id.0, p
                );
                (p, r)
            }
            None => (
                glam::Vec3::from_array(refr.position),
                glam::Vec3::from_array(refr.rotation),
            ),
        };
        let world_transform = NiTransform::from_euler_xyz(pos, rot, refr.scale);
        if let Some(spawn) =
            try_resolve_actor(refr, &self.master_context, world_transform, build.cell_id)
        {
            if !refr.edid.is_empty() {
                register_marker(
                    &mut self.markers,
                    &mut self.markers_by_cell,
                    build.cell_id,
                    refr.form_id.0,
                    &refr.edid,
                    pos,
                    rot,
                );
            }
            if !self.interactables.iter().any(|o| o.form_id == spawn.form_id) {
                self.interactables.push(InteractableObject {
                    cell_id: Some(build.cell_id),
                    form_id: spawn.form_id,
                    base_id: spawn.base_form_id,
                    edid: refr.edid.clone(),
                    name: spawn.name.clone(),
                    position: spawn.transform.translation,
                    height: 125.0,
                    radius: 45.0,
                    kind: InteractableKind::Actor {
                        form_id: spawn.form_id,
                        base_form_id: spawn.base_form_id,
                        is_dead: false,
                    },
                });
            }
            build_scene_actors(
                device,
                queue,
                context,
                scene,
                std::slice::from_ref(&spawn),
                &mut self.vfs,
                &self.master_context,
                nif_cache,
            );
            self.ai.register_actor(
                FormId(spawn.form_id),
                FormId(spawn.base_form_id),
                &self.master_context,
            );
            // 実行時実体化 NPC のベース参照とベーススクリプトを VM / ディスパッチャへ確実に登録する。
            let refr_id = FormId(spawn.form_id);
            let base_id = FormId(spawn.base_form_id);
            self.vm.refr_base_map.insert(refr_id, base_id);
            if !self.vm.attached_scripts.contains_key(&refr_id) {
                if let Some(script_id) = self
                    .master_context
                    .npc_map
                    .get(&base_id)
                    .and_then(|n| n.script)
                {
                    self.dispatcher.attach_script(refr_id, script_id);
                    self.vm.attached_scripts.insert(refr_id, script_id);
                }
            }
            return;
        }

        // クリーチャー (ACRE / CREA) の実行時実体化 (例: CG02RadroachREF.enable)。
        // 原典では CREA.MODL がスケルトン、CREA.NIFZ (extra_models) が同ディレクトリの
        // スキンメッシュ群を指す (例: Creatures\Radroach\skeleton.nif + Roach.NIF)。
        if refr.record_type == fo3_esm::types::FourCC(*b"ACRE")
            || self.master_context.creature_map.contains_key(&refr.base_object)
        {
            let Some(creature) =
                try_resolve_creature(refr, &self.master_context, world_transform)
            else {
                return;
            };
            if !refr.edid.is_empty() {
                register_marker(
                    &mut self.markers,
                    &mut self.markers_by_cell,
                    build.cell_id,
                    refr.form_id.0,
                    &refr.edid,
                    pos,
                    rot,
                );
            }
            // OBND から高さ・半径を導出 (ラッドローチ等の小型クリーチャーで V.A.T.S. 照準点が浮かないようにする)
            let (height, radius) = self
                .master_context
                .creature_map
                .get(&FormId(creature.base_form_id))
                .map(|c| {
                    let h = ((c.bounds.max[2] - c.bounds.min[2]) as f32).clamp(18.0, 140.0);
                    let rx = (c.bounds.max[0] - c.bounds.min[0]).abs() as f32 * 0.5;
                    let ry = (c.bounds.max[1] - c.bounds.min[1]).abs() as f32 * 0.5;
                    let r = rx.max(ry).clamp(20.0, 60.0);
                    (h, r)
                })
                .unwrap_or((40.0, 35.0));

            if !self.interactables.iter().any(|o| o.form_id == creature.form_id) {
                self.interactables.push(InteractableObject {
                    cell_id: Some(build.cell_id),
                    form_id: creature.form_id,
                    base_id: creature.base_form_id,
                    edid: refr.edid.clone(),
                    name: creature.name.clone(),
                    position: creature.transform.translation,
                    height,
                    radius,
                    kind: InteractableKind::Actor {
                        form_id: creature.form_id,
                        base_form_id: creature.base_form_id,
                        is_dead: false,
                    },
                });
            }

            if let Some(ref model_rel) = creature.model_path {
                let norm_skel = model_rel.replace('/', "\\");
                let skel_path = if norm_skel.to_ascii_lowercase().starts_with("meshes\\") {
                    norm_skel
                } else {
                    format!("meshes\\{}", norm_skel)
                };
                if let Ok(skel_nif) = nif_cache.get_or_load(&skel_path, &mut self.vfs) {
                    let base_dir = skel_path
                        .rsplit_once('\\')
                        .map(|(d, _)| d)
                        .unwrap_or("meshes");
                    // CREA.NIFZ (extra_models) をテンプレートチェーン含めて収集
                    let mut extra_models: Vec<String> = Vec::new();
                    let mut cur_id = Some(FormId(creature.base_form_id));
                    for _ in 0..8 {
                        let Some(cid) = cur_id else { break };
                        let Some(crea) = self.master_context.creature_map.get(&cid) else {
                            break;
                        };
                        if !crea.extra_models.is_empty() {
                            extra_models = crea.extra_models.clone();
                            break;
                        }
                        cur_id = crea.template;
                    }
                    let mut parts = Vec::new();
                    for em in &extra_models {
                        let em_norm = em.replace('/', "\\");
                        let p = if em_norm.contains('\\') {
                            if em_norm.to_ascii_lowercase().starts_with("meshes\\") {
                                em_norm
                            } else {
                                format!("meshes\\{}", em_norm)
                            }
                        } else {
                            format!("{}\\{}", base_dir, em_norm)
                        };
                        if let Ok(pnif) = nif_cache.get_or_load(&p, &mut self.vfs) {
                            parts.push(pnif);
                        }
                    }
                    if parts.is_empty() {
                        parts.push(skel_nif.clone());
                    }
                    // 同ディレクトリの mtidle.kf があれば初期待機アニメーションとして適用
                    let idle_kf_path = format!("{}\\mtidle.kf", base_dir);
                    let (kf_nif, anim_clip) = match self.vfs.read(&idle_kf_path) {
                        Ok(bytes) => {
                            let mut cur = std::io::Cursor::new(bytes);
                            match fo3_nif::NifFile::read(&mut cur) {
                                Ok(kf) => {
                                    let clip =
                                        fo3_render::AnimationClip::from_kf(&kf).map(std::sync::Arc::new);
                                    (Some(std::sync::Arc::new(kf)), clip)
                                }
                                Err(_) => (None, None),
                            }
                        }
                        Err(_) => (None, None),
                    };
                    let mut tex_cache = HashMap::new();
                    let part_tris = vec![None; parts.len()];
                    let part_count = parts.len();
                    scene.add_actor(
                        device,
                        queue,
                        context,
                        &mut self.vfs,
                        creature.form_id,
                        creature.base_form_id,
                        &creature.name,
                        &creature.transform,
                        skel_nif,
                        parts,
                        kf_nif,
                        anim_clip,
                        &mut tex_cache,
                        None,
                        false,
                        None,
                        None,
                        None,
                        None,
                        None,
                        &part_tris,
                        Some(build.cell_id),
                    );
                    println!(
                        "[Materialize] クリーチャー \"{}\" (0x{:08X}, base=0x{:08X}) を実体化 (pos={:?}, parts={})",
                        creature.name, creature.form_id, creature.base_form_id, pos, part_count
                    );
                }
            }
            self.ai.register_actor(
                FormId(creature.form_id),
                FormId(creature.base_form_id),
                &self.master_context,
            );
            // 実行時実体化クリーチャーのベース参照とベーススクリプトを確実に登録する
            // (例: CG02RadroachSCRIPT の OnDeath -> setstage CG02 70 / GetDeadCount)。
            let refr_id = FormId(creature.form_id);
            let base_id = FormId(creature.base_form_id);
            self.vm.refr_base_map.insert(refr_id, base_id);
            if !self.vm.attached_scripts.contains_key(&refr_id) {
                if let Some(script_id) = self
                    .master_context
                    .creature_map
                    .get(&base_id)
                    .and_then(|c| c.script)
                {
                    self.dispatcher.attach_script(refr_id, script_id);
                    self.vm.attached_scripts.insert(refr_id, script_id);
                }
            }
        }
    }
}

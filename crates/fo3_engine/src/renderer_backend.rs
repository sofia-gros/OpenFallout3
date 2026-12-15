//! # 描画バックエンドトレイト (Phase 3 Step 10)
//!
//! エンジン中核が描画シーンへ要求する操作の境界。従来は
//! `fo3_render::RenderScene` の具体型がエンジン各所の引数と
//! フィールド参照に直接現れていたが、本トレイトを挟むことで、
//! エンジン側の操作呼び出しはバックエンド非依存の形になる。
//! 現行の実装は wgpu の `RenderScene` のみで、後段の
//! `impl RendererBackend for RenderScene` が各メソッドを既存の
//! 固有メソッド／フィールドへそのまま転送する (挙動変更なし)。
//!
//! ## トレイトに含めた操作の選定
//!
//! エンジン (本クレートおよび `GameState::update` 経路、ローダー／
//! ストリーミング手順) が現行で実際にシーンへ行う操作を全て含める:
//!
//! - **レジストリ参照**: シーンはアクター登録簿を兼ねるため、
//!   `actors` / `meshes` / `refr_mesh_ranges` の読み書きが要る。
//!   `actors_and_meshes_mut` は、プレイヤーアクター更新と NPC
//!   ループが両レジストリを同時に消費するための分割借用である。
//! - **シーン提出**: ロード結果の取り込み (`add_actor` /
//!   `add_animated_static` / `append`) とセル単位の除去
//!   (`unload_cell`)。
//! - **フレーム入力の更新**: アニメーション姿勢のスキニング追従
//!   (`update_animated_skins_multi_parts` /
//!   `update_animated_rigid_meshes`)。
//!
//! `FrameSeams::scene` と、エンジンの操作関数群 (action 配下、
//! `merge_streamed_grid` / `unload_streamed_cells`、`AnimState::update`、
//! `build_player_actor`、ローダーの `build_scene_actors` /
//! `build_cell_physics`) のシーン引数はトレイトオブジェクトに統一した。
//!
//! ## 継ぎ目 (抽象化せず残した箇所と理由)
//!
//! - **所有・生成は具体型のまま**: `GameSession::scene` (fo3_game) と
//!   `LoadedSceneResult::scene` は `RenderScene` を保持し、生成は
//!   `RenderScene::from_cells` / `from_nif` / `from_actor_parts` が
//!   担う。GPU 構築そのものは本トレイトの対象外であり、
//!   `loader/cell.rs` は自ら構築中のローカルシーンを具体型のまま
//!   操作する。本トレイトは操作の境界だけを担い、保管型の抽象化は
//!   第2バックエンドが現れた時点で一体に判断する (Step 9 と同方針)。
//! - **描画実行は境界に含めない**: `render` / `render_shadow` /
//!   `render_with_camera_pos` / `render_collision` /
//!   `update_particles` / `draw_particles` /
//!   `update_dynamic_uniforms` は提示側 (`fo3_game::GameSession::render`)
//!   が自前のシーンに対してのみ呼ぶ。エンジンは描画を発行しない
//!   ため、境界は「シーンへの提出とフレーム入力の更新」までとする。
//! - **レジストリの要素型と Vec 自体は fo3_render のまま**:
//!   `PlayerActor::update` / `RenderActorInstance::update` は
//!   `&mut Vec<RenderMesh>` を直接消費する構造のため、アクセサは
//!   Vec そのものを返す。要素型 (`RenderActorInstance` /
//!   `RenderMesh`) の抽象化は保持状態の再設計と一体であり本
//!   ステップの範囲外とする (Step 9 のハンドル型と同じ扱い)。
//! - **提示パラメータは具体型のまま**: `OrbitCamera` /
//!   `ImageSpaceState` / 配置光源の Vec は `FrameSeams` を具体型の
//!   まま素通しする。エンジンはカメラ同期とイメージスペースの
//!   スタック評価でそれらのフィールドを書き、ポストチェーンの
//!   `evaluate` 消費は提示側が行う。提示パラメータの形式化は
//!   本ステップの範囲外とする。

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::animation::AnimationClip;
use fo3_render::{
    GeometryMorph, GpuTexture, RenderActorInstance, RenderContext, RenderMesh, RenderScene,
};
use fo3_vfs::VfsManager;
use glam::Mat4;

/// 描画シーンへの操作境界。エンジンはこのトレイト越しにのみ
/// シーンを操作する (所有・生成と描画実行の継ぎ目はモジュール
/// 冒頭参照)。
pub trait RendererBackend {
    /// アクター登録簿への不変参照。
    fn actors(&self) -> &[RenderActorInstance];

    /// アクター登録簿への可変参照。
    fn actors_mut(&mut self) -> &mut Vec<RenderActorInstance>;

    /// メッシュ登録簿への不変参照。
    fn meshes(&self) -> &[RenderMesh];

    /// メッシュ登録簿への可変参照。
    fn meshes_mut(&mut self) -> &mut Vec<RenderMesh>;

    /// 両レジストリへの同時可変参照 (分割借用)。プレイヤー
    /// アクター更新と NPC ループが両方を同時に消費するために使う。
    fn actors_and_meshes_mut(
        &mut self,
    ) -> (&mut Vec<RenderActorInstance>, &mut Vec<RenderMesh>);

    /// 配置物 (REFR) ごとのメッシュ範囲への不変参照
    /// (物理構築がシーンと同じ順序で引くために使う)。
    fn refr_mesh_ranges(&self) -> &[Range<usize>];

    /// アクター (NPC／プレイヤー) をシーンへ追加し、その
    /// インデックスを返す。
    #[allow(clippy::too_many_arguments)]
    fn add_actor(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        form_id: u32,
        base_id: u32,
        name: &str,
        world_transform: &NiTransform,
        skeleton_nif: Arc<NifFile>,
        parts: Vec<Arc<NifFile>>,
        kf_nif: Option<Arc<NifFile>>,
        anim_clip: Option<Arc<AnimationClip>>,
        texture_cache: &mut HashMap<String, GpuTexture>,
        hair_color: Option<[u8; 3]>,
        has_hat: bool,
        head_texture_override: Option<&GpuTexture>,
        eye_texture_override: Option<&GpuTexture>,
        head_geometry_morph: Option<&GeometryMorph>,
        head_fg_sym: Option<&[f32]>,
        head_fg_asym: Option<&[f32]>,
        part_tris: &[Option<Arc<fo3_render::TriModel>>],
        cell_id: Option<u32>,
    ) -> usize;

    /// アニメーション付き静的オブジェクトをシーンへ追加し、その
    /// アクターインデックスを返す。
    #[allow(clippy::too_many_arguments)]
    fn add_animated_static(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        form_id: u32,
        base_id: u32,
        name: &str,
        world_transform: &NiTransform,
        nif: Arc<NifFile>,
        anim_clip: Option<Arc<AnimationClip>>,
        texture_cache: &mut HashMap<String, GpuTexture>,
        cell_id: Option<u32>,
    ) -> usize;

    /// 構築済みシーン (ロード結果) をこのシーンへ連結する。
    /// `other` は生成済みの具体シーンであり、所有・生成の継ぎ目は
    /// モジュール冒頭参照。
    fn append(&mut self, other: RenderScene);

    /// 指定セルのメッシュ・アクターを一括除去し、除去された
    /// メッシュの旧インデックス一覧を返す。
    fn unload_cell(&mut self, cell_id: u32) -> Vec<usize>;

    /// マルチパーツ構成アクターの全スキンメッシュ頂点バッファを、
    /// スケルトンのボーン名ワールド行列で更新する。
    fn update_animated_skins_multi_parts(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        parts: &[&NifFile],
        bone_name_world_map: &HashMap<String, Mat4>,
    );

    /// 全剛体アタッチメントメッシュ (目・歯・舌など) のモデル
    /// 行列バッファをボーン追従で更新する。
    fn update_animated_rigid_meshes(
        &mut self,
        queue: &wgpu::Queue,
        bone_name_world_map: &HashMap<String, Mat4>,
    );
}

/// wgpu 実装。各メソッドは `RenderScene` の固有メソッド／
/// フィールドへそのまま転送する (本ステップは構造の付け替え
/// のみで、描画の挙動は一切変更しない)。
impl RendererBackend for RenderScene {
    fn actors(&self) -> &[RenderActorInstance] {
        &self.actors
    }

    fn actors_mut(&mut self) -> &mut Vec<RenderActorInstance> {
        &mut self.actors
    }

    fn meshes(&self) -> &[RenderMesh] {
        &self.meshes
    }

    fn meshes_mut(&mut self) -> &mut Vec<RenderMesh> {
        &mut self.meshes
    }

    fn actors_and_meshes_mut(
        &mut self,
    ) -> (&mut Vec<RenderActorInstance>, &mut Vec<RenderMesh>) {
        (&mut self.actors, &mut self.meshes)
    }

    fn refr_mesh_ranges(&self) -> &[Range<usize>] {
        &self.refr_mesh_ranges
    }

    #[allow(clippy::too_many_arguments)]
    fn add_actor(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        form_id: u32,
        base_id: u32,
        name: &str,
        world_transform: &NiTransform,
        skeleton_nif: Arc<NifFile>,
        parts: Vec<Arc<NifFile>>,
        kf_nif: Option<Arc<NifFile>>,
        anim_clip: Option<Arc<AnimationClip>>,
        texture_cache: &mut HashMap<String, GpuTexture>,
        hair_color: Option<[u8; 3]>,
        has_hat: bool,
        head_texture_override: Option<&GpuTexture>,
        eye_texture_override: Option<&GpuTexture>,
        head_geometry_morph: Option<&GeometryMorph>,
        head_fg_sym: Option<&[f32]>,
        head_fg_asym: Option<&[f32]>,
        part_tris: &[Option<Arc<fo3_render::TriModel>>],
        cell_id: Option<u32>,
    ) -> usize {
        RenderScene::add_actor(
            self,
            device,
            queue,
            context,
            vfs,
            form_id,
            base_id,
            name,
            world_transform,
            skeleton_nif,
            parts,
            kf_nif,
            anim_clip,
            texture_cache,
            hair_color,
            has_hat,
            head_texture_override,
            eye_texture_override,
            head_geometry_morph,
            head_fg_sym,
            head_fg_asym,
            part_tris,
            cell_id,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn add_animated_static(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        form_id: u32,
        base_id: u32,
        name: &str,
        world_transform: &NiTransform,
        nif: Arc<NifFile>,
        anim_clip: Option<Arc<AnimationClip>>,
        texture_cache: &mut HashMap<String, GpuTexture>,
        cell_id: Option<u32>,
    ) -> usize {
        RenderScene::add_animated_static(
            self,
            device,
            queue,
            context,
            vfs,
            form_id,
            base_id,
            name,
            world_transform,
            nif,
            anim_clip,
            texture_cache,
            cell_id,
        )
    }

    fn append(&mut self, other: RenderScene) {
        RenderScene::append(self, other);
    }

    fn unload_cell(&mut self, cell_id: u32) -> Vec<usize> {
        RenderScene::unload_cell(self, cell_id)
    }

    fn update_animated_skins_multi_parts(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        parts: &[&NifFile],
        bone_name_world_map: &HashMap<String, Mat4>,
    ) {
        RenderScene::update_animated_skins_multi_parts(
            self,
            device,
            queue,
            parts,
            bone_name_world_map,
        )
    }

    fn update_animated_rigid_meshes(
        &mut self,
        queue: &wgpu::Queue,
        bone_name_world_map: &HashMap<String, Mat4>,
    ) {
        RenderScene::update_animated_rigid_meshes(self, queue, bone_name_world_map)
    }
}

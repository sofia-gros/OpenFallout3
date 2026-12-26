//! セーブ／ロードのランタイム適用 (`GameState`)。
//!
//! クイックセーブ／クイックロードの状態読み書きと、ロードした
//! プレイヤー配置の適用を担う。ファイル形式への変換そのものは
//! [`crate::save`] が担い、本モジュールはランタイム状態から
//! ヘッダメタと配置を組み立て、復元結果を `GameState` へ適用する。
//! キー入力 (F5/F9) の取得は殻側に残り、殻はセッション経過だけを
//! 引数で渡す (Step 8 S8-6 で `fo3_viewer` の `app/state.rs` から
//! 移送)。プレイヤー名と現在セルは S8-7 で `GameState` 側の保持物
//! (`chargen_menu` の確定名と `current_cell` フィールド) が正本に
//! なったため、引数供給を廃止した。
//!
//! ロード時の世界再構築 (Step 19 第 2 スライスで接続): 原典の
//! ロードは保存位置の周囲にセルバッファを再構築してから再開する
//! (ロード対象セルの常駐化は原典 TES のセルバッファ管理相当で、
//! 出荷 INI 既定 `uGridsToLoad=5` の常駐範囲は Step 15 で接続済み)。
//! 本モジュールは復元配置から再構築対象を索引で解決して
//! [`LoadRebuildRequest`] を殻へ返し、殻が `load_scene` で対象を
//! 構築して現在世界へ適用する。再構築対象を解決できない場合のみ、
//! 従来どおり位置だけを現在世界へ適用する。
//!
//! 往復する面と未接続の面 (シーム) は [`crate::save`] の冒頭参照。

use std::path::Path;
use std::time::Duration;

use fo3_esm::{CellIndexKind, FormId, WorldspaceIndexEntry};

use crate::loader;
use crate::save;
use crate::types::GameTarget;
use crate::GameState;

/// ロード時の世界再構築要求。
///
/// [`GameState::quick_load`] が復元配置から解決して殻へ返す。
/// 殻は `target` を `load_scene` で構築し、ドア遷移と同じ手順で
/// 現在世界を置換したうえで、`placement` の位置へプレイヤーを
/// 配置する。再構築の間、復元済みの `ScriptVm` 状態には触れない。
pub struct LoadRebuildRequest {
    /// 再構築対象 (保存セル／ワールドスペースから解決済み)。
    pub target: GameTarget,
    /// 復元配置。再構築後の世界へ適用する。
    pub placement: save::PlayerPlacement,
}

impl GameState {
    /// セーブヘッダ用のメタ情報をランタイム状態から組み立てる。
    /// プラグイン列は初期化時と同じ `LoadOrder::discover` の結果
    /// (ファイル名列) を使う。探索に失敗した場合は空列で続行する。
    /// プレイヤー名は `chargen_menu` の確定名、現在セルは
    /// `current_cell` フィールドから取る。`elapsed` (セッション
    /// 経過) だけは殻側の保持物を引数で受ける。
    pub fn save_meta(&self, elapsed: Duration) -> fo3_save::SaveMeta {
        let plugins = fo3_esm::LoadOrder::discover(Path::new(&self.data_dir))
            .map(|order| {
                order
                    .plugins()
                    .iter()
                    .map(|p| p.file_name.clone())
                    .collect()
            })
            .unwrap_or_default();
        let cell = self
            .current_cell
            .as_ref()
            .map(|c| (c.full_name.as_deref(), c.edid.as_str()));
        let player_level = self
            .vm
            .locals
            .get("00000014.level")
            .copied()
            .map(|v| (v as u32).max(1))
            .unwrap_or(save::PLAYER_LEVEL);
        let karma = self
            .vm
            .actor_values_by_index
            .get(&fo3_esm::FormId(0x0000_0014))
            .and_then(|m| m.get(&23))
            .copied()
            .unwrap_or(0.0);
        let karma_title =
            save::resolve_karma_title(player_level, karma as f32, &self.master_context.gmst_map);
        save::build_meta_with_stats(
            &self.chargen_menu.player_name,
            player_level,
            karma_title,
            cell,
            elapsed,
            plugins,
        )
    }

    /// クイックセーブ用のプレイヤー配置をランタイム状態から組み立てる。
    /// 各項目の出所: 位置はキャラクタコントローラの足元座標 (実在)、
    /// 親セルは現在セルの formID (実在)。ワールドスペースとグリッドは
    /// 屋外ではライブ追跡が正本になる: 現在セルは屋外ストリーミング
    /// 中は更新されない (グリッドロードでは主セルがプレイヤー位置と
    /// 一致しないため、`streaming` のマージ規則参照) ので、屋外では
    /// 入口セルのまま古くなり得る。そこで屋外 (ストリーマー稼働中)
    /// では [`Self::live_worldspace`] で所属ワールドスペースの全体
    /// 空間 formID とプレイヤーの実グリッドを引き、室内では従来どおり
    /// ワールドスペース 0・グリッドは現在セルの XCLC (屋内セルでは
    /// XCLC が無いため 0 で、原典でもグリッドは屋外でのみ意味を持つ)
    /// を書く。
    pub fn player_placement(&self) -> save::PlayerPlacement {
        let feet = self.player.character_controller.feet_position();
        let (parent_cell, cell_grid) = match self.current_cell.as_ref() {
            Some(cell) => {
                // XCLC は i32 (負のグリッド座標あり)。u32 へはビット
                // パターンを保ったまま移す。
                let (gx, gy) = cell.grid.unwrap_or((0, 0));
                (cell.form_id.0, (gx as u32, gy as u32))
            }
            None => (0, (0, 0)),
        };
        let (worldspace, grid_x, grid_y) = match self.live_worldspace(feet) {
            Some((world, (gx, gy))) => (world, gx as u32, gy as u32),
            None => (0, cell_grid.0, cell_grid.1),
        };
        save::PlayerPlacement {
            position: [feet.x, feet.y, feet.z],
            parent_cell,
            worldspace,
            grid_x,
            grid_y,
        }
    }

    /// ライブ状態からプレイヤーの所属ワールドスペース (全体空間
    /// formID) と実グリッドを引く。屋外でのみ意味を持ち、室内
    /// (ストリーマー無し) では `None`。
    ///
    /// 所属はストリーマーの登録セルをセル索引で解決して得る。
    /// ストリーマーは対象ワールドスペース専用に作り直されるため、
    /// 登録セルは全て同一ワールドスペースに属し、最初に屋外として
    /// 解決できたセルの所属がそのまま答えになる。候補の順序は
    /// プレイヤーのグリッドの登録セル → 他グリッドの登録セル →
    /// 現在セル (遷移直後で登録がまだ無い場合の予備)。グリッドは
    /// ストリーマーの追跡値を使い、未確定なら足元座標から計算する。
    fn live_worldspace(&self, feet: glam::Vec3) -> Option<(u32, (i32, i32))> {
        let streamer = self.streamer.as_ref()?;
        let grid = streamer
            .current_grid
            .unwrap_or_else(|| crate::streamer::WorldStreamer::calculate_grid(feet));
        let mut candidates: Vec<u32> = Vec::new();
        if let Some(cells) = streamer.loaded_cells_by_grid.get(&grid) {
            candidates.extend(cells.iter().copied());
        }
        for (g, cells) in &streamer.loaded_cells_by_grid {
            if *g != grid {
                candidates.extend(cells.iter().copied());
            }
        }
        if let Some(cell) = &self.current_cell {
            candidates.push(cell.form_id.0);
        }
        for id in candidates {
            if let Some(entry) = loader::resolve_cell(&self.master_context, FormId(id)) {
                if let CellIndexKind::Exterior {
                    worldspace: Some(world),
                    ..
                } = &entry.kind
                {
                    return Some((world.0, grid));
                }
            }
        }
        None
    }

    /// クイックセーブ: 現在の `ScriptVm` 状態とプレイヤー配置を
    /// `.fos` へ書き出す。往復する面と未接続の面は [`crate::save`]
    /// の冒頭参照。引数はセッション経過のみ ([`Self::save_meta`]
    /// 参照)。
    pub fn quick_save(&mut self, elapsed: Duration) {
        let bytes = save::save_game_with_placement(
            &self.vm,
            self.save_meta(elapsed),
            Some(self.player_placement()),
        );
        let path = save::quicksave_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(&path, &bytes) {
            Ok(()) => {
                println!(
                    "[QuickSave] F5: {} バイトを {} へ保存しました",
                    bytes.len(),
                    path.display()
                );
            }
            Err(e) => eprintln!("[QuickSave] F5: 保存に失敗しました: {:?}", e),
        }
    }

    /// クイックロード: クイックセーブファイルを読み、`ScriptVm`
    /// 状態を保存時点へ復元する。保存されたプレイヤー配置があり、
    /// その所属セル／ワールドスペースを再構築対象として解決できる
    /// 場合は、位置をまだ適用せず [`LoadRebuildRequest`] を返す
    /// (適用は殻が世界を再構築した後に行う)。配置が無い場合と、
    /// 対象を解決できない場合 (索引にも本体読み側の材料にも無い
    /// 配置) は従来どおり位置だけを現在世界へ適用し、`None` を返す。
    pub fn quick_load(&mut self) -> Option<LoadRebuildRequest> {
        let path = save::quicksave_path();
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("[QuickLoad] F9: {} を読めません: {:?}", path.display(), e);
                return None;
            }
        };
        match save::load_game_with_placement(&bytes, &mut self.vm) {
            Ok((meta, placement)) => {
                println!(
                    "[QuickLoad] F9: 復元しました (プレイヤー名: {}, 現在地: {}, プレイ時間: {})",
                    meta.player_name, meta.location_name, meta.play_time
                );
                let placement = placement?;
                match self.resolve_load_target(&placement) {
                    Some(target) => Some(LoadRebuildRequest { target, placement }),
                    None => {
                        self.apply_player_placement(&placement);
                        None
                    }
                }
            }
            Err(e) => {
                eprintln!("[QuickLoad] F9: 読込に失敗しました: {:?}", e);
                None
            }
        }
    }

    /// 復元配置の所属セル／ワールドスペースを再構築対象として
    /// 解決する。
    ///
    /// 解決は全マスターのセル索引 (`loader::resolve_cell` /
    /// `loader::resolve_worldspace`) で行う。室内セルはセル単体
    /// (近傍込みの `GameTarget::Cell`)、屋外セルは所属ワールド
    /// スペースとグリッド (`GameTarget::World`) が対象になる。
    ///
    /// 優先順位: 配置のワールドスペース欄が非 0 なら、それを直接
    /// 解決するのが第一経路。保存側 (`player_placement`) は屋外で
    /// ライブ追跡から実ワールドスペースと実グリッドを書く一方、
    /// 親セル欄は現在セル (屋外では入口セルのまま古くなり得る)
    /// 由来のため、両者が食い違う場合はワールドスペース欄が
    /// プレイヤーの実所属を表す。グリッドはこの経路では保存値を
    /// 使う (保存側が実グリッドを書いているため)。ワールド
    /// スペース欄が 0 の記録 (室内セーブと、是正前の旧形式) は
    /// 従来どおり親セルを索引で引くフォールバックへ進み、グリッド
    /// は索引側の所属を優先し、無い場合のみ保存値 (u32 のビット
    /// パターンのまま保持された i32) を使う。
    ///
    /// 到達可能性は「索引で引けること」に加えて「セル本体ローダ
    /// (`loader::finder`) が本体を読めること」で判定する。本体読み
    /// 側の材料 (`loader::resolution_for`: ロードオーダー＋全
    /// プラグインのセル走査) は finder と同一のもので、ここで実在を
    /// 確認した対象は殻の再構築 (`find_cells_for_target`) でも読める。
    /// セルは全体空間 FormID で材料側の走査に実在すること、ワールド
    /// スペースは EDID 解決が同じ FormID を返し、セル本体を持つ
    /// コピーが 1 つ以上あることを条件とする。材料を構築できない
    /// 場合と、索引・材料のどちらかで引けない配置は `None`
    /// (従来の位置のみ適用へ倒れる)。旧形式の到達判定 (出自
    /// プラグインが `Fallout3.esm` のレコードだけを対象とする
    /// ゲート) は、セル本体のマルチマスター化 (S19-1 解消) を
    /// 前提条件として解除した。
    pub fn resolve_load_target(&self, placement: &save::PlayerPlacement) -> Option<GameTarget> {
        let res = loader::resolution_for(Path::new(&self.data_dir))?;
        let cell_reachable = |id: FormId| res.cell_by_id(id).is_some();
        let world_reachable = |world: &WorldspaceIndexEntry| {
            res.world_by_edid(&world.edid).map(|w| w.form_id) == Some(world.form_id)
                && !res.world_copies(world.form_id).is_empty()
        };
        let saved_grid = (placement.grid_x as i32, placement.grid_y as i32);
        if placement.worldspace != 0 {
            if let Some(world) =
                loader::resolve_worldspace(&self.master_context, FormId(placement.worldspace))
            {
                if world_reachable(world) {
                    return Some(GameTarget::World(world.edid.clone(), Some(saved_grid)));
                }
            }
        }
        if placement.parent_cell != 0 {
            if let Some(entry) =
                loader::resolve_cell(&self.master_context, FormId(placement.parent_cell))
            {
                match &entry.kind {
                    CellIndexKind::Interior => {
                        if cell_reachable(entry.form_id) {
                            return Some(GameTarget::Cell(entry.edid.clone()));
                        }
                    }
                    CellIndexKind::Exterior { worldspace, grid } => {
                        if let Some(world_id) = worldspace {
                            if let Some(world) =
                                loader::resolve_worldspace(&self.master_context, *world_id)
                            {
                                if cell_reachable(entry.form_id) && world_reachable(world) {
                                    return Some(GameTarget::World(
                                        world.edid.clone(),
                                        grid.or(Some(saved_grid)),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// ロードしたプレイヤー配置をランタイムへ適用する。
    /// 適用は位置のみ (コントローラ位置・出現点・カメラ目位置・
    /// プレイヤーアクター位置で、`action::teleport` のプレイヤー配置と
    /// 同じ面)。配置に回転は含まれないため姿勢角は変更しない
    /// (原典のタイプ 1 読込 `FUN_006d1490` も現在回転を移動関数へ
    /// 渡す)。
    ///
    /// 本メソッドは再構築対象を解決できない場合のフォールバックで
    /// あり、世界の再構築は行わない。保存時と現在セルが異なる配置
    /// でも位置だけが現在セルへ適用される点に注意 (再構築が可能な
    /// 配置は [`Self::quick_load`] が殻へ回すため、通常はここへ
    /// 来ない)。
    pub fn apply_player_placement(&mut self, placement: &save::PlayerPlacement) {
        let feet = glam::Vec3::from_array(placement.position);
        let center = feet
            + glam::Vec3::new(0.0, 0.0, self.player.character_controller.feet_offset());
        self.player.character_controller.position = center;
        self.player.initial_spawn_point = center;
        self.player.player_camera.current_eye = feet + glam::Vec3::new(0.0, 0.0, 60.0);
        if let Some(ref mut player) = self.player.player_actor {
            player.position = feet;
        }
        let current_cell_id = self.current_cell.as_ref().map(|c| c.form_id.0).unwrap_or(0);
        if placement.parent_cell != current_cell_id {
            println!(
                "[QuickLoad] 保存時のセル (0x{:08X}) と現在セル (0x{:08X}) が異なるため、セルは切り替えず位置のみ適用しました",
                placement.parent_cell, current_cell_id
            );
        }
        println!("[QuickLoad] プレイヤー位置を {:?} へ復元しました", placement.position);
    }
}

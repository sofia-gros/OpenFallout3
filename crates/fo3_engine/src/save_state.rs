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

use fo3_esm::{CellIndexKind, FormId};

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

/// セル本体ローダ (`loader::finder`) が開くプラグインのファイル名。
///
/// セル本体の読み込み経路は現在このファイル単独対象 (シーム
/// S19-1) のため、このプラグインを**出自**とするレコードだけが
/// 再構築対象になる。判定が出自 (全体空間 FormID の最上位
/// バイト = 定義プラグインのロードオーダー位置) であって勝ち
/// コピーの所有ではないのは、DLC が上書きするレコード (例:
/// Wasteland の勝ちコピーは Zeta.esm) でも、finder は出自プラグイン
/// 側のコピーを読めるためである (ドア遷移と同じ到達範囲)。
/// 再構築が多マスターへ広がる際は finder 側と同時に本判定を外す。
const CELL_BODY_PLUGIN_FILE: &str = "Fallout3.esm";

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
        save::build_meta(&self.chargen_menu.player_name, cell, elapsed, plugins)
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
            Ok(()) => println!(
                "[QuickSave] F5: {} バイトを {} へ保存しました",
                bytes.len(),
                path.display()
            ),
            Err(e) => eprintln!("[QuickSave] F5: 保存に失敗しました: {:?}", e),
        }
    }

    /// クイックロード: クイックセーブファイルを読み、`ScriptVm`
    /// 状態を保存時点へ復元する。保存されたプレイヤー配置があり、
    /// その所属セル／ワールドスペースを再構築対象として解決できる
    /// 場合は、位置をまだ適用せず [`LoadRebuildRequest`] を返す
    /// (適用は殻が世界を再構築した後に行う)。配置が無い場合と、
    /// 対象を解決できない場合 (所有プラグインがセル本体ローダの
    /// 到達範囲外 = シーム S19-1 等) は従来どおり位置だけを現在
    /// 世界へ適用し、`None` を返す。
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
    /// レコードの出自プラグインがセル本体ローダの到達範囲外の
    /// 場合は `None` (シーム S19-1: セル本体の読み込みは
    /// `Fallout3.esm` 単独対象)。
    pub fn resolve_load_target(&self, placement: &save::PlayerPlacement) -> Option<GameTarget> {
        let order = fo3_esm::LoadOrder::discover(Path::new(&self.data_dir)).ok()?;
        // 到達可能性は出自で判定する (定数のドキュメント参照)。
        let reachable = |id: FormId| {
            let origin = (id.0 >> 24) as usize;
            loader::plugin_file_of(&order, origin) == Some(CELL_BODY_PLUGIN_FILE)
        };
        let saved_grid = (placement.grid_x as i32, placement.grid_y as i32);
        if placement.worldspace != 0 {
            if let Some(world) =
                loader::resolve_worldspace(&self.master_context, FormId(placement.worldspace))
            {
                if reachable(world.form_id) {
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
                        if reachable(entry.form_id) {
                            return Some(GameTarget::Cell(entry.edid.clone()));
                        }
                    }
                    CellIndexKind::Exterior { worldspace, grid } => {
                        if let Some(world_id) = worldspace {
                            if let Some(world) =
                                loader::resolve_worldspace(&self.master_context, *world_id)
                            {
                                if reachable(world.form_id) {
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

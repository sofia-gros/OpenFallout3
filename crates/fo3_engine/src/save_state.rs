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
//! 往復する面と未接続の面 (シーム) は [`crate::save`] の冒頭参照。

use std::path::Path;
use std::time::Duration;

use crate::save;
use crate::GameState;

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
    /// 親セルは現在セルの formID (実在)、グリッドは現在セルの XCLC
    /// (実在。屋内セルでは XCLC が無いため 0 で、原典でもグリッドは
    /// 屋外でのみ意味を持つ)。ワールドスペースの formID はランタイムの
    /// どこにも保持されていないため 0 (シーム: 屋内セルでは原典でも
    /// 0 になるが、屋外でも現在は追跡の接続が無く 0 固定)。
    pub fn player_placement(&self) -> save::PlayerPlacement {
        let feet = self.player.character_controller.feet_position();
        let (parent_cell, grid_x, grid_y) = match self.current_cell.as_ref() {
            Some(cell) => {
                // XCLC は i32 (負のグリッド座標あり)。u32 へはビット
                // パターンを保ったまま移す。
                let (gx, gy) = cell.grid.unwrap_or((0, 0));
                (cell.form_id.0, gx as u32, gy as u32)
            }
            None => (0, 0, 0),
        };
        save::PlayerPlacement {
            position: [feet.x, feet.y, feet.z],
            parent_cell,
            worldspace: 0,
            grid_x,
            grid_y,
        }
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
    /// 状態を保存時点へ復元し、保存されたプレイヤー配置があれば
    /// 位置を適用する (適用範囲は [`Self::apply_player_placement`])。
    /// セル不一致の判定には `current_cell` フィールドを使う。
    pub fn quick_load(&mut self) {
        let path = save::quicksave_path();
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("[QuickLoad] F9: {} を読めません: {:?}", path.display(), e);
                return;
            }
        };
        match save::load_game_with_placement(&bytes, &mut self.vm) {
            Ok((meta, placement)) => {
                println!(
                    "[QuickLoad] F9: 復元しました (プレイヤー名: {}, 現在地: {}, プレイ時間: {})",
                    meta.player_name, meta.location_name, meta.play_time
                );
                if let Some(placement) = placement {
                    self.apply_player_placement(&placement);
                }
            }
            Err(e) => eprintln!("[QuickLoad] F9: 読込に失敗しました: {:?}", e),
        }
    }

    /// ロードしたプレイヤー配置をランタイムへ適用する。
    /// 適用は位置のみ (コントローラ位置・出現点・カメラ目位置・
    /// プレイヤーアクター位置で、`action::teleport` のプレイヤー配置と
    /// 同じ面)。配置に回転は含まれないため姿勢角は変更しない。
    /// シーム: セルの切り替えは行わない。保存時と現在セルが異なる
    /// 場合でもセルはロードし直さず、位置だけを現在セルへ適用する
    /// (セル遷移経路はドア (XTEL) 単位で組み立てられており、formID
    /// だけからの流用先が無いため)。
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

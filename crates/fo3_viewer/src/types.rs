//! ビューアー (殻) 側の共有データ構造およびユーティリティ関数。
//!
//! ロード対象の指定 (`ViewerTarget`) とデータ解決用の純粋関数は、
//! Step 8 S8-5 で loader 群と一緒に `fo3_engine::types` へ移送した。
//! 本モジュールには提示系 (カメラモード・ウィンドウタイトル・操作
//! ガイド) のみが残る。
//!
//! 参照元: Gamebryo 2.6 キャラクタパーツ合成, `references/openmw/components/esm4/loadlvli.cpp`

use fo3_engine::types::ViewerTarget;
use winit::window::Window;

/// カメラの動作モード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraMode {
    /// Fallout 3 実機標準プレイヤーカメラ (1人称 / 3人称 / 物理KCC / しゃがみ等)
    Standard,
    /// デバッグ用フリーオービットカメラ (F12 で切替、全体俯瞰・回転周回)
    FreeOrbit,
}

/// ウィンドウタイトルを設定する。
pub fn update_window_title(window: &Window, target: &ViewerTarget) {
    let title = match target {
        ViewerTarget::Mesh(path) => format!("OpenFallout3 - Mesh: {}", path),
        ViewerTarget::Cell(edid) => format!("OpenFallout3 - Cell: {}", edid),
        ViewerTarget::World(edid, _) => format!("OpenFallout3 - World: {}", edid),
        ViewerTarget::WorldGrids(edid, _) => format!("OpenFallout3 - World Streaming: {}", edid),
        ViewerTarget::Anim { nif_path, kf_path } => {
            format!("OpenFallout3 - Anim: {} + {}", nif_path, kf_path)
        }
        ViewerTarget::Actor {
            outfit_or_naked,
            kf_path,
        } => {
            format!("OpenFallout3 - Actor: {} + {}", outfit_or_naked, kf_path)
        }
        ViewerTarget::NewGame { .. } => "OpenFallout3 - New Game (CG00: Vault 101)".to_string(),
    };
    window.set_title(&title);
}

/// 操作ガイドを標準出力に表示する。
pub fn print_controls_guide() {
    let guide = crate::input::InputManager::new().get_guide_text();
    println!("{}", guide);
}

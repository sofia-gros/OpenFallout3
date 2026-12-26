//! # fo3_game
//!
//! OpenFallout3 のゲーム実行バイナリ (winit + wgpu)。
//!
//! ゲーム実行状態の中核は `fo3_engine` (`GameState`) が担い、本クレートは
//! ゲーム自身の入り口 (CLI・イベントループ) と提示部 (ウィンドウ・入力
//! 取得・描画・HUD・Bink・音声出力) を担う。旧 `fo3_viewer` は Phase 3
//! Step 8 S8-8 で本クレートへ置き換えて削除した (オーナー決定:
//! 最終形に viewer は残さない)。

mod action;
mod app;
pub mod audio;
mod bink_player;
mod book_model;
mod book_presenter;
mod boot;
mod face_presenter;
mod racesex_presenter;
mod chargen_menu;
mod chargen_presenter;
mod container_input;
mod control_text;
mod container_presenter;
mod dialog_presenter;
mod hud_message_state;
mod hud_meters;
mod hud_presenter;
mod menu_presenter;
mod message_presenter;
mod pause_menu;
mod pause_presenter;
mod terminal_presenter;
mod tile_assets;
mod gamepad;
mod hud;
pub mod input;
mod input_state;
mod load_screen_data;
mod loading_presenter;
mod lockpick_presenter;
mod main_menu_presenter;
mod pipboy;
mod pipboy_presenter;
mod vats_input;
mod vats_presenter;
mod pipboy_render;
mod pipboy_wiring;
mod platform;
#[cfg(test)]
mod boot_tests;
#[cfg(test)]
mod shell_e2e_tests;
#[cfg(test)]
mod chargen_presenter_tests;
#[cfg(test)]
mod racesex_presenter_tests;
#[cfg(test)]
mod container_presenter_tests;
#[cfg(test)]
mod pause_menu_tests;
#[cfg(test)]
mod pipboy_presenter_tests;
#[cfg(test)]
mod pipboy_presenter_e2e_tests;
#[cfg(test)]
mod dialog_presenter_tests;
#[cfg(test)]
mod terminal_lockpick_presenter_tests;
#[cfg(test)]
mod test_data_paths;
#[cfg(test)]
mod rendered_menu_tests;
#[cfg(test)]
mod cg00_fpview_probe;
#[cfg(test)]
mod hud_presenter_tests;
#[cfg(test)]
mod text_scale_tests;
#[cfg(test)]
mod vats_presenter_tests;
#[cfg(test)]
mod playercam_probe;
#[cfg(test)]
mod streaming_tests;
#[cfg(test)]
mod streaming_bench;
mod tee_log;
mod types;
mod ui;
mod window_input;

use std::env;

use crate::app::GameApp;
use fo3_engine::types::GameTarget;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ログの二重化 (コンソール + fo3_game.log) は最初の出力より前に設置する。
    // ガードは main の終了まで保持し、Drop で末尾出力の排出を保証する。
    let _tee_log_guard = tee_log::install();
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        println!("使用法:");
        println!("  - メインメニュー起動: cargo run -p fo3_game -- menu <DataDir>");
        println!("  - 実機ニューゲーム: cargo run -p fo3_game -- newgame <DataDir>");
        println!("  - メッシュ単体表示: cargo run -p fo3_game -- <DataDir> <RelativeNifPath>");
        println!("  - セル一括表示:     cargo run -p fo3_game -- cell <DataDir> <CellEDID>");
        println!("  - ワールド表示:     cargo run -p fo3_game -- world <DataDir> <WorldEDID> [GridX] [GridY]");
        println!("  - アニメーション:   cargo run -p fo3_game -- anim <DataDir> <RelativeNifPath> <RelativeKfPath>");
        println!("例:");
        println!("  cargo run -p fo3_game -- newgame \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\"");
        println!("  cargo run -p fo3_game -- \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"meshes\\weapons\\1handpistol\\10mmpistol.nif\"");
        println!("  cargo run -p fo3_game -- cell \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"Vault101a\"");
        println!("  cargo run -p fo3_game -- cell \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"Springvale\"");
        println!("  cargo run -p fo3_game -- world \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"MegatonWorld\"");
        println!("  cargo run -p fo3_game -- world \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"DCWorld01\"");
        println!("  cargo run -p fo3_game -- world \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"Wasteland\" -1 2");
        println!("  cargo run -p fo3_game -- anim \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"meshes\\characters\\_male\\upperbody.nif\" \"meshes\\characters\\_male\\idleanims\\ttnpchappysubtlelistena.kf\"");
        return Ok(());
    }

    let (data_dir, target, show_main_menu) = if args[1] == "menu" {
        // メインメニュー起動: スプラッシュ → メインメニュー →
        // (ニューゲーム選択時は newgame と同一ターゲット)。
        (
            args[2].clone(),
            GameTarget::NewGame {
                intro_movie: Some("Video/Fallout INTRO Vsk.bik".to_string()),
                start_quest: 0x0001F388,
                start_stage: 0,
            },
            true,
        )
    } else if args[1] == "newgame" {
        (
            args[2].clone(),
            GameTarget::NewGame {
                intro_movie: Some("Video/Fallout INTRO Vsk.bik".to_string()),
                start_quest: 0x0001F388,
                start_stage: 0,
            },
            false,
        )
    } else if args[1] == "cell" {
        if args.len() < 4 {
            eprintln!("エラー: セル表示モードには <DataDir> と <CellEDID> が必要です。");
            return Ok(());
        }
        (args[2].clone(), GameTarget::Cell(args[3].clone()), false)
    } else if args[1] == "world" {
        if args.len() < 4 {
            eprintln!("エラー: ワールド表示モードには <DataDir> と <WorldEDID> [GridX] [GridY] が必要です。");
            return Ok(());
        }
        let grid = if args.len() >= 6 {
            let gx = args[4].parse::<i32>().unwrap_or(0);
            let gy = args[5].parse::<i32>().unwrap_or(0);
            Some((gx, gy))
        } else {
            None
        };
        (args[2].clone(), GameTarget::World(args[3].clone(), grid), false)
    } else if args[1] == "anim" {
        // anim <DataDir> <NifPath> <KfPath>
        if args.len() < 5 {
            eprintln!("エラー: アニメーションモードには <DataDir> <NifPath> <KfPath> が必要です。");
            eprintln!("例: cargo run -p fo3_game -- anim \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"meshes\\characters\\_male\\upperbody.nif\" \"meshes\\characters\\_male\\idleanims\\ttnpchappysubtlelistena.kf\"");
            return Ok(());
        }
        (
            args[2].clone(),
            GameTarget::Anim {
                nif_path: args[3].clone(),
                kf_path: args[4].clone(),
            },
            false,
        )
    } else if args[1] == "actor" {
        // actor <DataDir> [naked | outfit_path] <KfPath>
        if args.len() < 5 {
            eprintln!(
                "エラー: アクターモードには <DataDir> [naked | outfit_path] <KfPath> が必要です。"
            );
            eprintln!("例 (素体): cargo run -p fo3_game -- actor \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" naked \"meshes\\characters\\_male\\idleanims\\ttnpchappysubtlelistena.kf\"");
            eprintln!("例 (防具): cargo run -p fo3_game -- actor \"A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data\" \"meshes\\armor\\wastelandclothing01\\outfitm.nif\" \"meshes\\characters\\_male\\idleanims\\ttnpchappysubtlelistena.kf\"");
            return Ok(());
        }
        (
            args[2].clone(),
            GameTarget::Actor {
                outfit_or_naked: args[3].clone(),
                kf_path: args[4].clone(),
            },
            false,
        )
    } else {
        (args[1].clone(), GameTarget::Mesh(args[2].clone()), false)
    };

    let app = GameApp {
        data_dir,
        target,
        state: None,
        loading_window: None,
        preload_receiver: None,
        cursor_captured: false,
        show_main_menu,
        boot: None,
        boot_receiver: None,
        boot_masters: None,
    };

    // イベントループの生成と実行はプラットフォーム境界 (Step 11) が担う。
    platform::run(app)
}

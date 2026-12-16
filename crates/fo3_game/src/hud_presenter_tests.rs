//! HUD 提示器の実データ検証 (S-HUD-1)。
//!
//! 出荷 BSA (Misc / Textures) から hud_main_menu.xml を読み、
//! 本番の提示器 (`HudPresenter::render`) へ:
//! - 中核から届いたコーナー通知が表示リストへ取り込まれること
//! - インタラクト対象を捉えたフレームではレティクル画像が
//!   テンプレートの user1 (filled) へ切り替わり、対象が無ければ
//!   user0 へ戻ること
//! を固定する。実データが無い環境では graceful skip する。

use fo3_engine::hud_state::{HudNotification, PlayerVitals};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::hud_presenter::{HudFrame, HudPresenter};

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

fn load_vfs() -> Option<VfsManager> {
    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

fn vitals() -> PlayerVitals {
    PlayerVitals {
        hp_current: 50.0,
        hp_max: 100.0,
        ap_current: 20.0,
        ap_max: 40.0,
        limb_condition: [100.0; 7],
    }
}

#[test]
fn presenter_ingests_notifications_and_switches_reticle_variant() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut presenter = HudPresenter::new();
    let mut batch = TextBatch::default();
    let notif = HudNotification {
        text: "[Quest Started] Test Quest".to_string(),
        icon: None,
        enqueued_frame: 1,
    };

    // 対象を捉えたフレーム: 通知が取り込まれ、レティクルは filled。
    let frame = HudFrame {
        crosshair_visible: true,
        subtitles: &[],
        new_notifications: &[notif],
        vitals: vitals(),
        interact_focused: true,
    };
    assert!(presenter.render(&frame, &mut batch, &mut vfs, 1280.0, 720.0));
    let texts: Vec<&str> = presenter
        .active_messages()
        .iter()
        .map(|m| m.text.as_str())
        .collect();
    assert_eq!(texts, ["[Quest Started] Test Quest"], "通知が表示リストへ届く");
    assert!(
        presenter.reticle_filename().ends_with("glow_crosshair_filled.dds"),
        "対象ありでは user1 (filled): {}",
        presenter.reticle_filename()
    );
    assert!(!batch.vertices.is_empty(), "HUD の描画項目がバッチへ出る");

    // 対象が外れたフレーム: レティクルは user0 へ戻る。
    let frame = HudFrame {
        crosshair_visible: true,
        subtitles: &[],
        new_notifications: &[],
        vitals: vitals(),
        interact_focused: false,
    };
    assert!(presenter.render(&frame, &mut batch, &mut vfs, 1280.0, 720.0));
    assert!(
        presenter.reticle_filename().ends_with("glow_crosshair.dds")
            && !presenter
                .reticle_filename()
                .ends_with("glow_crosshair_filled.dds"),
        "対象なしでは user0: {}",
        presenter.reticle_filename()
    );
}

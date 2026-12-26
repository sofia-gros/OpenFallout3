//! HUD 提示器の実データ検証 (S-HUD-1)。
//!
//! 出荷 BSA (Misc / Textures) から hud_main_menu.xml を読み、
//! 本番の提示器 (`HudPresenter::render`) へ:
//! - 中核から届いたコーナー通知が表示リストへ取り込まれること
//! - インタラクト対象を捉えたフレームではレティクル画像が
//!   テンプレートの user1 (filled) へ切り替わり、対象が無ければ
//!   user0 へ戻ること
//! を固定する。実データが無い環境では graceful skip する。

use fo3_engine::hud_state::{
    CompassMark, CompassMarkKind, HudCompass, HudEnemyHealth, HudInfoPrompt, HudNotification,
    HudSneak, PlayerVitals,
};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::hud_presenter::{HudFrame, HudPresenter};

fn load_vfs() -> Option<VfsManager> {
    let data_dir = crate::test_data_paths::data_dir();
    let misc = format!("{data_dir}/Fallout - Misc.bsa");
    let textures = format!("{data_dir}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

/// 分岐群の空供給値 (既存テスト用)。分岐そのものの検証は
/// hud_branches_presenter が担う。
fn empty_compass() -> HudCompass {
    HudCompass {
        heading_deg: 0.0,
        marks: Vec::new(),
    }
}

fn still_sneak() -> HudSneak {
    HudSneak {
        sneaking: false,
        level: 0.0,
    }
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
    let compass = empty_compass();
    let sneak = still_sneak();
    let frame = HudFrame {
        crosshair_visible: true,
        subtitles_visible: true,
        notifications_visible: true,
        meters_visible: true,
        subtitles: &[],
        new_notifications: &[notif],
        vitals: vitals(),
        interact_focused: true,
        compass: &compass,
        info: None,
        enemy_health: None,
        sneak: &sneak,
        branches_visible: true,
        activate_key_label: "E",
        weapon: None,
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
    let compass = empty_compass();
    let sneak = still_sneak();
    let frame = HudFrame {
        crosshair_visible: true,
        subtitles_visible: true,
        notifications_visible: true,
        meters_visible: true,
        subtitles: &[],
        new_notifications: &[],
        vitals: vitals(),
        interact_focused: false,
        compass: &compass,
        info: None,
        enemy_health: None,
        sneak: &sneak,
        branches_visible: true,
        activate_key_label: "E",
        weapon: None,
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

/// 分岐の出し分け (HUD ゲート) の実データ検証。
///
/// 自由ゲームプレイ相当のフレームではメーター分岐
/// (left_bracket / right_bracket / meter / MeterBackground) と
/// 通知分岐 (message_bracket / justify_left_text) が描画リストへ
/// 入り、メニュー表示中・キャラメイク中・操作無効中に相当する
/// ゲート条件 (呼び出し側が hud::hud_chrome_visible 等で算出) では
/// どちらも描画リストへ入らないことを固定する。字幕はゲートが
/// 開いている間だけ justify_center_text が出る。
#[test]
fn presenter_gates_meters_notifications_and_subtitles() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut presenter = HudPresenter::new();
    let notif = HudNotification {
        text: "[Quest Started] Gating Quest".to_string(),
        icon: None,
        enqueued_frame: 1,
    };
    let subtitle = vec!["A line of dialogue.".to_string()];

    // 自由ゲームプレイ: 全分岐が描画リストへ入る。
    let mut batch = TextBatch::default();
    let compass = empty_compass();
    let sneak = still_sneak();
    let frame = HudFrame {
        crosshair_visible: true,
        subtitles_visible: true,
        notifications_visible: true,
        meters_visible: true,
        subtitles: &subtitle,
        new_notifications: &[notif],
        vitals: vitals(),
        interact_focused: false,
        compass: &compass,
        info: None,
        enemy_health: None,
        sneak: &sneak,
        branches_visible: true,
        activate_key_label: "E",
        weapon: None,
    };
    assert!(presenter.render(&frame, &mut batch, &mut vfs, 1280.0, 720.0));
    let tiles = presenter.last_draw_tiles();
    // 通知のブラケットは取り込み直後のフレームではフェードイン前
    // (alpha 0) で出ないため、通知の項目としては本文
    // (justify_left_text) で判定する。
    for expected in [
        "left_bracket",
        "right_bracket",
        "meter",
        "MeterBackground",
        "justify_left_text",
        "justify_center_text",
        "reticle_center",
    ] {
        assert!(
            tiles.iter().any(|t| t == expected),
            "自由プレイでは {expected} が描かれる: {tiles:?}"
        );
    }

    // ゲート閉 (メニュー表示中 / キャラメイク中 / 操作無効中):
    // 通知は表示状態に残っていても描画リストへは入らない。
    let mut batch = TextBatch::default();
    let compass = empty_compass();
    let sneak = still_sneak();
    let frame = HudFrame {
        crosshair_visible: false,
        subtitles_visible: false,
        notifications_visible: false,
        meters_visible: false,
        subtitles: &subtitle,
        new_notifications: &[],
        vitals: vitals(),
        interact_focused: false,
        compass: &compass,
        info: None,
        enemy_health: None,
        sneak: &sneak,
        branches_visible: false,
        activate_key_label: "E",
        weapon: None,
    };
    assert!(presenter.render(&frame, &mut batch, &mut vfs, 1280.0, 720.0));
    assert!(
        !presenter.active_messages().is_empty(),
        "通知の状態自体は保持される (隠すのは描画だけ)"
    );
    let tiles = presenter.last_draw_tiles();
    for forbidden in [
        "left_bracket",
        "right_bracket",
        "meter",
        "MeterBackground",
        "message_bracket",
        "message_icon",
        "justify_left_text",
        "justify_center_text",
        "reticle_center",
    ] {
        assert!(
            !tiles.iter().any(|t| t == forbidden),
            "ゲート閉では {forbidden} は描かれない: {tiles:?}"
        );
    }

    // 出生シーン相当の非対称: 字幕だけ開くフレームでは字幕は出て、
    // メーター/通知は出ない。
    let mut batch = TextBatch::default();
    let compass = empty_compass();
    let sneak = still_sneak();
    let frame = HudFrame {
        crosshair_visible: false,
        subtitles_visible: true,
        notifications_visible: false,
        meters_visible: false,
        subtitles: &subtitle,
        new_notifications: &[],
        vitals: vitals(),
        interact_focused: false,
        compass: &compass,
        info: None,
        enemy_health: None,
        sneak: &sneak,
        branches_visible: false,
        activate_key_label: "E",
        weapon: None,
    };
    assert!(presenter.render(&frame, &mut batch, &mut vfs, 1280.0, 720.0));
    let tiles = presenter.last_draw_tiles();
    assert!(
        tiles.iter().any(|t| t == "justify_center_text"),
        "字幕ゲートが開けば字幕は描かれる: {tiles:?}"
    );
    assert!(
        !tiles.iter().any(|t| t == "meter" || t == "message_bracket"),
        "メーター/通知は閉じたまま: {tiles:?}"
    );
}

/// 分岐群 (S-HUD-1 (b)(d)(e)(m)): Compass / Info / EnemyHealth /
/// SneakMeter が出荷テンプレートから実体化され、供給値で描かれる。
/// ゲート閉では分岐のタイルが描画リストへ入らない。
#[test]
fn branches_render_from_shipped_templates() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut presenter = HudPresenter::new();
    let mut batch = TextBatch::default();

    let compass = HudCompass {
        heading_deg: 0.0,
        marks: vec![
            CompassMark {
                heading_px: 0.0,
                distance: 1000.0,
                kind: CompassMarkKind::MapMarker,
            },
            CompassMark {
                heading_px: 256.0,
                distance: 500.0,
                kind: CompassMarkKind::Npc,
            },
            // 窓外 (帯の端) のアイコンは clips 等価で描かれない。
            CompassMark {
                heading_px: -500.0,
                distance: 300.0,
                kind: CompassMarkKind::MapMarker,
            },
        ],
    };
    let info = HudInfoPrompt {
        label: "Open Test Door".to_string(),
        is_locked: false,
    };
    let enemy = HudEnemyHealth {
        name: "Radroach".to_string(),
        fraction: 0.3,
    };
    let sneak = HudSneak {
        sneaking: true,
        level: 0.0,
    };
    let frame = HudFrame {
        crosshair_visible: true,
        subtitles_visible: true,
        notifications_visible: true,
        meters_visible: true,
        subtitles: &[],
        new_notifications: &[],
        vitals: vitals(),
        interact_focused: true,
        compass: &compass,
        info: Some(&info),
        enemy_health: Some(&enemy),
        sneak: &sneak,
        branches_visible: true,
        activate_key_label: "E",
        weapon: None,
    };
    assert!(presenter.render(&frame, &mut batch, &mut vfs, 1280.0, 720.0));
    let tiles = presenter.last_draw_tiles();
    for expected in [
        "compass_window",
        "compass_icon",
        "compass_npc_icon",
        "button_text",
        "PCShortcutLabel",
        "enemy_health_bracket",
        "sneak_nif",
    ] {
        assert!(
            tiles.iter().any(|t| t == expected),
            "分岐タイル {expected} が描かれる: {tiles:?}"
        );
    }
    // sneak_bracket は出荷 InterfaceShared.tai にキーが無い
    // (実測: glow_stealth_metre_seperator.dds は tai 未収載で
    // 単体 DDS としてのみ存在)。現行のタイル描画器は tai
    // 引き失敗で画像を落とすため描かれない — 描画器側の
    // フォールバック欠落として SEAMS.md S-HUD-1 (e) に分離。
    assert!(
        !tiles.iter().any(|t| t == "sneak_bracket"),
        "sneak_bracket は tai 欠落のため現状描かれない: {tiles:?}"
    );
    // 窓外アイコンは 1 件だけ落ちる (マーカー 2 件中 1 件が描画)。
    let marker_icons = tiles.iter().filter(|t| *t == "compass_icon").count();
    assert_eq!(marker_icons, 1, "窓内マーカーのみ描画: {tiles:?}");

    // ゲート閉: 分岐タイルは全て描画リストから消える。
    let mut batch = TextBatch::default();
    let frame = HudFrame {
        branches_visible: false,
        ..frame
    };
    assert!(presenter.render(&frame, &mut batch, &mut vfs, 1280.0, 720.0));
    let tiles = presenter.last_draw_tiles();
    for forbidden in [
        "compass_window",
        "compass_icon",
        "compass_npc_icon",
        "button_text",
        "PCShortcutLabel",
        "enemy_health_bracket",
        "sneak_bracket",
        "sneak_nif",
    ] {
        assert!(
            !tiles.iter().any(|t| t == forbidden),
            "ゲート閉で {forbidden} は描かれない: {tiles:?}"
        );
    }
}

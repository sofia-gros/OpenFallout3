//! 殻 (fo3_game) の実経路を丸ごと駆動するヘッドレス E2E ハーネス。
//!
//! 背景: CG01 プレイペンゲートの実機ブロッカー (2026-12-17) は
//! 殻の E 入力ゲートにあった発明条件が原因で、エンジン側の
//! ドライブリグ (直接 API 呼び出し) では検出できなかった。
//! 本ハーネスはリグではなく **本番の殻そのもの** を駆動する:
//!
//! - 実ウィンドウ (Xvfb) + 実 GPU (SwiftShader Vulkan) の上で
//!   `GameApp` の `PlatformApp` 実装をそのまま呼ぶ。
//! - 起動 UI (`BootUi`) の段階機械 (スプラッシュ →
//!   メインメニュー) を本物の `about_to_wait` / `window_event`
//!   経路で進め、ニューゲームの決定は X11 XTEST の実キー
//!   イベントとして実ウィンドウへ注入する (モジュール
//!   `xinput`。winit の `KeyEvent` は外部構築できないため)。
//! - セッション構築後は `GameSession::update` (本番の毎フレーム
//!   更新) を回し、移動・作動・会話・キャラメイクの入力も全て
//!   XTEST の実入力として本番の入力振り分け (`window_input`)
//!   経由で入れる。エンジンへの直接呼び出しは状態の
//!   **観測** のみに使う。
//!
//! 描画 (`RedrawRequested` の render) はソフトウェア
//! ラスタライズの都合で間引く (既定 30 回に 1 回。全部
//! 捨てると wgpu のステージングが滞留して RSS が増える
//! ため、定期的に実描画へ通してキューを排出する)。
//! ゲームロジックの経路は一切省略しない。
//!
//! 実行条件: 実データ (Data ディレクトリ) と X  display
//! (Xvfb) が必要。無い環境では読み飛ばす。winit の X11
//! バックエンドが要る `libxkbcommon-x11.so` は VM に無い
//! ため、抽出済みライブラリのある
//! `~/workspace/openfallout3/shell-e2e-libs/usr/lib/x86_64-linux-gnu`
//! を `LD_LIBRARY_PATH` に入れて実行する (SHELL-E2E-REPORT
//! §3 の実行レシピ参照)。環境変数:
//! - `SHELL_E2E_DATA`: Data ディレクトリ (既定は
//!   `~/workspace/openfallout3/shell-e2e-data`)
//! - `SHELL_E2E_UNTIL`: `cg00` / `cg01` / `cg02` (既定 cg02)
//! - `SHELL_E2E_BUDGET_SECS`: 全体の壁時計上限 (既定 1800)
//! - `SHELL_E2E_RACESEX`: RaceSex の完走方式 (`keys` = キー
//!   ボードのみ (既定)、`click` = マウスクリックのみ)。両方式
//!   とも全リストツアーで巡回する (`racesex_tour`)。
//! - `SHELL_E2E_WINDOW_H`: テスト窓の高さの下限 (クリック
//!   検証用。RaceSex のボタン矩形が収まる 1024 を使う)。

mod brain;
mod driver;
mod racesex_tour;
mod xinput;

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::platform::{PlatformApp, PlatformBackend};

use driver::Driver;

/// テスト用のデータディレクトリ。
fn data_dir() -> String {
    std::env::var("SHELL_E2E_DATA")
        .unwrap_or_else(|_| "/home/hatch/workspace/openfallout3/shell-e2e-data".to_string())
}

/// ハーネスが実行可能か (実データ + X display)。
fn available() -> bool {
    std::env::var("DISPLAY").is_ok()
        && Path::new(&data_dir()).join("Fallout3.esm").exists()
        && Path::new(&data_dir()).join("Fallout - Meshes.bsa").exists()
}

/// 本番 `WinitPlatform` と同じ橋渡しをするテスト用バックエンド。
/// ウィンドウ生成と終了は実イベントループへ委ねる。
struct TestPlatform<'a> {
    event_loop: &'a ActiveEventLoop,
}

impl PlatformBackend for TestPlatform<'_> {
    fn create_window(&mut self, title: &str, width: u32, height: u32) -> Arc<Window> {
        // テスト専用の窓高さ上書き (`SHELL_E2E_WINDOW_H`)。
        // RaceSexMenu のタイル座標空間は出荷 XML の絶対座標
        // (背景 y=550 + ボタン相対 y=340 → 890) で、本番窓
        // (1280×720) では Back / Next ボタンが窓外に描かれて
        // ポインタが届かない (提示側の欠陥として報告済み)。
        // クリック経路そのものの検証では、座標空間の全域が
        // 収まる窓高さで実入力を届ける必要があるため、要求
        // 高さより小さくはしない形で上書きできるようにする。
        let height = std::env::var("SHELL_E2E_WINDOW_H")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|&h| h > height)
            .unwrap_or(height);
        let attributes = Window::default_attributes()
            .with_title(title)
            .with_inner_size(winit::dpi::PhysicalSize::new(width, height));
        Arc::new(self.event_loop.create_window(attributes).unwrap())
    }

    fn exit(&mut self) {
        self.event_loop.exit();
    }

    fn poll_gamepad(&mut self) -> Option<fo3_ui::gamepad::XInputStateRaw> {
        crate::gamepad::poll()
    }
}

/// 実イベントループからドライバへ橋渡しするランナー。
/// `RedrawRequested` は既定で 30 回に 1 回だけ実描画へ通し、
/// 残りは数えて捨てる。理由: 全て捨てると wgpu の
/// `write_buffer` ステージングが提出先を失って滞留し、RSS が
/// 増え続ける (run5 で実測 ~55 MiB/s、実描画ありの run6 では
/// ~1.0 GiB で平坦 = ハーネス側の人工物で製品の欠陥ではない)。
/// 全て通すと描画律速で更新頻度が落ち、台詞進行などの
/// フレーム数依存の進みが遅くなる。間引きが両立点。
/// 環境変数 `SHELL_E2E_RENDER_EVERY` で変更可 (0 = 全て捨てる、
/// 1 = 全て通す)。
struct TestRunner {
    driver: Driver,
    redraws_seen: u64,
    render_every: u64,
}

impl ApplicationHandler for TestRunner {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.driver.app.resumed(&mut TestPlatform { event_loop });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::RedrawRequested) {
            self.redraws_seen += 1;
            if self.render_every == 0 || !self.redraws_seen.is_multiple_of(self.render_every) {
                return;
            }
        }
        self.driver
            .app
            .window_event(&mut TestPlatform { event_loop }, event);
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        self.driver
            .app
            .device_event(&mut TestPlatform { event_loop }, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let mut platform = TestPlatform { event_loop };
        self.driver.app.about_to_wait(&mut platform);
        self.driver.step(&mut platform);
        if self.driver.finished {
            platform.exit();
        }
    }
}

/// 起動 → メインメニュー → ニューゲーム → CG00 → CG01 → CG02 を
/// 殻の実経路だけで通す。節目ごとの到達を検証する。
#[test]
fn shell_boot_to_cg02() {
    if !available() {
        eprintln!("実データまたは DISPLAY が無いため読み飛ばし");
        return;
    }
    // ソフトウェア Vulkan を優先させる (実 GPU の無い VM 用)。
    if std::env::var("VK_ICD_FILENAMES").is_err() {
        std::env::set_var(
            "VK_ICD_FILENAMES",
            "/opt/meta-chromium/vk_swiftshader_icd.json",
        );
    }
    let until = std::env::var("SHELL_E2E_UNTIL").unwrap_or_else(|_| "cg02".to_string());
    let budget_secs: f32 = std::env::var("SHELL_E2E_BUDGET_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1800.0);

    let driver = Driver::new(data_dir(), until.clone(), budget_secs);
    let mut runner = TestRunner {
        driver,
        redraws_seen: 0,
        render_every: std::env::var("SHELL_E2E_RENDER_EVERY")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30),
    };
    // テストスレッド (メインスレッド以外) でもイベントループを
    // 作れるよう X11 の any_thread を有効化する。
    #[cfg(unix)]
    use winit::platform::x11::EventLoopBuilderExtX11;
    #[cfg(windows)]
    use winit::platform::windows::EventLoopBuilderExtWindows;
    let mut builder = EventLoop::builder();
    builder.with_any_thread(true);
    let event_loop = builder.build().expect("イベントループ生成");
    let started = Instant::now();
    event_loop
        .run_app(&mut runner)
        .expect("イベントループ実行");

    let outcome = &runner.driver.outcome;
    println!(
        "[SHELL-E2E] 終了 (壁時計 {:.1} 秒、再描画の観測 {} 回)",
        started.elapsed().as_secs_f32(),
        runner.redraws_seen
    );
    for line in &outcome.log {
        println!("[SHELL-E2E] {line}");
    }
    assert!(
        outcome.boot_menu_reached,
        "メインメニューへ到達すること"
    );
    assert!(outcome.session_built, "セッションが構築されること");
    assert!(outcome.cg00_done, "CG00 (出産) が完了すること");
    if until == "cg01" || until == "cg02" {
        assert!(outcome.cg01_done, "CG01 (プレイペン) が完了すること");
    }
    if until == "cg02" {
        assert!(outcome.cg02_done, "CG02 (誕生日) が完了すること");
    }
    assert!(
        outcome.stall.is_none(),
        "停滞で終わらないこと: {:?}",
        outcome.stall
    );
}

//! # プラットフォームバックエンド境界 (Phase 3 Step 11)
//!
//! ゲームの殻が OS / ウィンドウシステムへ要求する操作の境界。
//! 従来は `main` が winit の `EventLoop` を直接生成し、`GameApp`
//! 自身が winit の `ApplicationHandler` を実装して、コールバック
//! 引数の `ActiveEventLoop` からウィンドウ生成と終了を行っていた。
//! 本モジュールの 2 トレイトを挟むことで、アプリ側の処理
//! (`app::handler` のイベントディスパッチ、入力スナップショット
//! 構築) はプラットフォーム非依存の形になり、現行の winit
//! デスクトップ実装は後段の橋渡し (`WinitRunner` /
//! `WinitPlatform`) だけが担う。
//!
//! ## トレイトに含めた操作の選定
//!
//! 殻が現行で実際にプラットフォームへ行う操作を全て含める:
//!
//! - **ウィンドウ生成とイベントポンプ**: `PlatformBackend::
//!   create_window` / `exit` と、プラットフォームがアプリを呼ぶ
//!   受け口 `PlatformApp` の 4 コールバック (起動継続・
//!   ウィンドウイベント・デバイスイベント・待機前)。イベント
//!   ポンプそのものは実装側 (`run` が生成する winit
//!   `EventLoop`) が所有する。
//! - **入力スナップショット生成**: キーボード／マウスは
//!   `window_event` のイベントとして届き、アプリ側が保持状態
//!   (`InputState` / `InputManager`) へ畳んで毎フレーム
//!   `PlayerInput` スナップショットにする (従来どおり)。
//!   ゲームパッドだけはイベントではなくポーリングのため、
//!   `PlatformBackend::poll_gamepad` として境界に含め、
//!   ハンドラが再描画の直前に取得して `GameSession::update`
//!   へ渡す。
//! - **ムービー／音声出力**: 既存のトレイト継ぎ目
//!   (`fo3_engine::frame::MovieOutput` /
//!   `fo3_engine::sound::SoundOutput`、S8-7) が本境界の出力側を
//!   担うため、ここでは再定義しない。フレーム更新は
//!   `FrameSeams` 経由で中核へ渡る形も従来どおりである。
//!
//! 本境界は `fo3_game` 内に置く。Step 9 / 10 のトレイトが
//! `fo3_engine` にあるのは中核がその消費者だからであり、
//! プラットフォームの消費者は殻の起動部 (`main`) とアプリ
//! 本体であって、中核は winit に一切触れないためである。
//!
//! ## 継ぎ目 (抽象化せず残した箇所と理由)
//!
//! - **winit のイベント／ウィンドウ型は素通し**: `WindowEvent` /
//!   `DeviceEvent` / `Window` は winit の型をそのまま境界越しに
//!   渡す (`FrameSeams` が wgpu 型を列挙済み継ぎ目として素通し
//!   する扱いと同じ)。イベント型そのものの抽象化は、翻訳層が
//!   イベント意味論を取り違える危険と一体であり、第2バック
//!   エンドが現れた時点で一体に判断する。
//! - **ウィンドウの所有と GPU 構築は具体型のまま**: `GameSession`
//!   は `Arc<Window>` を保持し、wgpu サーフェスを自ら構築する
//!   (Step 10 の所有の継ぎ目と同じ方針)。本境界は生成の依頼
//!   だけを担う。
//! - **キー識別子は winit のまま**: `InputManager` の割当は
//!   winit の `KeyCode` をキーに構築済みである。割当解決や
//!   アクション解釈はプラットフォーム非依存のロジックだが、
//!   キーの識別子型の抽象化は保持状態の再設計と一体であり
//!   本ステップの範囲外とする (Step 9 のハンドル型と同じ扱い)。
//! - **ゲームパッドの OS アダプタは既存モジュールのまま**:
//!   `gamepad` モジュールは XInput の DLL 解決を担う OS 境界
//!   アダプタであり、`fo3_ui` の生状態を返す素朴な関数として
//!   既に分離済みである。本境界はそのポーリングの呼び出しを
//!   `poll_gamepad` 経由に寄せるだけで、アダプタ自体は
//!   作り替えない (非 Windows では従来どおり常に未接続)。
//! - **プラットフォーム選択はコンパイル時**: バックエンドは
//!   現行 winit デスクトップのみであり、`main` は `run` を
//!   無条件に使う。Android 等の第2実装は本境界の上に載せる
//!   前提とし、本ステップでは実装しない。

use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::app::GameApp;

/// プラットフォームへの操作境界。アプリはこのトレイト越しにのみ
/// OS / ウィンドウシステムを操作する (型の継ぎ目はモジュール
/// 冒頭参照)。
pub trait PlatformBackend {
    /// 指定タイトル・内寸のウィンドウを生成する。生成失敗時は
    /// 現行実装どおり panic する (従来の `create_window(...).
    /// unwrap()` と同じ扱い)。
    fn create_window(&mut self, title: &str, width: u32, height: u32) -> Arc<Window>;

    /// イベントループを終了し、アプリを終える。
    fn exit(&mut self);

    /// ゲームパッドの現在状態をポーリングする。未接続・
    /// 非対応環境では None。
    fn poll_gamepad(&mut self) -> Option<fo3_ui::gamepad::XInputStateRaw>;
}

/// アプリ側のイベント受け口。プラットフォーム (イベントポンプ)
/// がアプリを呼ぶ面であり、メソッド構成は winit の
/// `ApplicationHandler` のうち本アプリが使う 4 つに対応する。
pub trait PlatformApp {
    /// アプリが前面化した (初回はローディングウィンドウの
    /// 生成点)。
    fn resumed(&mut self, platform: &mut dyn PlatformBackend);

    /// ウィンドウイベント (キー・マウス・再描画要求ほか) の
    /// ディスパッチ。
    fn window_event(&mut self, platform: &mut dyn PlatformBackend, event: WindowEvent);

    /// デバイスイベント (ポインタキャプチャ時の生マウス移動
    /// ほか) のディスパッチ。
    fn device_event(&mut self, platform: &mut dyn PlatformBackend, event: DeviceEvent);

    /// イベント待ちに入る直前の処理 (読込完了の取り込みと
    /// ポインタキャプチャ同期、再描画要求)。
    fn about_to_wait(&mut self, platform: &mut dyn PlatformBackend);
}

/// winit デスクトップ実装の操作ハンドル。`ActiveEventLoop` は
/// コールバックの間だけ有効なため、ハンドルはコールバック毎に
/// 生成する短命の借りとし、プラットフォーム状態は保持しない。
struct WinitPlatform<'a> {
    event_loop: &'a ActiveEventLoop,
}

impl PlatformBackend for WinitPlatform<'_> {
    fn create_window(&mut self, title: &str, width: u32, height: u32) -> Arc<Window> {
        let attributes = Window::default_attributes()
            .with_title(title)
            .with_inner_size(PhysicalSize::new(width, height));
        Arc::new(self.event_loop.create_window(attributes).unwrap())
    }

    fn exit(&mut self) {
        self.event_loop.exit();
    }

    fn poll_gamepad(&mut self) -> Option<fo3_ui::gamepad::XInputStateRaw> {
        crate::gamepad::poll()
    }
}

/// winit の `ApplicationHandler` を `PlatformApp` へ橋渡しする
/// ランナー。各コールバックで短命の `WinitPlatform` を組み、
/// アプリ本体へそのまま転送する (挙動変更なし)。
struct WinitRunner {
    app: GameApp,
}

impl ApplicationHandler for WinitRunner {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.app.resumed(&mut WinitPlatform { event_loop });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        self.app
            .window_event(&mut WinitPlatform { event_loop }, event);
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        self.app
            .device_event(&mut WinitPlatform { event_loop }, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.app.about_to_wait(&mut WinitPlatform { event_loop });
    }
}

/// デスクトッププラットフォーム (winit) でアプリを実行する。
/// `main` の入り口であり、イベントループの生成と所有は本関数
/// (プラットフォーム実装側) が担う。
pub fn run(app: GameApp) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let mut runner = WinitRunner { app };
    event_loop.run_app(&mut runner)?;
    Ok(())
}

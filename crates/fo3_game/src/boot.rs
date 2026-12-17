//! 起動フロー (スプラッシュ → メインメニュー) の提示と状態機械。
//!
//! 原典の起動順は INI レジストリ (exe 側テーブル) の既定値から
//! 確定する (2026-12-17 センサス、`fo3_ui::ini_registry` の既定表):
//! 1. ウェルカム画面 (静止画面): [Loading] `sWelcomeScreen1〜4`
//!    = loading_screen01 / loading_screen_bethsoft /
//!    loading_screen_BGS / loading_screen_legal
//!    (`textures/interface/loading/` 配下、全て実在を確認)。
//!    1 枚の表示時間は [General] `fStaticScreenWaitTime` = 3.0 秒。
//! 2. メインメニュー: 背景は [Loading] `sMainMenuBackground`
//!    = "main_background" (`textures/interface/main/main_background.dds`)
//!    を初期画像とし、[Loading] `fMainMenuBkgdUpdateInterval`
//!    = 10.0 秒ごとに LSCR のアートへ切り替わる (プール上限は
//!    `iMaxScreens_MainMenu` = 20)。タイトル音楽は [Loading]
//!    `sTitleMusic` = "MainTitle" (配線は音声側の継ぎ目、
//!    SEAMS.md S-GUI-20 参照)。
//! 3. 動画: [General] `sMainMenuMovieIntro` と `sIntroSequence`
//!    は既定が空 = 起動時・メニュー前の Bink は出荷既定に無い。
//!    `sIntroMovie` = "Fallout INTRO Vsk.bik" はニューゲーム
//!    開始時にセッション側で再生される (CLI 経路と同じ
//!    `GameTarget::NewGame` の既存フロー)。
//!
//! 本モジュールは GPU (起動専用の wgpu 一式) と入力を保持し、
//! 項目の決定だけを `BootAction` として殻 (app/handler) へ返す。
//! セッション構築時はサーフェス競合を避けるため、本構造体を
//! 破棄してから `GameSession` を作る (handler 側の手順)。

use std::sync::Arc;
use std::time::Instant;

use fo3_vfs::VfsManager;
use winit::dpi::PhysicalSize;
use winit::keyboard::KeyCode;
use winit::window::Window;

use crate::load_screen_data::LoadScreen;
use crate::loading_presenter::LoadingPresenter;
use crate::main_menu_presenter::{MainMenuEntry, MainMenuPresenter, MainMenuState};

mod present;

/// ウェルカム画面の表示順 (INI [Loading] sWelcomeScreen1〜4)。
const WELCOME_SCREENS: [&str; 4] = [
    "loading_screen01",
    "loading_screen_bethsoft",
    "loading_screen_BGS",
    "loading_screen_legal",
];

/// 静止画面 1 枚の表示秒数 (INI [General] fStaticScreenWaitTime)。
const STATIC_SCREEN_WAIT_SECS: f32 = 3.0;

/// メインメニュー背景の切替間隔 (INI [Loading]
/// fMainMenuBkgdUpdateInterval)。
const MAIN_MENU_BG_UPDATE_SECS: f32 = 10.0;

/// メインメニュー背景プールの上限 (INI [Loading]
/// iMaxScreens_MainMenu)。
const MAIN_MENU_BG_POOL: usize = 20;

/// メインメニュー背景の初期画像 (INI [Loading]
/// sMainMenuBackground の解決先)。
const MAIN_MENU_BACKGROUND: &str = "textures/interface/main/main_background.dds";

/// 起動フローの段階。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootPhase {
    /// ウェルカム画面 (静止画面) を順に表示中。
    Splash,
    /// マスター解析の完了待ち (ロード画面)。
    Loading,
    /// メインメニュー表示中。
    MainMenu,
    /// 開始項目が決まり、セッション構築の完了待ち (ロード画面)。
    StartPending,
}

/// メニューで決まった開始指示。殻がセッション構築へ進める。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootAction {
    /// ニューゲーム (CLI の newgame と同じ GameTarget)。
    StartNewGame,
    /// クイックセーブのロード (Continue / Load 共通)。
    StartContinue,
    /// 終了。
    Quit,
}

/// 起動 UI 一式。セッション開始時に破棄される。
pub struct BootUi {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    ui_renderer: fo3_render::UiRenderer,
    /// セッションへ引き渡す VFS (構築まではここが所有)。
    vfs: VfsManager,
    /// ロード画面素材 (LSCR 収集結果)。
    load_screens: Vec<LoadScreen>,
    main_menu: MainMenuPresenter,
    loading: LoadingPresenter,
    phase: BootPhase,
    phase_started: Instant,
    /// メインメニュー背景の切替状態 (表示開始時刻とプール位置)。
    bg_started: Instant,
    bg_index: usize,
    /// 決まった開始指示 (殻が取り出すまで保持)。
    action: Option<BootAction>,
    /// クイックセーブの有無 (Continue / Load の有効条件)。
    has_save: bool,
    /// 直近のカーソル位置 (クリックの当たり判定用)。
    last_cursor: (f32, f32),
}

impl BootUi {
    /// 起動 UI を構築する。GPU 選択規則はセッション初期化
    /// (`app::init`) と同じ (Vulkan 優先、失敗時は全バックエンド)。
    pub async fn new(window: Arc<Window>, vfs: VfsManager, load_screens: Vec<LoadScreen>) -> Self {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        let backend_candidates: &[wgpu::Backends] = &[wgpu::Backends::VULKAN, wgpu::Backends::all()];
        let mut chosen = None;
        for &backends in backend_candidates {
            let desc = wgpu::InstanceDescriptor {
                backends,
                ..Default::default()
            }
            .with_env();
            let inst = wgpu::Instance::new(&desc);
            let surf = inst
                .create_surface(window.clone())
                .expect("Failed to create surface");
            if let Some(ad) = inst
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surf),
                    force_fallback_adapter: false,
                })
                .await
            {
                chosen = Some((surf, ad));
                break;
            }
        }
        let (surface, adapter) = chosen.expect("Failed to find suitable GPU adapter");
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("Boot Device"),
                    required_features: wgpu::Features::TEXTURE_COMPRESSION_BC,
                    required_limits: wgpu::Limits::default(),
                    memory_hints: Default::default(),
                },
                None,
            )
            .await
            .expect("Failed to create device");
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);
        let present_mode = surface_caps
            .present_modes
            .iter()
            .copied()
            .find(|&m| m == wgpu::PresentMode::Fifo)
            .unwrap_or(surface_caps.present_modes[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let ui_renderer = fo3_render::UiRenderer::new(&device, &queue, surface_format);
        let has_save = fo3_engine::save::quicksave_path().exists();
        let now = Instant::now();
        Self {
            window,
            surface,
            device,
            queue,
            config,
            ui_renderer,
            vfs,
            load_screens,
            main_menu: MainMenuPresenter::new(),
            loading: LoadingPresenter::new(),
            phase: BootPhase::Splash,
            phase_started: now,
            bg_started: now,
            bg_index: 0,
            action: None,
            has_save,
            last_cursor: (0.0, 0.0),
        }
    }

    /// 現在の段階。
    pub fn phase(&self) -> BootPhase {
        self.phase
    }

    /// 決まった開始指示 (あれば)。
    pub fn action(&self) -> Option<BootAction> {
        self.action
    }

    /// 時間経過とマスター解析の完了で段階を進める。
    /// `masters_ready` は段階 2 の前提 (マスター解析済みデータ)。
    pub fn update(&mut self, masters_ready: bool) {
        match self.phase {
            BootPhase::Splash => {
                if self.phase_started.elapsed().as_secs_f32()
                    >= STATIC_SCREEN_WAIT_SECS * WELCOME_SCREENS.len() as f32
                {
                    self.phase = if masters_ready {
                        BootPhase::MainMenu
                    } else {
                        BootPhase::Loading
                    };
                    self.phase_started = Instant::now();
                    self.bg_started = Instant::now();
                }
            }
            BootPhase::Loading => {
                if masters_ready {
                    self.phase = BootPhase::MainMenu;
                    self.phase_started = Instant::now();
                    self.bg_started = Instant::now();
                }
            }
            BootPhase::MainMenu | BootPhase::StartPending => {}
        }
    }

    /// セッション構築への引き渡し物 (VFS とロード画面素材)。
    /// 呼び出し側は本構造体を破棄してからセッションを作る。
    pub fn into_parts(self) -> (VfsManager, Vec<LoadScreen>) {
        (self.vfs, self.load_screens)
    }
}

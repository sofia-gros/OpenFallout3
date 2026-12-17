//! ハーネスのドライバ: 本番 `GameApp` を保持し、起動 UI の
//! 進行とセッションのフレーム駆動、実入力の注入を担う。
//!
//! 入力は X11 XTEST で実ウィンドウへ送る (モジュール
//! `xinput` 参照)。実イベントループ → winit → 殻の入力
//! 振り分け (`window_input`) という実機同一の経路を通る
//! ため、殻側の入力ゲート欠陥 (CG01 ゲートの `!in_chargen`
//! の類) が再発すれば本ハーネスが検出する。エンジン状態は
//! 観測のみに使い、書き換えは一切しない。

use std::time::Instant;

use fo3_esm::FormId;
use winit::keyboard::KeyCode;

use crate::app::GameApp;
use crate::boot::BootPhase;
use crate::platform::PlatformBackend;
use fo3_engine::types::GameTarget;

use super::brain::{Act, Brain, Snapshot};
use super::xinput::XInjector;

/// CG00 (クエスト「Born」相当) の FormID。
pub const CG00: FormId = FormId(0x0001_F388);
/// CG01 の FormID。
pub const CG01: FormId = FormId(0x0001_4E83);
/// CG02 の FormID。
pub const CG02: FormId = FormId(0x0001_4E84);

/// 1 回の `about_to_wait` で進めるセッションフレーム数。
/// dt は壁時計実測のため、回数を増やしてもシミュレーション
/// 時刻は速くならない (オーバーヘッド削減のみ)。
const UPDATES_PER_TICK: usize = 3;

/// 自プロセスの RSS (MiB)。OOM 死の切り分け用に観測へ含める。
fn rss_mib() -> u64 {    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1).and_then(|v| v.parse::<u64>().ok()))
        .map(|pages| pages * 4096 / 1_048_576)
        .unwrap_or(0)
}

/// ゲート中心の南 60 から北へ向けた物理レイの最初のヒット
/// (コライダーの user_data = REFR FormID と距離)。開閉前後で
/// 何が扉口を塞いでいるかを同定するための観測専用プローブ。
fn gate_ray(state: &crate::app::GameSession) -> Option<(u32, f32)> {
    let game = &state.game;
    if game.vm.get_stage(CG01) < 10 {
        return None;
    }
    let gate = game
        .interactables
        .iter()
        .find(|o| o.form_id == 0x0004_7803)?
        .position;
    let origin = glam::Vec3::new(gate.x, gate.y - 60.0, gate.z + 30.0);
    let hit = game
        .player
        .physics()
        .cast_ray_interaction(origin, glam::Vec3::Y, 200.0)?;
    Some((hit.user_data as u32, hit.distance))
}

/// 実行結果の記録 (テスト本体が検証する)。
#[derive(Default)]
pub struct Outcome {
    /// 節目・停滞の記録 (時刻つき)。
    pub log: Vec<String>,
    /// メインメニュー段階へ到達した。
    pub boot_menu_reached: bool,
    /// セッションが構築された。
    pub session_built: bool,
    /// CG00 ステージ 100 到達。
    pub cg00_done: bool,
    /// CG01 ステージ 100 到達。
    pub cg01_done: bool,
    /// CG02 ステージ 100 到達。
    pub cg02_done: bool,
    /// 停滞で終了した場合の詳細。
    pub stall: Option<String>,
}

/// 本番アプリ + 駆動状態。
pub struct Driver {
    /// 本番の殻アプリ (`main` と同じ構成、メニュー起動)。
    pub app: GameApp,
    /// 実行結果。
    pub outcome: Outcome,
    /// 駆動の頭脳 (観測 → 行動)。
    brain: Brain,
    /// 終了フラグ (ランナーがイベントループを閉じる)。
    pub finished: bool,
    /// 開始時刻。
    started: Instant,
    /// 全体の壁時計上限 (秒)。
    budget_secs: f32,
    /// 目標シーン ("cg00" / "cg01" / "cg02")。
    until: String,
    /// 直近に観測した起動段階。
    last_boot_phase: Option<BootPhase>,
    /// メインメニューで決定キーを送ったか。
    menu_enter_sent: bool,
    /// セッション初出の時刻。
    session_at: Option<Instant>,
    /// 駆動したセッションフレーム総数。
    frames: u64,
    /// X 入力注入器 (ウィンドウ発見後に確立)。
    x: Option<XInjector>,
    /// 最後に注入器の取得を試みた時刻。
    last_acquire_try: f32,
    /// 最後に定期観測を記録した時刻。
    last_heartbeat: f32,
}

impl Driver {
    /// `main` の `menu` サブコマンドと同一構成でアプリを作る。
    pub fn new(data_dir: String, until: String, budget_secs: f32) -> Self {
        let app = GameApp {
            data_dir,
            target: GameTarget::NewGame {
                intro_movie: Some("Video/Fallout INTRO Vsk.bik".to_string()),
                start_quest: 0x0001_F388,
                start_stage: 0,
            },
            state: None,
            loading_window: None,
            preload_receiver: None,
            cursor_captured: false,
            show_main_menu: true,
            boot: None,
            boot_receiver: None,
            boot_masters: None,
        };
        Self {
            app,
            outcome: Outcome::default(),
            brain: Brain::new(),
            finished: false,
            started: Instant::now(),
            budget_secs,
            until,
            last_boot_phase: None,
            menu_enter_sent: false,
            session_at: None,
            frames: 0,
            x: None,
            last_acquire_try: -10.0,
            last_heartbeat: 0.0,
        }
    }

    /// 時刻つきで記録する。
    pub fn note(&mut self, msg: impl std::fmt::Display) {
        let line = format!("{:7.1}s {}", self.started.elapsed().as_secs_f32(), msg);
        println!("[SHELL-E2E] {line}");
        self.outcome.log.push(line);
    }

    /// `about_to_wait` のたびに呼ばれる駆動ステップ。
    pub fn step(&mut self, _platform: &mut dyn PlatformBackend) {
        if self.finished {
            return;
        }
        // 駆動ペース: 実時間ベースの dt で進むため高速に回す
        // 必要はない。共有 VM の CPU を占有しないよう間引く
        // (無制限ループは他レーンのビルドを圧迫し、自プロセス
        // が OOM の対象にもなりやすい)。
        std::thread::sleep(std::time::Duration::from_millis(5));
        let now = self.started.elapsed().as_secs_f32();
        if now > self.budget_secs {
            self.outcome.stall = Some(format!(
                "全体予算 {:.0} 秒を超過 (フレーム {})",
                self.budget_secs, self.frames
            ));
            self.note("全体予算を超過して終了");
            self.finished = true;
            return;
        }

        // X 注入器の確立 (ウィンドウが出るまで再試行する)。
        if self.x.is_none() && now - self.last_acquire_try > 1.0 {
            self.last_acquire_try = now;
            if let Some(x) = XInjector::acquire() {
                self.note("X 注入器を確立 (ゲームウィンドウへフォーカス)");
                self.x = Some(x);
            }
        }

        // 起動 UI の段階観測とメニュー決定。
        if let Some(boot) = self.app.boot.as_ref() {
            let phase = boot.phase();
            if self.last_boot_phase != Some(phase) {
                self.note(format!("起動段階: {phase:?}"));
                self.last_boot_phase = Some(phase);
                if phase == BootPhase::MainMenu {
                    self.outcome.boot_menu_reached = true;
                }
            }
            if phase == BootPhase::MainMenu && !self.menu_enter_sent && self.x.is_some() {
                // 既定選択は New。決定キー (Enter) を実入力で送る。
                self.menu_enter_sent = true;
                self.note("メインメニューで Enter (ニューゲーム) を注入");
                if let Some(x) = self.x.as_ref() {
                    x.tap(KeyCode::Enter);
                }
            }
        }

        // セッション駆動。
        if self.app.state.is_some() {
            if self.session_at.is_none() {
                self.session_at = Some(Instant::now());
                self.outcome.session_built = true;
                self.note("セッション構築完了 (CG00 開始)");
            }
            for _ in 0..UPDATES_PER_TICK {
                if let Some(state) = self.app.state.as_mut() {
                    state.update(None);
                }
                self.frames += 1;
            }
            // 定期観測 (30 秒ごと): 停滞切り分けの材料。
            if now - self.last_heartbeat > 30.0 {
                self.last_heartbeat = now;
                if let Some(state) = self.app.state.as_ref() {
                    let s = Snapshot::observe(state);
                    self.note(format!(
                        "観測: CG00={} CG01={} CG02={} chargen={:?} msg={} dialog={} vats={} rss={}MiB gate={:?} dad={:?} ray={:?} player=({:.0},{:.0},{:.0}) forward=({:.2},{:.2})",
                        s.cg00,
                        s.cg01,
                        s.cg02,
                        s.chargen,
                        s.messages,
                        s.dialog.is_some(),
                        s.vats_selecting,
                        rss_mib(),
                        s.target_pos(0x0004_7803).map(|p| (p.x, p.y)),
                        s.target_pos(0x0002_EA4D).map(|p| (p.x, p.y)),
                        gate_ray(state),
                        s.player_pos.x,
                        s.player_pos.y,
                        s.player_pos.z,
                        s.forward.x,
                        s.forward.y,
                    ));
                }
            }
            self.brain_tick();
        }
    }

    /// 観測 → 行動 (頭脳) を 1 拍回し、到達判定を行う。
    fn brain_tick(&mut self) {
        let snap = match self.app.state.as_ref() {
            Some(state) => Snapshot::observe(state),
            None => return,
        };
        if snap.cg00 >= 100 && !self.outcome.cg00_done {
            self.outcome.cg00_done = true;
            self.note("節目: CG00 完了 (出産シーン終了)");
            if self.until == "cg00" {
                self.finished = true;
                return;
            }
        }
        if snap.cg01 >= 100 && !self.outcome.cg01_done {
            self.outcome.cg01_done = true;
            self.note("節目: CG01 完了 (プレイペン終了)");
            if self.until == "cg01" {
                self.finished = true;
                return;
            }
        }
        if snap.cg02 >= 100 && !self.outcome.cg02_done {
            self.outcome.cg02_done = true;
            self.note("節目: CG02 完了 (誕生日終了)");
            self.finished = true;
            return;
        }
        if let Some(stall) = self.brain.stall_check(&snap, self.started.elapsed().as_secs_f32()) {
            self.outcome.stall = Some(stall.clone());
            self.note(format!("停滞を検出: {stall}"));
            self.finished = true;
            return;
        }
        let acts = self.brain.decide(&snap);
        for act in acts {
            self.apply(act);
        }
    }

    /// 頭脳の行動を XTEST の実入力として注入する。
    fn apply(&mut self, act: Act) {
        let Some(x) = self.x.as_ref() else {
            return;
        };
        match act {
            Act::None => {}
            Act::Key(code) => x.tap(code),
            Act::KeyDown(code) => x.key(code, true),
            Act::KeyUp(code) => x.key(code, false),
            Act::TypeText(text) => x.type_text(&text),
            Act::Look(dx, dy) => {
                let dx = dx.round().clamp(-32768.0, 32767.0) as i16;
                let dy = dy.round().clamp(-32768.0, 32767.0) as i16;
                if dx != 0 || dy != 0 {
                    x.motion_relative(dx, dy);
                }
            }
            Act::MouseLeft(down) => x.button(1, down),
            Act::MoveTo(px, py) => {
                if let Some((ox, oy)) = x.window_origin() {
                    x.motion_absolute((ox + px as i32) as i16, (oy + py as i32) as i16);
                }
            }
            Act::ClickAt(px, py) => {
                if let Some((ox, oy)) = x.window_origin() {
                    x.motion_absolute((ox + px as i32) as i16, (oy + py as i32) as i16);
                    // 移動イベントが winit へ届いてから押下する
                    // (last_mouse_pos の確定を待つ)。
                    std::thread::sleep(std::time::Duration::from_millis(60));
                    x.button(1, true);
                    std::thread::sleep(std::time::Duration::from_millis(30));
                    x.button(1, false);
                }
            }
            Act::Note(msg) => self.note(msg),
        }
    }
}

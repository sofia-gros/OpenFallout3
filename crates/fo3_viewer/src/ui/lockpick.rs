//! # ロックピック画面 (LockPickMenu) のビューア側セッション状態
//!
//! 挙動モデル (難易度バンド、スキルゲート、甘い位置、シリンダ回転、
//! ピック破損、Force Lock 確率) は `fo3_ui::lockpick` が担う。本構造は
//! 対象オブジェクトとセッションを保持し、キー入力をモデルへ駆動して、
//! 解錠結果をスクリプト VM (対象の解錠記録とボビーピン消費) へ反映する。
//!
//! 操作 (ビューアのキー駆動 UI の流儀に合わせた割り当て):
//! - A/D または ←/→: ピック位置の移動 (トルクは解放される)
//! - E または Space: トルクを掛ける (1 入力 = 1/30 秒分。押し続けると
//!   キーリピートで連続する)
//! - F: Force Lock (確率判定。失敗するとピックが破損する)
//! - T または Escape: 中止して閉じる

use fo3_esm::FormId;
use fo3_script::ScriptVm;
use fo3_ui::{LockpickEvent, LockpickSession, TickFrame, UiRng, XorShiftRng};

/// 1 キー入力を 1 フレームとしてモデルへ渡すためのフレーム構築。
/// 時間源は tick 差分なので、呼び出しごとに単調な tick を供給する。
fn tick_frame(tick_ms: u32, torque: bool) -> TickFrame {
    TickFrame {
        tick_ms,
        pad_active: false,
        axis_raw: 0,
        key_held: torque,
        force_torque: false,
        intro_seq_done: true,
        has_ref: true,
        picks_remaining: true,
        class_allowed: true,
        intro_skip_key: false,
        intro_binding: None,
        exit_sequence_done: false,
    }
}

/// ボビーピンの FormID (エンジン組み込みフォーム 0x0000000A)。
/// 原典のドアアクセス判定とロックピック画面はこのフォームの所持数を
/// 「ピック残数」として参照する。
pub const BOBBY_PIN_FORM_ID: u32 = 0x0000_000A;

/// 甘い位置のマージンと半幅。`fo3_ui::lockpick` の正規化空間モデルが
/// 自身の検証で使う値 (タイル空間との対応は同クレートの seam として
/// 記録済み)。
const SWEET_MARGIN: f32 = 0.0;
const SWEET_HALF_WIDTH: f32 = 0.05;

/// ロックピック画面の実行状態。
#[derive(Clone, Debug)]
pub struct LockpickUiState {
    /// 解錠対象の配置参照 FormID
    pub target_form_id: u32,
    /// 対象の表示名
    pub target_name: String,
    /// 錠前レベル (0..=255)
    pub lock_level: u8,
    /// ピック試行セッション
    pub session: LockpickSession,
    /// UI 系 GMST の解決済みビュー
    pub settings: fo3_ui::UiSettings,
    /// メニュー開始時点のプレイヤー Lockpick スキル
    pub player_skill: i32,
    /// ボビーピン残数 (表示用スナップショット)
    pub pins_remaining: u32,
    /// 画面が閉じたか (成功・中止・ピック枯渇のいずれか)
    pub is_closed: bool,
    /// 解錠に成功したか
    pub unlocked: bool,
    /// フレーム供給用の単調 tick (ms)
    frame_tick: u32,
}

impl LockpickUiState {
    /// セッションを開始する。呼び出し側は事前にスキルゲート
    /// (`fo3_ui::lockpick::gate`) を通過していること。
    pub fn new(
        target_form_id: u32,
        target_name: String,
        lock_level: u8,
        player_skill: i32,
        settings: fo3_ui::UiSettings,
        pins_remaining: u32,
        rng: &mut impl UiRng,
    ) -> Self {
        let session = LockpickSession::new(rng, SWEET_MARGIN, SWEET_HALF_WIDTH, &settings);
        Self {
            target_form_id,
            target_name,
            lock_level,
            session,
            settings,
            player_skill,
            pins_remaining,
            is_closed: false,
            unlocked: false,
            frame_tick: 0,
        }
    }

    /// Force Lock の成功率 (%)。錠前の要求スキルとプレイヤースキルから
    /// 原典の式で算出する。
    pub fn force_lock_chance_percent(&self) -> i32 {
        let band = fo3_ui::lock_band(self.lock_level as i32, &self.settings);
        let required = fo3_ui::required_skill(band, &self.settings);
        fo3_ui::force_lock_chance(self.player_skill, required, &self.settings)
    }

    /// ピック破損時の処理: ボビーピンを 1 本消費し、残りがあれば
    /// セッションを引き直し、無ければ画面を閉じる。
    fn on_pick_broken(&mut self, vm: &mut ScriptVm) {
        vm.remove_item(FormId(BOBBY_PIN_FORM_ID), 1);
        self.pins_remaining = vm.get_item_count(FormId(BOBBY_PIN_FORM_ID));
        if self.pins_remaining > 0 {
            let mut rng = XorShiftRng::new(seed_from_clock());
            self.session.reset_after_break(&mut rng, SWEET_MARGIN);
            println!(
                "[ロックピック] ピックが破損しました (残り {} 本)。",
                self.pins_remaining
            );
        } else {
            println!("[ロックピック] ピックが破損し、ボビーピンが尽きました。");
            self.is_closed = true;
        }
    }

    /// 解錠成功時の処理: VM に対象の解錠を記録して画面を閉じる。
    fn on_unlocked(&mut self, vm: &mut ScriptVm) {
        vm.unlock(FormId(self.target_form_id));
        self.unlocked = true;
        self.is_closed = true;
        println!("[ロックピック] 解錠に成功しました: {}", self.target_name);
    }

    /// キー入力を処理する。画面が閉じたら呼び出し側が探索モードへ戻す。
    pub fn handle_key(&mut self, key: winit::keyboard::KeyCode, vm: &mut ScriptVm) {
        use winit::keyboard::KeyCode;
        if self.is_closed {
            return;
        }
        // 1 入力 = 1/30 秒分の tick 進行として扱う
        self.frame_tick = self.frame_tick.wrapping_add(33);
        let tick = self.frame_tick;
        match key {
            KeyCode::KeyA | KeyCode::ArrowLeft => {
                let _ = self.session.update(&tick_frame(tick, false));
                let pos = self.session.pick_position;
                self.session.set_pick_position(pos - 0.02);
            }
            KeyCode::KeyD | KeyCode::ArrowRight => {
                let _ = self.session.update(&tick_frame(tick, false));
                let pos = self.session.pick_position;
                self.session.set_pick_position(pos + 0.02);
            }
            KeyCode::KeyE | KeyCode::Space => {
                let out = self.session.update(&tick_frame(tick, true));
                if out.events.contains(&LockpickEvent::Opened) {
                    self.on_unlocked(vm);
                } else if out.events.contains(&LockpickEvent::PickBroke) {
                    self.on_pick_broken(vm);
                }
            }
            KeyCode::KeyF => {
                let chance = self.force_lock_chance_percent();
                let mut rng = XorShiftRng::new(seed_from_clock());
                if fo3_ui::force_lock_roll(chance, &mut rng) {
                    println!("[ロックピック] Force Lock 成功 (確率 {}%)。", chance);
                    self.on_unlocked(vm);
                } else {
                    println!("[ロックピック] Force Lock 失敗 (確率 {}%)。", chance);
                    self.on_pick_broken(vm);
                }
            }
            KeyCode::KeyT | KeyCode::Escape => {
                println!("[ロックピック] 中止しました。");
                self.is_closed = true;
            }
            _ => {}
        }
    }

    /// 画面をテキストバッチへ描画する。
    pub fn render_to_batch(
        &self,
        batch: &mut fo3_render::TextBatch,
        font: &fo3_render::BitmapFont,
        screen_w: f32,
        screen_h: f32,
    ) {
        use fo3_render::ui_colors;

        batch.add_rect(0.0, 0.0, screen_w, screen_h, [0.02, 0.02, 0.03, 0.92]);

        let pad_x = (screen_w * 0.08).max(30.0);
        let top = 60.0;
        batch.add_text(
            font,
            "LOCKPICK",
            pad_x,
            top,
            1.4,
            ui_colors::TERMINAL_GREEN,
        );
        batch.add_text(
            font,
            &format!("TARGET: {}", self.target_name),
            pad_x,
            top + 35.0,
            1.1,
            ui_colors::TERMINAL_GREEN,
        );
        let level_label = match fo3_ui::lock_band(self.lock_level as i32, &self.settings) {
            0 => "VERY EASY",
            1 => "EASY",
            2 => "AVERAGE",
            3 => "HARD",
            4 => "VERY HARD",
            _ => "IMPOSSIBLE",
        };
        batch.add_text(
            font,
            &format!(
                "LOCK LEVEL: {} [{}]  SKILL: {}",
                self.lock_level, level_label, self.player_skill
            ),
            pad_x,
            top + 65.0,
            1.1,
            ui_colors::TERMINAL_GREEN,
        );
        batch.add_text(
            font,
            &format!("PICK HEALTH: {}%", self.session.pick_health_percent()),
            pad_x,
            top + 95.0,
            1.1,
            ui_colors::TERMINAL_GREEN,
        );
        batch.add_text(
            font,
            &format!("BOBBY PINS: {}", self.pins_remaining),
            pad_x,
            top + 125.0,
            1.1,
            ui_colors::TERMINAL_GREEN,
        );
        // ピック位置とシリンダ角の簡易ゲージ
        let gauge_y = top + 170.0;
        let gauge_w = (screen_w - pad_x * 2.0).max(100.0);
        batch.add_rect(pad_x, gauge_y, gauge_w, 10.0, [0.15, 0.2, 0.15, 1.0]);
        let pick_x = pad_x + gauge_w * self.session.pick_position.clamp(0.0, 1.0);
        batch.add_rect(pick_x - 2.0, gauge_y - 6.0, 4.0, 22.0, [0.9, 0.9, 0.6, 1.0]);
        batch.add_text(
            font,
            &format!(
                "CYLINDER: {:.0} DEG  FORCE LOCK [{}%]",
                self.session.cylinder_deg,
                self.force_lock_chance_percent()
            ),
            pad_x,
            gauge_y + 30.0,
            1.1,
            ui_colors::TERMINAL_GREEN,
        );
        batch.add_text(
            font,
            "A/D: MOVE PICK   E: TORQUE   F: FORCE LOCK   ESC: EXIT",
            pad_x,
            gauge_y + 65.0,
            1.0,
            ui_colors::TERMINAL_GREEN,
        );
    }
}

/// セッション乱数の種 (壁時計ナノ秒)。
fn seed_from_clock() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x2545F4914F6CDD1D)
        | 1
}

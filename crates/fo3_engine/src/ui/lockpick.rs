//! # ロックピック画面 (LockPickMenu) のセッション状態
//!
//! 挙動モデル (難易度バンド、スキルゲート、甘い位置、シリンダ回転、
//! ピック破損、Force Lock 確率) は `fo3_ui::lockpick` が担う。本構造は
//! 対象オブジェクトとセッションを保持し、意味操作 (ピック移動・トルク・
//! Force Lock・中止) でモデルを駆動して、解錠結果をスクリプト VM
//! (対象の解錠記録とボビーピン消費) へ反映する。物理キーから意味操作
//! への変換と描画は提示側 (`fo3_game` の `ui`) が担う (Phase 3
//! Step 8 S8-7 で移送)。
//!
//! 操作 (ビューアのキー駆動 UI の流儀に合わせた割り当て):
//! - A/D または ←/→: ピック位置の移動 (トルクは解放される)
//! - E または Space: トルクを掛ける (1 入力 = 1/30 秒分。押し続けると
//!   キーリピートで連続する)
//! - F: Force Lock (確率判定。失敗するとピックが破損する)
//! - T または Escape: 中止して閉じる

use fo3_esm::FormId;
use fo3_script::ScriptVm;
use fo3_ui::{
    BandSetup, LockpickEvent, LockpickSession, PickMoveInput, PickMoveSeams, SegmentSpan,
    TickFrame, UiRng, XorShiftRng,
};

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

/// 甘い位置のマージンと半幅。タイル空間セットアップ
/// (`setup_pick_drive`) が走る前の正規化空間セッション
/// (フォールバック) が使う値。
const SWEET_MARGIN: f32 = 0.0;
const SWEET_HALF_WIDTH: f32 = 0.05;

/// バンド接尾辞 (メニューバンド 0..=4 の順)。
/// `iSweetSpotLength*` / `iConcentricLength*` GMST 名と
/// `sLockLevelName*` 文字列キーの両方に使う。
const BAND_SUFFIXES: [&str; 5] = ["VeryEasy", "Easy", "Average", "Hard", "VeryHard"];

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
    /// タイル空間セットアップで確定したタイル幅
    /// (LPM_DetectMeter の幅特性 = 画面幅)。0 は未セットアップ。
    tile_width: f32,
    /// ピック移動ドライブの入力テンプレート (VDD-1 解消)。
    /// `setup_pick_drive` が構築し、各操作で mouse_count だけを
    /// 差し替えてセッションへ再供給する。
    drive_template: Option<PickMoveInput>,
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
            tile_width: 0.0,
            drive_template: None,
        }
    }

    /// タイル空間でセッションを引き直し、ピック移動ドライブを供給する
    /// (VDD-1 解消)。原典の LockPickMenu 生成手続き
    /// (FUN_0065be50 → FUN_0065b860) の供給側に対応する:
    /// バンド表 (iLockLevelMax* の隣接ペア) と形状 GMST
    /// (iSweetSpotLength* / iConcentricLength*) から `BandSetup` を
    /// 組み、`setup_sweet_spot` で甘い位置と区間タイルを確定させ、
    /// その結果から `PickMoveInput` テンプレートを構築して
    /// `set_pick_move_drive` で差し込む。これにより状態 2 の
    /// 毎フレームのピック移動 (FUN_0065aef0) が停止角を書き、
    /// 状態 3 の回転・遷移判定が通常入力で完走するようになる。
    ///
    /// `tile_width` は LPM_DetectMeter タイルの幅特性で、出荷 XML の
    /// 評価では画面幅に等しい (親 LPM_MainRect の幅 = 画面幅 -
    /// cropx*4、移植側 ScreenEnv は cropx = 0)。殻側がメニュー
    /// 開始時にウィンドウ幅を渡す。`rand_u32` は甘い位置の抽選。
    pub fn setup_pick_drive(&mut self, tile_width: f32, rand_u32: u32) {
        let band = fo3_ui::lock_band(self.lock_level as i32, &self.settings);
        let mb = fo3_ui::menu_band(band);
        let sfx = BAND_SUFFIXES[mb as usize];
        let setup = BandSetup {
            band_min: fo3_ui::band_max_level(mb, &self.settings),
            band_max: fo3_ui::band_max_level(mb + 1, &self.settings),
            level_value: self.player_skill,
            pair_a: (
                self.settings.get_int(&format!("iSweetSpotLengthMin{sfx}")),
                self.settings.get_int(&format!("iSweetSpotLengthMax{sfx}")),
            ),
            pair_b: (
                self.settings.get_int(&format!("iConcentricLengthMin{sfx}")),
                self.settings.get_int(&format!("iConcentricLengthMax{sfx}")),
            ),
            tile_width,
        };
        let sweet = fo3_ui::setup_sweet_spot(rand_u32, &setup);
        self.session = LockpickSession::new_in_tile_space(rand_u32, &setup);
        // 親タイル (LPM_DetectMeter) の色特性は出荷 XML に定義が無く、
        // 移植側セッション状態はピック移動結果の色を保持しないため
        // base_color は不活性 (原典ではピックタイルへの色コピーのみ)。
        let template = PickMoveInput {
            pad_active: false,
            pad_count: 0,
            mouse_count: 0.0,
            // 原典の frame_scale / mouse_divisor は表示依存の
            // グローバル (FUN_0061e250 = (f4cc50/f4cc4c) * 960.0)。
            // 移植側のキー駆動は 1 押下 = 全行程の 2% を
            // mouse_count へ直接畳む約束のため、両者は中立値にする。
            frame_scale: 1.0,
            mouse_divisor: 1,
            current_value: 0.0,
            max_value: tile_width,
            sweet_value: sweet.sweet,
            sweet_width: sweet.centre,
            segments: sweet
                .segments
                .iter()
                .map(|s| SegmentSpan {
                    width_trait: s.width,
                    centre_trait: s.kind as f32,
                    color: s.color,
                })
                .collect(),
            base_color: [0.0, 0.0, 0.0],
            prev_delta: 0.0,
            wrap_roll_zero: false,
        };
        self.tile_width = tile_width;
        self.drive_template = Some(template.clone());
        self.session
            .set_pick_move_drive(Some(template), PickMoveSeams::default());
    }

    /// ドライブ供給済みセッションを 1 フレーム進める。
    /// テンプレートの mouse_count を差し替えて再供給してから
    /// 状態機械を回す (状態 2 が供給テンプレートでピック移動を
    /// 実行し、停止角を書く)。
    fn drive_update(&mut self, mouse_count: f64, torque: bool) -> fo3_ui::TickOutcome {
        if let Some(template) = &self.drive_template {
            let mut template = template.clone();
            template.mouse_count = mouse_count;
            self.session
                .set_pick_move_drive(Some(template), PickMoveSeams::default());
        }
        self.session.update(&tick_frame(self.frame_tick, torque))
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
            if self.tile_width > 0.0 {
                // タイル空間で引き直す (原典の状態 6 → 甘い位置
                // 再セットアップ FUN_0065b860 に対応)。正規化空間の
                // reset_after_break では区間タイルとテンプレートの
                // 整合が崩れるため、ドライブ供給済みの場合は
                // setup_pick_drive でセッションごと再構築する。
                let draw = rng.next_u32();
                self.setup_pick_drive(self.tile_width, draw);
            } else {
                self.session.reset_after_break(&mut rng, SWEET_MARGIN);
            }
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

    /// キー入力 1 件分のフレーム tick を進める。殻側はロックピック
    /// モード中の全キー入力 (意味操作に割り当てないキーを含む) で
    /// 意味操作の前に 1 回呼ぶ (従来の `handle_key` が全キーで tick を
    /// 進めていた挙動の維持)。画面が閉じている間は何もしない。
    pub fn note_key_frame(&mut self) {
        if self.is_closed {
            return;
        }
        // 1 入力 = 1/30 秒分の tick 進行として扱う
        self.frame_tick = self.frame_tick.wrapping_add(33);
    }

    /// ピック位置を左へ移動する (A キーまたは左矢印)。
    /// ドライブ供給済みの場合は 1 押下 = 全行程の 2% を
    /// mouse_count として正典のピック移動 (FUN_0065aef0) へ通す。
    /// 未供給 (タイル幅未確定) の場合は従来の正規化鏡像の直接移動。
    pub fn move_pick_left(&mut self) {
        if self.is_closed {
            return;
        }
        if self.drive_template.is_some() {
            let step = 0.02 * self.tile_width as f64;
            let _ = self.drive_update(-step, false);
        } else {
            let _ = self.session.update(&tick_frame(self.frame_tick, false));
            let pos = self.session.pick_position;
            self.session.set_pick_position(pos - 0.02);
        }
    }

    /// ピック位置を右へ移動する (D キーまたは右矢印)。
    pub fn move_pick_right(&mut self) {
        if self.is_closed {
            return;
        }
        if self.drive_template.is_some() {
            let step = 0.02 * self.tile_width as f64;
            let _ = self.drive_update(step, false);
        } else {
            let _ = self.session.update(&tick_frame(self.frame_tick, false));
            let pos = self.session.pick_position;
            self.session.set_pick_position(pos + 0.02);
        }
    }

    /// トルクを掛ける (E キーまたは Space キー)。
    /// ドライブ供給済みの場合は mouse_count = 0 で進め、現在位置に
    /// 対する停止角を確定させてから回転判定へ入る。
    /// 画面が閉じたら呼び出し側が探索モードへ戻す。
    pub fn apply_torque(&mut self, vm: &mut ScriptVm) {
        if self.is_closed {
            return;
        }
        let out = if self.drive_template.is_some() {
            self.drive_update(0.0, true)
        } else {
            self.session.update(&tick_frame(self.frame_tick, true))
        };
        if out.events.contains(&LockpickEvent::Opened) {
            self.on_unlocked(vm);
        } else if out.events.contains(&LockpickEvent::PickBroke) {
            self.on_pick_broken(vm);
        }
    }

    /// Force Lock を試みる (F キー)。
    pub fn force_lock(&mut self, vm: &mut ScriptVm) {
        if self.is_closed {
            return;
        }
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

    /// 中止して閉じる (T キーまたは Escape キー)。
    pub fn abort(&mut self) {
        if self.is_closed {
            return;
        }
        println!("[ロックピック] 中止しました。");
        self.is_closed = true;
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

//! 毎フレームのスクリプト駆動 (`GameState::update_scripts`)。
//!
//! `GameState::update` のスクリプト節 (時計進行・保留イベント消化・
//! モード別ディスパッチ) を切り出したもの。本番ループと回帰テストが
//! 同じ経路を通るよう、独立メソッドとして公開する。
//!
//! # メニュー一時停止 (原典の MenuMode 契約)
//!
//! 原典ではモーダルなメニューが開いている間、メインループは
//! GameMode ブロックを実行せず MenuMode ブロックだけを実行し、
//! ゲーム時計も進めない。キャラメイク系のゲートはこの一時停止を
//! 前提に組まれている (実データ: SCPT 0x0003A17C `CG00SCRIPT`):
//!
//! - 性別選択: ステージ 18 のタイマー満了で `setstage CG00 20 /
//!   set chooseSex to 1 / ShowMessage CG00ChooseSexMessage`。
//!   ステージ 20→22 自体はタイマー駆動のため、メッセージ表示中に
//!   GameMode が走り続けると選択前にステージが進んでしまう。
//!   メッセージが開いている間はタイマーが満了せず、
//!   `GetButtonPressed` のポーリングだけが意味を持つ。
//! - 名前入力 (`GetPlayerName`) とキャラメイク (`ShowRaceMenu`) も
//!   同じ契約で、メニューが閉じるまで後段ステージへ進まない。
//!   `ShowRaceMenu` 中の進行は MenuMode ブロック
//!   (`if getstage CG00 == 60: setstage CG00 61`) が担い、
//!   その先のタイマー連鎖はメニューを閉じてから再開する。
//!
//! 参照元: GECK Wiki `Begin MenuMode [MenuType]` / `GetButtonPressed`、
//! Fallout 3 実機のメニュー表示中ポーズ。

use crate::chargen_menu::ChargenMode;
use crate::GameState;

/// ポーズメニュー (StartMenu) 表示中に `open_menu_type` が返す
/// MenuMode 種別 (`Interface::eStartMenu = 1013`, `fallout/interface/interface.cpp:48`)。
pub const PAUSE_MENU_TYPE: u32 = 1013;

/// メッセージメニュー (MessageMenu) 表示中に `open_menu_type` が返す
/// MenuMode 種別 (`Interface::eMessageMenu = 1001`, `fallout/interface/interface.cpp:41`)。
pub const MESSAGE_MENU_TYPE: u32 = 1001;

/// V.A.T.S. メニュー (VATSMenu) 表示中に `dispatch_menu_mode_only` が渡す
/// MenuMode 種別 (`Interface::eVATSMenu = 1056`)。
pub const VATS_MENU_TYPE: u32 = 1056;

impl GameState {
    /// モーダルメニューが開いている場合、その MenuMode 種別を返す。
    ///
    /// 種別は fo3_ui の各メニュー状態クラスの実証定数:
    /// RaceSexMenu = 1036、名前入力 (TextEditMenu) = 1051、
    /// CharGenMenu = 1048、SPECIALBookMenu = 1060。
    /// メッセージボックスは種別を特定できないため 0 とし、
    /// 引数なしの MenuMode ブロックだけが入る。
    /// Pip-Boy 表示中も MenuMode になる (種別は
    /// [`crate::pipboy::PIPBOY_MENU_TYPE`]、固有番号は未確定シーム)。
    /// ポーズメニュー表示中も MenuMode になる (種別は
    /// [`PAUSE_MENU_TYPE`]、固有番号は未確定シーム)。
    /// 優先順位はキャラメイク > メッセージ > ポーズ > Pip-Boy:
    /// メッセージはポーズや Pip-Boy の上に重なるモーダルとして
    /// 扱い、ポーズは Pip-Boy より外側のシステムメニューとして
    /// 扱う。
    pub fn open_menu_type(&self) -> Option<u32> {
        // メニュー種別 ID は fo3_ui の各メニュー状態クラスの実証定数
        // (原典 RTTI 由来) に従う: RaceSexMenu 1036 / TextEditMenu
        // 1051 / CharGenMenu 1048 / SPECIALBookMenu 1060。旧値
        // (RaceSex 1007 = LoadingMenu の定数、NameInput 1011 =
        // 未同定) は実証定数と矛盾していた。CG00SCRIPT の MenuMode
        // ブロックは無引数のため従来も発火していたが、
        // Vault101ExitScript の `Begin MenuMode 1036` (RaceSexMenu
        // 表示中の Dad 更新) は 1007 では永遠に発火しなかった
        // (2026-12-16 GUI レーン是正)。
        match &self.chargen_menu.mode {
            ChargenMode::RaceSex { .. } => Some(1036),
            ChargenMode::NameInput { .. } => Some(1051),
            ChargenMode::SpecialBook(_) => Some(1060),
            ChargenMode::CharGenSpecial(_) | ChargenMode::CharGenTags(_) => Some(1048),
            ChargenMode::None => {
                if !self.vm.show_messages.is_empty() {
                    Some(MESSAGE_MENU_TYPE)
                } else if self.vm.pause_open {
                    Some(PAUSE_MENU_TYPE)
                } else if self.vm.pipboy_open {
                    Some(crate::pipboy::PIPBOY_MENU_TYPE)
                } else {
                    None
                }
            }
        }
    }

    /// 毎フレームのスクリプト評価を行う。
    ///
    /// 処理順序は原典メインループに倣う: フレームの経過時間を VM へ
    /// 渡し、(非メニュー区間でのみ) ゲーム時計を進め、保留中の
    /// イベントと変数更新をディスパッチャへ流してから、開いている
    /// メニューに応じたモードのブロックをディスパッチする。
    pub fn update_scripts(&mut self, dt: f32) {
        // 毎フレームごとのスクリプト評価 (GameMode / MenuMode 駆動)
        self.vm.delta_time = dt;

        let menu_type = self.open_menu_type();

        // ゲーム時計の進行 (Step 13): 原典メインループは非ポーズ区間で
        // 毎フレーム GameClock::Advance(GetDelta()) を呼ぶ
        // (FUN_006e28b0, f3blk_006e0000_o2.cpp 主ループ)。メニュー表示中は
        // 時計も止まるため、非メニュー区間でのみ進める。GameMode
        // ディスパッチに先行させるのは、時計を読むクエストスクリプトが
        // そのフレームの進行済み時刻を見る原典順序に合わせるため。
        if menu_type.is_none() {
            self.vm.advance_game_clock(dt);
        }

        let events: Vec<_> = self.vm.pending_events.drain(..).collect();
        for ev in events {
            self.dispatcher.push_event(ev);
        }
        let var_updates: Vec<_> = self.vm.pending_var_updates.drain(..).collect();
        for (form_id, var_name, value) in var_updates {
            if let Some(instance) = self.dispatcher.get_instance_mut(form_id) {
                instance.local_vars.insert(var_name.clone(), value as f64);
            }
        }

        match menu_type {
            Some(menu_type) => {
                self.dispatcher
                    .push_event(fo3_script::GameEvent::MenuMode { menu_type });
            }
            None => {
                self.dispatcher
                    .push_event(fo3_script::GameEvent::GameMode);
            }
        }
        let _ = self.dispatcher.process_queue(&mut self.vm);
        // XESP (有効化親) の実行時連動: このフレームの
        // Enable / Disable を子孫の無効集合へ反映する。
        // 実体化同期と次フレームのディスパッチャ・ゲートは
        // この結果を読む。
        self.vm.sync_xesp_states();
        self.sync_player_inventory_and_equipment_from_vm();
    }

    /// ワールド更新を凍結したまま指定種別の MenuMode ブロックのみを
    /// ディスパッチする (例: V.A.T.S. 選択中の `Begin MenuMode 1056`)。
    pub fn dispatch_menu_mode_only(&mut self, dt: f32, menu_type: u32) {
        self.vm.delta_time = dt;

        let events: Vec<_> = self.vm.pending_events.drain(..).collect();
        for ev in events {
            self.dispatcher.push_event(ev);
        }
        let var_updates: Vec<_> = self.vm.pending_var_updates.drain(..).collect();
        for (form_id, var_name, value) in var_updates {
            if let Some(instance) = self.dispatcher.get_instance_mut(form_id) {
                instance.local_vars.insert(var_name.clone(), value as f64);
            }
        }

        self.dispatcher
            .push_event(fo3_script::GameEvent::MenuMode { menu_type });
        let _ = self.dispatcher.process_queue(&mut self.vm);
        self.vm.sync_xesp_states();
        self.sync_player_inventory_and_equipment_from_vm();
    }
}

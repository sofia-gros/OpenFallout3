//! ボタン無しメッセージの TNAM 自動消去 (S16-TUTORIAL-HEAL 残存 (2))。
//!
//! # 意味論の根拠 (実データ実測、2026-12-16 GUI レーン + 本レーン)
//!
//! MESG の TNAM は表示秒数 (u32)。マージ済みマスター (GOTY 全 6 本)
//! のセンサスでは TNAM を持つ MESG は 157 件あり、ボタン付きは
//! 0 件だった。ボタン付きメッセージ (例: CG00ChooseSexMessage
//! 0x0005AD5C) には TNAM 自体が存在しない。よって原典の規則は
//! 「TNAM を持つボタン無しメッセージだけが、表示から TNAM 秒で
//! 自動消去される」。TNAM を持たないボタン無しメッセージ (実測
//! 379 件) は従来どおり決定キーで閉じるまで残る。
//!
//! 自動消去はボタン押下として数えない: `GetButtonPressed` は
//! 未押下 (-1) のままになる。提示側の手動消去 (ボタン無し
//! メッセージの決定キー、`fo3_game::window_input`) と同じ規約。
//!
//! # 状態の所有
//!
//! 経過時間の保持状態は提示側 (`fo3_game` の `GameSession`) が
//! 所有し、毎フレーム本モジュールの [`GameState::update_message_timer`]
//! へ渡す。`MaterializationState` と同じ継ぎ目方針で、`GameState`
//! 本体へフィールドを増やさない (構造体リテラルで構築する既存
//! テスト群を壊さないため)。

use crate::GameState;
use fo3_esm::records::MesgRecord;

/// メッセージタイマーの保持状態 (提示側が所有する)。
#[derive(Debug, Default)]
pub struct MessageTimer {
    /// 現在キュー先頭に表示されているメッセージの識別子。
    /// 先頭が変わったら経過時間をリセットする (手動消去で次の
    /// メッセージが繰り上がった場合も、そのメッセージ自身の
    /// 表示時間はそこから数え直す)。
    front: Option<String>,
    /// 先頭メッセージの表示経過秒数。
    elapsed: f32,
}

impl GameState {
    /// キュー内メッセージ識別子を MESG レコードへ解決する。
    ///
    /// スクリプトからの積まれ方は経路で異なる: SCDA 経由は
    /// FormID の 16 進文字列、テキスト経路は EDID。解決規則は
    /// 提示側 (`fo3_game` の render / window_input) と同一:
    /// EDID マップ (大文字化して引く) → 16 進 FormID → MESG マップ。
    /// 解決できない識別子 (エンジン内部マーカー等) は None。
    pub fn resolve_message(&self, msg_id: &str) -> Option<&MesgRecord> {
        self.master_context
            .mesg_edid_map
            .get(&msg_id.to_ascii_uppercase())
            .and_then(|fid| self.master_context.mesg_map.get(fid))
            .or_else(|| {
                let hex_str = msg_id.trim_start_matches("0x").trim_start_matches("0X");
                u32::from_str_radix(hex_str, 16)
                    .ok()
                    .and_then(|val| self.master_context.mesg_map.get(&fo3_esm::FormId(val)))
            })
    }

    /// 毎フレームのメッセージタイマー進行。
    ///
    /// キュー先頭のメッセージが「ボタン無し かつ TNAM あり」の
    /// 場合だけ経過時間を積み、TNAM 秒に達したら自動消去する
    /// (キュー先頭を取り除く)。ボタン付き・TNAM 無し・解決不能の
    /// メッセージはタイマーでは消えない。`dt` はそのフレームの
    /// 経過時間 (MenuMode 中も進む実時間。ゲーム時計は MenuMode 中
    /// 止まるため、表示時間は実時間で数える)。
    pub fn update_message_timer(&mut self, timer: &mut MessageTimer, dt: f32) {
        let Some(front) = self.vm.show_messages.first().cloned() else {
            timer.front = None;
            timer.elapsed = 0.0;
            return;
        };
        if timer.front.as_deref() != Some(front.as_str()) {
            timer.front = Some(front.clone());
            timer.elapsed = 0.0;
        }
        let Some(mesg) = self.resolve_message(&front) else {
            return;
        };
        if mesg.is_message_box() {
            return;
        }
        // 原典: ボタン無しメッセージ (HUD 通知) は TNAM 秒 (未設定時は既定 5 秒) で自動消去する。
        // 同一メッセージが連続して積まれている場合はまとめて除去する。
        let secs = mesg.display_time_secs.filter(|&s| s > 0).unwrap_or(5);
        timer.elapsed += dt;
        if timer.elapsed >= secs as f32 {
            while self
                .vm
                .show_messages
                .first()
                .is_some_and(|s| s.eq_ignore_ascii_case(&front))
            {
                self.vm.show_messages.remove(0);
            }
            timer.front = None;
            timer.elapsed = 0.0;
        }
    }
}

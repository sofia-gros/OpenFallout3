//! HUD コーナー通知の表示状態 (提示側の保持物、S-HUD-1 (a))。
//!
//! 中核から届いた通知 ([`HudNotification`]) を表示順に保持し、
//! 経過時間から各通知の不透明度を決める。タイルへの実体化は
//! [`crate::hud_presenter`] が担い、本モジュールは時間と順序だけを
//! 持つ (実データなしで単体検証できるよう分離した)。
//!
//! 寿命規則の根拠と限界:
//! - 受け皿テンプレート (hudtemplates.xml の
//!   template_message_bracket / template_message_icon /
//!   template_justify_left_text) は全て alpha 0・不可視で定義され、
//!   コードがフェードインさせる前提であることは出荷 XML から
//!   読める。フェード所要時間は HUD ルートの名前付きトレイト
//!   `_FadeSpeed` = 0.5 (hud_main_menu.xml) を「フェード 1 回の
//!   所要秒数」と読んで使う (この解釈は exe 側で未検証 —
//!   SEAMS.md S-HUD-1 残件)。
//! - 表示保持時間そのものは出荷 XML / GMST のどちらにも無く、
//!   原典 exe 側の定数は未到達である。したがって保持時間は
//!   本モジュールのシーム定数 [`MESSAGE_HOLD_SECS`] として
//!   分離する (値を原典と偽らない)。

use fo3_engine::hud_state::HudNotification;

/// コーナー通知の保持時間 (秒)。原典 exe 側の表示時間定数は
/// 未到達のため、シームとして分離した値 (SEAMS.md S-HUD-1 残件)。
pub const MESSAGE_HOLD_SECS: f32 = 4.0;

/// フェード所要時間の既定値 (秒)。出荷 hud_main_menu.xml の
/// ルートトレイト `_FadeSpeed` = 0.5 と同値。提示器が XML を
/// 読めた場合はそちらの値で上書きする。
pub const MESSAGE_FADE_SECS_DEFAULT: f32 = 0.5;

/// 表示中のコーナー通知 1 件。
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveHudMessage {
    /// 表示本文。
    pub text: String,
    /// アイコンのテクスチャパス (供給元がある場合のみ)。
    pub icon: Option<String>,
    /// 表示開始からの経過秒数。
    pub age_secs: f32,
}

impl ActiveHudMessage {
    /// 現在の不透明度 (0.0..=1.0)。フェードイン → 保持 →
    /// フェードアウトの線形ランプ。
    pub fn alpha(&self, fade_secs: f32) -> f32 {
        let total = fade_secs * 2.0 + MESSAGE_HOLD_SECS;
        if self.age_secs >= total {
            return 0.0;
        }
        let fade_in = if fade_secs > 0.0 {
            (self.age_secs / fade_secs).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let fade_out = if fade_secs > 0.0 {
            ((total - self.age_secs) / fade_secs).clamp(0.0, 1.0)
        } else {
            1.0
        };
        fade_in.min(fade_out)
    }

    /// 寿命 (フェード込みの総表示時間) を過ぎたか。
    pub fn expired(&self, fade_secs: f32) -> bool {
        self.age_secs >= fade_secs * 2.0 + MESSAGE_HOLD_SECS
    }
}

/// コーナー通知の表示リスト (表示順 = 投入順)。
#[derive(Debug, Default)]
pub struct HudMessageDisplay {
    messages: Vec<ActiveHudMessage>,
    /// フェード所要時間 (秒)。提示器が XML の `_FadeSpeed` で更新する。
    pub fade_secs: f32,
}

impl HudMessageDisplay {
    /// 新しい表示リストを生成する (フェードは既定値)。
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            fade_secs: MESSAGE_FADE_SECS_DEFAULT,
        }
    }

    /// 中核から届いた通知を表示順のまま末尾へ取り込む。
    pub fn ingest(&mut self, news: &[HudNotification]) {
        for n in news {
            self.messages.push(ActiveHudMessage {
                text: n.text.clone(),
                icon: n.icon.clone(),
                age_secs: 0.0,
            });
        }
    }

    /// 全通知の経過時間を進め、寿命を過ぎたものを落とす。
    pub fn advance(&mut self, dt: f32) {
        for m in &mut self.messages {
            m.age_secs += dt;
        }
        let fade = self.fade_secs;
        self.messages.retain(|m| !m.expired(fade));
    }

    /// 表示上限を超えた分、古いものから落とす (新しいものを残す)。
    pub fn trim_to_newest(&mut self, max_visible: usize) {
        if self.messages.len() > max_visible {
            let drop = self.messages.len() - max_visible;
            self.messages.drain(..drop);
        }
    }

    /// 表示中の通知列 (表示順)。
    pub fn active(&self) -> &[ActiveHudMessage] {
        &self.messages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notif(text: &str) -> HudNotification {
        HudNotification {
            text: text.to_string(),
            icon: None,
            enqueued_frame: 0,
        }
    }

    /// 投入順がそのまま表示順になる。
    #[test]
    fn ingest_preserves_order() {
        let mut d = HudMessageDisplay::new();
        d.ingest(&[notif("first"), notif("second")]);
        d.ingest(&[notif("third")]);
        let texts: Vec<&str> = d.active().iter().map(|m| m.text.as_str()).collect();
        assert_eq!(texts, ["first", "second", "third"]);
    }

    /// フェードイン → 保持 (alpha 1) → フェードアウト → 消滅。
    #[test]
    fn alpha_ramps_and_expires() {
        let mut d = HudMessageDisplay::new();
        d.ingest(&[notif("msg")]);
        assert_eq!(d.active()[0].alpha(d.fade_secs), 0.0);
        d.advance(0.25);
        let a = d.active()[0].alpha(d.fade_secs);
        assert!(a > 0.0 && a < 1.0, "fade-in midpoint: {a}");
        d.advance(0.25);
        assert_eq!(d.active()[0].alpha(d.fade_secs), 1.0);
        // フェードアウト区間 (保持 4.0 + フェードイン 0.5 の後、
        // 4.5..5.0 秒) の中ほどへ進める。
        d.advance(MESSAGE_HOLD_SECS + 0.25);
        let a = d.active()[0].alpha(d.fade_secs);
        assert!((a - 0.5).abs() < 1e-6, "fade-out: {a}");
        // 寿命を過ぎたら落ちる。
        d.advance(1.0);
        assert!(d.active().is_empty());
    }

    /// 上限を超えたら古いものから落ち、新しいものが残る。
    #[test]
    fn trim_keeps_newest() {
        let mut d = HudMessageDisplay::new();
        d.ingest(&[notif("a"), notif("b"), notif("c")]);
        d.trim_to_newest(2);
        let texts: Vec<&str> = d.active().iter().map(|m| m.text.as_str()).collect();
        assert_eq!(texts, ["b", "c"]);
    }
}

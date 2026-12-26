//! HUD の状態そのもの (提示ではなく状態の出所) — S-HUD-1 の配線。
//!
//! 本モジュールは「状態は実在するが殻へ届いていない」HUD 要素の
//! 中核側の受け渡しを担う:
//!
//! - コーナー通知 (hud_main_menu.xml の Messages 分岐): クエスト
//!   通知は `QuestManager::notifications` に積まれるが、従来は
//!   `GameState::update` がログへ drain するだけで殻へ渡らなかった。
//!   [`GameState::collect_hud_notifications`] が表示順のまま
//!   [`HudNotificationQueue`] へ移す。キューの所有は提示側
//!   (`GameSession`) で、毎フレーム [`FrameSeams`] 経由で渡る
//!   (`MaterializationState` / `MessageTimer` と同じ継ぎ目方針。
//!   `GameState` 本体へフィールドを増やさない)。
//! - プレイヤーの体力 / AP / 部位状態: [`player_vitals`] が VM の
//!   アクター値ストアから実値を読む。読み取り規約は本コード
//!   ベースの既存規約に合わせる (下記参照)。
//!
//! 参照元:
//! - `menus/main/hud_main_menu.xml` (Fallout - Misc.bsa): Messages
//!   分岐 (460x90) と受け皿テンプレート群 (prefabs/hudtemplates.xml
//!   の template_message_bracket / template_message_icon /
//!   template_justify_left_text。いずれも alpha 0・不可視で定義され、
//!   コードがフェードインさせる前提)。
//! - SCDA fn 431 GetHealthPercentage の規約 (fo3_script::scda):
//!   Health AV 未記録 = 満タン (既定最大 100 に対する現在値 100)。
//! - AP 最大値: `fo3_esm::actor_values::AvFormulaConstants` の
//!   GMST 式 (fAVDActionPointsBase + fAVDActionPointsMult x 敏捷)。
//!   Pip-Boy ステータス供給 (fo3_game::pipboy_wiring) と同一規約。
//! - 部位状態 AV (25..=31) の未記録既定値 100.0:
//!   fo3_script::scda の `unset_actor_value_default`。

use std::collections::VecDeque;

use fo3_esm::actor_values::AvFormulaConstants;
use fo3_script::PLAYER_REF_ID;
use fo3_esm::FormId;

use crate::GameState;

pub mod branches;
pub use branches::{
    hud_compass, hud_enemy_health, hud_info_prompt, hud_sneak, CompassMark, CompassMarkKind,
    HudCompass, HudEnemyHealth, HudInfoPrompt, HudSneak, COMPASS_WIDTH_PX,
};

/// プレイヤー参照 (AV ストアのキー)。
const PLAYER: FormId = FormId(PLAYER_REF_ID);

/// HUD コーナー通知 1 件 (中核から殻への受け渡し単位)。
///
/// アイコンは現行の生産者 (クエスト通知) が持たないため None。
/// 供給元が現れた生産者 (MESG の ICON 等) のために欄だけ用意する
/// (アイコン選択規則そのものは原典 exe 側で未到達 — SEAMS.md
/// S-HUD-1 残件)。
#[derive(Debug, Clone, PartialEq)]
pub struct HudNotification {
    /// 表示本文 (生産者の書式そのまま)。
    pub text: String,
    /// アイコンのテクスチャパス (供給元がある場合のみ)。
    pub icon: Option<String>,
    /// 中核フレーム番号での投入時刻 (表示順の保存と経過判定用)。
    pub enqueued_frame: u64,
}

/// コーナー通知の受け渡しキュー。所有は提示側 (`GameSession`)、
/// 中核は [`FrameSeams`](crate::frame::FrameSeams) 経由で借りて
/// 投入し、提示側が描画フレームで取り出す。
#[derive(Debug, Default)]
pub struct HudNotificationQueue {
    queue: VecDeque<HudNotification>,
}

impl HudNotificationQueue {
    /// 通知を 1 件、表示順 (FIFO) の末尾へ積む。
    pub fn enqueue(&mut self, text: String, icon: Option<String>, frame: u64) {
        self.queue.push_back(HudNotification {
            text,
            icon,
            enqueued_frame: frame,
        });
    }

    /// 積まれた通知を全て表示順に取り出す (提示側の毎フレーム処理)。
    pub fn drain_new(&mut self) -> Vec<HudNotification> {
        self.queue.drain(..).collect()
    }

    /// 未処理の通知数。
    pub fn len(&self) -> usize {
        self.queue.len()
    }

    /// 未処理の通知が無いか。
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}

impl GameState {
    /// クエスト通知を殻向けキューへ移す (S-HUD-1 (a))。
    ///
    /// `QuestManager::notifications` を表示順のまま drain し、
    /// 従来どおりログにも残したうえで `out` へ投入する。
    /// `GameState::update` が毎フレーム継ぎ目経由で呼ぶ。
    pub fn collect_hud_notifications(&mut self, out: &mut HudNotificationQueue) {
        for notif in self.vm.quest_manager.notifications.drain(..) {
            println!("[HUD通知] {}", notif);
            out.enqueue(notif, None, self.frame_count);
        }
    }
}

/// プレイヤーの体力 / AP / 部位状態のスナップショット (HUD 供給値)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerVitals {
    /// 現在の体力 (Health AV。未記録 = 100)。
    pub hp_current: f32,
    /// 体力の最大値 (fn 431 規約の既定最大 100)。
    pub hp_max: f32,
    /// 現在の AP (ActionPoints AV。未記録 = 最大値)。
    pub ap_current: f32,
    /// AP の最大値 (GMST 式: 基礎 + 倍率 x 敏捷)。
    pub ap_max: f32,
    /// 部位状態 AV (25..=31: 知覚 / 耐久 / 左攻撃 / 右攻撃 /
    /// 左移動 / 右移動 / 脳)。未記録 = 100。
    pub limb_condition: [f32; 7],
}

impl PlayerVitals {
    /// 体力の割合 (0.0..=1.0)。メーター幅の駆動用。
    pub fn hp_fraction(&self) -> f32 {
        if self.hp_max > 0.0 {
            (self.hp_current / self.hp_max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// AP の割合 (0.0..=1.0)。メーター幅の駆動用。
    pub fn ap_fraction(&self) -> f32 {
        if self.ap_max > 0.0 {
            (self.ap_current / self.ap_max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// プレイヤーの AV を読む。読み取り先は二重書き原則で同期される
/// 2 つのストア: SCDA 経路が書く `actor_values_by_index` を優先し、
/// 無ければテキスト経路が書く locals ミラー
/// (`{player}.av.<名前小文字>`) を引く。どちらにも無ければ None。
/// (二重書きの原則は chargen 確定時 AV 書き込みと
/// `ScriptVm::reward_karma` の doc が根拠。)
fn player_av(game: &GameState, index: u32, name: &str) -> Option<f32> {
    if let Some(v) = game
        .vm
        .actor_values_by_index
        .get(&PLAYER)
        .and_then(|m| m.get(&(index as u16)))
    {
        return Some(*v as f32);
    }
    let key = format!("{:08X}.av.{}", PLAYER.0, name);
    game.vm.locals.get(&key).map(|v| *v as f32)
}

/// プレイヤーの体力 / AP / 部位状態を実ゲーム状態から組む。
///
/// 規約 (モジュール冒頭参照): 体力は未記録 = 満タン (100/100)、
/// AP 最大値は GMST 式、AP 現在値は未記録 = 最大値、部位状態は
/// 未記録 = 100。エンジン戦闘体力と AV ストアの同期そのものは
/// 既存シーム (S16-TUTORIAL-HEAL 残件) のままで、本関数は
/// ストアの現在値をそのまま供給する。
pub fn player_vitals(game: &GameState) -> PlayerVitals {
    let k = AvFormulaConstants::from_gmst(&game.master_context.gmst_map);

    let hp_current = player_av(game, 16, "health").unwrap_or(100.0);
    let agility = player_av(game, 10, "agility").unwrap_or(0.0);
    let ap_max = k.action_points_base + k.action_points_mult * agility;
    let ap_current = player_av(game, 12, "actionpoints").unwrap_or(ap_max);

    let mut limb_condition = [100.0f32; 7];
    for (i, (index, name)) in LIMB_CONDITION_AVS.iter().enumerate() {
        limb_condition[i] = player_av(game, *index, name).unwrap_or(100.0);
    }

    PlayerVitals {
        hp_current,
        hp_max: 100.0,
        ap_current,
        ap_max,
        limb_condition,
    }
}

/// 部位状態 AV の (インデックス, locals ミラー名) 対応。
/// 参照元: `fo3_esm::actor_values::AV_INDEX_TABLE` (25..=31)。
const LIMB_CONDITION_AVS: [(u32, &str); 7] = [
    (25, "perceptioncondition"),
    (26, "endurancecondition"),
    (27, "leftattackcondition"),
    (28, "rightattackcondition"),
    (29, "leftmobilitycondition"),
    (30, "rightmobilitycondition"),
    (31, "braincondition"),
];

/// HUD の装備武器・残弾・耐久度 (CND) スナップショット。
/// 参照元: `menus/main/hud_main_menu.xml` (`ActionPoints` 分岐)。
#[derive(Debug, Clone, PartialEq)]
pub struct HudWeaponStatus {
    /// 装備中武器の FormID。
    pub weapon_id: FormId,
    /// 装備中武器の耐久度割合 (`0.0..=1.0`)。
    pub condition: f32,
    /// 弾薬使用武器の `(装填中弾数, 予備弾数)`。弾薬不要武器は `None`。
    pub ammo: Option<(u32, u32)>,
    /// 抜刀中フラグ (`player.attack.is_drawn()`)。
    pub weapon_drawn: bool,
}

/// 装備中武器の HUD 表示用スナップショットを構築する。
/// 未装備または武器レコード未解決の場合は `None`。
pub fn hud_weapon_status(game: &GameState) -> Option<HudWeaponStatus> {
    let weapon_id = game.combat.equipped_player_weapon()?;
    let rec = game.master_context.weapon_map.get(&weapon_id)?;
    let condition = game.inventory.get_condition(weapon_id);
    let weapon_drawn = game.player.attack.is_drawn();
    let ammo = rec.ammo_id.filter(|id| id.0 != 0).map(|ammo_id| {
        let total = game.inventory.get_count(ammo_id);
        let loaded = game.player.attack.loaded_ammo.min(total);
        let reserve = total.saturating_sub(loaded);
        (loaded, reserve)
    });
    Some(HudWeaponStatus {
        weapon_id,
        condition,
        ammo,
        weapon_drawn,
    })
}

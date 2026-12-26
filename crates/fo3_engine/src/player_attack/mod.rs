//! プレイヤー攻撃アニメーションの駆動 (S-PLR-4/5/6)。
//!
//! 左クリックの即時解決だったプレイヤー攻撃を、出荷 KF の
//! テキストキーが決める時刻へ同期させる機構。装備武器の正本は
//! S-MF-1 の `CombatResolver::PlayerEquipment` で、スクリプト VM の
//! 装備ストアは後方互換の解決先としてだけ読む (接続点の詳細は
//! `driver` の冒頭参照)。
//!
//! 状態は `GameState` ではなく `PlayerController` に置く。
//! GameState は本番・テスト双方で多数の構造体リテラル構築があり、
//! フィールド追加の影響が全域へ及ぶため、単一コンストラクタを持つ
//! プレイヤー所有構造体へ寄せた。

pub mod actions;
pub mod attach;
pub mod clips;
pub mod driver;
pub mod phases;

use std::collections::HashMap;
use std::sync::Arc;

use fo3_esm::FormId;

use clips::LoadedClip;

pub use driver::tick_player_attack;

/// 一人称腕へ追加した武器メッシュの記録。
///
/// シーン再構築でメッシュインデックスが変わるため、同一性は
/// インデックスではなく (ボーン名, メッシュ名) で保持する。
#[derive(Clone, Debug)]
pub struct ArmsWeaponAttach {
    /// 装着した武器。
    pub weapon: FormId,
    /// 武器部品のアタッチ先ボーン。
    pub bone: String,
    /// 追加した全メッシュ名。
    pub mesh_names: Vec<String>,
    /// 剛体登録の (ボーン名, メッシュ名) 一覧。
    pub rigid_entries: Vec<(String, String)>,
}

/// 攻撃駆動の位相。
#[derive(Clone, Debug)]
pub enum PlayerAttackPhase {
    /// 待機。ブロック保持中は `block_active` が別に立つ。
    Idle,
    /// 近接の押し続け判定 (強攻撃へ入るまでの保留)。
    Windup {
        /// 経過秒数。
        elapsed: f32,
        /// 対象武器 (None は素手)。
        weapon: Option<FormId>,
    },
    /// 抜刀クリップ再生中。
    Drawing {
        /// 経過秒数。
        elapsed: f32,
        /// 総秒数。
        total: f32,
        /// Attach キーの発火秒数。
        attach_at: Option<f32>,
        /// Attach を適用済みか。
        attach_applied: bool,
        /// 抜く武器。
        weapon: FormId,
    },
    /// 納刀クリップ再生中。
    Holstering {
        /// 経過秒数。
        elapsed: f32,
        /// 総秒数。
        total: f32,
        /// Detach キーの発火秒数。
        detach_at: Option<f32>,
        /// Detach を適用済みか。
        detach_applied: bool,
        /// 納める武器。
        weapon: FormId,
        /// 納刀後に続けて抜く武器。
        then_draw: Option<FormId>,
    },
    /// 攻撃クリップ再生中。
    Attacking {
        /// 経過秒数。
        elapsed: f32,
        /// 総秒数。
        total: f32,
        /// Hit キーの発火秒数。
        hit_at: Option<f32>,
        /// 打撃を解決済みか。
        hit_done: bool,
        /// 攻撃した武器 (None は素手)。
        weapon: Option<FormId>,
        /// 強攻撃か。
        power: bool,
    },
    /// リロードクリップ再生中。弾薬移転は完了時に行う
    /// (出荷リロード KF に装填キー実在せず、Sound キーのみ)。
    Reloading {
        /// 経過秒数。
        elapsed: f32,
        /// 総秒数。
        total: f32,
        /// リロード中の武器。
        weapon: FormId,
    },
    /// ブロック被弾クリップ再生中。
    BlockHit {
        /// 経過秒数。
        elapsed: f32,
        /// 総秒数。
        total: f32,
    },
}

/// プレイヤー攻撃アニメーションの保持状態。
pub struct PlayerAttackState {
    /// 現在の位相。
    pub phase: PlayerAttackPhase,
    /// 武器を抜いているか。素手は常に true として扱う。
    pub drawn: bool,
    /// 装備変化検出を初期化済みか。
    pub initialized: bool,
    /// 前回観測した装備武器。
    pub equipped_seen: Option<FormId>,
    /// 弾倉を保持している武器。
    pub loaded_weapon: Option<FormId>,
    /// 現在の装填数。
    pub loaded_ammo: u32,
    /// KF パス → 読み込み済みクリップのキャッシュ (失敗も保持)。
    pub clips: HashMap<String, Option<Arc<LoadedClip>>>,
    /// 前フレームの攻撃ボタン。
    pub prev_attack_down: bool,
    /// 前フレームのブロックボタン。
    pub prev_block_down: bool,
    /// 前フレームの ReadyWeapon ボタン。
    pub prev_ready_down: bool,
    /// ReadyWeapon の保持秒数。
    pub ready_held_secs: f32,
    /// この押下で長押しリロードを消費済みか。
    pub ready_consumed: bool,
    /// 通常攻撃バリエーションの回転位置。
    pub variant_cursor: usize,
    /// 三人称アクターへ本機構が適用したクリップ名。
    pub applied_third_clip: Option<String>,
    /// 一人称腕アクターへ本機構が適用したクリップ名。
    pub applied_arms_clip: Option<String>,
    /// 抜刀完了後に攻撃を予約しているか。
    pub pending_attack: bool,
    /// ブロック保持クリップを適用中か。
    pub block_active: bool,
    /// 直近に観測したプレイヤー体力 AV (ブロック被弾検出用)。
    pub last_player_health: Option<f64>,
    /// 装備中武器がアイアンサイト構え可能な銃器 (`EWeaponType` 3..=9) か。
    pub can_iron_sights: bool,
    /// 一人称腕へ追加した武器の記録。
    pub attach_1p: Option<ArmsWeaponAttach>,
}

impl Default for PlayerAttackState {
    fn default() -> Self {
        Self {
            phase: PlayerAttackPhase::Idle,
            drawn: false,
            initialized: false,
            equipped_seen: None,
            loaded_weapon: None,
            loaded_ammo: 0,
            clips: HashMap::new(),
            prev_attack_down: false,
            prev_block_down: false,
            prev_ready_down: false,
            ready_held_secs: 0.0,
            ready_consumed: false,
            variant_cursor: 0,
            applied_third_clip: None,
            applied_arms_clip: None,
            pending_attack: false,
            block_active: false,
            last_player_health: None,
            can_iron_sights: false,
            attach_1p: None,
        }
    }
}

impl PlayerAttackState {
    /// 待機位相かどうか。
    pub fn is_idle(&self) -> bool {
        matches!(self.phase, PlayerAttackPhase::Idle)
    }

    /// 装填数をテスト／提示側から読むためのアクセサ。
    pub fn loaded_ammo(&self) -> u32 {
        self.loaded_ammo
    }

    /// 抜刀済みかどうかを読むためのアクセサ。
    pub fn is_drawn(&self) -> bool {
        self.drawn
    }
}

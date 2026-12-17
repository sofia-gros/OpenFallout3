//! V.A.T.S. (Vault-Tec Assisted Targeting System) の状態機械と
//! カメラ状態。
//!
//! 原典の機構 (逆コンパイル写し `f3_decomp` と出荷 ESM の実測):
//! - 入場/選択/再生の 3 相。選択中はワールドがほぼ静止し、再生中は
//!   プレイヤー時間基準で世界が `fVATSPlayerTimeUpdateMult` (ESM 実測 6)
//!   倍遅く進む。予約動作の間隔は `fVATSPlaybackDelay` (0.17 秒)。
//!   再生中のプレイヤー被ダメージ倍率は `fVATSPlayerDamageMult`
//!   (ESM 実測 0.1、exe 既定 1.0 を上書き)。
//! - AP: 最大値は `fo3_combat::vats::max_action_points`
//!   (fAVDActionPointsBase 65 + fAVDActionPointsMult 2 × AGI)。
//!   選択中はプレイヤー AV を直接減らさず、メニュー側の仮想プール
//!   (`m_fOverrideActionPoints`、写し f3blk_00680000_o2.cpp の
//!   VATSMenu 更新関数) で予約分を管理し、実 AV の消費は各動作の
//!   実行時点で起きる。取消しは仮想プールの復元のみで実 AV に
//!   触れない (同関数の費用検査が仮想プールに対して行われる)。
//! - 部位別命中率: VATSMenu の命中率計算 (写し同ファイル
//!   `Menu::FUN_0068f570`) が部位 (Chance) ごとに
//!   `FUN_005830a0` (= ポートの `fo3_combat::hit::vats_hit_chance`)
//!   を呼ぶ。bound は対象アクターのバウンド
//!   (`FUN_004e7d40() * 2`、FUN_004e7d40 = OBND 対角長 ×
//!   DAT_00db7de8)、damage 引数には部位の Chance.weight
//!   (= BPTD の被弾率 to_hit_chance / 100) が渡る。
//! - カメラ: ポーズカメラ関数 `FUN_0077d670` の分岐 (a)
//!   (`Vats` オブジェクト `DAT_0108d098` の GetMode() == 4) が
//!   V.A.T.S. カメラで、位置は平滑化済み三人称点 `DAT_0107baa8`、
//!   向きは対象への注視 (FUN_007cf390) + 保存済みオフセット回転。
//!   本ポートでは平滑化済み三人称点の供給元が現行カメラ
//!   (`PlayerCamera::current_eye`) であり、S17-8 のポーズカメラ
//!   再構成が入った時点で同点の正規供給へ差し替える (接続点は
//!   `VatsCameraState::update` の引数)。
//!
//! 状態の所有は提示側 (`GameSession`) で、毎フレーム
//! `FrameSeams::vats` 経由で中核の更新へ渡る
//! (`MaterializationState` と同じ継ぎ目方式)。駆動は
//! [`crate::vats_control`] の `GameState` 実装が担う。

use fo3_combat::{BodyPartTarget, CombatSettings, GlobalRng, WeaponAttack};
use fo3_esm::FormId;
use glam::Vec3;

/// V.A.T.S. の相。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VatsPhase {
    /// 非アクティブ (通常プレイ)。
    Inactive,
    /// 対象・部位の選択中。ワールドは静止する。
    Selecting,
    /// 予約列の再生中。世界は時間倍率で減速する。
    Playback,
}

/// 部位 1 件分の選択情報 (BPTD の 1 部位 + 実測命中率)。
#[derive(Clone, Debug)]
pub struct VatsPartInfo {
    /// 部位名 (BPTN。表示名 `_LimbName` の供給元)。
    pub name: String,
    /// ターゲット名 (BPNT)。
    pub target_name: String,
    /// ノード名 (BPNN。画面投影アンカーの解決キー)。
    pub node_name: String,
    /// 部位の戦闘解決入力 (ダメージ倍率・被弾率・部位 AV)。
    pub target: BodyPartTarget,
    /// 命中率 (0..1)。表示文字列と再生時の抽選で共有する。
    pub chance: f32,
    /// 部位コンディション (0..1、メーター `_MeterPercent` の供給元)。
    /// 部位プールに対する残量で、原典の部位体力割合
    /// (BPTD health_percent で配分される部位プール) に対する
    /// 蓄積ダメージの残りとして中核の戦闘状態から算出する。
    pub condition_percent: f32,
}

/// 対象 1 体分の選択情報。
#[derive(Clone, Debug)]
pub struct VatsTargetInfo {
    /// 配置参照 (REFR/ACHR) の FormID 数値。
    pub ref_id: u32,
    /// ベースオブジェクトの FormID。
    pub base_id: FormId,
    /// 表示名 (FULL、無ければ EDID)。
    pub name: String,
    /// 足元ピボットのワールド位置。
    pub position: Vec3,
    /// アクターの高さ (注視点と投影アンカーの算出用)。
    pub height: f32,
    /// プレイヤーからの距離 (FUN_007b8c50 相当)。
    pub distance: f32,
    /// 命中率計算の bound (OBND 対角長。モジュール冒頭参照)。
    pub bound_size: f32,
    /// 部位一覧 (解決できない場合は全体 1 件のみ、target は None 側で扱う)。
    pub parts: Vec<VatsPartInfo>,
    /// 部位が解決できなかった対象か (NPC_ の種族 BPTD 未解決、
    /// 既存シーム S-gunhit-npc-bptd と同根)。この場合の予約は
    /// 部位なし (全体) 攻撃になる。
    pub parts_unresolved: bool,
    /// 体力割合 (0..1、EnemyHealth メーターの供給元)。
    pub health_ratio: f32,
}

/// 予約済み動作 1 件 (原典の Command: 対象 + 部位 AV + AP 費用 +
/// 発射数を持つ、写し f3blk_00680000_o2.cpp の `Command` 構造)。
#[derive(Clone, Debug)]
pub struct QueuedVatsAction {
    /// 対象の配置参照 FormID 数値。
    pub target_ref: u32,
    /// 対象のベース FormID。
    pub target_base: FormId,
    /// 狙う部位 (部位未解決対象では None = 全体)。
    pub part: Option<BodyPartTarget>,
    /// 部位の表示名 (予約列の文字列生成用)。
    pub part_name: String,
    /// 予約時点の装備武器スナップショット。
    pub weapon: WeaponAttack,
    /// AP 費用 (`fo3_combat::vats::attack_ap_cost`)。
    pub ap_cost: f32,
    /// 予約時点の表示命中率 (0..1)。
    pub chance: f32,
    /// 予約列の表示文字列 (対象名 - 部位名で合成。原典の
    /// 予約列文字列はクラス供給で、合成規則は提示側の領分)。
    pub label: String,
}

/// 再生で解決した動作 1 件の結果 (提示側のフィードバックと
/// テストの検証用)。
#[derive(Clone, Debug)]
pub struct VatsShotResult {
    /// 対象の配置参照 FormID 数値。
    pub target_ref: u32,
    /// 狙った部位の部位 AV (全体攻撃は None)。
    pub part_av: Option<i8>,
    /// 命中したか (抽選結果。対象消滅時は false で damage 0)。
    pub hit: bool,
    /// 抽選に使った命中率 (0..1)。
    pub chance: f32,
    /// 与えたダメージ (戦闘解決の実測値)。
    pub damage: f32,
    /// この動作で対象が死亡したか。
    pub killed: bool,
}

/// V.A.T.S. カメラ状態 (FUN_0077d670 分岐 (a) = モード 4)。
///
/// 位置は平滑化済み三人称点、注視は対象のバウンド中心。
/// 平滑化そのものは供給側 (現行は `PlayerCamera`) の責務であり、
/// 本構造は「モード 4 の間はこの視点を使う」という状態だけを持つ。
#[derive(Clone, Debug, Default)]
pub struct VatsCameraState {
    /// カメラ視点 (ワールド)。
    pub eye: Vec3,
    /// 注視点 (ワールド)。
    pub look_at: Vec3,
    /// 有効な視点が供給されたか。
    pub active: bool,
}

impl VatsCameraState {
    /// 三人称点と対象位置からカメラ状態を更新する。
    ///
    /// `third_person_point` が原典の `DAT_0107baa8` (平滑化済み
    /// 三人称点) に相当する供給点。注視点は対象の幾何中心
    /// (足元ピボット + 高さの半分) — 原典の FUN_007cf390 が
    /// 対象バウンドから求める注視点の、本ポートの配置データ
    /// (足元位置 + 高さ) での等価点。
    pub fn update(&mut self, third_person_point: Vec3, target_position: Vec3, target_height: f32) {
        self.eye = third_person_point;
        self.look_at = target_position + Vec3::new(0.0, 0.0, target_height * 0.5);
        self.active = true;
    }

    /// カメラ状態を無効化する (退出時)。
    pub fn clear(&mut self) {
        self.active = false;
    }
}

/// V.A.T.S. 状態機械の保持状態。所有は提示側、駆動は中核。
pub struct VatsState {
    /// 現在の相。
    pub phase: VatsPhase,
    /// 選択可能な対象 (距離順)。
    pub targets: Vec<VatsTargetInfo>,
    /// 現在フォーカス中の対象 index。
    pub current_target: usize,
    /// 現在フォーカス中の部位 index (対象ごとではなく現在の選択)。
    pub current_part: usize,
    /// 予約列。
    pub queue: Vec<QueuedVatsAction>,
    /// 選択中の仮想 AP プール (m_fOverrideActionPoints)。
    /// 入場時にプレイヤーの実 AP で初期化され、予約で減り、
    /// 取消し (1 件戻し) で戻る。実 AV は再生の実行時点で消費する。
    pub ap_override: f32,
    /// 入場時点の最大 AP (メーター割合の分母)。
    pub ap_max: f32,
    /// 再生で解決した動作の結果 (入場ごとに消去)。
    pub resolved: Vec<VatsShotResult>,
    /// カメラ状態 (モード 4)。
    pub camera: VatsCameraState,
    /// 入場時点の戦闘設定 (GMST 解決済み)。時間倍率・被ダメージ
    /// 倍率・再生間隔の供給元。
    pub settings: Option<CombatSettings>,
    /// 直前にスキャン完了した対象の参照 (原典の静的保持
    /// DAT_01077500 に対応)。同一対象の再取得では部位の
    /// フォーカスが復元される (FUN_006931c0)。
    pub last_target_ref: Option<u32>,
    /// 直前のフォーカス部位の AV 番号 (原典の DAT_00f70a50)。
    pub last_part_av: Option<i8>,
    /// 再生タイマ (実時間の累積)。
    playback_timer: f32,
    /// 再生中の次動作 index。
    playback_index: usize,
    /// 命中抽選の乱数 (原典の大域 RNG と同じ生成器)。
    rng: GlobalRng,
}

impl Default for VatsState {
    fn default() -> Self {
        Self::new()
    }
}

impl VatsState {
    /// 空の状態 (非アクティブ)。
    pub fn new() -> Self {
        Self {
            phase: VatsPhase::Inactive,
            targets: Vec::new(),
            current_target: 0,
            current_part: 0,
            queue: Vec::new(),
            ap_override: 0.0,
            ap_max: 0.0,
            resolved: Vec::new(),
            camera: VatsCameraState::default(),
            settings: None,
            last_target_ref: None,
            last_part_av: None,
            playback_timer: 0.0,
            playback_index: 0,
            rng: GlobalRng::new(),
        }
    }

    /// V.A.T.S. が開いているか (選択中または再生中)。
    pub fn is_active(&self) -> bool {
        self.phase != VatsPhase::Inactive
    }

    /// 選択中か (ワールド凍結の条件)。
    pub fn is_selecting(&self) -> bool {
        self.phase == VatsPhase::Selecting
    }

    /// 再生中か (時間減速と被ダメージ倍率の条件)。
    pub fn is_playback(&self) -> bool {
        self.phase == VatsPhase::Playback
    }

    /// 現在フォーカス中の対象。
    pub fn current_target(&self) -> Option<&VatsTargetInfo> {
        self.targets.get(self.current_target)
    }

    /// 現在フォーカス中の部位。
    pub fn current_part(&self) -> Option<&VatsPartInfo> {
        self.current_target()
            .and_then(|t| t.parts.get(self.current_part))
    }

    /// 予約列の AP 合計。
    pub fn queued_ap_total(&self) -> f32 {
        self.queue.iter().map(|a| a.ap_cost).sum()
    }

    /// 命中抽選 RNG へ明示種を設定する (テスト・リプレイ用。
    /// 原典の大域 RNG の種まき `GlobalRng::seed` と同じ)。
    pub fn seed_rng(&mut self, seed: u32) {
        self.rng.seed(seed);
    }

    /// 命中抽選を 1 回引く ([0,1) 一様)。
    pub fn roll(&mut self) -> f32 {
        fo3_combat::CombatRng::next_f32(&mut self.rng)
    }

    /// 再生タイマを進め、発火すべき動作があればその index を返す。
    ///
    /// 間隔は `fVATSPlaybackDelay` (設定解決済みの値)。最初の
    /// 動作も入場 (確定) から同間隔の後に発火する。
    pub fn playback_due(&mut self, dt: f32) -> Option<usize> {
        if self.phase != VatsPhase::Playback {
            return None;
        }
        self.playback_timer += dt;
        let delay = self
            .settings
            .as_ref()
            .map(|s| s.get("fVATSPlaybackDelay"))
            .unwrap_or(0.17);
        if self.playback_index < self.queue.len() && self.playback_timer >= delay {
            self.playback_timer = 0.0;
            let idx = self.playback_index;
            self.playback_index += 1;
            Some(idx)
        } else {
            None
        }
    }

    /// 再生が完了したか (全動作発火済みで、最終間隔も経過)。
    pub fn playback_finished(&self) -> bool {
        self.phase == VatsPhase::Playback && self.playback_index >= self.queue.len()
    }

    /// 状態を非アクティブへ戻す (対象・予約・カメラを破棄)。
    pub fn reset(&mut self) {
        self.phase = VatsPhase::Inactive;
        self.targets.clear();
        self.current_target = 0;
        self.current_part = 0;
        self.queue.clear();
        self.camera.clear();
        self.playback_timer = 0.0;
        self.playback_index = 0;
    }

    /// 再生開始の内部遷移 (確定時)。
    pub fn begin_playback(&mut self) {
        self.phase = VatsPhase::Playback;
        self.playback_timer = 0.0;
        self.playback_index = 0;
    }
}

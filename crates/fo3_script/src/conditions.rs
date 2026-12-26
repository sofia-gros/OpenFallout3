//! # 会話・スクリプト条件式 (`CTDA`) 評価エンジン
//!
//! 参照元:
//! - `Fallout3.exe` 内 ScriptFunction テーブル (VA `0xF54B78`, stride `0x28`)
//!   から直接抽出したインデックス→関数名対応 (Phase 3 で全 130 件を検証。
//!   テーブル `+0x08` の値 `(index | 0x1000)` とも全スロット照合済み)
//! - `references/openmw/components/esm4/loadinfo.cpp:81-105` (条件リストの結合規則)
//! - `references/openmw/components/esm4/script.hpp` (関数表の相互確認)
//! - 実データ (全 6 マスター, CTDA 65,688 件) のパラメータ形態センサス (Phase 0 / Phase 3)
//!
//! 形式の要点 (実データで計測・検証済み):
//! - 演算子バイト: bits 5-7 = 比較種別 (0:`==`, 1:`!=`, 2:`>`, 3:`>=`, 4:`<`, 5:`<=`),
//!   bit 0 = OR 結合, bit 1 = Run-on-Target 上書き (主に run_on フィールドの無い
//!   20 バイト CTDA で使用), bit 2 = Use Global (比較値のビット列を GLOB FormID と
//!   解釈し、その現在値と比較する。実データに 780 件存在)
//! - `run_on`: 0 = Subject, 1 = Target, 2 = Reference, 3 = Combat Target,
//!   4 = Linked Reference
//!
//! 未実装・未知の関数インデックスは **決して暗黙に true にならない**。
//! [`ConditionError`] を返し、bool 版ラッパーは false (fail-closed) を返して
//! プロセス全体のエラーカウンタ ([`condition_error_count`]) を加算する。

use crate::opcodes::functions::*;
use fo3_esm::{FormId, TargetCondition};
use glam::Vec3;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

/// プレイヤー参照 (ACHR) の FormID。`run_on = Reference` かつ参照がこれの場合、
/// 対象はプレイヤーとして解決される。
pub const PLAYER_REF_ID: u32 = 0x0000_0014;

/// 条件評価で発生した明示的なエラー。未知/未実装の関数はここに落ちる
/// (旧実装の「未実装 → true」フォールバックは廃止)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConditionError {
    /// テーブルに無い、または本モジュールが実装していない関数インデックス
    UnsupportedFunction(u16),
    /// 比較種別 6/7 は形式上無効 (実データには存在しない)
    InvalidComparison(u8),
}

static CONDITION_ERROR_COUNT: AtomicU64 = AtomicU64::new(0);

/// プロセス開始以降に bool 版ラッパーが記録した条件評価エラーの総数。
/// 差分ハーネスが「フォールバック的失敗が何件起きたか」を数えるために使う。
pub fn condition_error_count() -> u64 {
    CONDITION_ERROR_COUNT.load(Ordering::Relaxed)
}

/// [`condition_error_count`] を 0 に戻す (計測区間の区切り用)。
pub fn reset_condition_error_count() {
    CONDITION_ERROR_COUNT.store(0, Ordering::Relaxed);
}

fn note_error(err: &ConditionError) {
    let _ = err;
    CONDITION_ERROR_COUNT.fetch_add(1, Ordering::Relaxed);
}

/// 1 つの参照 (アクター/オブジェクト) に対する条件評価用スナップショット。
///
/// 原典の条件関数は実行対象参照のライブ状態を読む。本構造体はその状態の
/// 受け皿で、ビューア側が実状態を流し込む。未設定の項目は「原典で対象が
/// その状態を持たない場合の値」(概ね 0 / false) として評価される —
/// 関数自体は全て実装されており、未設定は関数の未実装とは別物である。
#[derive(Clone, Debug)]
pub struct ConditionSubject {
    /// 配置参照 FormID (ACHR/REFR)
    pub ref_id: Option<FormId>,
    /// ベースオブジェクト FormID (NPC_/CREA/…)
    pub base_id: Option<FormId>,
    /// 種族 (RACE)
    pub race: Option<FormId>,
    /// クラス (CLAS)
    pub class_id: Option<FormId>,
    /// ボイスタイプ (VTYP)
    pub voice_type: Option<FormId>,
    /// 性別 (true = 女性)
    pub is_female: bool,
    /// 子供フラグ
    pub is_child: bool,
    /// 必須 (Essential) フラグ
    pub is_essential: bool,
    /// クリーチャー (CREA ベース) か
    pub is_creature: bool,
    /// 死亡状態
    pub is_dead: bool,
    /// 参照がまだ存在するか (削除されていないか)
    pub exists: bool,
    /// レベル
    pub level: i32,
    /// ワールド座標
    pub position: Vec3,
    /// 向き (度、北 = +Y を 0 とし時計回り)
    pub heading_deg: f32,
    /// 現在セル (CELL)
    pub cell: Option<FormId>,
    /// 現在ワールドスペース (WRLD)
    pub worldspace: Option<FormId>,
    /// 現在エンクウンターゾーン (ECZN)
    pub zone: Option<FormId>,
    /// 屋内セルにいるか
    pub in_interior: bool,
    /// スケール (既定 1.0)
    pub scale: f32,
    /// 無効化 (Disable) 状態
    pub disabled: bool,
    /// 施錠状態
    pub locked: bool,
    /// 錠レベル
    pub lock_level: u32,
    /// 錠が壊れているか
    pub lock_broken: bool,
    /// 開閉状態 (ドア等。0 = 閉、1 = 開 方向の原典 enum)
    pub open_state: u32,
    /// 破壊状態
    pub destroyed: bool,
    /// 水オブジェクトか
    pub is_water_object: bool,
    /// マップマーカー可視状態 (0/1/2)
    pub map_marker_visible: u32,
    /// 現在のアクター値 (AV インデックス → 現在値)
    pub actor_values: HashMap<u32, f32>,
    ///素のアクター値 (AV インデックス → 基本値)
    pub base_actor_values: HashMap<u32, f32>,
    /// 永続アクター値 (AV インデックス → 永続修正込み値)
    pub permanent_actor_values: HashMap<u32, f32>,
    /// 派閥所属 (FACT → ランク。無い = 非所属)
    pub factions: HashMap<FormId, i32>,
    /// 所持品 (アイテム FormID → 個数)
    pub inventory: HashMap<FormId, u32>,
    /// 装備中アイテム
    pub equipped: HashSet<FormId>,
    /// 取得済み Perk
    pub perks: HashSet<FormId>,
    /// 所持ノート (NOTE)
    pub notes: HashSet<FormId>,
    /// 効果中マジックエフェクト (MGEF)
    pub active_effects: HashSet<FormId>,
    /// 体力割合 (0.0–1.0)
    pub health_percentage: f32,
    /// 防具レーティング合計
    pub armor_rating: f32,
    /// 属性 (アライメント) enum
    pub alignment: u32,
    /// クリーチャー種別 enum
    pub creature_type: u32,
    /// 気絶状態
    pub is_unconscious: bool,
    /// 拘束状態
    pub is_restrained: bool,
    /// スニーキング中
    pub is_sneaking: bool,
    /// 走行中
    pub is_running: bool,
    /// 移動中
    pub is_moving: bool,
    /// 旋回中
    pub is_turning: bool,
    /// 戦闘中
    pub is_in_combat: bool,
    /// 警戒状態
    pub is_alerted: bool,
    /// 攻撃されたか
    pub was_attacked: bool,
    /// 会話中
    pub is_talking: bool,
    /// アクティベーター経由で話しているか
    pub talking_through_activator: bool,
    /// プレイヤーに挨拶中か
    pub is_greeting_player: bool,
    /// プレイヤーと会話済みか
    pub talked_to_pc: bool,
    /// 睡眠状態 enum (0 = 起きている)
    pub sleep_state: u32,
    /// 着席状態 enum (0 = 立っている)
    pub sitting_state: u32,
    /// 水泳中
    pub is_swimming: bool,
    /// 仰向け (ラグドール) か
    pub is_facing_up: bool,
    /// 左腕が上がっているか
    pub is_left_up: bool,
    /// ノックダウン状態 enum
    pub knocked_state: u32,
    /// 武器を構えているか
    pub weapon_drawn: bool,
    /// 現在の武器アニメーション種別 enum
    pub weapon_anim_type: u32,
    /// 現在の武器が使うスキル (AV インデックス)
    pub weapon_skill_type: u32,
    /// 現在の AI パッケージ (PACK)
    pub current_package: Option<FormId>,
    /// 現在の AI パッケージ種別 enum
    pub current_package_type: u32,
    /// 現在の AI プロシージャ enum
    pub current_procedure: u32,
    /// 現在使用中の家具 (FURN)
    pub current_furniture: Option<FormId>,
    /// 家具マーカー ID
    pub furniture_marker_id: u32,
    /// 現在のアニメーションアクション enum
    pub anim_action: u32,
    /// 最後に再生したアイドル (IDLE)
    pub last_idle_played: Option<FormId>,
    /// 最後に被弾した部位 enum
    pub hit_location: u32,
    /// 味方に殴られた回数
    pub friend_hit_count: u32,
    /// 軽犯罪カウント
    pub minor_crime_count: u32,
    /// 重犯罪カウント
    pub major_crime_count: u32,
    /// 不法侵入警告レベル
    pub trespass_warning_level: u32,
    /// 不法侵入中か
    pub is_trespassing: bool,
    /// プレイヤーに対する好感度 (Disposition)
    pub disposition: i32,
    /// 友好的 Disposition を持つか
    pub has_friend_disposition: bool,
    /// 現在の戦闘対象参照
    pub combat_target_ref: Option<FormId>,
    /// 自分が殺した参照群
    pub killed_refs: HashSet<FormId>,
    /// 自分を検知している参照群
    pub detected_by: HashSet<FormId>,
    /// 視線が通っている参照群
    pub line_of_sight_to: HashSet<FormId>,
    /// グループメンバー数
    pub group_member_count: u32,
    /// グループの対象数
    pub group_target_count: u32,
    /// 放射線レベル
    pub radiation_level: f32,
    /// 仕掛け爆弾を所持させられているか
    pub has_planted_explosive: bool,
    /// 死体が食べられたか
    pub been_eaten: bool,
    /// Mr. Sandman 特殊キル可能状態
    pub sandman: bool,
    /// Cannibal 特殊キル可能状態
    pub cannibal: bool,
    /// 現在サービス提供可能か
    pub offers_services_now: bool,
    /// 現在使用中のアイテム
    pub used_item: Option<FormId>,
    /// 使用中アイテムのレベル
    pub used_item_level: u32,
    /// 使用中アイテムがアクティベートされたか
    pub used_item_activate: bool,
    /// 欠損した部位 (部位 enum の集合)
    pub limbs_gone: HashSet<u32>,
}

impl Default for ConditionSubject {
    fn default() -> Self {
        Self {
            ref_id: None,
            base_id: None,
            race: None,
            class_id: None,
            voice_type: None,
            is_female: false,
            is_child: false,
            is_essential: false,
            is_creature: false,
            is_dead: false,
            exists: true,
            level: 0,
            position: Vec3::ZERO,
            heading_deg: 0.0,
            cell: None,
            worldspace: None,
            zone: None,
            in_interior: false,
            scale: 1.0,
            disabled: false,
            locked: false,
            lock_level: 0,
            lock_broken: false,
            open_state: 0,
            destroyed: false,
            is_water_object: false,
            map_marker_visible: 0,
            actor_values: HashMap::new(),
            base_actor_values: HashMap::new(),
            permanent_actor_values: HashMap::new(),
            factions: HashMap::new(),
            inventory: HashMap::new(),
            equipped: HashSet::new(),
            perks: HashSet::new(),
            notes: HashSet::new(),
            active_effects: HashSet::new(),
            health_percentage: 0.0,
            armor_rating: 0.0,
            alignment: 0,
            creature_type: 0,
            is_unconscious: false,
            is_restrained: false,
            is_sneaking: false,
            is_running: false,
            is_moving: false,
            is_turning: false,
            is_in_combat: false,
            is_alerted: false,
            was_attacked: false,
            is_talking: false,
            talking_through_activator: false,
            is_greeting_player: false,
            talked_to_pc: false,
            sleep_state: 0,
            sitting_state: 0,
            is_swimming: false,
            is_facing_up: false,
            is_left_up: false,
            knocked_state: 0,
            weapon_drawn: false,
            weapon_anim_type: 0,
            weapon_skill_type: 0,
            current_package: None,
            current_package_type: 0,
            current_procedure: 0,
            current_furniture: None,
            furniture_marker_id: 0,
            anim_action: 0,
            last_idle_played: None,
            hit_location: 0,
            friend_hit_count: 0,
            minor_crime_count: 0,
            major_crime_count: 0,
            trespass_warning_level: 0,
            is_trespassing: false,
            disposition: 0,
            has_friend_disposition: false,
            combat_target_ref: None,
            killed_refs: HashSet::new(),
            detected_by: HashSet::new(),
            line_of_sight_to: HashSet::new(),
            group_member_count: 0,
            group_target_count: 0,
            radiation_level: 0.0,
            has_planted_explosive: false,
            been_eaten: false,
            sandman: false,
            cannibal: false,
            offers_services_now: false,
            used_item: None,
            used_item_level: 0,
            used_item_activate: false,
            limbs_gone: HashSet::new(),
        }
    }
}

/// ワールド側のライブ状態 (時間・天候・メニュー・VATS)。
#[derive(Clone, Debug)]
pub struct ConditionWorld {
    /// 現在のゲーム内時刻 (0.0–24.0 時)
    pub game_hour: f32,
    /// 曜日 (GetDayOfWeek がそのまま返す値)
    pub day_of_week: u32,
    /// 雨が降っているか
    pub is_raining: bool,
    /// 開いているメニューの種別 ID (None = ゲームモード)
    pub menu_mode: Option<u32>,
    /// 開いているサービスメニューの種別 (WhichServiceMenu)
    pub service_menu: u32,
    /// 現在の会話応答の感情種別 (GetDialogueEmotion)
    pub dialogue_emotion: u32,
    /// ゲーム内時間が経過しているか
    pub time_passing: bool,
    /// プレイヤーが一人称視点か
    pub player_first_person: bool,
    /// プレイヤーが新エリアへ移動中か
    pub player_moving_into_new_space: bool,
    /// GetRandomPercent の固定値 (テスト用。通常は None で乱数を使う)
    pub random_percent: Option<f32>,
    /// VATS モード enum
    pub vats_mode: u32,
    /// VATS 対象の高さ
    pub vats_target_height: f32,
    /// VATS: 右方向の空き角度
    pub vats_right_area_free: f32,
    /// VATS: 左方向の空き角度
    pub vats_left_area_free: f32,
    /// VATS: 後方向の空き角度
    pub vats_back_area_free: f32,
    /// VATS: 前方向の空き角度
    pub vats_front_area_free: f32,
    /// VATS: 右方向の対象可視角度
    pub vats_right_target_visible: f32,
    /// VATS: 左方向の対象可視角度
    pub vats_left_target_visible: f32,
    /// VATS: 前方向の対象可視角度
    pub vats_front_target_visible: f32,
    /// VATS 値 (param2 の値 ID → 値)
    pub vats_values: HashMap<u32, f32>,
}

impl Default for ConditionWorld {
    fn default() -> Self {
        Self {
            game_hour: 0.0,
            day_of_week: 0,
            is_raining: false,
            menu_mode: None,
            service_menu: 0,
            dialogue_emotion: 0,
            time_passing: true,
            player_first_person: true,
            player_moving_into_new_space: false,
            random_percent: None,
            vats_mode: 0,
            vats_target_height: 0.0,
            vats_right_area_free: 0.0,
            vats_left_area_free: 0.0,
            vats_back_area_free: 0.0,
            vats_front_area_free: 0.0,
            vats_right_target_visible: 0.0,
            vats_left_target_visible: 0.0,
            vats_front_target_visible: 0.0,
            vats_values: HashMap::new(),
        }
    }
}

/// 条件式評価に必要なゲーム実行コンテキスト。
#[derive(Clone, Debug, Default)]
pub struct ConditionContext {
    /// 会話の話者 (NPC) のベース FormID
    pub speaker: Option<FormId>,
    /// 会話の対象 (プレイヤー等) の参照 FormID
    pub target: Option<FormId>,
    /// 話者の空間座標
    pub speaker_pos: Vec3,
    /// プレイヤーの空間座標
    pub player_pos: Vec3,
    /// クエストごとの現在ステージマップ (`QuestFormID -> Stage`)
    pub quest_stages: HashMap<FormId, u32>,
    /// クエストのステージ履歴 (`QuestFormID -> Set<Stage>`)
    pub quest_stage_history: HashMap<FormId, HashSet<u32>>,
    /// プレイヤーのインベントリ (`ItemFormID -> Count`)
    pub inventory: HashMap<FormId, u32>,
    /// プレイヤー性別 (true: Female=1, false: Male=0)
    pub is_female: bool,
    /// 話者のボイスタイプ FormID (VTYP)
    pub speaker_voice_type: Option<FormId>,
    /// スクリプト変数 (`(RefrFormID, VarIndex) -> f32`)
    pub script_vars: HashMap<(FormId, u32), f32>,

    /// run_on = Subject の詳細状態
    pub subject: ConditionSubject,
    /// run_on = Target の詳細状態
    pub target_subject: ConditionSubject,
    /// run_on = Reference の詳細状態
    pub reference_subject: ConditionSubject,
    /// run_on = Combat Target の詳細状態
    pub combat_target_subject: ConditionSubject,
    /// run_on = Linked Reference の詳細状態
    pub linked_reference_subject: ConditionSubject,
    /// プレイヤーの詳細状態
    pub player: ConditionSubject,
    /// グローバル変数 (GLOB FormID → 現在値)
    pub global_values: HashMap<FormId, f32>,
    /// 任意参照の座標 (GetDistance / GetHeadingAngle 用)
    pub positions: HashMap<FormId, Vec3>,
    /// 任意参照の所在セル (GetInSameCell 用)
    pub ref_cells: HashMap<FormId, FormId>,
    /// フォームリスト (FLST FormID → メンバーのベース FormID 群)
    pub form_lists: HashMap<FormId, HashSet<FormId>>,
    /// FormID → レコード種別 (GetIsUsedItemType 用)
    pub form_id_types: HashMap<FormId, [u8; 4]>,
    /// セルの所有者 (CELL FormID → 所有者 FormID。GetInCellParam 用)
    pub cell_owners: HashMap<FormId, FormId>,
    /// ベース FormID ごとの死亡数 (GetDeadCount 用)
    pub dead_counts: HashMap<FormId, u32>,
    /// 派閥間戦闘反応 ((FACT, FACT) → enum。GetFactionCombatReaction 用)
    pub faction_combat_reactions: HashMap<(FormId, FormId), u32>,
    /// ワールド状態
    pub world: ConditionWorld,
}

/// 実行対象スロット (run_on の解決結果)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RunOn {
    Subject,
    Target,
    Reference,
    CombatTarget,
    LinkedReference,
}

/// bit 1 (Run-on-Target 上書き) を含めた実効 run_on。
/// 20 バイト CTDA には run_on フィールドが無く、このビットが対象指定を担う
/// (実データでは bit 1 の 568 件中 565 件が 20 バイト形式)。
fn effective_run_on(cond: &TargetCondition) -> RunOn {
    if cond.operator & 0x02 != 0 {
        return RunOn::Target;
    }
    match cond.run_on {
        1 => RunOn::Target,
        2 => RunOn::Reference,
        3 => RunOn::CombatTarget,
        4 => RunOn::LinkedReference,
        _ => RunOn::Subject,
    }
}

/// 解決済みの評価対象。詳細状態への参照と、旧フィールドからの補完結果を持つ。
struct ResolvedSubject<'a> {
    state: &'a ConditionSubject,
    run_on: RunOn,
    /// プレイヤー本人か (参照 0x14、またはプレイヤースロット)
    is_player: bool,
    /// 有効座標 (詳細状態 → 旧フィールドの順で補完)
    position: Vec3,
}

fn resolve_subject<'a>(ctx: &'a ConditionContext, cond: &TargetCondition) -> ResolvedSubject<'a> {
    let run_on = effective_run_on(cond);
    // run_on = Reference で参照先がプレイヤー (0x14) の場合はプレイヤー状態を使う
    // (実データ: GetLevel の run-on Reference 136 件が参照 0x14 を指す)。
    if run_on == RunOn::Reference && cond.reference.0 == PLAYER_REF_ID {
        let position = if ctx.player.position != Vec3::ZERO {
            ctx.player.position
        } else {
            ctx.player_pos
        };
        return ResolvedSubject {
            state: &ctx.player,
            run_on,
            is_player: true,
            position,
        };
    }
    let (state, legacy_pos) = match run_on {
        RunOn::Subject => (&ctx.subject, ctx.speaker_pos),
        RunOn::Target => (&ctx.target_subject, ctx.player_pos),
        RunOn::Reference => (&ctx.reference_subject, Vec3::ZERO),
        RunOn::CombatTarget => (&ctx.combat_target_subject, Vec3::ZERO),
        RunOn::LinkedReference => (&ctx.linked_reference_subject, Vec3::ZERO),
    };
    let is_player = state.ref_id.map(|r| r.0) == Some(PLAYER_REF_ID)
        || (run_on == RunOn::Target && ctx.target.map(|t| t.0) == Some(PLAYER_REF_ID));
    let position = if state.position != Vec3::ZERO {
        state.position
    } else if is_player {
        ctx.player_pos
    } else {
        legacy_pos
    };
    ResolvedSubject {
        state,
        run_on,
        is_player,
        position,
    }
}

/// 評価対象のベース FormID を解決する
/// (詳細状態 → プレイヤー常駐参照 0x14→0x07 → 参照からの逆引き → 旧フィールドの順)。
fn subject_base_id(
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
    subj: &ResolvedSubject,
) -> Option<FormId> {
    const PLAYER_BASE_ID: FormId = FormId(0x0000_0007);
    if let Some(b) = subj.state.base_id {
        return Some(b);
    }
    if subj.is_player {
        return Some(PLAYER_BASE_ID);
    }
    if let Some(r) = subj.state.ref_id {
        if r.0 == PLAYER_REF_ID {
            return Some(PLAYER_BASE_ID);
        }
        if let Some(b) = vm.refr_base_map.get(&r) {
            return Some(*b);
        }
        // 参照 FormID 自体がベースとして使われるケース (配置されていない対象)
        return Some(r);
    }
    match subj.run_on {
        RunOn::Subject => ctx.speaker,
        RunOn::Target => ctx.target.and_then(|t| {
            if t.0 == PLAYER_REF_ID {
                Some(PLAYER_BASE_ID)
            } else {
                vm.refr_base_map.get(&t).copied().or(Some(t))
            }
        }),
        _ => None,
    }
}

/// 評価対象のボイスタイプ (詳細状態 → 話者の旧フィールド)。
fn subject_voice_type(ctx: &ConditionContext, subj: &ResolvedSubject) -> Option<FormId> {
    subj.state.voice_type.or(match subj.run_on {
        RunOn::Subject => ctx.speaker_voice_type,
        _ => None,
    })
}

/// 評価対象の性別 (プレイヤーの場合は旧フィールドとも OR で補完する:
/// ビューアは当面 `ctx.is_female` 側にプレイヤー性別を入れる)。
fn subject_is_female(ctx: &ConditionContext, subj: &ResolvedSubject) -> bool {
    if subj.is_player {
        subj.state.is_female || ctx.player.is_female || ctx.is_female
    } else {
        subj.state.is_female
    }
}

/// アイテム所持数。評価対象の所持品を見て、プレイヤーの場合は
/// 旧フィールド (ビューアが `vm.inventory` を入れる場所) でも引く。
fn subject_item_count(ctx: &ConditionContext, subj: &ResolvedSubject, item: FormId) -> u32 {
    if let Some(c) = subj.state.inventory.get(&item) {
        return *c;
    }
    if subj.is_player {
        if let Some(c) = ctx.player.inventory.get(&item) {
            return *c;
        }
        return ctx.inventory.get(&item).copied().unwrap_or(0);
    }
    0
}

/// フォームリスト (FLST) のメンバーか。リスト自体がリストを含む場合は 1 段だけ展開する。
fn in_form_list(ctx: &ConditionContext, list: FormId, member: FormId) -> bool {
    match ctx.form_lists.get(&list) {
        Some(members) => {
            members.contains(&member)
                || members
                    .iter()
                    .any(|m| ctx.form_lists.get(m).map(|sub| sub.contains(&member)).unwrap_or(false))
        }
        None => false,
    }
}

/// クエスト現在ステージ (コンテキスト → QuestManager の順)。
fn quest_stage(ctx: &ConditionContext, vm: &crate::vm::ScriptVm, quest: FormId) -> u32 {
    if let Some(s) = ctx.quest_stages.get(&quest) {
        return *s;
    }
    vm.quest_manager.get_stage(quest) as u32
}

/// スクリプト変数の解決 (GetScriptVariable / GetQuestVariable 共通)。
///
/// クエスト経路が「クエスト→そのスクリプト→変数名」まで解決できた場合は、
/// 値が 0.0 でもその値を正として返す (`Some`)。旧実装は `val == 0.0` を
/// 未解決の目印にしていたため、正当な 0.0 のクエスト変数が参照経路へ
/// 落ちる不具合があった (CHANGESET-JUDGMENT の指摘事項)。
fn resolve_script_variable(
    target_id: FormId,
    var_idx: u32,
    vm: &crate::vm::ScriptVm,
) -> Option<f32> {
    // 1. クエスト変数の解決 (target_id が Quest の場合)
    if let Some(quest) = vm.quest_manager.quests.get(&target_id) {
        if let Some(s_id) = quest.script_form_id {
            if let Some(scpt) = vm.scripts.get(&s_id) {
                let local_var = scpt
                    .local_vars
                    .iter()
                    .find(|v| v.index == var_idx)
                    .or_else(|| scpt.local_vars.get(var_idx as usize));
                if let Some(local_var) = local_var {
                    let var_name_lower = local_var.name.to_lowercase();
                    // SCDA インスタンス (実行中スクリプトの実ストア) 優先で読む
                    if let Some(v) = vm.get_quest_script_variable(target_id, &var_name_lower) {
                        return Some(v as f32);
                    }
                    let cross_ref_key = format!("{:08X}.{}", target_id.0, var_name_lower);
                    if let Some(&v) = vm
                        .globals
                        .get(&cross_ref_key)
                        .or_else(|| vm.locals.get(&cross_ref_key))
                    {
                        return Some(v);
                    }
                    // 変数名まで解決できた時点でクエスト経路が正。
                    // 未設定のスクリプト変数は原典でも 0。
                    return Some(0.0);
                }
            }
        }
    }

    // 2. 参照にアタッチされたスクリプトの変数 (Refr または Script FormID 直接)
    let script_id = vm
        .attached_scripts
        .get(&target_id)
        .copied()
        .or_else(|| vm.scripts.get(&target_id).map(|s| s.form_id));
    if let Some(s_id) = script_id {
        if let Some(scpt) = vm.scripts.get(&s_id) {
            let local_var = scpt
                .local_vars
                .iter()
                .find(|v| v.index == var_idx)
                .or_else(|| scpt.local_vars.get(var_idx as usize));
            if let Some(local_var) = local_var {
                let var_name_lower = local_var.name.to_lowercase();
                // SCDA インスタンス (実行中スクリプトの実ストア) 優先で読む
                // (クエスト経路と同じ原則。原典ではストアは 1 つだけ)
                if let Some(v) = vm.get_attached_script_variable(target_id, &var_name_lower) {
                    return Some(v as f32);
                }
                let cross_ref_key = format!("{:08X}.{}", target_id.0, var_name_lower);
                let cross_ref_key_lower = format!("{:08x}.{}", target_id.0, var_name_lower);
                if let Some((_, _, v)) = vm.pending_var_updates.iter().rev().find(|(id, name, _)| {
                    *id == target_id && name.eq_ignore_ascii_case(&var_name_lower)
                }) {
                    return Some(*v as f32);
                }
                if let Some(&v) = vm.globals.get(&cross_ref_key) {
                    return Some(v);
                }
                if let Some(&v) = vm.globals.get(&cross_ref_key_lower) {
                    return Some(v);
                }
                if let Some(&v) = vm.locals.get(&cross_ref_key) {
                    return Some(v);
                }
                if let Some(&v) = vm.locals.get(&cross_ref_key_lower) {
                    return Some(v);
                }
                if let Some(&v) = vm.locals.get(&var_name_lower) {
                    return Some(v);
                }
                if let Some((edid, _)) = vm.edid_map.iter().find(|(_, &id)| id == target_id) {
                    let edid_key = format!("{}.{}", edid.to_lowercase(), var_name_lower);
                    if let Some(&v) = vm.globals.get(&edid_key).or_else(|| vm.locals.get(&edid_key))
                    {
                        return Some(v);
                    }
                }
                return Some(0.0);
            }
        }
    } else if let Some((_, _, v)) = vm
        .pending_var_updates
        .iter()
        .rev()
        .find(|(id, _, _)| *id == target_id)
    {
        return Some(*v as f32);
    }

    // 3. コンテキスト側の素朴な変数マップ
    None
}

/// GetDistance / GetHeadingAngle 用: param1 が指す対象の座標。
fn other_position(
    ctx: &ConditionContext,
    subj: &ResolvedSubject,
    param1: u32,
) -> Option<Vec3> {
    if param1 != 0 {
        let id = FormId(param1);
        if let Some(p) = ctx.positions.get(&id) {
            return Some(*p);
        }
        if subj.state.ref_id == Some(id) {
            return Some(subj.position);
        }
        if param1 == PLAYER_REF_ID {
            return Some(if ctx.player.position != Vec3::ZERO {
                ctx.player.position
            } else {
                ctx.player_pos
            });
        }
        if ctx.target_subject.ref_id == Some(id) {
            return Some(ctx.target_subject.position);
        }
        return None;
    }
    // param 無し: 条件の相手方 (Subject から見ればプレイヤー側)
    Some(match subj.run_on {
        RunOn::Subject => {
            if ctx.player.position != Vec3::ZERO {
                ctx.player.position
            } else {
                ctx.player_pos
            }
        }
        _ => {
            if ctx.subject.position != Vec3::ZERO {
                ctx.subject.position
            } else {
                ctx.speaker_pos
            }
        }
    })
}

/// GetRandomPercent: 原典は 0–99 の整数パーセントを返す。
fn random_percent(world: &ConditionWorld) -> f32 {
    if let Some(v) = world.random_percent {
        return v;
    }
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    let mut x = seed ^ 0x2545_F491_4F6C_DD1D;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    (x % 100) as f32
}

fn boolf(b: bool) -> f32 {
    if b {
        1.0
    } else {
        0.0
    }
}

/// 単一条件の「関数値」を計算する (比較演算の適用前)。
///
/// 実データが使う 130 関数すべてを実装する。未知/未実装のインデックスは
/// [`ConditionError::UnsupportedFunction`] を返す — 暗黙の true は存在しない。
pub fn condition_function_value(
    cond: &TargetCondition,
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
) -> Result<f32, ConditionError> {
    let subj = resolve_subject(ctx, cond);
    let s = subj.state;
    let p1 = cond.param1;
    let p2 = cond.param2;
    let value = match cond.function_index {
        // ---- クエスト / スクリプト状態 ----
        FN_GET_IS_ID => {
            // 対象のベース FormID が param1 と一致するか
            boolf(subject_base_id(ctx, vm, &subj).map(|b| b.0) == Some(p1))
        }
        FN_GET_QUEST_VARIABLE | FN_GET_SCRIPT_VARIABLE => {
            // param1: クエスト/参照 FormID, param2: 変数インデックス
            // (ctx.script_vars は (対象, 変数インデックス) の直接マップとして先に引く)
            if let Some(v) = ctx.script_vars.get(&(FormId(p1), p2)) {
                *v
            } else {
                resolve_script_variable(FormId(p1), p2, vm).unwrap_or(0.0)
            }
        }
        FN_GET_STAGE => quest_stage(ctx, vm, FormId(p1)) as f32,
        FN_GET_STAGE_DONE => {
            // param1: Quest, param2: Stage (param2 が 0 のデータでは比較値が Stage)
            let target_stage = if p2 != 0 {
                p2
            } else {
                cond.comparison_value as u32
            };
            let done = ctx
                .quest_stage_history
                .get(&FormId(p1))
                .map(|h| h.contains(&target_stage))
                .unwrap_or_else(|| vm.quest_manager.get_stage_done(FormId(p1), target_stage as u16));
            boolf(done)
        }
        FN_GET_QUEST_RUNNING => {
            // 参照元: 原典 FUN_0050fbe0 — TESQuest +0x3C bit0 (有効)。
            // 旧仮モデル「stage > 0 かつ未完了」は Step 12 で置換済み。
            boolf(vm.quest_manager.is_quest_running(FormId(p1)))
        }
        FN_GET_QUEST_COMPLETED => boolf(vm.quest_manager.is_quest_completed(FormId(p1))),
        FN_GET_GLOBAL_VALUE => {
            // param1: GLOB FormID (無ければ EDID 経由でも引く)
            if let Some(v) = ctx.global_values.get(&FormId(p1)) {
                *v
            } else if let Some((edid, _)) = vm.edid_map.iter().find(|(_, &id)| id == FormId(p1)) {
                vm.globals.get(&edid.to_uppercase()).copied().unwrap_or(0.0)
            } else {
                0.0
            }
        }
        // ---- アクター基本状態 ----
        FN_GET_ACTOR_VALUE => s.actor_values.get(&p1).copied().unwrap_or(0.0),
        FN_GET_BASE_ACTOR_VALUE => s.base_actor_values.get(&p1).copied().unwrap_or(0.0),
        FN_GET_PERMANENT_ACTOR_VALUE => s
            .permanent_actor_values
            .get(&p1)
            .copied()
            .or_else(|| s.base_actor_values.get(&p1).copied())
            .unwrap_or(0.0),
        FN_GET_LEVEL => s.level as f32,
        FN_GET_IS_SEX => boolf((subject_is_female(ctx, &subj) as u32) == p1),
        FN_GET_PC_IS_SEX => {
            let female = ctx.player.is_female || ctx.is_female;
            boolf((female as u32) == p1)
        }
        FN_GET_IS_RACE => boolf(s.race.map(|r| r.0) == Some(p1)),
        FN_GET_IS_CLASS => boolf(s.class_id.map(|c| c.0) == Some(p1)),
        FN_GET_IS_VOICE_TYPE => boolf(subject_voice_type(ctx, &subj).map(|v| v.0) == Some(p1)),
        FN_GET_IS_CREATURE => boolf(s.is_creature),
        FN_GET_IS_CREATURE_TYPE => boolf(s.creature_type == p1),
        FN_GET_IS_ALIGNMENT => boolf(s.alignment == p1),
        FN_IS_CHILD => boolf(s.is_child),
        FN_IS_ESSENTIAL => boolf(s.is_essential),
        FN_GET_IS_REFERENCE => boolf(s.ref_id.map(|r| r.0) == Some(p1)),
        FN_EXISTS => boolf(s.exists),
        FN_GET_DEAD => boolf(s.is_dead),
        FN_GET_DEAD_COUNT => ctx.dead_counts.get(&FormId(p1)).copied().unwrap_or(0) as f32,
        FN_GET_DISABLED => boolf(s.disabled),
        FN_GET_LOCKED => boolf(s.locked),
        // GetLockLevel (idx 65, FUN_0050f430): 対象の錠レベル。
        // 値は ConditionSubject.lock_level を呼び出し側が VM の錠登録表
        // (ScriptVm::lock_level_of) から埋める。錠データが無い対象は
        // 原典でも既定 0 (ドア固有レベルの経路はシーム S13-7)。
        FN_GET_LOCK_LEVEL => s.lock_level as f32,
        FN_GET_OPEN_STATE => s.open_state as f32,
        FN_GET_DESTROYED => boolf(s.destroyed),
        FN_GET_SCALE => s.scale,
        FN_GET_HEALTH_PERCENTAGE => s.health_percentage,
        FN_GET_ARMOR_RATING => s.armor_rating,
        FN_GET_RADIATION_LEVEL => s.radiation_level,
        // ---- 派閥 ----
        FN_GET_IN_FACTION => boolf(s.factions.contains_key(&FormId(p1))),
        FN_GET_FACTION_RANK => s.factions.get(&FormId(p1)).copied().unwrap_or(-1) as f32,
        FN_GET_FACTION_RANK_DIFFERENCE => {
            // プレイヤーのランク − 対象のランク (非所属は -1)
            let player_rank = ctx
                .player
                .factions
                .get(&FormId(p1))
                .copied()
                .unwrap_or(-1);
            let subj_rank = s.factions.get(&FormId(p1)).copied().unwrap_or(-1);
            (player_rank - subj_rank) as f32
        }
        FN_GET_FACTION_COMBAT_REACTION => ctx
            .faction_combat_reactions
            .get(&(FormId(p1), FormId(p2)))
            .copied()
            .unwrap_or(0) as f32,
        // ---- 所持品 / 装備 / Perk / ノート ----
        FN_GET_ITEM_COUNT => subject_item_count(ctx, &subj, FormId(p1)) as f32,
        FN_GET_EQUIPPED => {
            boolf(
                s.equipped.contains(&FormId(p1))
                    || s.equipped
                        .iter()
                        .any(|e| in_form_list(ctx, FormId(p1), *e)),
            )
        }
        FN_HAS_PERK => boolf(s.perks.contains(&FormId(p1))),
        FN_GET_HAS_NOTE => boolf(s.notes.contains(&FormId(p1))),
        FN_IS_IN_LIST => boolf(
            subject_base_id(ctx, vm, &subj)
                .map(|b| in_form_list(ctx, FormId(p1), b))
                .unwrap_or(false),
        ),
        FN_IS_WEAPON_IN_LIST => {
            boolf(s.equipped.iter().any(|e| in_form_list(ctx, FormId(p1), *e)))
        }
        FN_HAS_MAGIC_EFFECT => boolf(s.active_effects.contains(&FormId(p1))),
        // ---- 空間 ----
        FN_GET_DISTANCE => match other_position(ctx, &subj, p1) {
            Some(other) => subj.position.distance(other),
            // 対象の位置が引けない (未ロード参照) 場合は原典
            // FUN_004edbf0 の初期値 DAT_00dcdb90 = FLT_MAX のまま。
            // 0.0 を返すと `< 3500` のような距離ゲートが位置不明でも
            // 成立してしまう (MS02Battle スパムと同族の欠陥)。
            None => f32::MAX,
        },
        FN_GET_HEADING_ANGLE => match other_position(ctx, &subj, p1) {
            Some(other) => {
                let dx = other.x - subj.position.x;
                let dy = other.y - subj.position.y;
                if dx == 0.0 && dy == 0.0 {
                    0.0
                } else {
                    // 北 (+Y) 基準・時計回りの方位と対象の向きの差を -180..180 に正規化
                    let bearing = dx.atan2(dy).to_degrees();
                    let mut diff = bearing - s.heading_deg;
                    while diff > 180.0 {
                        diff -= 360.0;
                    }
                    while diff < -180.0 {
                        diff += 360.0;
                    }
                    diff
                }
            }
            None => 0.0,
        },
        // 原典 FUN_005100c0: セル名 (EDID) の前方一致 (引数側の長さ)。
        // FormID 等値だけでは GetInCell Vault101 が Vault101d で
        // 成立しない (実データのダミーセルが証明する原典仕様)。
        FN_GET_IN_CELL => boolf(s.cell.map(|c| vm.cell_name_matches(c, FormId(p1))) == Some(true)),
        FN_GET_IN_SAME_CELL => {
            // param1: 相手参照。相手のセルと対象のセルが同じか
            let other_cell = if p1 == 0 {
                ctx.target_subject.cell
            } else {
                ctx.ref_cells.get(&FormId(p1)).copied().or_else(|| {
                    if ctx.target_subject.ref_id == Some(FormId(p1)) {
                        ctx.target_subject.cell
                    } else if ctx.player.ref_id == Some(FormId(p1)) {
                        ctx.player.cell
                    } else {
                        None
                    }
                })
            };
            boolf(s.cell.is_some() && s.cell == other_cell)
        }
        FN_GET_IN_CELL_PARAM => {
            // param1: CELL, param2: セル所有者 (0 なら所有者は問わない)
            // セル判定は GetInCell と同じ名前前方一致 (FUN_005100c0)。
            let in_cell = s.cell.map(|c| vm.cell_name_matches(c, FormId(p1))) == Some(true);
            let owner_ok = p2 == 0
                || ctx
                    .cell_owners
                    .get(&FormId(p1))
                    .map(|o| o.0)
                    == Some(p2);
            boolf(in_cell && owner_ok)
        }
        FN_GET_IN_WORLDSPACE => boolf(s.worldspace.map(|w| w.0) == Some(p1)),
        FN_GET_IN_ZONE => boolf(s.zone.map(|z| z.0) == Some(p1)),
        FN_IS_IN_INTERIOR => boolf(s.in_interior),
        FN_IS_WATER_OBJECT => boolf(s.is_water_object),
        FN_GET_MAP_MARKER_VISIBLE => s.map_marker_visible as f32,
        // ---- AI / 行動状態 ----
        FN_GET_IS_CURRENT_PACKAGE => boolf(s.current_package.map(|p| p.0) == Some(p1)),
        FN_GET_CURRENT_AI_PACKAGE => s.current_package_type as f32,
        FN_GET_CURRENT_AI_PROCEDURE => s.current_procedure as f32,
        FN_IS_IN_COMBAT => boolf(s.is_in_combat),
        FN_IS_COMBAT_TARGET => {
            boolf(s.combat_target_ref.map(|r| r.0) == Some(p1) || (p1 == 0 && s.combat_target_ref.is_some()))
        }
        FN_IS_KILLER => {
            let victim = if p1 != 0 {
                FormId(p1)
            } else {
                ctx.target.unwrap_or(FormId(0))
            };
            boolf(s.killed_refs.contains(&victim))
        }
        FN_GET_GROUP_MEMBER_COUNT => s.group_member_count as f32,
        FN_GET_GROUP_TARGET_COUNT => s.group_target_count as f32,
        FN_GET_DETECTED => {
            boolf(if p1 == 0 {
                !s.detected_by.is_empty()
            } else {
                s.detected_by.contains(&FormId(p1))
            })
        }
        FN_GET_LINE_OF_SIGHT => {
            let other = if p1 != 0 {
                FormId(p1)
            } else {
                ctx.target.unwrap_or(FormId(0))
            };
            boolf(s.line_of_sight_to.contains(&other))
        }
        FN_GET_IS_ALERTED => boolf(s.is_alerted),
        FN_GET_ATTACKED => boolf(s.was_attacked),
        FN_GET_FRIEND_HIT => s.friend_hit_count as f32,
        FN_GET_HIT_LOCATION => s.hit_location as f32,
        FN_IS_MOVING => boolf(s.is_moving),
        FN_IS_RUNNING => boolf(s.is_running),
        FN_IS_SNEAKING => boolf(s.is_sneaking),
        FN_IS_SWIMMING => boolf(s.is_swimming),
        FN_IS_FACING_UP => boolf(s.is_facing_up),
        FN_IS_LEFT_UP => boolf(s.is_left_up),
        FN_GET_KNOCKED_STATE => s.knocked_state as f32,
        FN_GET_UNCONSCIOUS => boolf(s.is_unconscious),
        FN_GET_RESTRAINED => boolf(s.is_restrained),
        FN_IS_WEAPON_OUT => boolf(s.weapon_drawn),
        FN_GET_WEAPON_ANIM_TYPE => s.weapon_anim_type as f32,
        FN_IS_WEAPON_SKILL_TYPE => boolf(s.weapon_skill_type == p1),
        FN_GET_ANIM_ACTION => s.anim_action as f32,
        FN_IS_LAST_IDLE_PLAYED => boolf(s.last_idle_played.map(|i| i.0) == Some(p1)),
        FN_GET_SITTING => s.sitting_state as f32,
        FN_GET_SLEEPING => s.sleep_state as f32,
        FN_IS_CURRENT_FURNITURE_OBJ => {
            boolf(
                s.current_furniture.map(|f| f.0) == Some(p1)
                    || s.current_furniture
                        .map(|f| in_form_list(ctx, FormId(p1), f))
                        .unwrap_or(false),
            )
        }
        FN_GET_FURNITURE_MARKER_ID => s.furniture_marker_id as f32,
        // ---- 対人 / 会話 ----
        FN_GET_TALKED_TO_PC => boolf(s.talked_to_pc),
        FN_IS_TALKING => boolf(s.is_talking),
        FN_IS_ACTOR_TALKING_THROUGH_ACTIVATOR => boolf(s.talking_through_activator),
        FN_IS_GREETING_PLAYER => boolf(s.is_greeting_player),
        FN_GET_DISPOSITION => s.disposition as f32,
        FN_HAS_FRIEND_DISPOSITION => boolf(s.has_friend_disposition),
        FN_GET_DIALOGUE_EMOTION => ctx.world.dialogue_emotion as f32,
        // ---- 犯罪 ----
        FN_GET_MINOR_CRIME_COUNT => s.minor_crime_count as f32,
        FN_GET_MAJOR_CRIME_COUNT => s.major_crime_count as f32,
        FN_GET_TRESPASS_WARNING_LEVEL => s.trespass_warning_level as f32,
        FN_IS_TRESPASSING => boolf(s.is_trespassing),
        // ---- サービス / 使用中アイテム ----
        FN_GET_OFFERS_SERVICES_NOW => boolf(s.offers_services_now),
        FN_WHICH_SERVICE_MENU => ctx.world.service_menu as f32,
        FN_GET_IS_USED_ITEM => {
            boolf(
                s.used_item.map(|u| u.0) == Some(p1)
                    || s.used_item
                        .map(|u| in_form_list(ctx, FormId(p1), u))
                        .unwrap_or(false),
            )
        }
        FN_GET_IS_USED_ITEM_TYPE => {
            // param1 のレコード種別と使用中アイテムのレコード種別が一致するか
            let want = ctx.form_id_types.get(&FormId(p1));
            let have = s
                .used_item
                .and_then(|u| ctx.form_id_types.get(&u));
            boolf(match (want, have) {
                (Some(w), Some(h)) => w == h,
                _ => false,
            })
        }
        FN_GET_USED_ITEM_LEVEL => s.used_item_level as f32,
        FN_GET_USED_ITEM_ACTIVATE => boolf(s.used_item_activate),
        // ---- 特殊状態 ----
        FN_GET_SANDMAN => boolf(s.sandman),
        FN_GET_CANNIBAL => boolf(s.cannibal),
        FN_HAS_BEEN_EATEN => boolf(s.been_eaten),
        FN_GET_PLANTED_EXPLOSIVE => boolf(s.has_planted_explosive),
        FN_IS_LIMB_GONE => boolf(s.limbs_gone.contains(&p1)),
        // ---- ワールド / 時間 / プラットフォーム ----
        FN_GET_CURRENT_TIME => ctx.world.game_hour,
        FN_GET_DAY_OF_WEEK => ctx.world.day_of_week as f32,
        FN_IS_RAINING => boolf(ctx.world.is_raining),
        FN_GET_RANDOM_PERCENT => random_percent(&ctx.world),
        FN_MENU_MODE => boolf(ctx.world.menu_mode.map(|m| m) == Some(p1) && ctx.world.menu_mode.is_some()),
        FN_IS_TIME_PASSING => boolf(ctx.world.time_passing),
        FN_IS_PLAYER_MOVING_INTO_NEW_SPACE => boolf(ctx.world.player_moving_into_new_space),
        FN_IS_PC1ST_PERSON => boolf(ctx.world.player_first_person),
        FN_IS_X_BOX => 0.0,
        FN_IS_PS3 => 0.0,
        FN_IS_WIN32 => 1.0,
        // ---- VATS ----
        FN_GET_VATS_MODE => ctx.world.vats_mode as f32,
        FN_GET_VATS_TARGET_HEIGHT => ctx.world.vats_target_height,
        FN_GET_VATS_VALUE => ctx.world.vats_values.get(&p2).copied().unwrap_or(0.0),
        FN_GET_VATS_RIGHT_AREA_FREE => ctx.world.vats_right_area_free,
        FN_GET_VATS_LEFT_AREA_FREE => ctx.world.vats_left_area_free,
        FN_GET_VATS_BACK_AREA_FREE => ctx.world.vats_back_area_free,
        FN_GET_VATS_FRONT_AREA_FREE => ctx.world.vats_front_area_free,
        FN_GET_VATS_RIGHT_TARGET_VISIBLE => ctx.world.vats_right_target_visible,
        FN_GET_VATS_LEFT_TARGET_VISIBLE => ctx.world.vats_left_target_visible,
        FN_GET_VATS_FRONT_TARGET_VISIBLE => ctx.world.vats_front_target_visible,
        _ => return Err(ConditionError::UnsupportedFunction(cond.function_index)),
    };
    Ok(value)
}

/// 比較対象値を解決する。Use Global ビット (0x04) が立っている場合、
/// `comparison_value` のビット列は GLOB FormID で、その現在値と比較する。
fn comparison_target(
    cond: &TargetCondition,
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
) -> f32 {
    if cond.operator & 0x04 == 0 {
        return cond.comparison_value;
    }
    let glob_id = FormId(cond.comparison_value.to_bits());
    if let Some(v) = ctx.global_values.get(&glob_id) {
        return *v;
    }
    if let Some((edid, _)) = vm.edid_map.iter().find(|(_, &id)| id == glob_id) {
        if let Some(v) = vm.globals.get(&edid.to_uppercase()) {
            return *v;
        }
    }
    0.0
}

/// 単一の `TargetCondition` を評価する (エラー明示版)。
pub fn evaluate_single_condition_ex(
    cond: &TargetCondition,
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
) -> Result<bool, ConditionError> {
    let actual_value = condition_function_value(cond, ctx, vm)?;
    let target = comparison_target(cond, ctx, vm);
    // 参照元: 原典の比較関数 FUN_005add30 (単一条件評価 FUN_005ae510 から
    // 呼ばれる)。比較は float の厳密比較で、許容誤差 (epsilon) は存在しない。
    // - Bit 0 (0x01): OR 結合フラグ (0 = AND, 1 = OR)
    // - Bits 5..7 (0xE0 >> 5): 比較演算子 (0: ==, 1: !=, 2: >, 3: >=, 4: <, 5: <=)
    // - 演算子 6 / 7 は原典ではどの分岐にも入らず、結果は true になる。
    // 旧実装の ±1e-4 許容誤差は原典に無い発明だったため Step 12 で置換済み。
    let op_type = (cond.operator >> 5) & 0x07;
    let result = match op_type {
        0 => actual_value == target, // ==
        1 => actual_value != target, // !=
        2 => actual_value > target,  // >
        3 => actual_value >= target, // >=
        4 => actual_value < target,  // <
        5 => actual_value <= target, // <=
        _ => true,                   // 6 / 7: 原典 FUN_005add30 は true を返す
    };
    Ok(result)
}

/// 単一の `TargetCondition` を評価する。
///
/// 未知/未実装の関数は **false (fail-closed)** を返し、エラーは
/// [`condition_error_count`] に記録される。旧実装の「未実装 → true」は廃止。
pub fn evaluate_single_condition(
    cond: &TargetCondition,
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
) -> bool {
    match evaluate_single_condition_ex(cond, ctx, vm) {
        Ok(r) => r,
        Err(e) => {
            note_error(&e);
            false
        }
    }
}

/// 複数条件式リスト（AND / OR 結合）を順次評価する (エラー明示版)。
///
/// 参照元: 原典の条件リスト評価 FUN_005ade90。
/// `operator` の bit 0 (0x01) がセットされた条件は OR グループを開始し、
/// グループは OR フラグの無い条件で閉じる (A| B| C = A ∨ B ∨ C)。
/// グループの結果が一度 true になったら、原典は残りのグループ員を
/// 評価しない (フラグだけを見てグループの終わりを辿る)。そのため
/// 未実装関数を含むグループ員があっても、確定済みグループは失敗しない。
/// グループ外の AND 条件が false なら全体は即座に false。
pub fn evaluate_conditions_ex(
    conditions: &[TargetCondition],
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
) -> Result<bool, ConditionError> {
    if conditions.is_empty() {
        return Ok(true);
    }

    // 現在開いている OR グループの累積結果 (None = グループ外)。
    let mut or_group: Option<bool> = None;

    for cond in conditions {
        let is_or = (cond.operator & 0x01) != 0;
        match or_group {
            None => {
                let result = evaluate_single_condition_ex(cond, ctx, vm)?;
                if is_or {
                    or_group = Some(result);
                } else if !result {
                    return Ok(false);
                }
            }
            Some(true) => {
                // グループ確定済み: 原典はこのグループ員を評価しない。
                if !is_or {
                    or_group = None;
                }
            }
            Some(false) => {
                let result = evaluate_single_condition_ex(cond, ctx, vm)?;
                let combined = result;
                if is_or {
                    or_group = Some(combined);
                } else {
                    or_group = None;
                    if !combined {
                        return Ok(false);
                    }
                }
            }
        }
    }

    if let Some(false) = or_group {
        return Ok(false);
    }

    Ok(true)
}

/// 遅延 (deferred) 付き条件リスト評価の結果 (Step 13, S12-5 解消)。
///
/// 原典 FUN_005ade90 は戻り値 (passed) とは別に `*deferred` 出力を持ち、
/// 「失敗したが先送り可能」な条件 (GetDisposition / HasFriendDisposition
/// の不成立) を失敗と区別する。会話の INFO 選択 (FUN_00565c90 →
/// FUN_00564650) はこの deferred を受けた INFO をフォールバック候補に
/// する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConditionOutcome {
    /// リスト全体の成否 (FUN_005ade90 の戻り値)
    pub passed: bool,
    /// 失敗が「先送り可能」な条件だけに由来するか (FUN_005ade90 の *deferred)
    pub deferred: bool,
}

/// 単一条件を評価し、(成否, 先送り可能か) を返す (FUN_005ae510)。
///
/// 先送り可能 (special) になるのは比較が不成立の場合のみで、対象関数は
/// 2 つだけ: idx 76 GetDisposition は比較演算子が > (2) / >= (3) の
/// ときのみ、idx 403 HasFriendDisposition は常時。
pub fn evaluate_single_condition_deferred(
    cond: &TargetCondition,
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
) -> Result<(bool, bool), ConditionError> {
    let passed = evaluate_single_condition_ex(cond, ctx, vm)?;
    let mut special = false;
    if !passed {
        let op_type = (cond.operator >> 5) & 0x07;
        match cond.function_index {
            crate::opcodes::functions::FN_GET_DISPOSITION => {
                if op_type == 2 || op_type == 3 {
                    special = true;
                }
            }
            crate::opcodes::functions::FN_HAS_FRIEND_DISPOSITION => {
                special = true;
            }
            _ => {}
        }
    }
    Ok((passed, special))
}

/// 条件リストを FUN_005ade90 の原典アルゴリズムで評価する (Step 13)。
///
/// - 空リストは (passed=true, deferred=false)。
/// - AND 条件の不成立: 先送り可能なら deferred を立てて失敗にはしない。
///   先送り不可なら failed を立てる。
/// - OR グループ: 員はグループ結果が未確定の間だけ評価される (確定後は
///   評価自体をしない)。グループ不成立の確定時、先送り可能な員だけが
///   原因なら deferred、そうでなければ failed。
/// - `!passed && グループ外 && !deferred` で早期終了する。
/// - 終端で未閉鎖のグループも同じ規則で畳む。最後に passed または
///   failed が立っていれば deferred は落とす。
/// 原典 `FUN_005ade90` の標準呼び出し (`limited = false`)。
pub fn evaluate_conditions_deferred(
    conditions: &[TargetCondition],
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
) -> Result<ConditionOutcome, ConditionError> {
    evaluate_conditions_deferred_limited(conditions, ctx, vm, false)
}

/// 原典 `FUN_005ade90` (`f3blk_005a0000_o2.cpp:24285-24335`) の完全版 (`limited` 引数付き; 01節 U-2 是正)。
///
/// `limited == true` のとき、関数種別が `0x44..=0x48` および `0x174` 以外の条件は
/// 評価をスキップして真 (`skip = true`) として扱う。
pub fn evaluate_conditions_deferred_limited(
    conditions: &[TargetCondition],
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
    limited: bool,
) -> Result<ConditionOutcome, ConditionError> {
    if conditions.is_empty() {
        return Ok(ConditionOutcome {
            passed: true,
            deferred: false,
        });
    }
    let mut result = false;
    let mut passed = true;
    let mut in_group = false;
    let mut group_deferred = false;
    let mut group_failed = false;
    let mut deferred = false;
    let mut failed = false;

    for cond in conditions {
        let is_or = (cond.operator & 0x01) != 0;
        let skip = limited
            && (cond.function_index < 0x44
                || (cond.function_index > 0x48 && cond.function_index != 0x174));
        let mut item_deferred = false;
        if !in_group {
            if !is_or {
                if skip {
                    result = true;
                } else {
                    let (r, d) = evaluate_single_condition_deferred(cond, ctx, vm)?;
                    result = r;
                    item_deferred = d;
                }
                passed = passed && result;
                if item_deferred {
                    deferred = true;
                } else if !result {
                    failed = true;
                }
            } else {
                let (r, d) = evaluate_single_condition_deferred(cond, ctx, vm)?;
                result = r;
                item_deferred = d;
                in_group = true;
                group_failed = false;
                group_deferred = item_deferred;
                if !item_deferred && !result {
                    group_failed = true;
                }
            }
        } else {
            if !result {
                if skip {
                    result = true;
                } else {
                    let (r, d) = evaluate_single_condition_deferred(cond, ctx, vm)?;
                    result = r;
                    item_deferred = d;
                }
                group_deferred = group_deferred || item_deferred;
                if !item_deferred && !result {
                    group_failed = true;
                }
            }
            if !is_or {
                in_group = false;
                passed = passed && result;
                if !passed {
                    if group_deferred && !group_failed {
                        deferred = true;
                    } else {
                        failed = true;
                    }
                }
            }
        }
        if !passed && !in_group && !deferred {
            break;
        }
    }

    if in_group {
        passed = passed && result;
        if !passed {
            if group_deferred && !group_failed {
                deferred = true;
            } else {
                failed = true;
            }
        }
    }

    if passed || failed {
        deferred = false;
    }
    Ok(ConditionOutcome { passed, deferred })
}

/// 複数条件式リスト（AND / OR 結合）を順次評価する。
/// エラー時は false を返し [`condition_error_count`] に記録する。
pub fn evaluate_conditions(
    conditions: &[TargetCondition],
    ctx: &ConditionContext,
    vm: &crate::vm::ScriptVm,
) -> bool {
    match evaluate_conditions_ex(conditions, ctx, vm) {
        Ok(r) => r,
        Err(e) => {
            note_error(&e);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cond(function_index: u16, operator: u8, comparison_value: f32, param1: u32, param2: u32) -> TargetCondition {
        TargetCondition {
            operator,
            comparison_value,
            function_index,
            param1,
            param2,
            run_on: 0,
            reference: FormId(0),
        }
    }

    #[test]
    fn test_evaluate_conditions_speaker_and_stage() {
        let mut ctx = ConditionContext::default();
        let npc_id = FormId(0x00012345);
        let quest_id = FormId(0x000abcde);

        ctx.speaker = Some(npc_id);
        ctx.quest_stages.insert(quest_id, 20);

        // 条件 1: GetIsID == 1 (話者が npc_id)
        let cond1 = cond(FN_GET_IS_ID, 0, 1.0, npc_id.0, 0);
        // 条件 2: GetStage == 20 (一致)
        let cond2 = cond(FN_GET_STAGE, 0, 20.0, quest_id.0, 0);

        let vm = crate::vm::ScriptVm::default();
        assert!(evaluate_conditions(&[cond1.clone(), cond2.clone()], &ctx, &vm));

        // ステージが異なる場合は不一致
        ctx.quest_stages.insert(quest_id, 30);
        assert!(!evaluate_conditions(&[cond1, cond2], &ctx, &vm));
    }

    #[test]
    fn unknown_function_is_explicit_error_never_true() {
        let ctx = ConditionContext::default();
        let vm = crate::vm::ScriptVm::default();
        // インデックス 9999 はテーブルに存在しない
        let c = cond(9999, 0, 1.0, 0, 0);
        assert_eq!(
            evaluate_single_condition_ex(&c, &ctx, &vm),
            Err(ConditionError::UnsupportedFunction(9999))
        );
        // bool 版は fail-closed (false) で、エラーが数えられる
        reset_condition_error_count();
        assert!(!evaluate_single_condition(&c, &ctx, &vm));
        assert_eq!(condition_error_count(), 1);
    }

    #[test]
    fn corrected_function_ids() {
        // Phase 3 で実データ+バイナリにより確定した ID 対応
        assert_eq!(FN_GET_DISTANCE, 1);
        assert_eq!(FN_GET_DISABLED, 35);
        assert_eq!(FN_GET_ITEM_COUNT, 47);
        assert_eq!(FN_GET_LEVEL, 80);
        assert_eq!(FN_GET_QUEST_VARIABLE, 79);
        assert_eq!(FN_GET_IN_SAME_CELL, 32);
        assert_eq!(FN_GET_QUEST_RUNNING, 56);
        assert_eq!(FN_GET_SCRIPT_VARIABLE, 53);
        assert_eq!(FN_GET_IS_VOICE_TYPE, 427);
    }

    #[test]
    fn get_disabled_is_not_a_distance() {
        // fn 35 = GetDisabled: 無効化された参照で 1、距離とは無関係
        let mut ctx = ConditionContext::default();
        ctx.reference_subject.disabled = true;
        let mut c = cond(FN_GET_DISABLED, 0, 1.0, 0, 0);
        c.run_on = 2;
        let vm = crate::vm::ScriptVm::default();
        assert!(evaluate_single_condition(&c, &ctx, &vm));
        ctx.reference_subject.disabled = false;
        assert!(!evaluate_single_condition(&c, &ctx, &vm));
    }

    #[test]
    fn get_level_and_item_count_are_distinct() {
        // fn 80 = GetLevel (パラメータ無し)、fn 47 = GetItemCount (param1 = アイテム)
        let mut ctx = ConditionContext::default();
        ctx.subject.level = 20;
        let item = FormId(0x00000ABC);
        ctx.subject.inventory.insert(item, 3);
        let vm = crate::vm::ScriptVm::default();
        let lvl = cond(FN_GET_LEVEL, 0, 20.0, 0, 0);
        assert!(evaluate_single_condition(&lvl, &ctx, &vm));
        let cnt = cond(FN_GET_ITEM_COUNT, 3 << 5, 2.0, item.0, 0); // >= 2
        assert!(evaluate_single_condition(&cnt, &ctx, &vm));
        let cnt2 = cond(FN_GET_ITEM_COUNT, 0, 4.0, item.0, 0); // == 4 は偽
        assert!(!evaluate_single_condition(&cnt2, &ctx, &vm));
    }

    #[test]
    fn get_distance_uses_positions() {
        // fn 1 = GetDistance: (0,0,0) から (300,400,0) は 500
        let mut ctx = ConditionContext::default();
        let target_ref = FormId(0x00022222);
        ctx.positions.insert(target_ref, Vec3::new(300.0, 400.0, 0.0));
        let vm = crate::vm::ScriptVm::default();
        let c = cond(FN_GET_DISTANCE, 0, 500.0, target_ref.0, 0);
        assert!(evaluate_single_condition(&c, &ctx, &vm));
        let c2 = cond(FN_GET_DISTANCE, 2 << 5, 600.0, target_ref.0, 0); // > 600 は偽
        assert!(!evaluate_single_condition(&c2, &ctx, &vm));
    }

    #[test]
    fn get_distance_unknown_ref_is_flt_max_not_zero() {
        // 位置が引けない参照との距離は原典 FUN_004edbf0 の初期値
        // FLT_MAX であり 0 ではない。`< 3500` ゲートは不成立、
        // `> 3500` は成立する (MS02Battle スパムの再発防止)。
        let ctx = ConditionContext::default();
        let unknown_ref = FormId(0x00033333);
        let vm = crate::vm::ScriptVm::default();
        let lt = cond(FN_GET_DISTANCE, 4 << 5, 3500.0, unknown_ref.0, 0); // < 3500
        assert!(!evaluate_single_condition(&lt, &ctx, &vm));
        let gt = cond(FN_GET_DISTANCE, 2 << 5, 3500.0, unknown_ref.0, 0); // > 3500
        assert!(evaluate_single_condition(&gt, &ctx, &vm));
    }

    #[test]
    fn use_global_comparison_bit() {
        // bit 2 (Use Global): 比較値のビット列 = GLOB FormID
        let mut ctx = ConditionContext::default();
        let glob_id = FormId(0x00003333);
        ctx.global_values.insert(glob_id, 7.0);
        ctx.quest_stages.insert(FormId(0x00004444), 7);
        let vm = crate::vm::ScriptVm::default();
        let mut c = cond(FN_GET_STAGE, 0x04, f32::from_bits(glob_id.0), 0x00004444, 0);
        c.operator = 0x04; // == + Use Global
        assert!(evaluate_single_condition(&c, &ctx, &vm));
        ctx.quest_stages.insert(FormId(0x00004444), 8);
        assert!(!evaluate_single_condition(&c, &ctx, &vm));
    }

    #[test]
    fn run_on_target_bit_override() {
        // bit 1: run_on フィールドが Subject でも対象は Target になる
        let mut ctx = ConditionContext::default();
        ctx.subject.level = 1;
        ctx.target_subject.level = 9;
        let vm = crate::vm::ScriptVm::default();
        let mut c = cond(FN_GET_LEVEL, 0x02, 9.0, 0, 0);
        c.operator = 0x02; // == + Run-on-Target
        assert!(evaluate_single_condition(&c, &ctx, &vm));
    }

    #[test]
    #[test]
    fn comparison_is_exact_float_per_canon() {
        // 参照元: 原典 FUN_005add30 — 比較は float の厳密比較で epsilon は無い。
        // FN_IS_WIN32 は常に 1.0 を返すため、1e-4 未満の差で旧実装と
        // 結果が分かれる値を使って検証する。
        let ctx = ConditionContext::default();
        let vm = crate::vm::ScriptVm::default();
        // == : 1.0 と 1.00001 は等しくない
        let c = cond(FN_IS_WIN32, 0 << 5, 1.00001, 0, 0);
        assert_eq!(evaluate_single_condition_ex(&c, &ctx, &vm), Ok(false));
        // != : 等しくないので true
        let c = cond(FN_IS_WIN32, 1 << 5, 1.00001, 0, 0);
        assert_eq!(evaluate_single_condition_ex(&c, &ctx, &vm), Ok(true));
        // <= : 1.0 <= 0.99999 は false
        let c = cond(FN_IS_WIN32, 5 << 5, 0.99999, 0, 0);
        assert_eq!(evaluate_single_condition_ex(&c, &ctx, &vm), Ok(false));
        // >= : 1.0 >= 1.00001 は false
        let c = cond(FN_IS_WIN32, 3 << 5, 1.00001, 0, 0);
        assert_eq!(evaluate_single_condition_ex(&c, &ctx, &vm), Ok(false));
        // 完全一致はもちろん true
        let c = cond(FN_IS_WIN32, 0 << 5, 1.0, 0, 0);
        assert_eq!(evaluate_single_condition_ex(&c, &ctx, &vm), Ok(true));
    }

    #[test]
    fn or_group_short_circuits_per_canon() {
        // 参照元: 原典 FUN_005ade90 — OR グループの結果が true に確定したら
        // 残りのグループ員は評価されない。未実装関数 (評価エラー) を含む
        // グループ員が後にあっても、確定済みグループは失敗しない。
        let ctx = ConditionContext::default();
        let vm = crate::vm::ScriptVm::default();
        let unsupported: u16 = 999;
        // グループ: [IsWin32 == 1 (OR), 未実装関数 == 0, IsWin32 == 1 (閉じ)]
        let conditions = vec![
            cond(FN_IS_WIN32, (0 << 5) | 0x01, 1.0, 0, 0),
            cond(unsupported, (0 << 5) | 0x01, 0.0, 0, 0),
            cond(FN_IS_WIN32, 0 << 5, 1.0, 0, 0),
        ];
        assert_eq!(evaluate_conditions_ex(&conditions, &ctx, &vm), Ok(true));
        // グループが未確定 (先頭が false) なら次のグループ員は評価され、
        // 未実装関数のエラーが伝播する。
        let conditions = vec![
            cond(FN_IS_WIN32, (0 << 5) | 0x01, 0.0, 0, 0),
            cond(unsupported, (0 << 5) | 0x01, 0.0, 0, 0),
            cond(FN_IS_WIN32, 0 << 5, 1.0, 0, 0),
        ];
        assert!(evaluate_conditions_ex(&conditions, &ctx, &vm).is_err());
    }

    #[test]
    fn invalid_comparison_type_is_true_per_canon() {
        // 参照元: 原典 FUN_005add30 — 比較演算子 6 / 7 はどの分岐にも
        // 入らず、関数は true を返す。旧テストが期待したエラーは
        // 原典に無い発明だったため Step 12 で正典どおりに変更した。
        let ctx = ConditionContext::default();
        let vm = crate::vm::ScriptVm::default();
        let c = cond(FN_GET_LEVEL, 6 << 5, 1.0, 0, 0);
        assert_eq!(evaluate_single_condition_ex(&c, &ctx, &vm), Ok(true));
        let c = cond(FN_GET_LEVEL, 7 << 5, 1.0, 0, 0);
        assert_eq!(evaluate_single_condition_ex(&c, &ctx, &vm), Ok(true));
    }

    #[test]
    fn quest_variable_zero_does_not_fall_through() {
        // CHANGESET-JUDGMENT の指摘: クエスト変数の正しい値が 0.0 のとき、
        // 旧実装は参照経路へ落ちて別ストアの値 (ここでは 5.0) を返し得た。
        use fo3_esm::{QuestRecord, ScptRecord, ScriptHeader, ScriptLocalVar, ScriptType};
        let quest_id = FormId(0x0000A001);
        let script_id = FormId(0x0000A002);
        let mut vm = crate::vm::ScriptVm::default();
        let mut quest = QuestRecord::default();
        quest.form_id = quest_id;
        quest.script_form_id = Some(script_id);
        vm.quest_manager.quests.insert(quest_id, quest);
        let scpt = ScptRecord {
            form_id: script_id,
            edid: "TestQuestScript".to_string(),
            header: ScriptHeader {
                ref_count: 0,
                compiled_size: 0,
                variable_count: 1,
                script_type: ScriptType::Quest,
                flags: 0,
            },
            bytecode: Vec::new(),
            source_text: None,
            local_vars: vec![ScriptLocalVar {
                index: 1,
                var_type: 0,
                name: "myvar".to_string(),
            }],
            ref_objects: Vec::new(),
            ref_vars: Vec::new(),
        };
        vm.scripts.insert(script_id, scpt);
        // クエスト変数の正しい値は 0.0
        vm.quest_manager
            .quest_variables
            .insert(quest_id, HashMap::from([("myvar".to_string(), 0.0)]));
        // デコイ: 参照経路が見つけ得る別ストアの値
        vm.attached_scripts.insert(quest_id, script_id);
        vm.locals.insert(format!("{:08X}.myvar", quest_id.0), 5.0);

        let ctx = ConditionContext::default();
        let is_zero = cond(FN_GET_QUEST_VARIABLE, 0, 0.0, quest_id.0, 1);
        assert!(evaluate_single_condition(&is_zero, &ctx, &vm));
        let is_five = cond(FN_GET_QUEST_VARIABLE, 0, 5.0, quest_id.0, 1);
        assert!(!evaluate_single_condition(&is_five, &ctx, &vm));

        // 値が設定されれば当然その値を返す
        vm.quest_manager
            .quest_variables
            .insert(quest_id, HashMap::from([("myvar".to_string(), 3.0)]));
        let is_three = cond(FN_GET_QUEST_VARIABLE, 0, 3.0, quest_id.0, 1);
        assert!(evaluate_single_condition(&is_three, &ctx, &vm));
    }

    #[test]
    fn faction_family() {
        let mut ctx = ConditionContext::default();
        let fact = FormId(0x00055555);
        ctx.subject.factions.insert(fact, 2);
        let vm = crate::vm::ScriptVm::default();
        assert!(evaluate_single_condition(&cond(FN_GET_IN_FACTION, 0, 1.0, fact.0, 0), &ctx, &vm));
        assert!(evaluate_single_condition(&cond(FN_GET_FACTION_RANK, 0, 2.0, fact.0, 0), &ctx, &vm));
        // 非所属は -1
        let other = FormId(0x00066666);
        assert!(evaluate_single_condition(&cond(FN_GET_FACTION_RANK, 0, -1.0, other.0, 0), &ctx, &vm));
    }

    // --- Step 13: FUN_005ae510 / FUN_005ade90 の deferred 評価 ---

    /// 演算子エンコーディング: (op << 5) | or_flag。
    fn op(operator_type: u8, or: bool) -> u8 {
        (operator_type << 5) | if or { 1 } else { 0 }
    }

    #[test]
    fn deferred_single_get_disposition() {
        let ctx = ConditionContext::default(); // disposition = 0
        let vm = crate::vm::ScriptVm::default();
        // GetDisposition > 50 は不成立。演算子 > (2) なら special。
        let (passed, special) = evaluate_single_condition_deferred(
            &cond(FN_GET_DISPOSITION, op(2, false), 50.0, 0, 0),
            &ctx,
            &vm,
        )
        .unwrap();
        assert!(!passed && special);
        // >= (3) でも special。
        let (passed, special) = evaluate_single_condition_deferred(
            &cond(FN_GET_DISPOSITION, op(3, false), 50.0, 0, 0),
            &ctx,
            &vm,
        )
        .unwrap();
        assert!(!passed && special);
        // == (0) では special にならない。
        let (passed, special) = evaluate_single_condition_deferred(
            &cond(FN_GET_DISPOSITION, op(0, false), 50.0, 0, 0),
            &ctx,
            &vm,
        )
        .unwrap();
        assert!(!passed && !special);
        // 成立時は special は常に false。
        let (passed, special) = evaluate_single_condition_deferred(
            &cond(FN_GET_DISPOSITION, op(2, false), -1.0, 0, 0),
            &ctx,
            &vm,
        )
        .unwrap();
        assert!(passed && !special);
    }

    #[test]
    fn deferred_single_has_friend_disposition() {
        let ctx = ConditionContext::default(); // has_friend_disposition = false
        let vm = crate::vm::ScriptVm::default();
        // 演算子によらず不成立なら special。
        let (passed, special) = evaluate_single_condition_deferred(
            &cond(FN_HAS_FRIEND_DISPOSITION, op(0, false), 1.0, 0, 0),
            &ctx,
            &vm,
        )
        .unwrap();
        assert!(!passed && special);
    }

    #[test]
    fn deferred_list_outcomes() {
        let ctx = ConditionContext::default();
        let vm = crate::vm::ScriptVm::default();
        let disp_fail = cond(FN_GET_DISPOSITION, op(2, false), 50.0, 0, 0);
        let plain_fail = cond(FN_GET_IS_ID, op(0, false), 1.0, 0x777, 0);
        let plain_pass = cond(FN_GET_IS_ID, op(0, false), 0.0, 0, 0);

        // 空リスト: (true, false)
        let out = evaluate_conditions_deferred(&[], &ctx, &vm).unwrap();
        assert_eq!(
            out,
            ConditionOutcome {
                passed: true,
                deferred: false
            }
        );
        // 全成立: (true, false)
        let out = evaluate_conditions_deferred(&[plain_pass.clone()], &ctx, &vm).unwrap();
        assert_eq!(
            out,
            ConditionOutcome {
                passed: true,
                deferred: false
            }
        );
        // 先送り可能な失敗のみ: (false, true) — failed が立たないため
        // deferred は落ちない。
        let out = evaluate_conditions_deferred(&[disp_fail.clone()], &ctx, &vm).unwrap();
        assert_eq!(
            out,
            ConditionOutcome {
                passed: false,
                deferred: true
            }
        );
        // 先送り可能な失敗 + 通常の失敗: failed が立ち deferred は落ちる。
        let out =
            evaluate_conditions_deferred(&[disp_fail.clone(), plain_fail.clone()], &ctx, &vm)
                .unwrap();
        assert_eq!(
            out,
            ConditionOutcome {
                passed: false,
                deferred: false
            }
        );
        // 通常の失敗のみ: (false, false)
        let out = evaluate_conditions_deferred(&[plain_fail], &ctx, &vm).unwrap();
        assert_eq!(
            out,
            ConditionOutcome {
                passed: false,
                deferred: false
            }
        );
    }

    #[test]
    fn deferred_or_group_outcomes() {
        let ctx = ConditionContext::default();
        let vm = crate::vm::ScriptVm::default();
        // OR グループ: [GetDisposition>50 (OR), HasFriendDisposition==1 (閉)]
        // 両員とも先送り可能な失敗 → グループは deferred。
        let g1 = cond(FN_GET_DISPOSITION, op(2, true), 50.0, 0, 0);
        let g2 = cond(FN_HAS_FRIEND_DISPOSITION, op(0, false), 1.0, 0, 0);
        let out = evaluate_conditions_deferred(&[g1, g2], &ctx, &vm).unwrap();
        assert_eq!(
            out,
            ConditionOutcome {
                passed: false,
                deferred: true
            }
        );
        // OR グループ: [GetDisposition>50 (OR), GetIsID==0x777 (閉)]
        // 閉じ員が通常の失敗 → groupFailed が立ち deferred は落ちる。
        let g1 = cond(FN_GET_DISPOSITION, op(2, true), 50.0, 0, 0);
        let g2 = cond(FN_GET_IS_ID, op(0, false), 1.0, 0x777, 0);
        let out = evaluate_conditions_deferred(&[g1, g2], &ctx, &vm).unwrap();
        assert_eq!(
            out,
            ConditionOutcome {
                passed: false,
                deferred: false
            }
        );
        // OR グループ: [GetIsID==0x777 (OR), GetIsID==0 (閉)] → 後員成立で通過。
        let g1 = cond(FN_GET_IS_ID, op(0, true), 1.0, 0x777, 0);
        let g2 = cond(FN_GET_IS_ID, op(0, false), 0.0, 0, 0);
        let out = evaluate_conditions_deferred(&[g1, g2], &ctx, &vm).unwrap();
        assert_eq!(
            out,
            ConditionOutcome {
                passed: true,
                deferred: false
            }
        );
    }

    #[test]
    fn get_lock_level_reads_subject_state() {
        let mut ctx = ConditionContext::default();
        ctx.subject.lock_level = 75;
        let vm = crate::vm::ScriptVm::default();
        // GetLockLevel == 75
        assert!(evaluate_single_condition(
            &cond(FN_GET_LOCK_LEVEL, op(0, false), 75.0, 0, 0),
            &ctx,
            &vm
        ));
        // 錠なし (既定 0) の対象は 0
        let ctx2 = ConditionContext::default();
        assert!(evaluate_single_condition(
            &cond(FN_GET_LOCK_LEVEL, op(0, false), 0.0, 0, 0),
            &ctx2,
            &vm
        ));
    }

    #[test]
    fn get_is_id_player_base_on_player_ref_target() {
        let mut ctx = ConditionContext::default();
        ctx.target = Some(FormId(PLAYER_REF_ID));
        let vm = crate::vm::ScriptVm::new();
        let mut c = cond(FN_GET_IS_ID, op(0, false), 1.0, 0x0000_0007, 0);
        c.run_on = 1; // Target
        assert!(evaluate_single_condition(&c, &ctx, &vm));
    }
}

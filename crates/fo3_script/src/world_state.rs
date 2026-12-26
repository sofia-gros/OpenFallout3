//! スクリプト VM が保持するワールド・アクター・派閥・スペル・パーク状態ストア。
//!
//! 01節 M-1 / U-1 是正: SCDA ディスパッチで `seam` に落ちていた
//! 位置/角度/生死/戦闘/派閥/スペル/パーク/メモ/状態フラグ群を型付きで保持する。

use fo3_esm::FormId;
use std::collections::{HashMap, HashSet};

/// プレイヤー所持品の変更ジャーナル項目 (VM → エンジン同期用)。
/// 根拠: `OpenFallout3-source/include/ExtraContainerChanges.h`
/// (原典では `ExtraContainerChanges` 単一正本だが、現状 VM とエンジンが
/// 分離しているため、スクリプト実行による差分を順序付きで伝達する)。
#[derive(Clone, Debug, PartialEq)]
pub enum PlayerInventoryOp {
    /// アイテム追加 (`AddItem` / `AddItemHealthPercent` / `AddNote`)。
    Add {
        item: FormId,
        count: u32,
        /// 耐久度割合 (0.0..=1.0)。`AddItemHealthPercent` 指定時のみ `Some`。
        health_percent: Option<f32>,
    },
    /// アイテム削除 (`RemoveItem` / `Drop` / `RemoveNote`)。
    Remove { item: FormId, count: u32 },
    /// 所持品全消去 (`RemoveAllItems`)。
    Clear,
    /// 装備中武器の耐久度割合変更 (`SetWeaponHealthPerc`, 0.0..=1.0)。
    SetEquippedWeaponCondition { condition: f32 },
}

/// プレイヤー装備の変更ジャーナル項目 (VM → エンジン同期用)。
/// 根拠: `OpenFallout3-source/src/fallout_shared/f3blk_00520000_o2.cpp` (`FUN_0053cf40`)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerEquipOp {
    /// 対象アイテムの FormID。
    pub item: FormId,
    /// `true` = 装備 (`EquipItem`), `false` = 解除 (`UnequipItem`)。
    pub equip: bool,
}

/// SCDA スクリプトから読み書きされるワールド・アクター状態群。
#[derive(Clone, Debug, Default)]
pub struct VmWorldState {
    /// 参照のワールド座標 [X, Y, Z] (`GetPos` / `SetPos`)
    pub ref_positions: HashMap<FormId, [f32; 3]>,
    /// 参照のオイラー角 [X, Y, Z] (度単位; `GetAngle` / `SetAngle`)
    pub ref_angles: HashMap<FormId, [f32; 3]>,
    /// 参照のスケール倍率 (`GetScale` / `SetScale`)
    pub ref_scales: HashMap<FormId, f32>,
    /// 死亡済み参照 (`GetDead` / `Kill` / `Resurrect`)
    pub dead_refs: HashSet<FormId>,
    /// エンジン側へ伝達する Kill 要求キュー (`Kill`, idx 139)
    pub kill_requests: Vec<FormId>,
    /// エンジン側へ伝達する Resurrect 要求キュー (`Resurrect`, idx 140)
    pub resurrect_requests: Vec<FormId>,
    /// 不死フラグ (`SetEssential`, idx 3)
    pub essential_actors: HashSet<FormId>,
    /// 警戒状態 (`SetAlert`, idx 90)
    pub alerted_actors: HashSet<FormId>,
    /// 破壊済みフラグ (`GetDestroyed` / `SetDestroyed`, idx 203/204)
    pub destroyed_refs: HashSet<FormId>,
    /// ゴースト状態 (`SetGhost`, idx 236)
    pub ghost_actors: HashSet<FormId>,
    /// 気絶状態 (`SetUnconscious` / `GetUnconscious`, idx 241/242)
    pub unconscious_actors: HashSet<FormId>,
    /// 拘束状態 (`SetRestrained` / `GetRestrained`, idx 243/244)
    pub restrained_actors: HashSet<FormId>,
    /// 強制隠密 (`SetForceSneak`, idx 211)
    pub force_sneak_actors: HashSet<FormId>,
    /// 削除予約 (`MarkForDelete`, idx 443)
    pub marked_for_delete: HashSet<FormId>,
    /// コンパニオンフラグ (`SetPlayerTeammate`, idx 453)
    pub player_teammates: HashSet<FormId>,
    /// 戦闘目標 (`StartCombat` / `StopCombat`, idx 22/23)
    pub combat_targets: HashMap<FormId, FormId>,
    /// アクター所持スペル (`AddSpell` / `RemoveSpell` / `Dispel`, idx 28/29/322)
    pub actor_spells: HashMap<FormId, HashSet<FormId>>,
    /// アクター所持パークとランク (`AddPerk` / `RemovePerk`, idx 374/424)
    pub actor_perks: HashMap<FormId, HashMap<FormId, u8>>,
    /// プレイヤー累計経験値 (`RewardXP`, idx 375)
    pub player_xp: f64,
    /// プレイヤー所持メモ (`AddNote` / `RemoveNote` / `GetHasNote`, idx 380/381/382)
    pub player_notes: HashSet<FormId>,
    /// プレイヤーと会話済み NPC (`GetTalkedToPC`, idx 50)
    pub talked_to_pc: HashSet<FormId>,
    /// 再生済み `SAY_ONCE` (0x04) ダイアログ INFO FormID 集合
    pub said_once_infos: HashSet<FormId>,
    /// 派閥間反応 (`SetEnemy` / `SetAlly` / `SetFactionReaction`, idx 120/121/168)
    pub faction_reactions: HashMap<(FormId, FormId), i32>,
    /// アクター派閥ランク (`SetFactionRank` / `AddToFaction` / `RemoveFromFaction`, idx 137/383/384)
    pub actor_faction_ranks: HashMap<(FormId, FormId), i8>,
    /// 装備中アイテム (`EquipItem` / `UnequipItem`, idx 238/239)
    pub equipped_items: HashMap<FormId, HashSet<FormId>>,
    /// AI 無効化アクター (`SetActorsAI`, idx 395)
    pub actors_ai_disabled: HashSet<FormId>,
    /// プレイヤー統計カウンタ (`ModPCMiscStat` / `GetPCMiscStat`, idx 311/312)
    pub misc_stats: HashMap<u16, i32>,
    /// 終了要求 (`ExitGame`, idx 437)
    pub exit_game_requested: bool,
    /// アクター好感度差分 (`ModDisposition`, idx 83)
    pub dispositions: HashMap<FormId, i32>,
    /// 会話開始要求 (`StartConversation` 86 / `StartRadioConversation` 470): (話者, 相手, トピック)
    pub conversation_requests: Vec<(FormId, FormId, Option<FormId>)>,
    /// 注視対象 (`Look` 92 / `StopLook` 93): アクター -> 対象参照
    pub look_targets: HashMap<FormId, FormId>,
    /// 検知イベント (`CreateDetectionEvent`, idx 104): (発生源, レベル)
    pub detection_events: Vec<(FormId, u32)>,
    /// スクリプトパッケージ解除要求 (`RemoveScriptPackage`, idx 152)
    pub removed_script_packages: Vec<FormId>,
    /// GMST キャッシュ (`GetGameSetting`, idx 256)
    pub game_settings: HashMap<String, f64>,
    /// クエストアイテム化参照 (`SetQuestObject`, idx 269)
    pub quest_objects: HashSet<FormId>,
    /// アクティブなエフェクトシェーダー (`PlayMagicShaderVisuals` 291 / `StopMagicShaderVisuals` 293)
    pub active_effect_shaders: HashMap<FormId, FormId>,
    /// アクター不透明度 (`SetActorAlpha` / `saa`, idx 297)
    pub actor_alpha: HashMap<FormId, f32>,
    /// 解除済み実績 (`AddAchievement`, idx 330)
    pub achievements: HashSet<u32>,
    /// UI メニュー開放要求 (`ShowBarterMenu` 371 / `ShowRepairMenu` 378 / `ShowBarberMenu` 497 / `ShowPlasticSurgeonMenu` 498 / `OpenTeammateContainer` 456)
    pub menu_requests: Vec<(String, FormId)>,
    /// セル ImageSpace 上書き (`SetCellImageSpace`, idx 406)
    pub cell_image_spaces: HashMap<FormId, FormId>,
    /// Pip-Boy ラジオ選局 (`PipBoyRadio`, idx 423)
    pub pipboy_radio_station: Option<FormId>,
    /// BGM 再生要求 (`PlayMusic`, idx 511)
    pub music_requests: Vec<FormId>,
    /// NPC ラジオ放送フラグ (`SetNPCRadio`, idx 452)
    pub npc_radio_flags: HashMap<FormId, bool>,
    /// VATS 強制ターゲット (`SetVATSTarget`, idx 491)
    pub vats_target: Option<FormId>,
    /// 武器耐久度割合 (`SetWeaponHealthPerc`, idx 501)
    pub weapon_health_perc: HashMap<FormId, f32>,
    /// AI リセット要求 (`ResetAI`, idx 506)
    pub reset_ai_requests: Vec<FormId>,
    /// クリティカル段階 (`SetCriticalStage`, idx 530)
    pub critical_stages: HashMap<FormId, u32>,
    /// 最小使用フラグ (`SetMinimalUse`, idx 552)
    pub minimal_use_refs: HashSet<FormId>,
    /// 全地雷無効化要求回数 (`DisableAllMines`, idx 559)
    pub disable_all_mines_requests: u32,
    /// 実行時 FormList 追加要素 (`AddFormToFormList`, idx 563)
    pub form_list_additions: HashMap<FormId, Vec<FormId>>,
    /// 実行時 LeveledList 追加要素 (`AddItemToLeveledList`, idx 566)
    pub leveled_list_additions: HashMap<FormId, Vec<(FormId, u16, u16)>>,
    /// エンジン同期状態: プレイヤー隠密中 (`IsSneaking`, idx 286)
    pub player_is_sneaking: bool,
    /// エンジン同期状態: 室内セルか (`IsInInterior`, idx 300)
    pub player_is_in_interior: bool,
    /// エンジン同期状態: 一人称視点か (`IsPC1stPerson`, idx 392)
    pub player_is_1st_person: bool,
    /// エンジン同期状態: 遊泳中か (`IsSwimming`, idx 185)
    pub player_is_swimming: bool,
    /// エンジン同期状態: 抜刀中か (`IsWeaponOut`, idx 101)
    pub player_weapon_out: bool,
    /// エンジン同期状態: 降雨中か (`IsRaining`, idx 62)
    pub is_raining: bool,
    /// エンジン同期状態: 現在ワールドスペース (`GetInWorldspace`, idx 310)
    pub current_worldspace: Option<FormId>,
    /// エンジン同期状態: 現在エンカウンターゾーン (`GetInZone`, idx 446)
    pub current_encounter_zone: Option<FormId>,
    /// エンジン同期状態: アクター所属セル (`GetInSameCell` 32 / `GetInCellParam` 230)
    pub actor_cells: HashMap<FormId, FormId>,
    /// エンジン同期状態: 実行中パッケージ (`GetIsCurrentPackage` 161 / `GetCurrentAIPackage` 110)
    pub actor_packages: HashMap<FormId, FormId>,
    /// エンジン同期状態: 着席状態 (`GetSitting`, idx 159)
    pub actor_sitting: HashMap<FormId, u8>,
    /// エンジン同期状態: 睡眠状態 (`GetSleeping`, idx 49)
    pub actor_sleeping: HashMap<FormId, u8>,
    /// エンジン同期状態: プレイヤーを検知中のアクター (`GetDetected`, idx 45)
    pub actor_detected: HashSet<FormId>,
    /// エンジン同期状態: 殺害者マップ (`IsKiller`, idx 409): 被害者 -> 殺害者
    pub actor_killers: HashMap<FormId, FormId>,
    /// エンジン同期状態: 子供アクター集合 (`IsChild`, idx 365)
    pub actor_is_child: HashSet<FormId>,
    /// エンジン同期状態: クリーチャー種別 (`GetIsCreatureType`, idx 438)
    pub actor_creature_types: HashMap<FormId, u8>,
    /// エンジン同期状態: 欠損部位 (`IsLimbGone`, idx 398)
    pub actor_missing_limbs: HashMap<FormId, HashSet<u8>>,
    /// エンジン同期状態: 単発 (Clamp) アニメーション再生中の参照 (`IsAnimPlaying`, idx 296)
    pub anim_playing_refs: HashSet<FormId>,
    /// 押し飛ばし要求 (`PushActorAway`, idx 394): (対象, 発生源, 強度)
    pub push_actor_requests: Vec<(FormId, FormId, f32)>,
    /// プレイヤー所持品変更ジャーナル (VM → エンジン SSOT 同期用)
    pub pending_player_inventory_ops: Vec<PlayerInventoryOp>,
    /// プレイヤー装備変更ジャーナル (VM → エンジン SSOT 同期用)
    pub pending_player_equip_ops: Vec<PlayerEquipOp>,
}

impl VmWorldState {
    /// SCDA 軸コード (`'X'`/`'Y'`/`'Z'` または 0/1/2) を配列添字 0..=2 へ変換する。
    pub fn axis_index(raw: f64) -> usize {
        match raw as u32 {
            88 | 120 | 0 => 0, // 'X' / 'x' / 0
            89 | 121 | 1 => 1, // 'Y' / 'y' / 1
            90 | 122 | 2 => 2, // 'Z' / 'z' / 2
            _ => 2,
        }
    }
}

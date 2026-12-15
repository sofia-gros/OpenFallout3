//! # スクリプトオペコードおよび関数テーブル
//!
//! 参照元:
//! - `references/openmw/components/esm4/script.hpp`
//! - `references/bevyout/docs/plans/M7_SCRIPTING_ARCHITECTURE_ROADMAP.md`
//! - `references/openmw/components/esm4/loadinfo.cpp:81-105`

/// スクリプト基本オペコード (SCDA バイトコード)
pub mod opcodes {
    /// スクリプトイベントブロック開始 (`Begin [Event]`)
    pub const OP_BEGIN: u16 = 0x0010;
    /// ブロック終了 (`End`)
    pub const OP_END: u16 = 0x0011;
    /// 短整数ローカル変数宣言 (`short`)
    pub const OP_SHORT: u16 = 0x0012;
    /// 長整数ローカル変数宣言 (`long`)
    pub const OP_LONG: u16 = 0x0013;
    /// 浮動小数点ローカル変数宣言 (`float`)
    pub const OP_FLOAT: u16 = 0x0014;
    /// 変数代入 (`set [var] to [expr]`)
    pub const OP_SET: u16 = 0x0015;
    /// 条件分岐開始 (`if [condition]`)
    pub const OP_IF: u16 = 0x0016;
    /// 条件分岐代替 (`else`)
    pub const OP_ELSE: u16 = 0x0017;
    /// 条件分岐継続 (`elseif`)
    pub const OP_ELSEIF: u16 = 0x0018;
    /// 条件分岐終了 (`endif`)
    pub const OP_ENDIF: u16 = 0x0019;
    /// 早期脱出 (`return`)
    pub const OP_RETURN: u16 = 0x001E;
}


/// スクリプトコマンド系の定数 (SCDA 側で使用。条件関数とは別途管理する)
/// 参照元: `references/openmw/components/esm4/script.hpp`
pub mod functions {
    /// クエストステージ設定 (`SetStage [QuestFormID] [Stage]`)
    pub const FN_SET_STAGE: u16 = 0x0049;
    /// クエスト開始 (`StartQuest [QuestFormID]`)
    pub const FN_START_QUEST: u16 = 0x004A;
    /// クエスト停止 (`StopQuest [QuestFormID]`)
    pub const FN_STOP_QUEST: u16 = 0x004B;
    /// アイテム追加 (`AddItem [ItemFormID] [Count]`)
    pub const FN_ADD_ITEM: u16 = 0x0052;
    /// アイテム除去 (`RemoveItem [ItemFormID] [Count]`)
    pub const FN_REMOVE_ITEM: u16 = 0x0053;
    /// オブジェクトアクティベート (`Activate [Activator]`)
    pub const FN_ACTIVATE: u16 = 0x0066;
    /// オブジェクト有効化 (`Enable`)
    pub const FN_ENABLE: u16 = 0x0070;
    /// オブジェクト無効化 (`Disable`)
    pub const FN_DISABLE: u16 = 0x0071;
    /// ドア・コンテナ解錠 (`Unlock`)
    pub const FN_UNLOCK: u16 = 0x0078;
    /// ドア・コンテナ施錠 (`Lock [Level]`)
    pub const FN_LOCK: u16 = 0x0079;
    /// セリフ発話 (`Say [TopicFormID]`)
    pub const FN_SAY: u16 = 0x00A0;
    /// 会話開始 (`StartConversation [ActorFormID]`)
    pub const FN_START_CONVERSATION: u16 = 0x00A1;


    // =====================================================================
    // CTDA 条件関数 (インデックスは Fallout3.exe 内 ScriptFunction テーブル
    // VA 0xF54B78, stride 0x28 から直接抽出して検証済み — Phase 3, 2026-12-04。
    // テーブル +0x08 の値が (index | 0x1000) であることも全スロットで照合した。
    // OpenMW ESM4 関数表は相互確認用 (実データのパラメータ形態とも一致)。
    // =====================================================================

    /// 条件関数 `GetDistance` (実データ使用 719 件)
    pub const FN_GET_DISTANCE: u16 = 1;
    /// 条件関数 `GetLocked` (実データ使用 34 件)
    pub const FN_GET_LOCKED: u16 = 5;
    /// 条件関数 `GetLockLevel` (ScriptFunction テーブル idx 65、
    /// 条件ハンドラ FUN_0050f430: ロックエクストラのレベルを返す)
    pub const FN_GET_LOCK_LEVEL: u16 = 65;
    /// 条件関数 `GetActorValue` (実データ使用 1640 件)
    pub const FN_GET_ACTOR_VALUE: u16 = 14;
    /// 条件関数 `GetCurrentTime` (実データ使用 152 件)
    pub const FN_GET_CURRENT_TIME: u16 = 18;
    /// 条件関数 `GetScale` (実データ使用 1 件)
    pub const FN_GET_SCALE: u16 = 24;
    /// 条件関数 `IsMoving` (実データ使用 37 件)
    pub const FN_IS_MOVING: u16 = 25;
    /// 条件関数 `GetLineOfSight` (実データ使用 1 件)
    pub const FN_GET_LINE_OF_SIGHT: u16 = 27;
    /// 条件関数 `GetInSameCell` (実データ使用 60 件)
    pub const FN_GET_IN_SAME_CELL: u16 = 32;
    /// 条件関数 `GetDisabled` (実データ使用 65 件)
    pub const FN_GET_DISABLED: u16 = 35;
    /// 条件関数 `MenuMode` (実データ使用 11 件)
    pub const FN_MENU_MODE: u16 = 36;
    /// 条件関数 `GetDetected` (実データ使用 35 件)
    pub const FN_GET_DETECTED: u16 = 45;
    /// 条件関数 `GetDead` (実データ使用 437 件)
    pub const FN_GET_DEAD: u16 = 46;
    /// 条件関数 `GetItemCount` (実データ使用 922 件)
    pub const FN_GET_ITEM_COUNT: u16 = 47;
    /// 条件関数 `GetSleeping` (実データ使用 17 件)
    pub const FN_GET_SLEEPING: u16 = 49;
    /// 条件関数 `GetTalkedToPC` (実データ使用 360 件)
    pub const FN_GET_TALKED_TO_PC: u16 = 50;
    /// 条件関数 `GetScriptVariable` (実データ使用 1243 件)
    pub const FN_GET_SCRIPT_VARIABLE: u16 = 53;
    /// 条件関数 `GetQuestRunning` (実データ使用 130 件)
    pub const FN_GET_QUEST_RUNNING: u16 = 56;
    /// 条件関数 `GetStage` (実データ使用 3967 件)
    pub const FN_GET_STAGE: u16 = 58;
    /// 条件関数 `GetStageDone` (実データ使用 1298 件)
    pub const FN_GET_STAGE_DONE: u16 = 59;
    /// 条件関数 `GetFactionRankDifference` (実データ使用 4 件)
    pub const FN_GET_FACTION_RANK_DIFFERENCE: u16 = 60;
    /// 条件関数 `IsRaining` (実データ使用 16 件)
    pub const FN_IS_RAINING: u16 = 62;
    /// 条件関数 `GetAttacked` (実データ使用 8 件)
    pub const FN_GET_ATTACKED: u16 = 63;
    /// 条件関数 `GetIsCreature` (実データ使用 97 件)
    pub const FN_GET_IS_CREATURE: u16 = 64;
    /// 条件関数 `GetInCell` (実データ使用 1172 件)
    pub const FN_GET_IN_CELL: u16 = 67;
    /// 条件関数 `GetIsClass` (実データ使用 8 件)
    pub const FN_GET_IS_CLASS: u16 = 68;
    /// 条件関数 `GetIsRace` (実データ使用 6 件)
    pub const FN_GET_IS_RACE: u16 = 69;
    /// 条件関数 `GetIsSex` (実データ使用 630 件)
    pub const FN_GET_IS_SEX: u16 = 70;
    /// 条件関数 `GetInFaction` (実データ使用 3572 件)
    pub const FN_GET_IN_FACTION: u16 = 71;
    /// 条件関数 `GetIsID` (実データ使用 28035 件)
    pub const FN_GET_IS_ID: u16 = 72;
    /// 条件関数 `GetFactionRank` (実データ使用 74 件)
    pub const FN_GET_FACTION_RANK: u16 = 73;
    /// 条件関数 `GetGlobalValue` (実データ使用 437 件)
    pub const FN_GET_GLOBAL_VALUE: u16 = 74;
    /// 条件関数 `GetDisposition` (実データ使用 23 件)
    pub const FN_GET_DISPOSITION: u16 = 76;
    /// 条件関数 `GetRandomPercent` (実データ使用 798 件)
    pub const FN_GET_RANDOM_PERCENT: u16 = 77;
    /// 条件関数 `GetQuestVariable` (実データ使用 11793 件)
    pub const FN_GET_QUEST_VARIABLE: u16 = 79;
    /// 条件関数 `GetLevel` (実データ使用 144 件)
    pub const FN_GET_LEVEL: u16 = 80;
    /// 条件関数 `GetArmorRating` (実データ使用 1 件)
    pub const FN_GET_ARMOR_RATING: u16 = 81;
    /// 条件関数 `GetDeadCount` (実データ使用 677 件)
    pub const FN_GET_DEAD_COUNT: u16 = 84;
    /// 条件関数 `GetIsAlerted` (実データ使用 16 件)
    pub const FN_GET_IS_ALERTED: u16 = 91;
    /// 条件関数 `GetHeadingAngle` (実データ使用 6 件)
    pub const FN_GET_HEADING_ANGLE: u16 = 99;
    /// 条件関数 `IsWeaponOut` (実データ使用 64 件)
    pub const FN_IS_WEAPON_OUT: u16 = 101;
    /// 条件関数 `IsFacingUp` (実データ使用 37 件)
    pub const FN_IS_FACING_UP: u16 = 106;
    /// 条件関数 `GetKnockedState` (実データ使用 30 件)
    pub const FN_GET_KNOCKED_STATE: u16 = 107;
    /// 条件関数 `GetWeaponAnimType` (実データ使用 77 件)
    pub const FN_GET_WEAPON_ANIM_TYPE: u16 = 108;
    /// 条件関数 `IsWeaponSkillType` (実データ使用 4 件)
    pub const FN_IS_WEAPON_SKILL_TYPE: u16 = 109;
    /// 条件関数 `GetCurrentAIPackage` (実データ使用 24 件)
    pub const FN_GET_CURRENT_AI_PACKAGE: u16 = 110;
    /// 条件関数 `GetMinorCrimeCount` (実データ使用 14 件)
    pub const FN_GET_MINOR_CRIME_COUNT: u16 = 116;
    /// 条件関数 `GetMajorCrimeCount` (実データ使用 39 件)
    pub const FN_GET_MAJOR_CRIME_COUNT: u16 = 117;
    /// 条件関数 `IsGreetingPlayer` (実データ使用 1 件)
    pub const FN_IS_GREETING_PLAYER: u16 = 123;
    /// 条件関数 `HasBeenEaten` (実データ使用 1 件)
    pub const FN_HAS_BEEN_EATEN: u16 = 127;
    /// 条件関数 `GetPCIsSex` (実データ使用 663 件)
    pub const FN_GET_PC_IS_SEX: u16 = 131;
    /// 条件関数 `GetIsReference` (実データ使用 27 件)
    pub const FN_GET_IS_REFERENCE: u16 = 136;
    /// 条件関数 `IsTalking` (実データ使用 20 件)
    pub const FN_IS_TALKING: u16 = 141;
    /// 条件関数 `GetCurrentAIProcedure` (実データ使用 46 件)
    pub const FN_GET_CURRENT_AI_PROCEDURE: u16 = 143;
    /// 条件関数 `GetTrespassWarningLevel` (実データ使用 44 件)
    pub const FN_GET_TRESPASS_WARNING_LEVEL: u16 = 144;
    /// 条件関数 `IsTrespassing` (実データ使用 1 件)
    pub const FN_IS_TRESPASSING: u16 = 145;
    /// 条件関数 `GetOpenState` (実データ使用 15 件)
    pub const FN_GET_OPEN_STATE: u16 = 157;
    /// 条件関数 `GetSitting` (実データ使用 182 件)
    pub const FN_GET_SITTING: u16 = 159;
    /// 条件関数 `GetFurnitureMarkerID` (実データ使用 89 件)
    pub const FN_GET_FURNITURE_MARKER_ID: u16 = 160;
    /// 条件関数 `GetIsCurrentPackage` (実データ使用 1362 件)
    pub const FN_GET_IS_CURRENT_PACKAGE: u16 = 161;
    /// 条件関数 `IsCurrentFurnitureObj` (実データ使用 98 件)
    pub const FN_IS_CURRENT_FURNITURE_OBJ: u16 = 163;
    /// 条件関数 `GetDayOfWeek` (実データ使用 33 件)
    pub const FN_GET_DAY_OF_WEEK: u16 = 170;
    /// 条件関数 `GetEquipped` (実データ使用 318 件)
    pub const FN_GET_EQUIPPED: u16 = 182;
    /// 条件関数 `IsSwimming` (実データ使用 3 件)
    pub const FN_IS_SWIMMING: u16 = 185;
    /// 条件関数 `GetDestroyed` (実データ使用 1 件)
    pub const FN_GET_DESTROYED: u16 = 203;
    /// 条件関数 `HasMagicEffect` (実データ使用 12 件)
    pub const FN_HAS_MAGIC_EFFECT: u16 = 214;
    /// 条件関数 `GetAnimAction` (実データ使用 3 件)
    pub const FN_GET_ANIM_ACTION: u16 = 219;
    /// 条件関数 `GetVATSMode` (実データ使用 1 件)
    pub const FN_GET_VATS_MODE: u16 = 224;
    /// 条件関数 `GetSandman` (実データ使用 2 件)
    pub const FN_GET_SANDMAN: u16 = 226;
    /// 条件関数 `GetCannibal` (実データ使用 1 件)
    pub const FN_GET_CANNIBAL: u16 = 227;
    /// 条件関数 `GetInCellParam` (実データ使用 17 件)
    pub const FN_GET_IN_CELL_PARAM: u16 = 230;
    /// 条件関数 `GetVatsTargetHeight` (実データ使用 7 件)
    pub const FN_GET_VATS_TARGET_HEIGHT: u16 = 235;
    /// 条件関数 `GetUnconscious` (実データ使用 120 件)
    pub const FN_GET_UNCONSCIOUS: u16 = 242;
    /// 条件関数 `GetRestrained` (実データ使用 5 件)
    pub const FN_GET_RESTRAINED: u16 = 244;
    /// 条件関数 `GetIsUsedItem` (実データ使用 15 件)
    pub const FN_GET_IS_USED_ITEM: u16 = 246;
    /// 条件関数 `GetIsUsedItemType` (実データ使用 8 件)
    pub const FN_GET_IS_USED_ITEM_TYPE: u16 = 247;
    /// 条件関数 `GetOffersServicesNow` (実データ使用 162 件)
    pub const FN_GET_OFFERS_SERVICES_NOW: u16 = 255;
    /// 条件関数 `GetUsedItemLevel` (実データ使用 3 件)
    pub const FN_GET_USED_ITEM_LEVEL: u16 = 258;
    /// 条件関数 `GetUsedItemActivate` (実データ使用 4 件)
    pub const FN_GET_USED_ITEM_ACTIVATE: u16 = 259;
    /// 条件関数 `IsTimePassing` (実データ使用 5 件)
    pub const FN_IS_TIME_PASSING: u16 = 265;
    /// 条件関数 `GetBaseActorValue` (実データ使用 2 件)
    pub const FN_GET_BASE_ACTOR_VALUE: u16 = 277;
    /// 条件関数 `IsLeftUp` (実データ使用 16 件)
    pub const FN_IS_LEFT_UP: u16 = 285;
    /// 条件関数 `IsSneaking` (実データ使用 14 件)
    pub const FN_IS_SNEAKING: u16 = 286;
    /// 条件関数 `IsRunning` (実データ使用 3 件)
    pub const FN_IS_RUNNING: u16 = 287;
    /// 条件関数 `GetFriendHit` (実データ使用 35 件)
    pub const FN_GET_FRIEND_HIT: u16 = 288;
    /// 条件関数 `IsInCombat` (実データ使用 94 件)
    pub const FN_IS_IN_COMBAT: u16 = 289;
    /// 条件関数 `IsInInterior` (実データ使用 33 件)
    pub const FN_IS_IN_INTERIOR: u16 = 300;
    /// 条件関数 `IsWaterObject` (実データ使用 1 件)
    pub const FN_IS_WATER_OBJECT: u16 = 304;
    /// 条件関数 `IsXBox` (実データ使用 2 件)
    pub const FN_IS_X_BOX: u16 = 309;
    /// 条件関数 `GetInWorldspace` (実データ使用 122 件)
    pub const FN_GET_IN_WORLDSPACE: u16 = 310;
    /// 条件関数 `WhichServiceMenu` (実データ使用 1 件)
    pub const FN_WHICH_SERVICE_MENU: u16 = 323;
    /// 条件関数 `IsEssential` (実データ使用 2 件)
    pub const FN_IS_ESSENTIAL: u16 = 354;
    /// 条件関数 `IsPlayerMovingIntoNewSpace` (実データ使用 17 件)
    pub const FN_IS_PLAYER_MOVING_INTO_NEW_SPACE: u16 = 358;
    /// 条件関数 `IsChild` (実データ使用 145 件)
    pub const FN_IS_CHILD: u16 = 365;
    /// 条件関数 `IsInList` (実データ使用 119 件)
    pub const FN_IS_IN_LIST: u16 = 372;
    /// 条件関数 `GetHasNote` (実データ使用 95 件)
    pub const FN_GET_HAS_NOTE: u16 = 382;
    /// 条件関数 `GetHitLocation` (実データ使用 363 件)
    pub const FN_GET_HIT_LOCATION: u16 = 391;
    /// 条件関数 `IsPC1stPerson` (実データ使用 8 件)
    pub const FN_IS_PC1ST_PERSON: u16 = 392;
    /// 条件関数 `IsLimbGone` (実データ使用 1 件)
    pub const FN_IS_LIMB_GONE: u16 = 398;
    /// 条件関数 `IsWeaponInList` (実データ使用 13 件)
    pub const FN_IS_WEAPON_IN_LIST: u16 = 399;
    /// 条件関数 `HasFriendDisposition` (実データ使用 8 件)
    pub const FN_HAS_FRIEND_DISPOSITION: u16 = 403;
    /// 条件関数 `GetVATSValue` (実データ使用 163 件)
    pub const FN_GET_VATS_VALUE: u16 = 408;
    /// 条件関数 `IsKiller` (実データ使用 5 件)
    pub const FN_IS_KILLER: u16 = 409;
    /// 条件関数 `GetFactionCombatReaction` (実データ使用 1 件)
    pub const FN_GET_FACTION_COMBAT_REACTION: u16 = 411;
    /// 条件関数 `Exists` (実データ使用 122 件)
    pub const FN_EXISTS: u16 = 415;
    /// 条件関数 `GetGroupMemberCount` (実データ使用 80 件)
    pub const FN_GET_GROUP_MEMBER_COUNT: u16 = 416;
    /// 条件関数 `GetGroupTargetCount` (実データ使用 3 件)
    pub const FN_GET_GROUP_TARGET_COUNT: u16 = 417;
    /// 条件関数 `GetIsVoiceType` (実データ使用 1154 件)
    pub const FN_GET_IS_VOICE_TYPE: u16 = 427;
    /// 条件関数 `GetPlantedExplosive` (実データ使用 1 件)
    pub const FN_GET_PLANTED_EXPLOSIVE: u16 = 428;
    /// 条件関数 `IsActorTalkingThroughActivator` (実データ使用 45 件)
    pub const FN_IS_ACTOR_TALKING_THROUGH_ACTIVATOR: u16 = 430;
    /// 条件関数 `GetHealthPercentage` (実データ使用 138 件)
    pub const FN_GET_HEALTH_PERCENTAGE: u16 = 431;
    /// 条件関数 `GetDialogueEmotion` (実データ使用 20 件)
    pub const FN_GET_DIALOGUE_EMOTION: u16 = 435;
    /// 条件関数 `GetIsCreatureType` (実データ使用 37 件)
    pub const FN_GET_IS_CREATURE_TYPE: u16 = 438;
    /// 条件関数 `GetInZone` (実データ使用 28 件)
    pub const FN_GET_IN_ZONE: u16 = 446;
    /// 条件関数 `HasPerk` (実データ使用 149 件)
    pub const FN_HAS_PERK: u16 = 449;
    /// 条件関数 `IsLastIdlePlayed` (実データ使用 84 件)
    pub const FN_IS_LAST_IDLE_PLAYED: u16 = 451;
    /// 条件関数 `GetIsAlignment` (実データ使用 6 件)
    pub const FN_GET_IS_ALIGNMENT: u16 = 474;
    /// 条件関数 `GetMapMarkerVisible` (実データ使用 10 件)
    pub const FN_GET_MAP_MARKER_VISIBLE: u16 = 492;
    /// 条件関数 `GetPermanentActorValue` (実データ使用 63 件)
    pub const FN_GET_PERMANENT_ACTOR_VALUE: u16 = 495;
    /// 条件関数 `GetRadiationLevel` (実データ使用 2 件)
    pub const FN_GET_RADIATION_LEVEL: u16 = 503;
    /// 条件関数 `IsCombatTarget` (実データ使用 15 件)
    pub const FN_IS_COMBAT_TARGET: u16 = 515;
    /// 条件関数 `GetVATSRightAreaFree` (実データ使用 14 件)
    pub const FN_GET_VATS_RIGHT_AREA_FREE: u16 = 518;
    /// 条件関数 `GetVATSLeftAreaFree` (実データ使用 13 件)
    pub const FN_GET_VATS_LEFT_AREA_FREE: u16 = 519;
    /// 条件関数 `GetVATSBackAreaFree` (実データ使用 20 件)
    pub const FN_GET_VATS_BACK_AREA_FREE: u16 = 520;
    /// 条件関数 `GetVATSFrontAreaFree` (実データ使用 4 件)
    pub const FN_GET_VATS_FRONT_AREA_FREE: u16 = 521;
    /// 条件関数 `IsPS3` (実データ使用 2 件)
    pub const FN_IS_PS3: u16 = 523;
    /// 条件関数 `IsWin32` (実データ使用 2 件)
    pub const FN_IS_WIN32: u16 = 524;
    /// 条件関数 `GetVATSRightTargetVisible` (実データ使用 49 件)
    pub const FN_GET_VATS_RIGHT_TARGET_VISIBLE: u16 = 525;
    /// 条件関数 `GetVATSLeftTargetVisible` (実データ使用 29 件)
    pub const FN_GET_VATS_LEFT_TARGET_VISIBLE: u16 = 526;
    /// 条件関数 `GetVATSFrontTargetVisible` (実データ使用 2 件)
    pub const FN_GET_VATS_FRONT_TARGET_VISIBLE: u16 = 528;
    /// 条件関数 `GetQuestCompleted` (実データ使用 129 件)
    pub const FN_GET_QUEST_COMPLETED: u16 = 546;
}

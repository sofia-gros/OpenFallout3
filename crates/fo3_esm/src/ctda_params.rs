//! CTDA 条件関数のパラメータ型表 (S13-10)。
//!
//! CTDA の `param1` / `param2` は u32 スロットで、意味は関数ごとに
//! 異なる (FormID の関数と、AV インデックス等の整数の関数が混在
//! する)。全体空間への変換は「どの関数のどのスロットが FormID か」
//! を駆動する本表に基づいてのみ行う。一括変換は整数スロットを
//! 壊すため不可 (SEAMS.md S13-10)。
//!
//! 正典: 原典 `Fallout3.exe` の ScriptFunction テーブル (VA
//! `0xF54B78`、ストライド 0x28、569 件) を直接読んだ。各項目の
//! +0x10 がパラメータパック (件数 = pack >> 16)、+0x14 が
//! ParamInfo 配列へのポインタ、+0x20 が CTDA 評価本体である。
//! ParamInfo は 12 バイト {名前ポインタ, 型 ID, 省略可フラグ} で、
//! 型 ID と名前は出荷バイナリ自身の文字列で同定した (例: 21 =
//! "ObjectID"、14 = "Quest"、19 = "Global"、5 = "Actor Value")。
//! 本表は「CTDA 評価本体 (+0x20) を持ち、第 1 / 第 2 パラメータの
//! 宣言型が FormID 型である」項目だけを収録する (75 件)。
//!
//! FormID 型と判定した型 ID: 3 (Object ID), 4 (ObjectReferenceID),
//! 6 (Actor), 7 (Spell Item), 9 (Cell), 11 (Magic Item), 12
//! (Sound), 13 (Topic), 14 (Quest), 15 (Race), 16 (Class), 17
//! (Faction), 19 (Global), 20 (Furniture), 21 (ObjectID), 24 (Map
//! Marker), 25 (Actor Base), 26 (Container), 27 (WorldSpace), 29
//! (Package), 30 (Combat Style), 31 (Magic Effect), 33 (Weather
//! ID), 35 (Owner), 36 (Effect Shader ID), 37 (Form List), 39
//! (Perk), 40 (Note), 42 (Imagespace Modifier ID), 43 (ImageSpace),
//! 46 (VoiceType), 47 (EncounterZone), 48 (Idle Form), 49
//! (Message), 50 (ObjectID), 53 (ObjectID), 54 (Music), 56 (NPC or
//! Leveled Character), 57 (Creature or Leveled Creature), 58
//! (Leveled Character), 59 (Leveled Creature), 60 (Leveled Item),
//! 61 (Any Form)。
//!
//! FormID でない型 (変換しない): 0 (String), 1 (整数), 2 (Float),
//! 5 (Actor Value = AV インデックス), 8 (Axis), 10 (Animation
//! Group = インデックス), 18 (Sex = 列挙), 22 (Variable Name =
//! コンパイル後は変数インデックス), 23 (Stage = ステージ番号),
//! 28 (Crime Type = 列挙), 32 (Form Type = レコード種別コード),
//! 41 (Miscellaneous Stat = インデックス), 51 (Alignment = 列挙),
//! 52 (EquipType = 列挙), 55 (CriticalStage = 列挙)。
//!
//! 実データ照合 (全 6 マスターの CTDA 116 関数): FormID 型スロット
//! を持って実データに現れる関数はすべて本表に収録されていること
//! を確認済み。`GetCurrentAIPackage` (fn 110) は宣言パラメータを
//! 持たず、実データ 24 件すべて param1 = 0 であったため、本表の
//! 対象外で正しい。

/// (関数インデックス, FormID スロットのビットマスク)。
/// bit0 = param1、bit1 = param2。関数インデックス昇順。
static CTDA_FORMID_PARAMS: &[(u16, u8)] = &[
    (1, 0b01), // GetDistance
    (27, 0b01), // GetLineOfSight
    (32, 0b01), // GetInSameCell
    (42, 0b01), // SameFaction
    (43, 0b01), // SameRace
    (44, 0b01), // SameSex
    (45, 0b01), // GetDetected
    (47, 0b01), // GetItemCount
    (53, 0b01), // GetScriptVariable
    (56, 0b01), // GetQuestRunning
    (58, 0b01), // GetStage
    (59, 0b01), // GetStageDone
    (60, 0b11), // GetFactionRankDifference
    (66, 0b01), // GetShouldAttack
    (67, 0b01), // GetInCell
    (68, 0b01), // GetIsClass
    (69, 0b01), // GetIsRace
    (71, 0b01), // GetInFaction
    (72, 0b01), // GetIsID
    (73, 0b01), // GetFactionRank
    (74, 0b01), // GetGlobalValue
    (76, 0b01), // GetDisposition
    (79, 0b01), // GetQuestVariable
    (84, 0b01), // GetDeadCount
    (99, 0b01), // GetHeadingAngle
    (122, 0b01), // GetCrime
    (129, 0b01), // GetPCIsClass
    (130, 0b01), // GetPCIsRace
    (132, 0b01), // GetPCInFaction
    (136, 0b01), // GetIsReference
    (149, 0b01), // GetIsCurrentWeather
    (161, 0b01), // GetIsCurrentPackage
    (162, 0b01), // IsCurrentFurnitureRef
    (163, 0b01), // IsCurrentFurnitureObj
    (172, 0b01), // GetTalkedToPCParam
    (180, 0b01), // GetDetectionLevel
    (182, 0b01), // GetEquipped
    (193, 0b01), // GetPCExpelled
    (195, 0b01), // GetPCFactionMurder
    (197, 0b01), // GetPCEnemyofFaction
    (199, 0b01), // GetPCFactionAttack
    (214, 0b01), // HasMagicEffect
    (223, 0b01), // IsSpellTarget
    (228, 0b01), // GetIsClassDefault
    (230, 0b11), // GetInCellParam
    (246, 0b01), // GetIsUsedItem
    (278, 0b01), // IsOwner
    (280, 0b11), // IsCellOwner
    (310, 0b01), // GetInWorldspace
    (370, 0b01), // IsTalkingActivatorActor
    (372, 0b01), // IsInList
    (382, 0b01), // GetHasNote
    (399, 0b01), // IsWeaponInList
    (409, 0b01), // IsKiller
    (410, 0b01), // IsKillerObject
    (411, 0b11), // GetFactionCombatReaction
    (415, 0b01), // Exists
    (427, 0b01), // GetIsVoiceType
    (446, 0b01), // GetInZone
    (449, 0b01), // HasPerk
    (450, 0b01), // GetFactionRelation
    (451, 0b01), // IsLastIdlePlayed
    (464, 0b01), // IsPlayerGrabbedRef
    (478, 0b01), // GetThreatRatio
    (515, 0b01), // IsCombatTarget
    (518, 0b01), // GetVATSRightAreaFree
    (519, 0b01), // GetVATSLeftAreaFree
    (520, 0b01), // GetVATSBackAreaFree
    (521, 0b01), // GetVATSFrontAreaFree
    (525, 0b01), // GetVATSRightTargetVisible
    (526, 0b01), // GetVATSLeftTargetVisible
    (527, 0b01), // GetVATSBackTargetVisible
    (528, 0b01), // GetVATSFrontTargetVisible
    (546, 0b01), // GetQuestCompleted
    (555, 0b01), // GetSpellUsageNum
];

/// CTDA 関数 `function_index` の (param1, param2) がそれぞれ
/// FormID 型かどうかを返す。本表に無い関数は (false, false)
/// (整数スロットのみ、またはパラメータ無し) として扱う。
pub fn ctda_formid_params(function_index: u16) -> (bool, bool) {
    match CTDA_FORMID_PARAMS.binary_search_by_key(&function_index, |e| e.0) {
        Ok(i) => {
            let mask = CTDA_FORMID_PARAMS[i].1;
            (mask & 0b01 != 0, mask & 0b10 != 0)
        }
        Err(_) => (false, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formid_slots_match_script_function_table() {
        // GetIsID (72): param1 = ObjectID (型 21) のみ FormID。
        assert_eq!(ctda_formid_params(72), (true, false));
        // GetActorValue (14): param1 = Actor Value (型 5) は AV
        // インデックスであり FormID ではない。
        assert_eq!(ctda_formid_params(14), (false, false));
        // GetStageDone (59): param1 = Quest (型 14)、param2 = Stage
        // (型 23 = ステージ番号)。
        assert_eq!(ctda_formid_params(59), (true, false));
        // GetScriptVariable (53): param1 = ObjectReferenceID (型 4)、
        // param2 = Variable Name (型 22 = 変数インデックス)。
        assert_eq!(ctda_formid_params(53), (true, false));
        // GetFactionRankDifference (60): Faction (型 17) と Actor
        // (型 6) で両スロットとも FormID。
        assert_eq!(ctda_formid_params(60), (true, true));
        // GetInCellParam (230) / IsCellOwner (280) も両スロット FormID。
        assert_eq!(ctda_formid_params(230), (true, true));
        assert_eq!(ctda_formid_params(280), (true, true));
        // GetIsSex (70): Sex (型 18 = 列挙) は FormID ではない。
        assert_eq!(ctda_formid_params(70), (false, false));
        // GetCurrentAIPackage (110): 宣言パラメータ無し。
        assert_eq!(ctda_formid_params(110), (false, false));
        // 未知のインデックスは変換しない。
        assert_eq!(ctda_formid_params(9999), (false, false));
    }

    #[test]
    fn table_is_sorted_and_complete() {
        assert_eq!(CTDA_FORMID_PARAMS.len(), 75);
        for w in CTDA_FORMID_PARAMS.windows(2) {
            assert!(w[0].0 < w[1].0, "関数インデックスは厳密昇順であること");
        }
    }
}

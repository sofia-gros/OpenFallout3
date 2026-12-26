//! PACK (AI Package) レコードのデータ構造およびパース。
//!
//! 参照元: `references/openmw/components/esm4/loadpack.hpp`,
//! `references/bevyout/src/vsa/openmw_esm4/actor_support.rs:L534-L600` (Fallout 3 PACK 仕様),
//! `references/bevyout/src/vsa/openmw_esm4/actor_support.rs:L503-511, L659-745` (Idle Collection),
//! `knowledge/phase11_ai_package_and_quest_progression.md`
//!
//! Phase 8 (2026-12-04) で全 6 ESM の実データ計測 (PACK 4,567 件) により確定した事項:
//! - 種別番号は FO3 固有の並びで、13=Patrol / 14=Guard / 15=Dialogue / 16=UseWeapon。
//!   旧実装の 13=UseWeapon は誤り (PKPT を持つ 276 件すべてが種別 13)。
//! - POBA/POEA/POCA が区切る Begin/End/Change の 3 手続きセクション (詳細は `pack_data`)。
//! - 種別固有データ PKDD/PKPT/PKED/PKFD/PKE2/PKW3/PKAM/PUID と第 2 ロケーション
//!   PLD2 / 第 2 ターゲット PTD2 を全て保持する (旧実装は 44,209 件の
//!   サブレコード出現を黙って捨てていた)。

use crate::records::pack_data::{
    PackDialogueData, PackEscortData, PackFollowData, PackLocation, PackPatrolData, PackSections,
    PackTarget, PackUseWeaponData,
};
use crate::records::pack_schedule::{PackSchedule, ScheduleInstant};
use crate::records::TargetCondition;
use crate::types::FormId;

/// パッケージフラグ (PKDT オフセット 0 の u32)。
/// 名称は GECK のパッケージダイアログのチェックボックスに対応する。
pub const FLAG_OFFERS_SERVICES: u32 = 0x0000_0001;
/// 目的地に到達するまでパッケージを継続する
pub const FLAG_MUST_REACH_LOCATION: u32 = 0x0000_0002;
/// 開始したパッケージは完了するまで再評価で切り替えない
pub const FLAG_MUST_COMPLETE: u32 = 0x0000_0004;
/// パッケージ開始時にドアを施錠する
pub const FLAG_LOCK_DOORS_AT_START: u32 = 0x0000_0008;
/// パッケージ開始時にドアを解錠する
pub const FLAG_UNLOCK_DOORS_AT_START: u32 = 0x0000_0010;
/// パッケージ終了時にドアを施錠する
pub const FLAG_LOCK_DOORS_AT_END: u32 = 0x0000_0020;
/// パッケージ終了時にドアを解錠する
pub const FLAG_UNLOCK_DOORS_AT_END: u32 = 0x0000_0040;
/// パッケージ移動中は常に走行する (`Always Run`, PKDT bit 9)
pub const FLAG_ALWAYS_RUN: u32 = 0x0000_0200;

/// パッケージの動作種別 (AI Package Type)。
/// 番号は FO3 実データで検証済み (種別固有サブレコードとの共起による)。
/// 参照元: `references/openmw/components/esm4/loadpack.hpp:PKDT` + Phase 8 実測
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PackType {
    Find = 0,
    Follow = 1,
    Escort = 2,
    Eat = 3,
    Sleep = 4,
    Wander = 5,
    Travel = 6,
    Accompany = 7,
    UseItemAt = 8,
    Ambush = 9,
    FleeNotCombat = 10,
    CastMagic = 11,
    Sandbox = 12,
    /// 巡回 (PKPT を伴う)。旧実装は UseWeapon と誤読していた
    Patrol = 13,
    /// 警備 (対象/地点に留まる)
    Guard = 14,
    /// 会話 (PKDD を伴う。Greet/Talk 系)
    Dialogue = 15,
    /// 武器使用 (PKW3 + PTD2 を伴う)
    UseWeapon = 16,
    Unknown(u8),
}

impl From<u8> for PackType {
    fn from(val: u8) -> Self {
        match val {
            0 => PackType::Find,
            1 => PackType::Follow,
            2 => PackType::Escort,
            3 => PackType::Eat,
            4 => PackType::Sleep,
            5 => PackType::Wander,
            6 => PackType::Travel,
            7 => PackType::Accompany,
            8 => PackType::UseItemAt,
            9 => PackType::Ambush,
            10 => PackType::FleeNotCombat,
            11 => PackType::CastMagic,
            12 => PackType::Sandbox,
            13 => PackType::Patrol,
            14 => PackType::Guard,
            15 => PackType::Dialogue,
            16 => PackType::UseWeapon,
            other => PackType::Unknown(other),
        }
    }
}

/// パッケージに紐づく Idle アニメーションコレクション (IDLF/IDLC/IDLT/IDLA)。
/// NPC がこのパッケージ適用中に再生する Idle アニメーションの IDLE レコード FormID 列表。
/// 参照元: `references/bevyout/src/vsa/openmw_esm4/actor_support.rs:L503-511` (PackageIdleCollection),
///         `references/bevyout/src/vsa/openmw_esm4/actor_support.rs:L659-745` (decode_package_idle_collection)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackIdleCollection {
    /// アニメーションコレクションフラグ (IDLF, 先頭 1 バイト)
    pub flags: u8,
    /// 宣言アニメーション数 (IDLC)。実データは 1 バイト形式と 4 バイト形式が混在
    pub count: u32,
    /// アニメーション切替タイマー秒数 (IDLT, 4 バイト f32)
    pub timer_seconds: f32,
    /// 参照する IDLE レコード FormID リスト (IDLA, 4 バイト×N)
    pub animation_form_ids: Vec<FormId>,
    /// IDLB の値 (実データでは 1 件のみ出現する 4 バイト値)
    pub idlb: Option<u32>,
}

/// PACK (AI Package) レコード。
/// NPC の自律動作・目的地移動・会話・追従パターンを規定する。
///
/// CTDA 条件式 (`conditions`) は FO3 では固定 20 バイト (`fnIndex`/`param1`/`param2` を含む)。
/// 参照元: `references/openmw/components/esm4/loadinfo.cpp:81-105` (CTDA サイズ分岐), `loadpack.cpp`
#[derive(Debug, Clone)]
pub struct PackRecord {
    pub form_id: FormId,
    pub record_flags: u32,
    pub editor_id: Option<String>,
    pub pack_type: PackType,
    pub flags: u32,
    pub behavior_flags: u16,
    /// PKDT バイト 5 (未使用とされるが実データは未初期化値を含むため保持)
    pub pkdt_byte5: u8,
    /// PKDT 12 バイト形式の末尾 u32 (オフセット 8)。8 バイト形式では 0
    pub pkdt_tail: u32,
    /// 第 1 ロケーション (PLDT)
    pub location: Option<PackLocation>,
    /// 第 2 ロケーション群 (PLD2、出現順)
    pub locations2: Vec<PackLocation>,
    /// 第 1 ターゲット (PTDT)
    pub target: Option<PackTarget>,
    /// 第 2 ターゲット (PTD2)
    pub target2: Option<PackTarget>,
    pub schedule: Option<PackSchedule>,
    pub idle_collection: Option<PackIdleCollection>,
    pub quest_form_id: Option<FormId>,
    pub combat_style_form_id: Option<FormId>,
    /// 発話トピック。Begin セクションの TNAM と同一 (移行互換用)。
    /// End/Change のトピックは `sections` 側を参照すること
    pub topic_id: Option<FormId>,
    /// パッケージに付随する条件 (CTDA)（複数可）。すべて満たした時のみ有効
    pub conditions: Vec<TargetCondition>,
    /// Dialogue 固有データ (PKDD)
    pub dialogue: Option<PackDialogueData>,
    /// Patrol 固有データ (PKPT)
    pub patrol: Option<PackPatrolData>,
    /// Follow 固有データ (PKFD)
    pub follow: Option<PackFollowData>,
    /// Escort 固有データ (PKE2)
    pub escort: Option<PackEscortData>,
    /// UseWeapon 固有データ (PKW3)
    pub use_weapon: Option<PackUseWeaponData>,
    /// Eat 固有マーカー (PKED) が存在したか
    pub eat: bool,
    /// Ambush 固有マーカー (PKAM) が存在したか
    pub ambush: bool,
    /// UseItemAt 固有マーカー (PUID) が存在したか
    pub use_item_at: bool,
    /// Begin/End/Change の手続きセクション (POBA を持つレコードのみ)
    pub sections: Option<PackSections>,
}

impl PackRecord {
    /// この瞬間にスケジュールが有効か (スケジュールなしは常時有効)。
    pub fn schedule_active(&self, now: &ScheduleInstant, started_abs_hours: Option<f64>) -> bool {
        match &self.schedule {
            Some(s) => s.is_active(now, started_abs_hours),
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subrecord::Subrecord;
    use crate::types::FourCC;

    fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
        Subrecord { type_id: FourCC(*sig), data }
    }
    fn u32s(vals: &[u32]) -> Vec<u8> {
        vals.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    fn schr_empty() -> Vec<u8> {
        let mut v = vec![0u8; 20];
        v[19] = 1; // flags = 1 (typical empty section script)
        v
    }

    #[test]
    fn type_numbers_match_fo3_data() {
        // Arbitrated by type-specific subrecord co-occurrence over all 4,567 PACKs.
        assert_eq!(PackType::from(13), PackType::Patrol);
        assert_eq!(PackType::from(14), PackType::Guard);
        assert_eq!(PackType::from(15), PackType::Dialogue);
        assert_eq!(PackType::from(16), PackType::UseWeapon);
        assert_eq!(PackType::from(200), PackType::Unknown(200));
    }

    #[test]
    fn parses_sections_and_type_data() {
        let mut pkdt = Vec::new();
        pkdt.extend_from_slice(&0x1004u32.to_le_bytes()); // flags
        pkdt.push(16); // type = UseWeapon
        pkdt.push(0); // byte5
        pkdt.extend_from_slice(&0u16.to_le_bytes()); // behaviour
        pkdt.extend_from_slice(&7u32.to_le_bytes()); // tail
        let mut ptdt = Vec::new();
        ptdt.extend_from_slice(&0i32.to_le_bytes());
        ptdt.extend_from_slice(&0x1234u32.to_le_bytes());
        ptdt.extend_from_slice(&512i32.to_le_bytes());
        ptdt.extend_from_slice(&9u32.to_le_bytes()); // 16-byte tail
        let mut pkw3 = vec![0u8; 24];
        pkw3[12..16].copy_from_slice(&1.0f32.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"TestUseWeapon\0".to_vec()),
            sub(b"PKDT", pkdt),
            sub(b"PLDT", {
                let mut v = Vec::new();
                v.extend_from_slice(&0i32.to_le_bytes());
                v.extend_from_slice(&0x99u32.to_le_bytes());
                v.extend_from_slice(&256i32.to_le_bytes());
                v
            }),
            sub(b"PLD2", {
                let mut v = Vec::new();
                v.extend_from_slice(&6i32.to_le_bytes()); // linked reference
                v.extend_from_slice(&0u32.to_le_bytes());
                v.extend_from_slice(&128i32.to_le_bytes());
                v
            }),
            sub(b"PSDT", {
                let mut v = vec![255u8, 255, 0, 22];
                v.extend_from_slice(&8u32.to_le_bytes());
                v
            }),
            sub(b"PTDT", ptdt),
            sub(b"PKW3", pkw3),
            sub(b"POBA", vec![]),
            sub(b"INAM", u32s(&[0x111])),
            sub(b"SCHR", schr_empty()),
            sub(b"TNAM", u32s(&[0x222])),
            sub(b"POEA", vec![]),
            sub(b"INAM", u32s(&[0])),
            sub(b"SCHR", {
                let mut v = schr_empty();
                v[8..12].copy_from_slice(&4u32.to_le_bytes()); // compiled size
                v
            }),
            sub(b"SCDA", vec![0xAA, 0xBB, 0xCC, 0xDD]),
            sub(b"TNAM", u32s(&[0x333])),
            sub(b"POCA", vec![]),
            sub(b"INAM", u32s(&[0x444])),
            sub(b"SCHR", schr_empty()),
            sub(b"TNAM", u32s(&[0])),
        ];
        let rec = PackRecord::parse(FormId(0x999), 0, &subs).unwrap();
        assert_eq!(rec.pack_type, PackType::UseWeapon);
        assert_eq!(rec.flags, 0x1004);
        assert_eq!(rec.pkdt_tail, 7);
        assert_eq!(rec.target.as_ref().unwrap().tail, 9);
        assert_eq!(rec.target.as_ref().unwrap().distance, 512);
        assert_eq!(rec.locations2.len(), 1);
        assert_eq!(rec.locations2[0].location_type, 6);
        assert!(rec.use_weapon.is_some());
        let s = rec.schedule.as_ref().unwrap();
        assert_eq!((s.time, s.duration), (22, 8));
        let sections = rec.sections.as_ref().unwrap();
        assert_eq!(sections.begin.idle_marker, Some(FormId(0x111)));
        assert_eq!(sections.begin.topic, Some(FormId(0x222)));
        assert_eq!(rec.topic_id, Some(FormId(0x222)));
        assert_eq!(sections.end.topic, Some(FormId(0x333)));
        assert_eq!(sections.end.idle_marker, None);
        let end_script = sections.end.script.as_ref().unwrap();
        assert_eq!(end_script.bytecode, vec![0xAA, 0xBB, 0xCC, 0xDD]);
        assert_eq!(sections.change.idle_marker, Some(FormId(0x444)));
        assert_eq!(sections.change.topic, None);
    }

    #[test]
    fn header_only_package_has_no_sections() {
        let mut pkdt = Vec::new();
        pkdt.extend_from_slice(&0u32.to_le_bytes());
        pkdt.push(5); // Wander, 8-byte PKDT form
        pkdt.push(0);
        pkdt.extend_from_slice(&0u16.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"PlainWander\0".to_vec()),
            sub(b"PKDT", pkdt),
            sub(b"PSDT", {
                let mut v = vec![255u8, 255, 0, 255];
                v.extend_from_slice(&0u32.to_le_bytes());
                v
            }),
        ];
        let rec = PackRecord::parse(FormId(1), 0, &subs).unwrap();
        assert_eq!(rec.pack_type, PackType::Wander);
        assert!(rec.sections.is_none());
        assert_eq!(rec.topic_id, None);
        assert!(rec.schedule_active(
            &crate::records::pack_schedule::ScheduleInstant {
                month: 0, day_of_week: 3, day_of_month: 10, hour: 12.0, abs_day: 5,
            },
            None,
        ));
    }

    #[test]
    fn dialogue_data_and_markers() {
        let mut pkdt = Vec::new();
        pkdt.extend_from_slice(&0u32.to_le_bytes());
        pkdt.push(15); // Dialogue
        pkdt.push(0);
        pkdt.extend_from_slice(&0u16.to_le_bytes());
        pkdt.extend_from_slice(&0u32.to_le_bytes());
        let mut pkdd = Vec::new();
        pkdd.extend_from_slice(&100.0f32.to_le_bytes());
        pkdd.extend_from_slice(&0u32.to_le_bytes());
        pkdd.extend_from_slice(&0u32.to_le_bytes());
        pkdd.extend_from_slice(&0u32.to_le_bytes());
        pkdd.extend_from_slice(&1u32.to_le_bytes());
        pkdd.extend_from_slice(&2u32.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"GreetTest\0".to_vec()),
            sub(b"PKDT", pkdt),
            sub(b"PKDD", pkdd),
        ];
        let rec = PackRecord::parse(FormId(2), 0, &subs).unwrap();
        assert_eq!(rec.pack_type, PackType::Dialogue);
        let d = rec.dialogue.as_ref().unwrap();
        assert_eq!(d.distance, 100.0);
        assert_eq!(d.field_16, 1);
        assert_eq!(d.field_20, 2);
    }
}

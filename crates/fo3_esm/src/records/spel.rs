//! # SPEL レコード (スペル / アビリティ)
//!
//! 実データ (全 6 ESM, 207 件) 実測:
//! - SPIT は常に 16 バイト: +0 type (u32), +4 cost (u32; 全件 0),
//!   +8 level (u32; 全件 0), +12 flags (u8) + 3 バイトの未使用領域
//!   (GECK の未初期化値 0xCDCDCD やゴミが残るため生保持)。
//! - type の実測分布: 4 = Ability (131), 0 = Spell (54), 10 = Addiction
//!   (10), 5 = Poison (7), 1 = Disease (5)。ALCH の中毒参照先は
//!   type 10 の SPEL。
//! - 効果リストは effect_list の共通形式 (EFID/EFIT/CTDA)。

use crate::header::RecordHeader;
use crate::records::effect_list::{EffectItem, EffectListBuilder};
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_EDID, SUB_FULL};
use std::io;

pub const SUB_SPIT: FourCC = FourCC(*b"SPIT");

/// SPIT type: 通常スペル
pub const SPELL_TYPE_SPELL: u32 = 0;
/// SPIT type: 病気
pub const SPELL_TYPE_DISEASE: u32 = 1;
/// SPIT type: パワー
pub const SPELL_TYPE_POWER: u32 = 2;
/// SPIT type: 小パワー
pub const SPELL_TYPE_LESSER_POWER: u32 = 3;
/// SPIT type: アビリティ (常駐効果)
pub const SPELL_TYPE_ABILITY: u32 = 4;
/// SPIT type: 毒
pub const SPELL_TYPE_POISON: u32 = 5;
/// SPIT type: 中毒 (薬物の中毒効果スペル)
pub const SPELL_TYPE_ADDICTION: u32 = 10;

/// スペル基本データ (SPIT, 16 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpitData {
    /// スペル種別 (+0)
    pub spell_type: u32,
    /// コスト (+4)。実データでは全件 0 (FO3 に魔力コスト運用は無い)。
    pub cost: u32,
    /// レベル (+8)。実データでは全件 0。
    pub level: u32,
    /// フラグバイト (+12)
    pub flags: u8,
    /// +13..16 の未使用領域 (未初期化値が残るため生保持)
    pub tail: [u8; 3],
}

impl SpitData {
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        if data.len() < 16 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "SPIT too small (need 16 bytes)",
            ));
        }
        let u32_at = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        Ok(SpitData {
            spell_type: u32_at(0),
            cost: u32_at(4),
            level: u32_at(8),
            flags: data[12],
            tail: [data[13], data[14], data[15]],
        })
    }
}

/// スペルレコード (SPEL)。
#[derive(Clone, Debug, PartialEq)]
pub struct SpellRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 基本データ (SPIT)
    pub spit: Option<SpitData>,
    /// 効果リスト
    pub effects: Vec<EffectItem>,
}

impl SpellRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = SpellRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            spit: None,
            effects: Vec::new(),
        };
        let mut builder = EffectListBuilder::new();
        for sub in subrecords {
            if builder.push(sub) {
                continue;
            }
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_SPIT => rec.spit = Some(SpitData::parse(&sub.data)?),
                _ => {}
            }
        }
        rec.effects = builder.finish();
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::effect_list::{SUB_EFID, SUB_EFIT};
    use crate::types::REC_SPEL;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_SPEL,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0007_D4F3),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_poison_immunity_shape() {
        // PoisonImmunity 実測: SPIT type=4, cost 0, level 0, flags byte 0
        let mut spit = vec![0u8; 16];
        spit[0..4].copy_from_slice(&4u32.to_le_bytes());
        let mut efit = Vec::new();
        efit.extend_from_slice(&100i32.to_le_bytes());
        efit.extend_from_slice(&0u32.to_le_bytes());
        efit.extend_from_slice(&0u32.to_le_bytes());
        efit.extend_from_slice(&0u32.to_le_bytes());
        efit.extend_from_slice(&19i32.to_le_bytes());
        let subs = vec![
            Subrecord {
                type_id: SUB_EDID,
                data: b"PoisonImmunity\0".to_vec(),
            },
            Subrecord {
                type_id: SUB_SPIT,
                data: spit,
            },
            Subrecord {
                type_id: SUB_EFID,
                data: 0x0003_1D79u32.to_le_bytes().to_vec(),
            },
            Subrecord {
                type_id: SUB_EFIT,
                data: efit,
            },
        ];
        let rec = SpellRecord::from_record(&header(), &subs).unwrap();
        assert_eq!(rec.spit.unwrap().spell_type, SPELL_TYPE_ABILITY);
        assert_eq!(rec.effects.len(), 1);
        assert_eq!(rec.effects[0].magnitude, 100);
        assert_eq!(rec.effects[0].actor_value, 19);
    }
}

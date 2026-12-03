//! # ENCH レコード (エンチャント)
//!
//! 実データ (全 6 ESM, 139 件) 実測:
//! - ENIT は常に 16 バイト: +0 type (u32), +4 charge (u32; 全件 0),
//!   +8 cost (u32; 全件 0), +12 flags (u8) + 3 バイト未使用 (生保持)。
//! - type は EDID と完全相関する: 2 = Weapon (38 件; 武器の命中時効果)、
//!   3 = Apparel (101 件; 防具・衣服の装備中効果)。FO3 ではチャージ
//!   消費の仕組みが無く、charge / cost は全件 0 のまま運用されない。
//! - 効果リストは effect_list の共通形式 (EFID/EFIT/CTDA)。

use crate::header::RecordHeader;
use crate::records::effect_list::{EffectItem, EffectListBuilder};
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_EDID, SUB_FULL};
use std::io;

pub const SUB_ENIT: FourCC = FourCC(*b"ENIT");

/// ENIT type: 武器エンチャント (命中時に適用)
pub const ENCH_TYPE_WEAPON: u32 = 2;
/// ENIT type: 防具エンチャント (装備中は常時適用)
pub const ENCH_TYPE_APPAREL: u32 = 3;

/// エンチャント基本データ (ENIT, 16 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnchData {
    /// 種別 (+0): 2 = Weapon, 3 = Apparel
    pub ench_type: u32,
    /// チャージ量 (+4)。実データでは全件 0。
    pub charge: u32,
    /// コスト (+8)。実データでは全件 0。
    pub cost: u32,
    /// フラグバイト (+12)
    pub flags: u8,
    /// +13..16 の未使用領域 (未初期化値が残るため生保持)
    pub tail: [u8; 3],
}

impl EnchData {
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        if data.len() < 16 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "ENCH ENIT too small (need 16 bytes)",
            ));
        }
        let u32_at = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        Ok(EnchData {
            ench_type: u32_at(0),
            charge: u32_at(4),
            cost: u32_at(8),
            flags: data[12],
            tail: [data[13], data[14], data[15]],
        })
    }

    /// 装備中ずっと効く防具系か
    pub fn is_apparel(&self) -> bool {
        self.ench_type == ENCH_TYPE_APPAREL
    }

    /// 命中時に効く武器系か
    pub fn is_weapon(&self) -> bool {
        self.ench_type == ENCH_TYPE_WEAPON
    }
}

/// エンチャントレコード (ENCH)。
#[derive(Clone, Debug, PartialEq)]
pub struct EnchantmentRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 基本データ (ENIT)
    pub enit: Option<EnchData>,
    /// 効果リスト
    pub effects: Vec<EffectItem>,
}

impl EnchantmentRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = EnchantmentRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            enit: None,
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
                SUB_ENIT => rec.enit = Some(EnchData::parse(&sub.data)?),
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
    use crate::types::REC_ENCH;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_ENCH,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0007_9068),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_apparel_enit() {
        // EnchClothingLuckyShades 実測: type 3, charge 0, cost 0, flags 0
        let mut enit = vec![0u8; 16];
        enit[0..4].copy_from_slice(&3u32.to_le_bytes());
        let subs = vec![
            Subrecord {
                type_id: SUB_EDID,
                data: b"EnchClothingLuckyShades\0".to_vec(),
            },
            Subrecord {
                type_id: SUB_ENIT,
                data: enit,
            },
        ];
        let rec = EnchantmentRecord::from_record(&header(), &subs).unwrap();
        let d = rec.enit.unwrap();
        assert!(d.is_apparel());
        assert_eq!(d.charge, 0);
    }
}

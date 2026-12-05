//! # INGR レコード (素材 / イングレディエント)
//!
//! 実データ (全 6 ESM) に 1 件のみ存在する
//! (EDID: DoNotCreateNewIngredientsWeArentUsingThemInFallout —
//! FO3 では素材システム自体が使われていないことの証拠データ)。
//! 構造は実測: ETYP (i32), DATA = weight (f32), ENIT は 8 バイト形
//! (value i32 + flags u8 + 未使用 3 バイト), 効果リストは共通形式。

use crate::header::RecordHeader;
use crate::records::effect_list::{EffectItem, EffectListBuilder};
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_DATA, SUB_EDID};
use std::io;

pub const SUB_ETYP: FourCC = FourCC(*b"ETYP");
pub const SUB_ENIT: FourCC = FourCC(*b"ENIT");

/// 素材の効果データ (ENIT, 8 バイト形)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IngrEnit {
    /// 価値 (+0)
    pub value: i32,
    /// フラグバイト (+4)
    pub flags: u8,
    /// +5..8 の未使用領域 (未初期化値が残るため生保持)
    pub tail: [u8; 3],
}

impl IngrEnit {
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        if data.len() < 8 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "INGR ENIT too small (need 8 bytes)",
            ));
        }
        Ok(IngrEnit {
            value: i32::from_le_bytes(data[0..4].try_into().unwrap()),
            flags: data[4],
            tail: [data[5], data[6], data[7]],
        })
    }
}

/// 素材レコード (INGR)。
#[derive(Clone, Debug, PartialEq)]
pub struct IngredientRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 装備タイプ (ETYP)
    pub equip_type: Option<i32>,
    /// 重量 (DATA, f32)
    pub weight: f32,
    /// 効果データ (ENIT, 8 バイト形)
    pub enit: Option<IngrEnit>,
    /// 効果リスト
    pub effects: Vec<EffectItem>,
}

impl IngredientRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = IngredientRecord {
            form_id: header.form_id,
            edid: String::new(),
            equip_type: None,
            weight: 0.0,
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
                SUB_ETYP => {
                    if sub.data.len() >= 4 {
                        rec.equip_type =
                            Some(i32::from_le_bytes(sub.data[0..4].try_into().unwrap()));
                    }
                }
                SUB_DATA => {
                    if sub.data.len() >= 4 {
                        rec.weight = f32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                    }
                }
                SUB_ENIT => rec.enit = Some(IngrEnit::parse(&sub.data)?),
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
    use crate::types::REC_INGR;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_INGR,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0003_135B),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_the_single_ingredient() {
        let subs = vec![
            Subrecord {
                type_id: SUB_EDID,
                data: b"DoNotCreateNewIngredientsWeArentUsingThemInFallout\0".to_vec(),
            },
            Subrecord {
                type_id: SUB_ENIT,
                data: vec![0, 0, 0, 0, 0, 0xCD, 0xCD, 0xCD],
            },
        ];
        let rec = IngredientRecord::from_record(&header(), &subs).unwrap();
        let e = rec.enit.unwrap();
        assert_eq!(e.value, 0);
        assert_eq!(e.tail, [0xCD, 0xCD, 0xCD]);
    }
}

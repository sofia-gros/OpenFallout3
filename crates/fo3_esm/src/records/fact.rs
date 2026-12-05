//! # FACT レコード (ファクション定義)
//!
//! 実データ実測 (451 件): EDID / FULL / DATA / XNAM / RNAM+MNAM+FNAM /
//! CNAM で構成。DATA は u32 フラグ (bit0 = HiddenFromPC) が通常形だが、
//! 35 件は 1 バイト形で格納される。XNAM (12 バイト) は他ファクションへの
//! 反応: {対象 FACT FormID, i32 modifier, u32 flags}、847 件出現。
//! RNAM は i32 のランク番号で、直後の MNAM (男性称号) / FNAM (女性称号)
//! 文字列がそのランクの称号。CNAM は f32 の犯罪金倍率 (実測 35 件全て 1.0)。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_CNAM, SUB_DATA, SUB_EDID, SUB_FULL};
use std::io;

pub const SUB_XNAM: FourCC = FourCC(*b"XNAM");
pub const SUB_RNAM: FourCC = FourCC(*b"RNAM");
pub const SUB_MNAM: FourCC = FourCC(*b"MNAM");
pub const SUB_FNAM: FourCC = FourCC(*b"FNAM");

/// DATA bit0: プレイヤーに表示しないファクション。
pub const FACT_FLAG_HIDDEN_FROM_PC: u32 = 0x0000_0001;

/// 他ファクションへの反応エントリ (XNAM, 12 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactionRelation {
    /// 対象ファクション (FACT) の FormID
    pub target: FormId,
    /// 反応修飾値
    pub modifier: i32,
    /// 反応フラグ (生値)
    pub flags: u32,
}

/// ファクションランク称号 (RNAM + MNAM/FNAM)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactionRank {
    /// ランク番号 (RNAM)
    pub index: i32,
    /// 男性称号 (MNAM)
    pub male_title: Option<String>,
    /// 女性称号 (FNAM)
    pub female_title: Option<String>,
}

/// ファクション定義レコード (FACT)。
#[derive(Clone, Debug, PartialEq)]
pub struct FactionRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// フラグ (DATA)。1 バイト形の場合はそのバイトを下位に格納。
    pub flags: u32,
    /// DATA が 1 バイト形だったかどうか (実測 35 件)
    pub flags_short_form: bool,
    /// 他ファクションへの反応列 (XNAM)
    pub relations: Vec<FactionRelation>,
    /// ランク称号列 (RNAM 順)
    pub ranks: Vec<FactionRank>,
    /// 犯罪金倍率 (CNAM)。無い場合は None。
    pub crime_gold_multiplier: Option<f32>,
}

impl FactionRecord {
    /// プレイヤー非表示フラグ。
    pub fn hidden_from_pc(&self) -> bool {
        self.flags & FACT_FLAG_HIDDEN_FROM_PC != 0
    }

    /// 対象ファクションへの反応エントリを引く。
    pub fn relation_to(&self, target: FormId) -> Option<&FactionRelation> {
        self.relations.iter().find(|r| r.target == target)
    }

    /// ランク番号から称号を引く (性別で MNAM/FNAM を選択)。
    pub fn rank_title(&self, index: i32, female: bool) -> Option<&str> {
        let rank = self.ranks.iter().find(|r| r.index == index)?;
        if female {
            rank.female_title.as_deref().or(rank.male_title.as_deref())
        } else {
            rank.male_title.as_deref()
        }
    }

    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = FactionRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            flags: 0,
            flags_short_form: false,
            relations: Vec::new(),
            ranks: Vec::new(),
            crime_gold_multiplier: None,
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_DATA => {
                    if d.len() >= 4 {
                        rec.flags = u32::from_le_bytes([d[0], d[1], d[2], d[3]]);
                        rec.flags_short_form = false;
                    } else if !d.is_empty() {
                        rec.flags = d[0] as u32;
                        rec.flags_short_form = true;
                    }
                }
                SUB_XNAM => {
                    if d.len() >= 12 {
                        rec.relations.push(FactionRelation {
                            target: FormId(u32::from_le_bytes([d[0], d[1], d[2], d[3]])),
                            modifier: i32::from_le_bytes([d[4], d[5], d[6], d[7]]),
                            flags: u32::from_le_bytes([d[8], d[9], d[10], d[11]]),
                        });
                    }
                }
                SUB_RNAM => {
                    if let Ok(index) = sub.as_i32() {
                        rec.ranks.push(FactionRank {
                            index,
                            male_title: None,
                            female_title: None,
                        });
                    }
                }
                SUB_MNAM => {
                    if let Some(rank) = rec.ranks.last_mut() {
                        rank.male_title = Some(sub.as_string());
                    }
                }
                SUB_FNAM => {
                    if let Some(rank) = rec.ranks.last_mut() {
                        rank.female_title = Some(sub.as_string());
                    }
                }
                SUB_CNAM => {
                    if let Ok(v) = sub.as_f32() {
                        rec.crime_gold_multiplier = Some(v);
                    }
                }
                _ => {}
            }
        }
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::REC_FACT;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_FACT,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0001_C21E),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_relations_and_ranks() {
        let mut xnam = Vec::new();
        xnam.extend_from_slice(&0x0002_2222u32.to_le_bytes());
        xnam.extend_from_slice(&(-50i32).to_le_bytes());
        xnam.extend_from_slice(&1u32.to_le_bytes());
        let subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"TestFaction\0".to_vec() },
            Subrecord { type_id: SUB_DATA, data: 1u32.to_le_bytes().to_vec() },
            Subrecord { type_id: SUB_XNAM, data: xnam },
            Subrecord { type_id: SUB_RNAM, data: 0i32.to_le_bytes().to_vec() },
            Subrecord { type_id: SUB_MNAM, data: b"Initiate\0".to_vec() },
            Subrecord { type_id: SUB_FNAM, data: b"Initiate\0".to_vec() },
            Subrecord { type_id: SUB_CNAM, data: 1.0f32.to_le_bytes().to_vec() },
        ];
        let rec = FactionRecord::from_record(&header(), &subs).unwrap();
        assert!(rec.hidden_from_pc());
        let rel = rec.relation_to(FormId(0x0002_2222)).unwrap();
        assert_eq!(rel.modifier, -50);
        assert_eq!(rec.rank_title(0, false), Some("Initiate"));
        assert_eq!(rec.crime_gold_multiplier, Some(1.0));
    }

    #[test]
    fn parses_short_data_form() {
        let subs = vec![Subrecord { type_id: SUB_DATA, data: vec![0x01] }];
        let rec = FactionRecord::from_record(&header(), &subs).unwrap();
        assert!(rec.flags_short_form);
        assert!(rec.hidden_from_pc());
    }
}

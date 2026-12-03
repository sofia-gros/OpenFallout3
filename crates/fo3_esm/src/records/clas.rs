//! # CLAS レコード (クラス定義)
//!
//! 実データ実測 (55 件): EDID / FULL / DESC (常に空) / DATA (28 バイト) /
//! ATTR (7 バイト) で構成。DATA の先頭 16 バイトはタグスキル 4 枠で、
//! 値はアクター値インデックス (32..45 = スキル 14 種と実測で一致、
//! -1 = 枠なし)。@20 はベンダークラスでサービス種別ビットフィールド
//! (VendorWeapons 131079 等)、@16 は PlayerClass 等で 29、それ以外 0、
//! @24 は実測全件 0。ビット意味論は一部未確定のため生値も保持する。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_DATA, SUB_EDID, SUB_FULL};
use std::io;

pub const SUB_DESC: FourCC = FourCC(*b"DESC");
pub const SUB_ATTR: FourCC = FourCC(*b"ATTR");

fn i32_at(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// クラス DATA (28 バイト) の実測レイアウト。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassData {
    /// タグスキル 4 枠 (アクター値インデックス、-1 = なし)
    pub tag_skills: [i32; 4],
    /// @16 の生値 (PlayerClass / VaultDweller / VendorFood で 29)
    pub field_16: u32,
    /// @20 の生値 (ベンダーのサービスビットフィールド)
    pub services: u32,
    /// @24 の生値 (実測全件 0)
    pub field_24: u32,
}

/// クラス定義レコード (CLAS)。
#[derive(Clone, Debug, PartialEq)]
pub struct ClassRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 説明文 (DESC)。実データでは常に空文字列。
    pub description: Option<String>,
    /// クラスデータ (DATA)
    pub data: Option<ClassData>,
    /// S.P.E.C.I.A.L. 重み (ATTR: Str, Per, End, Cha, Int, Agi, Luc)
    pub attributes: [u8; 7],
}

impl ClassRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = ClassRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            description: None,
            data: None,
            attributes: [0; 7],
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_DESC => rec.description = Some(sub.as_string()),
                SUB_DATA => {
                    if d.len() >= 28 {
                        rec.data = Some(ClassData {
                            tag_skills: [
                                i32_at(d, 0),
                                i32_at(d, 4),
                                i32_at(d, 8),
                                i32_at(d, 12),
                            ],
                            field_16: u32_at(d, 16),
                            services: u32_at(d, 20),
                            field_24: u32_at(d, 24),
                        });
                    }
                }
                SUB_ATTR => {
                    if d.len() >= 7 {
                        rec.attributes.copy_from_slice(&d[..7]);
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
    use crate::types::REC_CLAS;

    #[test]
    fn parses_vendor_class_data() {
        let header = RecordHeader {
            type_id: REC_CLAS,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0002_4B2D),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        };
        let mut data = Vec::new();
        for v in [32i32, 33, -1, -1] {
            data.extend_from_slice(&v.to_le_bytes());
        }
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&131079u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        let subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"VendorWeapons\0".to_vec() },
            Subrecord { type_id: SUB_DATA, data },
            Subrecord { type_id: SUB_ATTR, data: vec![5, 5, 5, 5, 5, 5, 5] },
        ];
        let rec = ClassRecord::from_record(&header, &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.tag_skills, [32, 33, -1, -1]);
        assert_eq!(d.services, 131079);
        assert_eq!(rec.attributes, [5; 7]);
    }
}

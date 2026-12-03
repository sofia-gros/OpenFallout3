//! # AVIF レコード (アクター値定義)
//!
//! アクター値 (Actor Value) の定義レコード。実データ (全 6 ESM) 実測:
//! EDID / FULL (43/60) / DESC / ICON (21) / ANAM (59, 略称) のみで構成され、
//! DATA サブレコードは存在しない。定義は EDID キーであり、エンジン側の
//! アクター値インデックスはファイル順とは一致しない (インデックス表は
//! `actor_values` モジュールが CTDA/SCTX 相関で確定させる)。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_ANAM, SUB_EDID, SUB_FULL, SUB_ICON};
use std::io;

pub const SUB_DESC: FourCC = FourCC(*b"DESC");

/// アクター値定義レコード (AVIF)。
#[derive(Clone, Debug, PartialEq)]
pub struct ActorValueRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)。アクター値の正規名 (例: "Strength")。
    pub edid: String,
    /// 表示名 (FULL)。無いレコードもある (43/60)。
    pub full_name: Option<String>,
    /// 説明文 (DESC)。
    pub description: Option<String>,
    /// アイコンパス (ICON)。
    pub icon: Option<String>,
    /// 略称 (ANAM)。例: "STR"。
    pub abbreviation: Option<String>,
}

impl ActorValueRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = ActorValueRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            description: None,
            icon: None,
            abbreviation: None,
        };
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_DESC => rec.description = Some(sub.as_string()),
                SUB_ICON => rec.icon = Some(sub.as_string()),
                SUB_ANAM => rec.abbreviation = Some(sub.as_string()),
                _ => {}
            }
        }
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::REC_AVIF;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_AVIF,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0000_03A9),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_full_avif() {
        let subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"Strength\0".to_vec() },
            Subrecord { type_id: SUB_FULL, data: b"Strength\0".to_vec() },
            Subrecord { type_id: SUB_DESC, data: b"Raw physical strength.\0".to_vec() },
            Subrecord { type_id: SUB_ANAM, data: b"STR\0".to_vec() },
        ];
        let rec = ActorValueRecord::from_record(&header(), &subs).unwrap();
        assert_eq!(rec.edid, "Strength");
        assert_eq!(rec.full_name.as_deref(), Some("Strength"));
        assert_eq!(rec.abbreviation.as_deref(), Some("STR"));
        assert!(rec.icon.is_none());
    }
}

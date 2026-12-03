//! # EYES レコード (目の定義)
//!
//! 実データ実測 (12 件): EDID / FULL / ICON / DATA (u8 フラグ) で構成。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, SUB_DATA, SUB_EDID, SUB_FULL, SUB_ICON};
use std::io;

/// 目の定義レコード (EYES)。
#[derive(Clone, Debug, PartialEq)]
pub struct EyesRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// テクスチャパス (ICON)
    pub icon: Option<String>,
    /// フラグ (DATA 先頭バイト。実データでは 0x01 = Playable)
    pub flags: u8,
}

impl EyesRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = EyesRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            icon: None,
            flags: 0,
        };
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_ICON => rec.icon = Some(sub.as_string()),
                SUB_DATA => {
                    if !sub.data.is_empty() {
                        rec.flags = sub.data[0];
                    }
                }
                _ => {}
            }
        }
        Ok(rec)
    }
}

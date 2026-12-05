//! # VTYP レコード (ボイスタイプ定義)
//!
//! 実データ実測 (131 件): EDID と DNAM (u8 フラグ, 121/131 件に存在。
//! 無い場合はデフォルト) のみで構成。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_EDID};
use std::io;

pub const SUB_DNAM: FourCC = FourCC(*b"DNAM");

/// ボイスタイプ定義レコード (VTYP)。
#[derive(Clone, Debug, PartialEq)]
pub struct VoiceTypeRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// フラグ (DNAM 先頭バイト)。DNAM が無いレコードでは None。
    pub flags: Option<u8>,
}

impl VoiceTypeRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = VoiceTypeRecord {
            form_id: header.form_id,
            edid: String::new(),
            flags: None,
        };
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_DNAM => {
                    if !sub.data.is_empty() {
                        rec.flags = Some(sub.data[0]);
                    }
                }
                _ => {}
            }
        }
        Ok(rec)
    }
}

//! # HDPT レコード (頭部パーツ定義)
//!
//! 実データ実測 (61 件): EDID / FULL / MODL / MODS / MODT / DATA (u8) /
//! HNAM (追加パーツ FormID、33 件出現) で構成。MODT は他レコードと同様に
//! 生テクスチャデータとして保持する。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_DATA, SUB_EDID, SUB_FULL, SUB_HNAM, SUB_MODL, SUB_MODT};
use std::io;

pub const SUB_MODS: FourCC = FourCC(*b"MODS");

/// 頭部パーツ定義レコード (HDPT)。
#[derive(Clone, Debug, PartialEq)]
pub struct HeadPartRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// モデルパス (MODL)
    pub model: Option<String>,
    /// MODS の生バイト
    pub mods: Option<Vec<u8>>,
    /// MODT 生テクスチャデータ
    pub model_texture_data: Vec<u8>,
    /// フラグ (DATA 先頭バイト)
    pub flags: u8,
    /// 追加パーツ (HNAM) の FormID 列
    pub extra_parts: Vec<FormId>,
}

impl HeadPartRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = HeadPartRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            model: None,
            mods: None,
            model_texture_data: Vec::new(),
            flags: 0,
            extra_parts: Vec::new(),
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_MODL => rec.model = Some(sub.as_string()),
                SUB_MODS => rec.mods = Some(d.clone()),
                SUB_MODT => rec.model_texture_data = d.clone(),
                SUB_DATA => {
                    if !d.is_empty() {
                        rec.flags = d[0];
                    }
                }
                SUB_HNAM => {
                    if let Ok(id) = sub.as_form_id() {
                        rec.extra_parts.push(id);
                    }
                }
                _ => {}
            }
        }
        Ok(rec)
    }
}

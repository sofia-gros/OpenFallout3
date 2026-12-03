//! # HAIR レコード (髪型定義)
//!
//! 髪型や髭のメッシュ定義。
//! 参照元: `references/openmw/components/esm4/loadhair.hpp`, `loadhair.cpp`

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_DATA, SUB_EDID, SUB_FULL, SUB_ICON, SUB_MODL, SUB_MODT};
use std::io;

pub const SUB_MODS: FourCC = FourCC(*b"MODS");

/// 髪型定義レコード (HAIR)。
#[derive(Clone, Debug, PartialEq)]
pub struct HairRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 髪メッシュファイルパス (MODL)
    pub model: String,
    /// アイコンパス (ICON、実データで 67 件全てに存在)
    pub icon: Option<String>,
    /// MODS の生バイト
    pub mods: Option<Vec<u8>>,
    /// MODT 生テクスチャデータ (実データで 67 件出現)
    pub model_texture_data: Vec<u8>,
    /// フラグ (0x01: Playable でない, 0x02: 男性非対応, 0x04: 女性非対応)
    pub flags: u8,
}

impl HairRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut model = String::new();
        let mut icon = None;
        let mut mods = None;
        let mut model_texture_data = Vec::new();
        let mut flags = 0u8;

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => {
                    edid = sub.as_string();
                }
                SUB_FULL => {
                    full_name = Some(sub.as_string());
                }
                SUB_MODL => {
                    model = sub.as_string();
                }
                SUB_ICON => {
                    icon = Some(sub.as_string());
                }
                SUB_MODS => {
                    mods = Some(sub.data.clone());
                }
                SUB_MODT => {
                    model_texture_data = sub.data.clone();
                }
                SUB_DATA => {
                    if !sub.data.is_empty() {
                        flags = sub.data[0];
                    }
                }
                _ => {}
            }
        }

        Ok(HairRecord {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            icon,
            mods,
            model_texture_data,
            flags,
        })
    }
}

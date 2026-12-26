//! # Fallout 3 オブジェクト・アイテム系レコード定義モジュール
//!
//! DOOR, ACTI, CONT, FURN, WEAP, AMMO, MISC, KEYM, ALCH, BOOK, NOTE, GMST 等の主要レコード。
//!
//! 参照元:
//! - `references/openmw/components/esm4/loaddoor.hpp`, `loaddoor.cpp`
//! - `references/openmw/components/esm4/loadacti.hpp`, `loadacti.cpp`
//! - `references/openmw/components/esm4/loadcont.hpp`, `loadcont.cpp`
//! - `references/openmw/components/esm4/loadfurn.hpp`, `loadfurn.cpp`
//! - `references/openmw/components/esm4/loadweap.hpp`, `loadweap.cpp`
//! - `references/openmw/components/esm4/loadammo.hpp`, `loadammo.cpp`
//! - `references/openmw/components/esm4/loadmisc.hpp`, `loadmisc.cpp`
//! - `references/openmw/components/esm4/loadkeym.hpp`, `loadkeym.cpp`
//! - `references/openmw/components/esm4/loadalch.hpp`, `loadalch.cpp`
//! - `references/openmw/components/esm4/loadbook.hpp`, `loadbook.cpp`
//! - `references/openmw/components/esm4/loadnote.hpp`, `loadnote.cpp`
//! - `references/openmw/components/esm4/loadgmst.hpp`, `loadgmst.cpp`

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::FormId;
use std::io;

/// ドア定義レコード (`DOOR`)。
///
/// 参照元: `references/openmw/components/esm4/loaddoor.hpp:42-60`
#[derive(Clone, Debug, PartialEq)]
pub struct DoorRecord {
    pub form_id: FormId,
    pub edid: String,
    pub full_name: Option<String>,
    pub model: String,
    pub open_sound: Option<FormId>,
    pub close_sound: Option<FormId>,
    pub loop_sound: Option<FormId>,
    pub flags: u8,
    pub unknown_subrecords: Vec<Subrecord>,
}

impl DoorRecord {
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut model = String::new();
        let mut open_sound = None;
        let mut close_sound = None;
        let mut loop_sound = None;
        let mut flags = 0;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"FULL" => full_name = Some(sub.as_string()),
                b"MODL" => model = sub.as_string(),
                b"SNAM" => {
                    if sub.data.len() >= 4 {
                        open_sound = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"ANAM" => {
                    if sub.data.len() >= 4 {
                        close_sound = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"BNAM" => {
                    if sub.data.len() >= 4 {
                        loop_sound = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"FNAM" => {
                    if !sub.data.is_empty() {
                        flags = sub.data[0];
                    }
                }
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            open_sound,
            close_sound,
            loop_sound,
            flags,
            unknown_subrecords,
        })
    }
}

/// アクティベーター定義レコード (`ACTI`)。
///
/// 参照元: `references/openmw/components/esm4/loadacti.hpp:42-60`
#[derive(Clone, Debug, PartialEq)]
pub struct ActiRecord {
    pub form_id: FormId,
    pub edid: String,
    pub full_name: Option<String>,
    pub model: String,
    pub sound: Option<FormId>,
    pub loop_sound: Option<FormId>,
    pub activate_sound: Option<FormId>,
    pub script: Option<FormId>,
    pub unknown_subrecords: Vec<Subrecord>,
}

impl ActiRecord {
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut model = String::new();
        let mut sound = None;
        let mut loop_sound = None;
        let mut activate_sound = None;
        let mut script = None;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"FULL" => full_name = Some(sub.as_string()),
                b"MODL" => model = sub.as_string(),
                b"SNAM" => {
                    if sub.data.len() >= 4 {
                        sound = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"VNAM" => {
                    if sub.data.len() >= 4 {
                        activate_sound = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"RNAM" => {
                    if sub.data.len() >= 4 {
                        loop_sound = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"SCRI" => {
                    if sub.data.len() >= 4 {
                        script = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            sound,
            loop_sound,
            activate_sound,
            script,
            unknown_subrecords,
        })
    }
}

/// コンテナ定義レコード (`CONT`)。
///
/// 参照元: `references/openmw/components/esm4/loadcont.hpp:42-65`
#[derive(Clone, Debug, PartialEq)]
pub struct ContRecord {
    pub form_id: FormId,
    pub edid: String,
    pub full_name: Option<String>,
    pub model: String,
    pub capacity: f32,
    pub flags: u8,
    pub open_sound: Option<FormId>,
    pub close_sound: Option<FormId>,
    pub script: Option<FormId>,
    pub items: Vec<(FormId, i32)>,
    pub unknown_subrecords: Vec<Subrecord>,
}

impl ContRecord {
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut model = String::new();
        let mut capacity = 0.0;
        let mut flags = 0;
        let mut open_sound = None;
        let mut close_sound = None;
        let mut script = None;
        let mut items = Vec::new();
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"FULL" => full_name = Some(sub.as_string()),
                b"MODL" => model = sub.as_string(),
                b"DATA" => {
                    if !sub.data.is_empty() {
                        flags = sub.data[0];
                    }
                    if sub.data.len() >= 8 {
                        capacity = f32::from_le_bytes(sub.data[4..8].try_into().unwrap());
                    }
                }
                b"SNAM" => {
                    if sub.data.len() >= 4 {
                        open_sound = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"QNAM" => {
                    if sub.data.len() >= 4 {
                        close_sound = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"SCRI" => {
                    if sub.data.len() >= 4 {
                        script = Some(FormId(u32::from_le_bytes(
                            sub.data[..4].try_into().unwrap(),
                        )));
                    }
                }
                b"CNTO" => {
                    if sub.data.len() >= 8 {
                        let item_id =
                            FormId(u32::from_le_bytes(sub.data[0..4].try_into().unwrap()));
                        let count = i32::from_le_bytes(sub.data[4..8].try_into().unwrap());
                        items.push((item_id, count));
                    }
                }
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            capacity,
            flags,
            open_sound,
            close_sound,
            script,
            items,
            unknown_subrecords,
        })
    }
}

/// 家具定義レコード (`FURN`)。
///
/// 参照元: `references/openmw/components/esm4/loadfurn.hpp:42-60`
/// および原典 `FUN_004add50` (`f3blk_004a0000_o2.cpp:278`: `m_84` = `MNAM` マーカー有効ビットマスク)。
#[derive(Clone, Debug, PartialEq)]
pub struct FurnRecord {
    pub form_id: FormId,
    pub edid: String,
    pub full_name: Option<String>,
    pub model: String,
    /// 有効な家具マーカーのビットマスク (`MNAM` 4 バイト LE、bit i = `BSFurnitureMarker.positions[i]` 有効)。
    pub marker_flags: u32,
    pub unknown_subrecords: Vec<Subrecord>,
}

impl FurnRecord {
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut model = String::new();
        let mut marker_flags = 0u32;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"FULL" => full_name = Some(sub.as_string()),
                b"MODL" => model = sub.as_string(),
                b"MNAM" if sub.data.len() >= 4 => {
                    marker_flags =
                        u32::from_le_bytes([sub.data[0], sub.data[1], sub.data[2], sub.data[3]]);
                }
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            marker_flags,
            unknown_subrecords,
        })
    }
}

/// その他アイテム定義レコード (`MISC` / `KEYM`)。
///
/// 参照元: `references/openmw/components/esm4/loadmisc.hpp`, `loadkeym.hpp`
#[derive(Clone, Debug, PartialEq)]
pub struct MiscRecord {
    pub form_id: FormId,
    pub edid: String,
    pub full_name: Option<String>,
    pub model: String,
    pub value: u32,
    pub weight: f32,
    pub unknown_subrecords: Vec<Subrecord>,
}

impl MiscRecord {
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut model = String::new();
        let mut value = 0;
        let mut weight = 0.0;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"FULL" => full_name = Some(sub.as_string()),
                b"MODL" => model = sub.as_string(),
                b"DATA" => {
                    if sub.data.len() >= 4 {
                        value = u32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                    }
                    if sub.data.len() >= 8 {
                        weight = f32::from_le_bytes(sub.data[4..8].try_into().unwrap());
                    }
                }
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            value,
            weight,
            unknown_subrecords,
        })
    }
}

/// ゲーム設定値定義レコード (`GMST`)。
///
/// 参照元: `references/openmw/components/esm4/loadgmst.hpp:35-50`
#[derive(Clone, Debug, PartialEq)]
pub enum GmstValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    String(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct GmstRecord {
    pub form_id: FormId,
    pub edid: String,
    pub value: GmstValue,
    pub unknown_subrecords: Vec<Subrecord>,
}

impl GmstRecord {
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut value = GmstValue::Int(0);
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"DATA" => {
                    // EDID の先頭文字で型が決定する (Gamebryo / Bethesda 規約)
                    // b: bool, i: int, u: uint, f: float, s: string
                    if let Some(first_char) = edid.chars().next() {
                        match first_char {
                            'b' => {
                                let v = if !sub.data.is_empty() {
                                    sub.data[0] != 0
                                } else {
                                    false
                                };
                                value = GmstValue::Bool(v);
                            }
                            'i' | 'u' => {
                                if sub.data.len() >= 4 {
                                    value = GmstValue::Int(i32::from_le_bytes(
                                        sub.data[..4].try_into().unwrap(),
                                    ));
                                }
                            }
                            'f' => {
                                if sub.data.len() >= 4 {
                                    value = GmstValue::Float(f32::from_le_bytes(
                                        sub.data[..4].try_into().unwrap(),
                                    ));
                                }
                            }
                            's' => {
                                value = GmstValue::String(sub.as_string());
                            }
                            _ => {
                                if sub.data.len() >= 4 {
                                    value = GmstValue::Int(i32::from_le_bytes(
                                        sub.data[..4].try_into().unwrap(),
                                    ));
                                }
                            }
                        }
                    }
                }
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            value,
            unknown_subrecords,
        })
    }
}

// ---------- 正典ロードボディ (CONT) ----------

use crate::records::load_body::{tag, LoadFile};

/// コンテナレコードのロードボディが書き込む先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContLoadState {
    /// エディタ ID（名前設定）(EDID)
    pub edid: String,
    /// スクリプト参照 (SCRI)
    pub script_id: u32,
    /// +0x8c の値 (SNAM)
    pub field_8c: u32,
    /// +0x90 の値 (QNAM)
    pub field_90: u32,
    /// DATA の 1 バイトフラグ (+0x94)
    pub data_flag: u8,
    /// 直近の CNTO アイテム (フォーム, 数)
    pub last_item: Option<(u32, u32)>,
}

impl ContLoadState {
    /// 正典ロードボディ: 型チェック (0x1b) → 共通ロード →
    /// フラグ設定 (0) → チャンクループ。
    pub fn load_body(&mut self, file: &mut LoadFile) -> bool {
        if file.check_form_type() != 0x1b {
            return false;
        }
        file.common_load();
        file.set_load_flag(false);
        loop {
            let chunk = file.next_chunk();
            if chunk == 0 {
                break;
            }
            match chunk {
                c if c == tag(b"MODS") => {
                    let size = file.chunk_size;
                    let _buf = file.read_bytes(size);
                    file.call("model_texture_swap");
                }
                c if c == tag(b"MODL") || c == tag(b"MOSD") || c == tag(b"MODT") || c == tag(b"MODD") => {
                    file.call("model");
                }
                c if c == tag(b"DATA") => {
                    let block = file.read_block(1);
                    self.data_flag = block.first().copied().unwrap_or(0);
                }
                c if c == tag(b"EDID") => {
                    let text = file.read_text(0x200);
                    file.call("set_name");
                    self.edid = text;
                }
                c if c == tag(b"OBND") => file.call("bounds"),
                c if c == tag(b"SCRI") => {
                    let id = file.read_u32();
                    self.script_id = id;
                    file.call("script_link");
                }
                c if c == tag(b"SNAM") => {
                    let id = file.read_u32();
                    self.field_8c = id;
                }
                c if c == tag(b"FULL") => file.call("full_name"),
                c if c == tag(b"QNAM") => {
                    let id = file.read_u32();
                    self.field_90 = id;
                }
                c if c == tag(b"CNTO") || c == tag(b"COED") => {
                    let inner = file.next_chunk();
                    match inner {
                        i if i == tag(b"CNTO") => {
                            // アイテム配置: フォーム +0, 数 +4 (8 バイト)
                            let mut block = file.read_block(8);
                            if file.endian {
                                block[0..4].reverse();
                                block[4..8].reverse();
                                file.call("item_endian_swap");
                            }
                            let form = u32::from_le_bytes([block[0], block[1], block[2], block[3]]);
                            let count = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
                            file.call("inventory_add");
                            self.last_item = Some((form, count));
                        }
                        i if i == tag(b"COED") => {
                            if self.last_item.is_some() {
                                file.call("item_extra_load");
                                self.last_item = None;
                            }
                        }
                        _ => {}
                    }
                }
                c if c == tag(b"DEST") || c == tag(b"DSTD") => file.call("destructible"),
                _ => {}
            }
            if !file.advance() {
                break;
            }
        }
        true
    }
}

#[cfg(test)]
mod cont_load_body_tests {
    use super::*;

    #[test]
    fn cont_load_body_trace() {
        let mut st = ContLoadState::default();
        let mut f = LoadFile::new(0x1a, vec![]);
        assert!(!st.load_body(&mut f));
        let mut st = ContLoadState::default();
        let mut f = LoadFile::new(0x1b, vec![tag(b"CNTO"), tag(b"CNTO"), tag(b"COED"), tag(b"COED"), tag(b"DATA"), tag(b"QNAM"), 0]);
        let mut block = vec![0u8; 8];
        block[0..4].copy_from_slice(&0x42u32.to_le_bytes());
        block[4..8].copy_from_slice(&3u32.to_le_bytes());
        f.bytes_value = block;
        f.u32_value = 0x88;
        assert!(st.load_body(&mut f));
        assert_eq!(st.last_item, None);
        assert_eq!(st.data_flag, 0x42);
        assert_eq!(st.field_90, 0x88);
        assert_eq!(f.log[..3], ["type_check", "common_load", "set_load_flag(false)"]);
    }

    #[test]
    fn cont_mods_chunk_fires_texture_swap() {
        // 正典のテクスチャスワップ case は MODS タグ (旧 SMOD では発火しない)
        let mut st = ContLoadState::default();
        let mut f = LoadFile::new(0x1b, vec![tag(b"MODS"), 0]);
        assert!(st.load_body(&mut f));
        assert!(f.log.iter().any(|e| e == "model_texture_swap"));
    }
}

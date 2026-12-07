//! # LVLC レコード (レベルドクリーチャー) / RGDL レコード (ラグドール)
//!
//! LVLC はプレイヤーレベルに応じて出現クリーチャーを抽選するリスト。
//! `LVLO` のレイアウトは LVLI と同一 (level i16, pad, FormID, count i16, pad)
//! のため `LvloEntry` を共有する。実データ: LVLC 119 件 / RGDL 33 件
//! (Fallout3.esm + DLC 5 ESM)。
//!
//! RGDL の `RAFB` は u16 のボーン番号配列、`RAFD` は f32 13 個 + u32 2 個
//! (60 バイト固定) であることを実データで確認した。

use crate::header::RecordHeader;
use crate::records::lvli::LvloEntry;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, ObjectBounds};
use std::io;

pub const SUB_EDID: FourCC = FourCC(*b"EDID");
pub const SUB_OBND: FourCC = FourCC(*b"OBND");
pub const SUB_LVLD: FourCC = FourCC(*b"LVLD");
pub const SUB_LVLF: FourCC = FourCC(*b"LVLF");
pub const SUB_LVLO: FourCC = FourCC(*b"LVLO");
pub const SUB_NVER: FourCC = FourCC(*b"NVER");
pub const SUB_DATA: FourCC = FourCC(*b"DATA");
pub const SUB_XNAM: FourCC = FourCC(*b"XNAM");
pub const SUB_TNAM: FourCC = FourCC(*b"TNAM");
pub const SUB_RAFD: FourCC = FourCC(*b"RAFD");
pub const SUB_RAFB: FourCC = FourCC(*b"RAFB");
pub const SUB_RAPS: FourCC = FourCC(*b"RAPS");
pub const SUB_ANAM: FourCC = FourCC(*b"ANAM");

fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// LVLC レコード (レベルドクリーチャーリスト)。
#[derive(Clone, Debug, PartialEq)]
pub struct LeveledCreatureRecord {
    /// このレコードの FormID
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// バウンディングボックス (OBND)
    pub bounds: ObjectBounds,
    /// 何も出現しない確率 (LVLD)
    pub chance_none: u8,
    /// フラグ (LVLF)
    pub flags: u8,
    /// 抽選対象エントリ (LVLO)。`item` は CREA または入れ子の LVLC を指す
    pub entries: Vec<LvloEntry>,
}

impl LeveledCreatureRecord {
    /// サブレコード列から LeveledCreatureRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = LeveledCreatureRecord {
            form_id: header.form_id,
            edid: String::new(),
            bounds: ObjectBounds::default(),
            chance_none: 0,
            flags: 0,
            entries: Vec::new(),
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_OBND => rec.bounds = sub.as_bounds().unwrap_or_default(),
                SUB_LVLD => {
                    if !d.is_empty() {
                        rec.chance_none = d[0];
                    }
                }
                SUB_LVLF => {
                    if !d.is_empty() {
                        rec.flags = d[0];
                    }
                }
                SUB_LVLO => {
                    if d.len() >= 12 {
                        rec.entries.push(LvloEntry {
                            level: i16::from_le_bytes([d[0], d[1]]),
                            item: FormId(u32_at(d, 4)),
                            count: i16::from_le_bytes([d[8], d[9]]),
                        });
                    }
                }
                _ => {}
            }
        }
        Ok(rec)
    }
}

/// RGDL `DATA` (14 バイト)。実データでは両サンプルとも
/// (12, 0, 1, [0, 41]) で、各値の意味は未確定のため生値として保持する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RagdollData {
    /// u32 スロット 0 (実データでは 12)
    pub field_a: u32,
    /// u32 スロット 1 (実データでは 0)
    pub field_b: u32,
    /// u32 スロット 2 (実データでは 1)
    pub field_c: u32,
    /// 末尾 2 バイト (実データでは [0, 41])
    pub tail: [u8; 2],
}

/// RGDL `RAPS` (24 バイト)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RagdollCapsuleData {
    /// 先頭 i16 ペア (実データでは -1, -1)
    pub head: [i16; 2],
    /// f32 スロット (実データでは約 0.5)
    pub field_f32: f32,
    /// 残りの f32 スロット 4 個
    pub tail: [f32; 4],
}

/// RGDL レコード (ラグドール定義)。
#[derive(Clone, Debug, PartialEq)]
pub struct RagdollRecord {
    /// このレコードの FormID
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// バージョン (NVER)
    pub version: u32,
    /// DATA ブロック
    pub data: Option<RagdollData>,
    /// XNAM (関連レコードへの FormID)
    pub xnam: Option<FormId>,
    /// 体部位データ (TNAM -> BPTD)
    pub body_part_data: Option<FormId>,
    /// ラグドール力データ (RAFD): f32 13 個 + u32 2 個 (60 バイト固定)
    pub forces: [u32; 15],
    /// ボーン番号配列 (RAFB): u16 の列
    pub bones: Vec<u16>,
    /// カプセルデータ (RAPS)
    pub capsule: Option<RagdollCapsuleData>,
    /// 動的ボーン名 (ANAM, テキスト)
    pub dynamic_bone_name: String,
}

impl RagdollRecord {
    /// サブレコード列から RagdollRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = RagdollRecord {
            form_id: header.form_id,
            edid: String::new(),
            version: 0,
            data: None,
            xnam: None,
            body_part_data: None,
            forces: [0; 15],
            bones: Vec::new(),
            capsule: None,
            dynamic_bone_name: String::new(),
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_NVER => rec.version = sub.as_u32().unwrap_or(0),
                SUB_DATA => {
                    if d.len() >= 14 {
                        rec.data = Some(RagdollData {
                            field_a: u32_at(d, 0),
                            field_b: u32_at(d, 4),
                            field_c: u32_at(d, 8),
                            tail: [d[12], d[13]],
                        });
                    }
                }
                SUB_XNAM => rec.xnam = sub.as_form_id().ok(),
                SUB_TNAM => rec.body_part_data = sub.as_form_id().ok(),
                SUB_RAFD => {
                    // 60 バイト = 15 個の 4 バイトスロット (f32 x13 + u32 x2)。
                    // ビット列をそのまま保持する。
                    for i in 0..15 {
                        let o = i * 4;
                        if o + 4 <= d.len() {
                            rec.forces[i] = u32_at(d, o);
                        }
                    }
                }
                SUB_RAFB => {
                    for pair in d.chunks_exact(2) {
                        rec.bones.push(u16::from_le_bytes([pair[0], pair[1]]));
                    }
                }
                SUB_RAPS => {
                    if d.len() >= 24 {
                        rec.capsule = Some(RagdollCapsuleData {
                            head: [
                                i16::from_le_bytes([d[0], d[1]]),
                                i16::from_le_bytes([d[2], d[3]]),
                            ],
                            field_f32: f32_at(d, 4),
                            tail: [
                                f32_at(d, 8),
                                f32_at(d, 12),
                                f32_at(d, 16),
                                f32_at(d, 20),
                            ],
                        });
                    }
                }
                SUB_ANAM => rec.dynamic_bone_name = sub.as_string(),
                _ => {}
            }
        }
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
        Subrecord {
            type_id: FourCC(*sig),
            data,
        }
    }

    fn header(sig: &[u8; 4]) -> RecordHeader {
        RecordHeader {
            type_id: FourCC(*sig),
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0000BEEF),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parse_lvlc() {
        let mut lvlo = vec![0u8; 12];
        lvlo[0..2].copy_from_slice(&3i16.to_le_bytes());
        lvlo[4..8].copy_from_slice(&0x0000C0DEu32.to_le_bytes());
        lvlo[8..10].copy_from_slice(&2i16.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"LvlTest\0".to_vec()),
            sub(b"LVLD", vec![10]),
            sub(b"LVLF", vec![1]),
            sub(b"LVLO", lvlo),
        ];
        let rec = LeveledCreatureRecord::from_record(&header(b"LVLC"), &subs).unwrap();
        assert_eq!(rec.chance_none, 10);
        assert_eq!(rec.entries.len(), 1);
        assert_eq!(rec.entries[0].level, 3);
        assert_eq!(rec.entries[0].item, FormId(0xC0DE));
        assert_eq!(rec.entries[0].count, 2);
    }

    #[test]
    fn parse_rgdl() {
        let mut rafd = vec![0u8; 60];
        rafd[0..4].copy_from_slice(&0.8f32.to_le_bytes());
        rafd[52..56].copy_from_slice(&5000u32.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"TestRagdoll\0".to_vec()),
            sub(b"NVER", 1u32.to_le_bytes().to_vec()),
            sub(b"TNAM", 0x00003618u32.to_le_bytes().to_vec()),
            sub(b"RAFD", rafd),
            sub(b"RAFB", vec![22, 0, 27, 0, 30, 0]),
        ];
        let rec = RagdollRecord::from_record(&header(b"RGDL"), &subs).unwrap();
        assert_eq!(rec.version, 1);
        assert_eq!(rec.body_part_data, Some(FormId(0x3618)));
        assert_eq!(f32::from_bits(rec.forces[0]), 0.8);
        assert_eq!(rec.forces[13], 5000);
        assert_eq!(rec.bones, vec![22, 27, 30]);
    }
}

// ---------- 正典ロードボディ (LVLC) ----------

use crate::records::load_body::{tag, LoadFile};

/// レベルドクリーチャーのロードボディが書き込む先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LvlcLoadState {
    /// エディタ ID (EDID)
    pub edid: String,
    /// 直近の LVLO エントリ (レベル, 数, フォーム)
    pub last_entry: Option<(u16, u16, u32)>,
    /// LVLD でリストへ設定される確率値
    pub list_chance: u8,
    /// LVLF で読み込まれる確率なし値フィールド
    pub chance_none: u8,
    /// LVLG で設定される大域参照値
    pub global_ref: u32,
}

impl LvlcLoadState {
    /// 正典ロードボディ: 型チェック (44) → 共通ロード →
    /// do-while チャンクループ → フラグ設定 (false) はループの後。
    pub fn load_body(&mut self, file: &mut LoadFile) -> bool {
        if file.check_form_type() != 44 {
            return false;
        }
        file.common_load();
        loop {
            let chunk = file.next_chunk();
            match chunk {
                c if c == tag(b"EDID") => {
                    let text = file.read_text(512);
                    file.call("set_editor_id");
                    self.edid = text;
                }
                c if c == tag(b"OBND") => file.call("bounds"),
                c if c == tag(b"LVLO") || c == tag(b"COED") => {
                    let inner = file.next_chunk();
                    match inner {
                        i if i == tag(b"LVLO") => {
                            // エントリ配置: レベル +0, フォーム +4, 数 +8 (各 12 バイト)
                            let block = file.read_block(12);
                            let mut level = u16::from_le_bytes([block[0], block[1]]);
                            let mut form = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
                            let mut count = u16::from_le_bytes([block[8], block[9]]);
                            if file.endian {
                                // 正典は交換済みの値でエントリを渡す
                                level = level.swap_bytes();
                                form = form.swap_bytes();
                                count = count.swap_bytes();
                                file.call("entry_endian_swap");
                            }
                            file.call("list_add_entry");
                            self.last_entry = Some((level, count, form));
                        }
                        i if i == tag(b"COED") => {
                            if self.last_entry.is_some() {
                                file.call("entry_extra_load");
                                self.last_entry = None;
                            }
                        }
                        _ => {}
                    }
                }
                c if c == tag(b"LVLD") => {
                    let _ = file.read_bytes(0);
                    self.list_chance = file.bytes_value.first().copied().unwrap_or(0);
                    file.call("list_set_chance");
                }
                c if c == tag(b"LVLF") => {
                    let _ = file.read_bytes(0);
                    self.chance_none = file.bytes_value.first().copied().unwrap_or(0);
                }
                c if c == tag(b"LVLG") => {
                    let value = file.read_u32();
                    self.global_ref = value;
                }
                c if c == tag(b"MODL") || c == tag(b"MODT") || c == tag(b"MOSD") || c == tag(b"MODD") => {
                    file.call("model");
                }
                c if c == tag(b"MODS") => {
                    let size = file.chunk_size;
                    let _buf = file.read_bytes(size);
                    file.call("model_texture_swap");
                }
                _ => {}
            }
            if !file.advance() {
                break;
            }
            // シーム表現上の終端: タグ列が尽きた 0 はファイル終端に対応する
            if chunk == 0 && file.chunks.is_empty() {
                break;
            }
        }
        file.set_load_flag(false);
        true
    }
}

#[cfg(test)]
mod lvlc_load_body_tests {
    use super::*;

    #[test]
    fn lvlc_load_body_trace() {
        let mut st = LvlcLoadState::default();
        let mut f = LoadFile::new(45, vec![]);
        assert!(!st.load_body(&mut f));
        let mut st = LvlcLoadState::default();
        let mut f = LoadFile::new(44, vec![tag(b"LVLF"), tag(b"LVLO"), tag(b"LVLO"), 0]);
        f.bytes_value = vec![9u8; 12];
        assert!(st.load_body(&mut f));
        assert_eq!(st.chance_none, 9);
        assert_eq!(st.last_entry, Some((0x0909, 0x0909, 0x09090909)));
        assert_eq!(f.log.last().map(|s| s.as_str()), Some("set_load_flag(false)"));
    }

    #[test]
    fn lvlc_lvld_mods_and_endian_swap() {
        // 確率タグは LVLD (旧 LVLC では発火しない)
        let mut st = LvlcLoadState::default();
        let mut f = LoadFile::new(44, vec![tag(b"LVLD"), 0]);
        f.bytes_value = vec![7u8; 12];
        assert!(st.load_body(&mut f));
        assert_eq!(st.list_chance, 7);
        // テクスチャスワップ case は MODS タグ
        let mut st = LvlcLoadState::default();
        let mut f = LoadFile::new(44, vec![tag(b"MODS"), 0]);
        assert!(st.load_body(&mut f));
        assert!(f.log.iter().any(|e| e == "model_texture_swap"));
        // endian 時は交換済みのエントリ値が格納される
        let mut st = LvlcLoadState::default();
        let mut f = LoadFile::new(44, vec![tag(b"LVLO"), tag(b"LVLO"), 0]);
        f.endian = true;
        let mut block = vec![0u8; 12];
        block[0..2].copy_from_slice(&0x0102u16.to_le_bytes());
        block[4..8].copy_from_slice(&0x0a0b0c0du32.to_le_bytes());
        block[8..10].copy_from_slice(&0x0304u16.to_le_bytes());
        f.bytes_value = block;
        assert!(st.load_body(&mut f));
        assert_eq!(st.last_entry, Some((0x0201, 0x0403, 0x0d0c0b0a)));
    }
}

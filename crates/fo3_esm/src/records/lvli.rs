//! # LVLI レコード (レベルドアイテムリスト)
//!
//! プレイヤーのレベルや NPC の設定に応じて出現するアイテム（防具、武器、弾薬等）の抽選リストを定義する。
//! Fallout 3 の NPC インベントリ (CNTO) やコンテナは、具体的な武器・防具を直接保持する代わりに
//! LVLI を指定することが多く、実体装備の解決には LVLI の再帰的展開が必要となる。
//!
//! 参照元:
//! - `references/openmw/components/esm4/loadlvli.hpp:44` (`LevelledItem`)
//! - `references/openmw/components/esm4/loadlvli.cpp:57` (`ESM::fourCC("LVLO")`)
//! - `references/openmw/components/esm4/inventory.hpp:38` (`LVLO` struct)

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, SUB_EDID, SUB_LVLD, SUB_LVLF, SUB_LVLO};
use std::io;

/// レベルドアイテムリスト内の個別エントリ (LVLO)。
///
/// 参照元: `references/openmw/components/esm4/inventory.hpp:38`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LvloEntry {
    /// 出現に必要な最小レベル
    pub level: i16,
    /// 対象アイテム (ARMO, WEAP, AMMO, あるいは入れ子の LVLI) の FormID
    pub item: FormId,
    /// アイテム個数
    pub count: i16,
}

/// レベルドアイテムリストレコード (LVLI)。
///
/// 参照元: `references/openmw/components/esm4/loadlvli.hpp:44`
#[derive(Clone, Debug, PartialEq)]
pub struct LvliRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 何も出現しない確率 (LVLD)
    pub chance_none: i8,
    /// フラグ (LVLF)
    pub flags: u8,
    /// 抽選・配給対象アイテムリスト (LVLO)
    pub entries: Vec<LvloEntry>,
}

impl LvliRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut chance_none = 0;
        let mut flags = 0;
        let mut entries = Vec::new();

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => {
                    edid = sub.as_string();
                }
                SUB_LVLD => {
                    if !sub.data.is_empty() {
                        chance_none = sub.data[0] as i8;
                    }
                }
                SUB_LVLF => {
                    if !sub.data.is_empty() {
                        flags = sub.data[0];
                    }
                }
                SUB_LVLO => {
                    // Fallout 3 / FONV: 12 バイト [level: i16, pad: u16, item: u32, count: i16, pad2: u16]
                    // Oblivion: 8 バイト [level: i16, item: u32, count: i16]
                    // 参照元: references/openmw/components/esm4/loadlvli.cpp:60-76
                    if sub.data.len() >= 12 {
                        let level = i16::from_le_bytes([sub.data[0], sub.data[1]]);
                        let item = u32::from_le_bytes([
                            sub.data[4],
                            sub.data[5],
                            sub.data[6],
                            sub.data[7],
                        ]);
                        let count = i16::from_le_bytes([sub.data[8], sub.data[9]]);
                        entries.push(LvloEntry {
                            level,
                            item: FormId(item),
                            count,
                        });
                    } else if sub.data.len() >= 8 {
                        let level = i16::from_le_bytes([sub.data[0], sub.data[1]]);
                        let item = u32::from_le_bytes([
                            sub.data[2],
                            sub.data[3],
                            sub.data[4],
                            sub.data[5],
                        ]);
                        let count = i16::from_le_bytes([sub.data[6], sub.data[7]]);
                        entries.push(LvloEntry {
                            level,
                            item: FormId(item),
                            count,
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(LvliRecord {
            form_id: header.form_id,
            edid,
            chance_none,
            flags,
            entries,
        })
    }
}

// ---------- 正典ロードボディ (LVLI) ----------

use crate::records::load_body::{tag, LoadFile};

/// レベルドアイテムのロードボディが書き込む先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LvliLoadState {
    /// エディタ ID (EDID)
    pub edid: String,
    /// 直近の LVLO エントリ (レベル, 数, フォーム)
    pub last_entry: Option<(u16, u16, u32)>,
    /// LVLD でリストへ設定される確率値
    pub list_chance: u8,
    /// LVLF で読み込まれるフラグバイト
    pub flags: u8,
    /// LVLG で設定される大域参照値
    pub global_ref: u32,
}

impl LvliLoadState {
    /// 正典ロードボディ: 型チェック (45) → 共通ロード →
    /// do-while チャンクループ → フラグ設定 (false) はループの後。
    /// Clear は正典ボディに無い。
    pub fn load_body(&mut self, file: &mut LoadFile) -> bool {
        if file.check_form_type() != 45 {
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
                    let block = file.read_bytes(0);
                    let _ = block;
                    self.flags = file.bytes_value.first().copied().unwrap_or(0);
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
mod lvli_load_body_tests {
    use super::*;

    #[test]
    fn lvli_load_body_trace() {
        let mut st = LvliLoadState::default();
        let mut f = LoadFile::new(44, vec![]);
        assert!(!st.load_body(&mut f));
        // LVLO/COED の入れ子: エントリ追加 → 追加データ読み → 保持クリア
        let mut st = LvliLoadState::default();
        let mut f = LoadFile::new(45, vec![tag(b"LVLO"), tag(b"LVLO"), tag(b"COED"), tag(b"COED"), tag(b"LVLG"), 0]);
        let mut block = vec![0u8; 12];
        block[0..2].copy_from_slice(&3u16.to_le_bytes());
        block[4..8].copy_from_slice(&0x99u32.to_le_bytes());
        block[8..10].copy_from_slice(&2u16.to_le_bytes());
        f.bytes_value = block;
        f.u32_value = 0x55;
        assert!(st.load_body(&mut f));
        assert_eq!(st.last_entry, None);
        assert_eq!(st.global_ref, 0x55);
        assert_eq!(f.log.iter().filter(|e| *e == "list_add_entry").count(), 1);
        assert_eq!(f.log.iter().filter(|e| *e == "entry_extra_load").count(), 1);
        // フラグ設定はループ後（ログ末尾）
        assert_eq!(f.log.last().map(|s| s.as_str()), Some("set_load_flag(false)"));
    }

    #[test]
    fn lvli_lvld_mods_and_endian_swap() {
        // 確率タグは LVLD (旧 LVLC では発火しない)
        let mut st = LvliLoadState::default();
        let mut f = LoadFile::new(45, vec![tag(b"LVLD"), 0]);
        f.bytes_value = vec![7u8];
        assert!(st.load_body(&mut f));
        assert_eq!(st.list_chance, 7);
        // テクスチャスワップ case は MODS タグ
        let mut st = LvliLoadState::default();
        let mut f = LoadFile::new(45, vec![tag(b"MODS"), 0]);
        assert!(st.load_body(&mut f));
        assert!(f.log.iter().any(|e| e == "model_texture_swap"));
        // endian 時は交換済みのエントリ値が格納される
        let mut st = LvliLoadState::default();
        let mut f = LoadFile::new(45, vec![tag(b"LVLO"), tag(b"LVLO"), 0]);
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

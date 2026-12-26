//! # PERK レコード (パーク定義)
//!
//! 実データ実測 (115 件) に基づく構造:
//! - DATA: {u8 trait, u8 minLevel, u8 ranks, u8 playable, u8 hidden}。
//!   5 バイト形が多数派だが Fallout3.esm の 11 件は 4 バイト形 (hidden 欠落)。
//! - エントリ列: PRKE (3 バイト {u8 type, u8 rank, u8 priority}) で開始し、
//!   type 0 = Ability / type 2 = Entry Point。直後の DATA がエントリ本体
//!   (type 2: 3 バイト {entryPoint, rank, priority}、type 0: SPEL FormID +
//!   任意の u32、計 8 または 4 バイト)。
//! - EPFT (u8; 1 = Add Value のとき EPFD は f32) / EPFD / EPF2 (文字列) /
//!   EPF3 は直前エントリへの付随データ。PRKC (u8) は条件の継続指定、
//!   CTDA (28 バイト) は条件ブロック、PRKF (0 バイト) がエントリ列の終端。
//! - 3 件のパークはスクリプトブロック (SCHR/SCDA/SCTX/SCRO) を持つ。
//! 意味論が未確定の部分は生バイトのまま保持する。

use crate::header::RecordHeader;
use crate::records::dial::TargetCondition;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_CTDA, SUB_DATA, SUB_EDID, SUB_FULL, SUB_ICON, SUB_SCTX};
use std::io;

pub const SUB_DESC: FourCC = FourCC(*b"DESC");
pub const SUB_PRKE: FourCC = FourCC(*b"PRKE");
pub const SUB_PRKC: FourCC = FourCC(*b"PRKC");
pub const SUB_PRKF: FourCC = FourCC(*b"PRKF");
pub const SUB_EPFT: FourCC = FourCC(*b"EPFT");
pub const SUB_EPFD: FourCC = FourCC(*b"EPFD");
pub const SUB_EPF2: FourCC = FourCC(*b"EPF2");
pub const SUB_EPF3: FourCC = FourCC(*b"EPF3");
pub const SUB_SCHR: FourCC = FourCC(*b"SCHR");
pub const SUB_SCDA: FourCC = FourCC(*b"SCDA");
pub const SUB_SCRO: FourCC = FourCC(*b"SCRO");

/// パーク DATA の実測レイアウト (4 バイト形では hidden が無い)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerkData {
    /// 特性パークかどうか
    pub trait_flag: u8,
    /// 取得可能になる最小レベル
    pub min_level: u8,
    /// ランク数
    pub ranks: u8,
    /// プレイヤーが取得可能か
    pub playable: u8,
    /// 非表示かどうか (4 バイト形では None)
    pub hidden: Option<u8>,
}

/// パークエントリ 1 件 (PRKE で開始)。
#[derive(Clone, Debug, PartialEq)]
pub struct PerkEntry {
    /// 0 = Ability、2 = Entry Point
    pub entry_type: u8,
    /// エントリのランク
    pub rank: u8,
    /// 優先度
    pub priority: u8,
    /// エントリ本体 DATA の生バイト
    pub data: Vec<u8>,
    /// EPFT (エントリポイント関数種別)
    pub epft: Option<u8>,
    /// EPFD の生バイト (EPFT=1 のとき f32)
    pub epfd: Option<Vec<u8>>,
    /// EPF2 文字列
    pub epf2: Option<String>,
    /// EPF3 の生バイト
    pub epf3: Option<Vec<u8>>,
    /// PRKC (条件の継続指定)
    pub condition_run_on: Option<u8>,
    /// CTDA 条件ブロックの生バイト列
    pub conditions: Vec<Vec<u8>>,
    /// パース済み CTDA 条件式列
    pub parsed_conditions: Vec<TargetCondition>,
}

impl PerkEntry {
    /// Ability エントリの対象スペル (type 0 の DATA 先頭 FormID)。
    pub fn ability_spell(&self) -> Option<FormId> {
        if self.entry_type == 0 && self.data.len() >= 4 {
            Some(FormId(u32::from_le_bytes([
                self.data[0],
                self.data[1],
                self.data[2],
                self.data[3],
            ])))
        } else {
            None
        }
    }

    /// Entry Point エントリのエントリポイント番号 (type 2 の DATA 先頭)。
    pub fn entry_point(&self) -> Option<u8> {
        if self.entry_type == 2 && !self.data.is_empty() {
            Some(self.data[0])
        } else {
            None
        }
    }

    /// EPFD を f32 として読む (EPFT=1: Add Value)。
    pub fn epfd_as_f32(&self) -> Option<f32> {
        let d = self.epfd.as_ref()?;
        if d.len() >= 4 {
            Some(f32::from_le_bytes([d[0], d[1], d[2], d[3]]))
        } else {
            None
        }
    }
}

/// パーク付随スクリプトブロックの生データ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PerkScriptBlock {
    /// SCHR ヘッダー生バイト
    pub schr: Vec<u8>,
    /// SCDA コンパイル済みバイトコード
    pub scda: Vec<u8>,
    /// SCTX スクリプトソース
    pub sctx: Option<String>,
    /// SCRO 参照 FormID 列の生バイト
    pub scro: Vec<u8>,
}

/// パーク定義レコード (PERK)。
#[derive(Clone, Debug, PartialEq)]
pub struct PerkRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 説明文 (DESC)
    pub description: Option<String>,
    /// アイコンパス (ICON)
    pub icon: Option<String>,
    /// パークデータ (DATA)
    pub data: Option<PerkData>,
    /// エントリ列 (PRKE 順)
    pub entries: Vec<PerkEntry>,
    /// スクリプトブロック (3 件のみ)
    pub script: Option<PerkScriptBlock>,
}

impl PerkRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = PerkRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            description: None,
            icon: None,
            data: None,
            entries: Vec::new(),
            script: None,
        };
        // DATA はエントリ開始前 (レコード本体) とエントリ内で意味が変わる。
        let mut seen_prke = false;
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_DESC => rec.description = Some(sub.as_string()),
                SUB_ICON => rec.icon = Some(sub.as_string()),
                SUB_PRKE => {
                    seen_prke = true;
                    if d.len() >= 3 {
                        rec.entries.push(PerkEntry {
                            entry_type: d[0],
                            rank: d[1],
                            priority: d[2],
                            data: Vec::new(),
                            epft: None,
                            epfd: None,
                            epf2: None,
                            epf3: None,
                            condition_run_on: None,
                            conditions: Vec::new(),
                            parsed_conditions: Vec::new(),
                        });
                    }
                }
                SUB_DATA => {
                    if seen_prke {
                        if let Some(entry) = rec.entries.last_mut() {
                            entry.data = d.clone();
                        }
                    } else if d.len() >= 4 {
                        rec.data = Some(PerkData {
                            trait_flag: d[0],
                            min_level: d[1],
                            ranks: d[2],
                            playable: d[3],
                            hidden: if d.len() >= 5 { Some(d[4]) } else { None },
                        });
                    }
                }
                SUB_EPFT => {
                    if let Some(entry) = rec.entries.last_mut() {
                        if !d.is_empty() {
                            entry.epft = Some(d[0]);
                        }
                    }
                }
                SUB_EPFD => {
                    if let Some(entry) = rec.entries.last_mut() {
                        entry.epfd = Some(d.clone());
                    }
                }
                SUB_EPF2 => {
                    if let Some(entry) = rec.entries.last_mut() {
                        entry.epf2 = Some(sub.as_string());
                    }
                }
                SUB_EPF3 => {
                    if let Some(entry) = rec.entries.last_mut() {
                        entry.epf3 = Some(d.clone());
                    }
                }
                SUB_PRKC => {
                    if let Some(entry) = rec.entries.last_mut() {
                        if !d.is_empty() {
                            entry.condition_run_on = Some(d[0]);
                        }
                    }
                }
                SUB_CTDA => {
                    if let Some(entry) = rec.entries.last_mut() {
                        entry.conditions.push(d.clone());
                        if let Some(cond) = TargetCondition::parse(d) {
                            entry.parsed_conditions.push(cond);
                        }
                    }
                }
                SUB_PRKF => {}
                SUB_SCHR => {
                    rec.script.get_or_insert_with(Default::default).schr = d.clone();
                }
                SUB_SCDA => {
                    rec.script.get_or_insert_with(Default::default).scda = d.clone();
                }
                SUB_SCTX => {
                    rec.script.get_or_insert_with(Default::default).sctx =
                        Some(sub.as_string());
                }
                SUB_SCRO => {
                    rec.script.get_or_insert_with(Default::default).scro = d.clone();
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
    use crate::types::REC_PERK;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_PERK,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0003_88B1),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_four_byte_data_form() {
        // Chemist 相当: trait 0, level 14, ranks 1, playable 1 (hidden なし)
        let subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"Chemist\0".to_vec() },
            Subrecord { type_id: SUB_DATA, data: vec![0, 14, 1, 1] },
        ];
        let rec = PerkRecord::from_record(&header(), &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.min_level, 14);
        assert_eq!(d.hidden, None);
    }

    #[test]
    fn parses_ability_entry() {
        let mut entry_data = Vec::new();
        entry_data.extend_from_slice(&0x0007_7777u32.to_le_bytes());
        entry_data.extend_from_slice(&0u32.to_le_bytes());
        let subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"TestPerk\0".to_vec() },
            Subrecord { type_id: SUB_DATA, data: vec![0, 1, 1, 1, 0] },
            Subrecord { type_id: SUB_PRKE, data: vec![0, 0, 0] },
            Subrecord { type_id: SUB_DATA, data: entry_data },
            Subrecord { type_id: SUB_PRKF, data: vec![] },
        ];
        let rec = PerkRecord::from_record(&header(), &subs).unwrap();
        assert_eq!(rec.entries.len(), 1);
        assert_eq!(rec.entries[0].ability_spell(), Some(FormId(0x0007_7777)));
        assert_eq!(rec.data.unwrap().hidden, Some(0));
    }
}

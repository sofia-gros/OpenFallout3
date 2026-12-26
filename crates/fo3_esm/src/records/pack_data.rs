//! PACK 付随データ: 手続きセクション (POBA/POEA/POCA) と種別固有データ。
//!
//! 実データ計測 (全 6 ESM・PACK 4,567 件, 2026-12-04 Phase 8 プローブ) に基づく:
//! - 4,322 件の PACK が POBA/POEA/POCA (いずれも 0 バイトのマーカー) を持ち、
//!   Begin (POBA..POEA) / End (POEA..POCA) / Change (POCA..末尾) の
//!   3 セクションに分かれる。各セクションは INAM (アイドルマーカー) +
//!   埋め込みスクリプト (SCHR/SLSD/SCVR/SCRV/SCRO/SCTX/SCDA) + TNAM (トピック) を持つ。
//! - 種別固有データは POBA より前に現れる: PKDD (Dialogue), PKPT (Patrol),
//!   PKED (Eat・マーカーのみ), PKFD (Follow), PKE2 (Escort), PKW3 (UseWeapon),
//!   PKAM (Ambush・マーカーのみ), PUID (UseItemAt・マーカーのみ)。

use crate::records::scpt::{ScriptHeader, ScriptLocalVar, ScriptType};
use crate::subrecord::Subrecord;
use crate::types::FormId;
use byteorder::{ByteOrder, LittleEndian};

/// パッケージの移動・滞在先ロケーションデータ (PLDT / PLD2)。
/// 参照元: `references/openmw/components/esm4/loadpack.hpp:PLDT` (12バイト)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackLocation {
    /// 0: Near reference, 1: In cell, 2: Current loc, 3: Editor loc,
    /// 4: Object ID, 5: Object type, 6: Linked reference, 0xFF: なし
    pub location_type: i32,
    /// 対象 FormId (location_type が 5 の場合以外。6 の場合は常に 0 で None)
    pub form_id: Option<FormId>,
    /// 許容半径 (World units)
    pub radius: i32,
}

impl PackLocation {
    pub(crate) fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 12 {
            return None;
        }
        let loc_type = LittleEndian::read_i32(&data[0..4]);
        let raw_id = LittleEndian::read_u32(&data[4..8]);
        let radius = LittleEndian::read_i32(&data[8..12]);
        let fid = if loc_type != 5 && raw_id != 0 {
            Some(FormId(raw_id))
        } else {
            None
        };
        Some(Self {
            location_type: loc_type,
            form_id: fid,
            radius,
        })
    }
}

/// パッケージの行動ターゲットデータ (PTDT / PTD2)。
/// 参照元: `references/openmw/components/esm4/loadpack.hpp:PTDT` (12または16バイト)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackTarget {
    /// 0: Specific reference, 1: Object ID, 2: Object type,
    /// 3: Linked reference, 0xFF: なし
    pub target_type: i32,
    /// 対象 FormId (target_type が 2 の場合以外。3 の場合は常に 0 で None)
    pub form_id: Option<FormId>,
    /// オブジェクト種別 ID (`target_type == 2` の場合のオフセット 4 の u32。例: `0x0B` = Furniture)
    pub object_type: u32,
    /// 目標距離
    pub distance: i32,
    /// 16 バイト形式の末尾 u32 (オフセット 12)。12 バイト形式では 0
    pub tail: u32,
}

impl PackTarget {
    pub(crate) fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 12 {
            return None;
        }
        let tgt_type = LittleEndian::read_i32(&data[0..4]);
        let raw_id = LittleEndian::read_u32(&data[4..8]);
        let distance = LittleEndian::read_i32(&data[8..12]);
        let tail = if data.len() >= 16 {
            LittleEndian::read_u32(&data[12..16])
        } else {
            0
        };
        let fid = if tgt_type != 2 && raw_id != 0 {
            Some(FormId(raw_id))
        } else {
            None
        };
        let object_type = if tgt_type == 2 { raw_id } else { 0 };
        Some(Self {
            target_type: tgt_type,
            form_id: fid,
            object_type,
            distance,
            tail,
        })
    }
}

/// PACK に埋め込まれたスクリプト 1 本分 (SCPT のスクリプトブロックと同形式)。
/// 参照元: `crates/fo3_esm/src/records/scpt.rs` の `ScptRecord::parse` と同一の組立規則。
#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddedScript {
    /// スクリプトヘッダー (`SCHR`)
    pub header: ScriptHeader,
    /// コンパイル済みバイトコード (`SCDA`)
    pub bytecode: Vec<u8>,
    /// ソーステキスト (`SCTX`)
    pub source_text: Option<String>,
    /// ローカル変数一覧 (`SLSD` + `SCVR`)
    pub local_vars: Vec<ScriptLocalVar>,
    /// 参照 FormID 一覧 (`SCRO` / `SCRV`)
    pub ref_objects: Vec<FormId>,
    /// 参照一覧の SCRV 要素の変数インデックス (SCRO は None)。
    /// ScptRecord::ref_vars と同じ規約 (F-24)。
    pub ref_vars: Vec<Option<u16>>,
}

impl EmbeddedScript {
    /// 空でないバイトコードを持つか (実行対象があるか)。
    pub fn has_bytecode(&self) -> bool {
        !self.bytecode.is_empty()
    }
}

/// 手続きセクション 1 つ分 (Begin / End / Change のいずれか)。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackSection {
    /// アイドルマーカー (`INAM`, IDLM レコード参照。0 はなし)
    pub idle_marker: Option<FormId>,
    /// 埋め込みスクリプト (`SCHR` が現れた場合のみ)
    pub script: Option<EmbeddedScript>,
    /// 発話トピック (`TNAM`, DIAL レコード参照。0 はなし)
    pub topic: Option<FormId>,
}

/// PACK の 3 手続きセクション (パッケージ開始時 / 終了時 / 変更時)。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackSections {
    /// パッケージ開始時に実行されるセクション (POBA..POEA)
    pub begin: PackSection,
    /// パッケージ終了時に実行されるセクション (POEA..POCA)
    pub end: PackSection,
    /// パッケージのターゲット変更時に実行されるセクション (POCA..末尾)
    pub change: PackSection,
}

/// セクション内のサブレコード列から `PackSection` を組み立てる。
/// 組立規則は SCPT のスクリプトブロックと同一 (SCHR 必須ではなく、
/// SCHR が無いセクションではゼロ値ヘッダーで保持する)。
pub(crate) fn assemble_section(subs: &[&Subrecord]) -> PackSection {
    let mut section = PackSection::default();
    let mut header: Option<ScriptHeader> = None;
    let mut bytecode: Vec<u8> = Vec::new();
    let mut source_text: Option<String> = None;
    let mut local_vars: Vec<ScriptLocalVar> = Vec::new();
    let mut ref_objects: Vec<FormId> = Vec::new();
    let mut ref_vars: Vec<Option<u16>> = Vec::new();
    let mut current_slsd: Option<(u32, u32)> = None;
    let mut saw_script_part = false;

    for sub in subs {
        match &sub.type_id.0 {
            b"INAM" => {
                if sub.data.len() >= 4 {
                    let raw = LittleEndian::read_u32(&sub.data[0..4]);
                    section.idle_marker = (raw != 0).then(|| FormId(raw));
                }
            }
            b"TNAM" => {
                if sub.data.len() >= 4 {
                    let raw = LittleEndian::read_u32(&sub.data[0..4]);
                    section.topic = (raw != 0).then(|| FormId(raw));
                }
            }
            b"SCHR" => {
                saw_script_part = true;
                if sub.data.len() >= 20 {
                    header = Some(ScriptHeader {
                        ref_count: LittleEndian::read_u32(&sub.data[4..8]),
                        compiled_size: LittleEndian::read_u32(&sub.data[8..12]),
                        variable_count: LittleEndian::read_u32(&sub.data[12..16]),
                        script_type: ScriptType::from(LittleEndian::read_u16(&sub.data[16..18])),
                        flags: LittleEndian::read_u16(&sub.data[18..20]),
                    });
                }
            }
            b"SCDA" => {
                saw_script_part = true;
                bytecode = sub.data.clone();
            }
            b"SCTX" => {
                saw_script_part = true;
                source_text = Some(sub.as_string());
            }
            b"SLSD" => {
                saw_script_part = true;
                if sub.data.len() >= 20 {
                    let index = LittleEndian::read_u32(&sub.data[0..4]);
                    let var_type = LittleEndian::read_u32(&sub.data[16..20]);
                    current_slsd = Some((index, var_type));
                } else if sub.data.len() >= 4 {
                    let index = LittleEndian::read_u32(&sub.data[0..4]);
                    current_slsd = Some((index, 0));
                }
            }
            b"SCVR" => {
                saw_script_part = true;
                if let Some((idx, vtype)) = current_slsd.take() {
                    local_vars.push(ScriptLocalVar {
                        index: idx,
                        var_type: vtype,
                        name: sub.as_string(),
                    });
                }
            }
            b"SCRO" | b"SCRV" => {
                saw_script_part = true;
                if sub.data.len() >= 4 {
                    let raw = LittleEndian::read_u32(&sub.data[0..4]);
                    ref_objects.push(FormId(raw));
                    ref_vars.push(if &sub.type_id.0 == b"SCRV" {
                        Some(raw as u16)
                    } else {
                        None
                    });
                }
            }
            _ => {}
        }
    }

    if saw_script_part {
        section.script = Some(EmbeddedScript {
            header: header.unwrap_or(ScriptHeader {
                ref_count: 0,
                compiled_size: 0,
                variable_count: 0,
                script_type: ScriptType::Object,
                flags: 0,
            }),
            bytecode,
            source_text,
            local_vars,
            ref_objects,
            ref_vars,
        });
    }
    section
}

/// Dialogue パッケージ固有データ (`PKDD`, 典型 24 バイト)。
/// 先頭 f32 は実データで 100.0 が支配的 (525/564) な距離値。
/// 後続フィールドは GECK 未初期化値を含むため、意味名は付けずオフセット名で保持する。
#[derive(Debug, Clone, PartialEq)]
pub struct PackDialogueData {
    /// 距離 (`f32`, オフセット 0)
    pub distance: f32,
    /// オフセット 4 の u32 (実データでは 0 または 200/210 等)
    pub field_04: u32,
    /// オフセット 8 の u32
    pub field_08: u32,
    /// オフセット 12 の u32
    pub field_12: u32,
    /// オフセット 16 の u32 (実データでは 0/1)
    pub field_16: u32,
    /// オフセット 20 の u32 (実データでは 0/2)
    pub field_20: u32,
}

impl PackDialogueData {
    pub(crate) fn parse(data: &[u8]) -> Self {
        let rd = |off: usize| -> u32 {
            if data.len() >= off + 4 {
                LittleEndian::read_u32(&data[off..off + 4])
            } else {
                0
            }
        };
        Self {
            distance: if data.len() >= 4 {
                LittleEndian::read_f32(&data[0..4])
            } else {
                0.0
            },
            field_04: rd(4),
            field_08: rd(8),
            field_12: rd(12),
            field_16: rd(16),
            field_20: rd(20),
        }
    }
}

/// Patrol パッケージ固有データ (`PKPT`, 1〜2 バイト)。
/// 実データ: 2 バイトが支配的で先頭バイトは 0/1、2 バイト目は 0。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackPatrolData {
    /// 生バイト列 (最大 2 バイト)
    pub bytes: [u8; 2],
    /// 実際に格納されていたバイト数
    pub len: usize,
}

impl PackPatrolData {
    pub(crate) fn parse(data: &[u8]) -> Self {
        let mut bytes = [0u8; 2];
        let len = data.len().min(2);
        bytes[..len].copy_from_slice(&data[..len]);
        Self { bytes, len }
    }
}

/// Follow パッケージ固有データ (`PKFD`, 4 バイト)。
/// 実データ 162 件すべて値 0。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackFollowData {
    pub value: u32,
}

/// Escort パッケージ固有データ (`PKE2`, 4 バイト)。
/// 実データ値は 200 / 384 / 400 など距離らしい値。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackEscortData {
    pub value: u32,
}

/// UseWeapon パッケージ固有データ (`PKW3`, 24 バイト固定)。
/// レイアウトは実データ計測による: u32, u16 x4, f32 (常に 1.0), f32, u32。
#[derive(Debug, Clone, PartialEq)]
pub struct PackUseWeaponData {
    pub head: u32,
    pub shorts: [u16; 4],
    pub float_12: f32,
    pub float_16: f32,
    pub tail: u32,
}

impl PackUseWeaponData {
    pub(crate) fn parse(data: &[u8]) -> Self {
        let rdu32 = |off: usize| -> u32 {
            if data.len() >= off + 4 {
                LittleEndian::read_u32(&data[off..off + 4])
            } else {
                0
            }
        };
        let rdu16 = |off: usize| -> u16 {
            if data.len() >= off + 2 {
                LittleEndian::read_u16(&data[off..off + 2])
            } else {
                0
            }
        };
        Self {
            head: rdu32(0),
            shorts: [rdu16(4), rdu16(6), rdu16(8), rdu16(10)],
            float_12: if data.len() >= 16 {
                LittleEndian::read_f32(&data[12..16])
            } else {
                0.0
            },
            float_16: if data.len() >= 20 {
                LittleEndian::read_f32(&data[16..20])
            } else {
                0.0
            },
            tail: rdu32(20),
        }
    }
}

//! フォームバッファ payload の構造。
//!
//! 変更レコードの `data` は **BLOK ブロック**の列である: 各ブロックは
//! `u32 'BLOK' (0x424C4F4B)` + `u16 blockSize` + payload (FUN_006db460 /
//! FUN_006db490)。ここではブロック分割と、根拠のある 2 つの payload
//! (TESQuest / TESScript) のモデル化を行う。その他の payload は
//! バイト列のまま保持される (FORMAT 仕様メモ参照)。

use byteorder::{ByteOrder, LittleEndian};

use crate::buffer::ByteReader;
use crate::error::{Result, SaveError};

/// BLOK ブロックのマジック (`'BLOK'` を LE u32 として読んだ値)。
pub const BLOK_MAGIC: u32 = 0x424C_4F4B;

/// payload を BLOK ブロック列へ厳密に分割する。全体が過不足なく
/// ブロックで埋まらない場合はエラー。
pub fn split_blocks(data: &[u8]) -> Result<Vec<&[u8]>> {
    let mut r = ByteReader::new(data);
    let mut blocks = Vec::new();
    while !r.is_empty() {
        let magic = r.read_u32().map_err(|_| {
            SaveError::InvalidBlock("truncated BLOK header".into())
        })?;
        if magic != BLOK_MAGIC {
            return Err(SaveError::InvalidBlock(format!(
                "bad block magic 0x{magic:08X} at payload offset {}",
                r.pos() - 4
            )));
        }
        let size = r.read_u16()? as usize;
        blocks.push(r.read_bytes(size)?);
    }
    Ok(blocks)
}

/// BLOK ブロック列を連結する。
pub fn join_blocks(blocks: &[&[u8]]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    for b in blocks {
        if b.len() > u16::MAX as usize {
            return Err(SaveError::InvalidBlock(format!(
                "block payload {} bytes exceeds u16 size field",
                b.len()
            )));
        }
        out.extend_from_slice(&BLOK_MAGIC.to_le_bytes());
        out.extend_from_slice(&(b.len() as u16).to_le_bytes());
        out.extend_from_slice(b);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// TESQuest ブロック (FUN_0055cd10 書き込み / FUN_0055cfa0 読み取り)
// ---------------------------------------------------------------------------

/// クエストステージのログエントリ (目標表示状態など)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestLogEntry {
    /// ログエントリの状態バイト (意味の詳細は未解明)。
    pub flags_byte: u8,
    /// 関連フォーム (クエスト目標など) の formID。
    pub form_id: u32,
}

/// セーブされたクエストステージ 1 件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestStageEntry {
    pub stage_index: u8,
    /// ステージエントリの第 2 バイト (意味は未解明、そのまま保持)。
    pub byte2: u8,
    pub log_entries: Vec<QuestLogEntry>,
}

/// TESQuest の変更ブロック。含まれるセクションは変更フラグで決まる:
/// - フラグ `0x0000_0002`: `quest_flags` (+0x3C のフラグバイト)
/// - フラグ `0x8000_0000`: `stages`
/// - フラグ `0x4000_0000`: 後続の別 BLOK ブロックに TESScript ブロックが来る
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuestBlock {
    pub quest_flags: Option<u8>,
    pub stages: Option<Vec<QuestStageEntry>>,
}

impl QuestBlock {
    pub fn encode(&self, change_flags: u32) -> Vec<u8> {
        let mut out = Vec::new();
        if change_flags & 0x2 != 0 {
            out.push(self.quest_flags.unwrap_or(0));
        }
        if change_flags & 0x8000_0000 != 0 {
            let stages = self.stages.as_deref().unwrap_or(&[]);
            out.push(stages.len() as u8);
            for stage in stages {
                out.push(stage.stage_index);
                out.push(stage.byte2);
                out.push(stage.log_entries.len() as u8);
                for log in &stage.log_entries {
                    out.push(log.flags_byte);
                    out.extend_from_slice(&log.form_id.to_le_bytes());
                }
            }
        }
        out
    }

    pub fn decode(data: &[u8], change_flags: u32) -> Result<Self> {
        let mut r = ByteReader::new(data);
        let mut block = QuestBlock::default();
        if change_flags & 0x2 != 0 {
            block.quest_flags = Some(r.read_u8()?);
        }
        if change_flags & 0x8000_0000 != 0 {
            let count = r.read_u8()? as usize;
            let mut stages = Vec::with_capacity(count);
            for _ in 0..count {
                let stage_index = r.read_u8()?;
                let byte2 = r.read_u8()?;
                let log_count = r.read_u8()? as usize;
                let mut log_entries = Vec::with_capacity(log_count);
                for _ in 0..log_count {
                    let flags_byte = r.read_u8()?;
                    let form_id = r.read_u32()?;
                    log_entries.push(QuestLogEntry {
                        flags_byte,
                        form_id,
                    });
                }
                stages.push(QuestStageEntry {
                    stage_index,
                    byte2,
                    log_entries,
                });
            }
            block.stages = Some(stages);
        }
        if !r.is_empty() {
            return Err(SaveError::InvalidBlock(format!(
                "{} unconsumed bytes in quest block",
                r.remaining()
            )));
        }
        Ok(block)
    }
}

// ---------------------------------------------------------------------------
// TESScript ブロック (FUN_00516af0 書き込み / FUN_00516d00 読み取り)
// ---------------------------------------------------------------------------

/// スクリプト変数 1 件の値。参照型変数は formID を保持する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScriptVarValue {
    Float(f64),
    Ref(u32),
}

/// スクリプト変数 1 件。`id` は SLSD 変数 ID。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScriptVar {
    pub id: u32,
    pub value: ScriptVarValue,
}

/// TESScript の変更ブロック。原典は値が 0 でない変数だけを書く。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScriptBlock {
    pub vars: Vec<ScriptVar>,
    /// スクリプト +0x10 の 8 バイト blob (意味は未解明、そのまま保持)。
    pub tail: Option<[u8; 8]>,
}

impl ScriptBlock {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(self.vars.len() as u16).to_le_bytes());
        for var in &self.vars {
            match var.value {
                ScriptVarValue::Ref(form_id) => {
                    out.extend_from_slice(&(var.id | 0x8000_0000).to_le_bytes());
                    out.extend_from_slice(&form_id.to_le_bytes());
                }
                ScriptVarValue::Float(value) => {
                    out.extend_from_slice(&var.id.to_le_bytes());
                    out.extend_from_slice(&value.to_le_bytes());
                }
            }
        }
        match &self.tail {
            Some(tail) => {
                out.push(1);
                out.extend_from_slice(tail);
            }
            None => out.push(0),
        }
        out
    }

    pub fn decode(data: &[u8]) -> Result<Self> {
        let mut r = ByteReader::new(data);
        let count = r.read_u16()? as usize;
        let mut vars = Vec::with_capacity(count);
        for _ in 0..count {
            let raw_id = r.read_u32()?;
            if raw_id & 0x8000_0000 != 0 {
                let form_id = r.read_u32()?;
                vars.push(ScriptVar {
                    id: raw_id & 0x7FFF_FFFF,
                    value: ScriptVarValue::Ref(form_id),
                });
            } else {
                let value = r.read_f64()?;
                vars.push(ScriptVar {
                    id: raw_id,
                    value: ScriptVarValue::Float(value),
                });
            }
        }
        let tail = if r.read_u8()? != 0 {
            let bytes = r.read_bytes(8)?;
            let mut t = [0u8; 8];
            t.copy_from_slice(bytes);
            Some(t)
        } else {
            None
        };
        if !r.is_empty() {
            return Err(SaveError::InvalidBlock(format!(
                "{} unconsumed bytes in script block",
                r.remaining()
            )));
        }
        Ok(Self { vars, tail })
    }
}

/// バイト列が BLOK マジックで始まるか (ブロック列の目安)。
pub fn starts_with_blok(data: &[u8]) -> bool {
    data.len() >= 4 && LittleEndian::read_u32(&data[..4]) == BLOK_MAGIC
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blok_tiling() {
        let joined = join_blocks(&[b"abc", b"", b"defgh"]).unwrap();
        let parts = split_blocks(&joined).unwrap();
        assert_eq!(parts, vec![&b"abc"[..], &b""[..], &b"defgh"[..]]);
        assert!(split_blocks(&[0u8; 3]).is_err());
        assert!(split_blocks(&joined[..joined.len() - 1]).is_err());
    }

    #[test]
    fn quest_block_roundtrip() {
        let block = QuestBlock {
            quest_flags: Some(0x03),
            stages: Some(vec![
                QuestStageEntry {
                    stage_index: 10,
                    byte2: 0,
                    log_entries: vec![QuestLogEntry {
                        flags_byte: 1,
                        form_id: 0x0001_2345,
                    }],
                },
                QuestStageEntry {
                    stage_index: 20,
                    byte2: 0,
                    log_entries: vec![],
                },
            ]),
        };
        let flags = 0x8000_0002;
        let bytes = block.encode(flags);
        // GetSaveSize (FUN_0055cc00) の計算と一致すること:
        // flags byte 1 + count 1 + stage(3+1*5) + stage(3+0) = 13
        assert_eq!(bytes.len(), 13);
        assert_eq!(QuestBlock::decode(&bytes, flags).unwrap(), block);
    }

    #[test]
    fn script_block_roundtrip() {
        let block = ScriptBlock {
            vars: vec![
                ScriptVar {
                    id: 1,
                    value: ScriptVarValue::Float(42.5),
                },
                ScriptVar {
                    id: 2,
                    value: ScriptVarValue::Ref(0x0000_ABCD),
                },
            ],
            tail: Some([1, 2, 3, 4, 5, 6, 7, 8]),
        };
        let bytes = block.encode();
        assert_eq!(ScriptBlock::decode(&bytes).unwrap(), block);
    }
}

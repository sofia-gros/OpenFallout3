//! 変更レコード payload の構造。
//!
//! このビルド (ファイルバージョン 48.21) の実セーブでは、変更レコードの
//! `data` は **spacer フレーミング付きフィールド列** (セクション
//! バッファ符号化: 各フィールドの直後に `0x7C` が 1 バイト付く) である。
//! Phase 6 が当初モデル化した **BLOK フレーミング** は、フォーム
//! ライタがバッファバージョン 31..=89 のときにだけ使う方言であり
//! (FUN_006daa00 がその判定)、本ビルドの実セーブには現れない。
//! BLOK の分割/結合は方言として残すが、実セーブの読み書きは
//! spacer 文法が正である (2026-12-04、実セーブ 10 件・QUST payload
//! 全 1,848 件で完全消費を実証)。
//!
//! spacer 文法の特徴:
//! - リストの count フィールドは全て「4 × 要素数」の 1 バイト
//!   (スクリプト変数数、ステージ数、ステージ内ログ数、ペア数で実証)。
//!   機構は未確定だが整合性チェックとして機能する。
//! - スクリプト参照型変数の値は u32 ではなく **u24 ビッグエンディアン**
//!   (FUN_006d6d10 と同じセーブ名前空間の formID 符号化)。

use byteorder::{ByteOrder, LittleEndian};

use crate::error::{Result, SaveError};

/// spacer バイト (セクション/フォームバッファのフィールド区切り)。
const SPACER: u8 = 0x7C;

/// spacer フレーミング付きフィールド列のリーダ。
/// グローバルデータ payload (`global_data` モジュール) と共有するため
/// crate 内公開とする。
pub(crate) struct SpacerReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> SpacerReader<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.pos >= self.data.len()
    }

    pub(crate) fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    pub(crate) fn field(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.pos + n >= self.data.len() {
            return Err(SaveError::UnexpectedEof {
                offset: self.pos,
                needed: self.pos + n + 1 - self.data.len(),
            });
        }
        let spacer_at = self.pos + n;
        let found = self.data[spacer_at];
        if found != SPACER {
            return Err(SaveError::InvalidSpacer {
                offset: spacer_at,
                found,
            });
        }
        let out = &self.data[self.pos..spacer_at];
        self.pos = spacer_at + 1;
        Ok(out)
    }

    pub(crate) fn u8(&mut self) -> Result<u8> {
        Ok(self.field(1)?[0])
    }

    pub(crate) fn u24be(&mut self) -> Result<u32> {
        let b = self.field(3)?;
        Ok(((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32)
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        let b = self.field(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub(crate) fn f32(&mut self) -> Result<f32> {
        let b = self.field(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn f64(&mut self) -> Result<f64> {
        let b = self.field(8)?;
        Ok(f64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn bytes8(&mut self) -> Result<[u8; 8]> {
        let b = self.field(8)?;
        let mut out = [0u8; 8];
        out.copy_from_slice(b);
        Ok(out)
    }

    /// count フィールド (4 × 要素数) を読む。
    fn count(&mut self, what: &str) -> Result<usize> {
        let v = self.u8()?;
        if v % 4 != 0 {
            return Err(SaveError::InvalidBlock(format!(
                "{what} count field {v} is not a multiple of 4"
            )));
        }
        Ok((v / 4) as usize)
    }
}

/// spacer フレーミング付きフィールド列のライタ。
/// グローバルデータ payload (`global_data` モジュール) と共有するため
/// crate 内公開とする。
#[derive(Default)]
pub(crate) struct SpacerWriter(Vec<u8>);

impl SpacerWriter {
    pub(crate) fn field(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
        self.0.push(SPACER);
    }

    pub(crate) fn u8(&mut self, v: u8) {
        self.field(&[v]);
    }

    pub(crate) fn u24be(&mut self, v: u32) {
        self.field(&[(v >> 16) as u8, (v >> 8) as u8, v as u8]);
    }

    pub(crate) fn u32(&mut self, v: u32) {
        self.field(&v.to_le_bytes());
    }

    pub(crate) fn f32(&mut self, v: f32) {
        self.field(&v.to_le_bytes());
    }

    fn f64(&mut self, v: f64) {
        self.field(&v.to_le_bytes());
    }

    /// 蓄積したバイト列を取り出す (`global_data` モジュール用)。
    pub(crate) fn into_inner(self) -> Vec<u8> {
        self.0
    }

    /// count フィールド (4 × 要素数) を書く。u8 に収まらない場合は
    /// エラー (実セーブで観測された最大はステージ数 57 件 = 228)。
    fn count(&mut self, n: usize, what: &str) -> Result<()> {
        let v = n
            .checked_mul(4)
            .filter(|v| *v <= u8::MAX as usize)
            .ok_or_else(|| {
                SaveError::InvalidBlock(format!(
                    "{what} count {n} exceeds the u8 count field (4x encoding)"
                ))
            })?;
        self.u8(v as u8);
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// BLOK フレーミング (バッファバージョン 31..=89 の方言)
// ---------------------------------------------------------------------------

/// BLOK ブロックのマジック (`'BLOK'` を LE u32 として読んだ値)。
pub const BLOK_MAGIC: u32 = 0x424C_4F4B;

/// payload を BLOK ブロック列へ厳密に分割する。全体が過不足なく
/// ブロックで埋まらない場合はエラー。
///
/// 注意: BLOK フレーミングは FUN_006daa00 の判定するバッファ
/// バージョン 31..=89 の方言であり、本ビルド (48.21) の実セーブの
/// payload は spacer 文法 (本モジュールの QuestBlock/ScriptBlock) で
/// ある。実セーブの解析にこちらを使ってはならない。
pub fn split_blocks(data: &[u8]) -> Result<Vec<&[u8]>> {
    let mut r = crate::buffer::ByteReader::new(data);
    let mut blocks = Vec::new();
    while !r.is_empty() {
        let magic = r
            .read_u32()
            .map_err(|_| SaveError::InvalidBlock("truncated BLOK header".into()))?;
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

/// BLOK ブロック列を連結する (方言用。split_blocks の doc 参照)。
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

/// バイト列が BLOK マジックで始まるか (ブロック列の目安)。
pub fn starts_with_blok(data: &[u8]) -> bool {
    data.len() >= 4 && LittleEndian::read_u32(&data[..4]) == BLOK_MAGIC
}

// ---------------------------------------------------------------------------
// TESQuest payload (FUN_0055cd10 書き込み / FUN_0055cfa0 読み取り)
// ---------------------------------------------------------------------------

/// クエストステージのログエントリ 1 件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestLogEntry {
    /// ログエントリの第 1 バイト。実セーブではクエスト通しで
    /// 増えていく値 (ログの連番とみられる)。そのまま保持する。
    pub log_byte: u8,
    /// ログエントリの第 2 バイト。0 でない場合に form_id が続く。
    /// そのまま保持する。
    pub flag: u8,
    /// 関連フォーム (クエスト目標など) の formID。flag が 0 の
    /// エントリには存在しない。
    pub form_id: Option<u32>,
}

/// セーブされたクエストステージ 1 件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestStageEntry {
    pub stage_index: u8,
    /// ステージエントリの第 2 バイト (意味は未解明、そのまま保持)。
    pub byte2: u8,
    pub log_entries: Vec<QuestLogEntry>,
}

/// TESQuest の変更 payload。セクションの有無は変更フラグで決まる
/// (順序もこの順):
/// - フラグ `0x0000_0001`: `base_data` (TESForm 基底 FUN_004553f0 の
///   u32。実セーブの QUST では未観測だが原典の書き込み順は先頭)
/// - フラグ `0x0000_0002`: `quest_flags` (フォーム +0x3C のフラグバイト)
/// - フラグ `0x0000_0004`: `float_field` (f32 1 個。意味は未解明、
///   そのまま保持)
/// - フラグ `0x8000_0000`: `stages`
/// - フラグ `0x4000_0000`: `script` (TESScript セクション)
/// - フラグ `0x2000_0000`: `pairs` ((u32, u32) の列。キー側はステージ
///   番号らしい値を取る。意味は未解明、そのまま保持)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestBlock {
    pub base_data: Option<u32>,
    pub quest_flags: Option<u8>,
    pub float_field: Option<f32>,
    pub stages: Option<Vec<QuestStageEntry>>,
    pub script: Option<ScriptBlock>,
    pub pairs: Option<Vec<(u32, u32)>>,
}

impl QuestBlock {
    /// 存在するセクションから変更フラグを導出する。
    pub fn change_flags(&self) -> u32 {
        let mut flags = 0u32;
        if self.base_data.is_some() {
            flags |= 0x1;
        }
        if self.quest_flags.is_some() {
            flags |= 0x2;
        }
        if self.float_field.is_some() {
            flags |= 0x4;
        }
        if self.stages.is_some() {
            flags |= 0x8000_0000;
        }
        if self.script.is_some() {
            flags |= 0x4000_0000;
        }
        if self.pairs.is_some() {
            flags |= 0x2000_0000;
        }
        flags
    }

    /// spacer 文法で書き出す。
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut w = SpacerWriter::default();
        if let Some(v) = self.base_data {
            w.u32(v);
        }
        if let Some(v) = self.quest_flags {
            w.u8(v);
        }
        if let Some(v) = self.float_field {
            w.f32(v);
        }
        if let Some(stages) = &self.stages {
            w.count(stages.len(), "quest stage")?;
            for stage in stages {
                w.u8(stage.stage_index);
                w.u8(stage.byte2);
                w.count(stage.log_entries.len(), "quest stage log")?;
                for log in &stage.log_entries {
                    w.u8(log.log_byte);
                    w.u8(log.flag);
                    if let Some(form_id) = log.form_id {
                        w.u32(form_id);
                    }
                }
            }
        }
        if let Some(script) = &self.script {
            script.encode_into(&mut w)?;
        }
        if let Some(pairs) = &self.pairs {
            w.count(pairs.len(), "quest pair")?;
            for &(a, b) in pairs {
                w.u32(a);
                w.u32(b);
            }
        }
        Ok(w.0)
    }

    /// spacer 文法で読み取る。`change_flags` がセクション構成を決める。
    /// payload 全体が過不足なく消費されない場合はエラー。
    pub fn decode(data: &[u8], change_flags: u32) -> Result<Self> {
        let mut r = SpacerReader::new(data);
        let mut block = QuestBlock::default();
        if change_flags & 0x1 != 0 {
            block.base_data = Some(r.u32()?);
        }
        if change_flags & 0x2 != 0 {
            block.quest_flags = Some(r.u8()?);
        }
        if change_flags & 0x4 != 0 {
            block.float_field = Some(r.f32()?);
        }
        if change_flags & 0x8000_0000 != 0 {
            let count = r.count("quest stage")?;
            let mut stages = Vec::with_capacity(count);
            for _ in 0..count {
                let stage_index = r.u8()?;
                let byte2 = r.u8()?;
                let log_count = r.count("quest stage log")?;
                let mut log_entries = Vec::with_capacity(log_count);
                for _ in 0..log_count {
                    let log_byte = r.u8()?;
                    let flag = r.u8()?;
                    let form_id = if flag != 0 { Some(r.u32()?) } else { None };
                    log_entries.push(QuestLogEntry {
                        log_byte,
                        flag,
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
        if change_flags & 0x4000_0000 != 0 {
            block.script = Some(ScriptBlock::decode_from(&mut r)?);
        }
        if change_flags & 0x2000_0000 != 0 {
            let count = r.count("quest pair")?;
            let mut pairs = Vec::with_capacity(count);
            for _ in 0..count {
                pairs.push((r.u32()?, r.u32()?));
            }
            block.pairs = Some(pairs);
        }
        if !r.is_empty() {
            return Err(SaveError::InvalidBlock(format!(
                "{} unconsumed bytes in quest payload",
                r.remaining()
            )));
        }
        Ok(block)
    }
}

// ---------------------------------------------------------------------------
// TESScript セクション (FUN_00516af0 書き込み / FUN_00516d00 読み取り)
// ---------------------------------------------------------------------------

/// スクリプト変数 1 件の値。参照型変数はセーブ名前空間の formID
/// (24 ビット値) を保持する。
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

/// TESScript の変更セクション。原典は値が 0 でない変数だけを書く。
/// 並び: [count = 4×変数数][変数列][tail 有無バイト][tail?]
/// [予約バイト (実セーブでは常に 0)]。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScriptBlock {
    pub vars: Vec<ScriptVar>,
    /// スクリプト +0x10 の 8 バイト blob (意味は未解明、そのまま保持)。
    pub tail: Option<[u8; 8]>,
}

impl ScriptBlock {
    fn encode_into(&self, w: &mut SpacerWriter) -> Result<()> {
        w.count(self.vars.len(), "script var")?;
        for var in &self.vars {
            match var.value {
                ScriptVarValue::Ref(form_id) => {
                    w.u32(var.id | 0x8000_0000);
                    w.u24be(form_id);
                }
                ScriptVarValue::Float(value) => {
                    w.u32(var.id);
                    w.f64(value);
                }
            }
        }
        match &self.tail {
            Some(tail) => {
                w.u8(1);
                w.field(tail);
            }
            None => w.u8(0),
        }
        // 末尾の予約バイト (実セーブでは常に 0)。
        w.u8(0);
        Ok(())
    }

    fn decode_from(r: &mut SpacerReader) -> Result<Self> {
        let count = r.count("script var")?;
        let mut vars = Vec::with_capacity(count);
        for _ in 0..count {
            let raw_id = r.u32()?;
            if raw_id & 0x8000_0000 != 0 {
                let form_id = r.u24be()?;
                vars.push(ScriptVar {
                    id: raw_id & 0x7FFF_FFFF,
                    value: ScriptVarValue::Ref(form_id),
                });
            } else {
                let value = r.f64()?;
                vars.push(ScriptVar {
                    id: raw_id,
                    value: ScriptVarValue::Float(value),
                });
            }
        }
        let tail = if r.u8()? != 0 {
            Some(r.bytes8()?)
        } else {
            None
        };
        // 末尾の予約バイト (実セーブでは常に 0)。
        let reserved = r.u8()?;
        if reserved != 0 {
            return Err(SaveError::InvalidBlock(format!(
                "script section trailing byte {reserved} (expected 0)"
            )));
        }
        Ok(Self { vars, tail })
    }

    /// spacer 文法で書き出す (セクション単体)。
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut w = SpacerWriter::default();
        self.encode_into(&mut w)?;
        Ok(w.0)
    }

    /// spacer 文法で読み取る (セクション単体、全体を消費すること)。
    pub fn decode(data: &[u8]) -> Result<Self> {
        let mut r = SpacerReader::new(data);
        let block = Self::decode_from(&mut r)?;
        if !r.is_empty() {
            return Err(SaveError::InvalidBlock(format!(
                "{} unconsumed bytes in script section",
                r.remaining()
            )));
        }
        Ok(block)
    }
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
            base_data: None,
            quest_flags: Some(0x03),
            float_field: None,
            stages: Some(vec![
                QuestStageEntry {
                    stage_index: 10,
                    byte2: 0,
                    log_entries: vec![QuestLogEntry {
                        log_byte: 1,
                        flag: 1,
                        form_id: Some(0x0001_2345),
                    }],
                },
                QuestStageEntry {
                    stage_index: 20,
                    byte2: 0,
                    log_entries: vec![],
                },
            ]),
            script: None,
            pairs: None,
        };
        let flags = block.change_flags();
        assert_eq!(flags, 0x8000_0002);
        let bytes = block.encode().unwrap();
        // spacer 文法の実バイト列 (実セーブで実証された並び)。
        let expected: Vec<u8> = vec![
            0x03, 0x7C, // quest flags
            0x08, 0x7C, // stage count field = 4 * 2
            0x0A, 0x7C, 0x00, 0x7C, 0x04, 0x7C, // stage 10 / byte2 / log count = 4 * 1
            0x01, 0x7C, 0x01, 0x7C, 0x45, 0x23, 0x01, 0x00, 0x7C, // log entry
            0x14, 0x7C, 0x00, 0x7C, 0x00, 0x7C, // stage 20 / byte2 / log count = 0
        ];
        assert_eq!(bytes, expected);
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
        let bytes = block.encode().unwrap();
        // count field = 4 * 2、先頭に来る。
        assert_eq!(&bytes[..2], &[0x08, 0x7C]);
        // 参照型変数の値は u24 ビッグエンディアン (00 AB CD)。
        let pos = bytes
            .windows(4)
            .position(|w| w == [0x00, 0xAB, 0xCD, 0x7C])
            .expect("u24be ref value present");
        assert!(pos > 0);
        assert_eq!(ScriptBlock::decode(&bytes).unwrap(), block);
    }
}

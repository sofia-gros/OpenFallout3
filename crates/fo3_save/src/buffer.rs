//! バッファ基盤。
//!
//! 原典には 2 種類のフレーミングがある:
//! - **セクション・バッファ** (`BGSSaveGameBuffer`): 全ての原始書き込みの直後に
//!   spacer バイト `0x7C` (`'|'`) が付く。ファイルへは `[u32 全長][本体]` で
//!   フラッシュされる (FUN_006e15f0 / FUN_006e1590)。読み側は spacer を検証する
//!   (FUN_006e0750 / FUN_006e07a0)。
//! - **素のカーソル**: ファイル全体とフォーム・バッファ (`BGSSaveFormBuffer`)
//!   用。spacer は無い。

use byteorder::{ByteOrder, LittleEndian};

use crate::error::{Result, SaveError};

/// セクション・バッファの spacer バイト。
pub const SPACER: u8 = 0x7C; // '|'

/// spacer フレーミング付き書き込みバッファ (`BGSSaveGameBuffer` 相当)。
#[derive(Debug, Default)]
pub struct SaveBuffer {
    data: Vec<u8>,
}

impl SaveBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// 1 チャンク書き込み (本体 + spacer)。
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
        self.data.push(SPACER);
    }

    pub fn write_u8(&mut self, v: u8) {
        self.write_bytes(&[v]);
    }

    pub fn write_u16(&mut self, v: u16) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_u32(&mut self, v: u32) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_u64(&mut self, v: u64) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_f64(&mut self, v: f64) {
        self.write_bytes(&v.to_le_bytes());
    }

    /// 文字列: `[u16 長さ]['|'][バイト列]['|']` (FUN_006e1850)。
    pub fn write_string(&mut self, s: &[u8]) {
        let len = u16::try_from(s.len()).unwrap_or(u16::MAX);
        self.write_u16(len);
        self.write_bytes(&s[..len as usize]);
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// ファイルへフラッシュする形式 (`[u32 全長][本体]`) で `out` へ追加する。
    pub fn flush_into(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&(self.data.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.data);
    }
}

/// spacer フレーミング付き読み取りバッファ。spacer 不一致はエラー。
#[derive(Debug)]
pub struct LoadBuffer<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> LoadBuffer<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    /// 1 チャンク読み取り (本体 + spacer 検証)。
    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.remaining() < n + 1 {
            return Err(SaveError::UnexpectedEof {
                offset: self.pos,
                needed: n + 1 - self.remaining(),
            });
        }
        let start = self.pos;
        let out = &self.data[start..start + n];
        self.pos += n;
        let spacer = self.data[self.pos];
        if spacer != SPACER {
            return Err(SaveError::InvalidSpacer {
                offset: self.pos,
                found: spacer,
            });
        }
        self.pos += 1;
        Ok(out)
    }

    pub fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    pub fn read_u16(&mut self) -> Result<u16> {
        Ok(LittleEndian::read_u16(self.read_bytes(2)?))
    }

    pub fn read_u32(&mut self) -> Result<u32> {
        Ok(LittleEndian::read_u32(self.read_bytes(4)?))
    }

    pub fn read_u64(&mut self) -> Result<u64> {
        Ok(LittleEndian::read_u64(self.read_bytes(8)?))
    }

    pub fn read_f64(&mut self) -> Result<f64> {
        Ok(LittleEndian::read_f64(self.read_bytes(8)?))
    }

    /// 文字列読み取り。バイト列をそのまま返す (エンコーディングは呼び出し側)。
    pub fn read_string(&mut self) -> Result<Vec<u8>> {
        let len = self.read_u16()? as usize;
        Ok(self.read_bytes(len)?.to_vec())
    }

    /// 末尾まで読み切ったことを確認する。
    pub fn finish(self) -> Result<()> {
        if self.remaining() != 0 {
            return Err(SaveError::SizeMismatch(format!(
                "{} unconsumed bytes in section buffer",
                self.remaining()
            )));
        }
        Ok(())
    }
}

/// spacer の無い素のカーソル (ファイル全体・フォーム payload 用)。
#[derive(Debug)]
pub struct ByteReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> ByteReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    pub fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.remaining() < n {
            return Err(SaveError::UnexpectedEof {
                offset: self.pos,
                needed: n - self.remaining(),
            });
        }
        let out = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }

    pub fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    pub fn read_u16(&mut self) -> Result<u16> {
        Ok(LittleEndian::read_u16(self.read_bytes(2)?))
    }

    pub fn read_u32(&mut self) -> Result<u32> {
        Ok(LittleEndian::read_u32(self.read_bytes(4)?))
    }

    pub fn read_f64(&mut self) -> Result<f64> {
        Ok(LittleEndian::read_f64(self.read_bytes(8)?))
    }

    /// `[u32 全長][本体]` 形式のセクションを読み、spacer 付きバッファとして返す。
    pub fn read_section(&mut self) -> Result<LoadBuffer<'a>> {
        let len = self.read_u32()? as usize;
        let bytes = self.read_bytes(len)?;
        Ok(LoadBuffer::new(bytes))
    }

    /// `[u32 全長][本体]` 形式のセクションを生バイト列として読む。
    pub fn read_section_raw(&mut self) -> Result<&'a [u8]> {
        let len = self.read_u32()? as usize;
        self.read_bytes(len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacer_roundtrip() {
        let mut w = SaveBuffer::new();
        w.write_u32(48);
        w.write_string(b"Player");
        w.write_f64(1.5);
        let mut r = LoadBuffer::new(w.as_slice());
        assert_eq!(r.read_u32().unwrap(), 48);
        assert_eq!(r.read_string().unwrap(), b"Player".to_vec());
        assert_eq!(r.read_f64().unwrap(), 1.5);
        r.finish().unwrap();
    }

    #[test]
    fn spacer_mismatch_is_error() {
        // '|' でない spacer は原典同様にエラーになる。
        let data = [0x30, 0x00, 0x00, 0x00, 0x00];
        let mut r = LoadBuffer::new(&data);
        assert!(matches!(
            r.read_u32(),
            Err(SaveError::InvalidSpacer { .. })
        ));
    }
}

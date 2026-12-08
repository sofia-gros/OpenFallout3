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

/// spacer 不一致時に原典がログへ出すメッセージ。
/// 原典の読み取り関数はこのメッセージを報告するだけで処理を継続し、
/// エラーとしては返さない。
pub const INVALID_SPACER_MESSAGE: &str =
    "SAVELOAD: Invalid spacer hit while loading data from the buffer";

/// 可変長カウントの範囲外の値に対して原典がログへ出すメッセージを
/// 値入りで組み立てる (原典は書式文字列へ値を渡して報告する)。
pub fn tagged_count_overflow_message(value: u32) -> String {
    format!("SAVELOAD: Variable-sized value {value:08X} is too large to be stored.")
}

/// 可変長カウントの符号化バイト列 (spacer を含まない)。
/// 値の範囲で幅が決まる: 0x40 未満 → 1 バイト `(value << 2)`,
/// 0x4000 未満 → 2 バイト `(value << 2) | 1`,
/// 0x40000000 未満 → 4 バイト `(value << 2) | 2`。
/// 範囲外は `None` (原典は報告のみを行い、符号化バイトを書かない)。
fn tagged_count_bytes(value: u32) -> Option<Vec<u8>> {
    if value < 0x40 {
        Some(vec![(value << 2) as u8])
    } else if value < 0x4000 {
        Some((((value << 2) | 1) as u16).to_le_bytes().to_vec())
    } else if value < 0x4000_0000 {
        Some(((value << 2) | 2).to_le_bytes().to_vec())
    } else {
        None
    }
}

/// 参照 ID 読み取りの変換信号: 読み取った 3 バイトのいずれかが非零で
/// 復号値が 0 のとき 1、それ以外は 0。
pub fn ref_id_signal(bytes: [u8; 3], decoded: u32) -> i32 {
    if (bytes[0] != 0 || bytes[1] != 0 || bytes[2] != 0) && decoded == 0 {
        1
    } else {
        0
    }
}

/// 可変長カウントを raw バッファ形式で符号化する (符号化バイト列 + spacer)。
/// 範囲外の値では原典は報告のみを行い、符号化サイズ 0 のまま
/// 先頭位置に spacer だけを書くため、結果は `[SPACER]` になる。
pub fn encode_tagged_count(value: u32) -> Vec<u8> {
    match tagged_count_bytes(value) {
        Some(mut bytes) => {
            bytes.push(SPACER);
            bytes
        }
        None => vec![SPACER],
    }
}

/// 可変長カウントを raw バッファ形式から復号する。
/// 戻り値は `(値, spacer を含む消費バイト数)`。
/// 下位 2 ビットの幅タグが 3 の場合、原典はどのケースにも入らず
/// データ幅 0 のまま、オフセット 0 のバイト (符号化先頭バイト自体) を
/// spacer として照合し、消費 1 バイトで値を変更せずに返る。
/// このためタグ 3 では先頭バイトが spacer そのものでなければならず、
/// 値は 0 (呼び出し側の初期値) として返る。
pub fn decode_tagged_count(bytes: &[u8]) -> Result<(u32, usize)> {
    if bytes.is_empty() {
        return Err(SaveError::UnexpectedEof {
            offset: 0,
            needed: 1,
        });
    }
    let width = match bytes[0] & 3 {
        0 => 1,
        1 => 2,
        2 => 4,
        _ => {
            if bytes[0] != SPACER {
                return Err(SaveError::InvalidSpacer {
                    offset: 0,
                    found: bytes[0],
                });
            }
            return Ok((0, 1));
        }
    };
    if bytes.len() < width + 1 {
        return Err(SaveError::UnexpectedEof {
            offset: 0,
            needed: width + 1 - bytes.len(),
        });
    }
    let mut raw = [0u8; 4];
    raw[..width].copy_from_slice(&bytes[..width]);
    let value = u32::from_le_bytes(raw) >> 2;
    if bytes[width] != SPACER {
        return Err(SaveError::InvalidSpacer {
            offset: width,
            found: bytes[width],
        });
    }
    Ok((value, width + 1))
}

/// spacer フレーミング付き書き込みバッファ (`BGSSaveGameBuffer` 相当)。
#[derive(Debug, Default)]
pub struct SaveBuffer {
    data: Vec<u8>,
    /// 現在位置への追記で増えたレコード数 (原典のレコードカウンタ相当)。
    records: usize,
}

impl SaveBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// 1 チャンク書き込み (本体 + spacer)。
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
        self.data.push(SPACER);
        self.records += 1;
    }

    /// 任意オフセットへの位置指定書き込み (本体 + spacer)。
    /// バッファ末尾を越える場合はゼロで埋めて拡張する。
    /// 書き込み位置が現在の末尾と一致する場合のみレコード数が増える。
    pub fn write_bytes_at(&mut self, offset: usize, bytes: &[u8]) {
        let at_end = offset == self.data.len();
        let end = offset + bytes.len();
        if self.data.len() < end + 1 {
            self.data.resize(end + 1, 0);
        }
        self.data[offset..end].copy_from_slice(bytes);
        self.data[end] = SPACER;
        if at_end {
            self.records += 1;
        }
    }

    /// `offset` 位置に `extra` バイト分の隙間を開ける (後続バイトを後方へずらす)。
    /// 隙間の中身は直後の位置指定書き込みで上書きされる前提でゼロ埋めする。
    pub fn open_gap(&mut self, offset: usize, extra: usize) {
        if self.data.len() + extra > 0 {
            self.data.splice(offset..offset, std::iter::repeat(0).take(extra));
        }
    }

    /// 現在の書き込み位置 (= バッファ末尾オフセット)。
    pub fn position(&self) -> usize {
        self.data.len()
    }

    /// 現在位置への追記で増えたレコード数。
    pub fn record_count(&self) -> usize {
        self.records
    }

    /// 後でカウントを書き戻すためのプレースホルダを現在位置に置く。
    /// プレースホルダ本体は `'#'` (0x23) 1 バイト + spacer で、
    /// 戻り値はそのオフセット (書き戻し位置)。
    pub fn begin_count_placeholder(&mut self) -> usize {
        let offset = self.position();
        self.write_bytes(&[0x23]);
        offset
    }

    /// 可変長カウントを追記する。範囲外の値では何も書かない
    /// (原典は報告のみを行い、書き込みを続行する)。
    pub fn write_tagged_count(&mut self, value: u32) {
        if let Some(bytes) = tagged_count_bytes(value) {
            self.write_bytes(&bytes);
        }
    }

    /// プレースホルダ位置へ可変長カウントを書き戻す。
    /// 1 バイト形式はそのまま上書きし、2 バイト形式は 1 バイト分、
    /// 4 バイト形式は 3 バイト分の隙間を開けてから書き込む。
    /// 範囲外の値では何も書かず、プレースホルダがそのまま残る。
    pub fn write_tagged_count_at(&mut self, value: u32, offset: usize) {
        if value < 0x40 {
            self.write_bytes_at(offset, &[(value << 2) as u8]);
        } else if value < 0x4000 {
            self.open_gap(offset, 1);
            self.write_bytes_at(offset, &(((value << 2) | 1) as u16).to_le_bytes());
        } else if value < 0x4000_0000 {
            self.open_gap(offset, 3);
            self.write_bytes_at(offset, &((value << 2) | 2).to_le_bytes());
        }
    }

    /// 可変長カウントを指定位置へ書き込む (原典の位置付き符号化関数)。
    /// 値の範囲で 1/2/4 バイトの符号化を位置付き書き込み経路へ送る。
    /// 範囲外の値では何も書かず、値を入れたメッセージをログへ
    /// 報告するだけで処理を継続する (エラーは返さない)。
    pub fn write_tagged_count_logged_at(
        &mut self,
        value: u32,
        offset: usize,
        log: &mut Vec<String>,
    ) {
        if value < 0x40 {
            self.write_bytes_at(offset, &[(value << 2) as u8]);
        } else if value < 0x4000 {
            self.write_bytes_at(offset, &(((value << 2) | 1) as u16).to_le_bytes());
        } else if value < 0x4000_0000 {
            self.write_bytes_at(offset, &((value << 2) | 2).to_le_bytes());
        } else {
            log.push(tagged_count_overflow_message(value));
        }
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

    /// 文字列: `[u16 長さ]['|'][バイト列]['|']`。
    /// 長さは u16 への切り捨て (ラップ) で、飽和しない。
    /// ラップした長さが 0 の場合はバイト列を書かない。
    pub fn write_string(&mut self, s: &[u8]) {
        let len = s.len() as u16;
        self.write_u16(len);
        if len != 0 {
            self.write_bytes(&s[..len as usize]);
        }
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

    /// 原典の読み取り経路が共有する 3 バイト読み取り + spacer 照合。
    /// 原典は境界検査をせず、spacer が不一致でもログへ報告するだけで
    /// 位置を 1 つ進めて処理を継続する (エラーを返さない)。
    /// バッファ末尾を越えた読み取りは原典では未定義の領域読みになるため、
    /// ここでは 0 で埋める (末尾内の通常経路の挙動には影響しない)。
    fn read_triplet_logged(&mut self, log: &mut Vec<String>) -> [u8; 3] {
        let mut value = [0u8; 3];
        for (i, slot) in value.iter_mut().enumerate() {
            *slot = self.data.get(self.pos + i).copied().unwrap_or(0);
        }
        self.pos += 3;
        if let Some(&spacer) = self.data.get(self.pos) {
            if spacer != SPACER {
                log.push(INVALID_SPACER_MESSAGE.to_string());
            }
        }
        self.pos += 1;
        value
    }

    /// 参照 ID の読み取り (原典の spacer 付き 3 バイト読み取り関数)。
    /// 3 バイトを読み、spacer を照合 (不一致はログのみ) してから
    /// 復号した参照 ID を返す。失敗として中断することはない。
    pub fn read_ref_id(
        &mut self,
        log: &mut Vec<String>,
        table: &crate::record::RefIdTable<'_>,
    ) -> u32 {
        let bytes = self.read_triplet_logged(log);
        crate::record::decode_ref_id(bytes, table)
    }

    /// 参照 ID の読み取り + 変換信号 (原典の出力付き読み取り関数)。
    /// 復号値を `output` へ書いた後、読み取った 3 バイトのいずれかが
    /// 非零で復号値が 0 なら 1 を、そうでなければ 0 を返す。
    /// 復号にはプラグイン表引きを含む原典の復号関数が対応する。
    /// 表引きで 0 へ写る非零の格納値があり得るため、信号は元の
    /// 3 バイトと復号値の両方から判定する。
    pub fn read_ref_id_flag(
        &mut self,
        output: &mut u32,
        log: &mut Vec<String>,
        table: &crate::record::RefIdTable<'_>,
    ) -> i32 {
        let bytes = self.read_triplet_logged(log);
        let decoded = crate::record::decode_ref_id(bytes, table);
        *output = decoded;
        ref_id_signal(bytes, decoded)
    }

    /// 任意長チャンクの読み取り (原典の spacer 付きブロック読み取り)。
    /// `out` の長さだけコピーし、spacer を照合 (不一致はログのみ)
    /// して位置を進める。戻り値は無く、失敗として中断することはない。
    /// バッファ末尾を越えた分は原典では未定義の領域読みになるため
    /// 0 で埋める。
    pub fn read_into(&mut self, out: &mut [u8], log: &mut Vec<String>) {
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.data.get(self.pos + i).copied().unwrap_or(0);
        }
        self.pos += out.len();
        if let Some(&spacer) = self.data.get(self.pos) {
            if spacer != SPACER {
                log.push(INVALID_SPACER_MESSAGE.to_string());
            }
        }
        self.pos += 1;
    }

    /// 文字列読み取り。バイト列をそのまま返す (エンコーディングは呼び出し側)。
    /// 長さが 0 の場合、原典の読み側は本体チャンクを消費しない
    /// (長さチャンクの spacer の直後で空文字列として返る)。
    /// 書き側が長さ 0 で本体を書かないことと対になる。
    pub fn read_string(&mut self) -> Result<Vec<u8>> {
        let len = self.read_u16()? as usize;
        if len == 0 {
            return Ok(Vec::new());
        }
        Ok(self.read_bytes(len)?.to_vec())
    }

    /// 可変長カウント読み取り。先頭バイトの下位 2 ビットが幅タグで、
    /// 幅 1/2/4 バイトを読み `値 >> 2` を返す (各読み取りは spacer 検証付き)。
    /// 幅タグ 3 は原典ではどのケースにも入らず、何も消費せずに 0 を返す。
    pub fn read_tagged_count(&mut self) -> Result<u32> {
        if self.remaining() == 0 {
            return Err(SaveError::UnexpectedEof {
                offset: self.pos,
                needed: 1,
            });
        }
        let width = match self.data[self.pos] & 3 {
            0 => 1,
            1 => 2,
            2 => 4,
            _ => return Ok(0),
        };
        let raw = self.read_bytes(width)?;
        let mut buf = [0u8; 4];
        buf[..width].copy_from_slice(raw);
        Ok(u32::from_le_bytes(buf) >> 2)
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
    fn tagged_count_roundtrip() {
        for value in [0u32, 0x3F, 0x40, 0x3FFF, 0x4000, 0x3FFF_FFFF] {
            let encoded = encode_tagged_count(value);
            assert_eq!(decode_tagged_count(&encoded).unwrap(), (value, encoded.len()));
            let mut w = SaveBuffer::new();
            w.write_tagged_count(value);
            assert_eq!(w.as_slice(), encoded.as_slice());
            let mut r = LoadBuffer::new(w.as_slice());
            assert_eq!(r.read_tagged_count().unwrap(), value);
            r.finish().unwrap();
        }
    }

    #[test]
    fn tagged_count_overflow_writes_only_spacer() {
        // 範囲外: raw 形式は spacer のみ、追記形式は何も書かない。
        assert_eq!(encode_tagged_count(0x4000_0000), vec![SPACER]);
        let mut w = SaveBuffer::new();
        w.write_tagged_count(0x4000_0000);
        assert!(w.is_empty());
    }

    #[test]
    fn tagged_count_tag3_consumption() {
        // raw 復号: タグ 3 は幅ケースに入らず、先頭バイト自体が spacer 照合の対象になる。
        // 本物のタグ 3 バイト (0x03: 下位 2 ビットが 3) は spacer ではないためエラーになる。
        assert!(matches!(
            decode_tagged_count(&[0x03]),
            Err(SaveError::InvalidSpacer { .. })
        ));
        // SPACER (0x7C) 単独はタグ 3 ではなくタグ 0 (幅 1) で、値の後の spacer が
        // 足りないため UnexpectedEof になる (タグ 3 の Ok 期待は到達不能)。
        assert!(matches!(
            decode_tagged_count(&[SPACER]),
            Err(SaveError::UnexpectedEof { .. })
        ));
        // ストリーム読み: タグ 3 は何も消費せず 0 を返す。
        let data = [0x03, 0x7C];
        let mut r = LoadBuffer::new(&data);
        assert_eq!(r.read_tagged_count().unwrap(), 0);
        assert_eq!(r.remaining(), 2);
    }

    #[test]
    fn string_length_wraps() {
        // 65540 バイト → 長さは 4 にラップし、本体は先頭 4 バイトのみ。
        let s = vec![0x41u8; 65540];
        let mut w = SaveBuffer::new();
        w.write_string(&s);
        let mut r = LoadBuffer::new(w.as_slice());
        assert_eq!(r.read_string().unwrap(), vec![0x41u8; 4]);
        r.finish().unwrap();
        // 空文字列は長さチャンクのみ (本体チャンクは書かない)。
        let mut w = SaveBuffer::new();
        w.write_string(b"");
        assert_eq!(w.as_slice(), &[0, 0, SPACER]);
        // 読み戻し: 長さ 0 では本体チャンクを消費せず空文字列になる。
        let mut r = LoadBuffer::new(w.as_slice());
        assert_eq!(r.read_string().unwrap(), Vec::<u8>::new());
        r.finish().unwrap();
    }

    #[test]
    fn count_backpatch() {
        // 1 バイト形式: プレースホルダをそのまま上書きする。
        let mut w = SaveBuffer::new();
        let at = w.begin_count_placeholder();
        w.write_u8(0xAA);
        w.write_tagged_count_at(5, at);
        assert_eq!(w.as_slice(), &[(5 << 2) as u8, SPACER, 0xAA, SPACER]);
        // 2 バイト形式: 1 バイト分の隙間を開けて書き戻す。
        let mut w = SaveBuffer::new();
        let at = w.begin_count_placeholder();
        w.write_u8(0xAA);
        w.write_tagged_count_at(0x100, at);
        let enc = ((0x100u32 << 2) | 1) as u16;
        assert_eq!(
            w.as_slice(),
            &[enc.to_le_bytes()[0], enc.to_le_bytes()[1], SPACER, 0xAA, SPACER]
        );
        // 4 バイト形式: 3 バイト分の隙間を開けて書き戻す。
        let mut w = SaveBuffer::new();
        let at = w.begin_count_placeholder();
        w.write_u8(0xAA);
        w.write_tagged_count_at(0x4000, at);
        let enc = (0x4000u32 << 2) | 2;
        let mut expect = enc.to_le_bytes().to_vec();
        expect.extend_from_slice(&[SPACER, 0xAA, SPACER]);
        assert_eq!(w.as_slice(), expect.as_slice());
        // 範囲外: プレースホルダが残る。
        let mut w = SaveBuffer::new();
        let at = w.begin_count_placeholder();
        w.write_tagged_count_at(0x4000_0000, at);
        assert_eq!(w.as_slice(), &[0x23, SPACER]);
    }

    #[test]
    fn ref_id_read_decodes_and_consumes_spacer() {
        // 3 バイト + spacer を消費し、表引きで復号した参照 ID を返す。
        // (旧形は表引きなしの恒等写像を期待値にしていたため差し替えた。)
        let table = |v: u32| (v == 0x0002_0304).then_some(0x0102_0304);
        let data = [0x02, 0x03, 0x04, SPACER, 0xAA, SPACER];
        let mut log = Vec::new();
        let mut r = LoadBuffer::new(&data);
        assert_eq!(r.read_ref_id(&mut log, &table), 0x0102_0304);
        assert!(log.is_empty());
        // 後続の読み取りも通常どおり続く。
        assert_eq!(r.read_u8().unwrap(), 0xAA);
    }

    #[test]
    fn ref_id_read_table_miss_is_zero() {
        // 非マーカー値が表引きでミスすれば 0 が返る。
        let data = [0x02, 0x03, 0x04, SPACER];
        let mut log = Vec::new();
        let mut r = LoadBuffer::new(&data);
        assert_eq!(r.read_ref_id(&mut log, &|_| None), 0);
    }

    #[test]
    fn ref_id_read_spacer_mismatch_logs_and_continues() {
        // spacer 不一致はエラーではなくログのみ。値は返り、位置は
        // spacer の分まで進み、後続処理が継続する (Err 返却の旧形と異なる)。
        let data = [0x81, 0x23, 0x45, 0x00, 0xAA, SPACER];
        let mut log = Vec::new();
        let mut r = LoadBuffer::new(&data);
        // マーカー値は表を引かないので空表でも復元される。
        assert_eq!(r.read_ref_id(&mut log, &|_| None), 0xFF01_2345);
        assert_eq!(log, vec![INVALID_SPACER_MESSAGE.to_string()]);
        assert_eq!(r.read_u8().unwrap(), 0xAA);
    }

    #[test]
    fn ref_id_flag_writes_output_before_signal() {
        // 復号値が出力へ書かれる。表引きヒットでは信号は 0。
        // (旧形は表引きなしの恒等写像を期待値にしていたため差し替えた。)
        let table = |v: u32| (v == 0x0002_0304).then_some(0x0102_0304);
        let data = [0x02, 0x03, 0x04, SPACER];
        let mut log = Vec::new();
        let mut r = LoadBuffer::new(&data);
        let mut out = 0xDEAD_BEEFu32;
        assert_eq!(r.read_ref_id_flag(&mut out, &mut log, &table), 0);
        assert_eq!(out, 0x0102_0304);
        // 全零バイト列は復号 0 でも信号は立たない。
        let data = [0x00, 0x00, 0x00, SPACER];
        let mut r = LoadBuffer::new(&data);
        let mut out = 0xDEAD_BEEFu32;
        assert_eq!(r.read_ref_id_flag(&mut out, &mut log, &table), 0);
        assert_eq!(out, 0);
    }

    #[test]
    fn ref_id_flag_table_miss_sets_signal() {
        // 非零バイト列が表引きミスで 0 へ写ると、出力は 0 で信号 1。
        let data = [0x00, 0x00, 0x01, SPACER];
        let mut log = Vec::new();
        let mut r = LoadBuffer::new(&data);
        let mut out = 0xDEAD_BEEFu32;
        assert_eq!(r.read_ref_id_flag(&mut out, &mut log, &|_| None), 1);
        assert_eq!(out, 0);
        // マーカー値は表引き対象外: 復号は非零で信号は立たない。
        let data = [0x81, 0x23, 0x45, SPACER];
        let mut r = LoadBuffer::new(&data);
        let mut out = 0xDEAD_BEEFu32;
        assert_eq!(r.read_ref_id_flag(&mut out, &mut log, &|_| None), 0);
        assert_eq!(out, 0xFF01_2345);
    }

    #[test]
    fn ref_id_signal_truth_table() {
        // 非零バイト列が復号 0 なら 1、それ以外は 0。
        assert_eq!(ref_id_signal([0, 0, 1], 0), 1);
        assert_eq!(ref_id_signal([1, 0, 0], 0), 1);
        assert_eq!(ref_id_signal([0, 0, 0], 0), 0);
        assert_eq!(ref_id_signal([0, 0, 1], 5), 0);
    }

    #[test]
    fn read_into_copies_and_continues_on_spacer_mismatch() {
        // ブロック読み取り: コピー後に spacer 不一致をログするだけで、
        // 位置は spacer の分まで進み後続が読める。
        let data = [0x10, 0x20, 0x30, 0x00, 0xAA, SPACER];
        let mut log = Vec::new();
        let mut r = LoadBuffer::new(&data);
        let mut out = [0u8; 3];
        r.read_into(&mut out, &mut log);
        assert_eq!(out, [0x10, 0x20, 0x30]);
        assert_eq!(log, vec![INVALID_SPACER_MESSAGE.to_string()]);
        assert_eq!(r.read_u8().unwrap(), 0xAA);
        // spacer 一致時はログなし。
        let data = [0x10, 0x20, SPACER];
        let mut log = Vec::new();
        let mut r = LoadBuffer::new(&data);
        let mut out = [0u8; 2];
        r.read_into(&mut out, &mut log);
        assert_eq!(out, [0x10, 0x20]);
        assert!(log.is_empty());
    }

    #[test]
    fn tagged_count_logged_at_writes_positioned_with_spacer() {
        // 1 バイト形式を指定位置へ (本体 + spacer)。
        let mut w = SaveBuffer::new();
        let mut log = Vec::new();
        w.write_tagged_count_logged_at(5, 0, &mut log);
        assert_eq!(w.as_slice(), &[(5 << 2) as u8, SPACER]);
        assert!(log.is_empty());
        // 2 バイト形式。
        let mut w = SaveBuffer::new();
        w.write_tagged_count_logged_at(0x100, 0, &mut log);
        let enc = ((0x100u32 << 2) | 1) as u16;
        let mut expect = enc.to_le_bytes().to_vec();
        expect.push(SPACER);
        assert_eq!(w.as_slice(), expect.as_slice());
        // 4 バイト形式。
        let mut w = SaveBuffer::new();
        w.write_tagged_count_logged_at(0x4000, 0, &mut log);
        let enc = (0x4000u32 << 2) | 2;
        let mut expect = enc.to_le_bytes().to_vec();
        expect.push(SPACER);
        assert_eq!(w.as_slice(), expect.as_slice());
    }

    #[test]
    fn tagged_count_logged_at_overflow_logs_and_continues() {
        // 範囲外: 何も書かず、値入りのメッセージをログするだけ。
        // その後の書き込みは通常どおり行える (Err 返却の旧形と異なる)。
        let mut w = SaveBuffer::new();
        let mut log = Vec::new();
        w.write_tagged_count_logged_at(0x4000_0000, 0, &mut log);
        assert!(w.is_empty());
        assert_eq!(
            log,
            vec!["SAVELOAD: Variable-sized value 40000000 is too large to be stored.".to_string()]
        );
        w.write_tagged_count_logged_at(5, 0, &mut log);
        assert_eq!(w.as_slice(), &[(5 << 2) as u8, SPACER]);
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

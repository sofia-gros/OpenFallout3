//! # 文字列パレットの読み取り・生成・書き出し
//!
//! バイナリ入力から指定バイト数を読み取る処理、パレットオブジェクトの
//! 生成、ストリームへの書き出しを扱う。読み取り回数と位置の進め方は
//! 原典本体の処理手順に合わせる（読み取りは1回だけ行い、その戻り値で
//! 入力位置を進める）。

/// バイナリ入力のシーム。原典の関数ポインタ読み取りに対応する。
pub trait BinaryInput {
    /// `buffer` へ最大で要素サイズ×個数分のバイトを読み取り、読み取った
    /// バイト数を返す。`element_size` は呼び出し側で 1 に設定される。
    fn read(&mut self, buffer: &mut [u8], element_size: &mut u32, count: u32) -> i32;
}

/// 入力位置を持つ読み取り元。
pub struct InputSource<'a> {
    /// 現在の読み取り位置（バイト数）。
    pub position: i32,
    /// 実際の読み取りを行う入力。
    pub input: &'a mut dyn BinaryInput,
}

/// ストリーム経由でバッファへ読み取る。
///
/// 要素サイズを 1 に設定し、読み取りを1回だけ行って、その戻り値ぶん
/// だけ入力位置を進める。
pub fn read_from_stream(source: &mut InputSource, buffer: &mut [u8], num_elements: u32) {
    let mut size: u32 = 1;
    let read_count = source.input.read(buffer, &mut size, num_elements);
    source.position += read_count;
}

/// 文字列パレットのデータ保持オブジェクト。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StringPaletteData {
    /// パレット本体のバイト列。
    pub data: Vec<u8>,
}

/// 文字列パレットオブジェクトを新規生成する。
pub fn create_string_palette() -> StringPaletteData {
    StringPaletteData::default()
}

/// ストリーム書き出しのシーム。原典の値シリアライズに対応する。
pub trait StreamSerializer {
    /// 基底オブジェクトのリンク処理を行う。
    fn link_object(&mut self);
    /// 符号なし32ビット値を書き出す。
    fn serialize_u32(&mut self, value: u32);
    /// バイト列を書き出す。
    fn serialize_bytes(&mut self, data: &[u8]);
}

/// 書き出し対象の文字列パレット。
#[derive(Clone, Debug, Default)]
pub struct StringPalette {
    /// パレット本体のバイト列。
    pub data: Vec<u8>,
}

impl StringPalette {
    /// 現在のサイズ（バイト数）。
    pub fn size(&self) -> u32 {
        self.data.len() as u32
    }

    /// ストリームへ書き出す。
    ///
    /// 基底のリンク処理の後、サイズを書き出し、サイズが 0 より大きい
    /// 場合のみ本体バイト列を書き出し、最後にもう一度サイズを書き出す。
    pub fn write_to_stream(&self, stream: &mut dyn StreamSerializer) {
        stream.link_object();
        let ui_size = self.size();
        stream.serialize_u32(ui_size);
        if ui_size > 0 {
            stream.serialize_bytes(&self.data);
        }
        stream.serialize_u32(ui_size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct CountingInput {
        calls: usize,
        fill: u8,
    }

    impl BinaryInput for CountingInput {
        fn read(&mut self, buffer: &mut [u8], element_size: &mut u32, count: u32) -> i32 {
            self.calls += 1;
            assert_eq!(*element_size, 1);
            let n = (count as usize).min(buffer.len());
            for slot in buffer.iter_mut().take(n) {
                *slot = self.fill;
            }
            n as i32
        }
    }

    #[test]
    fn read_happens_exactly_once_and_advances_position() {
        let mut input = CountingInput { calls: 0, fill: 7 };
        let mut source = InputSource { position: 10, input: &mut input };
        let mut buffer = [0u8; 4];
        read_from_stream(&mut source, &mut buffer, 4);
        assert_eq!(source.position, 14);
        assert_eq!(buffer, [7, 7, 7, 7]);
        drop(source);
        assert_eq!(input.calls, 1);
    }

    #[derive(Default)]
    struct RecordingSerializer {
        linked: bool,
        u32s: Vec<u32>,
        bytes: Vec<u8>,
    }

    impl StreamSerializer for RecordingSerializer {
        fn link_object(&mut self) {
            self.linked = true;
        }
        fn serialize_u32(&mut self, value: u32) {
            self.u32s.push(value);
        }
        fn serialize_bytes(&mut self, data: &[u8]) {
            self.bytes.extend_from_slice(data);
        }
    }

    #[test]
    fn write_to_stream_wraps_data_with_size() {
        let palette = StringPalette { data: vec![1, 2, 3] };
        let mut ser = RecordingSerializer::default();
        palette.write_to_stream(&mut ser);
        assert!(ser.linked);
        assert_eq!(ser.u32s, vec![3, 3]);
        assert_eq!(ser.bytes, vec![1, 2, 3]);
    }

    #[test]
    fn write_to_stream_empty_skips_bytes() {
        let palette = StringPalette::default();
        let mut ser = RecordingSerializer::default();
        palette.write_to_stream(&mut ser);
        assert_eq!(ser.u32s, vec![0, 0]);
        assert!(ser.bytes.is_empty());
    }

    #[test]
    fn create_makes_empty_palette() {
        assert!(create_string_palette().data.is_empty());
    }
}

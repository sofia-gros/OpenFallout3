//! 画像変換子の大域保持、ファイル読み込み、ピクセル形式変換。
//!
//! 共有変換子は参照カウント付きの大域スロットに保持され、
//! ファイル読み込みは拡張子でローダを判定してから行われる。

pub use crate::b039_image_convert::{convert_pixel_data, PixelConvertResult, PixelDataState};
/// ピクセル形式。各チャンネルのマスク・シフト・ビット数を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelFormat {
    /// チャンネルごとのマスク
    pub masks: [u32; 4],
    /// チャンネルごとのシフト量
    pub shifts: [u8; 4],
    /// チャンネルごとのビット数
    pub bits: [u8; 4],
}

/// ピクセル形式の等価比較。原典は形式演算の等価演算へそのまま委譲するため、
/// ここでも比較シームへ委譲する。
pub fn pixel_formats_equal(
    a: &PixelFormat,
    b: &PixelFormat,
    ops_equal: &dyn Fn(&PixelFormat, &PixelFormat) -> bool,
) -> bool {
    ops_equal(a, b)
}

/// 変換可否の判定。2 つの仮想スロットのどちらかが真なら真。
pub fn can_convert(
    slot_first: &dyn Fn(&PixelFormat) -> bool,
    slot_second: &dyn Fn(&PixelFormat) -> bool,
    src_format: &PixelFormat,
) -> bool {
    slot_first(src_format) || slot_second(src_format)
}

/// 16 ビットピクセル列の形式変換。
///
/// 各ピクセルについて、チャンネルを (マスク & 値) >> シフト で取り出し、
/// ビット数差の切り捨てシフト対（<< 送信元ビット数 >> 送信先ビット数、
/// 符号なしバイトへ切り捨て）で縮め、送信先位置へシフトしてマスクし、
/// チャンネル順 1|0|2|3 で OR 合成する。
pub fn convert_pixels_16(
    width: u32,
    height: u32,
    dst: &mut [u8],
    dst_format: &PixelFormat,
    src: &[u8],
    src_format: &PixelFormat,
) {
    fn channel(p: u16, s: &PixelFormat, d: &PixelFormat, c: usize) -> u16 {
        let extracted = (p as u32 & s.masks[c]) >> s.shifts[c];
        let scaled = ((extracted << s.bits[c]) >> d.bits[c]) as u8;
        ((scaled as u16) << d.shifts[c]) & (d.masks[c] as u16)
    }
    let total = (width * height) as usize;
    for i in 0..total {
        let p = u16::from_le_bytes([src[i * 2], src[i * 2 + 1]]);
        let value = channel(p, src_format, dst_format, 1)
            | channel(p, src_format, dst_format, 0)
            | channel(p, src_format, dst_format, 2)
            | channel(p, src_format, dst_format, 3);
        dst[i * 2..i * 2 + 2].copy_from_slice(&value.to_le_bytes());
    }
}

/// 大域スロット。参照カウントは所有権シームとして数値で表す。
#[derive(Default)]
pub struct GlobalConverterSlot {
    /// 現在の変換子トークン（なし = 未設定）
    pub current: Option<u32>,
    /// 参照カウント
    pub ref_count: u32,
}

impl GlobalConverterSlot {
    /// 変換子を差し替える。同じものなら何もしない。
    /// 違う場合は旧変換子を手放してから差し替え、新変換子を取得する。
    pub fn assign(&mut self, converter: Option<u32>) {
        if self.current != converter {
            if self.current.is_some() {
                self.ref_count = self.ref_count.saturating_sub(1);
            }
            self.current = converter;
            if converter.is_some() {
                self.ref_count += 1;
            }
        }
    }
}

/// 画像変換子の大域保持（割当て用と生成用の 2 スロット）。
#[derive(Default)]
pub struct ImageConverterGlobals {
    /// 割当てで設定される共有変換子
    pub assigned: GlobalConverterSlot,
    /// 生成で設定される共有変換子
    pub created: GlobalConverterSlot,
    /// 次に払い出す変換子トークン
    pub next_token: u32,
}

/// 共有画像変換子を割り当てる。
pub fn assign_image_converter(globals: &mut ImageConverterGlobals, converter: Option<u32>) {
    globals.assigned.assign(converter);
}

/// 共有画像変換子を新規生成して生成用スロットへ入れる。
/// 生成される変換子の内部初期化はシームとして省略する。
pub fn create_image_converter(globals: &mut ImageConverterGlobals) {
    globals.next_token += 1;
    let token = globals.next_token;
    globals.created.assign(Some(token));
}

/// パスの拡張子を取り出す（最後のドットの後ろ、なければ空）。
pub fn path_extension(path: &str) -> &str {
    match path.rfind('.') {
        Some(pos) => &path[pos + 1..],
        None => "",
    }
}

/// パスのディレクトリ部分（最後の区切りまで、なければ空）。
fn path_directory(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(pos) => &path[..pos + 1],
        None => "",
    }
}

/// 拡張子を差し替えたパスを作る。
fn replace_extension(path: &str, ext: &str) -> String {
    let dir = path_directory(path);
    let tail = &path[dir.len()..];
    let stem = match tail.rfind('.') {
        Some(pos) => &tail[..pos],
        None => tail,
    };
    format!("{}{}.{}", dir, stem, ext)
}

/// 拡張子上書きを適用したパスを返す。
///
/// 0x104 バイトのバッファへ、大域の拡張子上書きがあれば
/// 拡張子を差し替えたパスを、なければパスをそのまま複写する。
pub fn get_path_with_extension(path: &str, extension_override: Option<&str>) -> String {
    let result = match extension_override {
        Some(ext) => replace_extension(path, ext),
        None => path.to_string(),
    };
    result.chars().take(0x103).collect()
}

/// 送信先ファイル名を割り当てる。
///
/// 拡張子上書きがあれば、送信元のディレクトリに上書き文字列を
/// テールとして付けたパスを構築する。なければ送信元をそのまま使う。
/// 固定文字列の参照カウントは所有権シームとして省略する。
pub fn assign_dest_filename(
    source: &str,
    _current_dest: &str,
    extension_override: Option<&str>,
) -> String {
    match extension_override {
        Some(ext) => {
            let dir = path_directory(source);
            let mut buf = String::with_capacity(0x104);
            buf.push_str(dir);
            buf.push_str(ext);
            buf.chars().take(0x103).collect()
        }
        None => source.to_string(),
    }
}

/// ファイルハンドルの状態（読み込みシーム用）。
#[derive(Default)]
pub struct ImageFileHandle {
    /// 有効なファイルか（間接参照の成否）
    pub valid: bool,
}

/// ファイル読み込み。
///
/// パスを構築し（恒等シーム）、ローダの読み込み可否で門前判定し、
/// 読み取り専用・バッファ 0x8000 で開く。引数はローダへ (p4, p5, p2, p3, p6) の順。
/// ファイルハンドルは成否によらず最後に削除シームへ渡される。
#[allow(clippy::too_many_arguments)]
pub fn load_image_file(
    path: &str,
    args: [u32; 5],
    can_load: &dyn Fn(&str) -> bool,
    open_file: &mut dyn FnMut(&str, u32) -> Option<ImageFileHandle>,
    loader_load: &mut dyn FnMut(&mut ImageFileHandle, [u32; 5]) -> bool,
    close_file: &mut dyn FnMut(ImageFileHandle),
) -> bool {
    if !can_load(path) {
        return false;
    }
    let mut file = match open_file(path, 0x8000) {
        Some(f) => f,
        None => return false,
    };
    if file.valid {
        // 入力 (p2, p3, p4, p5, p6) に対しローダへは (p4, p5, p2, p3, p6) の順
        let order = [args[2], args[3], args[0], args[1], args[4]];
        if loader_load(&mut file, order) {
            close_file(file);
            return true;
        }
        close_file(file);
        return false;
    }
    close_file(file);
    false
}

/// 入力ファイルの状態（画像読み込みシーム用）。
#[derive(Default)]
pub struct InputFileHandle {
    /// 有効なファイルか
    pub valid: bool,
}

/// 画像の読み込み。
///
/// パスの拡張子でローダの対応を判定し、対応していれば入力ファイル
/// （与えられなければバッファ 32768 で開く）から読む。対応していなければ
/// 与えられた入力ファイルだけを削除する。戻り値は結果トークン（なし = 失敗）。
pub fn load_image(
    path: &str,
    destination: Option<u32>,
    provided_input: Option<InputFileHandle>,
    loader_supports: &dyn Fn(&str) -> bool,
    open_input: &mut dyn FnMut(&str, u32) -> Option<InputFileHandle>,
    loader_read: &mut dyn FnMut(&mut InputFileHandle, Option<u32>) -> Option<u32>,
    close_input: &mut dyn FnMut(InputFileHandle),
) -> Option<u32> {
    let ext = path_extension(path);
    if loader_supports(ext) {
        let mut input = match provided_input {
            Some(f) => Some(f),
            None => open_input(path, 32768),
        };
        match input.as_mut() {
            Some(f) if f.valid => {}
            _ => {
                if let Some(f) = input {
                    close_input(f);
                }
                return None;
            }
        }
        let mut input = input.unwrap();
        let result = loader_read(&mut input, destination);
        close_input(input);
        if result.is_some() {
            return result;
        }
        return None;
    }
    if let Some(f) = provided_input {
        close_input(f);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb565() -> PixelFormat {
        PixelFormat {
            masks: [0xf800, 0x07e0, 0x001f, 0],
            shifts: [11, 5, 0, 0],
            bits: [5, 6, 5, 0],
        }
    }

    fn rgb444() -> PixelFormat {
        PixelFormat {
            masks: [0x0f00, 0x00f0, 0x000f, 0],
            shifts: [8, 4, 0, 0],
            bits: [4, 4, 4, 0],
        }
    }

    #[test]
    fn convert_565_to_444_truncates() {
        // 純赤 0xf800 → チャンネル0: (0xf800>>11)=31, <<5>>4 = 62 → u8 62, <<8 = 0x3e00, &0x0f00 = 0x0e00
        let src = 0xf800u16.to_le_bytes();
        let mut dst = [0u8; 2];
        convert_pixels_16(1, 1, &mut dst, &rgb444(), &src, &rgb565());
        assert_eq!(u16::from_le_bytes(dst), 0x0e00);
    }

    #[test]
    fn can_convert_is_or_of_slots() {
        let fmt = rgb565();
        assert!(can_convert(&|_| false, &|_| true, &fmt));
        assert!(!can_convert(&|_| false, &|_| false, &fmt));
    }

    #[test]
    fn path_with_extension_override() {
        assert_eq!(
            get_path_with_extension("a/b/tex.dds", Some("tga")),
            "a/b/tex.tga"
        );
        assert_eq!(get_path_with_extension("a/b/tex.dds", None), "a/b/tex.dds");
        assert_eq!(path_extension("x/y.dds"), "dds");
    }

    #[test]
    fn dest_filename_override_uses_directory_plus_tail() {
        assert_eq!(
            assign_dest_filename("a/b/tex.dds", "old", Some("tga")),
            "a/b/tga"
        );
        assert_eq!(assign_dest_filename("a/b/tex.dds", "old", None), "a/b/tex.dds");
    }

    #[test]
    fn global_slot_assign_swaps() {
        let mut globals = ImageConverterGlobals::default();
        assign_image_converter(&mut globals, Some(3));
        assert_eq!(globals.assigned.ref_count, 1);
        assign_image_converter(&mut globals, Some(3));
        assert_eq!(globals.assigned.ref_count, 1);
        assign_image_converter(&mut globals, Some(4));
        assert_eq!(globals.assigned.current, Some(4));
        create_image_converter(&mut globals);
        assert!(globals.created.current.is_some());
    }

    #[test]
    fn load_image_gates_on_extension() {
        let mut open = |_: &str, _: u32| -> Option<InputFileHandle> {
            Some(InputFileHandle { valid: true })
        };
        let mut read = |_: &mut InputFileHandle, _: Option<u32>| Some(9);
        let mut close = |_: InputFileHandle| {};
        let result = load_image("a.dds", None, None, &|ext| ext == "dds", &mut open, &mut read, &mut close);
        assert_eq!(result, Some(9));
        let result = load_image("a.png", None, None, &|ext| ext == "dds", &mut open, &mut read, &mut close);
        assert_eq!(result, None);
    }

    #[test]
    fn load_file_permuted_args_and_delete() {
        let mut seen: Vec<u32> = Vec::new();
        let mut open = |_: &str, buf: u32| -> Option<ImageFileHandle> {
            assert_eq!(buf, 0x8000);
            Some(ImageFileHandle { valid: true })
        };
        let mut load = |_: &mut ImageFileHandle, order: [u32; 5]| {
            seen = order.to_vec();
            true
        };
        let mut closed = false;
        let mut close = |_: ImageFileHandle| closed = true;
        let ok = load_image_file("a.dds", [2, 3, 4, 5, 6], &|_| true, &mut open, &mut load, &mut close);
        assert!(closed);
        assert!(ok);
        // (p2,p3,p4,p5,p6) = (2,3,4,5,6) → ローダへは (p4,p5,p2,p3,p6) = (4,5,2,3,6)
        assert_eq!(seen, vec![4, 5, 2, 3, 6]);
    }

    #[test]
    fn convert_pixel_data_mismatch_and_reuse() {
        let fmt = rgb565();
        let mut src = PixelDataState {
            id: 1,
            format: fmt,
            widths: vec![2],
            heights: vec![2],
            offsets: vec![0, 4],
            pixels: vec![1, 2, 3, 4],
            mipmap_levels: 1,
            palette: Some(vec![7]),
        };
        let other = rgb444();
        match convert_pixel_data(&src, &other, None, &|a, b| a == b) {
            PixelConvertResult::Mismatch => {}
            _ => panic!("不一致のはず"),
        }
        let mut dest = src.clone();
        dest.id = 2;
        dest.pixels = vec![0; 4];
        dest.palette = None;
        src.pixels = vec![9, 8, 7, 6];
        match convert_pixel_data(&src, &fmt, Some(&mut dest), &|a, b| a == b) {
            PixelConvertResult::ReusedDest => {}
            _ => panic!("再利用のはず"),
        }
        assert_eq!(dest.pixels, vec![9, 8, 7, 6]);
        assert_eq!(dest.palette, Some(vec![7]));
    }
}

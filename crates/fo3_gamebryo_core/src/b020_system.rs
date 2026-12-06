//! B020: ファイルストリームとメモリストリームの下書き。
//!
//! ファイル実体やメモリ確保はシームとして受け取り、バッファ位置・
//! 容量・フラグの計算順序をトレース通りに写す。

// ---------------------------------------------------------------------------
// ファイルストリーム
// ---------------------------------------------------------------------------

/// 読み取り専用モードの値。
pub const FILE_MODE_READ: u32 = 0;
/// 書き込みモードの値。
pub const FILE_MODE_WRITE: u32 = 1;

/// ファイルストリームの状態。
#[derive(Debug, Clone, PartialEq)]
pub struct FileStreamState {
    /// 総ファイルサイズ。
    pub total_file_size: u32,
    /// モード（0=読み取り、1=書き込み、それ以外=追加）。
    pub mode: u32,
    /// 開かれたファイルの識別トークン。
    pub file: Option<u32>,
    /// 正常フラグ。
    pub good: bool,
    /// バッファ確保サイズ。
    pub buffer_alloc_size: u32,
    /// バッファ内読み取り済みサイズ。
    pub buffer_read_size: u32,
    /// バッファ内位置。
    pub pos: u32,
    /// バッファの識別トークン。
    pub buffer: Option<u32>,
    /// ストリームフラグ（現在位置の追跡値）。
    pub stream_flags: u32,
}

/// モードから開く際のモード文字列を求める。
///
/// 0 なら読み取り用、1 なら書き込み用、それ以外は追加用の文字列。
/// 具体的な文字列はプラットフォーム層の定数であり、ここでは
/// 種別を表す列挙で返す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenModeKind {
    /// 読み取りバイナリ。
    ReadBinary,
    /// 書き込みバイナリ。
    WriteBinary,
    /// 追加バイナリ。
    AppendBinary,
}

/// モード値から開く種別を選ぶ。
pub fn open_mode_for(mode: u32) -> OpenModeKind {
    match mode {
        0 => OpenModeKind::ReadBinary,
        1 => OpenModeKind::WriteBinary,
        _ => OpenModeKind::AppendBinary,
    }
}

/// ファイルストリームの構築。
///
/// 基底構築シームの後、総サイズ 0、モード設定、開く種別の選択、
/// ファイルオープンシーム（成功かつ識別子ありで開成功）、正常
/// フラグ設定、バッファ確保サイズ・読み取りサイズ・位置の初期化、
/// 開成功かつバッファサイズ正ならバッファ確保シーム、の順に進む。
pub fn file_stream_new(
    name: &str,
    mode: u32,
    buf_size: u32,
    base_construct: &dyn Fn(),
    open_file: &dyn Fn(&str, OpenModeKind) -> Option<u32>,
    allocate_buffer: &dyn Fn(u32) -> Option<u32>,
) -> FileStreamState {
    base_construct();
    let open_mode = open_mode_for(mode);
    let file = open_file(name, open_mode);
    let opened = file.is_some();
    let buffer = if opened && buf_size > 0 { allocate_buffer(buf_size) } else { None };
    FileStreamState {
        total_file_size: 0,
        mode,
        file,
        good: opened,
        buffer_alloc_size: buf_size,
        buffer_read_size: 0,
        pos: 0,
        buffer,
        stream_flags: 0,
    }
}

/// バッファのフラッシュ。
///
/// 読み取りモードなら読み取り済みサイズを 0 へ戻すだけ。そうでなく
/// 位置が正なら書き出しシームでバッファ内容を書き、書き出し量が
/// 位置と一致しなければ正常フラグを落として偽を返す。
/// 最後に位置を 0 へ戻して真を返す。
pub fn file_stream_flush(
    state: &mut FileStreamState,
    write_bytes: &dyn Fn(u32, u32, u32) -> u32,
) -> bool {
    if state.mode == FILE_MODE_READ {
        state.buffer_read_size = 0;
    } else if state.pos > 0 {
        let buffer = state.buffer.unwrap_or(0);
        let file = state.file.unwrap_or(0);
        if write_bytes(buffer, state.pos, file) != state.pos {
            state.good = false;
            return false;
        }
    }
    state.pos = 0;
    true
}

/// ファイル実体の操作シーム。
pub trait FileOps {
    /// 現在位置を返す（失敗時は負値）。
    fn tell(&mut self) -> i64;
    /// 位置を移す（基準: 0=先頭、1=現在、2=末尾）。
    fn seek(&mut self, offset: i64, whence: i32) -> i32;
}

/// ファイルサイズの取得。
///
/// 現在位置を記録し、負値なら 0 を返す。末尾へ移動して長さを読み、
/// 元位置へ戻し、長さが負値なら 0、そうでなければ長さを返す。
pub fn get_file_size(ops: &mut dyn FileOps) -> i64 {
    let cur = ops.tell();
    if cur < 0 {
        return 0;
    }
    ops.seek(0, 2);
    let len = ops.tell();
    ops.seek(cur, 0);
    if len < 0 {
        0
    } else {
        len
    }
}

/// ストリームのシーク。
///
/// 正常でなければ何もしない。基準が現在位置（1）で、新位置が
/// バッファ範囲内ならフラグと位置だけを進めて戻る。読み取り
/// モードではオフセットへバッファ未読分を補正する。範囲外なら
/// フラッシュし、ファイルシークシームの成否を正常フラグへ入れ、
/// 成功時は総サイズとフラグをファイル位置で更新する。
pub fn file_stream_seek(
    state: &mut FileStreamState,
    offset: u32,
    whence: u32,
    write_bytes: &dyn Fn(u32, u32, u32) -> u32,
    ops: &mut dyn FileOps,
) {
    if !state.good {
        return;
    }
    let mut offset = offset;
    if whence == 1 {
        let new_pos = state.pos.wrapping_add(offset);
        if (new_pos as i32) >= 0 && (new_pos as i32) < state.buffer_read_size as i32 {
            state.stream_flags = state.stream_flags.wrapping_add(offset);
            state.pos = new_pos;
            return;
        }
        if state.mode == FILE_MODE_READ {
            offset = offset.wrapping_add(state.pos.wrapping_sub(state.buffer_read_size));
        }
    }
    file_stream_flush(state, write_bytes);
    state.good = ops.seek(offset as i64, whence as i32) == 0;
    if state.good {
        state.total_file_size = ops.tell() as u32;
        state.stream_flags = state.total_file_size;
    }
}

/// 1 行の読み取り。
///
/// 最大バイト数−1 まで 1 バイトずつ読み取りシームで読む。読めた
/// バイト数を累積し、1 バイト読めなかった場合か改行文字で止まる。
/// キャリッジリターンは出力へ入れない。最後に終端 0 を置き、
/// 累積バイト数を返す。
pub fn read_line(
    out: &mut [u8],
    max_bytes: u32,
    read_byte: &mut dyn FnMut() -> (u32, u8),
) -> u32 {
    let mut bytes_read = 0u32;
    let mut i = 0usize;
    while (i as u32) + 1 < max_bytes {
        let (read_count, c) = read_byte();
        bytes_read += read_count;
        if read_count != 1 || c == b'\n' {
            break;
        }
        if c != b'\r' {
            out[i] = c;
            i += 1;
        }
    }
    out[i] = 0;
    bytes_read
}

// ---------------------------------------------------------------------------
// メモリストリーム
// ---------------------------------------------------------------------------

/// メモリストリームの状態。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemStream {
    /// バッファ実体。長さが確保容量を兼ねる。
    pub buffer: Vec<u8>,
    /// 書き込み位置（オフセット 0x14）。
    pub pos: u32,
    /// 有効データ長（オフセット 0x18）。
    pub length: u32,
    /// 読み取り専用フラグ（オフセット 0x20）。
    pub read_only: bool,
    /// バイト交換読み取りかどうか。
    pub swap_read: bool,
    /// バイト交換書き込みかどうか。
    pub swap_write: bool,
}

impl MemStream {
    /// 容量（バッファ長）。
    pub fn capacity(&self) -> u32 {
        self.buffer.len() as u32
    }
}

/// 相対シーク。
///
/// 現在位置へ引数を加えた値が 0 以上かつ容量未満なら、位置
/// フィールド（0x14 と 0x04 の双方としてモデル化する単一の位置）
/// をその値へ更新する。範囲外なら何もしない。
pub fn mem_stream_seek_relative(stream: &mut MemStream, num_bytes: i32) {
    let value = stream.pos as i32 + num_bytes;
    if value >= 0 && value < stream.capacity() as i32 {
        stream.pos = value as u32;
    }
}

/// メモリストリームへの書き込み。
///
/// 読み取り専用なら 0 を返す。空き容量が不足すれば容量を拡張する:
/// 必要量が旧容量＋空き以下なら旧容量の 2 倍、そうでなければ
/// 有効データ長＋必要量まで広げ、旧バッファの有効データ長分を
/// 新バッファへ移す。その後データを現在位置へ複写し、位置を進め、
/// 有効データ長を必要に応じて伸ばして、書き込み量を返す。
pub fn mem_stream_write(stream: &mut MemStream, data: &[u8]) -> u32 {
    if stream.read_only {
        return 0;
    }
    let num_bytes = data.len() as u32;
    let free_space = stream.capacity() - stream.pos;
    if num_bytes > free_space {
        let old_end = stream.capacity();
        let new_size = if num_bytes <= old_end + free_space {
            old_end * 2
        } else {
            (old_end - free_space) + num_bytes
        };
        let mut new_buffer = vec![0u8; new_size as usize];
        let copy_len = stream.length as usize;
        new_buffer[..copy_len].copy_from_slice(&stream.buffer[..copy_len]);
        stream.buffer = new_buffer;
    }
    let start = stream.pos as usize;
    stream.buffer[start..start + data.len()].copy_from_slice(data);
    stream.pos += num_bytes;
    if stream.pos > stream.length {
        stream.length = stream.pos;
    }
    num_bytes
}

/// メモリストリームからの読み取り。
///
/// 残量（有効データ長 − 位置）へ要求量を丸め、複写して位置を
/// 進め、実際に複写した量を返す。
pub fn mem_stream_read(stream: &mut MemStream, dest: &mut [u8], count: u32) -> u32 {
    let available = stream.length - stream.pos;
    let count = count.min(available);
    let start = stream.pos as usize;
    dest[..count as usize].copy_from_slice(&stream.buffer[start..start + count as usize]);
    stream.pos += count;
    count
}

/// バイト交換付き読み取り。
///
/// 要求量が 0 以下なら 0。残量へ要求量を丸めて複写し位置を進めた
/// 後、交換シームを元の要求量と 2 つの引数で呼び、複写量を返す。
pub fn mem_stream_read_swapped(
    stream: &mut MemStream,
    dest: &mut [u8],
    length: u32,
    swap: &dyn Fn(&mut [u8], u32, u32, u32),
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    if length == 0 {
        return 0;
    }
    let available = stream.length - stream.pos;
    let copied = length.min(available);
    let start = stream.pos as usize;
    dest[..copied as usize].copy_from_slice(&stream.buffer[start..start + copied as usize]);
    stream.pos += copied;
    swap(dest, length, arg_a, arg_b);
    copied
}

/// 交換モードの設定。
///
/// 真なら読み取り・書き込みとも交換版へ、偽なら通常版へ切り替える
/// （モデルでは交換フラグの組として保持する）。
pub fn mem_stream_set_swap_mode(stream: &mut MemStream, do_swap: bool) {
    stream.swap_read = do_swap;
    stream.swap_write = do_swap;
}

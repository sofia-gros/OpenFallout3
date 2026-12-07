//! B137 バンドルの値計算・述語・転送・HELD getter/setter 系下書き。
//! 呼び先と大域値は名前付きシームとして分離した。

/// 00bc04d0: 点を区間方向へ射影する。start == end なら start を返す。
/// direction は (end − start) を正規化したもの、projection は
/// (point − start) と direction の内積、結果は start + direction×projection。
pub fn project_04d0(start: [f32; 3], end: [f32; 3], point: [f32; 3]) -> [f32; 3] {
    if start == end {
        return start;
    }
    let mut direction = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    // 正規化は逆数の乗算で行う: 二乗和は f32、平方根は f64 で取り
    // f32 へ戻し、各成分へ 1.0f / その値 を乗算する。
    let sum = direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2];
    let inverse = 1.0f32 / ((sum as f64).sqrt() as f32);
    direction = [direction[0] * inverse, direction[1] * inverse, direction[2] * inverse];
    let delta = [point[0] - start[0], point[1] - start[1], point[2] - start[2]];
    let projection = delta[0] * direction[0] + delta[1] * direction[1] + delta[2] * direction[2];
    let scaled = [direction[0] * projection, direction[1] * projection, direction[2] * projection];
    [start[0] + scaled[0], start[1] + scaled[1], start[2] + scaled[2]]
}

/// 00bc4b40: 乱数割合シーム fraction を使い lo + (hi − lo) × fraction を返す。
/// 計算結果は hi へ代入されて返る、というトレースの形を保つ。
pub fn random_range_4b40(lo: f32, hi: f32, fraction: f32) -> f32 {
    let mut hi = hi;
    hi = lo + (hi - lo) * fraction;
    hi
}

/// 00bc5520: 8 ビット色を 255.0 で割って返す。除算は倍精度で行い、
/// 結果を単精度へ落とす。
pub fn color_5520(red: u32, green: u32, blue: u32) -> [f32; 3] {
    [
        (red as f64 / 255.0) as f32,
        (green as f64 / 255.0) as f32,
        (blue as f64 / 255.0) as f32,
    ]
}

/// 00bc8fa0: 値が 0 でないか。
pub fn state_nonzero_8fa0(value: i32) -> bool {
    value != 0
}

/// 00bd0a00: フラグ述語 (flags & 0x10) || (flags & 0x06000000)。
pub fn flag_pred_0a00(flags: u32) -> bool {
    (flags & 0x10) != 0 || (flags & 0x0600_0000) != 0
}

/// 00bd7890: フラグ述語 (flags & 1) != 0 && (flags & 0x8000000) != 0。
/// flags は対象のオフセット 8 の語。
pub fn flag_pred_7890(flags: u32) -> bool {
    (flags & 1) != 0 && (flags & 0x800_0000) != 0
}

/// 00bd8890: フラグ述語 (unk & 0x4000000) || (unk & 0x2000000)。
pub fn flag_pred_8890(flags: u32) -> bool {
    (flags & 0x400_0000) != 0 || (flags & 0x200_0000) != 0
}

/// 00bd7c70: キー比較 key < other.key。
pub fn key_less_7c70(key: i32, other_key: i32) -> bool {
    key < other_key
}

/// 00bd7c90: キー比較 key < otherKey（戻り値は int 化した真理値）。
pub fn key_less_7c90(key: u32, other_key: u32) -> i32 {
    (key < other_key) as i32
}

/// 00bcd140: パスをファイル削除シームへ渡し、真なら 0、偽なら 4。
pub fn delete_file_d140(delete: impl Fn(&str) -> bool, path: &str) -> i32 {
    if delete(path) {
        0
    } else {
        4
    }
}

/// 00bce0e0: パスをディレクトリ作成シームへ渡し、真なら 0、偽なら 4。
pub fn create_dir_e0e0(create: impl Fn(&str, u32) -> bool, path: &str) -> i32 {
    if create(path, 0) {
        0
    } else {
        4
    }
}

/// 00bcb4a0: パスとモードを呼び先シームへ転送し、戻り値を真理値化して返す。
pub fn forward_bool_b4a0(call: impl Fn(&str, u32) -> i32, path: &str, mode: u32) -> bool {
    call(path, mode) != 0
}

/// 00bcd580: スロット呼び出しシームへ 2 引数を転送する。
pub fn dispatch_580(value: i32, slot: impl Fn(i32, i32) -> i32, first: i32, second: i32) -> i32 {
    let _ = value;
    slot(first, second)
}

/// 00bc6510: 3 引数転送シーム。
pub fn forward_6510(call: impl Fn(i32, i32, i32) -> i32, a: i32, b: i32, c: i32) -> i32 {
    call(a, b, c)
}

/// 00bc8120: ストリーム生成シームへ (path, mode, bufferSize, 0xffff) を転送。
pub fn stream_open_8120(
    call: impl Fn(&str, i32, u32, u32) -> u32,
    path: &str,
    mode: i32,
    buffer_size: u32,
) -> u32 {
    call(path, mode, buffer_size, 0xffff)
}

/// 00bdce60: 呼び先シームへ 1.0 / divisor を渡す。
pub fn scale_arg_ce60(call: impl Fn(f32) -> f32, divisor: f32) -> f32 {
    call(1.0 / divisor)
}

/// 00bccee0: 単一実体の参照を返す（実体はシーム）。
pub fn singleton_cee0(instance: usize) -> usize {
    instance
}

/// 00bd6800: 単一実体の参照を返す（実体はシーム）。
pub fn singleton_6800(instance: usize) -> usize {
    instance
}

/// 00bc85e0: 3 つの大域スロットへ引数を順に格納する。
pub fn store_globals_85e0(globals: &mut [usize; 3], a: usize, b: usize, c: usize) {
    globals[0] = a;
    globals[1] = b;
    globals[2] = c;
}

/// 00bce5f0: 2 つの大域スロットへ引数を順に格納する。
pub fn store_globals_e5f0(globals: &mut [u32; 2], first: u32, second: u32) {
    globals[0] = first;
    globals[1] = second;
}

/// 00bc8600（HELD・定数ストア）: 大域スロットへ 0x20000 を格納する。
pub fn store_const_8600(slot: &mut u32) {
    *slot = 0x20000;
}

/// 00bd8200（HELD・引数ストア）: フィールドへ引数を格納する。
pub fn set_arg_8200(field: &mut i32, value: i32) {
    *field = value;
}

/// 00bc1a60（HELD）: buf[0x30] を 0 にし、this のアドレスを返す。
pub fn clear_byte_1a60(buf: &mut [u8], this_addr: usize) -> usize {
    buf[0x30] = 0;
    this_addr
}

/// 00bcf720（HELD・getter）: 大域実体の float フィールドを読む。
pub fn global_float_f720(get: impl Fn() -> f32) -> f32 {
    get()
}

/// 00bcf730（HELD・getter）。
pub fn global_float_f730(get: impl Fn() -> f32) -> f32 {
    get()
}

/// 00bcf740（HELD・getter）: オフセット 0x124 の float フィールドを読む。
pub fn global_float_f740(get: impl Fn() -> f32) -> f32 {
    get()
}

/// 00bcf750（HELD・getter）。
pub fn global_float_f750(get: impl Fn() -> f32) -> f32 {
    get()
}

/// 00bcf760（HELD・getter）。
pub fn global_float_f760(get: impl Fn() -> f32) -> f32 {
    get()
}

/// 00bcf770（HELD・getter）。
pub fn global_float_f770(get: impl Fn() -> f32) -> f32 {
    get()
}

/// 00bcf840（HELD・getter）: 大域実体の真理値フィールドを読む。
pub fn global_flag_f840(get: impl Fn() -> bool) -> bool {
    get()
}

/// 00bc2830 の右辺文字列ビュー。capacity が 16 以上なら heap、
/// そうでなければ buffer がデータ先になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrView2830 {
    pub length: u32,
    pub capacity: u32,
    pub heap: usize,
    pub buffer: usize,
}

/// 00bc2830: 右辺のデータ先を選び、左辺比較シームの結果が負か返す。
/// compare シームは左辺の実体トークンを受け取り、引数は
/// (0, 左辺の長さ, データ先, 右辺の長さ) の順で順序値を返す。
pub fn compare_2830(
    left: usize,
    left_length: u32,
    right: &StrView2830,
    compare: impl Fn(usize, u32, u32, usize, u32) -> i32,
) -> bool {
    let right_data = if right.capacity >= 16 { right.heap } else { right.buffer };
    compare(left, 0, left_length, right_data, right.length) < 0
}

/// 00bd8580: 減衰量の換算。各入力について、0 なら 5000、
/// そうでなければ log10(入力 / 100.0) × −2000.0 を符号なし 16 ビットへ
/// 変換（負値は 2 の補数の下位 16 ビット）する。
pub fn attenuation_8580(a: u16, b: u16, c: u16, d: u16, e: u16) -> [u16; 5] {
    fn conv(v: u16) -> u16 {
        if v == 0 {
            5000
        } else {
            let scaled = ((v as f64 / 100.0) as f32) as f64;
            let r = ((scaled.log10() as f32) as f64) * -2000.0;
            ((r as i64) & 0xffff) as u16
        }
    }
    [conv(a), conv(b), conv(c), conv(d), conv(e)]
}

/// 00bcf540: 対象があればその位置を、なければ大域の既定位置を返す。
pub fn position_f540(source_pos: Option<[f32; 3]>, fallback_global: [f32; 3]) -> [f32; 3] {
    match source_pos {
        Some(p) => p,
        None => fallback_global,
    }
}

//! 小規模な値計算・初期化・述語の下書き群。

/// オブジェクトのバイト列へ、オフセット4へ整数値、オフセット8へ文字を書く。
pub fn store_value_and_char(obj: &mut [u8], value: i32, c: u8) {
    obj[4..8].copy_from_slice(&value.to_le_bytes());
    obj[8] = c;
}

/// 4つの浮動小数から作る範囲レコードの初期化。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeRecord {
    /// オフセット0の整数。
    pub i0: i32,
    /// オフセット8の値。
    pub f8: f32,
    /// オフセット0xCの値。
    pub fc: f32,
    /// オフセット0x10の値。
    pub f10: f32,
    /// オフセット0x14の値。
    pub f14: f32,
    /// オフセット0x18の値 (1.0で初期化)。
    pub f18: f32,
}

impl RangeRecord {
    /// 全て0、末尾だけ1.0で初期化する。
    pub fn new() -> Self {
        Self { i0: 0, f8: 0.0, fc: 0.0, f10: 0.0, f14: 0.0, f18: 1.0 }
    }
}

impl Default for RangeRecord {
    fn default() -> Self {
        Self::new()
    }
}

/// 始点と差分で表す4要素パック (a, b-a, c, d-c)。
pub fn pack_start_deltas(a: f32, b: f32, c: f32, d: f32) -> [f32; 4] {
    [a, b - a, c, d - c]
}

/// グローバル浮動小数を符号なし整数へ変換して返す (C++キャスト相当)。
pub fn global_float_as_uint(v: f32) -> u32 {
    v as u32
}

/// パーティクルシェーダ描画が有効かを判定する。
pub fn particle_shader_renderer_enabled(
    flag_byte: u8,
    manager_present: bool,
    flags: u32,
    level: i32,
) -> bool {
    flag_byte == 0 && manager_present && (flags & 0x20) != 0 && level >= 2
}

/// クローン元オブジェクトの初期化状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloneSourceState {
    /// オフセット0x88のポインタ相当 (0初期化)。
    pub ptr88: usize,
    /// オフセット0x8Cの値。
    pub v8c: u16,
    /// オフセット0x8Eの値。
    pub v8e: u8,
    /// オフセット0x80の参照 (0初期化)。
    pub ref80: usize,
    /// オフセット0x7Cの値。
    pub v7c: u32,
    /// オフセット0x1Cの値 (4初期化)。
    pub v1c: u32,
}

impl CloneSourceState {
    /// 規定の初期値で構築する。
    pub fn new() -> Self {
        Self { ptr88: 0, v8c: 0, v8e: 0, ref80: 0, v7c: 0, v1c: 4 }
    }
}

impl Default for CloneSourceState {
    fn default() -> Self {
        Self::new()
    }
}

/// HELD行: オフセット0x90へ引数の整数をそのまま書く。
pub fn store_arg_at_0x90(obj: &mut [u8], value: i32) {
    obj[0x90..0x94].copy_from_slice(&value.to_le_bytes());
}

/// 2つの仮想呼び出しを順に行う対象。
pub trait TwoVirtualCalls {
    /// 1つ目の呼び出し。
    fn call_first(&mut self);
    /// 2つ目の呼び出し。
    fn call_second(&mut self);
}

/// 2つの仮想呼び出しを順に実行する。
pub fn call_two_virtuals<T: TwoVirtualCalls>(obj: &mut T) {
    obj.call_first();
    obj.call_second();
}

/// 引数へ外部呼び出しを行い、常に0を返す。
pub fn call_and_return_zero(arg: usize, call: impl FnOnce(usize)) -> u8 {
    call(arg);
    0
}

/// エントリ書き込み先シーム。
pub trait EntrySink {
    /// i番目へエントリを書く。
    fn set_entry(&mut self, index: usize, entry: usize);
}

/// 6個のエントリを順に相手へコピーする。
pub fn copy_entries_to_target<S: EntrySink>(entries: &[usize; 6], target: &mut S) {
    for i in 0..6 {
        target.set_entry(i, entries[i]);
    }
}

/// 値を0..=1へクランプして保持するレコード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClampedValue {
    /// オフセット0xE0の保持値。
    pub fe0: f32,
}

impl ClampedValue {
    /// 0で下限、1で上限を掛けて保持する。
    pub fn set_clamped(&mut self, v: f32) {
        self.fe0 = v.max(0.0).min(1.0);
    }
}

/// コードが252または258のときだけ真。
pub fn is_special_code(a: i32) -> bool {
    a == 252 || a == 258
}

/// 4x4行列レコードの初期化状態。
#[derive(Clone, Debug, PartialEq)]
pub struct MatrixRecord {
    /// 参照先オブジェクト (0初期化)。
    pub referenced: usize,
    /// 4行x4列、全て0。
    pub rows: [[f32; 4]; 4],
    /// 追加の4値、全て0。
    pub extra: [f32; 4],
    /// モード (2初期化)。
    pub mode: i32,
    /// スケールA (1初期化)。
    pub scale_a: i32,
    /// スケールB (1初期化)。
    pub scale_b: i32,
    /// 種別 (3初期化)。
    pub kind: i32,
    /// 予備参照 (0初期化)。
    pub other: usize,
    /// フラグ (0初期化)。
    pub flags: i32,
}

impl MatrixRecord {
    /// 規定の初期値で構築する。
    pub fn new() -> Self {
        Self {
            referenced: 0,
            rows: [[0.0; 4]; 4],
            extra: [0.0; 4],
            mode: 2,
            scale_a: 1,
            scale_b: 1,
            kind: 3,
            other: 0,
            flags: 0,
        }
    }
}

impl Default for MatrixRecord {
    fn default() -> Self {
        Self::new()
    }
}

/// 空のブロブオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlobObject;

/// 新規にブロブオブジェクトを確保する。
pub fn create_blob_object() -> Box<BlobObject> {
    Box::new(BlobObject)
}

/// 空の汎用オブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GenericObject;

/// 新規に汎用オブジェクトを確保する。
pub fn create_generic_object() -> Box<GenericObject> {
    Box::new(GenericObject)
}

/// スタックの現在要素 (末尾) を返す。空なら無し。
pub fn current_stack_item<T: Clone>(items: &[T]) -> Option<T> {
    items.last().cloned()
}

/// 2段の間接参照の末尾フィールドを取り出す対象。
pub trait IndirectChain {
    /// 1段目 (無しなら中断)。
    fn first(&self) -> Option<&dyn IndirectChain>;
    /// 2段目を引数0で呼ぶ (無しなら中断)。
    fn second(&self, arg: i32) -> Option<i32>;
}

/// 1段目→2段目(0)と辿り、どちらかが無ければ0、あれば末尾の3番目の語を返す。
/// 末尾語は second の戻り値をそのまま使うモデルでは表せないため、
/// second は「対象ポインタ相当の値」を返し、呼び出し側で +3語目を読む形にする。
pub fn chained_third_word(
    first: Option<usize>,
    second: impl Fn(usize) -> Option<usize>,
    read_word: impl Fn(usize, usize) -> i32,
) -> i32 {
    let Some(p) = first else { return 0 };
    let Some(q) = second(p) else { return 0 };
    read_word(q, 3)
}

/// 1段目→2段目と辿り、末尾オブジェクトのオフセット8の値を返す版。
pub fn chained_field_at_8(
    first: Option<usize>,
    second: impl Fn(usize) -> Option<usize>,
    read_word: impl Fn(usize, usize) -> i32,
) -> i32 {
    let Some(p) = first else { return 0 };
    let Some(q) = second(p) else { return 0 };
    read_word(q, 2)
}

/// -1.0でない要素だけを元配列からコピーする (4要素)。
pub fn copy_source_values_if_set(dst: &mut [f32; 4], src: &[f32; 4]) {
    for i in 0..4 {
        if dst[i] != -1.0 {
            dst[i] = src[i];
        }
    }
}

/// HELD行: オフセット0x6Cへ値を書くレコード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ValueHolder {
    /// オフセット0x6Cの保持値。
    pub v6c: i32,
}

impl ValueHolder {
    /// 値をそのまま保持する。
    pub fn set_value(&mut self, value: i32) {
        self.v6c = value;
    }
}

/// 2つの倍精度のうち小さい方。
pub fn min_double(a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else {
        b
    }
}

/// 重み付き和: f1*w2 + f0*w1 + f2*w0 の順で計算する。
pub fn weighted_sum(f: [f32; 3], w: [f32; 3]) -> f32 {
    f[1] * w[2] + f[0] * w[1] + f[2] * w[0]
}

/// ソースデータをオフセット0x1A8へ0x60バイトコピーし、有無フラグを0x208へ書く。
pub fn copy_source_data(obj: &mut [u8], src: Option<&[u8]>) {
    if let Some(s) = src {
        obj[0x1a8..0x1a8 + 0x60].copy_from_slice(&s[..0x60]);
        obj[0x208] = 1;
    } else {
        obj[0x208] = 0;
    }
}

/// オフセット0x1E4にある3語の位置をコピーして返す。
pub fn position_words_at_0x1e4(obj: &[u8]) -> [u32; 3] {
    let mut out = [0u32; 3];
    for (i, v) in out.iter_mut().enumerate() {
        *v = u32::from_le_bytes(
            obj[0x1e4 + i * 4..0x1e4 + i * 4 + 4].try_into().unwrap(),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_pair() {
        let mut b = [0u8; 16];
        store_value_and_char(&mut b, 0x11223344, 7);
        assert_eq!(&b[4..8], &[0x44, 0x33, 0x22, 0x11]);
        assert_eq!(b[8], 7);
    }
    #[test]
    fn range_ctor() {
        let r = RangeRecord::new();
        assert_eq!((r.i0, r.f18), (0, 1.0));
        assert_eq!(pack_start_deltas(2.0, 5.0, 10.0, 7.0), [2.0, 3.0, 10.0, -3.0]);
    }
    #[test]
    fn predicates() {
        assert_eq!(global_float_as_uint(3.9), 3);
        assert!(particle_shader_renderer_enabled(0, true, 0x20, 2));
        assert!(!particle_shader_renderer_enabled(0, true, 0x20, 1));
        assert!(!particle_shader_renderer_enabled(1, true, 0x20, 5));
        assert!(is_special_code(258));
        assert!(!is_special_code(253));
    }
    #[test]
    fn ctor_defaults() {
        assert_eq!(CloneSourceState::new().v1c, 4);
        let m = MatrixRecord::new();
        assert_eq!((m.mode, m.scale_a, m.scale_b, m.kind), (2, 1, 1, 3));
    }
    #[test]
    fn held_stores() {
        let mut b = [0u8; 0x100];
        store_arg_at_0x90(&mut b, -5);
        assert_eq!(i32::from_le_bytes(b[0x90..0x94].try_into().unwrap()), -5);
        let mut h = ValueHolder::default();
        h.set_value(42);
        assert_eq!(h.v6c, 42);
    }
    #[test]
    fn misc_values() {
        assert_eq!(current_stack_item(&[1, 2, 3]), Some(3));
        assert_eq!(current_stack_item::<i32>(&[]), None);
        assert_eq!(min_double(2.0, 5.0), 2.0);
        assert_eq!(min_double(5.0, 2.0), 2.0);
        assert_eq!(weighted_sum([1.0, 2.0, 3.0], [10.0, 20.0, 30.0]), 2.0 * 30.0 + 1.0 * 20.0 + 3.0 * 10.0);
        let mut d = [-1.0, 5.0, -1.0, 9.0];
        copy_source_values_if_set(&mut d, &[7.0, 8.0, 9.0, 10.0]);
        assert_eq!(d, [-1.0, 8.0, -1.0, 10.0]);
        let mut c = ClampedValue { fe0: 0.0 };
        c.set_clamped(1.7);
        assert_eq!(c.fe0, 1.0);
        c.set_clamped(-2.0);
        assert_eq!(c.fe0, 0.0);
    }
    #[test]
    fn copy_data_and_position() {
        let mut obj = vec![0u8; 0x209];
        let src = [9u8; 0x60];
        copy_source_data(&mut obj, Some(&src));
        assert_eq!(obj[0x208], 1);
        assert_eq!(obj[0x1a8], 9);
        copy_source_data(&mut obj, None);
        assert_eq!(obj[0x208], 0);
        let mut p = vec![0u8; 0x1f0];
        p[0x1e4..0x1e8].copy_from_slice(&77u32.to_le_bytes());
        assert_eq!(position_words_at_0x1e4(&p)[0], 77);
    }
    #[test]
    fn chained() {
        assert_eq!(chained_third_word(None, |_| None, |_, _| 9), 0);
        assert_eq!(chained_third_word(Some(1), |_| Some(2), |q, idx| (q * 10 + idx) as i32), 23);
        assert_eq!(chained_field_at_8(Some(1), |_| None, |_, _| 9), 0);
    }
}

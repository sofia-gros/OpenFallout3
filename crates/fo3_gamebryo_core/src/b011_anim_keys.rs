//! B011 ドラフト: アニメーションキーとスプライン基底データの要素処理。
//!
//! 根拠はステップ1監査台帳の要素トレース (計算順序・条件・定数を正典とする)。
//! 未モデル化の呼び出し先はクロージャ/トレイトとして受け取り、意味を発明しない。

/// 原典の無効時刻マーカー (-FLT_MAX の単精度表現)。
pub const INVALID_TIME: f32 = -3.402_823_5e38;

/// ブールキー1件。先頭 float はキー時刻としてストリームへ書かれる。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BooleanKeyRecord {
    /// キー時刻 (float として書き出される)
    pub time_bits: f32,
    /// 値フィールド0
    pub value0: u32,
    /// 値フィールド1
    pub value1: u32,
    /// ブール値
    pub bool_value: bool,
}

/// ブールキーの保存 (台帳 G060:68)。
/// キー数だけ繰り返し、各キーについて float 書き込み→値0→値1 の順で書く。
pub fn save_boolean_keys<W: FnMut(f32) + ?Sized, B: FnMut(u32) + ?Sized>(
    keys: &[BooleanKeyRecord],
    write_float: &mut W,
    write_binary: &mut B,
) {
    for key in keys {
        write_float(key.time_bits);
        write_binary(key.value0);
        write_binary(key.value1);
    }
}

/// ブールキーの補間 (台帳 G060:69、判定 divergent の行)。
/// キーが1件だけ、または時刻が無効マーカーなら先頭キーの値を返す。
/// それ以外は前回インデックスから前方走査し、区間内補間関数 (種別で選択) を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn interpolate_boolean_key(
    time: f32,
    keys: &[BooleanKeyRecord],
    key_size: usize,
    key_type_index: usize,
    last_index: &mut u32,
    interp_fns: &mut [&mut dyn FnMut(f32, bool, bool) -> bool],
) -> bool {
    if keys.len() == 1 || time == INVALID_TIME {
        return keys[0].bool_value;
    }
    // キーは key_size バイト間隔で並ぶ前提のバイトオフセット計算を、要素参照で再現する。
    let key_at = |index: usize| -> &BooleanKeyRecord { &keys[index] };
    let num_keys_m1 = (keys.len() - 1) as u32;
    let mut last_idx = *last_index;
    let mut last_time = key_at(last_idx as usize).time_bits;
    if time < last_time {
        last_idx = 0;
        last_time = keys[0].time_bits;
    }
    let mut next_time = 0.0f32;
    let mut i = last_idx + 1;
    while i <= num_keys_m1 {
        let key = key_at(i as usize);
        next_time = key.time_bits;
        if time <= next_time {
            break;
        }
        last_time = next_time;
        last_idx += 1;
        i += 1;
    }
    let _ = key_size;
    let norm_time = (time - last_time) / (next_time - last_time);
    let key0 = key_at(last_idx as usize).bool_value;
    let key1 = key_at(i as usize).bool_value;
    let result = interp_fns[key_type_index](norm_time, key0, key1);
    *last_index = last_idx;
    result
}

/// 有効フラグの書き出し (台帳 G060:70)。
/// 先にアニメーションコールバックを呼び、次に enabled を 1 バイト書く。
/// 戻り値は出力側 write の返したバイト数で、written へ加算される量。
pub fn write_enabled_flag<C: FnMut() + ?Sized, W: FnMut(&[u8]) -> u64 + ?Sized>(
    enabled: bool,
    anim_callback: &mut C,
    write: &mut W,
    written: &mut u64,
) {
    anim_callback();
    let byte = [enabled as u8];
    // 書き込みサイズは原典では 1 で初期化され、write の戻り値で上書きされる。
    let produced = write(&byte);
    *written += produced;
}

/// Bスプライン基底データ (台帳 G060:304)。
/// 構築時は基底初期化を行い、重み4つと最終時刻を 0 にし、制御点数を保持する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BSplineBasisData {
    /// 制御点数
    pub num_control_points: i32,
    /// 基底の次数パラメータ (基底初期化へ渡る第3引数)
    pub degree_param: i32,
    /// 重み0
    pub weight0: f32,
    /// 重み1
    pub weight1: f32,
    /// 重み2
    pub weight2: f32,
    /// 最終時刻相当
    pub last_value: f32,
}

impl BSplineBasisData {
    /// 構築 (第1引数と第3引数は基底初期化へ、第2引数が制御点数)。
    pub fn new(init_a: i32, num_control_points: i32, init_c: i32) -> Self {
        let _ = init_a;
        Self {
            num_control_points,
            degree_param: init_c,
            weight0: 0.0,
            weight1: 0.0,
            weight2: 0.0,
            last_value: 0.0,
        }
    }
}

/// スプライン実装オブジェクトの既定値 (台帳 G060:319)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplineImplDefaults {
    /// 制御点数 (既定 0)
    pub num_control_points: i32,
    /// 最終時刻 (既定 -1.0)
    pub last_time: f32,
    /// 最小制御点 (既定 0)
    pub min_control_point: i32,
    /// 最大制御点 (既定 3)
    pub max_control_point: i32,
}

/// スプライン実装の生成 (台帳 G060:319)。既定値で初期化された状態を返す。
pub fn create_spline_impl() -> SplineImplDefaults {
    SplineImplDefaults {
        num_control_points: 0,
        last_time: -1.0,
        min_control_point: 0,
        max_control_point: 3,
    }
}

/// スプラインオブジェクト (台帳 G060:318)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplineObjectState {
    /// フィールド0 (既定 0)
    pub field0: i32,
    /// 内部基底の最終時刻相当 (構築時 -1.0)
    pub basis_last: f32,
    /// フィールド0x18 (既定 0)
    pub field18: i32,
    /// フィールド0x1c (既定 3)
    pub field1c: i32,
    /// 所有者から複写される基底ブロック (8バイト相当を2語で保持)
    pub basis_block: [u32; 2],
}

/// スプラインオブジェクトの生成 (台帳 G060:318)。
/// 既定値で構築し、頂点バッファ集合の生成を呼び、最後に所有者の基底ブロックを複写する。
pub fn create_spline_object<F: FnMut(&mut SplineObjectState, u8) + ?Sized>(
    owner_basis_block: [u32; 2],
    flags: u8,
    create_vertex_buffer_set: &mut F,
) -> SplineObjectState {
    let mut obj = SplineObjectState {
        field0: 0,
        basis_last: -1.0,
        field18: 0,
        field1c: 3,
        basis_block: [0; 2],
    };
    create_vertex_buffer_set(&mut obj, flags);
    obj.basis_block = owner_basis_block;
    obj
}

/// 3つの時刻フィールドのリセット (台帳 G061:439)。
/// 先頭は -1.0、残り2つは 0.0 を正の定数で割った値 (正の有限値なら 0.0)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterpControllerTriple {
    /// 先頭フィールド
    pub field0: f32,
    /// 第2フィールド
    pub field1: f32,
    /// 第3フィールド
    pub field2: f32,
}

impl InterpControllerTriple {
    /// リセット処理。
    pub fn reset(&mut self, divisor_constant: f32) {
        self.field0 = -1.0;
        let value = 0.0f32 / divisor_constant;
        self.field1 = value;
        self.field2 = value;
    }
}

/// フラグバイトに基づく時刻リセット (台帳 G061:73)。
/// オフセット8のバイトを最大5回右シフトし、クリアなビットが現れた時点で
/// 2つの float フィールドを 0 にする (ループはその後も継続する原典構造を再現)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterpControllerFlagState {
    /// オフセット8のフラグバイト
    pub flag_byte: u8,
    /// オフセット0x14の float
    pub time_a: f32,
    /// オフセット0x18の float
    pub time_b: f32,
}

impl InterpControllerFlagState {
    /// フラグ検査とリセット。
    pub fn reset_if_flag_clear(&mut self) {
        let mut value = self.flag_byte;
        for _ in 0..5 {
            value >>= 1;
            if value & 1 == 0 {
                self.time_a = 0.0;
                self.time_b = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_keys_writes_float_then_two_values_per_key() {
        // 独立リテラル: 台帳トレースの書き込み順 (float, 値0, 値1) をキー毎に繰り返す。
        let keys = [
            BooleanKeyRecord { time_bits: 0.5, value0: 7, value1: 9, bool_value: true },
            BooleanKeyRecord { time_bits: 1.5, value0: 3, value1: 4, bool_value: false },
        ];
        let log = std::cell::RefCell::new(Vec::new());
        {
            let mut wf = |v: f32| log.borrow_mut().push(format!("f{v}"));
            let mut wb = |v: u32| log.borrow_mut().push(format!("b{v}"));
            save_boolean_keys(&keys, &mut wf, &mut wb);
        }
        assert_eq!(*log.borrow(), ["f0.5", "b7", "b9", "f1.5", "b3", "b4"]);
    }

    #[test]
    fn interpolate_single_key_returns_first_value() {
        let keys = [BooleanKeyRecord { time_bits: 2.0, value0: 0, value1: 0, bool_value: true }];
        let mut last = 0u32;
        let mut c = |_t: f32, a: bool, _b: bool| a;
        let mut fns: Vec<&mut dyn FnMut(f32, bool, bool) -> bool> = vec![&mut c];
        assert!(interpolate_boolean_key(9.0, &keys, 8, 0, &mut last, &mut fns));
    }

    #[test]
    fn interpolate_scans_forward_and_updates_last_index() {
        // 時刻 0,1,2 の3キー。時刻1.5 は区間 [1,2]、正規化時刻は (1.5-1)/(2-1)=0.5。
        let keys = [
            BooleanKeyRecord { time_bits: 0.0, value0: 0, value1: 0, bool_value: false },
            BooleanKeyRecord { time_bits: 1.0, value0: 0, value1: 0, bool_value: false },
            BooleanKeyRecord { time_bits: 2.0, value0: 0, value1: 0, bool_value: true },
        ];
        let mut last = 0u32;
        let seen = std::cell::RefCell::new(0.0f32);
        let mut c = |t: f32, _a: bool, b: bool| {
            *seen.borrow_mut() = t;
            b
        };
        let mut fns: Vec<&mut dyn FnMut(f32, bool, bool) -> bool> = vec![&mut c];
        let result = interpolate_boolean_key(1.5, &keys, 8, 0, &mut last, &mut fns);
        assert!(result);
        assert_eq!(last, 1);
        // 独立リテラル: 正規化時刻は (1.5-1)/(2-1) = 0.5。
        assert_eq!(*seen.borrow(), 0.5);
    }

    #[test]
    fn spline_basis_ctor_zeroes_weights_and_keeps_count() {
        let s = BSplineBasisData::new(10, 42, 3);
        assert_eq!(s.num_control_points, 42);
        assert_eq!(s.weight0, 0.0);
        assert_eq!(s.last_value, 0.0);
    }

    #[test]
    fn spline_impl_defaults_match_trace_literals() {
        let s = create_spline_impl();
        assert_eq!(s.num_control_points, 0);
        assert_eq!(s.last_time, -1.0);
        assert_eq!(s.min_control_point, 0);
        assert_eq!(s.max_control_point, 3);
    }

    #[test]
    fn triple_reset_uses_minus_one_and_zero_divided() {
        let mut t = InterpControllerTriple { field0: 5.0, field1: 5.0, field2: 5.0 };
        t.reset(2.0);
        assert_eq!(t.field0, -1.0);
        assert_eq!(t.field1, 0.0);
        assert_eq!(t.field2, 0.0);
    }

    #[test]
    fn flag_reset_clears_times_when_a_shifted_bit_is_clear() {
        // フラグ 0b11111110: 1回シフトでビット0が1、2回目で1、… 5回以内に0が現れる構成。
        let mut s = InterpControllerFlagState { flag_byte: 0b0000_0100, time_a: 3.0, time_b: 4.0 };
        s.reset_if_flag_clear();
        assert_eq!(s.time_a, 0.0);
        assert_eq!(s.time_b, 0.0);
    }
}

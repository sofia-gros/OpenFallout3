//! 小規模な双子関数群の下書き。グローバル参照や外部呼出はシームで受ける。

/// グローバルポインタが非 null かを返す。
pub fn global_is_set<T>(global: Option<&T>) -> bool {
    global.is_some()
}

/// 3 フィールドを 0 で初期化する構造体。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TripleZero {
    /// 第 1 フィールド
    pub a: i32,
    /// 第 2 フィールド
    pub b: i32,
    /// 第 3 フィールド
    pub c: i32,
}
impl TripleZero {
    /// 全て 0 で作る。
    pub fn new_zero() -> Self {
        Self { a: 0, b: 0, c: 0 }
    }
}

/// 3 つの初期化呼出を順に実行する。
pub fn run_three_inits(mut f1: impl FnMut(), mut f2: impl FnMut(), mut f3: impl FnMut()) {
    f1();
    f2();
    f3();
}

/// グローバルを解放シームへ渡し、保持ポインタを消す。
pub fn release_global<T>(slot: &mut Option<T>, release: impl FnOnce(T)) {
    if let Some(v) = slot.take() {
        release(v);
    }
}

/// 引数を無視して委譲先を呼ぶラッパ。
pub fn delegate_ignoring_arg(_arg: i32, delegate: impl FnOnce()) {
    delegate();
}

/// 参照カウントを 1 減らし、0 になったら破棄シームを呼ぶ。戻り値は破棄したか。
pub fn release_refcount(count: &mut u32, destroy: impl FnOnce()) -> bool {
    *count -= 1;
    if *count == 0 {
        destroy();
        return true;
    }
    false
}

/// オフセット 36 へバイトを書いて 1 を返すセッタ。
pub fn set_byte_at_36(storage: &mut [u8; 64], value: u8) -> u8 {
    storage[36] = value;
    1
}

/// フィールド f24／f30 を引数に委譲呼出する。
pub fn delegate_with_fields(a: i32, f24: i32, f30: i32, delegate: impl FnOnce(i32, i32, i32)) {
    delegate(a, f24, f30);
}

/// 要素処理を 8 バイト刻みで n 回繰り返す。
pub fn repeat_stride8(n: u32, mut step: impl FnMut(u32)) {
    let mut i = n;
    while i > 0 {
        step(i);
        i -= 1;
    }
}

/// モード値への写像：0→1、1→2、4→3、その他→2。
pub fn map_mode_value(n: i32, output: &mut i32) {
    *output = match n {
        0 => 1,
        1 => 2,
        4 => 3,
        _ => 2,
    };
}

/// 保持ポインタがあれば委譲結果を返し、無ければ 0。
pub fn call_if_present<T>(value: Option<T>, call: impl FnOnce(T) -> i32) -> i32 {
    match value {
        Some(v) => call(v),
        None => 0,
    }
}

/// 子オブジェクトの状態が 1 のときだけ、そのオフセット先ポインタを返す（オフセットはシーム値）。
pub fn child_pointer_if_state_one(state: Option<u8>, base_offset: Option<usize>) -> Option<usize> {
    match (state, base_offset) {
        (Some(1), Some(off)) => Some(off),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mode_map() {
        let mut o = 0;
        map_mode_value(0, &mut o);
        assert_eq!(o, 1);
        map_mode_value(1, &mut o);
        assert_eq!(o, 2);
        map_mode_value(4, &mut o);
        assert_eq!(o, 3);
        map_mode_value(99, &mut o);
        assert_eq!(o, 2);
    }
    #[test]
    fn refcount_destroy() {
        let mut c = 1u32;
        let mut destroyed = false;
        assert!(release_refcount(&mut c, || destroyed = true));
        assert!(destroyed);
        let mut c2 = 3u32;
        assert!(!release_refcount(&mut c2, || {}));
        assert_eq!(c2, 2);
    }
    #[test]
    fn stride8_count() {
        let mut n = 0;
        repeat_stride8(5, |_| n += 1);
        assert_eq!(n, 5);
        repeat_stride8(0, |_| n += 1);
        assert_eq!(n, 5);
    }
    #[test]
    fn byte_setter() {
        let mut s = [0u8; 64];
        assert_eq!(set_byte_at_36(&mut s, 7), 1);
        assert_eq!(s[36], 7);
    }
}

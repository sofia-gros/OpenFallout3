//! 汎用ブロック側の小関数群の下書き。グローバル実体はシームで受ける。

/// 要素列を末尾から走査し、非 null の要素へ通知する。
pub fn notify_elements_reverse<T>(elements: &[Option<T>], mut notify: impl FnMut(&T)) {
    for i in (0..elements.len()).rev() {
        if let Some(e) = &elements[i] {
            notify(e);
        }
    }
}

/// 値の変換：0xffff でなければ 1 増やし、最後に 1 と OR する。
pub fn increment_or_one(mut value: u32) -> u32 {
    if value != 0xffff {
        value += 1;
    }
    value | 1
}

/// 先頭フィールド（u16）を読み出す。
pub fn read_first_u16(field: u16) -> u16 {
    field
}

/// フィールドへの参照オフセット計算：先頭から 20 要素目への参照位置（要素インデックス）。
pub fn field20_index() -> usize {
    20
}

/// this＋80 バイトのアドレスオフセット。
pub fn this_plus_80(base: usize) -> usize {
    base + 80
}

/// 配列要素の初期化：各エントリの +12 要素目へ 1、+16 要素目へ 0 を書く。
pub fn init_array_entries(entries: &mut [&mut [i32]], count: i32) {
    if count > 0 {
        let mut i = 0usize;
        loop {
            let p = &mut entries[i];
            p[12] = 1;
            p[16] = 0;
            i += 1;
            if !(i < count as usize) {
                break;
            }
        }
    }
}

/// 基底へ 2 引数を渡して初期化し、追加フィールドへ値を書く構造体。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntryWithValue {
    /// 基底第 1 引数
    pub base_arg1: i32,
    /// 基底第 2 引数
    pub base_arg2: i32,
    /// 追加フィールド（オフセット 0x2c 相当）
    pub value_field: i32,
}
impl EntryWithValue {
    /// 基底初期化の順序を保って作る。
    pub fn new(arg1: i32, arg2: i32, value: i32) -> Self {
        Self { base_arg1: arg1, base_arg2: arg2, value_field: value }
    }
}

/// エントリ列のリセット：各エントリへ 1 を書き、完了フラグを 0 にする。
pub fn reset_entries(entries: &mut [u32], done_flag: &mut u8) {
    for e in entries.iter_mut() {
        *e = 1;
    }
    *done_flag = 0;
}

/// bool 初期化付き構造体：フラグの下位ビットが立っていれば初期化シームを呼ぶ。
pub fn construct_with_init_flag(f_init: bool, init: impl FnOnce()) -> bool {
    if f_init & true {
        init();
    }
    true
}

/// グローバル実体への参照を返すシーム。
pub fn global_ref<T>(global: &'static T) -> &'static T {
    global
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn increment_cases() {
        assert_eq!(increment_or_one(0), 1);
        assert_eq!(increment_or_one(2), 3);
        assert_eq!(increment_or_one(0xffff), 0xffff);
        assert_eq!(increment_or_one(0x10), 0x11);
    }
    #[test]
    fn init_entries() {
        let mut a = vec![0i32; 20];
        let mut b = vec![0i32; 20];
        init_array_entries(&mut [&mut a, &mut b], 2);
        assert_eq!((a[12], a[16], b[12], b[16]), (1, 0, 1, 0));
    }
    #[test]
    fn reset() {
        let mut e = vec![5u32, 6];
        let mut f = 9u8;
        reset_entries(&mut e, &mut f);
        assert_eq!(e, vec![1, 1]);
        assert_eq!(f, 0);
    }
    #[test]
    fn notify_reverse() {
        let v = vec![Some(1), None, Some(3)];
        let mut seen = Vec::new();
        notify_elements_reverse(&v, |x| seen.push(*x));
        assert_eq!(seen, vec![3, 1]);
    }
}

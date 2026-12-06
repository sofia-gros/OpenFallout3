//! B073: 固定表の一括ディスパッチ・単一コピー・三箇所コピー・
//! 番兵比較つき解放の下書き。
//!
//! 反復回数・コピー先オフセット・比較と減算の順序は台帳要素トレース
//! 通りに実装する。外部呼出はシームとして明示する。

/// 固定表の要素数を要素型（4バイト）単位で数えた値その1。
pub const TABLE_LEN_1: usize = 112;
/// 固定表の要素数その2。
pub const TABLE_LEN_2: usize = 33;
/// 固定表の要素数その3。
pub const TABLE_LEN_3: usize = 26;
/// 固定表の要素数その4。
pub const TABLE_LEN_4: usize = 2;
/// 固定表の要素数その5。
pub const TABLE_LEN_5: usize = 30;

/// 固定表を先頭から末尾まで順に読み、各要素をディスパッチ先へ渡す。
/// 原典は do-while 形で最低1回は実行されるが、対象表はいずれも
/// 要素数1以上で固定のため、順序付き全走査と計算トレースは一致する。
pub fn dispatch_table_values(values: &[i32], dispatch: &mut dyn FnMut(i32)) {
    for &value in values {
        dispatch(value);
    }
}

/// 固定表ディスパッチその1（要素数112）。
pub fn dispatch_table_1(values: &[i32; TABLE_LEN_1], dispatch: &mut dyn FnMut(i32)) {
    dispatch_table_values(values, dispatch);
}
/// 固定表ディスパッチその2（要素数33）。
pub fn dispatch_table_2(values: &[i32; TABLE_LEN_2], dispatch: &mut dyn FnMut(i32)) {
    dispatch_table_values(values, dispatch);
}
/// 固定表ディスパッチその3（要素数26）。
pub fn dispatch_table_3(values: &[i32; TABLE_LEN_3], dispatch: &mut dyn FnMut(i32)) {
    dispatch_table_values(values, dispatch);
}
/// 固定表ディスパッチその4（要素数2）。
pub fn dispatch_table_4(values: &[i32; TABLE_LEN_4], dispatch: &mut dyn FnMut(i32)) {
    dispatch_table_values(values, dispatch);
}
/// 固定表ディスパッチその5（要素数30）。
pub fn dispatch_table_5(values: &[i32; TABLE_LEN_5], dispatch: &mut dyn FnMut(i32)) {
    dispatch_table_values(values, dispatch);
}

/// 単一コピー。読み取った値をそのまま代入先へ書き込む。
pub fn copy_value<T: Copy>(destination: &mut T, source: T) {
    *destination = source;
}

/// 単一コピーその1。
pub fn copy_value_1<T: Copy>(destination: &mut T, source: T) {
    copy_value(destination, source);
}
/// 単一コピーその2。
pub fn copy_value_2<T: Copy>(destination: &mut T, source: T) {
    copy_value(destination, source);
}
/// 単一コピーその3。
pub fn copy_value_3<T: Copy>(destination: &mut T, source: T) {
    copy_value(destination, source);
}
/// 単一コピーその4。
pub fn copy_value_4<T: Copy>(destination: &mut T, source: T) {
    copy_value(destination, source);
}
/// 単一コピーその5。
pub fn copy_value_5<T: Copy>(destination: &mut T, source: T) {
    copy_value(destination, source);
}
/// 単一コピーその6。
pub fn copy_value_6<T: Copy>(destination: &mut T, source: T) {
    copy_value(destination, source);
}

/// 三箇所コピー。コピー元ペアの第一要素をオフセット0と0x18へ、
/// 第二要素をオフセット0x48へ、この順で書き込む。
/// オフセットは4バイト要素単位で 0、6、18 に当たる。
pub fn apply_triple_copy(destination: &mut [u32; 19], first: u32, second: u32) {
    destination[0] = first;
    destination[6] = first;
    destination[18] = second;
}

/// 三箇所コピーその1。
pub fn triple_copy_1(destination: &mut [u32; 19], first: u32, second: u32) {
    apply_triple_copy(destination, first, second);
}
/// 三箇所コピーその2。
pub fn triple_copy_2(destination: &mut [u32; 19], first: u32, second: u32) {
    apply_triple_copy(destination, first, second);
}
/// 三箇所コピーその3。
pub fn triple_copy_3(destination: &mut [u32; 19], first: u32, second: u32) {
    apply_triple_copy(destination, first, second);
}
/// 三箇所コピーその4。
pub fn triple_copy_4(destination: &mut [u32; 19], first: u32, second: u32) {
    apply_triple_copy(destination, first, second);
}
/// 三箇所コピーその5。
pub fn triple_copy_5(destination: &mut [u32; 19], first: u32, second: u32) {
    apply_triple_copy(destination, first, second);
}
/// 三箇所コピーその6。
pub fn triple_copy_6(destination: &mut [u32; 19], first: u32, second: u32) {
    apply_triple_copy(destination, first, second);
}

/// 番兵比較つき解放。現在の値が番兵と異なる場合だけ、値から8を
/// 引いた位置を解放先へ渡す。等しい場合は何もしない。
pub fn release_if_not_sentinel(current: usize, sentinel: usize, release: impl FnOnce(usize)) {
    if current != sentinel {
        release(current.wrapping_sub(8));
    }
}

/// 番兵比較つき解放その1。
pub fn release_guarded_1(current: usize, sentinel: usize, release: impl FnOnce(usize)) {
    release_if_not_sentinel(current, sentinel, release);
}
/// 番兵比較つき解放その2。
pub fn release_guarded_2(current: usize, sentinel: usize, release: impl FnOnce(usize)) {
    release_if_not_sentinel(current, sentinel, release);
}
/// 番兵比較つき解放その3。
pub fn release_guarded_3(current: usize, sentinel: usize, release: impl FnOnce(usize)) {
    release_if_not_sentinel(current, sentinel, release);
}
/// 番兵比較つき解放その4。
pub fn release_guarded_4(current: usize, sentinel: usize, release: impl FnOnce(usize)) {
    release_if_not_sentinel(current, sentinel, release);
}
/// 番兵比較つき解放その5。
pub fn release_guarded_5(current: usize, sentinel: usize, release: impl FnOnce(usize)) {
    release_if_not_sentinel(current, sentinel, release);
}
/// 番兵比較つき解放その6。
pub fn release_guarded_6(current: usize, sentinel: usize, release: impl FnOnce(usize)) {
    release_if_not_sentinel(current, sentinel, release);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_visits_every_element_in_order() {
        let table: [i32; TABLE_LEN_4] = [17, -5];
        let mut seen: Vec<i32> = Vec::new();
        dispatch_table_4(&table, &mut |v| seen.push(v));
        assert_eq!(seen, vec![17, -5]);
    }

    #[test]
    fn dispatch_count_matches_table_length() {
        let table = [3i32; TABLE_LEN_3];
        let mut count = 0usize;
        let mut sum = 0i32;
        dispatch_table_3(&table, &mut |v| {
            count += 1;
            sum += v;
        });
        assert_eq!(count, 26);
        assert_eq!(sum, 78);
    }

    #[test]
    fn copy_value_overwrites_destination() {
        let mut dst = 1.5f32;
        copy_value_2(&mut dst, 2.25f32);
        assert_eq!(dst, 2.25f32);
        let mut word = 0u32;
        copy_value_6(&mut word, 0x00f7_3210u32);
        assert_eq!(word, 0x00f7_3210u32);
    }

    #[test]
    fn triple_copy_writes_three_slots_including_repeated_first() {
        let mut dst = [0u32; 19];
        triple_copy_4(&mut dst, 111, 222);
        assert_eq!(dst[0], 111);
        assert_eq!(dst[6], 111);
        assert_eq!(dst[18], 222);
        assert_eq!(dst[1], 0);
        assert_eq!(dst[17], 0);
    }

    #[test]
    fn release_guarded_skips_when_equal_to_sentinel() {
        let mut called: Option<usize> = None;
        release_guarded_1(0x5000, 0x5000, |p| called = Some(p));
        assert_eq!(called, None);
    }

    #[test]
    fn release_guarded_passes_value_minus_eight() {
        let mut called: Option<usize> = None;
        release_guarded_6(0x5000, 0x9000, |p| called = Some(p));
        assert_eq!(called, Some(0x4ff8));
    }
}

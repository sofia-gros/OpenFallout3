//! 衝突フィルタリスト: 逆順全件判定・複写時参照加算・除去・破棄。
//!
//! フィルタ実体の判定や参照管理は呼び出し側シームとし、
//! ここではトレースで確定した反復順序と中核計算を担う。

/// 述語列を末尾から先頭へ逆順に評価し、1 件でも不許可なら偽、
/// 全て許可なら真を返す。全バリアント共通の中核。
pub fn all_enabled_reverse<T>(items: &[T], enabled: &mut dyn FnMut(&T) -> bool) -> bool {
    let mut i = items.len() as i32 - 1;
    while i >= 0 {
        if !enabled(&items[i as usize]) {
            return false;
        }
        i -= 1;
    }
    true
}

/// 参照カウント付きフィルタ項目。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefFilterEntry {
    /// サイズ・フラグ（0 でなければ参照加算の対象）
    pub size_flags: i32,
    /// 参照カウント
    pub references: i32,
}

/// 型番号つきフィルタリストの複写時初期化。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterListCopy {
    /// 型番号（複写生成では 3）
    pub filter_type: i32,
    /// 項目列
    pub entries: Vec<RefFilterEntry>,
}

/// 複写生成: 型番号を 3 とし、項目列を複写した後、
/// サイズ・フラグが 0 でない項目の参照を順に 1 増やす。
pub fn copy_filter_list(source: &[RefFilterEntry]) -> FilterListCopy {
    let mut entries = source.to_vec();
    for entry in &mut entries {
        if entry.size_flags != 0 {
            entry.references += 1;
        }
    }
    FilterListCopy { filter_type: 3, entries }
}

/// 新規フィルタリストの配列初期状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterArrayState {
    /// データ有無
    pub has_data: bool,
    /// 要素数
    pub size: i32,
    /// 容量とフラグ（新規は 0x80000000）
    pub capacity_and_flags: u32,
}

/// 新規生成時の配列状態: 空、容量フラグは 0x80000000。
pub fn new_filter_array_state() -> FilterArrayState {
    FilterArrayState { has_data: false, size: 0, capacity_and_flags: 0x8000_0000 }
}

/// 除去対象の探索: 先頭から順に一致を探し、見つかればその添字、
/// なければ -1。原典の走査は先頭一致を goto で抜ける形。
pub fn find_filter_index<T: PartialEq>(items: &[T], target: &T) -> i32 {
    let mut index: i32 = 0;
    let count = items.len() as i32;
    while index < count {
        if &items[index as usize] == target {
            return index;
        }
        index += 1;
    }
    -1
}

/// 除去の中核計算: 見つけた位置へ末尾要素を移し、対象の参照解放が
/// 必要であることを返す。末尾自身なら移動しない。
/// 戻り値は移動元添字（移動なしは None）と、解放対象が存在したか。
pub fn remove_filter_swap<T: Clone>(items: &mut Vec<T>, target: &T) -> (Option<usize>, bool)
where
    T: PartialEq,
{
    let index = find_filter_index(items, target);
    if index < 0 {
        return (None, false);
    }
    let last = items.len() - 1;
    let idx = index as usize;
    let mut moved = None;
    if last != idx {
        items[idx] = items[last].clone();
        moved = Some(last);
    }
    items.truncate(last);
    (moved, true)
}

/// 破棄: 全項目を先頭から順に参照解放する（記録シーム）。
pub fn destroy_filter_list(entries: &[RefFilterEntry], release: &mut dyn FnMut(&RefFilterEntry)) {
    for entry in entries {
        release(entry);
    }
}

/// 配列後片付けの結果状態。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClearedArrayState {
    /// 要素数（0）
    pub element_count: i32,
    /// データ有無（なし）
    pub has_data: bool,
    /// 容量状態（0x80000000）
    pub capacity_state: u32,
    /// 解放すべきバイト数（容量フラグの立っていない場合のみ）
    pub dealloc_bytes: Option<usize>,
}

/// 後片付けの中核: 非空項目の参照を解放して空にし、要素数を 0 にし、
/// 容量の最上位ビットが立っていなければ (容量 & 0x3fffffff) * 4 バイトを
/// 解放対象とし、容量状態を 0x80000000 に戻す。
pub fn clear_filter_array(
    entries: &mut [Option<RefFilterEntry>],
    capacity_state: u32,
    release: &mut dyn FnMut(&RefFilterEntry),
) -> ClearedArrayState {
    for entry in entries.iter_mut() {
        if let Some(e) = entry.take() {
            release(&e);
        }
    }
    let dealloc_bytes = if capacity_state & 0x8000_0000 == 0 {
        Some(((capacity_state & 0x3fff_ffff) as usize) * 4)
    } else {
        None
    };
    ClearedArrayState {
        element_count: 0,
        has_data: false,
        capacity_state: 0x8000_0000,
        dealloc_bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_all() {
        assert!(all_enabled_reverse(&[true, true], &mut |b| *b));
        assert!(!all_enabled_reverse(&[true, false], &mut |b| *b));
        assert!(all_enabled_reverse::<bool>(&[], &mut |b| *b));
        // 逆順評価の確認: 末尾から呼ばれる
        let mut order = Vec::new();
        all_enabled_reverse(&[10, 20, 30], &mut |v| {
            order.push(*v);
            true
        });
        assert_eq!(order, vec![30, 20, 10]);
    }

    #[test]
    fn copy_increments() {
        let src = vec![
            RefFilterEntry { size_flags: 1, references: 2 },
            RefFilterEntry { size_flags: 0, references: 5 },
        ];
        let copy = copy_filter_list(&src);
        assert_eq!(copy.filter_type, 3);
        assert_eq!(copy.entries[0].references, 3);
        assert_eq!(copy.entries[1].references, 5);
        assert_eq!(new_filter_array_state().capacity_and_flags, 0x8000_0000);
    }

    #[test]
    fn remove_swap() {
        let mut v = vec![1, 2, 3];
        let (moved, released) = remove_filter_swap(&mut v, &1);
        assert_eq!(moved, Some(2));
        assert!(released);
        assert_eq!(v, vec![3, 2]);
        let (moved2, released2) = remove_filter_swap(&mut v, &9);
        assert_eq!(moved2, None);
        assert!(!released2);
        assert_eq!(find_filter_index(&[5, 6], &6), 1);
        assert_eq!(find_filter_index(&[5, 6], &7), -1);
    }

    #[test]
    fn clear_array() {
        let mut entries = vec![Some(RefFilterEntry { size_flags: 1, references: 1 }), None];
        let mut released = 0;
        let cleared = clear_filter_array(&mut entries, 4, &mut |_| released += 1);
        assert_eq!(released, 1);
        assert_eq!(cleared.dealloc_bytes, Some(16));
        assert_eq!(cleared.capacity_state, 0x8000_0000);
        let mut e2: Vec<Option<RefFilterEntry>> = vec![];
        let cleared2 = clear_filter_array(&mut e2, 0x8000_0004, &mut |_| {});
        assert_eq!(cleared2.dealloc_bytes, None);
    }
}

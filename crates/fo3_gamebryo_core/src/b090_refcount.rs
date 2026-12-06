//! 参照カウント付きポインタの付け替え、複製、グループ読み込みの下書き。

/// 参照カウント対象のシーム。
pub trait RefCounted {
    /// 参照カウントを 1 増やす。
    fn inc_ref(&mut self);
    /// 参照カウントを 1 減らし、0 になったら自身を削除する（削除を記録）。
    fn dec_ref(&mut self) -> bool;
}

/// 単純な参照カウント対象（テストと中核計算用）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counted {
    /// 参照カウント。
    pub refs: i32,
    /// 削除されたかどうか。
    pub deleted: bool,
}

impl RefCounted for Counted {
    fn inc_ref(&mut self) {
        self.refs += 1;
    }
    fn dec_ref(&mut self) -> bool {
        self.refs -= 1;
        if self.refs == 0 {
            self.deleted = true;
            return true;
        }
        false
    }
}

/// スマートポインタの付け替え：同一対象なら何もしない。異なる場合は
/// 旧対象を減算し、新対象を保持して加算する。空を渡すと旧を減算して空にする。
pub fn set_ref_pointer<T: RefCounted>(current: &mut Option<T>, new: Option<T>) {
    // 同一性はアドレス比較の代わりに、呼び出し側が同一判定できない汎用形では
    // 「両方が Some でポインタ的に同じ」ケースを扱えないため、値の同一性は
    // シームとして呼び出し側の責務とし、ここでは付け替え手順のみを行う。
    if let Some(mut old) = current.take() {
        old.dec_ref();
    }
    if let Some(mut obj) = new {
        obj.inc_ref();
        *current = Some(obj);
    }
}

/// 同一対象への付け替えを避ける版：同一フラグが立っていれば即座に戻る。
pub fn set_ref_pointer_guarded<T: RefCounted>(current: &mut Option<T>, new: Option<T>, same: bool) {
    if same {
        return;
    }
    set_ref_pointer(current, new);
}

/// 変換データ用ポインタの設定：供給があればそのまま保持し、無ければ空にする。
pub fn set_transform_data<T>(slot: &mut Option<T>, data: Option<T>) {
    *slot = data;
}

/// 複製シーム：複製を作り、複製後処理を行ってから複製を返す手順。
pub fn clone_with_process<T: Clone>(source: &T, process: impl Fn(&T)) -> T {
    let clone = source.clone();
    process(source);
    clone
}

/// 複製用プロセス（マップ 2 本持ち）の破棄手順付き複製。
/// プロセスを値 0x101 で構築し、複製と後処理を行い、最後に 2 本の
/// マップを先に clone-map、次に process-map の順で破棄する。
pub struct CloningMaps {
    /// 複製対応表（破棄対象 1）。
    pub clone_map: Option<Vec<u32>>,
    /// 処理対応表（破棄対象 2）。
    pub process_map: Option<Vec<u32>>,
    /// 構築時の種別値。
    pub kind: u32,
}

/// 種別値 0x101 で複製プロセスを構築する。
pub fn make_cloning_maps() -> CloningMaps {
    CloningMaps { clone_map: Some(Vec::new()), process_map: Some(Vec::new()), kind: 0x101 }
}

/// 複製→後処理→マップ破棄（clone-map 先、process-map 後）の順序で実行する。
pub fn clone_with_maps<T: Clone>(source: &T, maps: &mut CloningMaps, process: impl Fn(&T)) -> T {
    let clone = source.clone();
    process(source);
    maps.clone_map = None;
    maps.process_map = None;
    clone
}

/// ストリームへの書出しシーム：対象をストリーム側の仮想呼出へ渡す。
pub fn write_to_stream<T>(stream_calls: &mut Vec<*const T>, this: &T) {
    stream_calls.push(this as *const T);
}

/// 集合生成シーム：集合オブジェクトへ (所有者, 値) を渡して生成させる。
pub fn create_vertex_buffer_set(owner: u32, value: u32, calls: &mut Vec<(u32, u32)>) {
    calls.push((owner, value));
}

/// 型名比較による同一判定：対象が空なら false、両側の型名文字列を
/// 取得して文字列比較し、等しければ true。
pub fn is_same_by_type_name(self_name: Option<&str>, other_name: Option<&str>, other_present: bool) -> bool {
    if !other_present {
        return false;
    }
    match (self_name, other_name) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// バージョン範囲チェック付きグループ読み込み。
/// バージョンが 0x05000006 以上かつ 0x0a010072 未満のときだけ
/// グループ識別子を読み、対応するグループを設定する。
pub fn read_group(version: u32, read_id: impl Fn() -> u32, lookup: impl Fn(u32) -> u32, set: &mut impl FnMut(u32)) {
    if version >= 0x0500_0006 && version < 0x0a01_0072 {
        let group_id = read_id();
        let group = lookup(group_id);
        set(group);
    }
}

/// カメラパス項目の追加に使う配列シーム。
#[derive(Default)]
pub struct GrowArray<T> {
    /// 要素群。
    pub items: Vec<T>,
    /// 増分。
    pub grow_by: usize,
    /// 容量。
    pub capacity: usize,
}

impl<T> GrowArray<T> {
    /// 末尾へ 1 要素追加する。容量不足なら容量を増分だけ広げる。
    pub fn append(&mut self, value: T) {
        if self.items.len() >= self.capacity {
            self.capacity = self.items.len() + self.grow_by;
        }
        self.items.push(value);
    }
}

/// カメラパス項目の 3 件追加：所有者参照、名前 "this" の参照、
/// "m_uiRefCount" の参照カウント値、の順に各 1 件ずつ追加する。
pub fn append_camera_path_entries(
    entries: &mut GrowArray<u64>,
    owner_ref: u64,
    this_ref: u64,
    refcount_ref: u64,
) {
    entries.append(owner_ref);
    entries.append(this_ref);
    entries.append(refcount_ref);
}

/// 値設定シーム：対象へ (値, 0) を渡し、その後保持オブジェクトがあれば
/// その終了呼出を行う。
pub fn set_value_and_notify(value: i32, calls: &mut Vec<(i32, i32)>, held_present: bool, notify: &mut u32) {
    calls.push((value, 0));
    if held_present {
        *notify += 1;
    }
}

/// マップ項目へのキーと値の単純代入。
pub fn set_map_item<K, V>(item: &mut (K, V), key: K, value: V) {
    item.0 = key;
    item.1 = value;
}

/// 呼出結果の蓄積：関数シームを (対象, 値, 1, 件数=1, 1) で呼び、
/// 戻り値を要素数へ加算して戻り値そのものを返す。
pub fn invoke_and_accumulate(
    item_count: &mut u32,
    value: i32,
    f: impl Fn(i32, u32, &mut u32, u32) -> i32,
) -> i32 {
    let mut n: u32 = 1;
    let r = f(value, 1, &mut n, 1);
    *item_count = item_count.wrapping_add(r as u32);
    r
}

/// オブジェクトの書込み蓄積：結果件数を 4 で初期化し、書込みシームの
/// 戻り値をオフセットへ加算する。
pub fn invoke_and_add_offset(
    offset: &mut u32,
    value: i32,
    f: impl Fn(i32, u32, &mut u32, u32) -> u32,
) -> u32 {
    let mut result: u32 = 4;
    let added = f(value, 4, &mut result, 1);
    *offset += added;
    added
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ref_pointer_swap_counts() {
        let mut cur = Some(Counted { refs: 1, deleted: false });
        set_ref_pointer(&mut cur, Some(Counted { refs: 0, deleted: false }));
        assert_eq!(cur.as_ref().unwrap().refs, 1);
        set_ref_pointer(&mut cur, None);
        assert!(cur.is_none());
    }

    #[test]
    fn same_by_name() {
        assert!(is_same_by_type_name(Some("A"), Some("A"), true));
        assert!(!is_same_by_type_name(Some("A"), Some("B"), true));
        assert!(!is_same_by_type_name(Some("A"), Some("A"), false));
    }

    #[test]
    fn read_group_version_window() {
        let mut set_val = 0u32;
        read_group(0x0500_0006, || 7, |id| id * 10, &mut |v| set_val = v);
        assert_eq!(set_val, 70);
        let mut set2 = 0u32;
        read_group(0x0a01_0072, || 7, |id| id * 10, &mut |v| set2 = v);
        assert_eq!(set2, 0);
    }

    #[test]
    fn invoke_accumulates() {
        let mut count = 10u32;
        let r = invoke_and_accumulate(&mut count, 5, |v, _a, n, _b| {
            assert_eq!(*n, 1);
            v * 2
        });
        assert_eq!(r, 10);
        assert_eq!(count, 20);
    }

    #[test]
    fn camera_entries_append_three() {
        let mut arr = GrowArray { items: Vec::new(), grow_by: 2, capacity: 0 };
        append_camera_path_entries(&mut arr, 1, 2, 3);
        assert_eq!(arr.items, vec![1, 2, 3]);
    }
}

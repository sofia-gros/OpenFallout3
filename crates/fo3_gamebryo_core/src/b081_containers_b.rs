//! ストリーム・コンテナまわりの下書き（後半: 保存、キーコピー、変換、子形状再構築）。

/// バイナリ保存のシーム。
pub trait SaveSink {
    /// 符号なし値を保存する。
    fn save_binary_u32(&mut self, value: u32);
    /// リンク ID を保存する。
    fn save_link_id(&mut self, pointer_id: usize);
}

/// リンク対象エントリ。
#[derive(Clone, Copy)]
pub struct LinkEntry {
    /// 対象の識別子（エントリが無い場合は使われない）。
    pub pointer_id: usize,
}

/// エントリ列を保存する: 件数を保存し、各エントリのリンク ID
/// （エントリが無ければ 0）を順に保存し、最後に末尾シームを呼ぶ。
pub fn save_entries(
    entries: &[Option<LinkEntry>],
    sink: &mut dyn SaveSink,
    tail: &dyn Fn(&mut dyn SaveSink),
) {
    sink.save_binary_u32(entries.len() as u32);
    for entry in entries {
        sink.save_link_id(entry.map(|e| e.pointer_id).unwrap_or(0));
    }
    tail(sink);
}

/// キー配列（容量つき）。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct KeyArray {
    /// 要素数。
    pub count: i32,
    /// 容量。
    pub capacity: i32,
    /// データ。
    pub data: Vec<i32>,
}

/// キーの供給元コンテナ。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct KeyContainer {
    /// キー数。
    pub num_keys: i32,
    /// キー列。
    pub keys: Vec<i32>,
}

/// コンテナのキーを情報側の配列へコピーする。
///
/// 先に供給元コピーのシーム（情報アドレス相当のトークンを受け取る）を
/// 呼び、コンテナがある場合のみ: 容量が不足すれば新しい容量を
/// 「2 倍と必要数の大きい方」にして拡張シームを呼び、要素数を設定し、
/// キーを先頭から順にコピーする。
pub fn copy_container_keys_to_info(
    info_keys: &mut KeyArray,
    container: Option<&KeyContainer>,
    copy_from_source: &dyn Fn(),
    reserve: &dyn Fn(&mut KeyArray, i32),
) {
    copy_from_source();
    if let Some(c) = container {
        let cap = info_keys.capacity;
        let n = c.num_keys;
        if cap < n {
            let doubled = 2 * cap;
            let new_cap = if n < doubled { doubled } else { n };
            reserve(info_keys, new_cap);
            info_keys.capacity = new_cap;
        }
        info_keys.count = n;
        if info_keys.data.len() < n as usize {
            info_keys.data.resize(n as usize, 0);
        }
        for i in 0..c.num_keys {
            info_keys.data[i as usize] = c.keys[i as usize];
        }
    }
}

/// 変換適用のシーム（2 つの内部変換器）。
pub trait TransformApplier {
    /// 変換器 A で (変換, ベクトル) を適用する。
    fn apply_a(&mut self, transform: &TransformData, vector: &VectorData);
    /// 変換器 B で (変換, ベクトル) を適用する。
    fn apply_b(&mut self, transform: &TransformData, vector: &VectorData);
}

/// 変換データ（不透明）。
#[derive(Clone, Copy, Default)]
pub struct TransformData(pub [f32; 12]);

/// ベクトルデータ（不透明）。
#[derive(Clone, Copy, Default)]
pub struct VectorData(pub [f32; 4]);

/// 2 つの変換を順に適用する: 先に変換器 A へ (変換 A, ベクトル)、
/// 次に変換器 B へ (変換 B, ベクトル)。
pub fn apply_two_transforms(
    applier: &mut dyn TransformApplier,
    transform_a: &TransformData,
    transform_b: &TransformData,
    vector: &VectorData,
) {
    applier.apply_a(transform_a, vector);
    applier.apply_b(transform_b, vector);
}

/// 子形状の複製リスト再構築（部分着地）。
///
/// 中核計算: 現在の子形状からラッパ一覧を控え、リストを空にし、
/// 控えと同じ数まで再拡張し、各要素について複製マップに無ければ
/// 複製シームで作って内側形状を取り出し、スロットへ書く。各反復の
/// 最後に基底メンバコピーのシームを呼ぶ。
/// 複製・マップ・基底コピーはシーム。
pub fn rebuild_child_shape_list(
    child_shapes: &mut Vec<Option<usize>>,
    wrapper_of: &dyn Fn(usize) -> Option<usize>,
    clone_map_get: &dyn Fn(usize) -> Option<usize>,
    make_clone_inner: &dyn Fn(usize) -> usize,
    copy_members_base: &dyn Fn(),
) {
    let mut children: Vec<Option<usize>> = Vec::new();
    for shape in child_shapes.iter() {
        children.push(shape.and_then(|s| wrapper_of(s)));
    }
    child_shapes.clear();
    child_shapes.resize(children.len(), None);
    for (j, child) in children.iter().enumerate() {
        if let Some(wrapper) = child {
            if clone_map_get(*wrapper).is_none() {
                let inner = make_clone_inner(*wrapper);
                child_shapes[j] = Some(inner);
            }
        }
        copy_members_base();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b081_containers::*;
    use std::cell::RefCell;

    struct Stream(u32);
    impl UnsignedStream for Stream {
        fn read_unsigned_integer(&mut self) -> u32 {
            self.0 += 1;
            123
        }
    }

    #[test]
    fn load_reads_then_tail() {
        let order = RefCell::new(Vec::new());
        let mut s = Stream(0);
        load_from_stream(&mut s, &|_| order.borrow_mut().push("tail"));
        assert_eq!(s.0, 1);
        assert_eq!(*order.borrow(), vec!["tail"]);
    }

    struct Target(RefCell<Vec<i32>>);
    impl MethodTarget for Target {
        fn call_method_at_54(&mut self, v: i32) {
            self.0.borrow_mut().push(v);
        }
    }

    #[test]
    fn apply_entries_and_inner_dispatch() {
        let hits = RefCell::new(Vec::new());
        let mut t1 = Target(RefCell::new(Vec::new()));
        let mut t2 = Target(RefCell::new(Vec::new()));
        let mut list = EntryList {
            count: 2,
            entries: vec![Some(&mut t1), Some(&mut t2)],
        };
        apply_to_all_entries(Some(&mut list), 9, &|v| hits.borrow_mut().push(v));
        assert_eq!(*hits.borrow(), vec![9]);
        // 空リストでは内部ディスパッチも呼ばれない。
        let hits2 = RefCell::new(Vec::new());
        let mut empty = EntryList { count: 0, entries: vec![] };
        apply_to_all_entries(Some(&mut empty), 9, &|v| hits2.borrow_mut().push(v));
        assert!(hits2.borrow().is_empty());
    }

    #[test]
    fn compare_data_cases() {
        let l = CompareBlock { values: vec![1, 2, 3], count: 3 };
        let r = CompareBlock { values: vec![1, 2, 3], count: 3 };
        assert!(compare_data(Some(&l), Some(&r), true));
        let r2 = CompareBlock { values: vec![1, 9, 3], count: 3 };
        assert!(!compare_data(Some(&l), Some(&r2), true));
        let r3 = CompareBlock { values: vec![1, 2], count: 2 };
        assert!(!compare_data(Some(&l), Some(&r3), true));
        assert!(!compare_data(Some(&l), Some(&r), false));
    }

    struct FakeConstraint {
        holder: Option<usize>,
        has_world: bool,
        in_world: bool,
        flags: u32,
        log: RefCell<Vec<&'static str>>,
    }
    impl ConstraintLike for FakeConstraint {
        fn holder(&self) -> Option<usize> {
            self.holder
        }
        fn holder_has_world(&self, _h: usize) -> bool {
            self.has_world
        }
        fn prepare(&mut self, _c: i32) {
            self.log.borrow_mut().push("prepare");
        }
        fn is_in_world(&self) -> bool {
            self.in_world
        }
        fn flags(&self) -> u32 {
            self.flags
        }
        fn add(&mut self, _c: i32) {
            self.log.borrow_mut().push("add");
        }
    }

    #[test]
    fn update_entries_add_path() {
        let mut c = FakeConstraint {
            holder: None,
            has_world: false,
            in_world: false,
            flags: 0,
            log: RefCell::new(Vec::new()),
        };
        let mut entries = vec![Some(ConstraintEntry {
            filter_info: 0x0000_1234,
            constraint: Some(&mut c),
            entity: 55,
        })];
        let param = ConstraintParam { count: 0, entity: 55, info_filter: 0xabcd_0000 };
        let warned = RefCell::new(0);
        let result = update_constraint_entries(
            &mut entries,
            &param,
            true,
            &|_| {},
            &|| *warned.borrow_mut() += 1,
        );
        assert!(!result);
        assert_eq!(entries[0].as_ref().unwrap().filter_info, 0xabcd_1234);
        assert_eq!(*warned.borrow(), 1);
    }

    #[test]
    fn update_entries_missing_constraint_sets_result() {
        let mut entries: Vec<Option<ConstraintEntry>> =
            vec![Some(ConstraintEntry { filter_info: 0, constraint: None, entity: 1 })];
        let param = ConstraintParam { count: 1, entity: 7, info_filter: 0 };
        let set = RefCell::new(Vec::new());
        let result = update_constraint_entries(
            &mut entries,
            &param,
            true,
            &|e| set.borrow_mut().push(e),
            &|| {},
        );
        assert!(result);
        assert_eq!(*set.borrow(), vec![7]);
    }

    struct Sink(RefCell<Vec<usize>>);
    impl SaveSink for Sink {
        fn save_binary_u32(&mut self, v: u32) {
            self.0.borrow_mut().push(v as usize);
        }
        fn save_link_id(&mut self, id: usize) {
            self.0.borrow_mut().push(id);
        }
    }

    #[test]
    fn save_entries_order() {
        let sink = Sink(RefCell::new(Vec::new()));
        let mut sink = sink;
        save_entries(
            &[Some(LinkEntry { pointer_id: 10 }), None, Some(LinkEntry { pointer_id: 30 })],
            &mut sink,
            &|_| {},
        );
        assert_eq!(*sink.0.borrow(), vec![3, 10, 0, 30]);
    }

    #[test]
    fn copy_keys_grows_to_needed() {
        let mut arr = KeyArray { count: 0, capacity: 2, data: vec![0, 0] };
        let c = KeyContainer { num_keys: 5, keys: vec![1, 2, 3, 4, 5] };
        copy_container_keys_to_info(&mut arr, Some(&c), &|| {}, &|_, _| {});
        assert_eq!(arr.capacity, 5);
        assert_eq!(arr.count, 5);
        assert_eq!(arr.data, vec![1, 2, 3, 4, 5]);
        // 2 倍で足りる場合は 2 倍。
        let mut arr2 = KeyArray { count: 0, capacity: 4, data: vec![0; 4] };
        let c2 = KeyContainer { num_keys: 6, keys: vec![9; 6] };
        copy_container_keys_to_info(&mut arr2, Some(&c2), &|| {}, &|_, _| {});
        assert_eq!(arr2.capacity, 8);
    }

    #[test]
    fn rebuild_child_list_uses_clone() {
        let mut shapes: Vec<Option<usize>> = vec![Some(100), Some(200)];
        rebuild_child_shape_list(
            &mut shapes,
            &|s| Some(s + 1),
            &|_| None,
            &|w| w + 1000,
            &|| {},
        );
        assert_eq!(shapes, vec![Some(1101), Some(1201)]);
    }
}

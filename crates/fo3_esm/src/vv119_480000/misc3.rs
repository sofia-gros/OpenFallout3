//! キュー・テーブル検索まわりの小関数。正典根拠:
//! vv-117/canon/0049c570.txt, 0049c7a0.txt, 0049c3a0.txt, 0049caf0.txt。

/// 名前付きノードの初期化対象 (0049c570 の対象型)。
pub struct NamedNodeState {
    /// 確保された 8 バイト (2 ワード、ゼロ初期化)。
    pub block: Option<[u32; 2]>,
    /// フラグ B0。
    pub flag_b0: u8,
    /// 設定された名前ハンドル。
    pub name_handle: Option<u32>,
}

/// 正典 0049c570: 8 バイトを確保してゼロ初期化し保持する (確保は
/// モデルでは常に成功する)。flag_b0 が非 0 なら第 1 のグローバルを、
/// そうでなければ第 2 のグローバルを名前として設定する。
pub fn named_node_init(state: &mut NamedNodeState, global_a: u32, global_b: u32) {
    state.block = Some([0, 0]);
    if state.flag_b0 != 0 {
        state.name_handle = Some(global_a);
    } else {
        state.name_handle = Some(global_b);
    }
}

/// グローバルな現在オブジェクトとリスト (0049c7a0 の対象)。
pub struct GlobalRegistry {
    /// 現在オブジェクトの識別子。
    pub current: Option<u32>,
    /// リスト (先頭が index 0、各要素は旧 current の識別子)。
    pub list: Vec<u32>,
}

/// 正典 0049c7a0: コンストラクタ。基底を引数 0 で構築し、0049c570 の
/// 初期化を行い、グローバル current があればそれを要素とするノード
/// を作ってグローバルリストの先頭へ付け、最後に current を自分に
/// する。self_id は自分の識別子、init_state は 0049c570 側の状態。
pub fn registry_object_new(
    registry: &mut GlobalRegistry,
    self_id: u32,
    init_state: &mut NamedNodeState,
    global_a: u32,
    global_b: u32,
) {
    named_node_init(init_state, global_a, global_b);
    if let Some(cur) = registry.current {
        registry.list.insert(0, cur);
    }
    registry.current = Some(self_id);
}

/// アニメーション状態 (value5C を持つ)。
pub struct AnimState {
    /// 値 5C。
    pub value5c: f32,
}

/// ソース (添字でラッパーを引く)。
pub trait AnimSource {
    /// 添字のラッパーの状態を得る (ラッパー自体は常に返る正典の形を、
    /// 状態の有無で表す)。
    fn lookup_state(&mut self, index: i32) -> Option<&mut AnimState>;
    /// 添字のラッパーの識別子を得る。
    fn lookup_id(&mut self, index: i32) -> u32;
}

/// 適用先 (ラッパーを適用する)。
pub trait AnimSink {
    /// ラッパーを適用する。
    fn apply(&mut self, wrapper_id: u32);
}

/// 正典 0049c3a0: 子の選択。source の添字 3 のラッパーから状態を得て、
/// 状態があれば value5C = 1.0 にする。次に index を (volatile 読みで)
/// そのまま選択値とし、source のその添字のラッパーを適用する。
pub fn anim_select_child(source: &mut dyn AnimSource, index: i32, sink: &mut dyn AnimSink) {
    if let Some(state) = source.lookup_state(3) {
        state.value5c = 1.0;
    }
    let selected = index;
    let id = source.lookup_id(selected);
    sink.apply(id);
}

/// テーブルレコード (0x14 バイト側)。
pub struct TableRecordPtr {
    /// ポインタ (0 は空)。
    pub ptr: u32,
}

/// テーブルレコード (0x10 バイト側)。
pub struct TableRecordData {
    /// バイト 0C。
    pub byte0c: u8,
    /// バイト 0D (戻り値になる)。
    pub byte0d: u8,
}

/// 比較関数 (0 で一致、正典の外部比較関数)。
pub trait ItemCompare {
    /// 比較する。
    fn compare(&mut self, item: u32, p: u32) -> i32;
}

/// テーブル所有者。
pub struct TableOwner {
    /// 件数。
    pub count: u32,
    /// 文脈値 (報告に使う)。
    pub context: i32,
    /// ポインタレコード列。
    pub records_ptr: Vec<TableRecordPtr>,
    /// データレコード列。
    pub records_data: Vec<TableRecordData>,
    /// 報告回数。
    pub reports: u32,
}

/// 正典 0049caf0: テーブル検索。i = 0..count の順に、ポインタが 0 の
/// レコードでは報告を行い、そうでなく比較が 0 (一致) なら out_idx に
/// i を書いてデータレコードの byte0D を返す。最後まで無ければ 0。
pub fn table_search(
    owner: &mut TableOwner,
    p: u32,
    out_idx: Option<&mut u32>,
    cmp: &mut dyn ItemCompare,
) -> u8 {
    for i in 0..owner.count as usize {
        if owner.records_ptr[i].ptr == 0 {
            owner.reports += 1;
        } else if cmp.compare(owner.records_ptr[i].ptr, p) == 0 {
            if let Some(out) = out_idx {
                *out = i as u32;
            }
            return owner.records_data[i].byte0d;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_init_branches() {
        let mut s = NamedNodeState { block: None, flag_b0: 1, name_handle: None };
        named_node_init(&mut s, 111, 222);
        assert_eq!(s.block, Some([0, 0]));
        assert_eq!(s.name_handle, Some(111));
        let mut s2 = NamedNodeState { block: None, flag_b0: 0, name_handle: None };
        named_node_init(&mut s2, 111, 222);
        assert_eq!(s2.name_handle, Some(222));
    }

    #[test]
    fn registry_chain() {
        let mut reg = GlobalRegistry { current: None, list: vec![] };
        let mut st = NamedNodeState { block: None, flag_b0: 0, name_handle: None };
        registry_object_new(&mut reg, 1, &mut st, 0, 0);
        assert_eq!(reg.current, Some(1));
        assert!(reg.list.is_empty());
        registry_object_new(&mut reg, 2, &mut st, 0, 0);
        assert_eq!(reg.current, Some(2));
        assert_eq!(reg.list, vec![1]);
    }

    struct Src {
        state: AnimState,
    }
    impl AnimSource for Src {
        fn lookup_state(&mut self, index: i32) -> Option<&mut AnimState> {
            if index == 3 {
                Some(&mut self.state)
            } else {
                None
            }
        }
        fn lookup_id(&mut self, index: i32) -> u32 {
            (index * 10) as u32
        }
    }
    struct Sink {
        applied: Vec<u32>,
    }
    impl AnimSink for Sink {
        fn apply(&mut self, wrapper_id: u32) {
            self.applied.push(wrapper_id);
        }
    }

    #[test]
    fn anim_select_sets_and_applies() {
        let mut src = Src { state: AnimState { value5c: 0.0 } };
        let mut sink = Sink { applied: vec![] };
        anim_select_child(&mut src, 5, &mut sink);
        assert_eq!(src.state.value5c, 1.0);
        assert_eq!(sink.applied, vec![50]);
    }

    struct Cmp;
    impl ItemCompare for Cmp {
        fn compare(&mut self, item: u32, p: u32) -> i32 {
            if item == p {
                0
            } else {
                1
            }
        }
    }

    #[test]
    fn table_search_paths() {
        let mut owner = TableOwner {
            count: 3,
            context: 0,
            records_ptr: vec![
                TableRecordPtr { ptr: 0 },
                TableRecordPtr { ptr: 7 },
                TableRecordPtr { ptr: 9 },
            ],
            records_data: vec![
                TableRecordData { byte0c: 0, byte0d: 10 },
                TableRecordData { byte0c: 0, byte0d: 20 },
                TableRecordData { byte0c: 0, byte0d: 30 },
            ],
            reports: 0,
        };
        let mut idx = 0u32;
        let r = table_search(&mut owner, 9, Some(&mut idx), &mut Cmp);
        assert_eq!(r, 30);
        assert_eq!(idx, 2);
        assert_eq!(owner.reports, 1);
        assert_eq!(table_search(&mut owner, 123, None, &mut Cmp), 0);
    }
}

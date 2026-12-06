//! BV ツリー衝突エージェントの計算モデル（下書き）。
//!
//! リスナ通知・接触処理の振り分け・ストリーム書き込み・線形キャスト・
//! 貫通取得を台帳トレースの計算順序そのままにモデル化する。
//! 形状コンテナやディスパッチャは名前つきシームとして渡す。

/// 空エージェントを表す番兵トークン。
pub const NULL_AGENT_TOKEN: usize = 0;
/// 容量状態の確保済みフラグ。
pub const CAPACITY_ALLOCATED_FLAG: u32 = 0x8000_0000;
/// 容量状態の実容量マスク。
pub const CAPACITY_MASK: u32 = 0x3fff_ffff;

/// リスナつき項目のモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListenerEntry {
    /// リスナ識別子（0 = 無し）。
    pub listener_id: usize,
    /// 値つき通知対象のオブジェクト識別子（0 = 無し）。
    pub object_id: usize,
}

/// リスナ全通知と自己破棄: 各項目についてリスナが有れば引数つきで通知し、
/// 走査の最後に自分を破棄済みにする。
pub fn dispatch_to_listeners(
    entries: &[ListenerEntry],
    arg: usize,
    notify: &dyn Fn(usize, usize),
) -> bool {
    for e in entries {
        if e.listener_id != 0 {
            notify(e.listener_id, arg);
        }
    }
    true // 破棄済み
}

/// 値つき全通知: 各項目についてオブジェクトが有れば値つきで通知する。
pub fn notify_entries_with_value(entries: &[ListenerEntry], value: i32, notify: &dyn Fn(usize, i32)) {
    for e in entries {
        if e.object_id != 0 {
            notify(e.object_id, value);
        }
    }
}

/// エージェント項目のモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentEntry {
    /// 形状キー。
    pub key: u32,
    /// 衝突エージェント識別子（番兵トークン = 空）。
    pub agent_id: usize,
    /// ストリーム書き込み用の保持オブジェクト識別子。
    pub held_id: usize,
}

/// 接触処理の振り分け: 各項目について形状を取り、フィルタが有効なら
/// （エージェントが空なら生成シーム、それ以外は接触処理シーム）、
/// 無効なら（エージェントが有れば後片付けシームを呼んで空へ戻す）。
pub fn process_collection_contacts(
    entries: &mut [AgentEntry],
    shape_for_key: &dyn Fn(u32) -> u32,
    filter_enabled: &dyn Fn(u32) -> bool,
    create_agent: &dyn Fn(u32) -> usize,
    process: &dyn Fn(usize, u32),
    cleanup: &dyn Fn(usize),
) {
    for e in entries.iter_mut() {
        let shape = shape_for_key(e.key);
        if filter_enabled(shape) {
            if e.agent_id == NULL_AGENT_TOKEN {
                e.agent_id = create_agent(shape);
            } else {
                process(e.agent_id, shape);
            }
        } else if e.agent_id != NULL_AGENT_TOKEN {
            cleanup(e.agent_id);
            e.agent_id = NULL_AGENT_TOKEN;
        }
    }
}

/// ストリーム書き込みシーム。
pub trait AgentStream {
    /// ヘッダ書き込み。
    fn write_header(&mut self, name: &str, version: u32, size: usize);
    /// 配列書き込み。
    fn write_array(&mut self, name: &str, version: u32, bytes: usize, count: usize);
    /// 参照書き込み。
    fn write_ref(&mut self, name: &str, version: u32, id: usize);
}

/// ストリーム書き込み: ヘッダ "BvTreeAgt" を書き、フラグ最上位ビットが
/// 無ければ "AgentPtrs" 配列（バイト数 = 項目数×要素サイズ、件数 =
/// フラグ下位×要素サイズ）を書き、各項目の保持オブジェクトが有れば
/// "Agent" 参照を書く。
pub fn bv_tree_write_to_stream(
    entries: &[AgentEntry],
    flags: u32,
    elem_size: usize,
    self_size: usize,
    stream: &mut dyn AgentStream,
) {
    stream.write_header("BvTreeAgt", 8, self_size);
    if (flags & CAPACITY_ALLOCATED_FLAG) == 0 {
        stream.write_array(
            "AgentPtrs",
            8,
            entries.len() * elem_size,
            (flags & CAPACITY_MASK) as usize * elem_size,
        );
    }
    for e in entries {
        if e.held_id != 0 {
            stream.write_ref("Agent", 8, e.held_id);
        }
    }
}

/// ヒット列ストレージのモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct HitStorage {
    /// ヒットした形状キーの列。
    pub keys: Vec<u32>,
    /// 容量状態（フラグつき）。
    pub capacity_state: u32,
}

impl HitStorage {
    /// 128 件の内蔵ストレージで初期化した状態。
    pub fn new_inline() -> Self {
        Self { keys: Vec::new(), capacity_state: 128 | CAPACITY_ALLOCATED_FLAG }
    }
}

/// 線形キャスト: AABB ヒット列を取り、各キーについて形状を設定して
/// ディスパッチャの線形キャスト関数シームを呼ぶ。最後に、容量状態の
/// 確保済みフラグが無ければ解放シームを呼ぶ（件数×4 バイト、種別 0x17）。
pub fn bv_tree_linear_cast(
    hit_keys: &[u32],
    storage: &HitStorage,
    set_shape: &dyn Fn(u32) -> u32,
    linear_cast: &dyn Fn(u32, u32),
    type_a: u32,
    free: &dyn Fn(usize, u32),
) {
    for &key in hit_keys {
        let shape = set_shape(key);
        linear_cast(type_a, shape);
    }
    if (storage.capacity_state & CAPACITY_ALLOCATED_FLAG) != 0 {
        return;
    }
    let count = storage.capacity_state & CAPACITY_MASK;
    free((count * 4) as usize, 0x17);
}

/// 貫通取得: ヒット列を取り、フィルタが有効なキーについて子形状を設定し、
/// ディスパッチャ表の添字 (typeA + 13) * 32 + 子種別 で選んだ
/// コールバックシームを呼ぶ。最後に、容量の確保済みフラグが無ければ
/// 解放シームを呼ぶ（容量×4 バイト、種別 0x17）。
#[allow(clippy::too_many_arguments)]
pub fn bv_tree_get_penetrations(
    hit_keys: &[u32],
    capacity: u32,
    type_a: u32,
    filter_enabled: &dyn Fn(u32) -> bool,
    child_shape: &dyn Fn(u32) -> u32, // 子形状の種別を返す
    dispatcher_types: &[u8],
    callback: &dyn Fn(u8, u32),
    free: &dyn Fn(usize, u32),
) {
    for &key in hit_keys {
        if filter_enabled(key) {
            let child_type = child_shape(key);
            let index = dispatcher_types[((type_a + 13) * 32 + child_type) as usize];
            callback(index, key);
        }
    }
    if (capacity & CAPACITY_ALLOCATED_FLAG) == 0 {
        let cap = capacity & CAPACITY_MASK;
        free((cap * 4) as usize, 0x17);
    }
}

/// 線形キャスト登録エントリ（サンク）: 5 引数をそのまま線形キャストへ転送する。
pub fn bv_tree_linear_cast_thunk(
    args: [usize; 5],
    forward: &dyn Fn([usize; 5]),
) {
    forward(args);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn listeners_notified_and_self_destroyed() {
        let calls = RefCell::new(Vec::new());
        let entries = vec![
            ListenerEntry { listener_id: 3, object_id: 0 },
            ListenerEntry { listener_id: 0, object_id: 0 },
            ListenerEntry { listener_id: 5, object_id: 0 },
        ];
        let destroyed = dispatch_to_listeners(&entries, 42, &|id, arg| calls.borrow_mut().push((id, arg)));
        assert!(destroyed);
        assert_eq!(*calls.borrow(), vec![(3, 42), (5, 42)]);
    }

    #[test]
    fn contacts_create_process_cleanup() {
        let mut entries = vec![
            AgentEntry { key: 1, agent_id: 0, held_id: 0 },
            AgentEntry { key: 2, agent_id: 77, held_id: 0 },
            AgentEntry { key: 3, agent_id: 88, held_id: 0 },
        ];
        process_collection_contacts(
            &mut entries,
            &|k| k * 10,
            &|shape| shape != 30,
            &|shape| 1000 + shape as usize,
            &|_, _| {},
            &|_| {},
        );
        assert_eq!(entries[0].agent_id, 1010); // 生成
        assert_eq!(entries[1].agent_id, 77); // 処理のみ
        assert_eq!(entries[2].agent_id, 0); // 後片付けで空へ
    }

    struct RecStream(Vec<String>);
    impl AgentStream for RecStream {
        fn write_header(&mut self, name: &str, v: u32, size: usize) {
            self.0.push(format!("H {name} {v} {size}"));
        }
        fn write_array(&mut self, name: &str, v: u32, bytes: usize, count: usize) {
            self.0.push(format!("A {name} {v} {bytes} {count}"));
        }
        fn write_ref(&mut self, name: &str, v: u32, id: usize) {
            self.0.push(format!("R {name} {v} {id}"));
        }
    }

    #[test]
    fn write_stream_flag_branches() {
        let entries = vec![AgentEntry { key: 0, agent_id: 0, held_id: 9 }, AgentEntry { key: 0, agent_id: 0, held_id: 0 }];
        let mut s = RecStream(Vec::new());
        bv_tree_write_to_stream(&entries, 2, 16, 64, &mut s);
        assert_eq!(s.0, vec!["H BvTreeAgt 8 64", "A AgentPtrs 8 32 32", "R Agent 8 9"]);
        let mut s2 = RecStream(Vec::new());
        bv_tree_write_to_stream(&entries, 0x8000_0002, 16, 64, &mut s2);
        assert_eq!(s2.0, vec!["H BvTreeAgt 8 64", "R Agent 8 9"]);
    }

    #[test]
    fn linear_cast_free_rule() {
        let freed = RefCell::new(Vec::new());
        let mut storage = HitStorage::new_inline();
        bv_tree_linear_cast(&[1, 2], &storage, &|k| k, &|_, _| {}, 0, &|b, t| freed.borrow_mut().push((b, t)));
        assert!(freed.borrow().is_empty());
        storage.capacity_state = 5;
        bv_tree_linear_cast(&[1], &storage, &|k| k, &|_, _| {}, 0, &|b, t| freed.borrow_mut().push((b, t)));
        assert_eq!(*freed.borrow(), vec![(20, 0x17)]);
    }

    #[test]
    fn penetrations_index_formula() {
        let seen = RefCell::new(Vec::new());
        let mut types = vec![0u8; 4096];
        types[((2 + 13) * 32 + 7) as usize] = 42;
        bv_tree_get_penetrations(
            &[10, 11],
            0x8000_0004,
            2,
            &|k| k == 10,
            &|_| 7,
            &types,
            &|idx, key| seen.borrow_mut().push((idx, key)),
            &|_, _| panic!(),
        );
        assert_eq!(*seen.borrow(), vec![(42, 10)]);
    }
}

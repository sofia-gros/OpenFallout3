//! B033 ドラフト: 0042 台帳ブロックの小物群 (サンプラ間引き、
//! 間接参照解放、マップ検索、キュー投入タスク、ガードつきプール
//! 所有者、ハザードポインタつきキュー、ヘルメットタスク、
//! カテゴリ分類)。
//!
//! 外部依存は名前付きシーム (引数) として明示する。

use std::collections::HashMap;

/// サンプル追加の間引き判定。前処理シームを先に呼び、直近サンプル
/// からの経過が最小間隔未満なら追加しない。
pub fn sampler_maybe_add(
    samples: &mut Vec<f32>,
    now: f32,
    min_interval: f32,
    pre_update: &mut dyn FnMut(),
) -> bool {
    pre_update();
    if let Some(&last) = samples.last() {
        if now - last < min_interval {
            return false;
        }
    }
    samples.push(now);
    true
}

/// 間接参照の解放。対象があればその参照数を 1 減らし、基底側の
/// 後始末シームは常時呼ぶ。戻り値は減算後の参照数。
pub fn release_indirect_refcount(
    refcount: Option<&mut i32>,
    base_cleanup: &mut dyn FnMut(),
) -> Option<i32> {
    let after = refcount.map(|rc| {
        *rc -= 1;
        *rc
    });
    base_cleanup();
    after
}

/// 文字列マップ検索。出力は先に空へ戻し、見つかれば値を設定して
/// 真、見つからなければ偽を返す。
pub fn lookup_map_entry(
    map: &HashMap<String, u64>,
    path: &str,
    out: &mut Option<u64>,
) -> bool {
    *out = None;
    if let Some(&found) = map.get(path) {
        *out = Some(found);
        return true;
    }
    false
}

/// キュー投入タスクの実行ガード。アイテムと対象の両方が有効な
/// 場合のみタスクを生成して実行シームを呼ぶ。
pub fn run_queued_magic_item(
    item: Option<u64>,
    target: Option<u64>,
    owner: u64,
    run: &mut dyn FnMut(u64, u64, u64),
) -> bool {
    if let (Some(item), Some(target)) = (item, target) {
        run(item, target, owner);
        return true;
    }
    false
}

/// ガードつきプール所有者 (生成時に TLS スロットを 6 へ差し替え、
/// 生成完了時に元の値へ戻す)。
#[derive(Clone, Debug)]
pub struct GuardedPoolOwner {
    /// ゼロフィールド
    pub zero: u32,
    /// アイテム数 (= m)
    pub count: usize,
    /// アイテム配列 (m 個)
    pub items: Vec<u64>,
    /// ワード配列 (n × 3 個)
    pub data: Vec<u16>,
    /// 値 (= v)
    pub value: i32,
    /// 追加ブロックの要素数 (= n)
    pub extra_len: usize,
}

/// プール所有者を生成する。ガードが TLS スロットを 6 にしている
/// 間に各配列を確保し、最後に元の値へ戻す。
pub fn guarded_pool_owner_new(n: usize, m: usize, v: i32, tls_slot: &mut i32) -> GuardedPoolOwner {
    let old = *tls_slot;
    *tls_slot = 6;
    let owner = GuardedPoolOwner {
        zero: 0,
        count: m,
        items: vec![0; m],
        data: vec![0; n * 3],
        value: v,
        extra_len: n,
    };
    *tls_slot = old;
    owner
}

/// ハザードポインタつきキューの操作シーム。
pub trait HazardQueueOps {
    /// 現在の末尾ノード ID を読む。
    fn tail(&self) -> usize;
    /// ノードの次リンクを読む。
    fn next(&self, node: usize) -> Option<usize>;
    /// 末尾を CAS で差し替える (成功で真)。
    fn cas_tail(&mut self, expected: usize, new: usize) -> bool;
    /// 次リンクを CAS で差し替える (成功で真)。
    fn cas_next(&mut self, node: usize, expected: Option<usize>, new: Option<usize>) -> bool;
    /// ハザードポインタを設定する。
    fn set_hazard(&mut self, node: Option<usize>);
    /// 投入完了を通知する。
    fn notify(&mut self);
}

/// ハザードポインタつきキューへノードを投入する。末尾を読み、
/// ハザードへ記録して再確認し、次リンクがあれば末尾前進を助け、
/// 空いていれば CAS でつなぐ。最後に通知し、末尾 CAS を試みて
/// ハザードを空へ戻す。
pub fn hazard_queue_push(ops: &mut dyn HazardQueueOps, node: usize) {
    let mut tail;
    loop {
        tail = ops.tail();
        ops.set_hazard(Some(tail));
        if tail != ops.tail() {
            continue;
        }
        let next = ops.next(tail);
        if tail != ops.tail() {
            continue;
        }
        if let Some(next) = next {
            ops.cas_tail(tail, next);
            continue;
        }
        if ops.cas_next(tail, None, Some(node)) {
            break;
        }
    }
    ops.notify();
    let last = tail;
    ops.cas_tail(last, node);
    ops.set_hazard(None);
}

/// ヘルメットタスク (基底は所有者、対象アクタを保持)。
#[derive(Clone, Copy, Debug)]
pub struct QueuedHelmet {
    /// 基底の所有者 ID
    pub owner: u64,
    /// アクタ ID
    pub actor: u64,
    /// フラグ (初期値 false)
    pub field_120: bool,
    /// アクタ側フィールドのコピー
    pub field_11c: u32,
}

/// ヘルメットタスクを生成する。未使用引数は受け取るだけ。
pub fn queued_helmet_new(actor: u64, actor_field: u32, owner: u64, _unused: u32) -> QueuedHelmet {
    QueuedHelmet {
        owner,
        actor,
        field_120: false,
        field_11c: actor_field,
    }
}

/// 引数フィールドによるカテゴリ分類。42/43 は 3、指定の 10 値は
/// 2、それ以外は 1。
pub fn classify_argument_category(field: i32) -> i32 {
    match field {
        42 | 43 => 3,
        24 | 25 | 26 | 29 | 31 | 40 | 41 | 46 | 47 | 50 => 2,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampler_throttle() {
        let mut samples = vec![10.0f32];
        let mut calls = 0;
        assert!(!sampler_maybe_add(&mut samples, 10.5, 1.0, &mut || calls += 1));
        assert_eq!(calls, 1);
        assert!(sampler_maybe_add(&mut samples, 11.0, 1.0, &mut || calls += 1));
        assert_eq!(samples, vec![10.0, 11.0]);
    }

    #[test]
    fn refcount_and_lookup() {
        let mut rc = 3;
        let mut cleaned = false;
        assert_eq!(
            release_indirect_refcount(Some(&mut rc), &mut || cleaned = true),
            Some(2)
        );
        assert!(cleaned);
        let mut map = HashMap::new();
        map.insert("a/b".to_string(), 9u64);
        let mut out = Some(1);
        assert!(lookup_map_entry(&map, "a/b", &mut out));
        assert_eq!(out, Some(9));
        assert!(!lookup_map_entry(&map, "x", &mut out));
        assert_eq!(out, None);
    }

    #[test]
    fn pool_owner_and_category() {
        let mut tls = 1;
        let owner = guarded_pool_owner_new(2, 3, -5, &mut tls);
        assert_eq!(tls, 1);
        assert_eq!(owner.items.len(), 3);
        assert_eq!(owner.data.len(), 6);
        assert_eq!(owner.value, -5);
        assert_eq!(classify_argument_category(42), 3);
        assert_eq!(classify_argument_category(29), 2);
        assert_eq!(classify_argument_category(7), 1);
    }

    struct VecQueue {
        nexts: Vec<Option<usize>>,
        tail: usize,
        hazard: Option<usize>,
        notified: bool,
    }
    impl HazardQueueOps for VecQueue {
        fn tail(&self) -> usize {
            self.tail
        }
        fn next(&self, node: usize) -> Option<usize> {
            self.nexts[node]
        }
        fn cas_tail(&mut self, expected: usize, new: usize) -> bool {
            if self.tail == expected {
                self.tail = new;
                true
            } else {
                false
            }
        }
        fn cas_next(&mut self, node: usize, expected: Option<usize>, new: Option<usize>) -> bool {
            if self.nexts[node] == expected {
                self.nexts[node] = new;
                true
            } else {
                false
            }
        }
        fn set_hazard(&mut self, node: Option<usize>) {
            self.hazard = node;
        }
        fn notify(&mut self) {
            self.notified = true;
        }
    }

    #[test]
    fn hazard_push_links_node() {
        let mut queue = VecQueue {
            nexts: vec![None, None],
            tail: 0,
            hazard: None,
            notified: false,
        };
        hazard_queue_push(&mut queue, 1);
        assert_eq!(queue.nexts[0], Some(1));
        assert_eq!(queue.tail, 1);
        assert!(queue.notified);
        assert_eq!(queue.hazard, None);
    }
}

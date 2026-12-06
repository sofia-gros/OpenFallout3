//! Mixed single functions: an outer-object constructor wrapping an
//! inner string-like member, a default constructor, a state query, a
//! worker stop, and a pooled list append.

// ---- outer constructor (ledger S023:51) ----

/// Source object; only its word at offset 0x1c is read.
#[derive(Clone, Copy, Default)]
pub struct OuterSource {
    pub field1c: i32,
}

/// Inner member: a string-like storage whose length word, size word
/// and first byte are reset before the assign seam runs.
#[derive(Clone, Copy, Default)]
pub struct InnerMember {
    pub byte04: u8,
    pub size14: i32,
    pub length18: i32,
    pub field1c: i32,
}

/// Outer object.
#[derive(Clone, Copy, Default)]
pub struct OuterObject {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub inner: InnerMember,
    pub flag2c: u8,
    pub flag2d: u8,
}

/// Constructor trace: store a, b, c; reset the inner member in the
/// order length = 0xf, size = 0, byte = 0; call the assign seam with
/// (source, 0, -1); copy the source's field1c into the inner member;
/// store flag2c = p5 and flag2d = 0. The object itself is the result
/// (modelled by the in-place construction).
pub fn construct_outer(
    obj: &mut OuterObject,
    a: i32,
    b: i32,
    c: i32,
    source: &OuterSource,
    p5: u8,
    assign: fn(&mut InnerMember, &OuterSource, i32, i32),
) {
    obj.a = a;
    obj.b = b;
    obj.c = c;
    obj.inner.length18 = 0xf;
    obj.inner.size14 = 0;
    obj.inner.byte04 = 0;
    assign(&mut obj.inner, source, 0, -1);
    obj.inner.field1c = source.field1c;
    obj.flag2c = p5;
    obj.flag2d = 0;
}

// ---- default constructor (ledger S023:60) ----

/// A vector-like container triple (first, last, end tokens).
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ContainerTriple {
    pub first: usize,
    pub last: usize,
    pub end: usize,
}

/// Object with three float fields and five containers in the order
/// a, b (first kind), c (second kind), d, e (first kind). Each
/// container's constructor zeroes first, last and end in that order;
/// its never-taken guard call is dead code in the original and has
/// no observable trace.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct DefaultConstructed {
    pub f00: f32,
    pub f04: f32,
    pub f08: f32,
    pub a: ContainerTriple,
    pub b: ContainerTriple,
    pub c: ContainerTriple,
    pub d: ContainerTriple,
    pub e: ContainerTriple,
}

/// Constructor trace: the float initialisers run in declaration
/// order (0.0, 1.0, 0.0) and every container starts zeroed.
pub fn construct_default() -> DefaultConstructed {
    DefaultConstructed {
        f00: 0.0,
        f04: 1.0,
        f08: 0.0,
        ..Default::default()
    }
}

// ---- state query (ledger S023:246) ----

/// State object; the queried member sits after eighteen words.
#[derive(Clone, Copy, Default)]
pub struct QueryState {
    pub words: [u32; 18],
    pub member: u32,
}

/// Query trace: return whether the find seam, called with a pointer
/// to the member and mode 0, returns a value other than -1.
pub fn query_state(state: &QueryState, find: fn(*const u32, i32) -> i32) -> bool {
    find(&state.member, 0) != -1
}

// ---- worker stop (ledger S023:399) ----

/// Semaphore-like signal: a pending count plus a release seam.
#[derive(Clone, Copy, Default)]
pub struct SignalState {
    pub pending: i32,
}

/// Worker state.
#[derive(Clone, Copy, Default)]
pub struct WorkerState {
    pub signal: SignalState,
    pub stopping: bool,
}

/// Stop trace: set stopping first; signal the semaphore (the release
/// seam runs, then the pending count is incremented — the order used
/// by the original signal helper); finally call the wait seam with
/// (0, 0).
pub fn stop_worker(
    worker: &mut WorkerState,
    release: fn(),
    wait: fn(i32, i32),
) {
    worker.stopping = true;
    release();
    worker.signal.pending += 1;
    wait(0, 0);
}

// ---- pooled list append (ledger S023:460) ----

/// List node; indices are positions in the pool's node arena.
#[derive(Clone, Copy, Default)]
pub struct ListNode {
    pub next: Option<usize>,
    pub previous: Option<usize>,
    pub element: usize,
}

/// Node pool: an arena plus the item count.
#[derive(Default)]
pub struct NodePool {
    pub count: u32,
    pub nodes: Vec<ListNode>,
}

/// List owner.
#[derive(Default)]
pub struct ListOwner {
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub pool: NodePool,
}

/// Append trace: take a node from the pool seam; store its element,
/// a null next and the old tail as previous; if there was an old
/// tail, link its next to the node, otherwise the node becomes the
/// head; increment the pool count; finally store the node as tail.
pub fn append_pooled(
    owner: &mut ListOwner,
    element: usize,
    alloc_node: fn(&mut NodePool) -> usize,
) {
    let node = alloc_node(&mut owner.pool);
    owner.pool.nodes[node].element = element;
    owner.pool.nodes[node].next = None;
    owner.pool.nodes[node].previous = owner.tail;
    let old_tail = owner.tail;
    if let Some(t) = old_tail {
        owner.pool.nodes[t].next = Some(node);
    } else {
        owner.head = Some(node);
    }
    owner.pool.count += 1;
    owner.tail = Some(node);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    fn take() -> Vec<String> {
        std::mem::take(&mut *LOG.lock().unwrap())
    }
    fn log(s: String) {
        LOG.lock().unwrap().push(s);
    }

    #[test]
    fn outer_constructor_trace() {
        take();
        fn assign(inner: &mut InnerMember, src: &OuterSource, z: i32, m: i32) {
            // inner must already be reset when the seam runs
            log(format!(
                "assign:{}:{}:{}:{}:{}",
                inner.length18, inner.size14, inner.byte04, z, m
            ));
            let _ = src;
        }
        let src = OuterSource { field1c: 0x1C };
        let mut obj = OuterObject {
            inner: InnerMember { byte04: 9, size14: 9, length18: 9, field1c: 9 },
            flag2d: 9,
            ..Default::default()
        };
        construct_outer(&mut obj, 1, 2, 3, &src, 0xEE, assign);
        assert_eq!(take(), vec!["assign:15:0:0:0:-1"]);
        assert_eq!((obj.a, obj.b, obj.c), (1, 2, 3));
        assert_eq!(obj.inner.field1c, 0x1C);
        assert_eq!(obj.flag2c, 0xEE);
        assert_eq!(obj.flag2d, 0);
    }

    #[test]
    fn default_constructor_values() {
        let o = construct_default();
        assert_eq!((o.f00, o.f04, o.f08), (0.0, 1.0, 0.0));
        for c in [o.a, o.b, o.c, o.d, o.e] {
            assert_eq!(c, ContainerTriple::default());
        }
    }

    #[test]
    fn state_query_results() {
        fn find_neg(_: *const u32, _: i32) -> i32 {
            -1
        }
        static FIND_LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
        fn find_zero(p: *const u32, m: i32) -> i32 {
            FIND_LOG
                .lock()
                .unwrap()
                .push(format!("find:{}:{}", unsafe { *p }, m));
            0
        }
        fn find_pos(_: *const u32, _: i32) -> i32 {
            5
        }
        let mut s = QueryState::default();
        s.member = 42;
        assert!(!query_state(&s, find_neg));
        assert!(query_state(&s, find_zero));
        assert_eq!(
            std::mem::take(&mut *FIND_LOG.lock().unwrap()),
            vec!["find:42:0"]
        );
        assert!(query_state(&s, find_pos));
    }

    #[test]
    fn worker_stop_order() {
        take();
        fn release() {
            log("release".into());
        }
        fn wait(a: i32, b: i32) {
            log(format!("wait:{a}:{b}"));
        }
        let mut w = WorkerState::default();
        stop_worker(&mut w, release, wait);
        assert!(w.stopping);
        assert_eq!(w.signal.pending, 1);
        assert_eq!(take(), vec!["release", "wait:0:0"]);
    }

    fn alloc(pool: &mut NodePool) -> usize {
        pool.nodes.push(ListNode::default());
        pool.nodes.len() - 1
    }

    #[test]
    fn pooled_append_links() {
        let mut owner = ListOwner::default();
        append_pooled(&mut owner, 0xA, alloc);
        assert_eq!(owner.head, Some(0));
        assert_eq!(owner.tail, Some(0));
        assert_eq!(owner.pool.count, 1);
        assert_eq!(owner.pool.nodes[0].element, 0xA);
        assert_eq!(owner.pool.nodes[0].previous, None);
        append_pooled(&mut owner, 0xB, alloc);
        assert_eq!(owner.head, Some(0));
        assert_eq!(owner.tail, Some(1));
        assert_eq!(owner.pool.count, 2);
        assert_eq!(owner.pool.nodes[0].next, Some(1));
        assert_eq!(owner.pool.nodes[1].previous, Some(0));
        assert_eq!(owner.pool.nodes[1].next, None);
    }
}

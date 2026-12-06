//! B043: ストリーム読み込み・階層たどり・小規模な生成処理（台帳 G058 行群）。
//!
//! 一致基準は計算トレース。外部オブジェクトへの委譲は名前つきシームとする。

/// 二重間接の値取得: 外側・中間どちらかが無ければ 0。
pub fn nested_middle_value(outer: Option<&Option<&u32>>) -> u32 {
    match outer {
        Some(Some(v)) => **v,
        _ => 0,
    }
}

/// ストリームバージョンによる読み込み経路の選択: 0x15 以上で新経路、それ未満で旧経路。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamLoadPath {
    /// 新経路（バージョン >= 0x15）。
    Modern,
    /// 旧経路（バージョン < 0x15）。
    Legacy,
}

/// バージョンから読み込み経路を選ぶ。
pub fn choose_stream_load_path(version: u32) -> StreamLoadPath {
    if version >= 0x15 {
        StreamLoadPath::Modern
    } else {
        StreamLoadPath::Legacy
    }
}

/// 排他区間つきファクトリのグローバルカウンタ群。
#[derive(Clone, Copy, Debug, Default)]
pub struct LockedFactoryCounters {
    /// カウンタ1。
    pub counter_a: u32,
    /// カウンタ2。
    pub counter_b: u32,
    /// カウンタ3。
    pub counter_c: u32,
    /// カウンタ4。
    pub counter_d: u32,
    /// 排他区間内かどうか。
    pub locked: bool,
}

/// 排他区間の中でオブジェクトを生成する。
/// 生成時に4つのカウンタをそれぞれ 1 増やし、仮想呼び出しシームで初期化する。
pub fn locked_create<T>(
    counters: &mut LockedFactoryCounters,
    arg: i32,
    init: &mut dyn FnMut(i32) -> T,
) -> T {
    counters.locked = true;
    counters.counter_a += 1;
    counters.counter_b += 1;
    counters.counter_c += 1;
    counters.counter_d += 1;
    let obj = init(arg);
    counters.locked = false;
    obj
}

/// 子の取得または生成の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChildFilterResult {
    /// 子が存在したか。
    pub has_child: bool,
    /// 子へ設定するフィルタ値（元ノードの元が無ければ 0）。
    pub filter_value: u32,
}

/// 子を取得または生成し、元ノードのソースからフィルタ値を決める。
pub fn get_or_create_child_filter(
    child_exists: bool,
    source_filter: Option<u32>,
) -> ChildFilterResult {
    ChildFilterResult {
        has_child: child_exists,
        filter_value: if child_exists {
            source_filter.unwrap_or(0)
        } else {
            0
        },
    }
}

/// 3段の間接参照をたどって対象呼び出しシームを呼ぶ。
/// 途中で途切れたら呼ばない。最後にベース読み込みシームの結果を返す。
pub fn chained_stream_load(
    chain_target: Option<&mut dyn FnMut()>,
    base_load: &mut dyn FnMut() -> bool,
) -> bool {
    // 呼び出し側で p8 → p14 → p8 の3段を解決し、対象があればここへ渡す
    if let Some(target) = chain_target {
        target();
    }
    base_load()
}

/// 階層ウォークのノード。
pub struct WalkNode<'a> {
    /// 次の階層（無ければ None）。
    pub next: Option<&'a WalkNode<'a>>,
    /// 最下層の対象呼び出しシーム。
    pub target: Option<&'a dyn Fn(i32) -> bool>,
}

/// 階層ウォークによる述語: 初期チェックが真なら階層をたどり、
/// 最下層の対象があればその結果で上書きする。
pub fn walk_predicate(
    initial_check: &dyn Fn(i32) -> bool,
    level1: Option<&WalkNode>,
    value: i32,
) -> bool {
    let mut r = initial_check(value);
    if r {
        if let Some(l1) = level1 {
            if let Some(l2) = l1.next {
                if let Some(t) = l2.target {
                    r = t(value);
                }
            }
        }
    }
    r
}

/// カプセル形状（頂点A・頂点B・半径、各頂点は4成分）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapsuleGeometry {
    /// 頂点A (x, y, z, w)。
    pub vertex_a: [f32; 4],
    /// 頂点B (x, y, z, w)。
    pub vertex_b: [f32; 4],
    /// 半径。
    pub radius: f32,
}

/// カプセルのスケール適用: 形状がありスケールが 1.0 でなければ
/// 両頂点の全成分と半径へスケールを掛ける。
pub fn scale_capsule(capsule: &mut Option<CapsuleGeometry>, scale: f32) {
    if let Some(c) = capsule {
        if scale != 1.0 {
            for v in c.vertex_a.iter_mut().chain(c.vertex_b.iter_mut()) {
                *v *= scale;
            }
            c.radius *= scale;
        }
    }
}

/// 参照つき割り当てオブジェクト。
#[derive(Clone, Copy, Debug)]
pub struct RefCountedAlloc {
    /// サイズ（生成時に 64 が設定される対象）。
    pub size: u32,
    /// 参照数。
    pub references: i32,
}

/// 生成→登録→参照解放の一連の処理。
///
/// 割り当てシームで 64 バイト・種別 39 の割り当てを得て size=64 を設定し、
/// 生成シームでオブジェクトを作り、登録シームへ渡す。
/// その後 size が 0 でなければ参照を 1 減らし、0 になれば破棄シームを呼ぶ。
/// 戻り値: 破棄されたか。
pub fn allocate_register_release(
    allocate: &mut dyn FnMut(u32, u32) -> RefCountedAlloc,
    construct: &mut dyn FnMut(&mut RefCountedAlloc, i32, i32, f32),
    register: &mut dyn FnMut(&RefCountedAlloc),
    destroy: &mut dyn FnMut(u32),
    a: i32,
    b: i32,
    c: f32,
) -> bool {
    let mut alloc = allocate(64, 39);
    alloc.size = 64;
    construct(&mut alloc, a, b, c);
    register(&alloc);
    let mut destroyed = false;
    if alloc.size != 0 {
        alloc.references -= 1;
        if alloc.references == 0 {
            destroy(1);
            destroyed = true;
        }
    }
    destroyed
}

/// フェードノードの生成マーカー。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FadeNode {
    /// ベース初期化済みか。
    pub base_initialised: bool,
}

impl FadeNode {
    /// 生成: ベース初期化を行う。
    pub fn new() -> Self {
        Self { base_initialised: true }
    }
}

/// バッファ転送: 保持元とその先が存在すれば 0x34 バイトのバッファを埋めて転送シームへ渡す。
pub fn forward_buffer_if_present(
    has_holder: bool,
    has_source: bool,
    fill: &mut dyn FnMut() -> [u8; 0x34],
    forward: &mut dyn FnMut(&[u8; 0x34]),
) {
    if has_holder && has_source {
        let buf = fill();
        forward(&buf);
    }
}

/// ロック状態（深さと所有者）。
#[derive(Clone, Copy, Debug, Default)]
pub struct TransformLock {
    /// ロック深さ。
    pub depth: i32,
    /// 所有者（0 は無し）。
    pub owner: i32,
}

/// ノード変換の受信側への転送。
///
/// ノードがあれば更新シームを呼び、受信側とそのオブジェクトがあれば
/// 変換をコピーしてロック下で適用シームを呼ぶ。
/// ロック深さを減らして 0 になれば所有者を 0 に戻す。
pub fn forward_node_transform(
    has_node: bool,
    node_transform: [f32; 0x34 / 4],
    has_receiver: bool,
    has_receiver_object: bool,
    lock: &mut TransformLock,
    update_node: &mut dyn FnMut(),
    apply: &mut dyn FnMut(&[f32; 0x34 / 4]),
) {
    if has_node {
        update_node();
        if has_receiver && has_receiver_object {
            let transform = node_transform;
            lock.depth += 1;
            apply(&transform);
            lock.depth -= 1;
            if lock.depth == 0 {
                lock.owner = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_value_defaults_zero() {
        let v = 42u32;
        let inner = Some(&v);
        assert_eq!(nested_middle_value(Some(&inner)), 42);
        assert_eq!(nested_middle_value(Some(&None)), 0);
        assert_eq!(nested_middle_value(None), 0);
    }

    #[test]
    fn load_path_threshold() {
        assert_eq!(choose_stream_load_path(0x15), StreamLoadPath::Modern);
        assert_eq!(choose_stream_load_path(0x14), StreamLoadPath::Legacy);
    }

    #[test]
    fn locked_create_increments_all() {
        let mut c = LockedFactoryCounters::default();
        let mut init = |a: i32| a * 2;
        assert_eq!(locked_create(&mut c, 21, &mut init), 42);
        assert_eq!((c.counter_a, c.counter_b, c.counter_c, c.counter_d), (1, 1, 1, 1));
        assert!(!c.locked);
    }

    #[test]
    fn child_filter_fallback() {
        assert_eq!(get_or_create_child_filter(true, Some(9)).filter_value, 9);
        assert_eq!(get_or_create_child_filter(true, None).filter_value, 0);
        assert!(!get_or_create_child_filter(false, Some(9)).has_child);
    }

    #[test]
    fn capsule_scaling() {
        let mut cap = Some(CapsuleGeometry {
            vertex_a: [1.0, 2.0, 3.0, 4.0],
            vertex_b: [5.0, 6.0, 7.0, 8.0],
            radius: 2.0,
        });
        scale_capsule(&mut cap, 1.0);
        assert_eq!(cap.unwrap().radius, 2.0);
        scale_capsule(&mut cap, 0.5);
        let c = cap.unwrap();
        assert_eq!(c.vertex_a, [0.5, 1.0, 1.5, 2.0]);
        assert_eq!(c.radius, 1.0);
    }

    #[test]
    fn alloc_release_destroys_at_zero() {
        let mut allocate = |_s: u32, _k: u32| RefCountedAlloc { size: 0, references: 1 };
        let mut construct = |_a: &mut RefCountedAlloc, _x: i32, _y: i32, _z: f32| {};
        let mut register = |_a: &RefCountedAlloc| {};
        let mut destroyed_with = None;
        let mut destroy = |f: u32| destroyed_with = Some(f);
        assert!(allocate_register_release(
            &mut allocate, &mut construct, &mut register, &mut destroy, 1, 2, 3.0
        ));
        assert_eq!(destroyed_with, Some(1));
    }

    #[test]
    fn walk_predicate_overrides() {
        let target = |v: i32| v > 10;
        let l2 = WalkNode { next: None, target: Some(&target) };
        let l1 = WalkNode { next: Some(&l2), target: None };
        let init = |_v: i32| true;
        assert!(walk_predicate(&init, Some(&l1), 20));
        assert!(!walk_predicate(&init, Some(&l1), 5));
        let init_false = |_v: i32| false;
        assert!(!walk_predicate(&init_false, Some(&l1), 20));
    }
}

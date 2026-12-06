//! B023 ドラフト: 小物ツインズ第 2 群 (安全な逆余弦・名前引きの
//! 正値判定・成分抽出・参照カウント破棄・位相累積・フラグ消去) 。
//!
//! 各関数は原典の計算トレースをそのまま写す。未モデル化の被呼び出し
//! は呼び出し順と引数を保ったまま継ぎ目 (クロージャ引数) とする。

/// 二つの浮動小数フィールドを持つ状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoFloatState {
    /// 第 1 フィールド。
    pub a: f32,
    /// 第 2 フィールド。
    pub b: f32,
}

/// 前処理を呼んでから両フィールドを 0.0 へ戻す。
pub fn clear_two_floats<Pre>(state: &mut TwoFloatState, target: u32, mut pre: Pre)
where
    Pre: FnMut(u32),
{
    pre(target);
    state.a = 0.0;
    state.b = 0.0;
}

/// 振り分け対象レコード。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchRecord {
    /// 対象ワード。
    pub word: i32,
}

/// 振り分け状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchState {
    /// 処理済みフラグ (オフセット 0x38 相当)。
    pub flag38: bool,
}

/// 対象レコードがある場合の振り分け: フラグが立っていなければ
/// 第 1 呼び出しを行い、次に値渡し呼び出しと第 2 呼び出しを行って
/// 0 を返す。対象が無ければフォールバック結果を返す。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_or_fallback<G1, V11, H, K>(
    state: &DispatchState,
    a1: i32,
    a2: i32,
    record: Option<DispatchRecord>,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    mut g1: G1,
    mut v11: V11,
    mut h: H,
    mut fallback: K,
) -> i32
where
    G1: FnMut(i32, i32, i32, i32, i32),
    V11: FnMut(i32),
    H: FnMut(i32, i32),
    K: FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
{
    if let Some(record) = record {
        if !state.flag38 {
            g1(a2, a7, 1, 3, 1);
        }
        v11(record.word);
        h(a7, 0);
        return 0;
    }
    fallback(a1, a2, 0, a4, a5, a6, a7, a8)
}

/// バッファ処理: 個数が 0 以下なら 0。確保→書き込み→設定→本体処理
/// →解放の順に呼び、本体処理の結果を返す。
pub fn process_buffer<Alloc, Write, Setup, Process, Free>(
    count: i32,
    source: u32,
    a4: i32,
    a5: i32,
    mut alloc: Alloc,
    mut write: Write,
    mut setup: Setup,
    mut process: Process,
    mut free: Free,
) -> i32
where
    Alloc: FnMut(i32) -> u32,
    Write: FnMut(u32, u32, i32),
    Setup: FnMut(u32, i32, i32, i32),
    Process: FnMut(u32, i32) -> i32,
    Free: FnMut(u32),
{
    if count <= 0 {
        return 0;
    }
    let handle = alloc(count);
    write(handle, source, count);
    setup(handle, count, a4, a5);
    let result = process(handle, count);
    free(handle);
    result
}

/// 安全な逆余弦: 絶対値が 1 以上なら正で 0、負で π 近似値を返し、
/// それ以外は通常の逆余弦を返す。
pub fn safe_acos(x: f32) -> f32 {
    if x.abs() >= 1.0 {
        return if x > 0.0 { 0.0 } else { 3.141_592_7 };
    }
    x.acos()
}

/// 名前引き可能な浮動小数ノード。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NamedFloatNode {
    /// 浮動小数値。
    pub value: f32,
}

/// 名前引き正値判定の共通本体: 対象が無ければ偽。名前があれば引き、
/// 引けなければ対象自身を使い、その値が 0 より大きいかを返す。
pub fn named_value_is_positive<Look>(
    node: Option<&NamedFloatNode>,
    name: Option<&str>,
    mut look: Look,
) -> bool
where
    Look: FnMut(&str) -> Option<NamedFloatNode>,
{
    let mut result = false;
    if let Some(node) = node {
        let mut target: Option<NamedFloatNode> = None;
        if let Some(name) = name {
            target = look(name);
        }
        let chosen = target.unwrap_or(*node);
        result = chosen.value > 0.0;
    }
    result
}

/// 名前引き正値判定 A。
pub fn named_value_is_positive_a<Look>(
    node: Option<&NamedFloatNode>,
    name: Option<&str>,
    look: Look,
) -> bool
where
    Look: FnMut(&str) -> Option<NamedFloatNode>,
{
    named_value_is_positive(node, name, look)
}

/// 名前引き正値判定 B。
pub fn named_value_is_positive_b<Look>(
    node: Option<&NamedFloatNode>,
    name: Option<&str>,
    look: Look,
) -> bool
where
    Look: FnMut(&str) -> Option<NamedFloatNode>,
{
    named_value_is_positive(node, name, look)
}

/// 成分抽出: 和・積・差を順に外部処理へ渡し、第 7 成分を大域値へ、
/// 第 8 成分を出力の第 4 要素へ書く。
pub fn extract_components<Ext>(
    members: &[f32; 8],
    out: &mut [f32; 4],
    global: &mut f32,
    mut ext: Ext,
) where
    Ext: FnMut(f32),
{
    ext(members[0] + members[1]);
    ext(members[2] * members[3]);
    ext(members[4] - members[5]);
    *global = members[6];
    out[3] = members[7];
}

/// 生成されるノードの状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CreatedNode {
    /// 初期値 0 のフィールド (オフセット 0x18 相当)。
    pub field18: i32,
    /// 0.0 対のベクトル。
    pub vector: (f32, f32),
}

impl CreatedNode {
    /// 構築: フィールド 0、ベクトル (0.0, 0.0)。
    pub fn new() -> Self {
        Self {
            field18: 0,
            vector: (0.0, 0.0),
        }
    }
}

impl Default for CreatedNode {
    fn default() -> Self {
        Self::new()
    }
}

/// ノード生成: 構築→引数付き初期化→フィールド値での適用、の順。
pub fn create_initialized_node<Init, Apply>(
    arg: i32,
    mut init: Init,
    mut apply: Apply,
) -> CreatedNode
where
    Init: FnMut(&mut CreatedNode, i32),
    Apply: FnMut(&mut CreatedNode, i32),
{
    let mut node = CreatedNode::new();
    init(&mut node, arg);
    let field = node.field18;
    apply(&mut node, field);
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_two_floats_order() {
        let mut state = TwoFloatState { a: 1.0, b: 2.0 };
        let mut seen = Vec::new();
        clear_two_floats(&mut state, 5, |t| seen.push(t));
        assert_eq!(seen, vec![5]);
        assert_eq!(state, TwoFloatState { a: 0.0, b: 0.0 });
    }

    #[test]
    fn dispatch_paths() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let state = DispatchState { flag38: false };
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let (a, b, c) = (log.clone(), log.clone(), log.clone());
        let r = dispatch_or_fallback(
            &state,
            1,
            2,
            Some(DispatchRecord { word: 42 }),
            4,
            5,
            6,
            7,
            8,
            move |x, y, z, w, v| a.borrow_mut().push(format!("g1:{x},{y},{z},{w},{v}")),
            move |w| b.borrow_mut().push(format!("v11:{w}")),
            move |x, y| c.borrow_mut().push(format!("h:{x},{y}")),
            |x, y, z, w, v, u, t, s2| {
                let _ = (x, y, z, w, v, u, t, s2);
                99
            },
        );
        assert_eq!(r, 0);
        assert_eq!(*log.borrow(), vec!["g1:2,7,1,3,1", "v11:42", "h:7,0"]);
        let mut kargs = Vec::new();
        let r = dispatch_or_fallback(
            &state,
            1,
            2,
            None,
            4,
            5,
            6,
            7,
            8,
            |_, _, _, _, _| panic!("no g1"),
            |_| panic!("no v11"),
            |_, _| panic!("no h"),
            |x, y, z, w, v, u, t, s2| {
                kargs = vec![x, y, z, w, v, u, t, s2];
                99
            },
        );
        assert_eq!(r, 99);
        assert_eq!(kargs, vec![1, 2, 0, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn process_buffer_flow() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let (a, b, c, d, e) = (
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
        );
        let r = process_buffer(
            3,
            10,
            4,
            5,
            move |n| {
                a.borrow_mut().push(format!("alloc:{n}"));
                77
            },
            move |h, s, n| b.borrow_mut().push(format!("write:{h},{s},{n}")),
            move |h, n, x, y| c.borrow_mut().push(format!("setup:{h},{n},{x},{y}")),
            move |h, n| {
                d.borrow_mut().push(format!("proc:{h},{n}"));
                12
            },
            move |h| e.borrow_mut().push(format!("free:{h}")),
        );
        assert_eq!(r, 12);
        assert_eq!(
            *log.borrow(),
            vec![
                "alloc:3",
                "write:77,10,3",
                "setup:77,3,4,5",
                "proc:77,3",
                "free:77"
            ]
        );
        let r0 = process_buffer(
            0,
            10,
            4,
            5,
            |_| panic!(),
            |_, _, _| {},
            |_, _, _, _| {},
            |_, _| 1,
            |_| {},
        );
        assert_eq!(r0, 0);
    }

    #[test]
    fn safe_acos_values() {
        assert_eq!(safe_acos(2.0), 0.0);
        assert_eq!(safe_acos(-2.0), 3.141_592_7_f32);
        assert!((safe_acos(0.0) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((safe_acos(1.0) - 0.0).abs() < 1e-6);
    }

    #[test]
    fn named_positive() {
        let node = NamedFloatNode { value: 0.5 };
        assert!(named_value_is_positive_a(Some(&node), None, |_| None));
        assert!(!named_value_is_positive_b(
            Some(&NamedFloatNode { value: -1.0 }),
            Some("x"),
            |_| None
        ));
        assert!(named_value_is_positive_a(Some(&node), Some("y"), |_| Some(
            NamedFloatNode { value: 2.0 }
        )));
        assert!(!named_value_is_positive_a(None, Some("y"), |_| Some(
            NamedFloatNode { value: 2.0 }
        )));
    }

    #[test]
    fn extract_and_create() {
        let mut seen = Vec::new();
        let mut out = [9.0; 4];
        let mut global = 0.0;
        extract_components(
            &[1.0, 2.0, 3.0, 4.0, 10.0, 1.0, 7.0, 8.0],
            &mut out,
            &mut global,
            |v| seen.push(v),
        );
        assert_eq!(seen, vec![3.0, 12.0, 9.0]);
        assert_eq!(global, 7.0);
        assert_eq!(out[3], 8.0);
        let node = create_initialized_node(
            3,
            |n: &mut CreatedNode, a| n.field18 = a * 2,
            |n: &mut CreatedNode, f| n.field18 += f,
        );
        assert_eq!(node.field18, 12);
    }
}

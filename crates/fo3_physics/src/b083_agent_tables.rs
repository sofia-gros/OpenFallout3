//! エージェント登録テーブル・生成・修飾子除去の下書き。
//! 関数スロットは実関数への参照を模す識別子（列挙値）で表す。実バインドは配置側シーム。

/// 関数スロット識別子。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentFunc {
    /// 生成A。
    CreateA,
    /// 生成B。
    CreateB,
    /// 生成C。
    CreateC,
    /// 貫通クエリA。
    QueryPenA,
    /// 貫通クエリB。
    QueryPenB,
    /// 最接近点A。
    ClosestA,
    /// 最接近点B。
    ClosestB,
    /// 線形キャストA。
    LinearA,
    /// 線形キャストB。
    LinearB,
    /// 線形キャストC。
    LinearC,
}

/// 衝突エージェント関数テーブル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgentFuncTable {
    /// 生成。
    pub create: Option<AgentFunc>,
    /// 貫通クエリ。
    pub query_pen: Option<AgentFunc>,
    /// 最接近点。
    pub closest: Option<AgentFunc>,
    /// 線形キャスト。
    pub linear: Option<AgentFunc>,
    /// 反転フラグ。
    pub flipped: bool,
    /// 予測フラグ。
    pub predictive: bool,
}

impl Default for AgentFuncTable {
    fn default() -> Self {
        Self { create: None, query_pen: None, closest: None, linear: None, flipped: false, predictive: false }
    }
}

/// 登録記録（テーブル・型A・型B）。
#[derive(Debug, Clone, PartialEq)]
pub struct Registration {
    /// テーブル。
    pub table: AgentFuncTable,
    /// 型A。
    pub type_a: i32,
    /// 型B。
    pub type_b: i32,
}

/// ディスパッチャ登録その1: 3組を順に登録する（反転あり／通常／予測あり）。
pub fn register_dispatcher_set1() -> Vec<Registration> {
    vec![
        Registration { table: AgentFuncTable { create: Some(AgentFunc::CreateA), query_pen: Some(AgentFunc::QueryPenA), closest: Some(AgentFunc::ClosestA), linear: Some(AgentFunc::LinearA), flipped: true, predictive: false }, type_a: 11, type_b: -1 },
        Registration { table: AgentFuncTable { create: Some(AgentFunc::CreateB), query_pen: Some(AgentFunc::QueryPenB), closest: Some(AgentFunc::ClosestB), linear: Some(AgentFunc::LinearB), flipped: false, predictive: false }, type_a: -1, type_b: 11 },
        Registration { table: AgentFuncTable { create: Some(AgentFunc::CreateC), query_pen: Some(AgentFunc::QueryPenB), closest: Some(AgentFunc::ClosestB), linear: Some(AgentFunc::LinearB), flipped: false, predictive: true }, type_a: 11, type_b: 11 },
    ]
}

/// エージェント登録その2: フラグ組 (1,1),(0,1),(0,1) で3組を (9,-1),(-1,9),(9,9) へ登録する。
pub fn register_agent_set2() -> Vec<Registration> {
    let mk = |c, q, cl, l, f| AgentFuncTable { create: Some(c), query_pen: Some(q), closest: Some(cl), linear: Some(l), flipped: f, predictive: true };
    // 注: 原典では e,f 両方が1／0,1／0,1。ここでは flipped=e, predictive=f として保持する。
    vec![
        Registration { table: mk(AgentFunc::CreateA, AgentFunc::QueryPenA, AgentFunc::ClosestA, AgentFunc::LinearA, true), type_a: 9, type_b: -1 },
        Registration { table: AgentFuncTable { predictive: true, ..mk(AgentFunc::CreateB, AgentFunc::QueryPenB, AgentFunc::ClosestB, AgentFunc::LinearC, false) }, type_a: -1, type_b: 9 },
        Registration { table: AgentFuncTable { predictive: true, ..mk(AgentFunc::CreateC, AgentFunc::QueryPenB, AgentFunc::ClosestB, AgentFunc::LinearC, false) }, type_a: 9, type_b: 9 },
    ]
}

/// テーブル初期化その1: 4スロット＋バイト (0,1)。
pub fn init_table_variant1() -> AgentFuncTable {
    AgentFuncTable { create: Some(AgentFunc::CreateA), query_pen: Some(AgentFunc::QueryPenA), closest: Some(AgentFunc::ClosestA), linear: Some(AgentFunc::LinearB), flipped: false, predictive: true }
}

/// テーブル初期化その2: 4スロット＋バイト (1,1)。
pub fn init_table_variant2() -> AgentFuncTable {
    AgentFuncTable { flipped: true, predictive: true, ..init_table_variant1() }
}

/// テーブル初期化その3: 生成対象系4スロット＋バイト (0,0)。
pub fn init_table_variant3() -> AgentFuncTable {
    AgentFuncTable { create: Some(AgentFunc::CreateB), query_pen: Some(AgentFunc::QueryPenB), closest: Some(AgentFunc::ClosestB), linear: Some(AgentFunc::LinearC), flipped: false, predictive: false }
}

/// テーブル初期化その4: 別系統4スロット＋バイト (1,0)。
pub fn init_table_variant4() -> AgentFuncTable {
    AgentFuncTable { create: Some(AgentFunc::CreateC), query_pen: Some(AgentFunc::QueryPenA), closest: Some(AgentFunc::ClosestA), linear: Some(AgentFunc::LinearA), flipped: true, predictive: false }
}

/// テーブル初期化その5: 4スロットのみ（バイト書込みなし）。
pub fn init_table_variant5() -> AgentFuncTable {
    AgentFuncTable { create: Some(AgentFunc::CreateA), query_pen: Some(AgentFunc::QueryPenB), closest: Some(AgentFunc::ClosestB), linear: Some(AgentFunc::LinearC), flipped: false, predictive: false }
}

/// 二段登録: テーブルを初期化して (10,-1) へ登録し、別テーブルを初期化して (-1,10) へ登録する。各テーブルは登録前にフラグを (0,0) に戻す。
pub fn register_two_stage() -> Vec<Registration> {
    let mut t1 = init_table_variant2();
    t1.flipped = false;
    t1.predictive = false;
    let mut t2 = init_table_variant1();
    t2.flipped = false;
    t2.predictive = false;
    vec![
        Registration { table: t1, type_a: 10, type_b: -1 },
        Registration { table: t2, type_a: -1, type_b: 10 },
    ]
}

/// 単一登録: テーブル初期化その5を使い (1,1) へ登録する。
pub fn register_single() -> Vec<Registration> {
    let mut t = init_table_variant5();
    t.flipped = false;
    t.predictive = false;
    vec![Registration { table: t, type_a: 1, type_b: 1 }]
}

/// 生成入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FactoryInput {
    /// 型。
    pub kind: i32,
    /// 形状参照値。
    pub shape: usize,
}

/// 生成されたエージェント。
#[derive(Debug, Clone, PartialEq)]
pub struct CreatedAgent {
    /// 形状。
    pub shape: usize,
    /// 工場係数群。
    pub factors: [usize; 2],
    /// 係数A。
    pub coeff_a: f32,
    /// 係数B。
    pub coeff_b: f32,
    /// エージェントデータ。
    pub data: usize,
    /// オフセット4成分。
    pub offset: [f32; 4],
}

/// 工場生成: 入力Aの型が2で入力Bの型が0のときだけ生成し、オフセット4成分をコピーする。それ以外はNone。
pub fn factory_create(
    input_a: &FactoryInput,
    input_b: &FactoryInput,
    factors: [usize; 2],
    coeff_a: f32,
    coeff_b: f32,
    data: usize,
    offset: [f32; 4],
) -> Option<CreatedAgent> {
    if input_a.kind != 2 {
        return None;
    }
    if input_b.kind != 0 {
        return None;
    }
    Some(CreatedAgent { shape: input_a.shape, factors, coeff_a, coeff_b, data, offset })
}

/// 修飾子ノード（型・子・結果を持つ）。
#[derive(Debug, Clone, PartialEq)]
pub struct ModifierNode {
    /// 型（0x17以上で修飾子として扱う）。
    pub kind: u32,
    /// 子へのインデックス。
    pub child: Option<usize>,
    /// 子結果。
    pub child_result: i32,
    /// サイズ。
    pub size: u16,
}

/// 制約修飾子の除去結果コード。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveOutcome {
    /// 修飾子が無く即終了。
    NoModifier,
    /// 先頭修飾子を除去した。
    RemovedHead,
    /// 連鎖内の修飾子を除去した（後始末あり）。
    RemovedInChain,
    /// 見つからず終了。
    NotFound,
}

/// 制約修飾子を型で探して除去する中核。
/// 先頭が対象型なら内部保持へ子と結果を移し、次修飾子（子の型が0x17以上なら子、未満なら無し）を新しい先頭にする。
/// そうでなければ連鎖を辿り、見つけたら直前の子ポインタを付け替え、後始末シームを呼ぶ。
/// シーム: 読み取り専用チェック、内部保持への移送詳細、制約情報の再構築と解放は配置側。
#[allow(clippy::too_many_arguments)]
pub fn remove_constraint_modifier(
    nodes: &mut [ModifierNode],
    head: &mut Option<usize>,
    modifier_type: u32,
    internal_bridge: &mut Option<(Option<usize>, i32)>,
    on_found_cleanup: &mut dyn FnMut(usize),
) -> RemoveOutcome {
    let Some(curr) = *head else { return RemoveOutcome::NoModifier };
    if nodes[curr].kind == modifier_type {
        let child = nodes[curr].child;
        if internal_bridge.is_some() {
            *internal_bridge = Some((child, nodes[curr].child_result));
        }
        *head = match child {
            Some(c) if nodes[c].kind >= 0x17 => Some(c),
            _ => None,
        };
        return RemoveOutcome::RemovedHead;
    }
    let mut prev = curr;
    let mut child_opt = nodes[curr].child;
    while let Some(child) = child_opt {
        if nodes[child].kind < 0x17 {
            break;
        }
        let cur = child;
        if nodes[cur].kind == modifier_type {
            nodes[prev].child = nodes[cur].child;
            // child_result の付け替え
            let cr = nodes[cur].child_result;
            nodes[prev].child_result = cr;
            on_found_cleanup(cur);
            return RemoveOutcome::RemovedInChain;
        }
        prev = cur;
        child_opt = nodes[cur].child;
    }
    RemoveOutcome::NotFound
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatcher_set1_registrations() {
        let r = register_dispatcher_set1();
        assert_eq!(r.len(), 3);
        assert_eq!((r[0].type_a, r[0].type_b, r[0].table.flipped), (11, -1, true));
        assert_eq!((r[2].type_a, r[2].type_b, r[2].table.predictive), (11, 11, true));
    }
    #[test]
    fn factory_gating() {
        let a = FactoryInput { kind: 2, shape: 7 };
        let b = FactoryInput { kind: 0, shape: 0 };
        assert!(factory_create(&a, &b, [1, 2], 0.5, 0.25, 9, [1.0, 2.0, 3.0, 4.0]).is_some());
        let a2 = FactoryInput { kind: 1, shape: 7 };
        assert!(factory_create(&a2, &b, [1, 2], 0.5, 0.25, 9, [0.0; 4]).is_none());
    }
    #[test]
    fn remove_head_modifier() {
        let mut nodes = vec![
            ModifierNode { kind: 5, child: Some(1), child_result: 11, size: 8 },
            ModifierNode { kind: 0x10, child: None, child_result: 0, size: 8 },
        ];
        let mut head = Some(0);
        let mut bridge = Some((None, 0));
        let out = remove_constraint_modifier(&mut nodes, &mut head, 5, &mut bridge, &mut |_| {});
        assert_eq!(out, RemoveOutcome::RemovedHead);
        assert_eq!(head, None); // 子の型0x10 < 0x17
        assert_eq!(bridge, Some((Some(1), 11)));
    }
    #[test]
    fn table_variants_bytes() {
        assert_eq!((init_table_variant1().flipped, init_table_variant1().predictive), (false, true));
        assert_eq!((init_table_variant3().flipped, init_table_variant3().predictive), (false, false));
        assert_eq!((init_table_variant4().flipped, init_table_variant4().predictive), (true, false));
    }
}

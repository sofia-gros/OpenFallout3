//! 計測付き歩行 (K 系) の分岐骨格の下書き。

/// K ノードの要約。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KNode {
    /// 参照件数（正なら集計分岐）。
    pub ref_count: i32,
    /// 葉フラグ。
    pub is_leaf_like: bool,
    /// 葉で読む値の元（0 は無しを表す識別値）。
    pub value_source: i32,
    /// 右子を表す値。
    pub right: i32,
    /// 左子を表す値。
    pub left: i32,
}

/// K 文脈。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KContext {
    /// 処理中フラグ。
    pub busy: bool,
}

/// K 歩行シーム。
pub trait KWalkSeam {
    /// 集計分岐の本体シーム（参照先の再帰・登録までを担う）。
    fn aggregate(&mut self, node: &KNode, out: &mut Vec<i32>);
    /// 葉の評価シーム。
    fn evaluate(&mut self, node: &KNode);
    /// 葉で読む値を返す。
    fn leaf_value(&mut self, node: &KNode) -> i32;
    /// 子文脈を作って子を歩行するシーム。
    fn walk_child(&mut self, child: i32, ctx: &KContext, out: &mut Vec<i32>);
    /// 枝の仕上げシーム。
    fn finish(&mut self, node: &KNode);
}

/// K 歩行（G032:311 の分岐骨格）。
/// ref_count が正で文脈が空いていれば集計分岐、葉なら値を出力列へ追加、
/// それ以外は右→左の順に子を歩行して仕上げる。
pub fn kwalk<S: KWalkSeam>(seam: &mut S, node: &KNode, ctx: &mut KContext, out: &mut Vec<i32>) {
    if node.ref_count > 0 && !ctx.busy {
        ctx.busy = true;
        seam.aggregate(node, out);
        ctx.busy = false;
    } else if node.is_leaf_like {
        seam.evaluate(node);
        let value = seam.leaf_value(node);
        out.push(value);
    } else {
        seam.evaluate(node);
        let child_ctx = *ctx;
        seam.walk_child(node.right, &child_ctx, out);
        seam.walk_child(node.left, &child_ctx, out);
        seam.finish(node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Seam { order: Vec<String> }
    impl KWalkSeam for Seam {
        fn aggregate(&mut self, _n: &KNode, _o: &mut Vec<i32>) { self.order.push("agg".into()); }
        fn evaluate(&mut self, _n: &KNode) { self.order.push("eval".into()); }
        fn leaf_value(&mut self, _n: &KNode) -> i32 { 42 }
        fn walk_child(&mut self, child: i32, _c: &KContext, _o: &mut Vec<i32>) { self.order.push(format!("child:{child}")); }
        fn finish(&mut self, _n: &KNode) { self.order.push("fin".into()); }
    }
    #[test]
    fn leaf_pushes_value() {
        let mut seam = Seam { order: vec![] };
        let mut ctx = KContext::default();
        let mut out = vec![];
        kwalk(&mut seam, &KNode { is_leaf_like: true, ..Default::default() }, &mut ctx, &mut out);
        assert_eq!(out, vec![42]);
    }
    #[test]
    fn branch_walks_right_then_left() {
        let mut seam = Seam { order: vec![] };
        let mut ctx = KContext::default();
        let mut out = vec![];
        kwalk(&mut seam, &KNode { right: 5, left: 6, ..Default::default() }, &mut ctx, &mut out);
        assert_eq!(seam.order, vec!["eval", "child:5", "child:6", "fin"]);
    }
}

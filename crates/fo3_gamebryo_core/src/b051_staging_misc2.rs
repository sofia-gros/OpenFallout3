//! 滞留ブロックの雑多な振る舞い群（後半）の下書き。
//!
//! ポータルグラフとマスタ粒子システムの構築、収集走査、要求の状態遷移を表す。

/// ポータルグラフの初期状態。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PortalGraphState {
    /// ルート（空）。
    pub root: u32,
    /// 部屋（空）。
    pub room: u32,
}

/// ポータルグラフを構築する。全体参照カウンタを1増やし、ルートと部屋は空。
pub fn construct_portal_graph(global_refs: &mut u32) -> PortalGraphState {
    *global_refs += 1;
    PortalGraphState { root: 0, room: 0 }
}

/// マスタ粒子システムの初期状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MasterParticleState {
    /// フィールド c4（-1）。
    pub field_c4: i32,
    /// フィールド c8（-1）。
    pub field_c8: i32,
    /// 上限 ba（20）。
    pub limit_ba: u16,
    /// 件数 bc（0）。
    pub count_bc: u16,
    /// 件数 b8（0）。
    pub count_b8: u16,
    /// フィールド c0（0）。
    pub field_c0: u32,
    /// フィールド dc（0.0）。
    pub field_dc: f32,
}

/// マスタ粒子システムを構築する（放出器一覧は空で初期化される前提）。
pub fn construct_master_particle() -> MasterParticleState {
    MasterParticleState {
        field_c4: -1,
        field_c8: -1,
        limit_ba: 20,
        count_bc: 0,
        count_b8: 0,
        field_c0: 0,
        field_dc: 0.0,
    }
}

/// 収集対象ノード。
#[derive(Clone, Debug, PartialEq)]
pub struct CollectNode {
    /// 識別子。
    pub id: u32,
    /// ノードかどうか。
    pub is_node: bool,
    /// 子要素。
    pub children: Vec<CollectNode>,
}

/// オブジェクトを収集する。除外対象は除き、モードで判定を切り替え、
/// 子は末尾から再帰する。モード 0 は仮想判定、1 は種別判定、その他はノード判定。
pub fn collect_objects(
    node: &CollectNode,
    exclude_id: Option<u32>,
    mode: u32,
    virtual_pred: &dyn Fn(u32) -> bool,
    type_pred: &dyn Fn(u32) -> bool,
    out: &mut Vec<u32>,
) {
    if Some(node.id) == exclude_id {
        return;
    }
    let take = match mode {
        0 => virtual_pred(node.id),
        1 => type_pred(node.id),
        _ => node.is_node,
    };
    if take {
        out.push(node.id);
    }
    if node.is_node {
        for child in node.children.iter().rev() {
            collect_objects(child, exclude_id, mode, virtual_pred, type_pred, out);
        }
    }
}

/// 要求の状態遷移（部分着地）。状態 0 なら値を置いて true。
/// 状態が 3 未満なら中間状態 2 へ遷移させ、準備シームを呼び、値を置き、
/// 状態を 0 へ戻せたら通知シームを呼んで true、戻せなければ false。
/// 比較交換そのものは単一スレッド模型で表し、実アトミックは名前つきシームに残す。
pub fn request_try_set(
    state: &mut i64,
    value: &mut i32,
    new_value: i32,
    prepare: &mut dyn FnMut(),
    notify: &mut dyn FnMut(),
) -> bool {
    let v = *state;
    if v == 0 {
        *value = new_value;
        return true;
    }
    if v < 3 {
        *state = 2;
        prepare();
        *value = new_value;
        if *state == 2 {
            *state = 0;
            notify();
            return true;
        }
        return false;
    }
    false
}


#[cfg(test)]
#[path = "b051_staging_misc2_tests.rs"]
mod tests;

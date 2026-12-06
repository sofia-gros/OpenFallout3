//! B014 下書き: マウス掴み動作、ファントムの重なり配信、制約インスタンス複製、チェーン構築。
//!
//! 手順順序を保ち、エンジン内部の作用は名前つきシームにする。

use crate::b014_havok_math::Vec4;

/// マウス掴み動作のパラメータと対象状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseGrab {
    /// ばね係数（ステップ逆数倍される）。
    pub elasticity: f32,
    /// 減衰係数。
    pub damping: f32,
    /// 最大力。
    pub max_force: f32,
    /// 速度減衰率。
    pub tau: f32,
}

/// マウス掴み動作のシーム。
pub trait MouseGrabSeam {
    /// マウス位置から世界点を得る。
    fn world_point_from_mouse(&mut self) -> Vec4;
    /// 質量中心。
    fn center_of_mass(&self) -> Vec4;
    /// 逆質量。
    fn inv_mass(&self) -> f32;
    /// 慣性行列（3x3、行優先）。
    fn inertia(&self) -> [f32; 9];
    /// 有効質量行列の組み立て補助（外積行列との合成と加算）。
    fn assemble_k(&mut self, base: [f32; 9], cross: [f32; 9], inertia: [f32; 9]) -> [f32; 9];
    /// K が解けるか（元の判定が 0 を返したら適用へ進む）。
    fn k_solvable(&mut self, k: &[f32; 9]) -> bool;
    /// 線速度の読み書き（読み: 現在値、書き: 設定）。
    fn linear_velocity(&mut self) -> Vec4;
    /// 角速度。
    fn angular_velocity(&mut self) -> Vec4;
    /// 速度設定シーム（線）。
    fn set_linear(&mut self, v: Vec4);
    /// 速度設定シーム（角）。
    fn set_angular(&mut self, v: Vec4);
    /// 位置での速度（r 点の速度）。
    fn velocity_at(&mut self, world: Vec4, r: Vec4) -> Vec4;
    /// インパルス適用。
    fn apply_impulse(&mut self, impulse: Vec4, world: Vec4);
    /// 3x3 × 3 ベクトルの乗算。
    fn solve_k(&mut self, k: &[f32; 9], v: Vec4) -> Vec4;
}

fn cross_matrix(r: Vec4) -> [f32; 9] {
    [
        0.0, -r[2], r[1],
        r[2], 0.0, -r[0],
        -r[1], r[0], 0.0,
    ]
}

fn scale4(v: Vec4, s: f32) -> Vec4 {
    [v[0] * s, v[1] * s, v[2] * s, v[3] * s]
}

/// マウス掴み動作の適用: 世界点と掴み点の差 → 有効質量 K の組み立て →
/// 解ける場合のみ、速度を tau 倍 → ばねインパルス（弾性×逆ステップで
/// スケーリングした差分＋減衰×点速度）を解いて符号反転 → 最大力で
/// クランプ → 適用 → コールバック列挙（呼び出し側）。
pub fn mouse_grab_apply(
    seam: &mut dyn MouseGrabSeam,
    grab: &MouseGrab,
    grab_point: Vec4,
    step_dt: f32,
    step_inv_dt: f32,
) -> Option<Vec4> {
    let world = seam.world_point_from_mouse();
    let delta = [world[0] - grab_point[0], world[1] - grab_point[1], world[2] - grab_point[2], 0.0];
    let inv_mass = seam.inv_mass();
    let com = seam.center_of_mass();
    let r = [world[0] - com[0], world[1] - com[1], world[2] - com[2], 0.0];
    let cross = cross_matrix(r);
    let inertia = seam.inertia();
    let mut base = [0.0f32; 9];
    base[0] = inv_mass;
    base[4] = inv_mass;
    base[8] = inv_mass;
    let k = seam.assemble_k(base, cross, inertia);
    if !seam.k_solvable(&k) {
        return None;
    }
    let lin = scale4(seam.linear_velocity(), grab.tau);
    seam.set_linear(lin);
    let ang = scale4(seam.angular_velocity(), grab.tau);
    seam.set_angular(ang);
    let point_vel = seam.velocity_at(world, r);
    let spring = [
        delta[0] * (grab.elasticity * step_inv_dt) + point_vel[0] * grab.damping,
        delta[1] * (grab.elasticity * step_inv_dt) + point_vel[1] * grab.damping,
        delta[2] * (grab.elasticity * step_inv_dt) + point_vel[2] * grab.damping,
        0.0,
    ];
    let solved = seam.solve_k(&k, spring);
    let mut impulse = scale4(solved, -1.0);
    let len = (impulse[0] * impulse[0] + impulse[1] * impulse[1] + impulse[2] * impulse[2]).sqrt();
    let max_impulse = step_dt * grab.max_force;
    if len * len > max_impulse * max_impulse {
        let s = max_impulse / len;
        impulse = scale4(impulse, s);
    }
    seam.apply_impulse(impulse, world);
    Some(impulse)
}

/// ファントムの重なり配信シーム。
pub trait OverlapDispatchSeam {
    /// 形状種別の組からエージェント関数を引いて 2 体の問い合わせを行う。
    fn dispatch_pair(&mut self, self_type: i32, other_type: i32, other_index: usize);
    /// 侵入問い合わせ版。
    fn query_pair(&mut self, self_type: i32, other_type: i32, other_index: usize);
    /// コレクタがヒット距離を持つか（侵入問い合わせの打ち切り条件）。
    fn collector_has_hit(&self) -> bool;
}

/// 重なり配信: 一覧を末尾から走査して各相手と配信する。
pub fn phantom_dispatch_overlaps<S: OverlapDispatchSeam>(
    seam: &mut S,
    self_shape_type: i32,
    other_shape_types: &[i32],
) {
    for i in (0..other_shape_types.len()).rev() {
        seam.dispatch_pair(self_shape_type, other_shape_types[i], i);
    }
}

/// 侵入問い合わせ: 一覧を末尾から走査し、コレクタがヒットを持つたびに止める。
pub fn phantom_query_penetrations<S: OverlapDispatchSeam>(
    seam: &mut S,
    self_shape_type: i32,
    other_shape_types: &[i32],
) {
    for i in (0..other_shape_types.len()).rev() {
        seam.query_pair(self_shape_type, other_shape_types[i], i);
        if seam.collector_has_hit() {
            break;
        }
    }
}

/// 制約インスタンス複製の分岐結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneOutcome {
    /// 大型データから複製を構築した（構築シーム実施済み）。
    Large,
    /// 小型データから複製を構築した。
    Small,
    /// 参照カウントを増やして元のインスタンスをそのまま返す種別。
    Shared,
    /// 未対応種別（0 を返す）。
    Unsupported,
}

/// 制約インスタンス複製のシーム。
pub trait CloneInstanceSeam {
    /// 大型データの複製構築（変換 2 つ・パラメータ 2 つ・フラグ付きブロック写し・フラグ設定）。
    fn build_large_clone(&mut self);
    /// 小型データの複製構築（変換 2 つ・パラメータ 5 フィールド写し）。
    fn build_small_clone(&mut self);
    /// 参照カウントを増やす。
    fn add_reference(&mut self);
    /// 複製側の参照を外す。
    fn remove_clone_reference(&mut self);
    /// 本体のインスタンス構築（確保＋配置）。
    fn build_instance(&mut self);
}

/// 制約インスタンス複製の本体分岐: 種別 7 = 大型、種別 2 = 小型、
/// 種別 18・19 = サイズ・フラグが非 0 なら参照を増やして共有、
/// それ以外は未対応。構築した場合は本体を組み立てて複製側参照を外す。
pub fn clone_constraint_instance<S: CloneInstanceSeam>(
    seam: &mut S,
    data_kind: i32,
    size_and_flags: i32,
) -> CloneOutcome {
    let outcome = match data_kind {
        7 => {
            seam.build_large_clone();
            CloneOutcome::Large
        }
        2 => {
            seam.build_small_clone();
            CloneOutcome::Small
        }
        18 | 19 => {
            if size_and_flags != 0 {
                seam.add_reference();
            }
            return CloneOutcome::Shared;
        }
        _ => return CloneOutcome::Unsupported,
    };
    seam.build_instance();
    seam.remove_clone_reference();
    outcome
}

/// チェーン構築の検証結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainBuildError {
    /// 辺データの展開に失敗した。
    BadEdgeData,
    /// 辺の接続が現在の末尾と合わない。
    Disconnected,
    /// 必須データ a が無い。
    MissingA,
}

/// チェーン構築のシーム（報告・破棄を含む）。
pub trait ChainBuildSeam {
    /// 辺から (始点, 終点) を取り出す。
    fn edge_endpoints(&mut self, edge: usize) -> (usize, usize);
    /// 辺の検証展開: (first, second) を返す。戻り値の第 1 要素 1 = 失敗。
    fn expand_edge_endpoints(&mut self, edge: usize) -> (i32, usize, usize);
    /// 辺データを (a, b, c) へ展開する。
    fn expand_edge_data(&mut self, edge: usize, out: &mut [Option<usize>; 3]);
    /// エラー報告（文面種別コードで分岐）。
    fn report(&mut self, which: i32);
    /// 構築途中のチェーンと結果を破棄する。
    fn discard_partial(&mut self);
    /// 辺をチェーンへ追加する（反転印は呼び出し側で付ける）。
    fn append_edge(&mut self, first: usize, second: usize, a: usize, b: usize, c: usize);
    /// 結果ノード列へ実体を追加する。
    fn push_node(&mut self, entity: usize);
    /// 現在の末尾ノード。
    fn back_node(&self) -> usize;
    /// データの複製（clone 指定時）。
    fn clone_data(&mut self, id: usize) -> usize;
}

/// チェーン構築の本体手順: 先頭辺から開始ノードを決め、各辺について
/// 展開検証 → 向きの調整 → データ検証（b/c が無ければ a で代用）→
/// 必要なら複製 → 追加 → 次ノード登録、を繰り返す。
/// 失敗時は報告して部分構築を破棄し Err を返す。
pub fn build_constraint_chain<S: ChainBuildSeam>(
    seam: &mut S,
    edge_count: usize,
    clone: bool,
    reversed_marks: &mut Vec<bool>,
) -> Result<(), ChainBuildError> {
    if edge_count == 0 {
        return Ok(());
    }
    let (a0, b0) = seam.edge_endpoints(0);
    let mut start = a0;
    if edge_count > 1 {
        let (a1, b1) = seam.edge_endpoints(1);
        if start == a1 || start == b1 {
            start = b0;
        }
    }
    seam.push_node(start);
    for i in 0..edge_count {
        let (ea, eb) = seam.edge_endpoints(i);
        let (status, mut first, mut second) = seam.expand_edge_endpoints(i);
        if status == 1 {
            seam.report(0);
            seam.discard_partial();
            return Err(ChainBuildError::BadEdgeData);
        }
        if ea != seam.back_node() {
            std::mem::swap(&mut first, &mut second);
        }
        if eb != seam.back_node() {
            seam.report(1);
            seam.discard_partial();
            return Err(ChainBuildError::Disconnected);
        }
        let mut data = [None, None, None];
        seam.expand_edge_data(i, &mut data);
        let mut a = match data[0] {
            Some(v) => v,
            None => {
                seam.report(2);
                seam.discard_partial();
                return Err(ChainBuildError::MissingA);
            }
        };
        let mut b = data[1].unwrap_or(a);
        let mut c = data[2].unwrap_or(a);
        if clone {
            a = seam.clone_data(a);
            b = seam.clone_data(b);
            c = seam.clone_data(c);
        }
        seam.append_edge(first, second, a, b, c);
        let back = seam.back_node();
        if ea == back {
            reversed_marks.push(true);
            let next = seam.edge_endpoints(i).1;
            seam.push_node(next);
        } else {
            seam.push_node(ea);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clone_outcome_kinds() {
        #[derive(Default)]
        struct Seam {
            calls: Vec<&'static str>,
        }
        impl CloneInstanceSeam for Seam {
            fn build_large_clone(&mut self) { self.calls.push("large"); }
            fn build_small_clone(&mut self) { self.calls.push("small"); }
            fn add_reference(&mut self) { self.calls.push("addref"); }
            fn remove_clone_reference(&mut self) { self.calls.push("rmref"); }
            fn build_instance(&mut self) { self.calls.push("instance"); }
        }
        let mut s = Seam::default();
        assert_eq!(clone_constraint_instance(&mut s, 7, 0), CloneOutcome::Large);
        assert_eq!(s.calls, vec!["large", "instance", "rmref"]);
        let mut s2 = Seam::default();
        assert_eq!(clone_constraint_instance(&mut s2, 18, 3), CloneOutcome::Shared);
        assert_eq!(s2.calls, vec!["addref"]);
        let mut s3 = Seam::default();
        assert_eq!(clone_constraint_instance(&mut s3, 99, 0), CloneOutcome::Unsupported);
        assert!(s3.calls.is_empty());
    }

    #[test]
    fn dispatch_order_reversed() {
        struct Seam(Vec<i32>);
        impl OverlapDispatchSeam for Seam {
            fn dispatch_pair(&mut self, _a: i32, _b: i32, idx: usize) { self.0.push(idx as i32); }
            fn query_pair(&mut self, _a: i32, _b: i32, _idx: usize) {}
            fn collector_has_hit(&self) -> bool { false }
        }
        let mut s = Seam(Vec::new());
        phantom_dispatch_overlaps(&mut s, 1, &[5, 6, 7]);
        assert_eq!(s.0, vec![2, 1, 0]);
    }
}

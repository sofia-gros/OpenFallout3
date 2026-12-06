//! 慣性計算の後段群の下書き。
//!
//! 形状からの質量特性の振り分け、辺グラフの再帰的な慣性伝播、
//! 件数付きレコードの読み込みを表す。

/// 形状の境界（重心と寸法）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeometryBounds {
    /// 重心。
    pub center: [f32; 4],
    /// 寸法。
    pub dimensions: [f32; 3],
}

/// 質量特性の結果ビュー。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MassResult {
    /// 体積。
    pub volume: f32,
    /// 質量。
    pub mass: f32,
    /// 重心。
    pub center: [f32; 4],
    /// 慣性（4x4）。
    pub inertia: [f32; 16],
}

/// 形状の質量特性を求める（部分着地）。
/// 質量が非正なら 1.0 に直す。境界から箱特性を作り、積分器の体積が非正なら
/// 箱特性をそのまま採用する。正なら密度で積分し、対角は箱対角×0.1（倍率シーム値
/// 0.10000000149011612）より大きければ置換し、非対角は負でない最大へ対称化する。
/// 境界取得と積分器そのものは名前つきシームとして受ける。
pub fn geometry_mass_properties(
    mass: f32,
    bounds: &dyn Fn() -> GeometryBounds,
    box_from_dimensions: &dyn Fn([f32; 3], f32) -> MassResult,
    integrate: &dyn Fn([f32; 4]) -> Option<(f32, [f32; 4], [f32; 16])>,
) -> MassResult {
    let mass = if mass <= 0.0 { 1.0 } else { mass };
    let b = bounds();
    let mut box_props = box_from_dimensions(b.dimensions, mass);
    box_props.center = b.center;
    let neg_center = [-b.center[0], -b.center[1], -b.center[2], -b.center[3]];
    let Some((volume, int_center, int_inertia)) = integrate(neg_center) else {
        return box_props;
    };
    if volume <= 0.0 {
        return box_props;
    }
    let mut result = MassResult { volume, mass, center: int_center, inertia: int_inertia };
    for i in 0..4 {
        result.center[i] = b.center[i] + result.center[i];
    }
    let scale = 0.10000000149011612f64;
    for i in 0..3 {
        let t = (box_props.inertia[i * 5] as f64) * scale;
        if t > result.inertia[i * 5] as f64 {
            result.inertia[i * 5] = t as f32;
            result.center[i] = b.center[i];
            for j in 0..3 {
                if j != i {
                    let v = result.inertia[i * 4 + j].max(0.0);
                    result.inertia[j * 4 + i] = v;
                    result.inertia[i * 4 + j] = v;
                }
            }
        }
    }
    result
}

/// 辺（両端ノード番号を持つ）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphEdge {
    /// 端点1。
    pub node_a: i32,
    /// 端点2。
    pub node_b: i32,
    /// 識別子（除去収集の対象を表す）。
    pub id: usize,
}

/// ノードの慣性情報シーム。
pub trait NodeInertia {
    /// 固定またはキーフレームかどうか。
    fn is_fixed_or_keyframed(&self, node: i32) -> bool;
    /// 慣性対角 (m00, m11, m22) を返す。
    fn inertia_diag(&self, node: i32) -> [f32; 3];
    /// 慣性対角を設定シームへ書き戻す。
    fn set_inertia_diag(&mut self, node: i32, diag: [f32; 3]);
}

/// 辺グラフを再帰的にたどり慣性を伝播させる（中核計算の着地）。
/// 対象ノードに接する辺を末尾詰めで取り除きながら集め、各辺の向こう側へ再帰する。
/// 合計と最大を集め、固定ノードなら 0 を返す。そうでなければ
/// 最小対角を上限とし、合計で締めた値を対角へ書き戻し、戻り値を計算する。
pub fn propagate_inertia(
    edges: &mut Vec<GraphEdge>,
    node: i32,
    value: f32,
    nodes: &mut dyn NodeInertia,
) -> f32 {
    let mut collected: Vec<GraphEdge> = Vec::new();
    let mut i = edges.len();
    while i > 0 {
        i -= 1;
        let e = edges[i];
        let other = if e.node_a == node {
            e.node_b
        } else if e.node_b == node {
            e.node_a
        } else {
            continue;
        };
        if other == 0 {
            continue;
        }
        let n = edges.len() - 1;
        edges.swap(i, n);
        edges.truncate(n);
        collected.push(e);
    }
    let mut sum = 0.0f32;
    let mut best = 0.0f32;
    let mut idx = collected.len();
    while idx > 0 {
        idx -= 1;
        let e = collected[idx];
        let other = if e.node_a == node { e.node_b } else { e.node_a };
        let r = propagate_inertia(edges, other, value, nodes);
        sum += r;
        if best < r {
            best = r;
        }
    }
    if nodes.is_fixed_or_keyframed(node) {
        return 0.0;
    }
    let diag = nodes.inertia_diag(node);
    let max_diag = diag[0].min(diag[1].min(diag[2]));
    if sum == 0.0 {
        return max_diag;
    }
    let clamped = (sum).min(max_diag * value).min(best);
    let mut new_diag = diag;
    if !(clamped < diag[0]) {
        new_diag[0] = clamped;
    }
    if !(clamped < diag[1]) {
        new_diag[1] = clamped;
    }
    if !(clamped < diag[2]) {
        new_diag[2] = clamped;
    }
    nodes.set_inertia_diag(node, new_diag);
    (max_diag * value).min(max_diag + sum).min(clamped)
}

/// 件数付きレコード（16バイト単位）の読み込み結果。
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedRecords {
    /// 読み込んだレコード群。
    pub records: Vec<[u32; 4]>,
    /// 読み込んだバイト数（件数×16）。
    pub bytes: u32,
}

/// 件数を読み、配列を確保し直して各レコードを読む（部分着地）。
/// バイト順フラグが 1 でない場合は各要素の4バイトを反転する。
/// ストリーム読み込みは名前つきシームとして受ける。
pub fn load_counted_records(
    read_count: &mut dyn FnMut() -> u32,
    read_record: &mut dyn FnMut(usize) -> [u32; 4],
    byte_swap_needed: bool,
) -> LoadedRecords {
    let count = read_count();
    let mut records = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        let mut item = read_record(i);
        if byte_swap_needed {
            for v in item.iter_mut() {
                *v = v.swap_bytes();
            }
        }
        records.push(item);
    }
    LoadedRecords { records, bytes: count * 16 }
}

#[cfg(test)]
#[path = "b051_inertia_extra_tests.rs"]
mod tests;

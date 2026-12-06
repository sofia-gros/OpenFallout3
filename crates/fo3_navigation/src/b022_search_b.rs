//! 経路探索まわりの下書きその 2（視点スムーザ探索と近傍展開）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

use super::b022_search::{add3, cross3, len3, mul3, norm3, sqr_len_xy, sub3, Vec3};

/// 辺点のモデル。
#[derive(Debug, Clone, Copy, Default)]
pub struct EdgePoint {
    /// 位置。
    pub location: Vec3,
    /// 三角形識別子。
    pub triangle_id: u16,
}

/// 視点スムーザ探索の要求モデル。
#[derive(Debug, Clone, Copy)]
pub struct PovRequest {
    /// 半径。
    pub radius: f32,
    /// 水中経路かどうか。
    pub underwater: bool,
}

/// 視点スムーザの直線探索（部分着地）。
///
/// 直線プローブシームで原点→目標を試し、失敗なら false。水中なら
/// ヒットの z を目標 z にして true。そうでなければ、広がり
/// （半径二乗が距離二乗より大なら距離×0.9、他は半径×0.9）と
/// 横方向ベクトルから左右の開始・終了オフセットを作り、左側・
/// 右側の順に 2 段プローブを行う。終了円弧でない場合は最後に
/// 高さ調整シームでヒットの z を直す。
#[allow(clippy::too_many_arguments)]
pub fn pov_search<Probe, Adjust>(
    request: &PovRequest,
    origin: &EdgePoint,
    target: Vec3,
    hit: &mut EdgePoint,
    start_arc: bool,
    end_arc: bool,
    dest_height: &mut f32,
    probe: &mut Probe,
    adjust: Adjust,
) -> bool
where
    Probe: FnMut(&EdgePoint, Vec3, &mut EdgePoint, &mut f32) -> bool,
    Adjust: FnOnce(&mut EdgePoint, f32, f32, &mut f32),
{
    if !probe(origin, target, hit, dest_height) {
        return false;
    }
    if request.underwater {
        hit.location[2] = target[2];
        return true;
    }
    let delta = sub3(target, origin.location);
    let direction = norm3(delta);
    let spread = if request.radius * request.radius > delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2] {
        len3(delta) * 0.9
    } else {
        request.radius * 0.9
    };
    let advance = mul3(direction, spread);
    let lateral = cross3([0.0, 0.0, 1.0], direction);
    let (start_left, start_right) = if start_arc {
        (
            add3(mul3(lateral, spread * 0.5), mul3(advance, 0.5)),
            add3(mul3(mul3(lateral, -1.0), spread * 0.5), mul3(advance, 0.5)),
        )
    } else {
        (
            mul3(lateral, request.radius * 0.9),
            mul3(mul3(lateral, -1.0), request.radius * 0.9),
        )
    };
    let (end_left, end_right) = if end_arc {
        (
            sub3(mul3(lateral, spread * 0.5), mul3(advance, 0.5)),
            sub3(mul3(mul3(lateral, -1.0), spread * 0.5), mul3(advance, 0.5)),
        )
    } else {
        (
            mul3(lateral, request.radius * 0.9),
            mul3(mul3(lateral, -1.0), request.radius * 0.9),
        )
    };
    let mut result = EdgePoint::default();
    let mut end_result = EdgePoint::default();
    let mut probe_distance = 0.0f32;
    if !probe(origin, add3(origin.location, start_left), &mut result, &mut probe_distance) {
        return false;
    }
    if !probe(&result, add3(target, end_left), &mut end_result, &mut probe_distance) {
        return false;
    }
    if !probe(origin, add3(origin.location, start_right), &mut result, &mut probe_distance) {
        return false;
    }
    if !probe(&result, add3(target, end_right), &mut end_result, &mut probe_distance) {
        return false;
    }
    if !end_arc {
        let mut saved = hit.location[2];
        adjust(hit, f32::MAX, f32::MAX, &mut saved);
        hit.location[2] = saved;
    }
    true
}

/// 球のモデル。
#[derive(Debug, Clone, Copy)]
pub struct Sphere {
    /// 中心。
    pub center: Vec3,
    /// 半径。
    pub radius: f32,
}

/// 円弧のモデル。
#[derive(Debug, Clone, Copy)]
pub struct CircularArc {
    /// 側（0 か否か）。
    pub side: i32,
    /// 始方向。
    pub from: Vec3,
}

/// 視点スムーザの円弧探索。
///
/// 側 0 なら検証半径 = 球半径 − 自半径×0.9、他なら 自半径×0.9 +
/// 球半径。検証球の中心へ向けたプローブと円弧ヒットシームを通し、
/// 次に半径の組み合わせを入れ替えて同じ手順を繰り返す。2 回目が
/// 通れば true、途中で落ちれば false。
pub fn pov_search_arc<Probe, ArcHit>(
    self_radius: f32,
    edge: &EdgePoint,
    sphere: &Sphere,
    arc: &CircularArc,
    probe: &mut Probe,
    mut arc_hit: ArcHit,
) -> bool
where
    Probe: FnMut(&EdgePoint, Vec3, &mut EdgePoint, &mut f32) -> bool,
    ArcHit: FnMut(&EdgePoint, &Sphere, &CircularArc) -> bool,
{
    let mut radius = if arc.side == 0 {
        sphere.radius - self_radius * 0.9
    } else {
        self_radius * 0.9 + sphere.radius
    };
    let mut test = Sphere {
        center: sphere.center,
        radius,
    };
    let mut hit = EdgePoint::default();
    let mut t = 0.0f32;
    let target1 = add3(
        sphere.center,
        [arc.from[0] * radius, arc.from[1] * radius, 0.0],
    );
    if !probe(edge, target1, &mut hit, &mut t) {
        return false;
    }
    if !arc_hit(&hit, &test, arc) {
        return false;
    }
    radius = if arc.side == 0 {
        self_radius * 0.9 + sphere.radius
    } else {
        sphere.radius - self_radius * 0.9
    };
    test = Sphere {
        center: sphere.center,
        radius,
    };
    let target2 = add3(
        sphere.center,
        [arc.from[0] * radius, arc.from[1] * radius, 0.0],
    );
    if !probe(edge, target2, &mut hit, &mut t) {
        return false;
    }
    arc_hit(&hit, &test, arc)
}

/// 近傍展開のクエリモデル。
#[derive(Debug, Clone, Copy)]
pub struct ExpandQuery {
    /// 親ノードの添字（無い場合は None）。
    pub parent_node: Option<usize>,
    /// 自ノードの添字。
    pub self_node: usize,
}

/// 近傍展開のノードモデル。
#[derive(Debug, Clone, Copy)]
pub struct ExpandNode {
    /// 位置。
    pub position: Vec3,
    /// 種別。
    pub kind: i32,
}

/// 近傍展開の骨格（部分着地）。
///
/// 層（バケット）を親ノードの層から総数まで、ノードを順に走査し、
/// 自分自身と親ノードを飛ばす。親方向との差分について、縦成分の
/// 二乗が横成分の二乗 × 勾配係数² を超えるものを飛ばす。接線計算
/// シームが 0 本を返したら飛ばし、残りは候補処理シームへ渡す。
/// 候補内部（円弧・コスト・出力登録）は名前つきシームとして残す。
pub fn expand_neighbors<Candidate, Tangents>(
    buckets: &[Vec<ExpandNode>],
    start_layer: usize,
    query: &ExpandQuery,
    slope_factor: f32,
    tangents: Tangents,
    candidate: &mut Candidate,
) where
    Tangents: Fn(&ExpandNode, &ExpandNode) -> usize,
    Candidate: FnMut(usize, usize),
{
    let parent = &buckets[start_layer][query.self_node];
    for (layer, bucket) in buckets.iter().enumerate().skip(start_layer) {
        for (ni, node) in bucket.iter().enumerate() {
            if layer == start_layer && ni == query.self_node {
                continue;
            }
            if query.parent_node == Some(ni) && layer == start_layer {
                continue;
            }
            let to_node = sub3(node.position, parent.position);
            let horizontal = sqr_len_xy(to_node);
            let vertical = to_node[2] * to_node[2];
            if vertical > horizontal * slope_factor * slope_factor {
                continue;
            }
            let n = tangents(parent, node);
            if n == 0 {
                continue;
            }
            candidate(layer, ni);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pov_search_underwater_shortcut() {
        let request = PovRequest {
            radius: 1.0,
            underwater: true,
        };
        let origin = EdgePoint {
            location: [0.0, 0.0, 0.0],
            triangle_id: 0,
        };
        let mut hit = EdgePoint::default();
        let mut dest = 0.0f32;
        let ok = pov_search(
            &request,
            &origin,
            [10.0, 0.0, 7.0],
            &mut hit,
            false,
            false,
            &mut dest,
            &mut |_, target, hit_out, _| {
                hit_out.location = target;
                true
            },
            |_, _, _, _| panic!("adjust must not run"),
        );
        assert!(ok);
        assert_eq!(hit.location[2], 7.0);
    }

    #[test]
    fn pov_arc_radius_swap() {
        let edge = EdgePoint::default();
        let sphere = Sphere {
            center: [0.0, 0.0, 0.0],
            radius: 10.0,
        };
        let arc = CircularArc {
            side: 0,
            from: [1.0, 0.0, 0.0],
        };
        let mut radii = Vec::new();
        let ok = pov_search_arc(
            2.0,
            &edge,
            &sphere,
            &arc,
            &mut |_, _, _, _| true,
            |_, test, _| {
                radii.push(test.radius);
                true
            },
        );
        assert!(ok);
        // 1 回目: 10 - 2*0.9 = 8.2、2 回目: 2*0.9 + 10 = 11.8。
        assert!((radii[0] - 8.2).abs() < 1e-6);
        assert!((radii[1] - 11.8).abs() < 1e-6);
    }

    #[test]
    fn expand_skips_self_and_steep() {
        let buckets = vec![vec![
            ExpandNode {
                position: [0.0, 0.0, 0.0],
                kind: 0,
            },
            ExpandNode {
                position: [1.0, 0.0, 5.0],
                kind: 0,
            },
            ExpandNode {
                position: [3.0, 0.0, 0.0],
                kind: 0,
            },
        ]];
        let query = ExpandQuery {
            parent_node: None,
            self_node: 0,
        };
        let mut seen = Vec::new();
        expand_neighbors(&buckets, 0, &query, 1.0, |_, _| 1, &mut |layer, ni| {
            seen.push((layer, ni))
        });
        // 添字 1 は縦成分過大で落ち、添字 2 だけが候補になる。
        assert_eq!(seen, vec![(0, 2)]);
    }
}

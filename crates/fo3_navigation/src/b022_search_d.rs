//! 経路探索まわりの下書きその 4（近傍展開の本体）。
//!
//! 型とシーム定義は b022_search_c に置く。本体は正典の
//! 計算トレースどおりに候補展開を行う。

use super::b022_search::{add3, cross3, len3, sqr_len_xy, sub3, Vec3};
use super::b022_search_b::Sphere;
use super::b022_search_c::*;

/// 近傍展開。
///
/// 層を自ノードの層から総数まで走査し、各ノードについて:
/// ポインタ同一性で自分と親ノードを飛ばし、勾配係数（固定の
/// 倍精度定数）で急な段差を飛ばし、接線ごとに候補を展開する。
/// 候補では、くさび内包の除外、辺交差の閾値判定、入口・出口の
/// 射影と高さ制限、円弧係数・区間係数、コスト計算、結果の
/// 登録と出力追加（動作区分 0 は 1 へ落ちて両方行う）を行う。
/// キャッシュ参照に失敗したときだけ全体が false を返す。
pub fn expand_neighbors(
    buckets: &[Vec<ExpandNode>],
    start_layer: usize,
    parent_node: &ExpandNode,
    query: &ExpandQuery,
    hooks: &mut ExpandHooks,
    output: &mut Vec<ExpandResult>,
) -> bool {
    for (layer, bucket) in buckets.iter().enumerate().skip(start_layer) {
        for node in bucket.iter() {
            if node.id == query.self_node_id {
                continue;
            }
            if let Some(parent) = &query.parent {
                if node.id == parent.node_id {
                    continue;
                }
            }
            let mut to_node = sub3(node.position, parent_node.position);
            let horizontal = sqr_len_xy(to_node);
            let vertical = to_node[2] * to_node[2];
            if vertical as f64 > horizontal as f64 * GRADIENT_SLOPE * GRADIENT_SLOPE {
                continue;
            }
            let circle_a = Sphere {
                center: parent_node.position,
                radius: parent_node.radius,
            };
            let circle_b = Sphere {
                center: node.position,
                radius: node.radius,
            };
            let tangents = (hooks.tangents)(parent_node, node);
            if tangents.is_empty() {
                continue;
            }
            for tangent in tangents.iter() {
                if query.parent.is_some() {
                    let rotation = vec2_from_angle(4.712389);
                    let plus = if query.direction == 0 {
                        vec2_left(query.link_forward, rotation)
                    } else {
                        vec2_right(query.link_forward, rotation)
                    };
                    let wedge = ExpandArc {
                        from: plus,
                        to: query.link_forward,
                        direction: query.direction,
                    };
                    if wedge_contains(hooks, &wedge, tangent.from) {
                        continue;
                    }
                }
                let mut cross1: Vec3 = [0.0, 0.0, 0.0];
                let mut cross2: Vec3 = [0.0, 0.0, 0.0];
                let delta = sub3(
                    sub3(
                        add3(circle_b.center, vec2_to_point(tangent.to, circle_b.radius)),
                        circle_a.center,
                    ),
                    vec2_to_point(tangent.from, circle_a.radius),
                );
                if parent_node.kind != 3 && node.kind == 0 {
                    let threshold = 1.0f32;
                    to_node[2] = 0.0;
                    let mut edge1 = node.side_a;
                    edge1[2] = 0.0;
                    let mut edge2 = node.side_b;
                    edge2[2] = 0.0;
                    cross1 = cross3(edge1, delta);
                    cross2 = cross3(edge2, delta);
                    if cross1[2] > threshold && cross2[2] > threshold {
                        continue;
                    }
                }
                if parent_node.kind != 3 && node.kind == 0 {
                    if tangent.endpoint == 0 {
                        if (cross2[2] as f64) < CROSS_THRESHOLD_B {
                            continue;
                        }
                    } else if (cross1[2] as f64) < CROSS_THRESHOLD_B {
                        continue;
                    }
                }
                let arc = ExpandArc {
                    from: query.link_forward,
                    to: tangent.from,
                    direction: query.direction,
                };
                let parent_entry = match &query.parent {
                    None => match (hooks.cache_lookup)() {
                        None => return false,
                        Some((root, tag, position)) => ExpandLocation {
                            root,
                            tag,
                            flags: -1,
                            position,
                        },
                    },
                    Some(_) => query.link_location,
                };
                let mut arc_factor = 1.0f32;
                let entry;
                if query.parent.is_none() {
                    entry = parent_entry;
                } else {
                    let (ok, found) = (hooks.arc_traverse)(&parent_entry, &circle_a, &arc);
                    if !ok {
                        if hooks.debug_enabled {
                            (hooks.draw_arc)(&circle_a, &arc, DRAW_FAILURE);
                        }
                        continue;
                    }
                    entry = found;
                    if (entry.position[2] - circle_a.center[2]).abs() >= HEIGHT_LIMIT {
                        continue;
                    }
                    arc_factor = (hooks.arc_factor)(parent_node, &arc, node);
                    if arc_factor == f32::MAX {
                        if hooks.debug_enabled {
                            (hooks.draw_arc)(&circle_a, &arc, DRAW_FACTOR_MAX);
                        }
                        continue;
                    }
                }
                let exit_point = add3(circle_b.center, vec2_to_point(tangent.to, circle_b.radius));
                let (ok, exit_location) = (hooks.project_location)(&entry, exit_point);
                if !ok {
                    if hooks.debug_enabled {
                        (hooks.draw_segment)(entry.position, exit_location.position, DRAW_FAILURE);
                    }
                    continue;
                }
                if (exit_location.position[2] - circle_b.center[2]).abs() >= HEIGHT_LIMIT {
                    continue;
                }
                let segment_factor =
                    (hooks.segment_factor)(parent_node, entry.position, exit_location.position, node);
                if segment_factor == f32::MAX {
                    if hooks.debug_enabled {
                        (hooks.draw_segment)(entry.position, exit_location.position, DRAW_FACTOR_MAX);
                    }
                    continue;
                }
                if hooks.debug_enabled {
                    if query.parent.is_some() {
                        (hooks.draw_arc)(&circle_a, &arc, DRAW_SUCCESS);
                    }
                    (hooks.draw_segment)(entry.position, exit_location.position, DRAW_SUCCESS);
                }
                let mut cost = query.cost;
                if query.parent.is_some() {
                    cost += (hooks.arc_length_factor)(&arc, parent_node.radius)
                        * (node.extra_cost + arc_factor + segment_factor);
                }
                cost += len3(sub3(exit_location.position, entry.position));
                let key = (node.id as u32).wrapping_add(tangent.endpoint as u32);
                let (action, result_id) = (hooks.insert_result)(key, cost);
                match action {
                    0 => {
                        (hooks.register_result)(result_id, node.id, tangent.endpoint, layer);
                        output.push(ExpandResult {
                            id: result_id,
                            location_a: entry,
                            location_b: exit_location,
                            from: tangent.from,
                            to: tangent.to,
                            cost,
                        });
                    }
                    1 => {
                        output.push(ExpandResult {
                            id: result_id,
                            location_a: entry,
                            location_b: exit_location,
                            from: tangent.from,
                            to: tangent.to,
                            cost,
                        });
                    }
                    _ => {}
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: usize, position: Vec3) -> ExpandNode {
        ExpandNode {
            id,
            kind: 1,
            position,
            radius: 1.0,
            side_a: [0.0, 0.0, 0.0],
            side_b: [0.0, 0.0, 0.0],
            extra_cost: 0.0,
        }
    }

    #[test]
    fn cross_threshold_b_bit_pattern() {
        // 第 2 交差閾値は確定したビットパターンどおりでなければならない。
        assert_eq!(CROSS_THRESHOLD_B.to_bits(), 0xBFB99999A0000000);
    }

    #[test]
    fn expand_skips_self_and_steep_and_registers() {
        let parent = node(100, [0.0, 0.0, 0.0]);
        let buckets = vec![vec![
            parent,
            node(101, [1.0, 0.0, 5.0]),
            node(102, [3.0, 0.0, 0.0]),
        ]];
        let query = ExpandQuery {
            self_node_id: 100,
            direction: 0,
            cost: 0.0,
            link_forward: [1.0, 0.0],
            link_location: ExpandLocation::default(),
            parent: None,
        };
        let mut registered: Vec<(usize, usize, i32, usize)> = Vec::new();
        let mut output: Vec<ExpandResult> = Vec::new();
        let ok = {
            let mut tangents = |_: &ExpandNode, _: &ExpandNode| {
                vec![ExpandTangent {
                    endpoint: 0,
                    from: [1.0, 0.0],
                    to: [1.0, 0.0],
                }]
            };
            let mut within = |_: Vec2, _: Vec2| false;
            let mut cache = || Some((Some(7usize), 3u16, [0.0, 0.0, 0.0]));
            let mut project = |_: &ExpandLocation, point: Vec3| {
                (
                    true,
                    ExpandLocation {
                        root: Some(7),
                        tag: 3,
                        flags: -1,
                        position: point,
                    },
                )
            };
            let mut traverse = |_: &ExpandLocation, _: &Sphere, _: &ExpandArc| {
                (true, ExpandLocation::default())
            };
            let mut arc_factor = |_: &ExpandNode, _: &ExpandArc, _: &ExpandNode| 1.0f32;
            let mut segment_factor = |_: &ExpandNode, _: Vec3, _: Vec3, _: &ExpandNode| 0.5f32;
            let mut arc_length = |_: &ExpandArc, _: f32| 0.0f32;
            let mut insert = |_: u32, _: f32| (0i32, 55usize);
            let mut register = |id: usize, node_id: usize, endpoint: i32, layer: usize| {
                registered.push((id, node_id, endpoint, layer));
            };
            let mut draw_arc = |_: &Sphere, _: &ExpandArc, _: i32| {};
            let mut draw_segment = |_: Vec3, _: Vec3, _: i32| {};
            let mut hooks = ExpandHooks {
                tangents: &mut tangents,
                angle_within_span: &mut within,
                cache_lookup: &mut cache,
                project_location: &mut project,
                arc_traverse: &mut traverse,
                arc_factor: &mut arc_factor,
                segment_factor: &mut segment_factor,
                arc_length_factor: &mut arc_length,
                insert_result: &mut insert,
                register_result: &mut register,
                draw_arc: &mut draw_arc,
                draw_segment: &mut draw_segment,
                debug_enabled: false,
            };
            expand_neighbors(&buckets, 0, &parent, &query, &mut hooks, &mut output)
        };
        assert!(ok);
        // 自分（同一性一致）と急な段差（縦 25 > 横 1 × 1.2²）は落ち、
        // 残り 1 件が区分 0 → 登録してから出力へ追加される。
        assert_eq!(registered, vec![(55, 102, 0, 0)]);
        assert_eq!(output.len(), 1);
        // コスト = 出口 (4,0,0) と入口 (0,0,0) の距離。
        assert_eq!(output[0].cost, 4.0);
    }
}

//! 慣性後段群のテスト。
use super::*;
struct Nodes;
impl NodeInertia for Nodes {
    fn is_fixed_or_keyframed(&self, node: i32) -> bool { node == 99 }
    fn inertia_diag(&self, _node: i32) -> [f32; 3] { [10.0, 20.0, 30.0] }
    fn set_inertia_diag(&mut self, _node: i32, _diag: [f32; 3]) {}
}
#[test]
fn fixed_node_returns_zero() { let mut edges = vec![GraphEdge { node_a: 99, node_b: 5, id: 0 }]; let mut n = Nodes; assert_eq!(propagate_inertia(&mut edges, 99, 2.0, &mut n), 0.0); }
#[test]
fn leaf_returns_min_diag() { let mut edges = vec![]; let mut n = Nodes; assert_eq!(propagate_inertia(&mut edges, 7, 2.0, &mut n), 10.0); }
#[test]
fn load_records_swaps() { let mut c = || 2u32; let mut r = |i: usize| [i as u32, 0x01020304, 0, 0]; let out = load_counted_records(&mut c, &mut r, true); assert_eq!(out.bytes, 32); assert_eq!(out.records[1][1], 0x04030201); }
#[test]
fn geometry_fallback_to_box() { let bounds = || GeometryBounds { center: [1.0, 2.0, 3.0, 0.0], dimensions: [2.0, 2.0, 2.0] }; let boxf = |_d: [f32; 3], _m: f32| MassResult { volume: 8.0, mass: 1.0, center: [0.0; 4], inertia: [0.0; 16] }; let integ = |_c: [f32; 4]| None; let out = geometry_mass_properties(0.0, &bounds, &boxf, &integ); assert_eq!(out.center, [1.0, 2.0, 3.0, 0.0]); }

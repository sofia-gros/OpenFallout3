use crate::reatk_b1_5a0000a::mod_a_005bd410::Point3;
use crate::reatk_b1_5a0000a::mod_d_005bf8e0::*;

fn p(x: f32, y: f32) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

#[test]
fn bf8e0_single_cell() {
    let seams = GridSeams {
        dim: 4, cell_w: 10.0, cell_h: 10.0, bounds_min: p(0.0, 0.0),
        corner: Box::new(|x, y| p(x as f32 * 10.0, y as f32 * 10.0)),
        height_probe: Box::new(|_, _| false),
        segments_intersect: Box::new(|_, _, _, _| false),
    };
    let verts = vec![p(1.0, 1.0), p(2.0, 1.0), p(1.0, 2.0)];
    let mut added = Vec::new();
    let mut ev = Vec::new();
    build_triangle_grid(&[[0, 1, 2]], &verts, &seams, &mut added, &mut ev);
    assert_eq!(added, vec![(0, 0, 0)]);
}

#[test]
fn bf8e0_empty() {
    let seams = GridSeams {
        dim: 4, cell_w: 10.0, cell_h: 10.0, bounds_min: p(0.0, 0.0),
        corner: Box::new(|x, y| p(x as f32, y as f32)),
        height_probe: Box::new(|_, _| false),
        segments_intersect: Box::new(|_, _, _, _| false),
    };
    let mut added = Vec::new();
    let mut ev = Vec::new();
    build_triangle_grid(&[], &[], &seams, &mut added, &mut ev);
    assert!(added.is_empty());
    assert_eq!(ev, vec!["reset_grid".to_string()]);
}

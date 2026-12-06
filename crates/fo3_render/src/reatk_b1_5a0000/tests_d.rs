//! Tests for module group D. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_d_005b5110::*;


fn pt(x: f32, y: f32, z: f32) -> ClipPoint { ClipPoint { x, y, z } }

#[test]
fn clip_all_outside_returns_zero() {
    // plane normal +x, constant 10: points at x=0 have distance -10 -> side 2
    let plane = ClipPlane { normal: pt(1.0, 0.0, 0.0), constant: 10.0 };
    let out = clip_polygon_to_plane(&plane, &[0, 1], &[pt(0.0, 0.0, 0.0), pt(1.0, 0.0, 0.0)], &[pt(0.0, 0.0, 0.0); 2]);
    assert_eq!(out.indices.len(), 0);
}

#[test]
fn clip_all_inside_passes_through() {
    let plane = ClipPlane { normal: pt(1.0, 0.0, 0.0), constant: -10.0 };
    let pos = [pt(0.0, 0.0, 0.0), pt(1.0, 0.0, 0.0), pt(2.0, 0.0, 0.0)];
    let out = clip_polygon_to_plane(&plane, &[5, 6, 7], &pos, &pos);
    assert_eq!(out.indices, vec![5, 6, 7]);
    assert_eq!(out.positions, pos.to_vec());
}

#[test]
fn clip_crossing_edge() {
    // plane x >= 1 kept (normal +x, constant 1). Polygon: (0,0,0) outside,
    // (2,0,0) inside, (2,2,0) inside.
    // current0 outside, previous(=2) inside -> entering intersection at
    // start=(2,2,0), end=(0,0,0): fraction = (dot(n,start) - 1) / dot(n, start-end)
    // = (2-1)/(2-0) = 0.5 -> pos = start*0.5 + end*0.5 = (1,1,0), index -1.
    // current1 inside, previous outside -> exiting intersection at
    // start=(2,0,0), end=(0,0,0): fraction = (2-1)/2 = 0.5 -> (1,0,0), then vertex 1.
    // current2 inside -> vertex 2.
    let plane = ClipPlane { normal: pt(1.0, 0.0, 0.0), constant: 1.0 };
    let pos = [pt(0.0, 0.0, 0.0), pt(2.0, 0.0, 0.0), pt(2.0, 2.0, 0.0)];
    let attr = [pt(0.0, 0.0, 0.0), pt(10.0, 0.0, 0.0), pt(20.0, 0.0, 0.0)];
    let out = clip_polygon_to_plane(&plane, &[0, 1, 2], &pos, &attr);
    assert_eq!(out.indices, vec![-1, -1, 1, 2]);
    assert_eq!(out.positions[0], pt(1.0, 1.0, 0.0));
    assert_eq!(out.positions[1], pt(1.0, 0.0, 0.0));
    // entering attr: endAttr*(1-f) + startAttr*f with start=attr[2]=20, end=attr[0]=0
    // -> 0*0.5 + 20*0.5 = 10
    assert_eq!(out.attributes[0], pt(10.0, 0.0, 0.0));
    // exiting attr: start=attr[1]=10, end=attr[0]=0 -> 0*0.5 + 10*0.5 = 5
    assert_eq!(out.attributes[1], pt(5.0, 0.0, 0.0));
}

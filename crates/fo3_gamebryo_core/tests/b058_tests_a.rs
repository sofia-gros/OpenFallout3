use fo3_gamebryo_core::b058_point3_interp::*;
use fo3_gamebryo_core::b058_point3_extra::*;

#[test]
fn accessors_return_zero_without_data() {
    assert_eq!(data_field_at_08(None), 0);
    assert_eq!(data_byte_at_14(None), 0);
    let d = PosDataFields { field_at_08: 11, field_at_0c: 22, field_at_10: 33, byte_at_14: 44 };
    assert_eq!(data_field_at_08(Some(&d)), 11);
    assert_eq!(data_field_at_0c(Some(&d)), 22);
    assert_eq!(data_field_at_10(Some(&d)), 33);
    assert_eq!(data_byte_at_14(Some(&d)), 44);
}

#[test]
fn pose_differs_rules() {
    assert!(!pose_differs_from_invalid(true, [1.0, 2.0, 3.0]));
    assert!(pose_differs_from_invalid(false, [1.0, 2.0, 3.0]));
    assert!(!pose_differs_from_invalid(false, INVALID_POINT));
}

#[test]
fn collapse_zero_keys_resets() {
    let mut it = Point3Interpolator {
        value: [5.0, 6.0, 7.0],
        pos_data: Some(PosData::default()),
        ..Default::default()
    };
    it.collapse_constant_pos_data();
    assert!(it.pos_data.is_none());
    assert_eq!(it.value, [-f32::MAX, -f32::MAX, -f32::MAX]);
}

#[test]
fn collapse_all_equal_linear() {
    let key = PosKey { time: 0.0, pos: [1.0, 2.0, 3.0] };
    let mut it = Point3Interpolator {
        pos_data: Some(PosData { keys: vec![key, key, key], kind: KeyKind::Linear, ..Default::default() }),
        ..Default::default()
    };
    it.collapse_constant_pos_data();
    assert!(it.pos_data.is_none());
    assert_eq!(it.value, [1.0, 2.0, 3.0]);
}

#[test]
fn collapse_nonlinear_keeps_data() {
    let key = PosKey { time: 0.0, pos: [1.0, 2.0, 3.0] };
    let mut it = Point3Interpolator {
        pos_data: Some(PosData { keys: vec![key, key], kind: KeyKind::Bezier, ..Default::default() }),
        ..Default::default()
    };
    it.collapse_constant_pos_data();
    assert!(it.pos_data.is_some());
}

#[test]
fn update_same_time_and_sampling() {
    let mut it = Point3Interpolator { value: [9.0, 9.0, 9.0], last_time: 2.0, ..Default::default() };
    let seam = |_: f32, _: &PosData, _: &mut u32| [0.0, 0.0, 0.0];
    assert_eq!(it.update(2.0, &seam), Some([9.0, 9.0, 9.0]));
    let mut it2 = Point3Interpolator::default();
    assert_eq!(it2.update(1.0, &seam), None);
}

#[test]
fn holder_assign_releases() {
    let shared = new_shared_ref(1);
    let mut h = ValueHolder { value: [0, 0, 0], held: Some(shared.clone()) };
    h.assign([7, 8, 9]);
    assert_eq!(h.value, [7, 8, 9]);
    assert!(h.held.is_none());
    assert!(shared.borrow().deleted);
}

#[test]
fn str_list_grows() {
    let mut l = StrList { cap: 1, count: 0, grow_by: 2, ..Default::default() };
    l.append(10);
    l.append(20);
    assert_eq!(l.items, vec![10, 20]);
    assert_eq!(l.grow_calls, vec![3]);
}
use fo3_gamebryo_core::b058_mesh_update::*;
use fo3_gamebryo_core::b058_mesh_update2::*;

#[test]
fn pop_back_empty_and_value() {
    let mut a = RefArray::default();
    assert!(a.pop_back().is_none());
    let m = new_mesh(7);
    a.entries.push(Some(m.clone()));
    a.size = 1;
    a.count = 1;
    let out = a.pop_back().unwrap();
    assert_eq!(out.borrow().id, 7);
    assert_eq!(a.size, 0);
    assert_eq!(a.count, 0);
    assert!(a.entries[0].is_none());
}

#[test]
fn pop_back_null_keeps_count() {
    let mut a = RefArray::default();
    a.entries.push(None);
    a.size = 1;
    a.count = 3;
    assert!(a.pop_back().is_none());
    assert_eq!(a.count, 3);
}

#[test]
fn particle_update_scale_is_abs() {
    let m = new_mesh(1);
    let data = MeshParticleData {
        vertices: vec![[1.0, 2.0, 3.0]],
        radii: vec![-2.0],
        sizes: vec![3.0],
        infos: vec![ParticleInfo { x_value: 0.5 }],
        active_vertices: 1,
        ..Default::default()
    };
    let mut meshes = vec![Some(m.clone())];
    update_meshes_from_particles(&data, &mut meshes);
    let mm = m.borrow();
    assert_eq!(mm.translate, [1.0, 2.0, 3.0]);
    assert_eq!(mm.scale, 6.0);
    assert_eq!(mm.downward_updates, vec![(0.5, true)]);
}

#[test]
fn axis_angle_identity() {
    let r = axis_angle_rotation(0.0, 0.0, 0.0, 1.0);
    assert_eq!(r, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn set_mesh_at_out_of_range() {
    let mut mo = MeshUpdateModifier::default();
    let old = mo.set_mesh_at(2, Some(new_mesh(9)));
    assert!(old.is_none());
    assert_eq!(mo.scene_objects.len(), 3);
}

#[test]
fn write_mesh_update_counts() {
    let mut mo = MeshUpdateModifier::default();
    mo.meshes = vec![Some(new_mesh(4)), None];
    let mut sink = BinarySink::default();
    let mut reg = Vec::new();
    write_mesh_update(&mo, &mut || {}, &mut sink, &mut reg);
    assert_eq!(sink.offset, 4);
    assert_eq!(sink.bytes, vec![2, 0, 0, 0]);
    assert_eq!(reg, vec![4]);
}

#[test]
fn destroy_flagged_sizes() {
    assert_eq!(destroy_if_flagged(1, &mut || {}, &mut || {}), (true, 0x28));
    assert_eq!(destroy_if_flagged(0, &mut || {}, &mut || {}), (false, 0));
}

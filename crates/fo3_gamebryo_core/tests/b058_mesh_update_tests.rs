//! b058 メッシュ更新モディファイア下書きの検証テスト（VV-22 で配置・修正）。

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
fn get_mesh_handle_guards() {
    // 範囲外は空。
    let mut pools: Vec<Option<RefArray>> = Vec::new();
    assert!(get_mesh_handle(&mut pools, 0).is_none());
    // スロット自体が無い場合は空。
    pools.push(None);
    assert!(get_mesh_handle(&mut pools, 0).is_none());
    // プールがあれば末尾取り出し。
    let m = new_mesh(11);
    let mut pool = RefArray::default();
    pool.entries.push(Some(m));
    pool.size = 1;
    pool.count = 1;
    pools[0] = Some(pool);
    let out = get_mesh_handle(&mut pools, 0).unwrap();
    assert_eq!(out.borrow().id, 11);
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
fn write_mesh_update_registers_all_slots() {
    // 正典トレース: 登録は全スロット（空を含む）へ無条件に行われる。
    let mut mo = MeshUpdateModifier::default();
    mo.meshes = vec![Some(new_mesh(4)), None];
    let mut sink = BinarySink::default();
    let mut reg = Vec::new();
    write_mesh_update(&mo, &mut || {}, &mut sink, &mut reg);
    assert_eq!(sink.offset, 4);
    assert_eq!(sink.bytes, vec![2, 0, 0, 0]);
    assert_eq!(reg, vec![Some(4), None]);
}

#[test]
fn attach_mesh_target_set_after_attach() {
    // 正典トレース順: フラグ→開始→受け皿へ取り付け→ターゲット設定→解放判定。
    let src = new_mesh(5);
    let mut target_seen_at_attach = Some(usize::MAX);
    let mut sink = |_: u16, mesh: &std::rc::Rc<std::cell::RefCell<MeshObj>>| {
        target_seen_at_attach = mesh.borrow().target_offset;
    };
    attach_mesh(
        &[0],
        1,
        &[Some(src.clone())],
        None,
        &|s| s.clone(),
        &mut sink,
        0x100,
        &mut |_| 1,
        0,
    );
    // 取り付け時点ではターゲット未設定、終了後は base + 0x9c。
    assert_eq!(target_seen_at_attach, None);
    assert_eq!(src.borrow().target_offset, Some(0x100 + 0x9c));
    assert_eq!(src.borrow().flags & 1, 1);
    assert_eq!(src.borrow().start_calls, 1);
}

#[test]
fn destroy_flagged_sizes() {
    assert_eq!(destroy_if_flagged(1, &mut || {}, &mut || {}), (true, 0x28));
    assert_eq!(destroy_if_flagged(0, &mut || {}, &mut || {}), (false, 0));
}

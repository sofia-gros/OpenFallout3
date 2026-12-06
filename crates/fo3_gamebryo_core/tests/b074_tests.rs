//! 期待値は台帳トレース由来の独立リテラル。
use fo3_gamebryo_core::b074_mopp::*;
use fo3_gamebryo_core::b074_staging_a::*;
use fo3_gamebryo_core::b074_staging_b::*;
use fo3_gamebryo_core::b074_staging_c::*;

#[test]
fn vec3_add_sub_scale() {
    let mut v = Vec3Fields { m_00: 1.0, m_04: 2.0, m_08: 3.0 };
    v.add_other(&Vec3Fields { m_00: 10.0, m_04: 20.0, m_08: 30.0 });
    assert_eq!(v, Vec3Fields { m_00: 11.0, m_04: 22.0, m_08: 33.0 });
    v.subtract_array(&[1.0, 2.0, 3.0]);
    assert_eq!(v, Vec3Fields { m_00: 10.0, m_04: 20.0, m_08: 30.0 });
    v.scale_in_place(0.5);
    assert_eq!(v, Vec3Fields { m_00: 5.0, m_04: 10.0, m_08: 15.0 });
}

#[test]
fn capacity_defaults() {
    let o = CapacityObjectModel::default();
    assert_eq!(o.m_14.to_bits(), 0x8000_0000);
    assert_eq!(o.m_08, 2);
    assert_eq!(o.m_00, 0.0);
    assert!(o.tail.iter().all(|v| *v == 0.0));
}

#[test]
fn float8_and_five_ints() {
    let f = Float8::from_source(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    assert_eq!(f.values, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    assert_eq!(FiveInts::new_zeroed().values, [0; 5]);
}

#[test]
fn bitmask_set_and_clear() {
    let mut m = BitMaskFlags { flag_byte: 0, table: [0; 32] };
    m.set_bit_mask_flags(0, 0);
    assert_eq!(m.flag_byte, 1);
    let mut m2 = BitMaskFlags { flag_byte: 9, table: [0; 32] };
    m2.set_bit_mask_flags(0b101, 0b010);
    assert_eq!(m2.table[0], 0b010);
    assert_eq!(m2.table[1], 0b101);
    assert_eq!(m2.table[2], 0b010);
    m2.clear_flags(0b101, 0b010);
    assert_eq!(m2.table[0], 0);
    assert_eq!(m2.table[1], 0);
    let mut m3 = BitMaskFlags { flag_byte: 7, table: [1; 32] };
    m3.clear_flags(0, 0);
    assert_eq!(m3.flag_byte, 0);
}

#[test]
fn pack_and_scatter_and_clear_bytes() {
    let mut cell = PackCell { b0: 0x12, cell: 0 };
    let shifted = pack_cell(&mut cell, 0x34);
    assert_eq!(shifted, 0x3400);
    assert_eq!(cell.cell, 0x3412);
    let mut word = 0xdead_beefu32;
    store_byte_into_word(&mut word, 0x42);
    assert_eq!(word, 0xdead_be42);
    let mut entries = [0x0300u32, 0x0105];
    let mut base = [0u8, 0xaa, 0, 0xbb];
    clear_referenced_bytes(&mut entries, &mut base);
    assert_eq!(entries, [0x03bb, 0x01aa]);
    assert_eq!(base, [0, 0, 0, 0]);
    let mut dst = [0u8; 4];
    scatter_bytes(&[0x0207, 0x0009], &mut dst);
    assert_eq!(dst, [9, 0, 7, 0]);
}

#[test]
fn bitlinks_and_stats() {
    let mut links = BitLinks { links: vec![0; 4] };
    links.set_link(1, 3);
    assert_eq!(links.links[1], 0b1000);
    assert_eq!(links.links[3], 0b0010);
    let layout = StatsLayout { base: 10, sizes: vec![3, 5, 7], indices: vec![2, 0] };
    let mut stats = StatsAccumulator::default();
    accumulate_stats(&layout, &mut stats);
    assert_eq!(stats.total, 20);
    assert_eq!(stats.array_length, 12);
    assert_eq!(stats.max_control_point, 7);
    assert!((stats.average - 20.0 / 12.0).abs() < 1e-6);
}

#[test]
fn copied_object_vtable_history() {
    let src = SourceDataModel { content_count: 4, head_node: 77, second_integer: -3, rest: [1, 2, 3, 4, 5] };
    let o = CopiedObjectModel::from_source(&src);
    assert_eq!(o.vtable_history, vec![0x010c_b76c, 0x010c_b780, 0x010e_83b4]);
    assert_eq!(o.flags, 1);
    assert_eq!(o.content_count, 4);
    assert_eq!(o.head_node, 77);
    assert_eq!(o.rest, [1, 2, 3, 4, 5]);
}

#[test]
fn world_flag() {
    let mut image = vec![0u8; 512];
    image[0x7c..0x80].copy_from_slice(&128i32.to_le_bytes());
    image[128 + 0x20..128 + 0x24].copy_from_slice(&2i32.to_le_bytes());
    assert_eq!(world_flag_value(&image, 0), 256);
    image[128 + 0x20..128 + 0x24].copy_from_slice(&3i32.to_le_bytes());
    assert_eq!(world_flag_value(&image, 0), 0);
}

#[test]
fn physics_defaults() {
    let rt = RuntimeDefaults { setting_132: 11.0, setting_255: 22.0, global_arg1: 33.0 };
    let o = PhysicsDefaults::initialize(&rt);
    assert_eq!(o.m_08, 1000.0);
    assert_eq!(o.m_0c, 11.0);
    assert_eq!(o.flag_at_06, 1);
    assert_eq!(o.m_10, 22.0);
    assert_eq!(o.m_14, 33.0);
    assert_eq!(o.m_1c, 1.0);
    assert_eq!(o.m_18, 1.0);
    assert_eq!(o.m_2c, 2000.0);
}

#[test]
fn collect_connected() {
    let src = vec![ChainElem { link14: 10, link18: 20 }, ChainElem { link14: 30, link18: 40 }, ChainElem { link14: 20, link18: 50 }];
    let mut nodes = ChainArrayModel { data: vec![], cap_flags: 0 };
    let mut edges = ChainArrayModel { data: vec![], cap_flags: 0 };
    let mut grow = |arr: &mut ChainArrayModel, by: i32| {
        arr.cap_flags = (arr.cap_flags & 0x3fff_ffff) + by as u32;
    };
    collect_connected_nodes_and_edges(&src, 20, &mut nodes, &mut edges, &mut grow);
    assert_eq!(nodes.data, vec![10, 50]);
    assert_eq!(edges.data, vec![0, 2]);
}

#[test]
fn ray_and_sphere_prepare() {
    struct Seam;
    impl RayCastSeam for Seam {
        fn execute(&mut self, info: &PrimitiveInfoModel, _code: u32, _z: bool) { assert_eq!(info.element_index, 16); }
    }
    let seg = RaySegmentModel { to: [1.0, 2.0, 3.0, 4.0], code: 9 };
    let p = prepare_ray_query(&mut Seam, &seg, &[3.0, 5.0, 7.0, 8.0], 12, 13, 2.0);
    assert_eq!(p.inv_length, 0.25);
    assert_eq!(p.scale, [0.5; 4]);
    assert_eq!(p.raycast_vector, [4.0, 6.0, 8.0, 16.0]);
    struct SSeam;
    impl SphereQuerySeam for SSeam {
        fn execute(&mut self, shift: i32, _d: usize, _l: [f32; 4], _h: [f32; 4]) { assert_eq!(shift, 16); }
    }
    let code = QueryCodeModel { offset: [1.0, 1.0, 1.0, 2.0], data: 5 };
    let sp = prepare_sphere_query(&mut SSeam, &code, &[3.0, 4.0, 5.0, 6.0], 0, 0, 4.0);
    assert_eq!(sp.inverse_scale, 0.5);
    assert_eq!(sp.sphere, [4.0, 6.0, 8.0, 12.0]);
    assert_eq!(sp.bounds_high, [2.0; 4]);
    assert_eq!(sp.bounds_low, [0.0; 4]);
}

#[test]
fn constraint_other_reports_two() {
    struct Seam { msgs: Vec<String> }
    impl PoweredConstraintSeam for Seam {
        fn build_hinge(&mut self, _e: bool) {}
        fn build_ragdoll(&mut self, _e: bool) {}
        fn report(&mut self, _l: i32, tag: u32, message: &str, _f: &str, line: i32) {
            assert_eq!(tag, 0xabba_1b34);
            self.msgs.push(format!("{}:{}", line, message));
        }
    }
    let mut seam = Seam { msgs: vec![] };
    let r = create_powered_constraint(&mut seam, ConstraintKind::Other, "foo", 3, true);
    assert!(r.is_none());
    assert_eq!(seam.msgs.len(), 2);
    assert!(seam.msgs[0].starts_with("87:Cannot convert constraint \"foo\""));
    assert!(seam.msgs[1].starts_with("88:Only limited hinges"));
}

#[test]
fn add_actor_flow() {
    struct Seam { registered: Vec<usize> }
    impl ActorListenerSeam for Seam {
        fn listener_index(&self, actor: usize) -> i32 { if self.registered.contains(&actor) { 0 } else { -1 } }
        fn register_listener(&mut self, actor: usize) { self.registered.push(actor); }
        fn unregister_listener(&mut self, actor: usize) { self.registered.retain(|a| *a != actor); }
    }
    let mut seam = Seam { registered: vec![] };
    let mut shape = EntityShapeModel::default();
    assert!(!shape.add_actor(&mut seam, None));
    assert!(shape.add_actor(&mut seam, Some(7)));
    assert!(!shape.add_actor(&mut seam, Some(7)));
    assert_eq!(seam.registered, vec![7]);
}

#[test]
fn find_node() {
    let root = NamedNode { name: Some("Root".into()), children: vec![NamedNode { name: Some("Child".into()), children: vec![] }] };
    assert!(find_node_by_name(Some(&root), Some("root")).is_some());
    assert_eq!(find_node_by_name(Some(&root), Some("child")).unwrap().name.as_deref(), Some("Child"));
    assert!(find_node_by_name(None, Some("x")).is_none());
    assert!(find_node_by_name(Some(&root), None).is_none());
}

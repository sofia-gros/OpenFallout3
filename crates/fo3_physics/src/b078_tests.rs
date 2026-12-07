//! B078 下書きのテスト。期待値は台帳トレース由来の独立リテラル。

use crate::b078_agents::*;
use crate::b078_core::*;
use crate::b078_shapes::*;

#[test]
fn zero_one_record_values() {
    let r = new_zero_one_record();
    assert_eq!(r.zero, 0);
    assert_eq!(r.one, 1);
    assert_eq!(r.first_vec, [0.0; 4]);
}

#[test]
fn scale_two_uses_own_factors() {
    let mut a = ScalableTarget { scale_value: 4.0, inner_received: Vec::new() };
    let mut b = ScalableTarget { scale_value: 9.0, inner_received: Vec::new() };
    scale_two_targets([0.5, 2.0], &mut a, &mut b);
    assert_eq!(a.scale_value, 2.0);
    assert_eq!(b.scale_value, 18.0);
    assert_eq!(a.inner_received, vec![0.5]);
    assert_eq!(b.inner_received, vec![2.0]);
}

#[test]
fn blend_state_store_and_blend() {
    let mut state = BlendState::new();
    state.store_sources(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], &[9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
    assert_eq!(state.values[0], 1.0);
    assert_eq!(state.values[15], 16.0);
    let mut first = [0.0; 8];
    let mut second = [0.0; 8];
    state.blend_with_state(0.25, &mut first, &mut second);
    // d = 0*0.25 + o*0.75
    assert_eq!(first[0], 0.75);
    assert_eq!(first[7], 6.0);
    assert_eq!(second[0], 6.75);
    assert_eq!(second[7], 12.0);
}

#[test]
fn gather_vertices_tags() {
    let mut data = Vec::new();
    for v in [10.0f32, 11.0, 12.0, 13.0, 20.0, 21.0, 22.0, 23.0] {
        data.extend_from_slice(&v.to_le_bytes());
    }
    // idx はバイトオフセット: 0 と 16
    let out = gather_vertices(&data, &[0, 16], 2);
    assert_eq!(out[0].xyz, [10.0, 11.0, 12.0]);
    assert_eq!(out[0].tag_bits, 0x3f00_0000);
    assert_eq!(out[1].xyz, [20.0, 21.0, 22.0]);
    assert_eq!(out[1].tag_bits, 16 | 0x3f00_0000);
}

#[test]
fn midpoint_and_copies() {
    assert_eq!(midpoint_of_sum([1.0, 3.0, 5.0, 7.0], [3.0, 5.0, 7.0, 9.0]), [2.0, 4.0, 6.0, 8.0]);
    assert_eq!(copy_vec4_out([1.0, 2.0, 3.0, 4.0]), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(copy_vec8_out([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0])[7], 8.0);
}

#[test]
fn sort_entries_orders() {
    #[derive(Clone, Copy)]
    struct E { obj: SortObject }
    let mut entries = [
        E { obj: SortObject { priority: 1, position: [3.0, 0.0, 0.0] } },
        E { obj: SortObject { priority: 2, position: [1.0, 0.0, 0.0] } },
        E { obj: SortObject { priority: 1, position: [1.0, 0.0, 0.0] } },
    ];
    sort_entries(&mut entries, &|e: &E| e.obj);
    // トレース通りの手計算: (0,2) で交換、(1,2) で交換した結果
    let priorities: Vec<i32> = entries.iter().map(|e| e.obj.priority).collect();
    assert_eq!(priorities, vec![1, 1, 2]);
    assert_eq!(entries[0].obj.position[0], 1.0);
    assert_eq!(entries[1].obj.position[0], 3.0);
    assert_eq!(entries[2].obj.position[0], 1.0);
}

#[test]
fn terrain_both_triangles() {
    let heights = |x: i32, y: i32| -> f32 { (x * 10 + y) as f32 };
    let get = heights;
    let s = sample_terrain_cell(0, 0, 0.25, 0.25, &mut |x, y| get(x, y));
    assert_eq!(s.flag, 0);
    assert_eq!(s.height, 0.0 + 1.0 * 0.25 + 10.0 * 0.25);
    assert_eq!(s.normal, [-10.0, 1.0, -1.0, 1.0]);
    let s2 = sample_terrain_cell(0, 0, 0.75, 0.75, &mut |x, y| get(x, y));
    assert_eq!(s2.flag, 1);
    assert_eq!(s2.height, 10.0 + 1.0 * 0.75 + 10.0 * (0.75 - 1.0));
}

#[test]
fn metric_value() {
    // t*t*second_len + first_len = 4*(4+0+0) + (1+4+9) = 16+14=30
    assert_eq!(metric_t_squared([1.0, 2.0, 3.0, 99.0], [2.0, 0.0, 0.0, 99.0], 2.0), 30.0);
}

#[test]
fn counting_sort() {
    // counts [2,1]: offs [0,2]; keys [1,0,0] -> out [1,2,0]
    assert_eq!(counting_sort_indices(&[1, 0, 0], &[2, 1]), vec![1, 2, 0]);
    assert_eq!(counting_sort_indices(&[0], &[]), vec![0]);
}

#[test]
fn value_block_copy_skips_gaps() {
    let mut src = ValueBlock::new();
    src.floats = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    src.alpha = 11;
    src.beta = 12;
    src.gap_a = 99;
    src.gamma = 13;
    src.mid_float = 3.5;
    src.tail_floats = [9.0, 10.0];
    src.coefficients = [1; 12];
    let mut dst = ValueBlock::new();
    dst.copy_from_block(&src);
    assert_eq!(dst.alpha, 11);
    assert_eq!(dst.gamma, 13);
    assert_eq!(dst.gap_a, 0);
    assert_eq!(dst.mid_float, 3.5);
    assert_eq!(dst.tail_floats, [9.0, 10.0]);
    assert_eq!(dst.coefficients, [1; 12]);
}

#[test]
fn block_holder_build() {
    let mut block = ValueBlock::new();
    block.mid_float = 2.5;
    block.tail_floats = [4.0, 5.0];
    let extra = vec![7u8; 0x1008];
    let rec = PackedRecordView { head: 42, block: &block, extra: Some(&extra) };
    let h = build_block_holder(&rec);
    assert_eq!(h.head, 42);
    assert_eq!(h.buffer.len(), 0x1008);
    // 事前の最大値・0 書込みはコピーで上書きされ、最終値はレコード側の値。
    assert_eq!(h.block.mid_float, 2.5);
    assert_eq!(h.block.tail_floats, [4.0, 5.0]);
    let rec2 = PackedRecordView { head: 1, block: &block, extra: None };
    assert!(build_block_holder(&rec2).buffer.is_empty());
}

#[test]
fn flagged_output_paths() {
    let mut out = resolve_flagged_output(0x00, [5.0, 6.0, 7.0, 8.0], &mut |_| panic!("呼ばれない"));
    assert_eq!(out, [5.0, 6.0, 7.0, -1.70141001e38]);
    out = resolve_flagged_output(0x20, [0.0; 4], &mut |o: &mut Vec4| *o = [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn two_point_shape_overwrites_w() {
    let s = init_two_point_shape([1.0, 2.0, 3.0, 99.0], [4.0, 5.0, 6.0, 88.0], 7.5);
    assert_eq!(s.refs, 1);
    assert_eq!(s.kind, 6);
    assert_eq!(s.first[3], 7.5);
    assert_eq!(s.second[3], 7.5);
    assert_eq!(s.radius, 7.5);
}

#[test]
fn multi_sphere_and_callback() {
    let s = new_multi_sphere(&[[1.0, 0.0, 0.0, 0.5], [2.0, 0.0, 0.0, 0.25]], 2);
    assert_eq!(s.kind, 0x14);
    assert_eq!(s.count, 2);
    assert_eq!(s.spheres[1][0], 2.0);
    let mut arg = RefCountedArg { flag: 3, refs: 10 };
    let mut base = 0;
    let rec = init_callback_record(&mut arg, 2.5, &mut |v| base = v);
    assert_eq!(base, 8);
    assert_eq!(rec.value, 2.5);
    assert_eq!(arg.refs, 11);
    let mut arg2 = RefCountedArg { flag: 0, refs: 10 };
    let _ = init_callback_record(&mut arg2, 0.0, &mut |_| {});
    assert_eq!(arg2.refs, 10);
}

#[test]
fn destroy_orders() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut holder = GuardedHolder { table: 0, has_ref: true, owns_buffer: false };
    {
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        let mut seams = DestroySeams {
            cleanup: &mut move || l1.borrow_mut().push("cleanup"),
            remove_reference: &mut move || l2.borrow_mut().push("ref"),
            free_buffer: &mut || {},
            free_items: &mut || {},
            free_self: &mut |_, _| {},
        };
        destroy_guarded_holder(&mut holder, &mut seams);
    }
    assert_eq!(*log.borrow(), vec!["cleanup", "ref"]);
    assert_eq!(holder.table, 2);
    let mut freed: Vec<(u16, i32)> = Vec::new();
    let mut ah = ArrayHolder { table: 0, mem_size_and_flags: 64 };
    {
        let mut seams = DestroySeams {
            cleanup: &mut || {},
            remove_reference: &mut || {},
            free_buffer: &mut || {},
            free_items: &mut || {},
            free_self: &mut |sz, tag| freed.push((sz, tag)),
        };
        destroy_array_holder(&mut ah, 1, &mut seams);
    }
    assert_eq!(freed, vec![(64, 0x3d)]);
}

#[test]
fn handle_pair_and_reset_and_node() {
    let mut released = Vec::new();
    let mut pair = HandlePair { first: 5, second: 6, spare: 7 };
    release_handle_pair(&mut pair, &mut |v| released.push(v));
    assert_eq!(released, vec![5, 6]);
    assert_eq!(pair, HandlePair { first: 0, second: 0, spare: 0 });
    let mut pair2 = HandlePair { first: 0, second: 6, spare: 7 };
    release_handle_pair(&mut pair2, &mut |v| released.push(v));
    assert_eq!(released.len(), 2);
    assert_eq!(pair2.spare, 0);
    let mut rec = ResettableRecord { short_value: 9, value_b: 9, value_a: 9, value_c: 9 };
    reset_record(&mut rec);
    assert_eq!(rec, ResettableRecord { short_value: 0, value_b: 0, value_a: 1, value_c: 0 });
    let mut calls = 0;
    invoke_typed_node(Some(10), &mut || calls += 1);
    invoke_typed_node(Some(8), &mut || calls += 1);
    invoke_typed_node(Some(3), &mut || calls += 1);
    invoke_typed_node(None, &mut || calls += 1);
    assert_eq!(calls, 2);
}

#[test]
fn registrations_sequences() {
    let mut calls: Vec<(AgentFunctionSet, i32, i32)> = Vec::new();
    register_agents_set_a(&mut |f, a, b| calls.push((f, a, b)));
    assert_eq!(calls.len(), 3);
    assert_eq!((calls[0].1, calls[0].2, calls[0].0.flipped), (11, 1, true));
    assert_eq!((calls[1].1, calls[1].2, calls[1].0.flipped), (1, 11, false));
    assert_eq!((calls[2].1, calls[2].2), (11, 11));
    assert_ne!(calls[0].0.create, calls[2].0.create);
    let mut cc: Vec<(ConversionEntry, i32, i32)> = Vec::new();
    register_conversions_set_b(&mut |e, a, b| cc.push((e, a, b)));
    assert_eq!((cc[0].1, cc[0].2, cc[0].0.enabled), (24, 25, true));
    assert_eq!((cc[1].1, cc[1].2, cc[1].0.enabled), (25, 24, false));
}

#[test]
fn factories_decisions() {
    assert_eq!(choose_by_priority(1, 2), PriorityFactoryResult::Base);
    assert_eq!(choose_by_priority(2, 2), PriorityFactoryResult::Derived);
    assert_eq!(choose_by_float_value(0.5, 1.5), FloatFactoryResult::Base);
    assert_eq!(choose_by_float_value(1.5, 0.5), FloatFactoryResult::Derived);
    let mut got = Vec::new();
    create_derived_swapped([1, 2, 3, 4], &mut |a, b, c, d| got = vec![a, b, c, d]);
    assert_eq!(got, vec![2, 1, 3, 4]);
    let mut seen: Vec<u32> = Vec::new();
    let ret = process_child_hit_list(&[true, false, true], &mut |h| seen = h.to_vec());
    assert_eq!(seen, vec![0, 2, 0xffff_ffff]);
    assert_eq!(ret, 0x10);
}

#[test]
fn classified_factories() {
    // その1: a4=0 は分類を呼ばず既定
    let r = create_classified_a(1, 2, 3, 0, &mut |_, _, _| panic!("呼ばれない"));
    assert_eq!(r, ClassifiedCreate::Der38Default([2, 1, 3, 0]));
    assert_eq!(create_classified_a(1, 2, 3, 9, &mut |_, _, _| 0), ClassifiedCreate::Obj90([1, 2, 3, 9]));
    assert_eq!(create_classified_a(1, 2, 3, 9, &mut |_, _, _| 1), ClassifiedCreate::Der38Swapped([2, 1, 3, 9]));
    assert_eq!(create_classified_a(1, 2, 3, 9, &mut |_, _, _| 2), ClassifiedCreate::Der80([1, 2, 9]));
    assert_eq!(create_classified_a(1, 2, 3, 9, &mut |_, _, _| 7), ClassifiedCreate::None);
    // その2: 結果2で再分類
    let mut seq = vec![2, 1].into_iter();
    let r2 = create_classified_b(1, 2, 3, 9, &mut |_, _, _| seq.next().unwrap());
    assert_eq!(r2, ClassifiedCreateNode::Obj38Swapped { args: [2, 1, 3, 9], vtable_set: true });
    assert_eq!(create_classified_b(1, 2, 3, 0, &mut |_, _, _| panic!("呼ばれない")), ClassifiedCreateNode::Obj38Default([1, 2, 3, 0]));
}

#[test]
fn counted_owner_and_small_object() {
    let mut owner = init_counted_owner(0, &mut || panic!("呼ばれない"), &mut |_| panic!("呼ばれない"));
    assert_eq!(owner.array_len, 0);
    assert!(!owner.resized);
    owner = init_counted_owner(5, &mut || 4, &mut |n| assert_eq!(n, 4));
    assert_eq!(owner.header_flags, 5);
    assert_eq!(owner.array_len, 4);
    let mut alloc_args = Vec::new();
    let obj = create_small_object(&mut |a, b| alloc_args.push((a, b)), &mut || {});
    assert_eq!(alloc_args, vec![(20, 21)]);
    assert_eq!(obj.size, 20);
    assert_eq!(obj.refs, 1);
    assert!(obj.member_initialized);
}

#[test]
fn creator_factory_gates() {
    let ok = create_from_creator(CreatorInput { kind: 2, inner: 77 }, CreatorInput { kind: 0, inner: 0 }, 5, [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(ok, Some(CreatedFromCreator { child: 77, user: 5, floats: [1.0, 2.0, 3.0, 4.0] }));
    assert_eq!(create_from_creator(CreatorInput { kind: 1, inner: 77 }, CreatorInput { kind: 0, inner: 0 }, 5, [0.0; 4]), None);
    assert_eq!(create_from_creator(CreatorInput { kind: 2, inner: 77 }, CreatorInput { kind: 3, inner: 0 }, 5, [0.0; 4]), None);
}

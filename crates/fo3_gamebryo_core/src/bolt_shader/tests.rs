use super::*;

fn owner_with(items: Vec<Option<BoltListItem>>) -> BoltListOwner {
    BoltListOwner {
        items,
        slot_calls: Vec::new(),
        call_trace: Vec::new(),
    }
}

fn item(identity: u32, type_code: u32) -> Option<BoltListItem> {
    Some(BoltListItem {
        query_result: Some(BoltQueryResult {
            identity,
            type_code,
        }),
    })
}

#[test]
fn segment_count_depends_on_level_and_caches() {
    let mut g = BoltGlobals::new();
    assert_eq!(bolt_segment_count(&mut g, 1), 75);
    assert_eq!(bolt_segment_count(&mut g, 5), 75);
    let mut g2 = BoltGlobals::new();
    assert_eq!(bolt_segment_count(&mut g2, 2), 235);
}

#[test]
fn shape_geometry_matches_quad_strip_layout() {
    let mut g = BoltGlobals::new();
    let shape = get_or_create_bolt_shape(&mut g, 1, 2).expect("shape");
    // セグメント 75 × 2 = 150 個の四角形。
    assert_eq!(shape.geometry.vertex_count, 600);
    assert_eq!(shape.geometry.triangle_count, 300);
    assert_eq!(shape.geometry.vertices.len(), 600);
    assert_eq!(shape.geometry.indices.len(), 900);
    assert_eq!(shape.geometry.vertices[0], [-1.0, -1.0, 0.0]);
    assert_eq!(shape.geometry.vertices[1], [1.0, -1.0, 0.0]);
    assert_eq!(shape.geometry.vertices[2], [1.0, 1.0, 0.0]);
    assert_eq!(shape.geometry.vertices[3], [-1.0, 1.0, 0.0]);
    assert_eq!(shape.geometry.vertices[4], [-1.0, -1.0, 0.0]);
    assert_eq!(&shape.geometry.indices[0..6], &[0, 1, 2, 3, 0, 2]);
    assert_eq!(&shape.geometry.indices[6..12], &[4, 5, 6, 7, 4, 6]);
    assert_eq!(shape.geometry.bound.radius, 2048.0);
    assert_eq!(shape.geometry.bound.center, Vec3::ZERO);
    let additional = shape.geometry.additional.as_ref().expect("additional");
    assert_eq!(additional.vertex_count, 600);
    assert_eq!(additional.stream_capacity, 1);
    assert_eq!(additional.setup.configure_arg, 1);
    assert_eq!(additional.setup.stream_size, 2400);
    assert_eq!(additional.setup.layout_args, [0, 0, 0, 1, 600, 4, 4]);
    assert_eq!(shape.properties.len(), 1);
    // 2 回目はキャッシュから同じ形状が返る。
    let again = get_or_create_bolt_shape(&mut g, 1, 2).expect("cached");
    assert_eq!(again, shape);
}

#[test]
fn spawn_attaches_clone_and_sets_up_property() {
    let mut g = BoltGlobals::new();
    let mut arena: Vec<BoltShape> = Vec::new();
    let mut children: BoltChildSlots = vec![None, Some(usize::MAX)];
    let property = spawn_bolt_shape(&mut g, 1, 1, Some(&mut children), &mut arena)
        .expect("shader property");
    assert_eq!(g.spawn_count, 1);
    assert_eq!(children[0], Some(0));
    assert_eq!(arena[0].init_calls, vec![(0, 0)]);
    assert_eq!(property.setup_targets, vec![arena[0].serial]);
    // ノードが無い場合は何も起きない。
    let none = spawn_bolt_shape(&mut g, 1, 1, None, &mut arena);
    assert!(none.is_none());
    assert_eq!(g.spawn_count, 1);
}

#[test]
fn spawn_with_non_shader_property_returns_none() {
    let mut g = BoltGlobals::new();
    let shape = get_or_create_bolt_shape(&mut g, 1, 1).expect("shape");
    let mut wrong = shape.clone();
    wrong.properties[0].type_code = 3;
    g.cached_shape = Some(wrong);
    let mut arena: Vec<BoltShape> = Vec::new();
    let mut children: BoltChildSlots = Vec::new();
    let result = spawn_bolt_shape(&mut g, 1, 1, Some(&mut children), &mut arena);
    assert!(result.is_none());
    assert_eq!(g.spawn_count, 0);
    assert_eq!(children.len(), 1);
}

#[test]
fn release_scans_matches_and_frees_cache_at_zero() {
    let mut g = BoltGlobals::new();
    let _ = get_or_create_bolt_shape(&mut g, 1, 1).expect("shape");
    g.live_count = 2;
    let wanted = BoltQueryResult {
        identity: 7,
        type_code: SHADER_TYPE_CODE,
    };
    let mut owner = owner_with(vec![
        None,
        item(7, SHADER_TYPE_CODE),
        item(8, SHADER_TYPE_CODE),
        item(7, 3),
        Some(BoltListItem { query_result: None }),
    ]);
    release_matching_bolts(&mut g, Some(&mut owner), Some(&wanted));
    assert_eq!(owner.slot_calls, vec![1]);
    assert_eq!(g.live_count, 1);
    assert!(g.cached_shape.is_some());
    release_matching_bolts(&mut g, Some(&mut owner), Some(&wanted));
    assert_eq!(owner.slot_calls, vec![1, 1]);
    assert_eq!(g.live_count, 0);
    assert!(g.cached_shape.is_none());
    // 所有者が無い場合はカウンタも変わらない。
    g.live_count = 5;
    release_matching_bolts(&mut g, None, Some(&wanted));
    assert_eq!(g.live_count, 5);
}

#[test]
fn release_records_type_query_per_item_in_scan_order() {
    let mut g = BoltGlobals::new();
    g.live_count = 3;
    let wanted = BoltQueryResult {
        identity: 7,
        type_code: SHADER_TYPE_CODE,
    };
    let mut owner = owner_with(vec![
        None,
        item(7, SHADER_TYPE_CODE),
        item(8, SHADER_TYPE_CODE),
        item(7, 3),
        Some(BoltListItem { query_result: None }),
    ]);
    release_matching_bolts(&mut g, Some(&mut owner), Some(&wanted));
    // 項目が存在する添字でのみ種別問い合わせ（引数 3）が発生し、
    // 一致した項目では問い合わせの直後にスロット呼び出しが続く。
    assert_eq!(
        owner.call_trace,
        vec![
            BoltReleaseCall::TypeQuery { index: 1, key: 3 },
            BoltReleaseCall::SlotCallback { index: 1 },
            BoltReleaseCall::TypeQuery { index: 2, key: 3 },
            BoltReleaseCall::TypeQuery { index: 3, key: 3 },
            BoltReleaseCall::TypeQuery { index: 4, key: 3 },
        ]
    );
    assert_eq!(owner.slot_calls, vec![1]);
    assert_eq!(g.live_count, 2);
}

use crate::measured_g::*;
use fo3_gamebryo_core::measured_d::Vec3;

// ---- 00574540 ----
fn hit_base() -> Hit {
    Hit {
        has_collidable: true, object: Some(1), ref_id: Some(20), hidden: false,
        entity: Some(30), entity_user_data: 777, layer: 4, shape_type: 0,
        has_shape: true, base_is_marker: false, ray_hit_fraction: Some(0.5),
        position: V4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 },
        is_actor: false, actor_state: None, pick_raycast: PickOutcome::NoHits,
        ref_has_node: true,
    }
}
fn caster_base() -> CasterInput {
    CasterInput {
        enabled: true, has_shape: true, has_caster: true, check_alternate: false,
        max_hits_setting: 4, max_targets_setting: 4, max_rays_setting: 4,
        hits: vec![], query_has_hits: true, list_pick: None,
        result_base_type: None, result_base_playable: false,
        player: 999,
        origin: Vec3 { x: 0.0, y: 0.0, z: 0.0 }, dir: Vec3 { x: 1.0, y: 0.0, z: 0.0 },
        radius_param: 10.0,
        from: V4::default(), to: V4 { x: 10.0, y: 0.0, z: 0.0, w: 0.0 },
    }
}

#[test]
fn caster_closest_and_alternate() {
    // closest: fraction 0.5 * radius 10 = 5.0 (derivation table)
    let mut inp = caster_base();
    inp.hits = vec![hit_base()];
    let r = view_cast(&inp);
    assert_eq!(r.result, Some(20));
    assert!((r.distance - 5.0).abs() < 1e-6);
    assert!(!r.alternate);
    // disabled -> no result
    let mut inp2 = caster_base();
    inp2.enabled = false;
    let r2 = view_cast(&inp2);
    assert_eq!(r2.result, None);
    // invalid layer 17 -> still closest via solid? layer17 not solid, entity present but solid false -> pick branch; valid=false so no alternate
    let mut inp3 = caster_base();
    inp3.check_alternate = true;
    let mut h = hit_base();
    h.layer = 17;
    h.ray_hit_fraction = None;
    inp3.hits = vec![h];
    let r3 = view_cast(&inp3);
    assert_eq!(r3.result, None);
    assert!(!r3.alternate);
    // alternate: valid hit, no-hit pick outcome -> alternate chosen when no primary result base blocks it
    let mut inp4 = caster_base();
    inp4.check_alternate = true;
    let mut h4 = hit_base();
    h4.layer = 30; // not solid -> pick branch, valid (not actor)
    h4.ray_hit_fraction = None;
    h4.position = V4 { x: 0.0, y: 2.0, z: 0.0, w: 0.0 }; // perp length 2.0 -> offset 13.998...
    inp4.hits = vec![h4];
    let r4 = view_cast(&inp4);
    assert_eq!(r4.result, Some(20));
    assert!(r4.alternate);
    assert_eq!(r4.alternate_hit_data, 777);
    assert!((r4.distance - 2.0 * HK2NI).abs() < 1e-4);
}

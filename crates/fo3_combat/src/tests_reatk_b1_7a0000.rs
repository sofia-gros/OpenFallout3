// Test expectations written from canon traces BEFORE implementation (see MAPPING.md).
use crate::common::P3;
use crate::g1a::*;
use crate::g1b::*;
use crate::g1c::*;
use crate::g1d::*;
use crate::g1e::*;
use crate::g1f::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

// ---- 007bb9c0 transform scale ----
#[test]
fn bb9c0_scales_and_zeroes_w() {
    let (x, y, z, w) = transform_scale(2.0, -1.0, 0.5);
    assert!(close(x, 0.28575346) && close(y, -0.14287673) && close(z, 0.071438365) && w == 0.0);
}
#[test]
fn bnd_bb9c0_zero() {
    assert_eq!(transform_scale(0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0));
}

// ---- 007b8200 aim lead ----
#[test]
fn b8200_stationary_target_one_iteration() {
    // velocity zero -> 1 iteration: pos = start + 0 = start
    let r = aim_lead(P3::new(10.0, 0.0, 0.0), P3::new(0.0, 0.0, 0.0), P3::new(0.0, 0.0, 0.0), 100.0, 0.0, false, 5, &|_, _, _, _, _| 0.0);
    assert_eq!(r, P3::new(0.0, 0.0, 0.0));
}
#[test]
fn bnd_b8200_dist_exactly_1_continues() {
    // dist == 1.0 does not break; ftime = 1/10 = 0.1; pos = start + vel*0.1
    let r = aim_lead(P3::new(1.0, 0.0, 0.0), P3::new(0.0, 0.0, 0.0), P3::new(10.0, 0.0, 0.0), 10.0, 0.0, false, 1, &|_, _, _, _, _| 0.0);
    assert!(close(r.x, 1.0));
}
#[test]
fn bnd_b8200_dist_below_1_breaks() {
    let r = aim_lead(P3::new(0.5, 0.0, 0.0), P3::new(0.0, 0.0, 0.0), P3::new(10.0, 0.0, 0.0), 10.0, 0.0, false, 3, &|_, _, _, _, _| 0.0);
    assert_eq!(r, P3::new(0.0, 0.0, 0.0));
}
#[test]
fn b8200_gravity_z_from_tan() {
    // angle seam returns 0 -> tan=0 -> z = target.z; horiz dist 10, ftime=10/(1*10)=1, pos=start+vel*1
    let r = aim_lead(P3::new(10.0, 0.0, 3.0), P3::new(0.0, 0.0, 0.0), P3::new(1.0, 0.0, 0.0), 10.0, 9.8, false, 1, &|_, _, _, _, _| 0.0);
    assert!(close(r.x, 1.0) && close(r.z, 3.0));
}

// ---- 007bac40 side try ----
fn bac_settings(factor_flag: bool, f68: f32) -> SideSettings {
    SideSettings { factor_flag, factor64: 2.0, factor68: f68, side_mult: 3.0 }
}
#[test]
fn bac40_null_returns_false() {
    let mut side = 0u8;
    let mut out = P3::default();
    assert!(!try_side(false, true, &bac_settings(false, 1.0), 2.0, P3::default(), P3::default(), P3::default(), &mut side, &mut out, 5.0, 100.0, &|_| AimTrace { hit: None, distance: 0.0, result: P3::default() }));
}
#[test]
fn bnd_bac40_range_minus_one_uses_default() {
    // factor==0 branch (factor scale seam 0): aim ok, no hit -> true
    let mut side = 0u8;
    let mut out = P3::default();
    let ok = try_side(true, true, &bac_settings(false, 1.0), 0.0, P3::new(1.0, 2.0, 3.0), P3::default(), P3::default(), &mut side, &mut out, -1.0, 42.0, &|_| AimTrace { hit: None, distance: 0.0, result: P3::default() });
    assert!(ok);
}
#[test]
fn bnd_bac40_factor0_dist_equal_range_returns_true() {
    // hit != target but distance == range: canon requires dist < range to fail -> true
    let mut side = 0u8;
    let mut out = P3::default();
    let ok = try_side(true, true, &bac_settings(false, 1.0), 0.0, P3::default(), P3::default(), P3::default(), &mut side, &mut out, 5.0, 100.0, &|_| AimTrace { hit: Some(7), distance: 5.0, result: P3::default() });
    assert!(ok);
}
#[test]
fn bac40_factor0_hit_other_within_range_fails() {
    let mut side = 0u8;
    let mut out = P3::default();
    let ok = try_side(true, true, &bac_settings(false, 1.0), 0.0, P3::default(), P3::default(), P3::default(), &mut side, &mut out, 5.0, 100.0, &|_| AimTrace { hit: Some(7), distance: 4.0, result: P3::default() });
    assert!(!ok);
}
#[test]
fn bac40_loop_second_side_succeeds_and_keeps_flipped_side() {
    // factor != 0; first trace hits something else within range (continue), second (side flipped) no hit -> true, side stays flipped
    let mut side = 0u8;
    let mut out = P3::default();
    let calls = std::cell::Cell::new(0);
    let ok = try_side(true, true, &bac_settings(false, 1.0), 1.0, P3::default(), P3::default(), P3::default(), &mut side, &mut out, 5.0, 100.0, &|_| {
        let n = calls.get();
        calls.set(n + 1);
        if n == 0 { AimTrace { hit: Some(7), distance: 1.0, result: P3::default() } } else { AimTrace { hit: None, distance: 0.0, result: P3::default() } }
    });
    // hit Some(0) denotes "hit == target" in draft seam encoding (target id 0)
    assert!(ok && side == 1);
}

// ---- 007b9530 ranges ----
#[test]
fn b9530_no_weapon() {
    let (n, m, f) = combat_ranges(None, 2.0, 3.0, 10.0, 10.0, 10.0);
    assert!(close(n, 20.0) && close(m, 30.0) && close(f, 300.0));
}
#[test]
fn b9530_weapon_no_flag5() {
    let w = WeaponRanges { f120: 10.0, f124: 20.0, flag5: false, proj: None };
    let (n, m, f) = combat_ranges(Some(&w), 2.0, 3.0, 10.0, 10.0, 10.0);
    assert!(close(n, 20.0) && close(m, 60.0) && close(f, 600.0));
}
#[test]
fn bnd_b9530_near_clamped_to_zero() {
    let w = WeaponRanges { f120: 1.0, f124: 2.0, flag5: true, proj: Some(ProjRanges { range_z: 100.0, mid_scale: 1.0, near_gap: 5.0, ammo: Some(AmmoRanges { flag_b14: true, f7c: 0.5, scale: 2.0 }) }) };
    let (n, _, _) = combat_ranges(Some(&w), 1.0, 1.0, 10.0, 10.0, 10.0);
    // near = max(min(max(1, 0.5), 2-9.9... gap seam 5.0) -> min(1, -3) = -3 -> max(0) = 0 with gap 5
    assert_eq!(n, 0.0);
}

// ---- 007b9aa0 LOS ----
#[test]
fn bnd_b9aa0_mask_minus_one_layer_25() {
    assert_eq!(los_layer(-1), 0x25);
    assert_eq!(los_layer(0x25), 0x25);
    assert_eq!(los_mask_word(0xff80, -1), 0xffa5);
}
#[test]
fn b9aa0_no_hit_is_clear() {
    assert!(los_clear(true, P3::default(), P3::default(), -1, 1.0, &LosSeams { zoff_a: 0.0, zoff_b: 0.0, a_filter: 0, world_hit_owner: None, b_id: None }));
}
#[test]
fn b9aa0_hit_other_blocks() {
    assert!(!los_clear(true, P3::default(), P3::default(), -1, 1.0, &LosSeams { zoff_a: 0.0, zoff_b: 0.0, a_filter: 0, world_hit_owner: Some(9), b_id: Some(3) }));
}
#[test]
fn b9aa0_hit_target_is_clear() {
    assert!(los_clear(true, P3::default(), P3::default(), -1, 1.0, &LosSeams { zoff_a: 0.0, zoff_b: 0.0, a_filter: 0, world_hit_owner: Some(3), b_id: Some(3) }));
}

// ---- 007ba590 fractions / asin clamp ----
#[test]
fn bnd_ba590_asin_clamp() {
    assert!(close(asin_clamped(2.0, 1.5707963), 1.5707963));
    assert!(close(asin_clamped(-2.0, 1.5707963), -1.5707963));
    assert!(close(asin_clamped(0.0, 1.5707963), 0.0));
}
#[test]
fn bnd_ba590_distance_fraction_segments() {
    assert!(close(distance_fraction(0.5, 1, 1), 0.5));
    assert!(close(distance_fraction(0.5, 2, 4), 0.375));
}

// ---- 007b8c50 distance ----
#[test]
fn b8c50_no_second_returns_zero() {
    assert_eq!(actor_distance(None, &DistIn::default(), true, &DistSeams::default()), 0.0);
}
#[test]
fn bnd_b8c50_flt_max_passthrough() {
    let s = DistSeams { base: f32::MAX, ..Default::default() };
    assert_eq!(actor_distance(Some(&DistIn::default()), &DistIn::default(), true, &s), f32::MAX as f64);
}
#[test]
fn b8c50_plain() {
    let s = DistSeams { base: 10.0, radius_sum: 2.0, ..Default::default() };
    assert!(close(actor_distance(Some(&DistIn::default()), &DistIn::default(), true, &s) as f32, 8.0));
}

// ---- 007b7890 facing ----
#[test]
fn bnd_b7890_angle_equal_limit_true() {
    // heading seam 0, actor heading 0, offset 0 -> angle 0 <= limit
    let mut out = 0.0f32;
    assert!(facing_ok(0.0, false, 30.0, 2.0, &FacingSeams { diff: P3::new(1.0, 0.0, 0.0), heading_of_diff: 0.0, actor_heading: 0.0, is_player: false, pitch_offset: 0.0, b_check0: false, b_check1: false }, Some(&mut out)));
    assert_eq!(out, 0.0);
}
#[test]
fn b7890_wrap_over_180() {
    // actor heading = pi (180deg in rad * 57.29 = 180) -> angle 180, not >180, limit 90 -> false; wide checks false
    let mut out = 0.0f32;
    let ok = facing_ok(0.0, false, 90.0, 2.0, &FacingSeams { diff: P3::new(1.0, 0.0, 0.0), heading_of_diff: 0.0, actor_heading: std::f32::consts::PI, is_player: false, pitch_offset: 0.0, b_check0: false, b_check1: false }, Some(&mut out));
    assert!(!ok && close(out, 180.0));
}

// ---- 007a2ea0 search weights ----
#[test]
fn bnd_a2ea0_remaining_zero_kept() {
    let mut s = vec![SearchLoc { start: 10.0, duration: 5.0, target_id: 0, cell: 1, pos: P3::default() }];
    prune_searches(&mut s, 15.0);
    assert_eq!(s.len(), 1);
}
#[test]
fn a2ea0_expired_removed() {
    let mut s = vec![SearchLoc { start: 10.0, duration: 5.0, target_id: 0, cell: 1, pos: P3::default() }];
    prune_searches(&mut s, 15.5);
    assert_eq!(s.len(), 0);
}
#[test]
fn a2ea0_target_id_removes() {
    let mut s = vec![SearchLoc { start: 10.0, duration: 50.0, target_id: 7, cell: 1, pos: P3::default() }];
    prune_searches(&mut s, 11.0);
    assert_eq!(s.len(), 0);
}
#[test]
fn a2ea0_weights() {
    let (sw, dw, hw) = sense_weights(100.0, 90.0, 95.0, 80.0, 5.0);
    assert!(close(sw, 65.0) && close(dw, 25.0) && close(hw, 50.0));
}

// ---- 007abe80 gates ----
#[test]
fn bnd_abe80_lsq_boundaries() {
    assert!(!lsq_rejected(1000000.0, 1000.0)); // == range^2 keeps (and above the 65536 floor)
    assert!(lsq_rejected(1000000.5, 1000.0));
    assert!(lsq_rejected(100.0, 10.0)); // below the 65536 floor: rejected regardless of range
    assert!(!lsq_rejected(65536.0, 1000.0)); // == 65536 keeps
    assert!(lsq_rejected(65535.0, 1000.0));
    assert!(!age_rejected(10.0));
    assert!(age_rejected(10.5));
}

// ---- 007a7760 counting ----
#[test]
fn bnd_a7760_d2_equal_r2_excluded() {
    let entries = vec![
        NearbyEntry { id: 1, dead: false, flag11: false, flag5: false, pos: P3::new(3.0, 4.0, 0.0), group: None, bits: 0 },
        NearbyEntry { id: 2, dead: false, flag11: false, flag5: false, pos: P3::new(1.0, 0.0, 0.0), group: Some(5), bits: 0 },
    ];
    let (total, c1, c2, c3, c4) = count_nearby(P3::default(), 5.0, &entries, 99, None);
    assert_eq!((total, c1, c2, c3, c4), (1, 0, 0, 0, 1));
}

// ---- 007ac3a0 distance gates ----
#[test]
fn bnd_ac3a0_dist_bounds_kept() {
    assert!(dist_in_range(4.0, 2.0, 3.0));
    assert!(dist_in_range(9.0, 2.0, 3.0));
    assert!(!dist_in_range(3.9, 2.0, 3.0));
    assert!(!dist_in_range(9.1, 2.0, 3.0));
}

// ---- 007af7b0 candidate codes ----
#[test]
fn af7b0_code_order() {
    let base = CandIn::default();
    assert_eq!(classify_candidate(&base), None);
    assert_eq!(classify_candidate(&CandIn { ignored: true, ..base }), Some(3));
    assert_eq!(classify_candidate(&CandIn { lookup_ok: false, ..base }), Some(9));
    assert_eq!(classify_candidate(&CandIn { dist_to_end_sq: 200.0, lo: 10.0, ..base }), Some(7));
    assert_eq!(classify_candidate(&CandIn { hazard: 1.0, ..base }), Some(0xb));
}
#[test]
fn bnd_af7b0_len2_equal_r2_proceeds() {
    assert!(!search_rejected_len(25.0, 5.0));
    assert!(search_rejected_len(24.0, 5.0));
}

// ---- 007aa400 yield cadence ----
#[test]
fn bnd_aa400_yield_every_50() {
    assert!(!yield_due(49));
    assert!(yield_due(50));
    assert!(!yield_due(51));
}

// ---- 007a0e40 / 007bcb40 traces ----
#[test]
fn a0e40_trace_order() {
    let ev = serialize_owner_trace(2, 1, 0, None, 0, 0);
    assert_eq!(ev[0], SerEv::Count(2));
    assert_eq!(ev[1], SerEv::Write(0x10));
    assert_eq!(ev[2], SerEv::Write(4));
}
#[test]
fn bcb40_first_write_is_base_call() {
    let ev = serialize_ref_trace();
    assert_eq!(ev[0], SerEv::Call("base_serialize"));
    assert!(ev.len() > 5);
}

// ---- 007a5620 merge gates ----
#[test]
fn a5620_state_copy() {
    assert_eq!(merged_state(-1, 3), 3);
    assert_eq!(merged_state(2, 3), 2);
}

// ---- 007a51f0 fallback choice ----
#[test]
fn a51f0_final_choice() {
    assert_eq!(final_choice(Some(1), Some(2), Some(3)), Some(1));
    assert_eq!(final_choice(None, Some(2), Some(3)), Some(2));
    assert_eq!(final_choice(None, None, Some(3)), Some(3));
    assert_eq!(final_choice::<u32>(None, None, None), None);
}

// ---- 007b02f0 best init ----
#[test]
fn bnd_b02f0_equal_best_skipped() {
    assert!(dist_rejected(67108864.0, 67108864.0));
    assert!(!dist_rejected(67108860.0, 67108864.0)); // 67108863 is not representable in f32 (rounds to best)
}

// ---- 007b97b0: slot target failed -> null ----
#[test]
fn b97b0_slot_target_failed_returns_none() {
    assert_eq!(pick_target_early(true, false), PickEarly::ReturnNone);
    assert_eq!(pick_target_early(true, true), PickEarly::ReturnSlot);
    assert_eq!(pick_target_early(false, false), PickEarly::Scan);
}

// ---- 007ba040 entry cap ----
#[test]
fn bnd_ba040_cap_64() {
    assert_eq!(entry_limit(63), 63);
    assert_eq!(entry_limit(64), 64);
    assert_eq!(entry_limit(65), 64);
    assert_eq!(sector_of(180.0, 8), 4);
    assert_eq!(sector_of(0.0, 8), 0);
}

// ---- 007b28c0 slot offsets ----
#[test]
fn b28c0_offset_by_bit() {
    let side = P3::new(1.0, 0.0, 0.0);
    let dir = P3::new(0.0, 1.0, 0.0);
    assert_eq!(slot_offset(1, side, dir), side);
    assert_eq!(slot_offset(2, side, dir), side.scale(-1.0));
    assert_eq!(slot_offset(4, side, dir), dir.scale(-1.0));
    assert_eq!(slot_offset(8, side, dir), dir);
}
#[test]
fn bnd_b28c0_timer_10_rerandomises() {
    assert!(reuse_last(5.0, 0));
    assert!(!reuse_last(10.0, 0));
    assert!(!reuse_last(5.0, -1));
}

// ---- 007bc740 impulse ----
#[test]
fn bc740_no_force_no_impulse() {
    assert_eq!(explosion_impulse(0.0, P3::new(1.0, 0.0, 0.0), false, false, 2.0, 10.0, 0.5, 0.0), None);
}
#[test]
fn bc740_capped_when_unmatched() {
    let r = explosion_impulse(100.0, P3::new(1.0, 0.0, 0.0), false, false, 2.0, 10.0, 0.5, 0.0).unwrap();
    assert!(close(r.x, 5.0)); // force=min(100,10)=10; impulse = dir * 10 * 0.5 = 5
}

// ---- 007bcff0 layer gate ----
#[test]
fn bcff0_apply_gate() {
    assert!(explosion_applies(0, 0x1d, false));
    assert!(!explosion_applies(2, 0x10, false));
    assert!(explosion_applies(0, 0x14, false));
}

// ---- 007be5c0 height compare ----
#[test]
fn be5c0_height_flag() {
    assert!(above_threshold(10.0, 5.0, 2.0, 1.0));
    assert!(!above_threshold(6.0, 5.0, 2.0, 1.0));
}

// ---- 007b49e0 type6 radius ----
#[test]
fn b49e0_type6_radius() {
    assert!(close(type6_radius(50.0, 10.0, 20.0), 15.0));
    assert!(close(type6_radius(0.0, 10.0, 20.0), 20.0));
    assert!(close(type6_radius(100.0, 10.0, 20.0), 10.0));
}

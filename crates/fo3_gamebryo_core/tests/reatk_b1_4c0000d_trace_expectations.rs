//! Trace-first expectations: derived from the recovered bodies only.
use fo3_gamebryo_core::reatk_b1_4c0000d::m01::*;
use fo3_gamebryo_core::reatk_b1_4c0000d::m02::*;
use fo3_gamebryo_core::reatk_b1_4c0000d::m03::*;
use fo3_gamebryo_core::reatk_b1_4c0000d::m04::*;
use fo3_gamebryo_core::reatk_b1_4c0000d::m05::*;
use fo3_gamebryo_core::reatk_b1_4c0000d::m06::*;
use fo3_gamebryo_core::reatk_b1_4c0000d::m07::*;
use fo3_gamebryo_core::reatk_b1_4c0000d::m08::*;
use fo3_gamebryo_core::reatk_b1_4c0000d::Ev;

fn ev() -> Ev { Vec::new() }

#[test]
fn reset_modifier_grid_and_curves() {
    let mut e = ev();
    reset_modifier(&mut e, [0.0, 1.0], [3.0, 4.0]);
    // 3 header + 42 grid curves * (2 keys + 1 curve) + 13 curves * 3
    assert_eq!(e.len(), 3 + 42 * 3 + 13 * 3);
    assert_eq!(e[3], "grid_key:0:0:0:t=0:v=3");
    assert!(e.contains(&"curve:c6fc:2:1".to_string()));
    assert!(e.contains(&"key:c724:1:t=1:v=0".to_string()));
}

#[test]
fn clear_pointers_clears_all_then_tail() {
    let mut e = ev();
    let mut g = [[true; 2]; 21];
    let mut s = [true; 13];
    clear_pointers(&mut e, &mut g, &mut s);
    assert!(g.iter().all(|r| r.iter().all(|v| !v)));
    assert!(s.iter().all(|v| !v));
    assert_eq!(e, vec!["tail_call".to_string()]);
}

#[test]
fn apply_effect_routing_and_clamps() {
    let mut e = ev();
    apply_effect(&mut e, false, 0.0, 5.0, 2.0, 2.0, 10.0, false, false, false, 0,
        &|i, j, _| (i * 10 + j) as f32, &|_, _| [0.0, 0.0, 0.0, 0.75],
        &|k, _| k as f32);
    // time = 0 (not animated); pair groups: i=0..13 group1 (14), i=14..16 group0 (3), i=17..20 group3 (4)
    let pairs = e.iter().filter(|s| s.starts_with("pair:")).count();
    assert_eq!(pairs, 21);
    assert!(e.contains(&"colour_a:1".to_string())); // 0.75*2=1.5 clamped to 1
    assert!(e.contains(&"blur:0".to_string()));
    assert!(e.contains(&"final:10".to_string()));
}

#[test]
fn apply_effect_animated_time_clamps() {
    let mut e = ev();
    apply_effect(&mut e, true, 10.0, 0.0, 4.0, 1.0, 10.0, true, true, true, 3,
        &|_, _, t| t, &|_, _| [0.0; 4], &|_, t| t);
    // (10-0)/4 = 2.5 -> clamped to 1; pair values are time=1
    assert!(e.contains(&"pair:1:0:1:1".to_string()));
    assert!(e.iter().any(|s| s.starts_with("five_ctx:")));
    assert!(e.iter().any(|s| s.starts_with("mode_ctx:")));
}

#[test]
fn serialize_modifier_order_and_tags() {
    let mut e = ev();
    serialize_modifier(&mut e, true, [1; 13], [[1; 2]; 21]);
    assert_eq!(e[0], "begin");
    assert_eq!(e[2], "swap_header");
    assert_eq!(e[3], "write:4d414e44:244");
    // grid tag for row 0 col 0: ((0|0x1110524)<<6)|0
    let tag0 = ((0u32 | 0x1110524) << 6) | 0;
    assert!(e.contains(&format!("write:{tag0:x}:8")));
    assert_eq!(e.last().unwrap(), "end");
}

#[test]
fn load_modifier_rejects_wrong_type() {
    let mut e = ev();
    assert!(!load_modifier(&mut e, 0x53, false, &[0x44494445], &[0; 15], &[[0; 2]; 64], &|_| true));
    assert!(e.is_empty());
}

#[test]
fn load_modifier_chunks() {
    let mut e = ev();
    let chunks = [0x44494445, 0x4d414e44, 0x4d414e42, 0x44414941];
    let mut counts = [0u32; 15]; counts[0] = 2;
    let mut grid = [[0u32; 2]; 64]; grid[1][1] = 5;
    assert!(load_modifier(&mut e, 0x54, true, &chunks, &counts, &grid, &|i| i < chunks.len()));
    assert!(e.contains(&"editor_id".to_string()));
    assert!(e.contains(&"swap_header".to_string()));
    assert!(e.contains(&"keys:4d414e42:2".to_string()));
    // 0x44414941: row = 0x41 & 0x3f = 1, col = (0x41 & 0xc0)>>6 = 1
    assert!(e.contains(&"grid_keys:1:1:5".to_string()));
}

#[test]
fn capture_shadow_interior_is_none() {
    let mut e = ev();
    assert!(!capture_shadow(&mut e, true, (0, 0), (0.0, 1.0), [0.0; 5], (1.0, 2.0),
        [None; 3], None, false, None, false, false));
    assert_eq!(e, vec!["out:none".to_string()]);
}

#[test]
fn capture_shadow_exterior_trace() {
    let mut e = ev();
    assert!(capture_shadow(&mut e, false, (1, 2), (10.0, 20.0), [0.5, 1.5, 2.5, 0.0, 0.0], (3.0, 4.0),
        [Some(false), None, Some(true)], Some(false), true, Some(true), true, true));
    assert!(e.contains(&"pos:6272:10367.5:21.5".to_string()));
    assert!(e.contains(&"cull:child0".to_string()));
    assert!(!e.contains(&"cull:child1".to_string()));
    assert!(e.contains(&"restore:other:true".to_string()));
    assert!(e.contains(&"dec_old".to_string()));
}

#[test]
fn build_land_guards_and_colours() {
    let mut e = ev();
    let base = [None, None, None, None];
    let layers = [[None; 6]; 4];
    let present = [[false; 7]; 4];
    assert!(!build_land(&mut e, false, true, true, 0, false, &base, &layers, &present));
    let mut e2 = ev();
    assert!(build_land(&mut e2, true, true, true, 0, false, &base, &layers, &present));
    // flag bit1 clear -> 4*289 colour resets
    assert_eq!(e2.iter().filter(|s| s.starts_with("colour:")).count(), 4 * 289);
    let mut e3 = ev();
    assert!(build_land(&mut e3, true, true, true, 2, false, &base, &layers, &present));
    assert_eq!(e3.iter().filter(|s| s.starts_with("colour:")).count(), 0);
}

#[test]
fn refresh_quads_fallback_and_property_gate() {
    let base = [None, None, None, None];
    let layers = [[None; 6]; 4];
    let present = [[false; 7]; 4];
    let mut e = ev();
    refresh_quads(&mut e, false, true, &[true; 4], &[true; 4], &[9; 4], &base, &layers, &present);
    assert_eq!(e, vec!["fallback_a".to_string(), "fallback_b".to_string()]);
    let mut e2 = ev();
    refresh_quads(&mut e2, true, true, &[true, false, false, false], &[true; 4], &[6; 4], &base, &layers, &present);
    // prop field 6 is outside 7..=11 -> no copy_normals
    assert!(!e2.iter().any(|s| s.starts_with("copy_normals")));
    assert!(e2.contains(&"update:0".to_string()));
}

#[test]
fn transfer_record_branches() {
    let mut e = ev();
    let r = transfer_record(&mut e, true, 1, 1, 2.5, true, true, [1, 2, 3], [4, 5]);
    assert_eq!(r.unwrap().0, 1);
    assert!(e.contains(&"block_copy:44".to_string()));
    let mut e2 = ev();
    let _ = transfer_record(&mut e2, true, 0, 0, 0.0, true, true, [7, 8, 9], [0, 0]);
    assert!(e2.contains(&"word_copy:[7, 8, 9]".to_string()));
    let mut e3 = ev();
    assert!(transfer_record(&mut e3, false, 0, 0, 0.0, false, false, [0; 3], [0; 2]).is_none());
}

#[test]
fn release_target_paths() {
    let mut e = ev();
    let mut st = (9, false);
    release_target(&mut e, 5, 1, 5, true, &mut st);
    assert_eq!(st.0, 0);
    assert!(e.contains(&"manager_clear:0".to_string()));
    assert!(!e.contains(&"secondary_release".to_string())); // flag bit0 set blocks it
    let mut e2 = ev();
    release_target(&mut e2, 5, 0, 0, true, &mut st);
    assert!(e2.contains(&"secondary_release".to_string()));
}

#[test]
fn notify_all_skips_root_children() {
    let mut e = ev();
    notify_all(&mut e, true, Some(7), &[(1, Some(7)), (2, Some(9)), (3, None)]);
    assert_eq!(e, vec!["notify:7".to_string(), "notify:2".to_string(), "notify:3".to_string()]);
}

#[test]
fn owner_gate_modes() {
    let mut e = ev();
    assert!(owner_gate(&mut e, false, false, 1, true, true, 0, 0, 0, false));
    assert!(!owner_gate(&mut e, false, false, 2, true, false, 3, 5, 0, false));
    assert!(owner_gate(&mut e, true, false, 2, true, false, 3, 5, 0, false)); // dac10: rank < min
    assert!(!owner_gate(&mut e, true, true, 1, true, false, 0, 0, 0, false)); // actor blocked
}

#[test]
fn proximity_walk_paths() {
    let mut e = ev();
    assert!(!proximity_walk(&mut e, false, 1.0, 0.0, 0.0, &[1], &|_| -1, &|_| -1, false, &|_| false));
    let mut e2 = ev();
    assert!(proximity_walk(&mut e2, true, 99.0, 1.0, 2.0, &[1, 2], &|_| -1, &|_| -1, false, &|_| false));
    let mut e3 = ev();
    assert!(!proximity_walk(&mut e3, true, 99.0, 1.0, 2.0, &[1], &|_| -1, &|_| -1, false, &|_| true));
}

#[test]
fn cleanup_refs_marker_gate() {
    let mut e = ev();
    cleanup_refs(&mut e, &[(true, 0x25, true), (false, 0x25, true), (false, 0x24, true)]);
    assert_eq!(e.iter().filter(|s| *s == "forward_to_owner").count(), 1);
}

#[test]
fn purge_refs_player_and_temp() {
    let mut e = ev();
    purge_refs(&mut e, &[(true, false, 0, false, false), (false, false, 0, false, false)],
        0, false, false, 1);
    assert!(e.contains(&"disable:0".to_string())); // player index 0? player=1 below instead
}

#[test]
fn owner_match_cases() {
    let mut e = ev();
    assert!(owner_match(&mut e, true, true, 0, false, false, true, 0x39, 4, 4));
    assert!(!owner_match(&mut e, true, true, 0, false, false, true, 0x38, 4, 4));
    assert!(!owner_match(&mut e, false, true, 0, false, false, false, 0x39, 4, 4));
}

#[test]
fn scan_markers_exact_match() {
    let mut e = ev();
    scan_markers(&mut e, [true; 4], &[Some(Some("CellLocationMarker")), None, Some(Some("Other")), Some(None)]);
    assert_eq!(e, vec!["activate:0".to_string()]);
    let mut e2 = ev();
    scan_markers(&mut e2, [true, false, true, true], &[Some(Some("CellLocationMarker"))]);
    assert!(e2.is_empty());
}

#[test]
fn write_record_names() {
    let mut e = ev();
    write_record(&mut e, true, true, false, 0x1a2b, [1.0, 2.0, 3.0], [0.0; 3], [1; 5], "CellA", "World", (3, 4));
    assert!(e.contains(&"file:.\\RTF\\INT-CellA.txt".to_string()));
    assert!(e.iter().any(|s| s.starts_with("record:00001A2B")));
    let mut e2 = ev();
    write_record(&mut e2, false, false, false, 0, [0.0; 3], [0.0; 3], [0; 5], "", "", (0, 0));
    assert_eq!(e2, vec!["clear_global".to_string()]);
}

#[test]
fn load_cell_flag2_packing() {
    let mut e = ev();
    let mut st = (0xffffu32, 0u8);
    load_cell(&mut e, 80, 2, false, 0, false, 0xff, false, false, 0, 0, 0, &mut st);
    assert_eq!(st.0, 0x9f | 0x60);
    assert_eq!(st.1, 0x9f);
}

#[test]
fn load_texture_record_gate() {
    let mut e = ev();
    assert!(!load_texture_record(&mut e, 0x11, &[0x4d414e47], &[3], &|_| false));
    let mut e2 = ev();
    assert!(load_texture_record(&mut e2, 0x12, &[0x4d414e47], &[3], &|_| false));
    assert!(e2.contains(&"add_grass:3".to_string()));
}

#[test]
fn find_spawn_priority() {
    let mut e = ev();
    let refs = [
        (false, 10, false, true, [1.0, 0.0, 0.0]),
        (false, 20, false, true, [2.0, 0.0, 0.0]),
    ];
    let mut pos = [0.0; 3];
    let mut ang = [0.0; 3];
    find_spawn(&mut e, true, &refs, 20, 10, 30, None, None, &mut pos, &mut ang,
        &[[9.0, 0.0, 0.0], [8.0, 0.0, 0.0]]);
    assert_eq!(pos, [2.0, 0.0, 0.0]); // marker B (form 20) wins over fallback (form 10)
    assert_eq!(ang, [8.0, 0.0, 0.0]);
}

#[test]
fn find_spawn_water_raises_z() {
    let mut e = ev();
    let refs = [(false, 10, false, true, [0.0, 0.0, 1.0])];
    let mut pos = [0.0; 3];
    let mut ang = [0.0; 3];
    find_spawn(&mut e, false, &refs, 99, 10, 98, None, Some((5.0, 3.0)), &mut pos, &mut ang, &[[0.0; 3]]);
    assert_eq!(pos[2], 5.0);
}

#[test]
fn blend_normal_single_source() {
    // 1x1-ish grid: use a large grid with evaluated centre normal only
    let rows = 40usize; let cols = 600usize;
    let mut normals = vec![vec![[0.0, 0.0, 2.0]; cols]; rows];
    normals[5][20] = [0.0, 0.0, 2.0];
    let mut evaluated = vec![vec![false; cols]; rows];
    let mut e = ev();
    // row 5, col 20: no staged branch fires except grid reads needing
    // row-2 etc.; all read (0,0,2) normals -> blend stays (0,0,2)-ish
    let r = blend_normal(&mut e, &normals, &mut evaluated, 5, 20, (0.0, 0.0), &[]);
    assert!(r.is_some());
    assert!(evaluated[5][20]);
}

#[test]
fn init_tables_sizes() {
    let (idx, uvs, offs, grids) = init_tables(0.0);
    assert_eq!(idx.len(), 16 * 16 * 6);
    assert_eq!(uvs.len(), 289);
    assert_eq!(offs[1], (0.0, -2048.0));
    assert_eq!(grids[0].len(), 289);
    // first cell (i=0,j=0): even parity branch
    assert_eq!(&idx[0..6], &[0x12, 0x11, 0, 0, 1, 0x12]);
}

#[test]
fn grass_threshold_and_mode() {
    assert_eq!(grass_threshold(-1.0), 0.0);
    assert_eq!(grass_threshold(2.0), 0.9);
    assert_eq!(grass_threshold(0.5), 0.5);
    assert_eq!(sample_mode(3), 2);
    assert_eq!(sample_mode(8), 8);
}

#[test]
fn encode_height_deltas_basic() {
    let mut a = [0i32; 1089];
    a[1] = 5;
    let (d, wval) = encode_height_deltas(&a);
    assert!(!wval);
    assert_eq!(d[1], 5);
    let mut b = [0i32; 1089];
    b[1] = 200;
    let (d2, wval2) = encode_height_deltas(&b);
    assert!(wval2);
    assert_eq!(d2[1], 127);
}

#[test]
fn gather_index_and_skip() {
    assert_eq!(gather_index(0, 0), 0);
    assert_eq!(gather_index(3, 0), ((1 << 4) * 33) + 16);
    assert!(gather_skip(16, 0));
    assert!(!gather_skip(16, 1));
}

#[test]
fn section_math() {
    assert_eq!(section_of(0.0), -1); // (0 - 0x800) >> 12 = -1 (arithmetic)
    assert_eq!(section_min(0), 2048.0);
}

#[test]
fn border_index_cases() {
    assert_eq!(border_index(0, 0), Some(0));
    assert_eq!(border_index(32, 5), Some(37));
    assert_eq!(border_index(5, 32), Some(64 + 27));
    assert_eq!(border_index(0, 5), Some(96 + 27));
    assert_eq!(border_index(5, 5), None);
}

#[test]
fn grid_quadrant_cases() {
    assert_eq!(grid_quadrant(10, 10, 64), None);
    assert_eq!(grid_quadrant(-1, 70, 64).unwrap().0, "up_left");
    assert_eq!(grid_quadrant(70, 10, 64).unwrap().0, "right");
    assert_eq!(grid_quadrant(10, -1, 64).unwrap().0, "down");
}

#[test]
fn grid_alpha_truncates() {
    assert_eq!(grid_alpha(0.0, 0.0, 0.0, 1.0), 255);
    assert_eq!(grid_alpha(55.0, 0.0, 0.0, 1.0), 200);
}

#[test]
fn load_gate_flag_set() {
    let mut e = ev();
    let mut st = 0u32;
    assert!(load_gate(&mut e, 0x10, &[], &mut st));
    let mut e2 = ev();
    assert!(load_gate(&mut e2, 0, &[(true, true, false, false, true)], &mut st));
    assert_eq!(st & 0x10, 0x10);
}

#[test]
fn remove_ref_early_return_on_flag400() {
    let mut e = ev();
    let mut counter = 0i32;
    remove_ref(&mut e, true, false, true, true, 0, false, false, false, false,
        0x400, 1, true, false, &[], 0, false, false, &mut counter);
    assert!(e.contains(&"clear_extra".to_string()));
    assert!(!e.contains(&"parent_forward".to_string())); // flags24 & 1 set
    assert!(!e.contains(&"final_seam:1".to_string()));
}

#[test]
fn purge_deleted_unlink() {
    let mut e = ev();
    let mut st = (0u8, 0x10u32, false);
    purge_deleted(&mut e, 1, &[(false, true, false, false, false, false)],
        false, false, false, true, 0, true, &[true], &mut st);
    assert!(e.contains(&"unlink:0".to_string()));
    assert!(e.contains(&"holder_forward:1".to_string()));
    assert_eq!(st.1 & 0x10, 0);
}

#[test]
fn requantise_gates() {
    let mut e = ev();
    let mut n = [[[0.0f32; 3]; 289]; 4];
    assert!(!requantise(&mut e, 0, [false; 8], [false; 8], &mut n));
    assert!(!requantise(&mut e, 8 | 0x400, [false; 8], [false; 8], &mut n));
    assert!(requantise(&mut e, 8, [false; 8], [false; 8], &mut n));
}

#[test]
fn respawn_decision_cases() {
    assert_eq!(respawn_decision(0, 0, 0, false, false, false), (true, false, false));
    assert_eq!(respawn_decision(0xffffffff, 0, 0, false, false, false), (true, true, true));
    let (c, _, a) = respawn_decision(10, 100, 24, false, false, false);
    assert!(a && c);
}

#[test]
fn save_chunks_plan() {
    let mut layers = [[false; 6]; 4];
    layers[0][0] = true;
    let mut w = [[false; 6]; 4];
    w[0][0] = true;
    let chunks = save_chunks(7, true, [true, false, false, false], layers, w);
    assert_eq!(chunks[0], 0x41544144);
    assert!(chunks.contains(&0x54585456));
    assert!(save_chunks(0, true, [false; 4], [[false; 6]; 4], [[false; 6]; 4]).is_empty());
}

#[test]
fn collect_weights_positive_only() {
    let mut p = [0.0f32; 289];
    p[3] = 0.5; p[7] = 1.0;
    assert_eq!(collect_weights(true, &p), vec![(0.5, 3), (1.0, 7)]);
    assert!(collect_weights(false, &p).is_empty());
}

#[test]
fn attach_node_marker_shortcut() {
    let mut e = ev();
    attach_node(&mut e, true, true, true, 0x1e, false, false, false);
    assert_eq!(e, vec!["map_insert_node_id".to_string()]);
    let mut e2 = ev();
    attach_node(&mut e2, true, true, true, 0x20, true, false, true);
    assert!(e2.contains(&"map_insert".to_string()));
}

#[test]
fn build_land_nodes_guard() {
    let mut e = ev();
    build_land_nodes(&mut e, false, false, [false; 4], [(0.0, 1.0); 4], (0.0, 0.0),
        [0; 4], false, false, false, [false; 4]);
    assert!(e.is_empty());
}

#[test]
fn update_seen_exterior_create() {
    let mut e = ev();
    update_seen(&mut e, false, 0.0, [0.0; 3], 1.0, false, true, &|_, _| true, (2, 3));
    assert!(e.contains(&"create_seen".to_string()));
    assert!(e.contains(&"fully_seen:1".to_string()));
}

#[test]
fn pick_test_cases() {
    assert!(!pick_test(false, &[Some(true)], &|_| Some(0.0), 1.0));
    assert!(pick_test(true, &[Some(true)], &|_| Some(0.5), 1.0));
    assert!(!pick_test(true, &[Some(true)], &|_| Some(1.5), 1.0));
    assert!(!pick_test(true, &[None], &|_| Some(0.0), 1.0));
}

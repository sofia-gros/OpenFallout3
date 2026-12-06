// Trace expectations (part 2), written from the canon traces before implementation.
use fo3_gamebryo_core::reatk_b1_6e0000d3::m05::*;
use fo3_gamebryo_core::reatk_b1_6e0000d3::m06::*;
use fo3_gamebryo_core::reatk_b1_6e0000d3::m07::*;
use fo3_gamebryo_core::reatk_b1_6e0000d3::m08::*;
use fo3_gamebryo_core::reatk_b1_6e0000d3::m10::*;

// ---- m05: 0x006f8060 combat-end cleanup ----
// Trace: no process or global check true -> nothing.
#[test]
fn f8060_no_process() {
    let mut fx = CombatFx::default();
    end_combat(1, &mut fx);
    assert!(fx.log.is_empty());
}
// Trace: target type != 0x1c from virt208 -> update=false, target from virt228;
// non-0x1c final target -> else branch: pick via virt66c(4), virt648(1), virt61c(pick), unk06c=1, virt710(0).
#[test]
fn f8060_else_branch_pick() {
    let mut fx = CombatFx::default();
    fx.procs.insert(10, ProcRec { virt208: 5, virt228: 6, virt66c: 9, ..Default::default() });
    fx.actors.insert(1, ActorRec { proc_id: 10, ..Default::default() });
    fx.actors.insert(5, ActorRec { type_tag: 1, ..Default::default() });
    fx.actors.insert(6, ActorRec { type_tag: 2, ..Default::default() });
    end_combat(1, &mut fx);
    assert_eq!(fx.log, vec!["clear040:1", "p10.virt248:0", "p10.virt66c:4", "p10.virt648:1", "p10.virt61c:9", "set06c:1", "p10.virt710:0"]);
}
// Trace: paired target: link cleared twice on the same field, first/second queued when virt100.
#[test]
fn f8060_pair_cleanup() {
    let mut fx = CombatFx::default();
    fx.procs.insert(10, ProcRec { virt208: 5, ..Default::default() });
    fx.actors.insert(1, ActorRec { proc_id: 10, ..Default::default() });
    fx.actors.insert(5, ActorRec { type_tag: 0x1c, first: 7, second: 7, link: Some(3), ..Default::default() });
    fx.actors.insert(7, ActorRec { virt100: true, ..Default::default() });
    fx.player_field_1c4 = 5;
    end_combat(1, &mut fx);
    assert_eq!(fx.player_field_1c4, 0); // target == stored target -> cleared first
    assert_eq!(fx.log.iter().filter(|l| *l == "linkclear:3").count(), 2);
    assert!(fx.log.iter().any(|l| l == "queue748fd0:7"));
}

// ---- m06: 0x006e75e0 pipboy frame ----
// Trace order anchors: clear buffer first; cull mode 1 ... 0 at end; counters decremented;
// alpha blending enabled then disabled around the menu pass.
#[test]
fn e75e0_frame_order() {
    let mut fx = FrameFx { camera: Some(2), alpha: Some(9), ..Default::default() };
    render_pipboy_frame(11, 12, &mut fx);
    assert_eq!(fx.log.first().map(|s| s.as_str()), Some("clearbuf:0:4"));
    assert!(fx.log.iter().any(|l| l == "cullmode:1"));
    assert_eq!(fx.log.last().map(|s| s.as_str()), Some("cullmode:0"));
    let on = fx.log.iter().position(|l| l == "alphablend:true").unwrap();
    let off = fx.log.iter().position(|l| l == "alphablend:false").unwrap();
    assert!(on < off);
    assert!(fx.log.iter().any(|l| l == "dec175aa0"));
    assert!(fx.log.iter().any(|l| l == "dec175a64"));
}

// ---- m07: 0x006fbf80 placement ----
// Trace: no animation -> false with player flags left set (restore happens only at the end).
// Weapon with neither add30 nor add40 -> false.
#[test]
fn fbf80_early_false() {
    let mut fx = PlaceFx::default();
    let st = PlaceState { is_player: true, has_anim: false, check_764ea0: true, ..Default::default() };
    assert!(!place_actor(4, &Placement { heading: 0.0, mode: 0, position: [0.0; 3] }, 1, false, &st, &mut fx));
    assert_eq!(fx.log, vec!["playerflags:true:true"]);
    let mut fx2 = PlaceFx::default();
    let st2 = PlaceState { has_anim: true, check_764ea0: true, weapon_add30: false, weapon_add40: false, ..Default::default() };
    assert!(!place_actor(4, &Placement { heading: 0.0, mode: 0, position: [0.0; 3] }, 1, false, &st2, &mut fx2));
}
// Trace: accepted, mode=false -> updates 6? no: mode=false uses update state 1 first, then 4 on accept;
// state set 2 before position; position = placement position + rotated offset.
#[test]
fn fbf80_accept_mode_false() {
    let mut fx = PlaceFx { accept: true, ..Default::default() };
    let st = PlaceState { has_anim: true, check_764ea0: true, weapon_add30: true, weapon_offset: [1.0, 0.0, 0.0], ..Default::default() };
    assert!(place_actor(4, &Placement { heading: 0.0, mode: 0, position: [10.0, 20.0, 30.0] }, 2, false, &st, &mut fx));
    assert!(fx.log.iter().any(|l| l == "setpos:11,20,30"));
    assert!(fx.log.iter().any(|l| l == "update:1:4:2"));
    assert!(fx.log.iter().any(|l| l == "update:4:4:2"));
}
// Trace: rejected -> update(0, reference 0, token 127), returns false.
#[test]
fn fbf80_reject() {
    let mut fx = PlaceFx { accept: false, ..Default::default() };
    let st = PlaceState { has_anim: true, check_764ea0: true, weapon_add40: true, ..Default::default() };
    assert!(!place_actor(4, &Placement { heading: 0.0, mode: 0, position: [0.0; 3] }, 2, true, &st, &mut fx));
    assert!(fx.log.iter().any(|l| l == "update:0:0:127"));
}

// ---- m08: 0x006fe160 impulse ----
// Trace: ghost -> nothing. strength capped at 100. primary = (hi1-lo1)*strength*0.009999999776482582 + lo1.
// secondary > 75 -> primary = 0.
#[test]
fn fe160_ghost_and_cap() {
    let mut fx = ImpulseFx { ghost: true, ..Default::default() };
    apply_impulse(1, 2, 200.0, 0.0, Point::default(), Point::default(), &mut fx);
    assert!(fx.log.is_empty());
    let mut fx2 = ImpulseFx { manager: Some(5), params: (2.0, 0.0, 0.0, 0.0), ..Default::default() };
    apply_impulse(1, 2, 200.0, 0.0, Point::default(), Point { x: 3.0, y: 0.0, z: 0.0 }, &mut fx2);
    // primary = 2*100*0.009999999776482582 = 1.9999999552965164 in double, which rounds to exactly 2.0 in f32;
    // impulse = dir(1,0,0)*primary
    assert!(fx2.log.iter().any(|l| l == "apply:2"));
}
#[test]
fn fe160_secondary_over_75_zeroes_primary() {
    let mut fx = ImpulseFx { manager: Some(5), params: (2.0, 0.0, 4.0, 1.0), ..Default::default() };
    apply_impulse(1, 2, 50.0, 80.0, Point::default(), Point { x: 0.0, y: 0.0, z: 0.0 }, &mut fx);
    // primary zeroed; amount = 3*80+1 = 241 != 0 and enabled -> second apply uses impulse = dir2 * primary(0) = zero vector
    assert!(fx.log.iter().any(|l| l == "apply2:0,0,0"));
    assert!(!fx.log.iter().any(|l| l.starts_with("apply:")));
}

// ---- m10: 0x006eb5e0 partition ----
// Trace (exterior): graph[0],[1] -> common; branch[0..2] -> left; nested leaves split by section index parity;
// graph[6] -> left; tail from 7 split by index parity.
#[test]
fn eb5e0_partition_exterior() {
    let leaf = |id: u32| ViewNode { id, ..Default::default() };
    let mut nested = ViewNode { id: 30, is_branch: true, ..Default::default() };
    nested.children = vec![leaf(31), leaf(32)];
    let mut section = ViewNode { id: 20, is_branch: true, ..Default::default() };
    section.children = vec![nested, leaf(21)];
    let mut branch3 = ViewNode { id: 13, is_branch: true, ..Default::default() };
    branch3.children = vec![section];
    let mut branch2 = ViewNode { id: 12, is_branch: true, ..Default::default() };
    branch2.children = vec![leaf(40), leaf(41), leaf(42)];
    let mut graph = ViewNode { id: 0, is_branch: true, ..Default::default() };
    graph.children = vec![leaf(1), leaf(2), branch2, branch3, leaf(3), leaf(4), leaf(5), leaf(6), leaf(7)];
    let inp = PartitionInput { graph, interior_global: false, graph_is_interior: false, rooms: vec![], extra_objects: vec![], extra_nodes: vec![], has_extra_source: false };
    let mut fx = PartitionFx::default();
    let (left, right, common) = partition(&inp, &mut fx);
    assert_eq!(common, vec![1, 2, 3, 4]);
    // branch leaves 40,41,42 -> left; graph[6]=id5 -> left; tail idx7 id6 odd->left, idx8 id7 even->right
    // section i=0 (even): nested leaves 31,32 -> right; non-branch item 21 -> right (i even)
    assert_eq!(left, vec![40, 41, 42, 5, 6]);
    assert_eq!(right, vec![31, 32, 21, 7]);
}
// Trace: main render with split disabled -> single aef280 of the root, no partition render calls.
#[test]
fn eb5e0_render_no_split() {
    let mut fx = MainViewFx::default();
    let st = MainViewState { split_enabled: false, ..Default::default() };
    render_main_view(Some(1), false, true, &st, &mut fx);
    assert!(fx.log.iter().any(|l| l == "aef280root"));
    assert!(!fx.log.iter().any(|l| l == "renderleft"));
    assert!(fx.log.iter().any(|l| l == "finishiface:1"));
    assert_eq!(fx.log.last().map(|s| s.as_str()), Some("restorehidden"));
}

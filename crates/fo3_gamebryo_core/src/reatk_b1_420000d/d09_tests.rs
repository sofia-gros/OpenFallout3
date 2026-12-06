// Tests for d09 (0x00437dc0), written from the trace before implementation.
// A collector is built from the input (source set, frustum from the input
// planes) and the position is the input position. With a current world
// reference, its world's primary node children are collected when they do
// not answer the skip query. Otherwise the terrain handler runs first, then
// every grid cell contributes its world's primary children (no skip query)
// and its secondary children (the world is re-read; a missing world yields
// no secondary node). When the manager holds more than 6 children, child 6's
// node children are collected. Group links are walked with the pop cursor
// pattern: each reference whose scene is a target contributes its first
// child; the group-data head list is walked the same way afterwards. With
// state present: the scratch is reset, the current selection is wrapped, the
// query point is column 0 of the input rotation scaled by the input reach
// plus the position; a selection failing the query test is dropped; a kept
// selection is tested against the collector; otherwise candidates are walked
// (first flag true only for the first tested candidate) and, when nothing is
// selected, a null test runs with the current first flag. The selection is
// stored back at the end.
use super::*;

fn scene(id: u32) -> SceneNode {
    SceneNode {
        id,
        children: Vec::new(),
        skip: false,
        is_target: false,
    }
}

fn world(primary: Vec<Option<SceneNode>>, secondary: Vec<Option<SceneNode>>) -> WorldNode {
    WorldNode {
        primary: Some(SceneNode {
            id: 0,
            children: primary,
            skip: false,
            is_target: false,
        }),
        secondary: Some(SceneNode {
            id: 0,
            children: secondary,
            skip: false,
            is_target: false,
        }),
    }
}

fn base() -> CollectWorld {
    CollectWorld {
        current_world: None,
        terrain_handler: false,
        grid_extent: 0,
        grid_cells: Vec::new(),
        manager_children: Vec::new(),
        groups: Vec::new(),
        group_head: Vec::new(),
        state: None,
        events: Vec::new(),
        collected: Vec::new(),
    }
}

fn input() -> CollectInput {
    CollectInput {
        pos: (1.0, 2.0, 3.0),
        rot_col0: (1.0, 0.0, 0.0),
        reach: 10.0,
    }
}

#[test]
fn current_world_children_skip_filtered() {
    let mut w = base();
    let mut a = scene(11);
    a.skip = true;
    let mut b = scene(12);
    b.skip = false;
    w.current_world = Some(world(vec![Some(a), None, Some(b)], Vec::new()));
    collect_scene_objects(&mut w, &input());
    assert_eq!(w.collected, vec![12]);
    assert_eq!(w.events, vec!["collect:12".to_string()]);
}

#[test]
fn grid_path_collects_primary_and_secondary() {
    let mut w = base();
    w.terrain_handler = true;
    w.grid_extent = 1;
    w.grid_cells = vec![Some(GridCellW {
        world: Some(world(vec![Some(scene(21))], vec![Some(scene(22))])),
    })];
    collect_scene_objects(&mut w, &input());
    assert_eq!(w.collected, vec![21, 22]);
    assert_eq!(w.events[0], "terrain");
}

#[test]
fn manager_child6_and_group_links() {
    let mut w = base();
    let mut kids: Vec<Option<SceneNode>> = (0..6).map(|_| None).collect();
    let mut holder = scene(60);
    holder.children = vec![Some(scene(61))];
    kids.push(Some(holder));
    w.manager_children = kids;
    let mut target_ref = scene(71);
    target_ref.is_target = true;
    target_ref.children = vec![Some(scene(72))];
    w.groups = vec![vec![Some(target_ref), Some(scene(73))]];
    w.group_head = vec![Some({
        let mut t = scene(81);
        t.is_target = true;
        t.children = vec![Some(scene(82))];
        t
    })];
    collect_scene_objects(&mut w, &input());
    assert_eq!(w.collected, vec![61, 72, 82]);
}

#[test]
fn state_selection_kept_and_tested() {
    let mut w = base();
    w.state = Some(StateModel {
        current: Some(90),
        candidates: Vec::new(),
        query_ok: vec![90],
        stored: None,
    });
    // query point = (1,0,0)*10 + (1,2,3) = (11,2,3); selection passes.
    collect_scene_objects(&mut w, &input());
    let st = w.state.as_ref().unwrap();
    assert_eq!(st.stored, Some(Some(90)));
    assert!(w
        .events
        .contains(&"test_sel:90:first=true".to_string()));
}

#[test]
fn state_candidates_walk_and_null_test() {
    let mut w = base();
    let mut c1 = scene(91);
    c1.id = 91;
    let mut c2 = scene(92);
    c2.id = 92;
    w.state = Some(StateModel {
        current: None,
        candidates: vec![Some(c1), Some(c2)],
        query_ok: vec![91],
        stored: None,
    });
    collect_scene_objects(&mut w, &input());
    let st = w.state.as_ref().unwrap();
    assert_eq!(st.stored, Some(Some(91)));
    assert!(w.events.contains(&"test_sel:91:first=true".to_string()));
    assert!(!w.events.iter().any(|e| e.starts_with("test_null")));
}

#[test]
fn state_no_candidates_runs_null_test() {
    let mut w = base();
    w.state = Some(StateModel {
        current: None,
        candidates: Vec::new(),
        query_ok: Vec::new(),
        stored: None,
    });
    collect_scene_objects(&mut w, &input());
    assert!(w.events.contains(&"test_null:first=true".to_string()));
    let st = w.state.as_ref().unwrap();
    assert_eq!(st.stored, Some(None));
}

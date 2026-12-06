// Tests for d05 (0x00436b40), written from the trace before implementation.
// Interior arm: child-7 items that exist and are not terrain get cull 0 only
// (no multi-bound reset). Exterior arm: the terrain manager is reset, each
// grid cell's child-7 items get reset + cull 0, and with the landscape flag
// the child-2 items get cull 0 only. The checked slot-6 object's node items
// get cull 0. With a portal graph: occluders are cleared; a non-empty room
// list with the rooms flag resets each room (cull 3, frustum 0), clears its
// portals (and disables portal properties) and its occluders. Water groups
// and the default group cull the first child when it matches the kind test.
use super::*;

fn mb(id: u32, terrain: bool) -> Option<MbNode> {
    Some(MbNode {
        id,
        is_terrain: terrain,
    })
}

fn base() -> CullWorld {
    CullWorld {
        interior: None,
        terrain_present: false,
        grid_extent: 0,
        grid_cells: Vec::new(),
        slot6_node: None,
        portal_graph: false,
        occluders: Vec::new(),
        rooms: Vec::new(),
        water_groups: None,
        water_default: None,
        events: Vec::new(),
    }
}

#[test]
fn interior_arm_culls_non_terrain_only() {
    let mut w = base();
    w.interior = Some(NodeList {
        items: vec![mb(1, false), mb(2, true), None, mb(3, false)],
    });
    reset_cull_results(&mut w, false, false);
    assert_eq!(w.events, vec!["cull0:1".to_string(), "cull0:3".to_string()]);
}

#[test]
fn exterior_arm_resets_and_landscape_culls() {
    let mut w = base();
    w.terrain_present = true;
    w.grid_extent = 1;
    w.grid_cells = vec![Some(GridCell {
        child7: Some(NodeList {
            items: vec![mb(5, false)],
        }),
        child2: Some(NodeList {
            items: vec![mb(6, false), None],
        }),
    })];
    reset_cull_results(&mut w, true, false);
    assert_eq!(
        w.events,
        vec![
            "terrain_reset".to_string(),
            "reset_mb:5".to_string(),
            "cull0:5".to_string(),
            "cull0:6".to_string(),
        ]
    );
}

#[test]
fn portal_rooms_and_water() {
    let mut w = base();
    w.portal_graph = true;
    w.occluders = vec![Some(7), None, Some(8)];
    w.rooms = vec![Some(Room {
        id: 20,
        portals: vec![
            Some(Portal {
                id: 21,
                has_property: true,
            }),
            None,
        ],
        occluders: vec![Some(22)],
    })];
    w.water_groups = Some(vec![vec![WaterItem {
        first_child: Some(30),
        is_kind: true,
    }]]);
    w.water_default = Some(vec![WaterItem {
        first_child: Some(31),
        is_kind: false,
    }]);
    reset_cull_results(&mut w, false, true);
    assert_eq!(
        w.events,
        vec![
            "occ_clear:7".to_string(),
            "occ_clear:8".to_string(),
            "reset_mb:20".to_string(),
            "room_cull3:20".to_string(),
            "room_frustum0:20".to_string(),
            "portal_clear:21".to_string(),
            "prop_off:21".to_string(),
            "occ_clear:22".to_string(),
            "cull0:30".to_string(),
        ]
    );
}

#[test]
fn rooms_skipped_without_flag_or_when_empty() {
    let mut w = base();
    w.portal_graph = true;
    w.rooms = vec![Some(Room {
        id: 20,
        portals: Vec::new(),
        occluders: Vec::new(),
    })];
    reset_cull_results(&mut w, false, false);
    assert!(w.events.is_empty());
}

//! 0x004f8e60 trace-only expectations.
use fo3_gamebryo_core::reatk_b1_e0000f::m03::*;

fn st(t: u8) -> ModelState {
    ModelState { form_type: t, has_biped: false, has_anim: false, has_3d: false, is_actor: false,
        files: Vec::new(), model_path: None, skins: Vec::new(), base_replace: false,
        events: Vec::new(), built_paths: Vec::new() }
}

#[test]
fn npc_type_with_biped_replaces_and_skips_base() {
    let mut s = st(0x2a); s.has_biped = true; s.base_replace = false;
    assert!(replace_model(&mut s));
    assert_eq!(s.events, vec!["npc_replace"]);
}

#[test]
fn npc_type_without_biped_still_true() {
    let mut s = st(0x2a);
    assert!(replace_model(&mut s));
    assert!(s.events.is_empty());
}

#[test]
fn other_type_falls_to_base_replace() {
    let mut s = st(0x10); s.base_replace = true; s.has_anim = true;
    assert!(replace_model(&mut s));
    assert_eq!(s.events, vec!["reset_transforms", "base_replace"]);
}

#[test]
fn creature_without_3d_is_true_without_files() {
    let mut s = st(0x2b); s.base_replace = false;
    assert!(replace_model(&mut s));
    assert!(s.events.is_empty());
}

#[test]
fn creature_file_loop_builds_path_and_attaches_node() {
    let mut s = st(0x2b); s.has_3d = true; s.is_actor = true;
    s.model_path = Some("creatures\\dog\\body.nif".into());
    s.files = vec![FileEntry { empty: false, item: "skin1.nif".into() }];
    s.skins = vec![Skin { loaded: true, morpher: false, skinned: false, skeleton: false, parent: false }];
    assert!(replace_model(&mut s));
    assert_eq!(s.built_paths, vec!["creatures\\dog\\skin1.nif".to_string()]);
    assert_eq!(s.events, vec!["current_package", "prepare_worn", "clone", "attach_node"]);
}

#[test]
fn creature_skinned_with_parent_attaches_to_parent_then_skeleton() {
    let mut s = st(0x2b); s.has_3d = true;
    s.model_path = Some("a\\b.nif".into());
    s.files = vec![FileEntry { empty: false, item: "s.nif".into() }];
    s.skins = vec![Skin { loaded: true, morpher: true, skinned: true, skeleton: true, parent: true }];
    assert!(replace_model(&mut s));
    assert_eq!(s.events, vec!["prepare_worn", "deep_copy", "attach_child_parent", "attach_to_skeleton"]);
}

#[test]
fn creature_skinned_without_parent_attaches_to_skeleton_parent() {
    let mut s = st(0x2b); s.has_3d = true;
    s.model_path = Some("a\\b.nif".into());
    s.files = vec![FileEntry { empty: false, item: "s.nif".into() }];
    s.skins = vec![Skin { loaded: true, morpher: false, skinned: true, skeleton: true, parent: false }];
    assert!(replace_model(&mut s));
    assert_eq!(s.events, vec!["prepare_worn", "clone", "attach_child_skel_parent", "attach_to_skeleton"]);
}

#[test]
fn creature_empty_entry_stops_loop_and_unloaded_skin_skipped() {
    let mut s = st(0x2b); s.has_3d = true;
    s.model_path = Some("a\\b.nif".into());
    s.files = vec![
        FileEntry { empty: false, item: "x.nif".into() },
        FileEntry { empty: true, item: "y.nif".into() },
        FileEntry { empty: false, item: "z.nif".into() },
    ];
    s.skins = vec![Skin { loaded: false, morpher: false, skinned: false, skeleton: false, parent: false }];
    assert!(replace_model(&mut s));
    assert_eq!(s.built_paths.len(), 1);
    assert_eq!(s.events, vec!["prepare_worn"]);
}

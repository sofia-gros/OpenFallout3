//! Cell list sweeps: delivery, actor processing, seen counting,
//! fade updates and exclusions (addresses in MAPPING.md).

/// A named lock trace helper shared by the sweep drafts: the body
/// pattern is lock-acquire, walk, then `--count == 0` release.
pub fn lock_release_events(count_before: i32) -> Vec<String> {
    let mut ev = vec!["lock".to_string()];
    if count_before - 1 == 0 { ev.push("release".into()); }
    ev
}

/// 0x004d6d10: delivers the cell's items to a target. A null target
/// or a target whose type field differs from the global token seam
/// returns before locking. Under the lock, items whose flag bits 5
/// and 11 are both clear and whose info type passes (type != 0x1e
/// via the type gate seam, or type == 0x1e with info flag bit 1)
/// are delivered with their extra count, then refreshed.
pub struct DeliverItem { pub flags: u32, pub info_type: u8, pub info_flag_bit1: bool, pub gate: bool, pub extra_count: i32 }
pub fn deliver_to_target(target: Option<i32>, token: i32, items: &[Option<DeliverItem>]) -> Vec<String> {
    match target { Some(t) if t == token => {}, _ => return Vec::new() }
    let mut ev = vec!["lock".to_string()];
    for item in items.iter().flatten() {
        if ((item.flags >> 5) & 1) == 0 && ((item.flags >> 11) & 1) == 0 {
            let ok = if item.info_type != 0x1e { item.gate } else { item.info_flag_bit1 };
            if ok {
                ev.push(format!("deliver:{}", item.extra_count));
                ev.push("refresh-item".into());
            }
        }
    }
    ev.push("unlock-maybe".into());
    ev
}

/// 0x004d6f30: for each node in the cell array: skip nulls; when
/// the node's reference is an actor with a live, non-dead process,
/// the node is not hidden and the reference seam is clear, run the
/// process seam with mode 2.
pub struct ActorNode { pub is_actor: bool, pub process_active: bool, pub process_dead: bool, pub hidden: bool, pub seam_clear: bool, pub has_ref: bool }
pub fn process_cell_actors(nodes: &[Option<ActorNode>]) -> Vec<String> {
    let mut ev = Vec::new();
    for node in nodes.iter().flatten() {
        if node.has_ref && node.is_actor && node.process_active && !node.process_dead && !node.hidden && node.seam_clear {
            ev.push("process:2".into());
        }
    }
    ev
}

/// Seen-data probe for 0x004d7c50: returns, for a branch context,
/// whether the (x, y) sample counts. The body has two near-identical
/// branches (interior via the parent cell's seen-data lookup, and
/// exterior via world cells where a cell flag bit 0 also counts).
/// The four samples are: base (x,y); the y-neighbour (x,0) when
/// y == 15 else (x,y+1); the x-neighbour (0,y) when x == 15 else
/// (x+1,y); and the diagonal chosen by the crossed flags.
pub struct SeenProbe {
    pub base: bool, pub next_y_same: bool, pub next_y_cross: bool,
    pub next_x_same: bool, pub next_x_cross: bool,
    pub diag_cross: bool, pub diag_y: bool, pub diag_x: bool, pub diag_base: bool,
}
pub fn count_seen(x: i32, y: i32, p: &SeenProbe) -> i32 {
    let mut count = 0;
    if p.base { count += 1; }
    let crossed_y = y == 15;
    if crossed_y { if p.next_y_cross { count += 1; } } else if p.next_y_same { count += 1; }
    let crossed_x = x == 15;
    if crossed_x { if p.next_x_cross { count += 1; } } else if p.next_x_same { count += 1; }
    if crossed_y {
        if crossed_x { if p.diag_cross { count += 1; } }
        else if p.diag_y { count += 1; }
    } else if crossed_x {
        if p.diag_x { count += 1; }
    } else if p.diag_base { count += 1; }
    count
}

/// 0x004d7c50 entry: the interior branch derives the grid from
/// (coord - 2048) >> 12, the exterior branch from coord >> 12; a
/// missing player cell returns 0 and a missing world returns the
/// count so far (0). Modelled by `count_seen` plus this wrapper.
pub fn seen_count_for(has_cell: bool, has_world: bool, interior: bool, x: i32, y: i32, p: &SeenProbe) -> i32 {
    if !has_cell { return 0; }
    if !interior && !has_world { return 0; }
    count_seen(x, y, p)
}

/// 0x004d8360: under the lock, for each reference: resolve its 3D
/// root (the thread-cached pair when the reference matches the
/// cache seam, else the loaded data's root); when the root's
/// predicate passes, set flag 0x4000 and both fade values to 1.0
/// and run the fade seam. Unlock at the end.
pub struct FadeRef { pub root_pred: bool, pub has_root: bool }
pub fn fade_cell_refs(refs: &[Option<FadeRef>]) -> Vec<String> {
    let mut ev = vec!["lock".to_string()];
    for r in refs.iter().flatten() {
        if r.has_root && r.root_pred {
            ev.push("set-fade".into());
        }
    }
    ev.push("unlock".into());
    ev
}

/// 0x004d8650: two identical walks selected by the flag: for each
/// item with a sub-object whose flag bit 1 is set and whose virtual
/// getter returns non-null, fetch the result through the second
/// virtual and consume it with consumer 1 (flag set) or consumer 2
/// (flag clear). The lock release follows the --refs pattern.
pub struct ConsumeItem { pub bit1: bool, pub getter_ok: bool }
pub fn consume_cell_items(flag: bool, items: &[Option<ConsumeItem>]) -> Vec<String> {
    let mut ev = vec!["lock".to_string()];
    for item in items.iter().flatten() {
        if item.bit1 && item.getter_ok {
            ev.push(if flag { "consume:1".into() } else { "consume:2".into() });
        }
    }
    ev.push("unlock-maybe".into());
    ev
}

/// 0x004d8740: under the lock, walks the reference list skipping
/// nulls and the player token seam; resolves each object (the
/// cached pair for the cached-reference token seam, else the
/// loaded object); when its fade node exists and (type == 6 or
/// value > 599.9) it sets flag 0x4000, both alphas to 1.0 and runs
/// the fade seam. Afterwards writes the five state fields in body
/// order (float seam, true, false, false, true) and unlocks.
pub struct FadeEntry { pub is_player: bool, pub has_object: bool, pub fade_type: Option<i32>, pub fade_value: f32 }
pub fn update_cell_fades(entries: &[Option<FadeEntry>]) -> Vec<String> {
    let mut ev = vec!["lock".to_string()];
    for e in entries.iter().flatten() {
        if e.is_player { continue; }
        if !e.has_object { continue; }
        if let Some(t) = e.fade_type {
            if t == 6 || e.fade_value > 599.9 { ev.push("set-fade".into()); }
        }
    }
    ev.push("state:float".into());
    ev.push("state:true".into());
    ev.push("state:false".into());
    ev.push("state:false".into());
    ev.push("state:true".into());
    ev.push("unlock".into());
    ev
}

/// 0x004d8b70: walks the list; a null item breaks the walk (the
/// body tests the item, not the node). Excluded references and
/// kind 0x1c bases are skipped; the flag byte (flags >> 6) bit 0
/// must be set; the scene seam must return non-null, then the
/// update seam runs with (scene, true, true, true) — the scene
/// seam is called twice per qualifying item in the body.
pub struct SceneRef { pub excluded: bool, pub base_kind: u8, pub flags: u32 }
pub fn update_scene_refs(items: &[Option<SceneRef>], scene_ok: bool) -> Vec<String> {
    let mut ev = Vec::new();
    for item in items {
        let item = match item { Some(i) => i, None => break };
        if item.excluded { continue; }
        if item.base_kind == 0x1c { continue; }
        let shifted = (item.flags >> 6) as u8;
        if (shifted & 1) == 0 { continue; }
        if !scene_ok { continue; }
        ev.push("scene-update".into());
    }
    ev
}

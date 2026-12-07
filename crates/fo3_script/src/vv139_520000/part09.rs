//! Part 09: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x005290c0 (canon 24837-25137): start waiting. The package is
// extracted (failure -> false). With a cast actor and a package: when
// the package is current or the holder's (second check only when the
// first fails), type 2 sets waiting (true) and the process package
// state 2; types 7 or 1 set waiting (true) only; other types print
// the not-follow line. A non-current package prints the not-current
// line with the actor name. The package type is a field read at each
// comparison.
// ---------------------------------------------------------------------------

pub fn start_waiting(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    current_package: &mut dyn FnMut(usize) -> Option<usize>,
    holder_package: &mut dyn FnMut(usize) -> Option<usize>,
    package_type: &mut dyn FnMut(usize) -> i32,
    set_waiting: &mut dyn FnMut(usize, bool),
    process_of: &mut dyn FnMut(usize) -> usize,
    set_package_state: &mut dyn FnMut(usize, i32),
    error_print: &mut dyn FnMut(String),
    editor_id: &mut dyn FnMut(usize) -> String,
    actor_name: &mut dyn FnMut(usize) -> String,
) -> bool {
    let mut package: Option<usize> = None;
    if !extract(&mut package) {
        return false;
    }
    if let (Some(actor), Some(package_id)) = (cast_actor(), package) {
        let is_current = current_package(actor) == Some(package_id)
            || holder_package(actor) == Some(package_id);
        if is_current {
            if package_type(package_id) == 2 {
                set_waiting(package_id, true);
                let process = process_of(actor);
                set_package_state(process, 2);
            } else if package_type(package_id) == 7 || package_type(package_id) == 1 {
                set_waiting(package_id, true);
            } else {
                let editor = editor_id(package_id);
                error_print(format!("PACKAGES: Package {} is not a follow or an escort. ", editor));
            }
        } else {
            let editor = editor_id(package_id);
            let name = actor_name(actor);
            error_print(format!("PACKAGES: Package {} is not  {} current package", editor, name));
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00531850 (canon 7421-7721): set the view position. When the
// parameter info exists, two floats are extracted (failure -> false);
// without it both stay 0.0f. The manager's object is fetched; when it
// exists, the two globals take the floats in order, the player is
// refreshed when the renderer flag 6 is clear, and the object apply
// runs with the player's node (argument 1).
// ---------------------------------------------------------------------------

pub fn set_view_position(
    has_params: bool,
    extract: &mut dyn FnMut(&mut f32, &mut f32) -> bool,
    manager_object: &mut dyn FnMut() -> Option<usize>,
    globals: &mut [f32; 2],
    renderer_flag6: bool,
    player_refresh: &mut dyn FnMut(),
    player_node: &mut dyn FnMut(i32) -> usize,
    apply: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut a = 0.0f32;
    let mut b = 0.0f32;
    if has_params && !extract(&mut a, &mut b) {
        return false;
    }
    if let Some(obj) = manager_object() {
        globals[0] = a;
        globals[1] = b;
        if !renderer_flag6 {
            player_refresh();
        }
        let node = player_node(1);
        apply(obj, node);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052e4f0 (canon 2085-2386): process stop hook. The object is
// dereferenced unconditionally (a missing object traps, as in canon).
// When its check slot passes and its process field exists, the
// process stop runs with 0. The map apply (0x73) always runs after.
// ---------------------------------------------------------------------------

pub fn process_stop_hook(
    object: Option<usize>,
    check: &mut dyn FnMut(usize) -> bool,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    process_stop: &mut dyn FnMut(usize, i32),
    map_apply: &mut dyn FnMut(usize, i32),
) {
    let obj = object.expect("canon dereferences the object");
    if check(obj) {
        if let Some(process) = process_of(obj) {
            process_stop(process, 0);
        }
    }
    map_apply(obj, 0x73);
}

// ---------------------------------------------------------------------------
// 0x0052a970 (canon 22856-23160): set a target value pair. Two ints
// are extracted (failure -> false). When the object is not the player
// (compared first) and exists, its cast actor with a process takes
// the process target, which receives (a, (float)b) when present.
// ---------------------------------------------------------------------------

pub fn set_target_pair(
    extract: &mut dyn FnMut(&mut i32, &mut i32) -> bool,
    object: Option<usize>,
    player: usize,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    target_of: &mut dyn FnMut(usize) -> Option<usize>,
    apply: &mut dyn FnMut(usize, i32, f32),
) -> bool {
    let mut a = 0i32;
    let mut b = 0i32;
    if !extract(&mut a, &mut b) {
        return false;
    }
    if object != Some(player) {
        if let Some(obj) = object {
            if let Some(actor) = cast_actor(obj) {
                if let Some(process) = process_of(actor) {
                    if let Some(target) = target_of(process) {
                        apply(target, a, b as f32);
                    }
                }
            }
        }
    }
    true
}

//! Part 23: the path report body.

// ---------------------------------------------------------------------------
// 0x0053be90 (canon 45165-45787): show the path to a reference. Three
// ints are extracted (failure -> false; only the first is used, as a
// boolean argument). The path build runs from the player's location
// to the reference's location. On success, each space in order
// prints its worldspace/interior line, is validated (both endpoint
// locations on a navmesh, the detailed build succeeding, and every
// detail flag zero), prints the failure lines when invalid, the
// travel distance from the previous point (or the start), and the
// activate line with the -Locked / -Disabled / -MinUse suffixes
// accumulated from the reference and its aux base. After the loop the
// canon body contains a second, trailing block written against the
// post-loop index (equal to the space count) that repeats the space
// line for that index, validates against the reference location,
// prints the goal failure lines, the remaining distance, the total
// distance and estimated time (path length divided by the player
// speed, divided by 3600.0 in double, scaled by the global value),
// and submits the drawn line (player to first entry, or to the
// reference when empty) with the float 30.0 verified in the binary.
// The trailing block is implemented exactly as written in canon,
// including its post-loop index; the constant point (1, 0, 1) read
// from the binary is passed to the line draw. On build failure the
// no-path line prints. All formats read from the binary.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn show_path(
    extract: &mut dyn FnMut(&mut i32, &mut i32, &mut i32) -> bool,
    reference: Option<usize>,
    player: usize,
    build_path: &mut dyn FnMut(usize, usize, bool) -> bool,
    loc_from_ref: &mut dyn FnMut(usize) -> usize,
    loc_from_parts: &mut dyn FnMut([f32; 3], usize, usize) -> usize,
    space_count: &mut dyn FnMut() -> u32,
    space_has_world: &mut dyn FnMut(u32) -> bool,
    space_world: &mut dyn FnMut(u32) -> usize,
    space_cell: &mut dyn FnMut(u32) -> usize,
    entry_ref: &mut dyn FnMut(u32) -> usize,
    entry_position: &mut dyn FnMut(u32) -> [f32; 3],
    editor_id: &mut dyn FnMut(usize) -> String,
    form_id: &mut dyn FnMut(usize) -> u32,
    ref_position: &mut dyn FnMut(usize) -> [f32; 3],
    ref_scene_position: &mut dyn FnMut(usize) -> [f32; 3],
    is_on_navmesh: &mut dyn FnMut(usize, i32) -> bool,
    loc_point: &mut dyn FnMut(usize) -> [f32; 3],
    loc_navmesh: &mut dyn FnMut(usize) -> usize,
    detailed_build: &mut dyn FnMut([f32; 3], usize, [f32; 3], usize, bool) -> Option<Vec<i32>>,
    start_point: &mut dyn FnMut() -> [f32; 3],
    finish_point: &mut dyn FnMut() -> [f32; 3],
    path_length: &mut dyn FnMut() -> f32,
    list_empty: &mut dyn FnMut() -> bool,
    aux_of: &mut dyn FnMut(usize) -> usize,
    aux_base: &mut dyn FnMut(usize) -> usize,
    locked_state: &mut dyn FnMut(usize) -> Option<bool>,
    is_disabled: &mut dyn FnMut(usize) -> bool,
    extra_check: &mut dyn FnMut(usize) -> bool,
    player_speed: &mut dyn FnMut() -> f32,
    global_value: &mut dyn FnMut(i32) -> f32,
    draw_line: &mut dyn FnMut([f32; 3], [f32; 3], i32) -> usize,
    submit: &mut dyn FnMut(usize, f32),
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut out_a = 0i32;
    let mut out_b = 0i32;
    let mut aim = 0i32;
    if !extract(&mut out_a, &mut out_b, &mut aim) {
        return false;
    }
    let _ = (out_b, aim);
    let reference_id = reference.expect("canon builds a location from the reference");
    let from = loc_from_ref(player);
    let to = loc_from_ref(reference_id);
    if build_path(from, to, out_a != 0) {
        let count = space_count();
        for i in 0..count {
            print_space_line(i, space_has_world, space_world, space_cell, editor_id, form_id, print_line);
            let shell = if i == 0 {
                loc_from_ref(player)
            } else {
                let position = entry_position(i - 1);
                let cell = space_cell(i);
                let world = space_world(i);
                loc_from_parts(position, cell, world)
            };
            let entry = entry_ref(i);
            let scene_position = ref_scene_position(entry);
            let cell = space_cell(i);
            let world = space_world(i);
            let goal = loc_from_parts(scene_position, cell, world);
            let mut valid = true;
            if !is_on_navmesh(shell, 0) {
                valid = false;
            } else if !is_on_navmesh(goal, 0) {
                valid = false;
            } else {
                let from_point = loc_point(shell);
                let from_mesh = loc_navmesh(shell);
                let to_point = loc_point(goal);
                let to_mesh = loc_navmesh(goal);
                match detailed_build(from_point, from_mesh, to_point, to_mesh, out_a != 0) {
                    None => valid = false,
                    Some(flags) => {
                        for flag in flags {
                            if flag != 0 {
                                valid = false;
                            }
                        }
                    }
                }
            }
            if !valid {
                if i > 0 {
                    let previous = entry_ref(i - 1);
                    let current = entry_ref(i);
                    print_line(format!(
                        "Could not find navmesh path from Door {} (0x{:08x}) to Door {} (0x{:08x})",
                        editor_id(previous),
                        form_id(previous),
                        editor_id(current),
                        form_id(current)
                    ));
                } else {
                    let current = entry_ref(i);
                    print_line(format!(
                        "Could not find navmesh path from the Start to Door {} (0x{:08x})",
                        editor_id(current),
                        form_id(current)
                    ));
                }
                print_line("Make sure that the navmeshes on the way are finalized and connected".to_string());
            }
            let travel = if i > 0 {
                let previous_position = entry_position(i - 1);
                let current = entry_ref(i);
                let target = ref_position(current);
                length(previous_position, target)
            } else {
                let start = start_point();
                let current = entry_ref(i);
                let target = ref_position(current);
                length(start, target)
            };
            print_line(format!("Travel {:.6} units", travel as f64));
            let refr = entry_ref(i);
            let aux = aux_of(refr);
            let mut suffix = String::new();
            if locked_state(refr).is_some() {
                let locked = locked_state(refr)
                    .expect("canon re-reads the lock getter for the locked check");
                if locked {
                    suffix.push_str("-Locked");
                }
            }
            if is_disabled(refr) || is_disabled(aux_base(aux)) {
                suffix.push_str("-Disabled");
            }
            if extra_check(refr) || extra_check(aux_base(aux)) {
                suffix.push_str("-MinUse");
            }
            print_line(format!(
                "Activate Door {} ({:08x}) ({})",
                editor_id(refr),
                form_id(refr),
                suffix
            ));
        }
        // Trailing block, written in canon against the post-loop index.
        let i = count;
        print_space_line(i, space_has_world, space_world, space_cell, editor_id, form_id, print_line);
        let current_loc = if i == 0 {
            loc_from_ref(player)
        } else {
            let position = entry_position(i - 1);
            let cell = space_cell(i);
            let world = space_world(i);
            loc_from_parts(position, cell, world)
        };
        let goal_loc = loc_from_ref(reference_id);
        let mut valid = true;
        if !is_on_navmesh(current_loc, 0) {
            valid = false;
        } else if !is_on_navmesh(goal_loc, 0) {
            valid = false;
        } else {
            let from_point = loc_point(current_loc);
            let from_mesh = loc_navmesh(current_loc);
            let to_point = loc_point(goal_loc);
            let to_mesh = loc_navmesh(goal_loc);
            if detailed_build(from_point, from_mesh, to_point, to_mesh, out_a != 0).is_none() {
                valid = false;
            }
        }
        if !valid {
            if i > 0 {
                print_line("Could not find navmesh path from Door %s (0x%08x) to Goal".to_string());
            } else {
                print_line("Could not find navmesh path from the Start to Goal".to_string());
            }
            print_line("Make sure that the navmeshes on the way are finalized and connected".to_string());
        }
        let remaining = if list_empty() {
            let start = start_point();
            let finish = finish_point();
            length(start, finish)
        } else {
            let position = entry_position(i - 1);
            let finish = finish_point();
            length(position, finish)
        };
        print_line(format!("Travel {:.6} units", remaining as f64));
        let total = path_length();
        let reader = global_value(58);
        let mut ratio = total / player_speed();
        ratio = (ratio as f64 / 3600.0) as f32;
        ratio = reader * ratio;
        print_line(format!("--Total distance: {:.0} units.", total as f64));
        print_line(format!("--Estimated Travel Time: {:.2} game hours.", ratio as f64));
        let player_position = ref_position(player);
        if !list_empty() {
            let first = entry_ref(0);
            let target = ref_position(first);
            let line = draw_line(player_position, target, 1);
            submit(line, 30.0);
        } else {
            let target = ref_position(reference_id);
            let line = draw_line(player_position, target, 1);
            submit(line, 30.0);
        }
    } else {
        print_line("No Path found.".to_string());
    }
    true
}

fn length(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    ((dx * dx + dy * dy + dz * dz) as f64).sqrt() as f32
}

#[allow(clippy::too_many_arguments)]
fn print_space_line(
    i: u32,
    space_has_world: &mut dyn FnMut(u32) -> bool,
    space_world: &mut dyn FnMut(u32) -> usize,
    space_cell: &mut dyn FnMut(u32) -> usize,
    editor_id: &mut dyn FnMut(usize) -> String,
    form_id: &mut dyn FnMut(usize) -> u32,
    print_line: &mut dyn FnMut(String),
) {
    if space_has_world(i) {
        let world = space_world(i);
        print_line(format!("Worldspace {} ({:08x})", editor_id(world), form_id(world)));
    } else {
        let cell = space_cell(i);
        print_line(format!("Interior cell {} ({:08x})", editor_id(cell), form_id(cell)));
    }
}

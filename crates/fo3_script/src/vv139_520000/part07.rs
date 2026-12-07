//! Part 07: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x005269a0 (canon 29321-29599): draw the bound cross. With an
// object: the radius starts at 10.0f; when the object's node exists
// (getter evaluated twice in canon), half the bound radius replaces
// it only when smaller. Six points and six colours are built (flags
// alternate true/false starting true, every colour is (1,1,0,1), the
// points are the axis endpoints at the radius), the lines object is
// created with (6, points, colours, 0, 1, 0, flags), its position
// field takes the object's position, and it is submitted with 20.0f.
// ---------------------------------------------------------------------------

pub fn draw_bound_cross(
    object: Option<usize>,
    node_of: &mut dyn FnMut(usize) -> Option<usize>,
    bound_radius: &mut dyn FnMut(usize) -> f32,
    position_of: &mut dyn FnMut(usize) -> [f32; 3],
    create_lines: &mut dyn FnMut(&[[f32; 3]; 6], &[[f32; 4]; 6], &[bool; 6]) -> usize,
    set_lines_position: &mut dyn FnMut(usize, [f32; 3]),
    submit: &mut dyn FnMut(usize, f32),
) -> bool {
    if let Some(obj) = object {
        let mut radius = 10.0f32;
        if node_of(obj).is_some() {
            let node = node_of(obj).expect("checked above");
            let half = bound_radius(node) * 0.5;
            if half < 10.0 {
                radius = half;
            }
        }
        let r = radius;
        let points: [[f32; 3]; 6] = [
            [-r, 0.0, 0.0],
            [r, 0.0, 0.0],
            [0.0, -r, 0.0],
            [0.0, r, 0.0],
            [0.0, 0.0, -r],
            [0.0, 0.0, r],
        ];
        let colours: [[f32; 4]; 6] = [[1.0, 1.0, 0.0, 1.0]; 6];
        let flags: [bool; 6] = [true, false, true, false, true, false];
        let lines = create_lines(&points, &colours, &flags);
        let position = position_of(obj);
        set_lines_position(lines, position);
        submit(lines, 20.0);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00532e20 (canon 27024-27303): remove an actor effect. The item is
// extracted (failure -> false). With an object that casts to an
// actor: a successful removal sets the result to 1.0 and prints the
// removed line; a failed one prints the not-found line. The item name
// uses the guarded name getter (null name reads as the empty string).
// String contents read from the binary.
// ---------------------------------------------------------------------------

pub fn remove_actor_effect(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    remove_effect: &mut dyn FnMut(usize, usize) -> bool,
    item_name: &mut dyn FnMut(usize) -> Option<String>,
    actor_name: &mut dyn FnMut(usize) -> String,
    print_line: &mut dyn FnMut(String),
    result: &mut f64,
) -> bool {
    let mut item: Option<usize> = None;
    if !extract(&mut item) {
        return false;
    }
    if let Some(obj) = object {
        if let Some(actor) = cast_actor(obj) {
            let item_id = item.expect("canon dereferences the item");
            if remove_effect(actor, item_id) {
                *result = 1.0;
                let name = item_name(item_id).unwrap_or_default();
                let owner = actor_name(actor);
                print_line(format!("Actor Effect '{}' removed from {}", name, owner));
            } else {
                let name = item_name(item_id).unwrap_or_default();
                let owner = actor_name(actor);
                print_line(format!("Actor Effect '{}' not found in {}", name, owner));
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00533300 (canon 44559-44841): show quest variables and state. The
// quest is extracted (failure -> false). With a quest whose script
// exists: an empty variable list prints the no-variables line with
// the quest's own name (the variable lines use the script's name);
// otherwise the list is walked while locals exist and the cursor has
// an item (advancing before the checks): a known variable prints its
// encoded id form, a typed variable prints the integer form, and the
// rest print the float form — the script name getter runs for every
// line. After the walk (or the empty message) the state block prints:
// the header, the running line (Yes/No), the current stage and the
// priority. String contents read from the binary.
// ---------------------------------------------------------------------------

pub struct QuestVariable {
    pub id: u32,
    pub kind: u8,
    pub name: String,
}

pub struct QuestListNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn show_quest_state(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    script_of: &mut dyn FnMut(usize) -> Option<usize>,
    locals_of: &mut dyn FnMut(usize) -> Option<usize>,
    list_nodes: &[QuestListNode],
    list_head: &mut dyn FnMut(usize) -> usize,
    variables: &[QuestVariable],
    script_name: &mut dyn FnMut(usize) -> String,
    quest_name: &mut dyn FnMut(usize) -> String,
    has_variable: &mut dyn FnMut(usize, u32) -> bool,
    variable_value: &mut dyn FnMut(usize, u32, i32) -> f64,
    encode_id: &mut dyn FnMut(&mut u32, &mut f64),
    is_running: &mut dyn FnMut(usize) -> bool,
    current_stage: &mut dyn FnMut(usize) -> i32,
    priority: &mut dyn FnMut(usize) -> i32,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut quest: Option<usize> = None;
    if !extract(&mut quest) {
        return false;
    }
    if let Some(quest_id) = quest {
        if let Some(script) = script_of(quest_id) {
            let locals = locals_of(quest_id);
            let head = list_head(script);
            if list_nodes[head].next.is_none() && list_nodes[head].item.is_none() {
                let name = quest_name(quest_id);
                print_line(format!("No script variables on quest {}", name));
            } else {
                let mut cursor = Some(head);
                while locals.is_some() {
                    let current = match cursor {
                        Some(c) => c,
                        None => break,
                    };
                    let item = match list_nodes[current].item {
                        Some(i) => i,
                        None => break,
                    };
                    cursor = list_nodes[current].next;
                    let variable = &variables[item];
                    let locals_id = locals.expect("checked above");
                    if has_variable(locals_id, variable.id) {
                        let mut id = 0u32;
                        let mut encoded = variable_value(locals_id, variable.id, 0);
                        encode_id(&mut id, &mut encoded);
                        let name = script_name(script);
                        print_line(format!("{}->{} = ({:08X})", name, variable.name, id));
                    } else if variable.kind != 0 {
                        let name = script_name(script);
                        let value = variable_value(locals_id, variable.id, 0) as i32;
                        print_line(format!("{}->{} = {}", name, variable.name, value));
                    } else {
                        let name = script_name(script);
                        let value = variable_value(locals_id, variable.id, 0);
                        print_line(format!("{}->{} = {:.4}", name, variable.name, value));
                    }
                }
            }
        }
        print_line("--- Quest state -----------------------------".to_string());
        let running = if is_running(quest_id) { "Yes" } else { "No" };
        print_line(format!("Running?       {}", running));
        let stage = current_stage(quest_id);
        print_line(format!("Current stage: {}", stage));
        let priority_value = priority(quest_id);
        print_line(format!("Priority:      {}", priority_value));
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052ce20 (canon 11-294): run the process start. When the object's
// check slot passes and the other object exists, its start worker
// runs. The object itself is dereferenced unconditionally (a missing
// object traps, as in canon).
// ---------------------------------------------------------------------------

pub fn start_process(
    object: Option<usize>,
    check: &mut dyn FnMut(usize) -> bool,
    other_of: &mut dyn FnMut(usize) -> Option<usize>,
    start: &mut dyn FnMut(usize),
) -> bool {
    let obj = object.expect("canon dereferences the object");
    if check(obj) {
        if let Some(other) = other_of(obj) {
            start(other);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005222e0 (canon 50746-51037): restore a value toward the global
// threshold. When the object exists and its actor check passes, the
// value for the player is read; when it is below the threshold (a
// runtime global read as a seam input), the setter runs with the
// difference narrowed to float.
// ---------------------------------------------------------------------------

pub fn restore_toward_threshold(
    object: Option<usize>,
    player: usize,
    threshold: i32,
    is_actor: &mut dyn FnMut(usize) -> bool,
    get_value: &mut dyn FnMut(usize, usize, i32) -> i32,
    set_value: &mut dyn FnMut(usize, usize, f32),
) -> bool {
    if let Some(obj) = object {
        if is_actor(obj) {
            let value = get_value(obj, player, 0);
            if value < threshold {
                set_value(obj, player, (threshold - value) as f32);
            }
        }
    }
    true
}

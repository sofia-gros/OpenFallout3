//! Part 08: next canon bodies in size order.

// ---------------------------------------------------------------------------
// Shared variable-printing walk used by the 0x00532f00 body (the
// helper is defined inside the same canon excerpt): an empty list
// prints the no-variables line; otherwise the walk runs while locals
// exist and the cursor has an item (advancing first): a known
// variable prints the encoded form, an integer-typed variable the
// integer form, the rest the float form.
// ---------------------------------------------------------------------------

use crate::vv139_520000::part07::{QuestListNode, QuestVariable};

#[allow(clippy::too_many_arguments)]
fn print_script_variables(
    script: usize,
    locals: Option<usize>,
    nodes: &[QuestListNode],
    head: usize,
    variables: &[QuestVariable],
    script_name: &mut dyn FnMut(usize) -> String,
    has_variable: &mut dyn FnMut(usize, u32) -> bool,
    variable_value: &mut dyn FnMut(usize, u32, i32) -> f64,
    encode_id: &mut dyn FnMut(&mut u32, &mut f64),
    integer_typed: &mut dyn FnMut(usize) -> bool,
    print_line: &mut dyn FnMut(String),
) {
    if nodes[head].next.is_none() && nodes[head].item.is_none() {
        let name = script_name(script);
        print_line(format!("No variables in script {}", name));
        return;
    }
    let mut cursor = Some(head);
    while locals.is_some() {
        let current = match cursor {
            Some(c) => c,
            None => break,
        };
        let item = match nodes[current].item {
            Some(i) => i,
            None => break,
        };
        cursor = nodes[current].next;
        let variable = &variables[item];
        let locals_id = locals.expect("checked above");
        if has_variable(locals_id, variable.id) {
            let mut reference = 0u32;
            let mut value = variable_value(locals_id, variable.id, 0);
            encode_id(&mut reference, &mut value);
            let name = script_name(script);
            print_line(format!("{}->{} = ({:08X})", name, variable.name, reference));
        } else if integer_typed(item) {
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

// ---------------------------------------------------------------------------
// 0x00532f00 (canon 42886-43182): show script variables. The globals
// flag starts true. With an object: its own script (when the script
// getter returns one) is printed with its locals, clearing the flag;
// then, when the container check passes, each container entry with a
// script is printed the same way (container built from the object,
// count read once, entries by index). When the flag survives, the
// global list prints under its header when the head node is
// non-empty (next or item): a do-while walk printing each global by
// type byte ('s' short, 'l' int, 'f' float; other types print
// nothing), advancing after each node.
// ---------------------------------------------------------------------------

pub struct GlobalVariable {
    pub kind: u8,
    pub value: f32,
    pub name: String,
}

pub struct GlobalListNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn show_script_variables(
    object: Option<usize>,
    object_script: &mut dyn FnMut(usize) -> Option<usize>,
    object_locals: &mut dyn FnMut(usize) -> Option<usize>,
    has_container: &mut dyn FnMut(usize) -> bool,
    container_of: &mut dyn FnMut(usize) -> usize,
    container_count: &mut dyn FnMut(usize) -> i32,
    container_entry: &mut dyn FnMut(usize, i32) -> Option<usize>,
    entry_script: &mut dyn FnMut(usize) -> Option<usize>,
    entry_locals: &mut dyn FnMut(usize) -> Option<usize>,
    nodes: &[QuestListNode],
    head_of: &mut dyn FnMut(usize) -> usize,
    variables: &[QuestVariable],
    script_name: &mut dyn FnMut(usize) -> String,
    has_variable: &mut dyn FnMut(usize, u32) -> bool,
    variable_value: &mut dyn FnMut(usize, u32, i32) -> f64,
    encode_id: &mut dyn FnMut(&mut u32, &mut f64),
    integer_typed: &mut dyn FnMut(usize) -> bool,
    global_nodes: &[GlobalListNode],
    global_head: usize,
    globals: &[GlobalVariable],
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut print_globals = true;
    if let Some(obj) = object {
        if object_script(obj).is_some() {
            let script = object_script(obj).expect("canon re-reads the object script getter");
            let locals = object_locals(obj);
            let head = head_of(script);
            print_script_variables(
                script, locals, nodes, head, variables, script_name, has_variable,
                variable_value, encode_id, integer_typed, print_line,
            );
            print_globals = false;
        }
        if has_container(obj) {
            let container = container_of(obj);
            let count = container_count(container);
            for i in 0..count {
                if let Some(entry) = container_entry(container, i) {
                    if entry_script(entry).is_some() {
                        let script = entry_script(entry)
                            .expect("canon re-reads the entry script getter");
                        let locals = entry_locals(entry);
                        let head = head_of(script);
                        print_script_variables(
                            script, locals, nodes, head, variables, script_name,
                            has_variable, variable_value, encode_id, integer_typed,
                            print_line,
                        );
                        print_globals = false;
                    }
                }
            }
        }
    }
    if print_globals {
        let head = &global_nodes[global_head];
        if head.next.is_some() || head.item.is_some() {
            print_line("--- Global Variables -----------------------------".to_string());
            let mut node = Some(global_head);
            while let Some(current) = node {
                if let Some(global_id) = global_nodes[current].item {
                    let global = &globals[global_id];
                    match global.kind {
                        b's' => {
                            let value = global.value as i16;
                            print_line(format!("{} = {}", global.name, value));
                        }
                        b'l' => {
                            let value = global.value as i32;
                            print_line(format!("{} = {}", global.name, value));
                        }
                        b'f' => {
                            print_line(format!("{} = {:.4}", global.name, global.value));
                        }
                        _ => {}
                    }
                }
                node = global_nodes[current].next;
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00526140 (canon 13401-13698): set a value and evaluate. Target and
// count are extracted (failure -> false). When the reference casts to
// an actor and a target exists, the value is set with the count
// narrowed to float and the tail evaluation's own result is returned.
// Every other path returns false.
// ---------------------------------------------------------------------------

pub fn set_value_and_evaluate(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    set_value: &mut dyn FnMut(usize, usize, f32),
    evaluate: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
    reference: usize,
    result: &mut f64,
) -> bool {
    let mut target: Option<usize> = None;
    let mut count = 0i32;
    if !extract(&mut target, &mut count) {
        return false;
    }
    if let Some(actor) = cast_actor() {
        if let Some(target_id) = target {
            set_value(actor, target_id, count as f32);
            return evaluate(reference, target_id, 0, result);
        }
    }
    false
}

// ---------------------------------------------------------------------------
// 0x005291d0 (canon 25364-25662): stop waiting. The package is
// extracted (failure -> false). With a cast actor and a package: when
// the package is the current one or the holder's package (second
// check only when the first fails), the type selects the path —
// type 2 clears waiting and sets the process package state 3; types
// 7 or 1 (type read again, then again for the second comparison)
// notify the follower message when the process target is the player,
// the player check fails and the player value exceeds the threshold,
// else clear waiting; other types print the not-follow line. A
// package that is not current prints the not-current line with the
// actor's full name. String contents read from the binary; the
// follower message is the pointee of the message global.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn stop_waiting(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    current_package: &mut dyn FnMut(usize) -> Option<usize>,
    holder_package: &mut dyn FnMut(usize) -> Option<usize>,
    package_type: &mut dyn FnMut(usize) -> i32,
    set_waiting: &mut dyn FnMut(usize, bool),
    process_of: &mut dyn FnMut(usize) -> usize,
    set_package_state: &mut dyn FnMut(usize, i32),
    process_target: &mut dyn FnMut(usize) -> Option<usize>,
    cast_target: &mut dyn FnMut(Option<usize>) -> Option<usize>,
    player: usize,
    player_check: &mut dyn FnMut(usize) -> bool,
    player_value: &mut dyn FnMut() -> f32,
    threshold: &mut dyn FnMut() -> f32,
    notify: &mut dyn FnMut(&str, i32, Option<&str>, Option<&str>, f32),
    follower_message: &str,
    error_print: &mut dyn FnMut(String),
    editor_id: &mut dyn FnMut(usize) -> String,
    full_name: &mut dyn FnMut(usize) -> String,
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
                set_waiting(package_id, false);
                let process = process_of(actor);
                set_package_state(process, 3);
            } else if package_type(package_id) == 7 || package_type(package_id) == 1 {
                let process = process_of(actor);
                let raw_target = process_target(process);
                let target = cast_target(raw_target);
                if target == Some(player)
                    && !player_check(actor)
                    && player_value() > threshold()
                {
                    notify(follower_message, 0, None, None, 2.0);
                } else {
                    set_waiting(package_id, false);
                }
            } else {
                let editor = editor_id(package_id);
                error_print(format!("PACKAGES: Package {} is not a follow or an escort. ", editor));
            }
        } else {
            let editor = editor_id(package_id);
            let name = full_name(actor);
            error_print(format!("PACKAGES: Package {} is not  {} current package", editor, name));
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00529960 (canon 5513-5809): get the combat target. The result
// starts at 0.0 and the local at 0. The third argument is cast; with
// an object whose query returns a result, the local takes the int at
// offset 0x0c of the result and is converted into the output. The
// debug print (thread flag) takes the local. The return value is the
// byte 1. Format read from the binary.
// ---------------------------------------------------------------------------

pub fn get_combat_target(
    cast_object: &mut dyn FnMut() -> Option<usize>,
    query: &mut dyn FnMut(usize) -> Option<usize>,
    result_field: &mut dyn FnMut(usize) -> i32,
    convert: &mut dyn FnMut(&i32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, i32),
    out: &mut f64,
) -> u8 {
    *out = 0.0;
    let mut local = 0i32;
    if let Some(object) = cast_object() {
        if let Some(result) = query(object) {
            local = result_field(result);
            convert(&local, out);
        }
    }
    if print_enabled {
        print_line("GetCombatTarget >> (%08x)", local);
    }
    1
}

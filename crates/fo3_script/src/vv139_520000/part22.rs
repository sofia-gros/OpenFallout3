//! Part 22: the body-data command body.

// ---------------------------------------------------------------------------
// 0x0053f850 (canon 46344-47543): set body data by kind name. The
// kind text, index (default -1) and value are extracted (failure ->
// false). An empty kind prints the "expression" string and returns. A
// missing subject or body returns. Kind dispatch is case-insensitive
// (all literals read from the binary):
// - "expression": index -1 lists 15 entries (the last with the "%d.
//   %s" format and the special string, the rest with "%d. %s, " and
//   the table entry) and displays the text; otherwise the body value
//   at the index takes (float)(value / 100.0).
// - "phoneme": index -1 lists 16 entries the same way; otherwise the
//   16 weights are rebuilt (the index takes the scaled value, the
//   rest the body weights) and set with 1.0f.
// - "modifier": index -1 lists 17 entries; otherwise the global flag
//   clears, the 17 weights are rebuilt from the other-weight getter,
//   and set with 1.0f.
// - "coord": index -1 clears the right attach owner/flags; index 1
//   sets them (owner = subject, three flags true) and stores the
//   value in the global, returning true; other non-zero indices
//   return true; index 0, for an actor, detaches right and left
//   (token from the process extra when present — the canon excerpt
//   redacts the two token expressions; the visible shape is a default
//   token replaced by the extra token), updates the controller,
//   rebuilds the cell data and runs the cell op and node update.
// - "reset": the body mode is set (1.0f, true, true, true, true,
//   false) and the global flag sets to 1.
// ---------------------------------------------------------------------------

pub struct BodyGlobals {
    pub flag_3a00: i32,
    pub value_3a10: i32,
}

#[allow(clippy::too_many_arguments)]
pub fn set_body_data(
    extract: &mut dyn FnMut(&mut String, &mut i32, &mut i32) -> bool,
    subject: Option<usize>,
    body_of: &mut dyn FnMut(usize, i32) -> Option<usize>,
    print_line: &mut dyn FnMut(&str),
    table_entry: &mut dyn FnMut(i32, i32) -> String,
    special_string: &mut dyn FnMut(i32) -> String,
    display_text: &mut dyn FnMut(String),
    set_value: &mut dyn FnMut(usize, i32, f32),
    get_weight: &mut dyn FnMut(usize, i32) -> f32,
    set_weights: &mut dyn FnMut(usize, [f32; 17], f32),
    get_other_weight: &mut dyn FnMut(usize, i32) -> f32,
    set_other_weights: &mut dyn FnMut(usize, [f32; 17], f32),
    set_mode: &mut dyn FnMut(usize, f32, bool, bool, bool, bool, bool),
    globals: &mut BodyGlobals,
    right_attach: &mut dyn FnMut(usize, i32) -> Option<usize>,
    set_attach: &mut dyn FnMut(usize, Option<usize>, bool, bool, bool),
    is_actor: &mut dyn FnMut(usize) -> bool,
    cell_of: &mut dyn FnMut(usize) -> usize,
    node_of: &mut dyn FnMut(usize) -> Option<usize>,
    node_root: &mut dyn FnMut(usize) -> Option<usize>,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    process_extra: &mut dyn FnMut(usize) -> Option<usize>,
    extra_token: &mut dyn FnMut(usize) -> usize,
    attach_body: &mut dyn FnMut(usize) -> Option<usize>,
    detach: &mut dyn FnMut(usize, usize),
    reset_right: &mut dyn FnMut(usize, i32),
    reset_left: &mut dyn FnMut(usize, i32),
    reset_flag: &mut dyn FnMut(usize, i32),
    remove_attach: &mut dyn FnMut(usize, usize),
    controller_of: &mut dyn FnMut(usize) -> usize,
    controller_update: &mut dyn FnMut(usize),
    cell_refresh: &mut dyn FnMut(usize),
    cell_bounds: &mut dyn FnMut(usize, &mut u32, &mut u32),
    cell_place: &mut dyn FnMut(usize, usize, usize, u32, u32),
    subject_data: &mut dyn FnMut(usize) -> usize,
    cell_op: &mut dyn FnMut(usize) -> usize,
    cell_op_run: &mut dyn FnMut(usize, usize, i32, i32),
    node_update: &mut dyn FnMut(usize),
    left_attach: &mut dyn FnMut(usize, i32) -> Option<usize>,
) -> bool {
    let mut kind = String::new();
    let mut index = -1i32;
    let mut value = 0i32;
    if !extract(&mut kind, &mut index, &mut value) {
        return false;
    }
    if kind.is_empty() {
        print_line("expression");
        return true;
    }
    let subject_id = match subject {
        Some(s) => s,
        None => return true,
    };
    let body = match body_of(subject_id, 0) {
        Some(b) => b,
        None => return true,
    };
    let eq = |name: &str| kind.eq_ignore_ascii_case(name);
    if eq("expression") {
        if index == -1 {
            let mut text = String::new();
            for i in 0..15 {
                if i == 14 {
                    text.push_str(&format!("{}. {}", i, special_string(0)));
                } else {
                    text.push_str(&format!("{}. {}, ", i, table_entry(0, i)));
                }
            }
            display_text(text);
        } else {
            let weight = (value as f64 / 100.0) as f32;
            set_value(body, index, weight);
        }
    } else if eq("phoneme") {
        if index == -1 {
            let mut text = String::new();
            for i in 0..16 {
                if i == 15 {
                    text.push_str(&format!("{}. {}", i, special_string(1)));
                } else {
                    text.push_str(&format!("{}. {}, ", i, table_entry(1, i)));
                }
            }
            display_text(text);
        } else {
            let mut weights = [0.0f32; 17];
            for i in 0..16 {
                if i == index {
                    weights[i as usize] = (value as f64 / 100.0) as f32;
                } else {
                    weights[i as usize] = get_weight(body, i);
                }
            }
            set_weights(body, weights, 1.0);
        }
    } else if eq("modifier") {
        if index == -1 {
            let mut text = String::new();
            for i in 0..17 {
                if i == 16 {
                    text.push_str(&format!("{}. {}", i, special_string(2)));
                } else {
                    text.push_str(&format!("{}. {}, ", i, table_entry(2, i)));
                }
            }
            display_text(text);
        } else {
            globals.flag_3a00 = 0;
            let mut weights = [0.0f32; 17];
            for i in 0..17 {
                if i == index {
                    weights[i as usize] = (value as f64 / 100.0) as f32;
                } else {
                    weights[i as usize] = get_other_weight(body, i);
                }
            }
            set_other_weights(body, weights, 1.0);
        }
    } else if eq("coord") {
        if index != -1 {
            if index != 0 {
                if index == 1 {
                    let attach = right_attach(subject_id, 0).expect("canon dereferences the attach");
                    set_attach(attach, Some(subject_id), true, true, true);
                    globals.value_3a10 = value;
                }
                return true;
            }
            if is_actor(subject_id) {
                let cell = cell_of(subject_id);
                let node = node_of(subject_id);
                let root = node.and_then(|n| node_root(n));
                if root.is_some() {
                    let mut token = 0usize;
                    if process_of(subject_id).is_some() {
                        let process = process_of(subject_id)
                            .expect("canon re-reads the process getter for its extra");
                        if let Some(_extra) = process_extra(process) {
                            let process = process_of(subject_id)
                                .expect("canon re-reads the process getter for the token");
                            let extra = process_extra(process)
                                .expect("canon re-reads the process extra for the token");
                            token = extra_token(extra);
                        }
                    }
                    if let Some(right) = right_attach(subject_id, 0) {
                        if attach_body(right).is_some() {
                            detach(right, token);
                            let controller = controller_of(subject_id);
                            reset_right(controller, 0);
                            let body_of_attach = attach_body(right).expect("checked above");
                            remove_attach(body_of_attach, right);
                        }
                    }
                    if let Some(left) = left_attach(subject_id, 0) {
                        if attach_body(left).is_some() {
                            detach(left, token);
                            let controller = controller_of(subject_id);
                            reset_left(controller, 0);
                            let controller = controller_of(subject_id);
                            reset_flag(controller, 0);
                            let body_of_attach = attach_body(left).expect("checked above");
                            remove_attach(body_of_attach, left);
                        }
                    }
                }
                let controller = controller_of(subject_id);
                controller_update(controller);
                cell_refresh(cell);
                let mut first = 0u32;
                let mut second = 0u32;
                cell_bounds(cell, &mut first, &mut second);
                let data = subject_data(subject_id);
                cell_place(cell, subject_id, data, first, second);
                let op = cell_op(cell);
                cell_op_run(op, cell, 0, 0);
                let node = node_of(subject_id).expect("canon dereferences the node");
                node_update(node);
            }
        } else {
            let attach = right_attach(subject_id, 0).expect("canon dereferences the attach");
            set_attach(attach, Some(subject_id), false, false, false);
        }
    } else if eq("reset") {
        set_mode(body, 1.0, true, true, true, true, false);
        globals.flag_3a00 = 1;
    }
    true
}

//! Part 17: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x00531040 (canon 45862-46312): show a message pair. Two ints are
// extracted (failure -> false). The context is fetched: when active,
// its update runs and, when the global debug flag is clear, the show
// call runs with true; when inactive, the alternate show runs with
// (first, second != 0).
// ---------------------------------------------------------------------------

pub fn show_message_pair(
    extract: &mut dyn FnMut(&mut i32, &mut i32) -> bool,
    context: usize,
    context_active: bool,
    update: &mut dyn FnMut(usize, i32, i32),
    debug_flag: bool,
    show: &mut dyn FnMut(usize, bool),
    show_alternate: &mut dyn FnMut(usize, i32, bool),
) -> bool {
    let mut first = 0i32;
    let mut second = 0i32;
    if !extract(&mut first, &mut second) {
        return false;
    }
    if context_active {
        update(context, first, second);
        if !debug_flag {
            show(context, true);
        }
    } else {
        show_alternate(context, first, second != 0);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00531250 (canon 31437-32077): show the scene graph window. The
// global function pointer is assigned first (modelled as a seam
// call). With an object whose node getter returns a node (getter
// evaluated again for the window argument): for the player, the
// window is created with the view getters, the node and the
// third/first person title by the player field, a second attach adds
// the node built from the same field with the opposite title, and the
// inventory node attaches when present. For another object the window
// is created with the object's name. Without an object or node, the
// world window is created and the interface, interface-3D, menu
// object and menu player graphs attach in order (the last two only
// when present), and the splatter graph attaches when its check
// passes. Window arguments: the two view getters, position
// (0x80000000 as int) twice, 800, 600.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn show_scene_graph(
    assign_callback: &mut dyn FnMut(),
    object: Option<usize>,
    node_of: &mut dyn FnMut(usize) -> Option<usize>,
    name_of: &mut dyn FnMut(usize) -> String,
    player: usize,
    view_a: &mut dyn FnMut() -> usize,
    view_b: &mut dyn FnMut() -> usize,
    create_window: &mut dyn FnMut(usize, usize, usize, String, i32, i32, i32, i32) -> usize,
    attach: &mut dyn FnMut(usize, usize, &str),
    player_field_node: &mut dyn FnMut() -> usize,
    player_third_person: bool,
    inventory_node: &mut dyn FnMut() -> Option<usize>,
    world_node: usize,
    interface_node: usize,
    interface_3d_node: usize,
    menu_object_node: Option<usize>,
    menu_player_node: Option<usize>,
    splatter: Option<usize>,
    splatter_check: &mut dyn FnMut(usize) -> bool,
) -> bool {
    assign_callback();
    let window: usize;
    if let Some(obj) = object {
        if node_of(obj).is_some() {
            let name = name_of(obj);
            if obj == player {
                let a = view_a();
                let b = view_b();
                let node = node_of(obj).expect("checked above");
                let title = if player_third_person {
                    "Player 3rd Person"
                } else {
                    "Player 1st Person"
                };
                window = create_window(a, b, node, title.to_string(), i32::MIN, i32::MIN, 800, 600);
                let field_node = player_field_node();
                let second_title = if player_third_person {
                    "Player 1st Person"
                } else {
                    "Player 3rd Person"
                };
                attach(window, field_node, second_title);
                if let Some(inventory) = inventory_node() {
                    attach(window, inventory, "Player Inventory Menu");
                }
            } else {
                let a = view_a();
                let b = view_b();
                let node = node_of(obj).expect("checked above");
                create_window(a, b, node, name, i32::MIN, i32::MIN, 800, 600);
            }
            return true;
        }
    }
    let a = view_a();
    let b = view_b();
    window = create_window(
        a,
        b,
        world_node,
        "Fallout World Scene Graph".to_string(),
        i32::MIN,
        i32::MIN,
        800,
        600,
    );
    attach(window, interface_node, "Fallout Interface Scene Graph");
    attach(window, interface_3d_node, "Fallout Interface 3D Object Scene Graph");
    if let Some(node) = menu_object_node {
        attach(window, node, "Fallout Menu Object 3D Scene Graph");
    }
    if let Some(node) = menu_player_node {
        attach(window, node, "Fallout Menu Player 3D Scene Graph");
    }
    if let Some(sp) = splatter {
        if splatter_check(sp) {
            attach(window, sp, "Fallout Screen Splatter Scene Graph");
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00531aa0 (canon 16955-17349): set the object context state. The
// object is cast BEFORE extraction (extraction failure -> false).
// With an object, its context getter result drives the setter call
// (object, 1, context != null, value == 1).
// ---------------------------------------------------------------------------

pub fn set_object_context_state(
    cast_object: &mut dyn FnMut() -> Option<usize>,
    extract: &mut dyn FnMut(&mut i32) -> bool,
    context_of: &mut dyn FnMut(usize) -> Option<usize>,
    set_state: &mut dyn FnMut(usize, i32, bool, bool),
) -> bool {
    let object = cast_object();
    let mut value = 0i32;
    if !extract(&mut value) {
        return false;
    }
    if let Some(obj) = object {
        let context = context_of(obj);
        set_state(obj, 1, context.is_some(), value == 1);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00531b50 (canon 33071-33402): set shader state from a text command.
// The text (512 buffer) is extracted; failure returns false. The
// first character and case-insensitive prefixes (all literals read
// from the binary) select branches over the global state: '1' and
// '4' run the mode calls with 0 / 3, clear the mode field and, for a
// one-character text, recompute the flags as ((counter >= 2 ? 0x20 :
// 0) | 0xf); '2' and '3' set the mode field to 1 / 2 with flags 1;
// '5' does nothing; "tex" sets mode 4; "degrade" sets mode 5; "sh"
// toggles the 0x80 flag bit (with the state call) for a bare command,
// else clamps the digit (1 or 2 become 3, clamped to [0,3]) into the
// level field, runs the apply call and forces the bit; "sc" toggles
// the bool and copies the flags; "psh" (compared over only its
// first two characters, so effectively a "ps" prefix) toggles the
// 0x20 bit with its
// two paths and jumps to the end; 't' parses the rest as an int into
// the field; "dsh" walks the shadow list toggling items whose
// identity matches the target's, then jumps to the end; "opt" toggles
// its bool and sets flags | 0x100; "alpha" jumps to the end. The
// common tail sets flag bits 2 / 4 / 8 from text[1..3] == '1' and
// 0x20 when the counter >= 2 and text[4] != '0', then stores the
// flags. The end marks success true.
// ---------------------------------------------------------------------------

pub struct ShaderState {
    pub counter: i32,
    pub mode: i32,
    pub level: i32,
    pub flags: u16,
    pub sc_bool: bool,
    pub opt_bool: bool,
    pub psh_bool: bool,
    pub t_value: i32,
}

#[allow(clippy::too_many_arguments)]
pub fn set_shader_state(
    extract: &mut dyn FnMut(&mut String) -> bool,
    state: &mut ShaderState,
    mode_call: &mut dyn FnMut(i32),
    toggle_query: &mut dyn FnMut() -> bool,
    toggle_apply: &mut dyn FnMut(bool),
    apply_call: &mut dyn FnMut(),
    shader_apply: &mut dyn FnMut(),
    free_call: &mut dyn FnMut(i32),
    target: Option<usize>,
    target_identity: &mut dyn FnMut(usize) -> usize,
    shadow_items: &[(usize, usize, bool)],
    set_shadow_enabled: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut text = String::new();
    let success = extract(&mut text);
    if !success {
        return false;
    }
    let bytes = text.as_bytes();
    let at = |i: usize| -> u8 { bytes.get(i).copied().unwrap_or(0) };
    let starts = |prefix: &str| -> bool {
        let p = prefix.as_bytes();
        bytes.len() >= p.len()
            && bytes[..p.len()]
                .iter()
                .zip(p.iter())
                .all(|(a, b)| a.eq_ignore_ascii_case(b))
    };
    // Canon compares only the first two characters against "psh"
    // (a two-character case-insensitive compare), so any text whose
    // first two characters are "ps" takes this branch.
    let starts_ps = bytes.len() >= 2
        && bytes[0].eq_ignore_ascii_case(&b'p')
        && bytes[1].eq_ignore_ascii_case(&b's');
    let mut flags: u16 = 0;
    let mut done = false;
    if at(0) == b'1' {
        flags = 1;
        mode_call(0);
        state.mode = 0;
        if text.len() == 1 {
            flags = ((if state.counter >= 2 { 0x20 } else { 0 }) | 0xf) as u16;
        }
    } else if at(0) == b'2' {
        flags = 1;
        state.mode = 1;
    } else if at(0) == b'3' {
        flags = 1;
        state.mode = 2;
    } else if at(0) == b'4' {
        flags = 1;
        mode_call(3);
        state.mode = 0;
        if text.len() == 1 {
            flags = ((if state.counter >= 2 { 0x20 } else { 0 }) | 0xf) as u16;
        }
    } else if at(0) == b'5' {
        // No state change in this branch.
    } else if starts("tex") {
        flags = 1;
        state.mode = 4;
    } else if starts("degrade") {
        flags = 1;
        state.mode = 5;
    } else if starts("sh") {
        if at(2) == 0 {
            let current = toggle_query();
            toggle_apply(!current);
            flags = state.flags;
            if flags & 0x80 == 0 {
                flags |= 0x80;
            } else {
                flags &= 0xff7f;
            }
        } else {
            let mut count = at(2) as i32 - '0' as i32;
            if count == 1 || count == 2 {
                count = 3;
            }
            state.level = 0.max(3.min(count));
            apply_call();
            flags = state.flags | 0x80;
        }
    } else if starts("sc") {
        state.sc_bool = !state.sc_bool;
        flags = state.flags;
    } else if starts_ps {
        if (state.flags & 0x20) as i32 <= 0 {
            state.psh_bool = true;
            shader_apply();
            state.flags = state.flags | 0x20;
        } else {
            state.psh_bool = false;
            free_call(0);
            state.flags = state.flags & 0xffdf;
        }
        done = true;
    } else if at(0) == b't' {
        let rest = &text[1.min(text.len())..];
        let mut chars = rest.chars().peekable();
        while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
            chars.next();
        }
        let mut sign = 1i32;
        if matches!(chars.peek(), Some('+') | Some('-')) {
            if chars.next() == Some('-') {
                sign = -1;
            }
        }
        let mut value = 0i32;
        while let Some(c) = chars.peek() {
            match c.to_digit(10) {
                Some(d) => {
                    value = value.wrapping_mul(10).wrapping_add(d as i32);
                    chars.next();
                }
                None => break,
            }
        }
        state.t_value = sign * value;
    } else if starts("dsh") {
        if let Some(target_id) = target {
            for &(item, identity, enabled) in shadow_items {
                if identity == target_identity(target_id) {
                    set_shadow_enabled(item, !enabled);
                }
            }
        }
        done = true;
    } else if starts("opt") {
        state.opt_bool = !state.opt_bool;
        flags = state.flags | 0x100;
    } else if starts("alpha") {
        done = true;
    }
    if !done {
        if at(1) == b'1' {
            flags |= 2;
        }
        if at(2) == b'1' {
            flags |= 4;
        }
        if at(3) == b'1' {
            flags |= 8;
        }
        if state.counter >= 2 && at(4) != b'0' {
            flags |= 0x20;
        }
        state.flags = flags;
    }
    true
}

//! Part 02: remaining small canon bodies.

use crate::vv133_520000::part01::Colour;

// ---------------------------------------------------------------------------
// 0x0053b5e0 (canon 32376-32479): show viewer strings for a reference.
// The 3D getter is called twice in canon (test, then assignment). A node
// viewer is replaced by its first non-null child (loop over capacity
// slots, breaking once a child is set). No viewer -> message and true.
// Strings are printed in order, the list is cleared, then the linked
// viewer (when it passes the kind check) contributes its own viewer
// (field at 0x10) strings the same way, and the list is deleted.
// ---------------------------------------------------------------------------

pub struct ViewerData {
    pub is_node: bool,
    pub children: Vec<Option<usize>>,
    pub linked: Option<usize>,
    pub strings_owner: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn show_viewer_strings(
    reference: Option<usize>,
    get_3d: &mut dyn FnMut(usize) -> Option<usize>,
    viewers: &[ViewerData],
    fill_strings: &mut dyn FnMut(usize, &mut Vec<String>),
    is_kind_of_target: &mut dyn FnMut(usize) -> bool,
    print_line: &mut dyn FnMut(&str),
    delete_list: &mut dyn FnMut(),
) -> bool {
    let mut supplied = false;
    if let Some(r) = reference {
        if get_3d(r).is_some() {
            supplied = true;
            let mut viewer = get_3d(r);
            let mut list: Vec<String> = Vec::new();
            if let Some(v) = viewer {
                if viewers[v].is_node {
                    let node = v;
                    viewer = None;
                    for i in 0..viewers[node].children.len() {
                        if viewer.is_some() {
                            break;
                        }
                        viewer = viewers[node].children[i];
                    }
                }
            }
            let v = match viewer {
                Some(v) => v,
                None => {
                    print_line("Node with no children supplied as reference...");
                    return true;
                }
            };
            fill_strings(viewers[v].strings_owner, &mut list);
            for s in &list {
                print_line(s);
            }
            list.clear();
            let extra = viewers[v].linked;
            let cast = extra.filter(|e| is_kind_of_target(*e));
            if let Some(c) = cast {
                fill_strings(viewers[c].strings_owner, &mut list);
                for s in &list {
                    print_line(s);
                }
                list.clear();
            }
            delete_list();
        }
    }
    if !supplied {
        print_line("Must supply a valid reference to show viewer string.");
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0053dd40 (canon 56347-56450): show a message. Extraction failure or
// null message -> false. Description text is fetched (descriptor get with
// (0, 0x43534544)) before the text build call; build failure -> false.
// Button state resets (index byte 0xff, owner id 0), then the owner id is
// taken from the non-temporary self object, else the script, else false.
// Buttons: while node && item && count < 10, a passing condition stores
// the button text and clears the none flag, a failing one stores the
// default label; count increments either way. All-failed leaves none set,
// so label 0 is overwritten with the done label. Message-box messages go
// to the box worker (kind 23, ten labels, trailing 0); otherwise a
// non-empty text goes to the notification worker with the display time
// cast to float.
// ---------------------------------------------------------------------------

pub struct MessageText {
    pub stored_len: u16,
    pub data: String,
}

impl MessageText {
    pub fn length(&self) -> usize {
        if self.stored_len == 0xffff {
            self.data.len()
        } else {
            self.stored_len as usize
        }
    }
}

pub struct ButtonNodeData {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

pub struct MessageGlobals {
    pub button_index: u8,
    pub owner_id: u32,
}

#[allow(clippy::too_many_arguments)]
pub fn show_message(
    extract_message: &mut dyn FnMut(&mut Option<usize>) -> bool,
    descriptor_text: &mut dyn FnMut(usize) -> String,
    build_text: &mut dyn FnMut(&str, &mut MessageText) -> bool,
    globals: &mut MessageGlobals,
    self_object: Option<(u32, bool)>,
    script_object: Option<u32>,
    buttons_head: usize,
    button_nodes: &[ButtonNodeData],
    button_text: &mut dyn FnMut(usize) -> String,
    condition_passes: &mut dyn FnMut(usize) -> bool,
    is_message_box: &mut dyn FnMut(usize) -> bool,
    display_time: &mut dyn FnMut(usize) -> u32,
    message_name: &mut dyn FnMut(usize) -> String,
    show_box: &mut dyn FnMut(&str, &str, &[Option<String>; 10]),
    show_notification: &mut dyn FnMut(&str, f32),
    default_label: &str,
    done_label: &str,
) -> bool {
    let mut message: Option<usize> = None;
    if !extract_message(&mut message) {
        return false;
    }
    let msg = match message {
        Some(m) => m,
        None => return false,
    };
    let mut text = MessageText { stored_len: 0, data: String::new() };
    let descriptor = descriptor_text(msg);
    if !build_text(&descriptor, &mut text) {
        return false;
    }
    globals.button_index = 0xff;
    globals.owner_id = 0;
    if let Some((id, temporary)) = self_object {
        if !temporary {
            globals.owner_id = id;
        } else if let Some(script_id) = script_object {
            globals.owner_id = script_id;
        } else {
            return false;
        }
    } else if let Some(script_id) = script_object {
        globals.owner_id = script_id;
    } else {
        return false;
    }
    // Canon owner-id logic: `if (self && !temporary) ... else if (script)
    // ... else return false` — a temporary self with no script also fails,
    // and a missing self with a script uses the script id. The branch
    // structure above reproduces exactly those outcomes.
    let mut count = 0usize;
    let mut node = Some(buttons_head);
    let mut none = true;
    let mut labels: [Option<String>; 10] = Default::default();
    while let Some(current) = node {
        let item = button_nodes[current].item;
        if item.is_none() || count >= 10 {
            break;
        }
        let item_id = item.expect("checked above");
        if condition_passes(item_id) {
            labels[count] = Some(button_text(item_id));
            none = false;
        } else {
            labels[count] = Some(default_label.to_string());
        }
        count += 1;
        node = button_nodes[current].next;
    }
    if none {
        labels[0] = Some(done_label.to_string());
    }
    if is_message_box(msg) {
        let title = message_name(msg);
        show_box(&text.data, &title, &labels);
    } else if text.length() > 0 {
        let time = display_time(msg);
        show_notification(&text.data, time as f32);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00525fa0 (canon 1340-1445): when the object exists and its check
// passes: mark it with 0x80000000, fetch the holder target, create it if
// missing and fetch again, then set the target value from field 0x1c.
// Canon dereferences the second fetch unconditionally, so a still-missing
// target traps here exactly as the canon null dereference would.
// ---------------------------------------------------------------------------

pub fn ensure_target_value(
    object: Option<usize>,
    check_passes: &mut dyn FnMut(usize) -> bool,
    mark: &mut dyn FnMut(usize, u32),
    get_target: &mut dyn FnMut(usize) -> Option<usize>,
    create_target: &mut dyn FnMut(usize),
    field_1c: &mut dyn FnMut(usize) -> i32,
    set_target_value: &mut dyn FnMut(usize, i32),
) -> bool {
    if let Some(obj) = object {
        if check_passes(obj) {
            mark(obj, 0x8000_0000);
            let mut target = get_target(obj);
            if target.is_none() {
                create_target(obj);
                target = get_target(obj);
            }
            let target_id = target.expect("canon dereferences the target unconditionally");
            let value = field_1c(obj);
            set_target_value(target_id, value);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00533840 (canon 19957-20064): apply to every listed element that is
// ready, is not the cast result for the given object, and does not have
// bit 11 of its flags set; each application also sets owner flag bit 0.
// ---------------------------------------------------------------------------

pub fn apply_to_ready_elements(
    cast_result: Option<usize>,
    elements: &[Option<usize>],
    is_ready: &mut dyn FnMut(usize) -> bool,
    flags_of: &mut dyn FnMut(usize) -> u32,
    apply: &mut dyn FnMut(usize, i32),
    owner_flags: &mut u8,
) {
    for element in elements.iter().copied() {
        if let Some(e) = element {
            if is_ready(e) && Some(e) != cast_result && ((flags_of(e) >> 11) & 1) == 0 {
                apply(e, 1);
                *owner_flags |= 1;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00534a20 (canon 43222-43330): form-list membership test writing a
// double result. Extraction failure -> false. A form of type 0x55 walks
// its list (sentinel break): per item the result is reset to 0.0, then
// the script check (actor item or null, 0x100) may set it to 1.0, and a
// non-zero result breaks the walk. Other forms (including null) take the
// single check with the form itself.
// ---------------------------------------------------------------------------

pub struct FormListNodeData {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn test_form_membership(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    form_type: &mut dyn FnMut(usize) -> u8,
    list_nodes: &[FormListNodeData],
    list_head_of: &mut dyn FnMut(usize) -> usize,
    is_actor: &mut dyn FnMut(usize) -> bool,
    reference_present: bool,
    script_present: bool,
    script_check: &mut dyn FnMut(Option<usize>, u32) -> bool,
    result: &mut f64,
) -> bool {
    let mut form: Option<usize> = None;
    if !extract(&mut form) {
        return false;
    }
    if let Some(f) = form {
        if form_type(f) == 0x55 {
            let mut current = Some(list_head_of(f));
            while let Some(node_id) = current {
                if list_nodes[node_id].next.is_none() && list_nodes[node_id].item.is_none() {
                    break;
                }
                let item = list_nodes[node_id].item.expect("canon dereferences the item");
                current = list_nodes[node_id].next;
                let actor = if is_actor(item) { Some(item) } else { None };
                *result = 0.0;
                if reference_present && script_present && script_check(actor, 0x100) {
                    *result = 1.0;
                }
                if *result != 0.0 {
                    break;
                }
            }
            return true;
        }
    }
    *result = 0.0;
    if reference_present && script_present && script_check(form, 0x100) {
        *result = 1.0;
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00532550 (canon 23618-23730): set an axis value. Extraction failure
// -> false. A present but invalid reference reports (debug print when the
// thread flag is set; error print when the data check on the script id
// fails, with script editor/id then reference editor/id) and returns
// true. Otherwise the global counter > 1 selects the notify worker
// (0x1009), else the direct apply worker. The axis is a signed char in
// canon: on the notify path it is sign-extended when passed and the
// float value is promoted to double; on the apply path the same byte is
// passed as an unsigned char with the value kept as float.
// ---------------------------------------------------------------------------

pub struct FormInfo {
    pub editor: String,
    pub id: u32,
}

#[allow(clippy::too_many_arguments)]
pub fn set_axis_value(
    extract: &mut dyn FnMut(&mut i8, &mut f32) -> bool,
    reference: Option<usize>,
    is_valid: &mut dyn FnMut(usize) -> bool,
    thread_debug: bool,
    print_debug: &mut dyn FnMut(&str),
    data_check: &mut dyn FnMut(u32) -> bool,
    print_error: &mut dyn FnMut(&str, u32, &str, u32),
    info_of: &mut dyn FnMut(usize) -> FormInfo,
    script: usize,
    global_counter: i32,
    notify: &mut dyn FnMut(Option<usize>, i8, f64),
    apply: &mut dyn FnMut(Option<usize>, u8, f32),
) -> bool {
    let mut axis = 0i8;
    let mut value = 0.0f32;
    if !extract(&mut axis, &mut value) {
        return false;
    }
    if let Some(r) = reference {
        if !is_valid(r) {
            if thread_debug {
                let info = info_of(r);
                print_debug(&info.editor);
            }
            let script_info = info_of(script);
            if !data_check(script_info.id) {
                let ref_info = info_of(r);
                print_error(&script_info.editor, script_info.id, &ref_info.editor, ref_info.id);
            }
            return true;
        }
    }
    if global_counter > 1 {
        // Canon sign-extends the signed-char axis and promotes the
        // float value to double for the notify worker.
        notify(reference, axis, value as f64);
    } else {
        // Canon passes the same byte as an unsigned char (bit pattern
        // preserved) and the value as float to the apply worker.
        apply(reference, axis as u8, value);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00533540 (canon 32603-32720): print actor variables. Guard: reference
// present, process present, ready. The cast actor's getters are called
// the canon number of times (level and action getters twice when they
// pass the -1 test; combat/package target getters three times when they
// pass). Process section re-fetches the process, prints the loading
// count, then for slots 0..8 with a present slot prints the three table
// names for the slot id; slot index mapping is the identity on 0..8
// (the canon switch only remaps 0x14/0x15, which never occur here).
// Current and queued idle names print when their sequences exist.
// ---------------------------------------------------------------------------

pub struct ActorPrintData {
    pub wants_drawn: bool,
    pub weapon_drawn: bool,
    pub life_state: usize,
    pub sit_sleep_state: usize,
    pub knock_state: usize,
    pub has_ragdoll: bool,
    pub in_combat: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn print_actor_variables(
    reference: Option<usize>,
    get_process: &mut dyn FnMut(usize) -> Option<usize>,
    is_ready: &mut dyn FnMut(usize) -> bool,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    process_level: &mut dyn FnMut(usize) -> i32,
    actor_data: &mut dyn FnMut(usize) -> ActorPrintData,
    anim_action: &mut dyn FnMut(usize) -> i32,
    combat_target: &mut dyn FnMut(usize) -> Option<usize>,
    package_target: &mut dyn FnMut(usize) -> Option<usize>,
    target_name: &mut dyn FnMut(usize) -> String,
    target_id: &mut dyn FnMut(usize) -> u32,
    anims_loading: &mut dyn FnMut(usize) -> i32,
    slot_present: &mut dyn FnMut(usize, usize) -> bool,
    slot_id: &mut dyn FnMut(usize, usize) -> u32,
    table_a: &[String],
    table_b: &[String],
    table_c: &[String],
    map_a: &mut dyn FnMut(u32) -> usize,
    map_b: &mut dyn FnMut(u32) -> usize,
    map_c: &mut dyn FnMut(u32) -> usize,
    slot_names: &[String],
    level_names: &[String],
    action_names: &[String],
    life_names: &[String],
    sit_names: &[String],
    knock_names: &[String],
    current_idle: &mut dyn FnMut(usize) -> Option<String>,
    queued_idle: &mut dyn FnMut(usize) -> Option<String>,
    print_line: &mut dyn FnMut(String),
) -> bool {
    if let Some(r) = reference {
        if get_process(r).is_some() && is_ready(r) {
            if let Some(actor) = cast_actor(r) {
                print_line("--- Actor Variables -----------------------------".to_string());
                if process_level(actor) != -1 {
                    let level = process_level(actor);
                    print_line(format!("Process Level: {}", level_names[level as usize]));
                }
                let data = actor_data(actor);
                print_line(format!(
                    "Wants Weapon Drawn {}, Weapon Drawn {}",
                    data.wants_drawn as i32, data.weapon_drawn as i32
                ));
                if anim_action(actor) != -1 {
                    let action = anim_action(actor);
                    print_line(format!("Animation Action: {}", action_names[action as usize]));
                }
                let data = actor_data(actor);
                print_line(format!("Life State: {}", life_names[data.life_state]));
                print_line(format!("Sit/Sleep State: {}", sit_names[data.sit_sleep_state]));
                print_line(format!("Knock State: {}", knock_names[data.knock_state]));
                print_line(format!("Has RagDoll: {}", if data.has_ragdoll { "Yes" } else { "No" }));
                if data.in_combat && combat_target(actor).is_some() {
                    let t = combat_target(actor).expect("checked above");
                    let name = target_name(t);
                    let t2 = combat_target(actor).expect("checked above");
                    let id = target_id(t2);
                    print_line(format!("In Combat with \"{}\" ({:08x})", name, id));
                }
                if package_target(actor).is_some() {
                    let t = package_target(actor).expect("checked above");
                    let name = target_name(t);
                    let t2 = package_target(actor).expect("checked above");
                    let id = target_id(t2);
                    print_line(format!("Current package target \"{}\" ({:08x})", name, id));
                }
            }
            if let Some(process) = get_process(r) {
                print_line("--- Animation -------------------------------".to_string());
                let loading = anims_loading(process);
                print_line(format!("Anims Loading: {}", loading));
                for i in 0..8usize {
                    if slot_present(process, i) {
                        let id = slot_id(process, i);
                        let a = table_a[map_a(id)].clone();
                        let b = table_b[map_b(id)].clone();
                        let c = table_c[map_c(id)].clone();
                        print_line(format!("{} -> {}/{}/{}", slot_names[i], a, b, c));
                    }
                }
                if let Some(name) = current_idle(process) {
                    print_line(format!("IdleAnim: {}", name));
                }
                if let Some(name) = queued_idle(process) {
                    print_line(format!("IdleAnim Queued: {}", name));
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052a230 (canon 49724-49844): speak action. The extraction result is
// IGNORED in canon (no test). When self exists and is not the player:
// a non-actor self resolves through its base's talking-activator cast;
// a creature self is its own actor; otherwise an active self resolves
// through its linked reference's base, whose worker result may be null.
// Only a resolved (non-null) actor receives the value through the
// speak worker.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn speak_action(
    extract: &mut dyn FnMut(&mut i32),
    self_object: Option<usize>,
    player: usize,
    is_actor: &mut dyn FnMut(usize) -> bool,
    is_creature: &mut dyn FnMut(usize) -> bool,
    is_active: &mut dyn FnMut(usize) -> bool,
    base_talking_actor: &mut dyn FnMut(usize) -> Option<usize>,
    linked_base_actor: &mut dyn FnMut(usize) -> Option<usize>,
    speak: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut value = 0i32;
    extract(&mut value);
    if let Some(this) = self_object {
        if this != player {
            let mut actor: Option<usize> = None;
            if !is_actor(this) {
                // Canon reinterprets self as its base form; the seam
                // resolves that base's talking-activator cast.
                actor = base_talking_actor(this);
            } else if is_creature(this) {
                actor = Some(this);
            } else if is_active(this) {
                actor = linked_base_actor(this);
            }
            if let Some(a) = actor {
                speak(a, value);
            }
        }
    }
    true
}

// Re-export marker so Colour stays referenced if part01 changes.
pub fn _colour_marker(c: Colour) -> Colour {
    c
}

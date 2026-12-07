//! Part 01: priority row first, then the smallest canon bodies.

// ---------------------------------------------------------------------------
// 0x00538eb0 (canon 26563-26641): queue-drain command.
// Outer list walk (do-while, sentinel break), per-entry pending queue:
// while the head node's derived completion test (next none && item none,
// recomputed from its current fields on every call) is false, splice the
// following node into the
// head (head reuses following node's item/next; following node is destroyed
// then pool-freed), or clear the head item when there is no following node;
// then, unless (skip && object's skip flag), apply the enabled/apply flag
// updates to the spliced-out object and notify change with 0x80000000.
// After the loop, destroy then pool-free the head node itself.
// ---------------------------------------------------------------------------

#[derive(Clone, Default)]
pub struct QueueObjectState {
    pub skip_flag: bool,
    pub first_flag: bool,
    pub gate_flag: bool,
    pub second_flag: bool,
    pub changed_calls: Vec<u32>,
}

pub struct QueueNodeState {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

impl QueueNodeState {
    /// Canon completion test for a queue node: a derived test recomputed
    /// from the node's current fields on every call — next is tested
    /// first, then item; the node is complete exactly when both are
    /// absent. There is no stored completion flag in canon.
    pub fn is_complete(&self) -> bool {
        self.next.is_none() && self.item.is_none()
    }
}

pub struct OuterNodeState {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

pub fn drain_queues(
    extract: &mut dyn FnMut(&mut i32, &mut i32, &mut i32) -> bool,
    entry_pending: &mut dyn FnMut(usize) -> Option<usize>,
    destroy_node: &mut dyn FnMut(usize),
    pool_free_node: &mut dyn FnMut(usize),
    console_mode: bool,
    console_print: &mut dyn FnMut(bool),
    outer_nodes: &mut [OuterNodeState],
    outer_head: usize,
    queue_nodes: &mut [QueueNodeState],
    objects: &mut [QueueObjectState],
) -> bool {
    let (mut enabled, mut apply, mut skip) = (1i32, 1i32, 1i32);
    if !extract(&mut enabled, &mut apply, &mut skip) {
        return false;
    }
    let mut node = Some(outer_head);
    // Canon: node pointer is the embedded list head (non-null), do-while.
    loop {
        let current = node.expect("embedded list head is non-null");
        if outer_nodes[current].next.is_none() && outer_nodes[current].item.is_none() {
            break;
        }
        let entry = outer_nodes[current].item;
        node = outer_nodes[current].next;
        let entry_id = entry.expect("canon calls through the entry unconditionally");
        {
            if let Some(pending) = entry_pending(entry_id) {
                while !queue_nodes[pending].is_complete() {
                    let following = queue_nodes[pending].next;
                    let object = queue_nodes[pending].item;
                    if let Some(following_id) = following {
                        queue_nodes[pending].next = queue_nodes[following_id].next;
                        queue_nodes[pending].item = queue_nodes[following_id].item;
                        queue_nodes[following_id].next = None;
                        destroy_node(following_id);
                        pool_free_node(following_id);
                    } else {
                        queue_nodes[pending].item = None;
                    }
                    let object_id = object.expect("canon dereferences the spliced-out object");
                    let flags = &mut objects[object_id];
                    if !(skip != 0 && flags.skip_flag) {
                        if enabled == 0 {
                            flags.first_flag = false;
                            flags.second_flag = false;
                        } else {
                            flags.first_flag = true;
                            if !flags.gate_flag {
                                flags.second_flag = apply != 0;
                            }
                        }
                        flags.changed_calls.push(0x8000_0000u32);
                    }
                }
                destroy_node(pending);
                pool_free_node(pending);
            }
        }
        if node.is_none() {
            break;
        }
    }
    if console_mode {
        console_print(enabled > 0);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005334e0 (canon 19634-19700): list every stage object: print name,
// on/off text chosen by (flags & 1), and its stage count. Do-while walk
// with sentinel break (next none && item none).
// ---------------------------------------------------------------------------

pub struct StageListNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

pub fn list_stage_objects(
    nodes: &[StageListNode],
    head: usize,
    name_of: &mut dyn FnMut(usize) -> String,
    flags_of: &mut dyn FnMut(usize) -> u8,
    count_of: &mut dyn FnMut(usize) -> i32,
    print_line: &mut dyn FnMut(&str, bool, i32),
) -> bool {
    let mut node = Some(head);
    loop {
        let current = node.expect("embedded list head is non-null");
        let item = nodes[current].item;
        let obj = match item {
            Some(o) => o,
            None => break,
        };
        node = nodes[current].next;
        let name = name_of(obj);
        let on = flags_of(obj) & 1 != 0;
        let count = count_of(obj);
        print_line(&name, on, count);
        if node.is_none() {
            break;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005309c0 (canon 37533-37621): find a named item in a linked list.
// Null name -> false. Walk from head; sentinel (next none && item none)
// breaks; first entry whose name compares equal (comparator returns 0)
// is written to output and true is returned.
// ---------------------------------------------------------------------------

pub struct NamedListLink {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

pub fn find_named_item(
    links: &[NamedListLink],
    head: usize,
    name: Option<&str>,
    name_of: &mut dyn FnMut(usize) -> String,
    compare: &mut dyn FnMut(&str, &str) -> i32,
    output: &mut Option<usize>,
) -> bool {
    let name = match name {
        Some(n) => n,
        None => return false,
    };
    let mut link = Some(head);
    while let Some(current) = link {
        if links[current].next.is_none() && links[current].item.is_none() {
            break;
        }
        let item = links[current].item.expect("canon dereferences the item name");
        let item_name = name_of(item);
        if compare(&item_name, name) == 0 {
            *output = Some(item);
            return true;
        }
        link = links[current].next;
    }
    false
}

// ---------------------------------------------------------------------------
// 0x00536740 (canon 27325-27416): set light colour from three ints.
// Extraction failure -> false. Owner (when present) resolves actor then
// light index 3. Range check is a single && chain in canon order
// (r>=0, g>=0, b>=0, r<=255, g<=255, b<=255). Colour components are
// (float)(value / 255.0): integer value divided by the double literal,
// then cast to float; alpha is 1.0f. Light colour if a light was found,
// otherwise the global colour.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Colour {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

pub fn set_light_colour(
    extract: &mut dyn FnMut(&mut i32, &mut i32, &mut i32) -> bool,
    owner_present: bool,
    resolve_light: &mut dyn FnMut() -> Option<usize>,
    light_colours: &mut [Colour],
    global_colour: &mut Colour,
) -> bool {
    let (mut red, mut green, mut blue) = (0i32, 0i32, 0i32);
    if !extract(&mut red, &mut green, &mut blue) {
        return false;
    }
    let mut light: Option<usize> = None;
    if owner_present {
        light = resolve_light();
    }
    if red >= 0 && green >= 0 && blue >= 0 && red <= 255 && green <= 255 && blue <= 255 {
        let colour = Colour {
            r: (red as f64 / 255.0) as f32,
            g: (green as f64 / 255.0) as f32,
            b: (blue as f64 / 255.0) as f32,
            a: 1.0,
        };
        match light {
            Some(idx) => light_colours[idx] = colour,
            None => *global_colour = colour,
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052c610 (canon 8433-8525): delegate to the object's set slot with
// (object, value, true) and return its unsigned result.
// ---------------------------------------------------------------------------

pub fn set_value_with_flag(set: &mut dyn FnMut(f32, bool) -> u32, value: f32) -> u32 {
    set(value, true)
}

// ---------------------------------------------------------------------------
// 0x005355c0 (canon 53217-53309): remove a visual effect.
// Duration local starts at the global default float. Extraction failure
// -> false. Missing reference falls back to the player reference. When a
// target exists and its model string length is > 0, the process worker is
// called with (reference, target model name). Then, if the thread-local
// console flag is set, print the removed message with the reference name
// (name getter called twice in canon: test then argument) or the plain
// message when the name is null.
// ---------------------------------------------------------------------------

pub struct EffectTarget {
    pub stored_len: u16,
    pub text: String,
    pub model_name: String,
}

impl EffectTarget {
    pub fn model_length(&self) -> usize {
        if self.stored_len == 0xffff {
            self.text.len()
        } else {
            self.stored_len as usize
        }
    }
}

pub fn remove_visual_effect(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut f32) -> bool,
    default_duration: f32,
    reference: Option<usize>,
    player_reference: usize,
    targets: &[EffectTarget],
    process_effect: &mut dyn FnMut(usize, &str),
    console_enabled: bool,
    name_of: &mut dyn FnMut(usize) -> Option<String>,
    print_named: &mut dyn FnMut(&str),
    print_plain: &mut dyn FnMut(),
) -> bool {
    let mut target: Option<usize> = None;
    let mut _duration = default_duration;
    if !extract(&mut target, &mut _duration) {
        return false;
    }
    let reference = reference.unwrap_or(player_reference);
    if let Some(t) = target {
        let target_ref = &targets[t];
        if target_ref.model_length() > 0 {
            process_effect(reference, &target_ref.model_name);
        }
    }
    if console_enabled {
        if name_of(reference).is_some() {
            let name = name_of(reference).expect("checked above");
            print_named(&name);
        } else {
            print_plain();
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052fe90 (canon 541-634): extract an unsigned value; when the object
// exists and its actor check passes, store the value through its worker.
// ---------------------------------------------------------------------------

pub fn store_extracted_value(
    extract: &mut dyn FnMut(&mut u32) -> bool,
    object: Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    store: &mut dyn FnMut(usize, u32),
) -> bool {
    let mut value = 0u32;
    if !extract(&mut value) {
        return false;
    }
    if let Some(obj) = object {
        if is_actor(obj) {
            store(obj, value);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00539d20 (canon 2643-2738): rename from an extracted result.
// No object -> true without extracting. Extraction failure -> false.
// With a result: actor objects take the first branch (string field D4,
// event 0x20, early true return); otherwise a form of type 0x16 takes
// string field 34 and event 4. Null result text becomes "".
// ---------------------------------------------------------------------------

pub fn rename_from_result(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    object: Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    form_of: &mut dyn FnMut(usize) -> usize,
    text_of: &mut dyn FnMut(usize) -> Option<String>,
    form_type: &mut dyn FnMut(usize) -> u8,
    set_string_d4: &mut dyn FnMut(usize, &str, u32),
    set_string_34: &mut dyn FnMut(usize, &str, u32),
    form_event: &mut dyn FnMut(usize, i32),
) -> bool {
    if let Some(obj) = object {
        let mut result: Option<usize> = None;
        if !extract(&mut result) {
            return false;
        }
        if let Some(result_id) = result {
            if is_actor(obj) {
                let name = text_of(result_id).unwrap_or_default();
                let form = form_of(obj);
                set_string_d4(form, &name, 0);
                form_event(form, 0x20);
                return true;
            }
            let form = form_of(obj);
            if form_type(form) == 0x16 {
                let name = text_of(result_id).unwrap_or_default();
                set_string_34(form, &name, 0);
                form_event(form, 4);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00527fb0 (canon 53339-53435): unlock a reference.
// No object -> false. Extraction failure -> false. With a lock: clear it
// (false), run the object clear worker, when as-owner > 0 set the extra
// (object, true) if an extra exists, then mark altered (true). Without a
// lock, a base of type 0x17 takes the base apply and the free apply
// (object, false). Console debug prints the object name afterwards.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn unlock_reference(
    extract: &mut dyn FnMut(&mut i32) -> bool,
    object: Option<usize>,
    lock_of: &mut dyn FnMut(usize) -> Option<usize>,
    lock_clear: &mut dyn FnMut(usize, bool),
    clear_object: &mut dyn FnMut(usize),
    extra_of: &mut dyn FnMut(usize) -> Option<usize>,
    extra_set: &mut dyn FnMut(usize, usize, bool),
    mark_altered: &mut dyn FnMut(usize, bool),
    base_type: &mut dyn FnMut(usize) -> u8,
    base_apply: &mut dyn FnMut(usize),
    free_apply: &mut dyn FnMut(usize, bool),
    console_debug: bool,
    name_of: &mut dyn FnMut(usize) -> String,
    print_line: &mut dyn FnMut(&str),
) -> bool {
    let obj = match object {
        Some(o) => o,
        None => return false,
    };
    let mut as_owner = 0i32;
    if !extract(&mut as_owner) {
        return false;
    }
    if let Some(lock) = lock_of(obj) {
        lock_clear(lock, false);
        clear_object(obj);
        if as_owner > 0 {
            if let Some(extra) = extra_of(obj) {
                extra_set(extra, obj, true);
            }
        }
        mark_altered(obj, true);
    } else if base_type(obj) == 0x17 {
        base_apply(obj);
        free_apply(obj, false);
    }
    if console_debug {
        let name = name_of(obj);
        print_line(&name);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0053f390 (canon 35233-35329): owner constructor. Reset writes zero to
// the five scalar fields (float field as 0.0f), then RemoveAll runs on the
// first three pointer arrays only (the fourth array is NOT cleared),
// then two bytes are zeroed and the last field is set to -1.
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct PointerArray {
    pub slots: Vec<Option<u64>>,
    pub capacity: u16,
    pub size: u16,
    pub effective: u16,
    pub grow: u16,
}

impl PointerArray {
    pub fn new() -> Self {
        PointerArray { slots: Vec::new(), capacity: 0, size: 0, effective: 0, grow: 1 }
    }
    pub fn remove_all(&mut self) {
        for i in 0..(self.size as usize) {
            self.slots[i] = None;
        }
        self.size = 0;
        self.effective = 0;
    }
}

#[derive(Default)]
pub struct ArrayOwner {
    pub field_60: i32,
    pub field_64: i32,
    pub field_68: f32,
    pub field_6c: i32,
    pub field_70: i32,
    pub arr74: PointerArray,
    pub arr84: PointerArray,
    pub arr94: PointerArray,
    pub arr_a4: PointerArray,
    pub byte_b4: u8,
    pub byte_b5: u8,
    pub field_c0: i32,
}

pub fn construct_array_owner() -> ArrayOwner {
    let mut owner = ArrayOwner {
        arr74: PointerArray::new(),
        arr84: PointerArray::new(),
        arr94: PointerArray::new(),
        arr_a4: PointerArray::new(),
        ..Default::default()
    };
    // Reset()
    owner.field_60 = 0;
    owner.field_64 = 0;
    owner.field_68 = 0.0;
    owner.field_6c = 0;
    owner.field_70 = 0;
    owner.arr74.remove_all();
    owner.arr84.remove_all();
    owner.arr94.remove_all();
    owner.byte_b4 = 0;
    owner.byte_b5 = 0;
    owner.field_c0 = -1;
    owner
}

// ---------------------------------------------------------------------------
// 0x00537e30 (canon 49505-49604): reset-all command. Build the pair
// (address constant 0x00dd74d4, 0), apply it to the manager, refresh the
// player, set modes (6, 0xc) then (1, 0), walk the outer list and each
// item's inner list refreshing every non-null entry, then the final call.
// ---------------------------------------------------------------------------

pub struct ResetOuterNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}
pub struct ResetInnerNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}
pub struct ResetInnerItem {
    pub entries: Vec<Option<usize>>,
    pub inner_head: usize,
}

pub fn reset_all(
    manager_apply: &mut dyn FnMut(u32, i32),
    player_refresh: &mut dyn FnMut(),
    set_mode: &mut dyn FnMut(i32, i32),
    outer_nodes: &[ResetOuterNode],
    outer_head: usize,
    inner_nodes: &[ResetInnerNode],
    inner_items: &[ResetInnerItem],
    entry_refresh: &mut dyn FnMut(usize),
    final_call: &mut dyn FnMut(),
) -> bool {
    manager_apply(0x00dd_74d4, 0);
    player_refresh();
    set_mode(6, 0xc);
    set_mode(1, 0);
    let mut outer = Some(outer_head);
    while let Some(current) = outer {
        if let Some(item) = outer_nodes[current].item {
            let inner_item = &inner_items[item];
            let mut inner = Some(inner_item.inner_head);
            while let Some(inner_current) = inner {
                if let Some(sub) = inner_nodes[inner_current].item {
                    let sub_item = &inner_items[sub];
                    for entry in &sub_item.entries {
                        if let Some(e) = entry {
                            entry_refresh(*e);
                        }
                    }
                }
                inner = inner_nodes[inner_current].next;
            }
        }
        outer = outer_nodes[current].next;
    }
    final_call();
    true
}

// ---------------------------------------------------------------------------
// 0x0052cf70 (canon 19038-19138): set actor processing flag.
// The actor check runs on the (required) object first; extraction failure
// -> false. A successful cast sets processing = (enable != 0) via the
// canon if/else, then the debug flag at offset 0x250 gates the print.
// ---------------------------------------------------------------------------

pub fn set_actor_processing(
    is_actor: bool,
    extract: &mut dyn FnMut(&mut i32) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    processing: &mut [bool],
    debug_flag: bool,
    name_of: &mut dyn FnMut(usize) -> String,
    print_line: &mut dyn FnMut(&str, bool),
) -> bool {
    if is_actor {
        let mut enable = 0i32;
        if !extract(&mut enable) {
            return false;
        }
        if let Some(actor) = cast_actor() {
            if enable == 0 {
                processing[actor] = false;
            } else {
                processing[actor] = true;
            }
            if debug_flag {
                let name = name_of(actor);
                print_line(&name, processing[actor]);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00536aa0 (canon 5405-5506): set a float value. Value starts 0.0f;
// extraction failure -> false; null object -> false (after extraction).
// When the global counter is > 1, notify (context, 0x116c, object,
// value promoted to double) and return; else call the set slot
// (object, value, 1).
// ---------------------------------------------------------------------------

pub fn set_float_value(
    extract: &mut dyn FnMut(&mut f32) -> bool,
    object: Option<usize>,
    global_counter: i32,
    notify: &mut dyn FnMut(usize, f64),
    set_slot: &mut dyn FnMut(usize, f32, i32),
) -> bool {
    let mut value = 0.0f32;
    if !extract(&mut value) {
        return false;
    }
    let obj = match object {
        Some(o) => o,
        None => return false,
    };
    if global_counter > 1 {
        notify(obj, value as f64);
        return true;
    }
    set_slot(obj, value, 1);
    true
}

// ---------------------------------------------------------------------------
// 0x0052fb00 (canon 4456-4559): fetch the current object; when present,
// set its byte at offset 0x16c to 1. Always returns true.
// ---------------------------------------------------------------------------

pub fn mark_current_object(get_current: &mut dyn FnMut() -> Option<usize>, flags: &mut [u8]) -> bool {
    if let Some(obj) = get_current() {
        flags[obj] = 1;
    }
    true
}

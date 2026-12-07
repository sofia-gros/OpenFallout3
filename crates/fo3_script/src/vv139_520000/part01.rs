//! Part 01: smallest canon bodies first (size order from VV-128 notes).

// ---------------------------------------------------------------------------
// 0x00530e30 (canon 53088-53216): add every eligible spell in the global
// list to the player. Walk from the list head while the node exists and
// the remaining count (nodes with a non-null item, counted from that
// node) is non-zero; per node, the item state getter is evaluated in the
// || chain (0, then 2, then 3) and the player add runs only on a match.
// ---------------------------------------------------------------------------

pub struct SpellListNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

fn spell_count_from(nodes: &[SpellListNode], start: usize) -> u32 {
    let mut n = 0u32;
    let mut p = Some(start);
    while let Some(current) = p {
        if nodes[current].item.is_some() {
            n += 1;
        }
        p = nodes[current].next;
    }
    n
}

pub fn add_all_spells(
    nodes: &[SpellListNode],
    head: usize,
    item_state: &mut dyn FnMut(usize) -> i32,
    player_add: &mut dyn FnMut(usize) -> bool,
    print_line: &mut dyn FnMut(&str, u32),
) -> bool {
    let mut node = Some(head);
    let mut count = 0u32;
    while let Some(current) = node {
        if spell_count_from(nodes, current) == 0 {
            break;
        }
        if let Some(item) = nodes[current].item {
            if item_state(item) == 0 || item_state(item) == 2 || item_state(item) == 3 {
                if player_add(item) {
                    count += 1;
                }
            }
        }
        node = nodes[current].next;
    }
    print_line("%d spells added to Player Character", count);
    true
}

// ---------------------------------------------------------------------------
// 0x00522f80 (canon 1446-1578): when the actor exists and its scene
// getter (evaluated twice in canon: test, then call) returns a scene,
// apply 0x14 to the scene.
// ---------------------------------------------------------------------------

pub fn apply_scene_value(
    actor: Option<usize>,
    get_scene: &mut dyn FnMut(usize) -> Option<usize>,
    apply: &mut dyn FnMut(usize, i32),
) -> bool {
    if let Some(actor_id) = actor {
        if get_scene(actor_id).is_some() {
            let scene = get_scene(actor_id).expect("checked above");
            apply(scene, 0x14);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00527e70 (canon 22447-22579): lock a reference. No object -> false;
// extraction failure -> false. The flag-4 clear runs before the lock is
// fetched. Without a lock, a base of type 0x17 takes the door path with
// the level clamped to [0, 5] (below 0 -> 0, 6 or above -> 5) and the
// local level is replaced; otherwise a lock is created. With a lock: a
// non-zero level is stored as a signed byte, the lock is updated (true),
// the object is refreshed, the extra is applied (object, false) when the
// owner flag is positive and an extra exists, then altered (true) is
// marked. The debug print runs last.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn lock_reference(
    extract: &mut dyn FnMut(&mut i32, &mut i32) -> bool,
    object: Option<usize>,
    flag4_check: &mut dyn FnMut(usize) -> bool,
    flag4_clear: &mut dyn FnMut(usize, bool, bool),
    lock_of: &mut dyn FnMut(usize) -> Option<usize>,
    base_type: &mut dyn FnMut(usize) -> u8,
    door_apply: &mut dyn FnMut(usize, i32),
    free_apply: &mut dyn FnMut(usize, bool),
    create_lock: &mut dyn FnMut(usize) -> Option<usize>,
    lock_state: &mut [i8],
    lock_update: &mut dyn FnMut(usize, bool),
    refresh: &mut dyn FnMut(usize),
    extra_of: &mut dyn FnMut(usize) -> Option<usize>,
    extra_apply: &mut dyn FnMut(usize, usize, bool),
    mark_altered: &mut dyn FnMut(usize, bool),
    console_debug: bool,
    name_of: &mut dyn FnMut(usize) -> String,
    print_line: &mut dyn FnMut(&str, &str, i32),
) -> bool {
    let obj = match object {
        Some(o) => o,
        None => return false,
    };
    let mut lock_level = 0i32;
    let mut as_owner = 0i32;
    if !extract(&mut lock_level, &mut as_owner) {
        return false;
    }
    if flag4_check(obj) {
        flag4_clear(obj, false, true);
    }
    let mut lock = lock_of(obj);
    if lock.is_none() {
        if base_type(obj) == 0x17 {
            let level = if lock_level < 0 {
                0
            } else if lock_level >= 6 {
                5
            } else {
                lock_level
            };
            door_apply(obj, level);
            free_apply(obj, false);
            lock_level = level;
        } else {
            lock = create_lock(obj);
        }
    }
    if let Some(lock_id) = lock {
        if lock_level != 0 {
            lock_state[lock_id] = lock_level as i8;
        }
        lock_update(lock_id, true);
        refresh(obj);
        if as_owner > 0 {
            if let Some(extra) = extra_of(obj) {
                extra_apply(extra, obj, false);
            }
        }
        mark_altered(obj, true);
    }
    if console_debug {
        let name = name_of(obj);
        print_line("Locked %s with lock level %d", &name, lock_level);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00530c50 (canon 47868-48004): add an item / item list to an actor.
// Extraction failure -> false. With an actor: the context getter runs,
// a collection is constructed, the form type is read unconditionally
// (a missing form traps, as in canon). Other types: add only when the
// eligibility check (evaluated first) passes and the value is non-zero,
// else the failure flag is set. Type 0x34: the component add runs with
// the context. Type 0x55 with a zero value fails; otherwise the form
// list is walked (do-while, sentinel break) adding eligible items.
// Failure prints the script error. The collection is then applied with
// (flag == 1), and an actor that is not the player and can update takes
// the base apply with its extra (true). The collection is destroyed
// last.
// ---------------------------------------------------------------------------

pub struct ItemListNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn add_item_to_actor(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32, &mut i32) -> bool,
    actor: Option<usize>,
    player: usize,
    actor_context: &mut dyn FnMut(usize, i32) -> usize,
    collection_new: &mut dyn FnMut(),
    collection_add: &mut dyn FnMut(usize, i32, i32),
    component_add: &mut dyn FnMut(usize, i32, &mut Vec<(usize, i32)>, i32),
    form_type: &mut dyn FnMut(usize) -> u8,
    form_eligible: &mut dyn FnMut(usize) -> bool,
    list_nodes: &[ItemListNode],
    list_head: &mut dyn FnMut(usize) -> usize,
    error_print: &mut dyn FnMut(&str),
    script_name: &mut dyn FnMut() -> String,
    collection_apply: &mut dyn FnMut(usize, bool),
    is_actor: &mut dyn FnMut(usize) -> bool,
    can_update: &mut dyn FnMut(usize) -> bool,
    extra_of: &mut dyn FnMut(usize, bool) -> usize,
    base_apply: &mut dyn FnMut(usize, usize),
    collection_drop: &mut dyn FnMut(),
    collected: &mut Vec<(usize, i32)>,
) -> bool {
    let mut form: Option<usize> = None;
    let mut value = 0i32;
    let mut flag = 0i32;
    if !extract(&mut form, &mut value, &mut flag) {
        return false;
    }
    if let Some(actor_id) = actor {
        let context = actor_context(actor_id, 0);
        collection_new();
        let form_id = form.expect("canon reads the form type unconditionally");
        let mut ok = true;
        let t = form_type(form_id);
        if t != 0x34 && t != 0x55 {
            if form_eligible(form_id) && value != 0 {
                collection_add(form_id, value, 0);
                collected.push((form_id, value));
            } else {
                ok = false;
            }
        } else if t == 0x34 {
            component_add(context, value, collected, 0);
        } else if value == 0 {
            ok = false;
        } else {
            let mut node = Some(list_head(form_id));
            while let Some(current) = node {
                if list_nodes[current].next.is_none() && list_nodes[current].item.is_none() {
                    break;
                }
                let item = list_nodes[current].item;
                node = list_nodes[current].next;
                let item_id = item.expect("canon dereferences the list item");
                if form_eligible(item_id) {
                    collection_add(item_id, value, 0);
                    collected.push((item_id, value));
                }
                if node.is_none() {
                    break;
                }
            }
        }
        if !ok {
            let name = script_name();
            error_print(&name);
        }
        collection_apply(actor_id, flag == 1);
        if is_actor(actor_id) && actor_id != player && can_update(actor_id) {
            let extra = extra_of(actor_id, true);
            base_apply(actor_id, extra);
        }
        collection_drop();
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00536910 (canon 52539-52675): build a query record (count 0, type
// 18, active true, the given float value) and dispatch it against the
// object's inner object with the shared callback.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct QueryRecord {
    pub count: i32,
    pub active: bool,
    pub kind: i32,
    pub value: f32,
}

pub fn dispatch_query(
    object: usize,
    value: f32,
    get_inner: &mut dyn FnMut(usize) -> usize,
    dispatch: &mut dyn FnMut(usize, &QueryRecord),
) {
    let query = QueryRecord { count: 0, active: true, kind: 18, value };
    let inner = get_inner(object);
    dispatch(inner, &query);
}

// ---------------------------------------------------------------------------
// 0x0052f830 (canon 9832-9969): when the owner exists, apply 0 to it.
// ---------------------------------------------------------------------------

pub fn apply_zero_to_owner(owner: Option<usize>, apply: &mut dyn FnMut(usize, i32)) -> bool {
    if let Some(owner_id) = owner {
        apply(owner_id, 0);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00524a10 (canon 13012-13150): repair an actor's values. When the
// actor exists and its actor check passes: read the current and base
// values for index 16 (in that order), store the difference (base -
// current, float arithmetic) back to 16, then store the global float
// (999.0, read from the binary image) to indices 29, 30, 27, 28, 25,
// 26, 31 in that order.
// ---------------------------------------------------------------------------

pub fn repair_actor_values(
    actor: Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    get_value: &mut dyn FnMut(usize, i32) -> f32,
    get_base_value: &mut dyn FnMut(usize, i32) -> f32,
    set_value: &mut dyn FnMut(usize, i32, f32),
) -> bool {
    if let Some(actor_id) = actor {
        if is_actor(actor_id) {
            let current = get_value(actor_id, 16);
            let base = get_base_value(actor_id, 16);
            let difference = base - current;
            set_value(actor_id, 16, difference);
            for index in [29, 30, 27, 28, 25, 26, 31] {
                set_value(actor_id, index, 999.0f32);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00531910 (canon 11056-11194): select a world object. Extraction
// failure -> false. The world comes from the manager; when missing, the
// context world is used and its absence returns false. The cleanup runs
// when its global exists. The result is the first search, else the
// second search, else the context search (0, first, second, world).
// With a result: the global call runs, then the player is set (0,
// result). The player active byte is set last, on every success path.
// ---------------------------------------------------------------------------

pub fn select_world_object(
    extract: &mut dyn FnMut(&mut i32, &mut i32) -> bool,
    manager_world: &mut dyn FnMut() -> Option<usize>,
    context_world: &mut dyn FnMut() -> Option<usize>,
    cleanup_present: bool,
    cleanup: &mut dyn FnMut(),
    search_first: &mut dyn FnMut(usize, i32, i32) -> Option<usize>,
    search_second: &mut dyn FnMut(usize, i32, i32) -> Option<usize>,
    context_search: &mut dyn FnMut(i32, i32, i32, usize) -> Option<usize>,
    global_call: &mut dyn FnMut(),
    player_set: &mut dyn FnMut(i32, usize),
    player_active: &mut bool,
) -> bool {
    let mut first = 0i32;
    let mut second = 0i32;
    if !extract(&mut first, &mut second) {
        return false;
    }
    let world = match manager_world() {
        Some(w) => w,
        None => match context_world() {
            Some(w) => w,
            None => return false,
        },
    };
    if cleanup_present {
        cleanup();
    }
    let mut result = search_first(world, first, second);
    if result.is_none() {
        result = search_second(world, first, second);
        if result.is_none() {
            result = context_search(0, first, second, world);
        }
    }
    if let Some(result_id) = result {
        global_call();
        player_set(0, result_id);
    }
    *player_active = true;
    true
}

// ---------------------------------------------------------------------------
// 0x0053bcb0 (canon 38644-38784): add a spell to an actor. Extraction
// failure -> false. With an object that casts to an actor: a successful
// add sets the result to 1.0 and prints the added line; when the actor
// is the player, the notification is built (spell name, then the
// setting string) and shown with the icon text, type 0, no sound and a
// 2.0f duration. A failed add prints the not-added line. A null spell
// name reads as the empty string.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn add_spell_to_actor(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    add_spell: &mut dyn FnMut(usize, usize) -> bool,
    spell_name: &mut dyn FnMut(usize) -> Option<String>,
    actor_name: &mut dyn FnMut(usize) -> String,
    player: usize,
    setting_string: &mut dyn FnMut() -> String,
    print_line: &mut dyn FnMut(&str),
    notify: &mut dyn FnMut(&str, i32, &str, Option<&str>, f32),
    result: &mut f64,
) -> bool {
    let mut spell: Option<usize> = None;
    if !extract(&mut spell) {
        return false;
    }
    if let Some(obj) = object {
        if let Some(actor) = cast_actor(obj) {
            let spell_id = spell.expect("canon dereferences the spell");
            if add_spell(actor, spell_id) {
                *result = 1.0;
                let name = spell_name(spell_id).unwrap_or_default();
                let owner = actor_name(actor);
                print_line(&format!("Actor Effect '{}' added to {}", name, owner));
                if actor == player {
                    let added = setting_string();
                    let name = spell_name(spell_id).unwrap_or_default();
                    let message = format!("{} {}", name, added);
                    let icon = "Interface\\Icons\\Message Icons\\glow_message_vaultboy_very_happy.dds".to_string();
                    notify(&message, 0, &icon, None, 2.0f32);
                }
            } else {
                let name = spell_name(spell_id).unwrap_or_default();
                let owner = actor_name(actor);
                print_line(&format!("Actor Effect '{}' not added to {}", name, owner));
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005285b0 (canon 18832-18975): when the owner exists and its link
// getter (evaluated twice in canon) returns a link, resolve the target
// and run the flame query into the result (boolean result widened to
// double). A non-zero result runs the target's first apply, then the
// second apply with options (0.0f, true, false, false, false, false).
// The debug print reads the result last. A null resolved target traps
// on the applies, as in canon.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FlameOptions {
    pub value: f32,
    pub first: bool,
    pub second: bool,
    pub third: bool,
    pub fourth: bool,
    pub fifth: bool,
}

pub fn remove_flames(
    owner: Option<usize>,
    get_link: &mut dyn FnMut(usize) -> Option<usize>,
    resolve: &mut dyn FnMut(usize) -> Option<usize>,
    query: &mut dyn FnMut(Option<usize>) -> bool,
    target_apply_first: &mut dyn FnMut(usize),
    target_apply_options: &mut dyn FnMut(usize, &FlameOptions),
    console_debug: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    if let Some(owner_id) = owner {
        if get_link(owner_id).is_some() {
            let link = get_link(owner_id).expect("checked above");
            let target = resolve(link);
            *result = if query(target) { 1.0 } else { 0.0 };
            if *result != 0.0 {
                let target_id = target.expect("canon dereferences the target");
                target_apply_first(target_id);
                let options = FlameOptions {
                    value: 0.0,
                    first: true,
                    second: false,
                    third: false,
                    fourth: false,
                    fifth: false,
                };
                target_apply_options(target_id, &options);
            }
            if console_debug {
                print_line("AddFlames >> %0.2f", *result);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005305e0 (canon 4301-4449): when the global state exists, set its
// enabled byte (offset 0x218) to true.
// ---------------------------------------------------------------------------

pub fn enable_global_state(state_enabled: Option<&mut bool>) -> bool {
    if let Some(enabled) = state_enabled {
        *enabled = true;
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005231d0 (canon 342-496): callback on an actor. When the actor
// exists and its check slot passes: if the actor byte flag is set, the
// process state's byte (offset 0x125) is set to 1; then the extras
// apply runs with the actor.
// ---------------------------------------------------------------------------

pub fn actor_callback(
    actor: Option<usize>,
    check: &mut dyn FnMut(usize) -> bool,
    actor_flag: &mut dyn FnMut(usize) -> bool,
    process_of: &mut dyn FnMut(usize) -> usize,
    process_flags: &mut [u8],
    extras_apply: &mut dyn FnMut(usize),
) -> bool {
    if let Some(actor_id) = actor {
        if check(actor_id) {
            if actor_flag(actor_id) {
                let process = process_of(actor_id);
                process_flags[process] = 1;
            }
            extras_apply(actor_id);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00528690 (canon 20130-20286): when the object exists and its value
// getter (slot 116, evaluated twice in canon: test, then assignment)
// returns a value, the result is the byte count function of the value's
// inner object, widened to double. The debug print reads the result.
// ---------------------------------------------------------------------------

pub fn remove_flames_query(
    object: Option<usize>,
    get_value_object: &mut dyn FnMut(usize) -> Option<usize>,
    inner_of: &mut dyn FnMut(usize) -> usize,
    count_of: &mut dyn FnMut(usize) -> u8,
    console_debug: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    if let Some(obj) = object {
        if get_value_object(obj).is_some() {
            if let Some(value) = get_value_object(obj) {
                let inner = inner_of(value);
                *result = count_of(inner) as f64;
            }
            if console_debug {
                print_line("RemoveFlames >> %0.2f", *result);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052b9a0 (canon 18638-18794): forward to the riding query with
// (object, 0, 0, result), print the result when the debug flag is set,
// and return the query's own result.
// ---------------------------------------------------------------------------

pub fn riding_horse_query(
    object: Option<usize>,
    query: &mut dyn FnMut(Option<usize>, i32, i32, &mut f64) -> bool,
    console_debug: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    let returned = query(object, 0, 0, result);
    if console_debug {
        print_line("Is actor riding horse >> %0.2f", *result);
    }
    returned
}

// ---------------------------------------------------------------------------
// 0x005314d0 (canon 41273-41430): open the scene-graph viewer. The
// global callback is assigned first. The viewer is created with the
// renderer fields (0x0c first, then 0x08), the renderer global, the
// world title, both coordinates as the 0x80000000 bit pattern, and
// 800 x 600. A present reference attaches its node value. The two
// interface graphs follow; the menu-extra graph only when its global
// exists; the splatter graph only when the menu exists and its active
// count (unsigned short at 0xa8) is positive.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn open_scene_viewer(
    set_callback: &mut dyn FnMut(),
    renderer_field_0c: i32,
    renderer_field_08: i32,
    renderer_global: i32,
    create_viewer: &mut dyn FnMut(i32, i32, i32, &str, i32, i32, i32, i32) -> usize,
    reference: Option<usize>,
    reference_node: &mut dyn FnMut(usize) -> i32,
    attach: &mut dyn FnMut(usize, i32),
    add_graph: &mut dyn FnMut(usize, usize, &str),
    interface_graph: usize,
    interface_3d_graph: usize,
    menu_extra: Option<usize>,
    menu: Option<usize>,
    menu_active: &mut dyn FnMut(usize) -> bool,
) -> bool {
    set_callback();
    let viewer = create_viewer(
        renderer_field_0c,
        renderer_field_08,
        renderer_global,
        "Fallout World Scene Graph",
        0x8000_0000u32 as i32,
        0x8000_0000u32 as i32,
        800,
        600,
    );
    if let Some(reference_id) = reference {
        let node = reference_node(reference_id);
        attach(viewer, node);
    }
    add_graph(viewer, interface_graph, "Fallout Interface Scene Graph");
    add_graph(viewer, interface_3d_graph, "Fallout Interface 3D Object Scene Graph");
    if let Some(extra) = menu_extra {
        add_graph(viewer, extra, "Fallout Rendered Menu 3D Scene Graph");
    }
    let active = match menu {
        Some(menu_id) => menu_active(menu_id),
        None => false,
    };
    if active {
        let menu_id = menu.expect("checked above");
        add_graph(viewer, menu_id, "Fallout Screen Splatter Scene Graph");
    }
    true
}

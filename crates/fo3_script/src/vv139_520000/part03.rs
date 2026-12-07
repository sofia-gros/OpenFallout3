//! Part 03: remaining canon bodies read in this lane.

// ---------------------------------------------------------------------------
// 0x00536ca0 (canon 22204-22375): toggle combat debug options. The
// option text buffer starts as the empty string; extraction failure ->
// false. An empty option computes "any" over the options in canon
// order (cover, threats, groups read directly; groups2, targets,
// coversearch, search, coversearch2, coversearchtext, covertext, text,
// guard, cluster, unreach, events, plos, area read through the value
// getter; color and size are not part of the chain), then writes !any
// to every chained option in canon assignment order (cover, threats,
// groups, groups2, targets, coversearch, coversearch2, search,
// coversearchtext, covertext, text, guard, cluster, unreach, events,
// plos, area). Named options toggle in the canon branch order, each
// with its own read pattern (direct field or getter) for the toggle
// and for the printed state, exactly as written in canon. The size
// option subtracts (double)0.1f from the getter value in double,
// stores it as float, resets to 1.0f when the getter then reads
// <= (double)0.05f. Unknown options print the unknown line. All prints
// are gated by the thread-local debug flag.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default)]
pub struct BoolOption {
    pub value: bool,
}

fn option_get(option: &BoolOption) -> bool {
    option.value
}

pub struct CombatDebugOptions {
    pub cover: BoolOption,
    pub covertext: BoolOption,
    pub coversearch: BoolOption,
    pub coversearchtext: BoolOption,
    pub coversearch2: BoolOption,
    pub threats: BoolOption,
    pub groups: BoolOption,
    pub groups2: BoolOption,
    pub targets: BoolOption,
    pub search: BoolOption,
    pub guard: BoolOption,
    pub cluster: BoolOption,
    pub text: BoolOption,
    pub color: BoolOption,
    pub unreach: BoolOption,
    pub events: BoolOption,
    pub plos: BoolOption,
    pub area: BoolOption,
    pub size: f32,
}

impl Default for CombatDebugOptions {
    fn default() -> Self {
        CombatDebugOptions {
            cover: BoolOption::default(),
            covertext: BoolOption::default(),
            coversearch: BoolOption::default(),
            coversearchtext: BoolOption::default(),
            coversearch2: BoolOption::default(),
            threats: BoolOption::default(),
            groups: BoolOption::default(),
            groups2: BoolOption::default(),
            targets: BoolOption::default(),
            search: BoolOption::default(),
            guard: BoolOption::default(),
            cluster: BoolOption::default(),
            text: BoolOption::default(),
            color: BoolOption::default(),
            unreach: BoolOption::default(),
            events: BoolOption::default(),
            plos: BoolOption::default(),
            area: BoolOption::default(),
            size: 0.0,
        }
    }
}

pub fn toggle_combat_debug(
    extract: &mut dyn FnMut(&mut String) -> bool,
    options: &mut CombatDebugOptions,
    debug_enabled: bool,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut option = String::new();
    if !extract(&mut option) {
        return false;
    }
    let on_off = |v: bool| if v { "On" } else { "Off" };
    if option.is_empty() {
        let any = options.cover.value
            || options.threats.value
            || options.groups.value
            || option_get(&options.groups2)
            || option_get(&options.targets)
            || option_get(&options.coversearch)
            || option_get(&options.search)
            || option_get(&options.coversearch2)
            || option_get(&options.coversearchtext)
            || option_get(&options.covertext)
            || option_get(&options.text)
            || option_get(&options.guard)
            || option_get(&options.cluster)
            || option_get(&options.unreach)
            || option_get(&options.events)
            || option_get(&options.plos)
            || option_get(&options.area);
        let new_value = !any;
        options.cover.value = new_value;
        options.threats.value = new_value;
        options.groups.value = new_value;
        options.groups2.value = new_value;
        options.targets.value = new_value;
        options.coversearch.value = new_value;
        options.coversearch2.value = new_value;
        options.search.value = new_value;
        options.coversearchtext.value = new_value;
        options.covertext.value = new_value;
        options.text.value = new_value;
        options.guard.value = new_value;
        options.cluster.value = new_value;
        options.unreach.value = new_value;
        options.events.value = new_value;
        options.plos.value = new_value;
        options.area.value = new_value;
        if debug_enabled {
            print_line(format!("All Combat debugging turned {}", on_off(!any)));
        }
    } else if option.eq_ignore_ascii_case("cover") {
        options.cover.value = !options.cover.value;
        if debug_enabled {
            print_line(format!("Combat Cover Reservations debugging turned {}", on_off(options.cover.value)));
        }
    } else if option.eq_ignore_ascii_case("covertext") {
        options.covertext.value = !options.covertext.value;
        if debug_enabled {
            print_line(format!("Combat Cover Reservations debug text turned {}", on_off(option_get(&options.covertext))));
        }
    } else if option.eq_ignore_ascii_case("cover2") || option.eq_ignore_ascii_case("coversearch") {
        options.coversearch.value = !options.coversearch.value;
        if debug_enabled {
            print_line(format!("Combat Cover Search debugging turned {}", on_off(option_get(&options.coversearch))));
        }
    } else if option.eq_ignore_ascii_case("cover2text") || option.eq_ignore_ascii_case("coversearchtext") {
        options.coversearchtext.value = !option_get(&options.coversearchtext);
        if debug_enabled {
            print_line(format!("Combat Cover Search debug text turned {}", on_off(option_get(&options.coversearchtext))));
        }
    } else if option.eq_ignore_ascii_case("cover3") || option.eq_ignore_ascii_case("coversearch2") {
        options.coversearch2.value = !option_get(&options.coversearch2);
        if debug_enabled {
            print_line(format!("Combat Secondary Cover Search debugging turned {}", on_off(option_get(&options.coversearch2))));
        }
    } else if option.eq_ignore_ascii_case("threats") {
        options.threats.value = !option_get(&options.threats);
        if debug_enabled {
            print_line(format!("Combat Threat debugging turned {}", on_off(option_get(&options.threats))));
        }
    } else if option.eq_ignore_ascii_case("groups") {
        options.groups.value = !option_get(&options.groups);
        if debug_enabled {
            print_line(format!("Combat Group debugging turned {}", on_off(option_get(&options.groups))));
        }
    } else if option.eq_ignore_ascii_case("groups2") {
        options.groups2.value = !option_get(&options.groups2);
        if debug_enabled {
            print_line(format!("Combat Group 2 debugging turned {}", on_off(option_get(&options.groups2))));
        }
    } else if option.eq_ignore_ascii_case("targets") {
        options.targets.value = !option_get(&options.targets);
        if debug_enabled {
            print_line(format!("Combat Target debugging turned {}", on_off(option_get(&options.targets))));
        }
    } else if option.eq_ignore_ascii_case("search") {
        options.search.value = !option_get(&options.search);
        if debug_enabled {
            print_line(format!("Combat Search debugging turned {}", on_off(option_get(&options.search))));
        }
    } else if option.eq_ignore_ascii_case("guard") {
        options.guard.value = !option_get(&options.guard);
        if debug_enabled {
            print_line(format!("Combat Guard Radius debugging turned {}", on_off(option_get(&options.guard))));
        }
    } else if option.eq_ignore_ascii_case("cluster") || option.eq_ignore_ascii_case("clusters") {
        options.cluster.value = !option_get(&options.cluster);
        if debug_enabled {
            print_line(format!("Combat Group Cluster debugging turned {}", on_off(option_get(&options.cluster))));
        }
    } else if option.eq_ignore_ascii_case("text") {
        options.text.value = !option_get(&options.text);
        if debug_enabled {
            print_line(format!("Combat Attacker Text debugging turned {}", on_off(option_get(&options.text))));
        }
    } else if option.eq_ignore_ascii_case("color") {
        options.color.value = !option_get(&options.color);
        if debug_enabled {
            print_line(format!(
                "Combat Debug Text color changed to {}",
                if option_get(&options.color) { "Dark" } else { "Light" }
            ));
        }
    } else if option.eq_ignore_ascii_case("size") {
        options.size = (options.size as f64 - 0.1f32 as f64) as f32;
        if options.size as f64 <= 0.05f32 as f64 {
            options.size = 1.0;
        }
        if debug_enabled {
            print_line(format!("Combat Debug Text size changed to {:.2}", options.size as f64));
        }
    } else if option.eq_ignore_ascii_case("unreach") || option.eq_ignore_ascii_case("unreachable") {
        options.unreach.value = !option_get(&options.unreach);
        if debug_enabled {
            print_line(format!("Combat Unreachable Locations debugging turned {}", on_off(option_get(&options.unreach))));
        }
    } else if option.eq_ignore_ascii_case("events") {
        options.events.value = !option_get(&options.events);
        if debug_enabled {
            print_line(format!("Combat Detection Events debugging turned {}", on_off(option_get(&options.events))));
        }
    } else if option.eq_ignore_ascii_case("plos") {
        options.plos.value = !option_get(&options.plos);
        if debug_enabled {
            print_line(format!("Combat Projectile LOS debugging turned {}", on_off(option_get(&options.plos))));
        }
    } else if option.eq_ignore_ascii_case("area") {
        options.area.value = !option_get(&options.area);
        if debug_enabled {
            print_line(format!("Combat Area debugging turned {}", on_off(option_get(&options.area))));
        }
    } else if debug_enabled {
        print_line(format!("Unknown option '{}'", option));
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052cc00 (canon 13227-13400): adjust disposition. The object's
// disposition check runs before extraction (a missing object traps on
// the virtual call, as in canon). Extraction failure -> false. When
// both the extracted current disposition and the object's own
// disposition exist: difference = disposition's diff (current, 0);
// actor value = target - difference; the apply runs with the actor
// value narrowed to float.
// ---------------------------------------------------------------------------

pub fn adjust_disposition(
    object: Option<usize>,
    disposition_check: &mut dyn FnMut(usize) -> bool,
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32) -> bool,
    difference_of: &mut dyn FnMut(usize, usize, i32) -> i32,
    apply: &mut dyn FnMut(usize, usize, f32),
) -> bool {
    let object_id = object.expect("canon calls through the object unconditionally");
    let disposition = if disposition_check(object_id) { Some(object_id) } else { None };
    let mut current: Option<usize> = None;
    let mut target = 0i32;
    if !extract(&mut current, &mut target) {
        return false;
    }
    if let (Some(current_id), Some(disposition_id)) = (current, disposition) {
        let difference = difference_of(disposition_id, current_id, 0);
        let actor_value = target - difference;
        apply(disposition_id, current_id, actor_value as f32);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0053eae0 (canon 38340-38516): list console commands and script
// functions. The extraction result is ignored. Each table entry is
// shown when the search text is empty or the contains check passes on
// help, long name, or short name (in that order, short-circuited).
// The printed shape depends on the presence and length of the help
// and short name, in canon order. When the search is non-empty, the
// game-settings strings follow (entry 0 is never printed but is still
// freed; the contains check is skipped for it), then the ini-settings
// strings under the same rule.
// ---------------------------------------------------------------------------

pub struct CommandEntry {
    pub long_name: String,
    pub short_name: Option<String>,
    pub help_text: Option<String>,
}

fn list_table(
    table: &[CommandEntry],
    search: &str,
    contains: &mut dyn FnMut(Option<&str>, &str) -> bool,
    print_line: &mut dyn FnMut(String),
) {
    for entry in table {
        if search.is_empty()
            || contains(entry.help_text.as_deref(), search)
            || contains(Some(&entry.long_name), search)
            || contains(entry.short_name.as_deref(), search)
        {
            let help = entry.help_text.as_deref();
            let short = entry.short_name.as_deref();
            if let Some(help_text) = help {
                if !help_text.is_empty() {
                    match short {
                        Some(short_name) if !short_name.is_empty() => {
                            print_line(format!("{} ({}) -> {}", entry.long_name, short_name, help_text))
                        }
                        _ => print_line(format!("{} -> {}", entry.long_name, help_text)),
                    }
                    continue;
                }
            }
            match short {
                Some(short_name) if !short_name.is_empty() => {
                    print_line(format!("{} ({})", entry.long_name, short_name))
                }
                _ => print_line(entry.long_name.clone()),
            }
        }
    }
}

fn list_settings(
    strings: Vec<Option<String>>,
    search: &str,
    contains: &mut dyn FnMut(Option<&str>, &str) -> bool,
    print_line: &mut dyn FnMut(String),
    free_string: &mut dyn FnMut(String),
) {
    for (j, text) in strings.into_iter().enumerate() {
        if let Some(text) = text {
            if j != 0 && contains(Some(&text), search) {
                print_line(text.clone());
            }
            free_string(text);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn list_console_help(
    extract: &mut dyn FnMut(&mut String, &mut u32),
    commands: &[CommandEntry],
    functions: &[CommandEntry],
    contains: &mut dyn FnMut(Option<&str>, &str) -> bool,
    print_line: &mut dyn FnMut(String),
    settings_init: &mut dyn FnMut(),
    game_settings: &mut dyn FnMut() -> Vec<Option<String>>,
    ini_settings: &mut dyn FnMut() -> Vec<Option<String>>,
    free_string: &mut dyn FnMut(String),
) -> bool {
    let mut search = String::new();
    let mut mode = 0u32;
    extract(&mut search, &mut mode);
    print_line("----CONSOLE COMMANDS--------------------".to_string());
    list_table(commands, &search, contains, print_line);
    print_line("----SCRIPT FUNCTIONS--------------------".to_string());
    list_table(functions, &search, contains, print_line);
    if !search.is_empty() {
        print_line("----GAME SETTINGS--------------------".to_string());
        settings_init();
        let strings = game_settings();
        list_settings(strings, &search, contains, print_line, free_string);
        print_line("----INI SETTINGS--------------------".to_string());
        let strings = ini_settings();
        list_settings(strings, &search, contains, print_line, free_string);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005265f0 (canon 12079-12256): when the reference casts to an actor
// and neither flag bit 11 nor flag bit 5 of the actor flags is set,
// run the actor worker with (0, 0).
// ---------------------------------------------------------------------------

pub fn clear_actor_state(
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    actor_flags: &mut dyn FnMut(usize) -> u32,
    apply: &mut dyn FnMut(usize, i32, i32),
) -> bool {
    if let Some(actor) = cast_actor() {
        let flags = actor_flags(actor);
        let a = (flags >> 11) & 1 != 0;
        let b = (flags >> 5) & 1 != 0;
        if !a && !b {
            apply(actor, 0, 0);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052e910 (canon 7748-7928): when the object exists and its valid
// check passes, extract a notify flag (result ignored); when the
// object flag or the notify flag is set, run the notify worker with
// (1, object, 0, 0, 3).
// ---------------------------------------------------------------------------

pub fn notify_object(
    object: Option<usize>,
    valid: &mut dyn FnMut(usize) -> bool,
    extract: &mut dyn FnMut(&mut i32) -> bool,
    object_flag: &mut dyn FnMut(usize) -> bool,
    notify: &mut dyn FnMut(i32, usize, i32, i32, i32),
) -> bool {
    if let Some(obj) = object {
        if valid(obj) {
            let mut flag = 0i32;
            let _ = extract(&mut flag);
            if object_flag(obj) || flag != 0 {
                notify(1, obj, 0, 0, 3);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00531f60 (canon 15292-15477): set the time scale. Extraction
// failure -> false. A value <= 0.0f sets the unlimited flag and the
// value becomes the global limit (163840.0f, read from the binary); a
// value above the limit is clamped to it. With a target whose state
// field 0x14 differs from the value: the state copy is updated, the
// target ratio field becomes value / state field 0x10 (float
// division), the target apply runs with the state copy, and the
// manager chain flag is set to the unlimited flag.
// ---------------------------------------------------------------------------

pub fn set_time_scale(
    extract: &mut dyn FnMut(&mut f32) -> bool,
    target: Option<usize>,
    target_state: &mut dyn FnMut(usize) -> [f32; 7],
    set_ratio: &mut dyn FnMut(usize, f32),
    target_apply: &mut dyn FnMut(usize, &[f32; 7]),
    set_manager_flag: &mut dyn FnMut(bool),
) -> bool {
    let mut value = 0.0f32;
    if !extract(&mut value) {
        return false;
    }
    let mut flag = false;
    if value <= 0.0 {
        flag = true;
        value = 163840.0;
    } else if value > 163840.0 {
        value = 163840.0;
    }
    if let Some(target_id) = target {
        let mut state = target_state(target_id);
        if value != state[5] {
            state[5] = value;
            let ratio = value / state[4];
            set_ratio(target_id, ratio);
            target_apply(target_id, &state);
            set_manager_flag(flag);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00522720 (canon 32883-33070): rotate a reference by a value along
// an axis. Extraction failure -> false; no object or no hit object
// returns true early. The axis component starts at 0.0f for other
// axes. The increment is (float)value * 0.01745329238474369 * global
// float, accumulated in double and narrowed to float on assignment;
// the wrap loops compare and subtract in double against
// 6.2831854820251465 (both read from the binary). The matching rotate
// worker runs (none for other axes), the hit object takes the
// rotation matrix, and when the object's check fails the hit update
// runs with a zero context.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn rotate_by_value(
    extract: &mut dyn FnMut(&mut u8, &mut i32) -> bool,
    object: Option<usize>,
    position: [f32; 3],
    time_scale: f32,
    hit_of: &mut dyn FnMut(usize) -> Option<usize>,
    rotate_x: &mut dyn FnMut(usize, f32),
    rotate_y: &mut dyn FnMut(usize, f32),
    rotate_z: &mut dyn FnMut(usize, f32),
    rotation_of: &mut dyn FnMut(usize) -> [f32; 9],
    hit_matrix: &mut [f32],
    check: &mut dyn FnMut(usize) -> bool,
    hit_update: &mut dyn FnMut(usize),
) -> bool {
    let mut axis = 0u8;
    let mut value = 0i32;
    if !extract(&mut axis, &mut value) {
        return false;
    }
    let obj = match object {
        Some(o) => o,
        None => return true,
    };
    let hit = match hit_of(obj) {
        Some(h) => h,
        None => return true,
    };
    let mut v = match axis {
        b'X' => position[0],
        b'Y' => position[1],
        b'Z' => position[2],
        _ => 0.0,
    };
    v = (v as f64 + value as f32 as f64 * 0.01745329238474369f64 * time_scale as f64) as f32;
    while v as f64 >= 6.2831854820251465f64 {
        v = (v as f64 - 6.2831854820251465f64) as f32;
    }
    while (v as f64) < 0.0 {
        v = (v as f64 + 6.2831854820251465f64) as f32;
    }
    match axis {
        b'X' => rotate_x(obj, v),
        b'Y' => rotate_y(obj, v),
        b'Z' => rotate_z(obj, v),
        _ => {}
    }
    let matrix = rotation_of(obj);
    let base = hit * 9;
    hit_matrix[base..base + 9].copy_from_slice(&matrix);
    if !check(obj) {
        hit_update(hit);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0053cae0 (canon 49315-49504): set a character's sex. The value
// starts at -1; extraction failure -> false. The reference is the
// player, replaced by the object when it exists and its player-class
// check passes; no reference returns true. When the reference's sex
// already equals the value, return true. The sub-object call runs when
// a sub-object exists. Sex becomes 1 only when the value is 1, or the
// value is -1 and the reference's sex (read again) is 0. The form
// flags are set with (1, sex == 1, true). When the reference check and
// an extracted target form both hold, the race list is built from the
// form's race id and sex value and its first entry is applied to the
// form. The refresh runs, then the debug print (format and the
// Male/Female table read from the binary).
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn set_character_sex(
    extract: &mut dyn FnMut(&mut i32, &mut Option<usize>) -> bool,
    object: Option<usize>,
    player: Option<usize>,
    is_player_class: &mut dyn FnMut(usize) -> bool,
    sex_of: &mut dyn FnMut(usize) -> i32,
    base_form: &mut dyn FnMut(usize) -> usize,
    sub_object: &mut dyn FnMut(usize) -> Option<usize>,
    sub_call: &mut dyn FnMut(usize),
    flags_set: &mut dyn FnMut(usize, u32, bool, bool),
    race_check: &mut dyn FnMut(usize) -> bool,
    form_race: &mut dyn FnMut(usize) -> u32,
    form_sex_value: &mut dyn FnMut(usize) -> i32,
    race_list: &mut dyn FnMut(u32, i32) -> Vec<usize>,
    apply_form: &mut dyn FnMut(usize, usize),
    refresh: &mut dyn FnMut(usize),
    print_enabled: bool,
    name_of: &mut dyn FnMut(usize) -> String,
    id_of: &mut dyn FnMut(usize) -> u32,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut value = -1i32;
    let mut target_form: Option<usize> = None;
    if !extract(&mut value, &mut target_form) {
        return false;
    }
    let mut reference = player;
    if let Some(obj) = object {
        if is_player_class(obj) {
            reference = Some(obj);
        }
    }
    let reference_id = match reference {
        Some(r) => r,
        None => return true,
    };
    if sex_of(reference_id) == value {
        return true;
    }
    let form = base_form(reference_id);
    let mut sex = 0i32;
    if let Some(sub) = sub_object(reference_id) {
        sub_call(sub);
    }
    if value == -1 {
        if sex_of(reference_id) == 0 {
            sex = 1;
        }
    } else if value == 1 {
        sex = 1;
    }
    flags_set(form, 1, sex == 1, true);
    if race_check(reference_id) && target_form.is_some() {
        let race = form_race(form);
        let form_sex = form_sex_value(form);
        let list = race_list(race, form_sex);
        let first = list.first().expect("canon reads the first list entry");
        apply_form(form, *first);
    }
    refresh(reference_id);
    if print_enabled {
        let name = name_of(reference_id);
        let id = id_of(reference_id);
        let sex_text = ["Male", "Female"][sex as usize];
        print_line(format!("\"{}\" ({:08x}) is now {}", name, id, sex_text));
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0053dfe0 (canon 48958-49156): write the texture-use map. The file
// name buffer starts as the default name (read from the binary); a
// failed extraction restores the same default. The collection is
// seeded with the reference's use value (getter evaluated twice) when
// present and non-zero, else with the default seed 1. The write
// result selects the printed line. The total size is formatted as MB
// above 0x100000 (shifted by 20), KB above 0x400 (shifted by 10), else
// bytes, then the suffix is appended and printed.
// ---------------------------------------------------------------------------

pub fn write_texture_use_map(
    extract: &mut dyn FnMut(&mut String) -> bool,
    reference: Option<usize>,
    get_use: &mut dyn FnMut(usize) -> i32,
    seed_with_use: &mut dyn FnMut(i32, i32),
    seed_default: &mut dyn FnMut(i32),
    write_map: &mut dyn FnMut(&str) -> bool,
    total_size: &mut dyn FnMut() -> u32,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut name = "TextureUseMap.txt".to_string();
    if !extract(&mut name) {
        name = "TextureUseMap.txt".to_string();
    }
    match reference {
        Some(reference_id) if get_use(reference_id) != 0 => {
            let use_value = get_use(reference_id);
            seed_with_use(use_value, 1);
        }
        _ => seed_default(1),
    }
    if write_map(&name) {
        print_line(format!("map written to file '{}'", name));
    } else {
        print_line(format!("FAILED to write to '{}'", name));
    }
    let total = total_size();
    let mut text = if total > 0x100000 {
        format!("{} MB", total >> 20)
    } else if total > 0x400 {
        format!("{} KB", total >> 10)
    } else {
        format!("{} bytes", total)
    };
    text.push_str(" textures in use.");
    print_line(text);
    true
}

// ---------------------------------------------------------------------------
// 0x00538720 (canon 44842-45041): dump memory stats and textures. On
// extraction failure the output name is the default (contents read
// from the canon comments); on success the name is formatted with the
// extracted text, which also feeds the later file names. The memory
// dump runs, then the model dump file with the two optional global
// dumps in order. For the texture dump, textures with renderer data
// are insertion-placed into a 2048-slot array (first empty slot, tail
// shifted right). Each placed texture is named (source textures from
// the file name, then the object name, then the unnamed text;
// rendered textures with the rendered format or the none text),
// lowercased, categorised by the canon substring chain (system for
// rendered), and written as one formatted line (size shifted by 10,
// refcount minus 1, level 3 -> "L" else "H").
// ---------------------------------------------------------------------------

pub struct TextureEntry {
    pub has_renderer_data: bool,
    pub is_source: bool,
    pub file_name: Option<String>,
    pub name: Option<String>,
    pub width: i32,
    pub height: i32,
    pub size: u32,
    pub format_name: String,
    pub class_name: String,
    pub ref_count: i32,
    pub level: i32,
}

fn texture_category(name: &str, rendered: bool) -> &'static str {
    if rendered {
        return "SYSTEM";
    }
    if name.contains("\\armor\\")
        || name.contains("\\creatures\\")
        || name.contains("\\characters\\")
        || name.contains("\\pipboy3000\\")
        || name.contains("\\weapons\\")
        || name.contains("\\decals\\")
        || name.contains("\\projectiles\\")
    {
        "ACTOR"
    } else if name.contains("\\fonts\\") || name.contains("\\interface\\") {
        "MENUS"
    } else if name.contains("\\effects\\") || name.contains("\\gore\\") {
        "EFFECTS"
    } else if name.contains("\\sky\\") {
        "SKY"
    } else if name.contains("\\lod\\") {
        "LOD"
    } else if name.contains("\\water\\") {
        "WATER"
    } else {
        "MISCREF"
    }
}

#[allow(clippy::too_many_arguments)]
pub fn dump_memory_and_textures(
    extract: &mut dyn FnMut(&mut String) -> bool,
    memory_dump: &mut dyn FnMut(&str),
    open_file: &mut dyn FnMut(&str) -> usize,
    file_seek_start: &mut dyn FnMut(usize),
    global_dump_a: Option<usize>,
    dump_a: &mut dyn FnMut(usize, usize),
    global_dump_b: &mut dyn FnMut() -> Option<usize>,
    dump_b: &mut dyn FnMut(usize, usize),
    close_file: &mut dyn FnMut(usize),
    textures: Vec<TextureEntry>,
    print_line: &mut dyn FnMut(&str),
    write_line: &mut dyn FnMut(usize, &str, bool),
) -> bool {
    let mut text = String::new();
    let extracted = extract(&mut text);
    let mut name: String;
    if !extracted {
        name = "OutputMemStats.mhd".to_string();
        text = String::new();
    } else {
        name = format!("MemStats{}.mhd", text);
    }
    memory_dump(&name);
    name = format!("ModelDump{}.txt", text);
    let model_file = open_file(&name);
    file_seek_start(model_file);
    if let Some(dump_a_id) = global_dump_a {
        dump_a(dump_a_id, model_file);
    }
    if let Some(dump_b_id) = global_dump_b() {
        dump_b(dump_b_id, model_file);
    }
    close_file(model_file);
    name = format!("TextureDump{}.txt", text);
    let texture_file = open_file(&name);
    file_seek_start(texture_file);
    let mut slots: Vec<Option<usize>> = vec![None; 0x800];
    for (index, entry) in textures.iter().enumerate() {
        if entry.has_renderer_data {
            let mut found: Option<usize> = None;
            for j in 0..0x800 {
                if found.is_some() {
                    break;
                }
                if slots[j].is_none() {
                    found = Some(j);
                }
            }
            if let Some(found_index) = found {
                for k in (found_index + 1..=0x7ff).rev() {
                    slots[k] = slots[k - 1];
                }
                slots[found_index] = Some(index);
            }
        }
    }
    for i in 0..0x800 {
        if let Some(entry_index) = slots[i] {
            let entry = &textures[entry_index];
            let mut rendered = false;
            let mut tex_name: String;
            if entry.is_source {
                let mut nm: Option<&str> = entry.file_name.as_deref();
                if nm.map_or(true, |s| s.is_empty()) {
                    nm = entry.name.as_deref();
                }
                if nm.map_or(true, |s| s.is_empty()) {
                    tex_name = "UNNAMED SOURCE TEXTURE".to_string();
                } else {
                    tex_name = nm.expect("checked above").to_string();
                }
            } else {
                rendered = true;
                match entry.name.as_deref() {
                    Some(nm) if !nm.is_empty() => {
                        tex_name = format!("RENDERED_TEXTURE ({})", nm);
                    }
                    _ => tex_name = "RENDERED_TEXTURE (none)".to_string(),
                }
            }
            tex_name = tex_name.to_ascii_lowercase();
            let category = texture_category(&tex_name, rendered);
            let line = format!(
                "TEXTURES: {}:\t{}\t{}\t{}x{}\t{}\t{}\trefcount {}\t{}\t{}\r\n",
                i + 1,
                category,
                tex_name,
                entry.width,
                entry.height,
                entry.size >> 10,
                entry.format_name,
                entry.ref_count - 1,
                if entry.level == 3 { "L" } else { "H" },
                entry.class_name
            );
            print_line(&line);
            write_line(texture_file, &line, true);
        }
    }
    close_file(texture_file);
    true
}

// ---------------------------------------------------------------------------
// 0x0053f550 (canon 33934-34138): copy a face morph between
// characters. Missing target or source returns at once. The percent
// is (float)((double)percent / 100.0). Both base objects are cast to
// characters (a failed cast traps on use, as in canon). The source
// race list's first entry (read twice in canon) is the default
// character. The target's existing morph data is deleted and cleared
// first. The blend sequence runs in canon order: blend the default
// and source graphs into the second local array, measure the target
// graph scale, initialise the first local array, scale the second by
// the percent, blend the target graph with the second into the first,
// rescale the first by the measured scale, allocate the new morph
// array, initialise it, copy the race morphs with the first array into
// it, attach it to the target graph, store it on the target character
// and mark it modified with 0x800. A passing target check refreshes
// the target reference.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn copy_face_morph(
    target: Option<usize>,
    source: Option<usize>,
    percent: i32,
    base_of: &mut dyn FnMut(usize) -> usize,
    cast_character: &mut dyn FnMut(usize) -> Option<usize>,
    race_of: &mut dyn FnMut(usize) -> usize,
    sex_value_of: &mut dyn FnMut(usize) -> i32,
    race_list_first: &mut dyn FnMut(usize, i32) -> Option<usize>,
    morph_of: &mut dyn FnMut(usize) -> Option<usize>,
    delete_morphs: &mut dyn FnMut(usize),
    set_morph: &mut dyn FnMut(usize, Option<usize>),
    face_graph: &mut dyn FnMut(usize) -> usize,
    blend_into: &mut dyn FnMut(usize, usize, usize, i32),
    measure: &mut dyn FnMut(usize, i32, i32) -> f32,
    initialise: &mut dyn FnMut(usize),
    scale_blend: &mut dyn FnMut(f32, usize, i32),
    blend_full: &mut dyn FnMut(usize, usize, usize, i32, f32),
    rescale: &mut dyn FnMut(usize, i32, i32, f32),
    allocate_morphs: &mut dyn FnMut() -> usize,
    race_morphs: &mut dyn FnMut(usize) -> usize,
    copy_morphs: &mut dyn FnMut(usize, usize, usize, i32),
    attach: &mut dyn FnMut(usize, usize, i32, i32),
    mark_modified: &mut dyn FnMut(usize, u32),
    target_check: &mut dyn FnMut(usize) -> bool,
    refresh: &mut dyn FnMut(usize),
) {
    let (target_id, source_id) = match (target, source) {
        (Some(t), Some(s)) => (t, s),
        _ => return,
    };
    let percent_value = ((percent as f64) / 100.0) as f32;
    let source_character = cast_character(base_of(source_id)).expect("canon dereferences the cast result");
    let target_character = cast_character(base_of(target_id)).expect("canon dereferences the cast result");
    let local_a = usize::MAX - 1;
    let local_b = usize::MAX;
    let source_race = race_of(source_character);
    let source_sex = sex_value_of(source_character);
    let mut default_character = race_list_first(source_race, source_sex);
    if default_character.is_some() {
        default_character = race_list_first(source_race, source_sex);
    }
    let default_id = default_character.expect("canon dereferences the default character");
    if let Some(existing) = morph_of(target_character) {
        delete_morphs(existing);
        set_morph(target_character, None);
    }
    let target_graph = face_graph(target_character);
    let source_graph = face_graph(source_character);
    let default_graph = face_graph(default_id);
    blend_into(default_graph, source_graph, local_b, 0);
    let scale = measure(target_graph, 0, 0);
    initialise(local_a);
    scale_blend(percent_value, local_b, 1);
    blend_full(target_graph, local_b, local_a, 1, 0.0);
    rescale(local_a, 0, 0, scale);
    let new_morphs = allocate_morphs();
    initialise(new_morphs);
    let target_race = race_of(target_character);
    let race_morph_data = race_morphs(target_race);
    copy_morphs(race_morph_data, local_a, new_morphs, 0);
    attach(target_graph, new_morphs, 0, 1);
    set_morph(target_character, Some(new_morphs));
    mark_modified(target_character, 0x800);
    if target_check(target_id) {
        refresh(target_id);
    }
}

// ---------------------------------------------------------------------------
// 0x005384d0 (canon 1814-2032): for each entry of the global array,
// when the entry exists and both checks pass (short-circuited in
// order), run its apply with (player, 1).
// ---------------------------------------------------------------------------

pub fn apply_to_checked_entries(
    entries: &[Option<usize>],
    player: usize,
    first_check: &mut dyn FnMut(usize) -> bool,
    second_check: &mut dyn FnMut(usize) -> bool,
    apply: &mut dyn FnMut(usize, usize, i32),
) -> bool {
    for entry in entries {
        if let Some(entry_id) = entry {
            if first_check(*entry_id) && second_check(*entry_id) {
                apply(*entry_id, player, 1);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005364c0 (canon 26339-26562): set light colour from three ints.
// Same shape as the VV-128 light-colour row but a distinct canon body
// and callee chain: the actor comes through the owner's table, the
// light is index 3 of the actor's lights. Components are
// (float)(value / 255.0) with the integer divided by the double
// literal; alpha 1.0f. The colour goes to the light when one was
// resolved, else to the global colour.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LightColour {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

pub fn set_actor_light_colour(
    extract: &mut dyn FnMut(&mut i32, &mut i32, &mut i32) -> bool,
    owner: Option<usize>,
    actor_of: &mut dyn FnMut(usize) -> usize,
    light_at: &mut dyn FnMut(usize, i32) -> Option<usize>,
    light_colours: &mut [LightColour],
    global_colour: &mut LightColour,
) -> bool {
    let (mut red, mut green, mut blue) = (0i32, 0i32, 0i32);
    if !extract(&mut red, &mut green, &mut blue) {
        return false;
    }
    let mut light: Option<usize> = None;
    if let Some(owner_id) = owner {
        let actor = actor_of(owner_id);
        light = light_at(actor, 3);
    }
    if red >= 0 && green >= 0 && blue >= 0 && red <= 255 && green <= 255 && blue <= 255 {
        let colour = LightColour {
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

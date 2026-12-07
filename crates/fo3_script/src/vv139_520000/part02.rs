//! Part 02: next smallest canon bodies.

// ---------------------------------------------------------------------------
// 0x00520340 (canon 17988-18147): toggle the global flag; when the
// thread-local print flag is set, print the format with "On" when the
// new value is true, else "Off" (string contents read from the binary).
// ---------------------------------------------------------------------------

pub fn toggle_lite_brite(flag: &mut bool, print_enabled: bool, print_line: &mut dyn FnMut(&str, &str)) -> bool {
    *flag = !*flag;
    if print_enabled {
        print_line("Lite Brite -> %s", if *flag { "On" } else { "Off" });
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052d860 (canon 15808-15967): forward to the moving query with
// (object, 0, 0, result) ignoring its return, then print the result
// when the debug byte is set. Format read from the binary.
// ---------------------------------------------------------------------------

pub fn moving_query(
    object: Option<usize>,
    query: &mut dyn FnMut(Option<usize>, i32, i32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    query(object, 0, 0, result);
    if print_enabled {
        print_line("IsMoving >> %0.0f", *result);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052c4d0 (canon 15478-15640): forward to the essential query with
// (third argument, 0, 0, value); print when the debug flag is set.
// ---------------------------------------------------------------------------

pub fn essential_query(
    third: usize,
    query: &mut dyn FnMut(usize, i32, i32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    value: &mut f64,
) -> bool {
    query(third, 0, 0, value);
    if print_enabled {
        print_line("IsEssential >> %0.2f", *value);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052cd80 (canon 17816-17978): forward to the last-hit query with
// (third argument, 0, 0, value); print when the debug flag is set.
// ---------------------------------------------------------------------------

pub fn last_hit_critical_query(
    third: usize,
    query: &mut dyn FnMut(usize, i32, i32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    value: &mut f64,
) -> bool {
    query(third, 0, 0, value);
    if print_enabled {
        print_line("GetLastHitCritical >> %0.2f", *value);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00520da0 (canon 20719-20882): toggle the combat-AI global; print
// the new state when the debug byte is set.
// ---------------------------------------------------------------------------

pub fn toggle_combat_ai(flag: &mut bool, print_enabled: bool, print_line: &mut dyn FnMut(&str, &str)) -> bool {
    *flag = !*flag;
    if print_enabled {
        print_line("All Combat AI processing is %s", if *flag { "On" } else { "Off" });
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00522b50 (canon 9475-9639): rotate a reference. The radians value
// is (float)(angle * 0.01745329238474369): the float angle is promoted
// to double, multiplied by the double constant read from the binary,
// and narrowed to float. The axis switch calls the matching rotate
// worker. Then the scene object (when present) takes the reference's
// rotation matrix, is notified with 1, and when the reference has no
// physics object, is updated with a default context (time 0.0f, five
// false flags).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct RotationMatrix {
    pub values: [f32; 9],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UpdateContext {
    pub time: f32,
    pub flags: [bool; 5],
}

pub fn rotate_reference(
    reference: Option<usize>,
    axis: u8,
    angle: f32,
    rotate_x: &mut dyn FnMut(usize, f32),
    rotate_y: &mut dyn FnMut(usize, f32),
    rotate_z: &mut dyn FnMut(usize, f32),
    scene_object: &mut dyn FnMut(usize) -> Option<usize>,
    rotation_of: &mut dyn FnMut(usize) -> RotationMatrix,
    object_rotation: &mut [RotationMatrix],
    notify: &mut dyn FnMut(usize, i32),
    has_physics: &mut dyn FnMut(usize) -> bool,
    update_object: &mut dyn FnMut(usize, &UpdateContext),
) {
    if let Some(reference_id) = reference {
        let radians = (angle as f64 * 0.01745329238474369f64) as f32;
        match axis {
            b'X' => rotate_x(reference_id, radians),
            b'Y' => rotate_y(reference_id, radians),
            b'Z' => rotate_z(reference_id, radians),
            _ => {}
        }
        if let Some(object) = scene_object(reference_id) {
            object_rotation[object] = rotation_of(reference_id);
            notify(object, 1);
            if !has_physics(reference_id) {
                let context = UpdateContext { time: 0.0, flags: [false; 5] };
                update_object(object, &context);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0052cd30 (canon 19436-19600): forward to the hit-location query
// with (owner, 0, 0, result); print when the debug byte is set.
// Format read from the binary.
// ---------------------------------------------------------------------------

pub fn hit_location_query(
    owner: Option<usize>,
    query: &mut dyn FnMut(Option<usize>, i32, i32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    query(owner, 0, 0, result);
    if print_enabled {
        print_line("GetHitLocation >> %0.2f", *result);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052c570 (canon 18182-18347): forward to the moving-area query
// with (third argument, 0, 0, result); print when the debug byte is
// set. Format read from the binary.
// ---------------------------------------------------------------------------

pub fn moving_area_query(
    third: usize,
    query: &mut dyn FnMut(usize, i32, i32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    query(third, 0, 0, result);
    if print_enabled {
        print_line("Player is moving to new area >> %0.2f", *result);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052c5c0 (canon 15988-16153): forward to the time-dead query with
// (third argument, 0, 0, result); print when the debug byte is set.
// Format read from the binary.
// ---------------------------------------------------------------------------

pub fn time_dead_query(
    third: usize,
    query: &mut dyn FnMut(usize, i32, i32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    query(third, 0, 0, result);
    if print_enabled {
        print_line("time dead >> %0.2f", *result);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00532060 (canon 54901-55066): place a decal. The parameter block
// starts with the camera position. With an object whose 3D node exists
// (getter evaluated again for the node value): the weapon comes from
// the player; impact data comes from the weapon's set (actor path,
// material 4 when the actor flag is set, else the race material) or
// from the weapon directly (non-actor path); when no texture results,
// the default set is queried with the special id of 6 and may still
// leave the data null, in which case the later scale read traps, as in
// canon. Actors set flag bits 1..=15. The angle uses the random unit
// value times (6.2831855f * 2.3283064365386963e-10) in double, narrowed
// to float; the cell byte is the truncated random range (4.0, 0.0);
// both scales are the random range over the data's (max, min) fields.
// The range helper computes (float)(min + (max - min) * (double)unit *
// 2.3283064365386963e-10). Scale fields 1000.0f and 90.0f follow. A
// node with a zero field 0xbc on a non-actor takes the type-1 submit
// with the negated camera column and the node; everything else takes
// the type-2 submit with the camera column and the reference. Without
// an object, a set manager field runs the manager clear.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct DecalParams {
    pub pos: Vec3,
    pub dir: Vec3,
    pub reference: Option<usize>,
    pub node: Option<usize>,
    pub texture: Option<usize>,
    pub scale_a: f32,
    pub scale_b: f32,
    pub field_40: f32,
    pub angle: f32,
    pub cell: Option<usize>,
    pub field_58: f32,
    pub flags: i32,
    pub byte_70: u8,
    pub field_34: i32,
}

fn random_unit(unit: &mut dyn FnMut() -> f32) -> f32 {
    unit()
}

fn random_range(max: f32, min: f32, unit: &mut dyn FnMut() -> f32) -> f32 {
    (min as f64 + (max - min) as f64 * random_unit(unit) as f64 * 2.3283064365386963e-10) as f32
}

#[allow(clippy::too_many_arguments)]
pub fn place_decal(
    object: Option<usize>,
    camera_pos: Vec3,
    camera_column: Vec3,
    object_cell: &mut dyn FnMut(usize) -> Option<usize>,
    get_3d: &mut dyn FnMut(usize) -> Option<usize>,
    player_weapon: &mut dyn FnMut() -> Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    actor_flag: &mut dyn FnMut(usize) -> bool,
    race_material: &mut dyn FnMut(usize) -> i32,
    weapon_set: &mut dyn FnMut(usize) -> Option<usize>,
    set_lookup: &mut dyn FnMut(usize, i32) -> Option<usize>,
    weapon_lookup: &mut dyn FnMut(usize, i32) -> Option<usize>,
    data_texture: &mut dyn FnMut(usize) -> Option<usize>,
    data_scales: &mut dyn FnMut(usize) -> (f32, f32),
    default_set_lookup: &mut dyn FnMut(i32) -> Option<usize>,
    special_id: &mut dyn FnMut(i32) -> i32,
    node_field_bc: &mut dyn FnMut(usize) -> i32,
    random: &mut dyn FnMut() -> f32,
    round_down: &mut dyn FnMut(f64) -> f64,
    submit: &mut dyn FnMut(&DecalParams, i32, i32),
    manager_field_set: bool,
    manager_clear: &mut dyn FnMut(),
) -> bool {
    let mut params = DecalParams { pos: camera_pos, ..Default::default() };
    match object {
        Some(obj) => {
            let cell = object_cell(obj);
            if get_3d(obj).is_some() {
                let node = get_3d(obj).expect("checked above");
                let weapon = player_weapon();
                let mut data: Option<usize>;
                if is_actor(obj) {
                    let actor = cast_actor(obj).expect("canon casts the actor");
                    let material = if actor_flag(actor) { 4 } else { race_material(actor) };
                    let set = weapon.and_then(|w| weapon_set(w));
                    data = set.and_then(|s| set_lookup(s, material));
                } else {
                    data = weapon.and_then(|w| weapon_lookup(w, 0));
                }
                let mut texture = data.and_then(|d| data_texture(d));
                if texture.is_none() {
                    let id = special_id(6);
                    data = default_set_lookup(id);
                    texture = data.and_then(|d| data_texture(d));
                }
                params.texture = texture;
                if is_actor(obj) {
                    for i in 0..15 {
                        params.flags |= 1 << (i + 1);
                    }
                }
                params.field_34 = -1;
                params.angle = (random_unit(random) as f64 * (6.2831855f32 as f64 * 2.3283064365386963e-10)) as f32;
                params.byte_70 = round_down(random_range(4.0, 0.0, random) as f64) as i32 as u8;
                let data_id = data.expect("canon reads the impact data scales unconditionally");
                let (min_scale, max_scale) = data_scales(data_id);
                let scale = random_range(max_scale, min_scale, random);
                params.scale_a = scale;
                params.scale_b = scale;
                params.field_40 = 1000.0;
                params.field_58 = 90.0;
                if node_field_bc(node) == 0 && !is_actor(obj) {
                    params.dir = Vec3 { x: -camera_column.x, y: -camera_column.y, z: -camera_column.z };
                    params.node = get_3d(obj);
                    if params.cell.is_none() {
                        params.cell = cell;
                    }
                    submit(&params, 1, 1);
                    return true;
                }
                params.dir = camera_column;
                params.reference = Some(obj);
                if params.cell.is_none() {
                    params.cell = cell;
                }
                submit(&params, 2, 1);
            }
        }
        None => {
            if manager_field_set {
                manager_clear();
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052ccb0 (canon 15641-15807): set the global time multiplier. The
// value starts at 1.0f; extraction failure -> false. The timer setter
// runs with (value, 1); the debug print follows.
// ---------------------------------------------------------------------------

pub fn set_time_multiplier(
    extract: &mut dyn FnMut(&mut f32) -> bool,
    timer_set: &mut dyn FnMut(f32, i32),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f32),
) -> bool {
    let mut value = 1.0f32;
    if !extract(&mut value) {
        return false;
    }
    timer_set(value, 1);
    if print_enabled {
        print_line("Global Time Multiplier >> '%0.2f'", value);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00529a70 (canon 27437-27604): get the container. The result starts
// at 0.0 and the id at 0; only when the condition argument is non-zero
// and the object exists is the object id (at offset 0x0c) looked up
// into the result. The debug print takes the id. Format read from the
// binary.
// ---------------------------------------------------------------------------

pub fn get_container(
    condition: i32,
    object: Option<usize>,
    object_id: &mut dyn FnMut(usize) -> u32,
    lookup: &mut dyn FnMut(&u32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, u32),
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let mut id = 0u32;
    if condition != 0 {
        if let Some(obj) = object {
            id = object_id(obj);
            lookup(&id, result);
        }
    }
    if print_enabled {
        print_line("GetContainer >>(%08x)", id);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005299f0 (canon 16194-16362): get the package target. The result
// starts at 0.0. The input is cast (dynamic cast seam); with an object
// whose form exists, the form id is looked up into the result. The
// debug print takes the id. Format read from the binary.
// ---------------------------------------------------------------------------

pub fn get_package_target(
    cast_object: &mut dyn FnMut() -> Option<usize>,
    form_of: &mut dyn FnMut(usize) -> Option<usize>,
    form_id: &mut dyn FnMut(usize) -> u32,
    lookup: &mut dyn FnMut(&u32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, u32),
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let mut id = 0u32;
    if let Some(object) = cast_object() {
        if let Some(form) = form_of(object) {
            id = form_id(form);
            lookup(&id, result);
        }
    }
    if print_enabled {
        print_line("GetPackageTarget >> (%08x)", id);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052b9f0 (canon 20883-21050): forward to the last-horse query with
// (object, 0, 0, result); print when the debug byte is set; return the
// query's own result.
// ---------------------------------------------------------------------------

pub fn last_horse_query(
    object: Option<usize>,
    query: &mut dyn FnMut(Option<usize>, i32, i32, &mut f64) -> bool,
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    let returned = query(object, 0, 0, result);
    if print_enabled {
        print_line("Actor players last ridden horse >> %0.2f", *result);
    }
    returned
}

// ---------------------------------------------------------------------------
// 0x00525c60 (canon 8228-8397): equip an item. Extraction failure ->
// false. The result is set to 0.0 after extraction. When the reference
// casts to an actor and an object was extracted, the equip worker runs
// with (object, value, actor == player).
// ---------------------------------------------------------------------------

pub fn equip_item(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    player: usize,
    equip: &mut dyn FnMut(usize, usize, i32, bool),
    result: &mut f64,
) -> bool {
    let mut object: Option<usize> = None;
    let mut value = 0i32;
    if !extract(&mut object, &mut value) {
        return false;
    }
    *result = 0.0;
    if let Some(actor) = cast_actor() {
        if let Some(obj) = object {
            equip(actor, obj, value, actor == player);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00527b80 (canon 19701-19871): queue VATS cameras by name. The text
// is extracted into a 512-byte buffer (failure -> false); the name is
// looked up and cast, and the cast result replaces the global. The
// debug print uses the queued text when the global is set, else the
// not-found text (both read from the binary).
// ---------------------------------------------------------------------------

pub fn queue_vats_cameras(
    extract: &mut dyn FnMut(&mut String) -> bool,
    find_named: &mut dyn FnMut(&str) -> Option<usize>,
    cast_found: &mut dyn FnMut(Option<usize>) -> Option<usize>,
    global: &mut Option<usize>,
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, &str),
) -> bool {
    let mut text = String::new();
    if !extract(&mut text) {
        return false;
    }
    let found = find_named(&text);
    *global = cast_found(found);
    if print_enabled {
        if global.is_some() {
            print_line("PlayVATSCameras '%s' queued for next VATS playback.", &text);
        } else {
            print_line("PlayVATSCameras '%s' not found.", &text);
        }
    }
    true
}

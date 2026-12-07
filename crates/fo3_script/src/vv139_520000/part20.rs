//! Part 20: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x00539280 (canon 56451-56827): spawn references around a source.
// With a source and an item: the rotation is copied from the source
// and the position dereferenced from its getter. A non-zero distance
// with a node replaces the position with the node's and offsets along
// a matrix column (directions 2/3 take column 0, others column 1;
// scaled by (float)distance; directions 1/2 subtract, others add).
// Nine candidate points follow: the first is the position, the rest
// ring it at radius 100 in 45-degree steps from a random start angle
// (the random fraction and angle steps use the double literals as
// written, narrowing to float at each assignment). Non-leveled items
// (types other than 0x2c/0x2d) that are placeable spawn count times:
// for later points, unless bypassed (the manager check on the source
// position pointer failed), a ground query from +64 above the source
// to +64 above the point may clamp the position along the hit delta
// scaled by the item radius, else the point itself is used, with z
// reset from the source; the first point and bypassed points use the
// source position directly. The delta normalisation is the canon
// helper call itself (a seam here): the helper works in float —
// length from a float square root, components scaled by the float
// reciprocal, all zeroed when the length is at most the float at
// file offset 0x9b72e0 (LE bytes bd 37 86 35, about 1.0e-6). Each
// spawn goes through the manager place call; a null result returns
// null at once; a bound item applies the bound value times the
// fraction with a single narrowing to float at the end: the binary
// converts the unsigned value exactly (integer load plus the
// 4294967296.0f correction at file offset 0x9b4144, LE bytes
// 00 00 80 4f, when the signed load is negative), multiplies by the
// float fraction and stores float once. The point index cycles modulo 9.
// Leveled items build their list at the source level and place each
// entry's item count times at the (single) position.
// ---------------------------------------------------------------------------

pub struct SpawnMatrix {
    pub m00: f32,
    pub m01: f32,
    pub m10: f32,
    pub m11: f32,
    pub m20: f32,
    pub m21: f32,
}

pub struct SpawnEntry {
    pub item: Option<usize>,
    pub count: i32,
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_references(
    source: Option<usize>,
    item: Option<usize>,
    count: i32,
    distance: i32,
    direction: i32,
    fraction: f32,
    rotation_of: &mut dyn FnMut(usize) -> [f32; 3],
    position_of: &mut dyn FnMut(usize) -> [f32; 3],
    node_of: &mut dyn FnMut(usize) -> Option<usize>,
    node_matrix: &mut dyn FnMut(usize) -> SpawnMatrix,
    node_position: &mut dyn FnMut(usize) -> [f32; 3],
    random_next: &mut dyn FnMut(u32) -> u32,
    item_type: &mut dyn FnMut(usize) -> i32,
    placeable: &mut dyn FnMut(usize) -> bool,
    bound_of: &mut dyn FnMut(usize) -> Option<usize>,
    bound_value: &mut dyn FnMut(usize) -> u32,
    normalize: &mut dyn FnMut(&mut [f32; 3]),
    manager_check: &mut dyn FnMut([f32; 3]) -> bool,
    ground_query: &mut dyn FnMut([f32; 3], [f32; 3]) -> bool,
    item_radius: &mut dyn FnMut(usize) -> f32,
    cell_of: &mut dyn FnMut(usize) -> usize,
    world_of: &mut dyn FnMut(usize) -> Option<usize>,
    place: &mut dyn FnMut(usize, [f32; 3], [f32; 3], usize, Option<usize>, i32, i32, i32) -> Option<usize>,
    apply_bound: &mut dyn FnMut(usize, f32),
    source_level: &mut dyn FnMut(usize, i32) -> i32,
    leveled_list: &mut dyn FnMut(usize, i32, i32, i32) -> Vec<SpawnEntry>,
) -> Option<usize> {
    let mut result: Option<usize> = None;
    if let (Some(source_id), Some(item_id)) = (source, item) {
        let rotation = rotation_of(source_id);
        let mut position = position_of(source_id);
        if distance != 0 {
            if let Some(node) = node_of(source_id) {
                let matrix = node_matrix(node);
                position = node_position(node);
                let mut axis = match direction {
                    2 | 3 => [matrix.m00, matrix.m10, matrix.m20],
                    _ => [matrix.m01, matrix.m11, matrix.m21],
                };
                let scale = distance as f32;
                axis = [axis[0] * scale, axis[1] * scale, axis[2] * scale];
                match direction {
                    1 | 2 => {
                        position = [
                            position[0] - axis[0],
                            position[1] - axis[1],
                            position[2] - axis[2],
                        ]
                    }
                    _ => {
                        position = [
                            position[0] + axis[0],
                            position[1] + axis[1],
                            position[2] + axis[2],
                        ]
                    }
                }
            }
        }
        let mut positions = [[0.0f32; 3]; 9];
        positions[0] = position;
        let random = random_next(!0u32);
        let random_fraction = ((random as f32) as f64 * 2.3283064365386963e-10) as f32;
        let mut angle = (random_fraction as f64 * 0.7853981852531433) as f32;
        for n in 1..9 {
            let sine = (angle as f64).sin() as f32;
            let cosine = (angle as f64).cos() as f32;
            positions[n] = [
                position[0] + cosine * 100.0,
                position[1] + sine * 100.0,
                position[2],
            ];
            angle = (angle as f64 + 0.7853981852531433) as f32;
        }
        let kind = item_type(item_id);
        if kind != 0x2c && kind != 0x2d {
            if placeable(item_id) {
                let bound = bound_of(item_id);
                let source_position = position_of(source_id);
                let mut bypass = false;
                if !manager_check(source_position) {
                    bypass = true;
                }
                let mut point_index = 0i32;
                for _ in 0..count {
                    if point_index != 0 && !bypass && manager_check(positions[point_index as usize]) {
                        let mut start = position_of(source_id);
                        start[2] = (start[2] as f64 + 64.0) as f32;
                        let mut end = positions[point_index as usize];
                        end[2] = (end[2] as f64 + 64.0) as f32;
                        if ground_query(start, end) {
                            let mut delta = [
                                end[0] - start[0],
                                end[1] - start[1],
                                end[2] - start[2],
                            ];
                            normalize(&mut delta);
                            let radius = item_radius(item_id);
                            let scaled = [delta[0] * radius, delta[1] * radius, delta[2] * radius];
                            position = [
                                end[0] - scaled[0],
                                end[1] - scaled[1],
                                end[2] - scaled[2],
                            ];
                        } else {
                            position = end;
                        }
                        position[2] = position_of(source_id)[2];
                    } else {
                        position = position_of(source_id);
                    }
                    let cell = cell_of(source_id);
                    let world = world_of(source_id);
                    result = place(item_id, position, rotation, cell, world, 0, 0, 0);
                    match result {
                        None => return None,
                        Some(created) => {
                            if let Some(bound_id) = bound {
                                let value = bound_value(bound_id);
                                apply_bound(created, (value as f64 * fraction as f64) as f32);
                            }
                        }
                    }
                    point_index += 1;
                    if point_index == 9 {
                        point_index = 0;
                    }
                }
            }
        } else {
            let level = source_level(source_id, 0);
            let entries = leveled_list(item_id, kind, level, count);
            for mut entry in entries {
                if let Some(entry_item) = entry.item {
                    if entry.count > 0 {
                        loop {
                            let cell = cell_of(source_id);
                            let world = world_of(source_id);
                            result = place(entry_item, position, rotation, cell, world, 0, 0, 0);
                            entry.count -= 1;
                            if entry.count <= 0 {
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0053a8b0 (canon 55849-56346): build the local map node. The fog
// flag is extracted (failure -> false). A node is created; the player
// position (dereferenced) rises by 10 (double addition narrowing).
// Sizes: map 64, tile side 16, tile size 4, array side 17; the map
// side is a global int. For every section (x = index % side, y =
// index / side): the interior path converts the player position
// through the cell, derives the seen coordinates around the section
// (offsets at 4096 steps plus 2048), and fetches the seen data and
// map texture; the exterior path derives cell coordinates from the
// player position directly (4096 steps), fetches the cell from the
// world and its data and texture. The vertex grid is centred
// (x * 4 - 32.0, y * 4 - 32.0, 0), normals are (0,0,1), uvs are
// (x/17, 1 - y/17), and colours are the fog sample scaled by /4 or the
// global colour. The triangle list alternates winding by parity with
// the exact index sequences from canon. The shape is created and
// attached, translated by (64 * section + 32.0 - seen/2) per axis,
// and a present texture gets a property (apply mode 2) attached.
// After the loop the map centre and player offset are computed (the
// interior form adds 4096, the exterior 2048), the marker is built
// from the three canon points and the red colour, rotated by the cell
// angle plus the player rotation z (cell dereferenced
// unconditionally), attached, and the node is placed at the player
// position, updated, refreshed and submitted with 30.0f.
// ---------------------------------------------------------------------------

pub struct MapArrays {
    pub verts: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colours: Vec<[f32; 4]>,
    pub triangles: Vec<u16>,
}

#[allow(clippy::too_many_arguments)]
pub fn build_local_map(
    extract: &mut dyn FnMut(&mut i32) -> bool,
    create_node: &mut dyn FnMut(i32) -> usize,
    player_position: &mut dyn FnMut() -> [f32; 3],
    map_side: i32,
    pos_size: f32,
    default_colour: [f32; 4],
    is_interior: &mut dyn FnMut() -> bool,
    player_cell: &mut dyn FnMut() -> Option<usize>,
    convert_position: &mut dyn FnMut(usize, &[f32; 3], &mut [f32; 3], i32),
    seen_data_interior: &mut dyn FnMut(usize, i32, i32, i32) -> usize,
    map_texture_interior: &mut dyn FnMut(usize, i32, i32) -> Option<usize>,
    world_of: &mut dyn FnMut() -> Option<usize>,
    cell_at: &mut dyn FnMut(usize, i32, i32) -> Option<usize>,
    seen_data_exterior: &mut dyn FnMut(usize) -> usize,
    map_texture_exterior: &mut dyn FnMut(usize) -> Option<usize>,
    fog_sample: &mut dyn FnMut(&[f32; 3]) -> i32,
    create_shape: &mut dyn FnMut(u16, &MapArrays, i32, i32, u16) -> usize,
    attach_child: &mut dyn FnMut(usize, usize, i32),
    set_translate: &mut dyn FnMut(usize, [f32; 3]),
    create_texture_property: &mut dyn FnMut() -> usize,
    texture_property_set: &mut dyn FnMut(usize, usize),
    texture_property_call: &mut dyn FnMut(usize, i32),
    texture_property_mode: &mut dyn FnMut(usize, i32),
    shape_attach_property: &mut dyn FnMut(usize, usize),
    cell_angle: &mut dyn FnMut(usize) -> f64,
    player_rotation_z: &mut dyn FnMut() -> f32,
    base_rotation: [f32; 9],
    make_rotation_z: &mut dyn FnMut([f32; 9], f32) -> [f32; 9],
    create_marker: &mut dyn FnMut([f32; 3], [f32; 3], [f32; 3], [f32; 4], i32) -> usize,
    set_rotate: &mut dyn FnMut(usize, [f32; 9]),
    node_update: &mut dyn FnMut(usize, i32),
    node_refresh: &mut dyn FnMut(usize),
    submit: &mut dyn FnMut(usize, f32),
) -> bool {
    let mut fog = 0i32;
    if !extract(&mut fog) {
        return false;
    }
    let node = create_node(0);
    let mut player_pos = player_position();
    player_pos[2] = (player_pos[2] as f64 + 10.0) as f32;
    let map_size = 64i32;
    let tile_side = 16i32;
    let tile_count = tile_side * tile_side;
    let tile_size = map_size / tile_side;
    let array_side = 17i32;
    let array_size = array_side * array_side;
    let map_array_size = map_side * map_side;
    let seen_size = map_size * map_side;
    for tri in 0..map_array_size {
        let sect_x = (tri % map_side) as u32;
        let sect_y = (tri / map_side) as u32;
        let mut map_texture: Option<usize> = None;
        let mut sect_offset = [0.0f32; 3];
        if is_interior() {
            if let Some(cell) = player_cell() {
                let mut int_loc = player_pos;
                convert_position(cell, &player_pos, &mut int_loc, 1);
                let int_section_x = ((int_loc[0] as i32) - 2048) >> 12;
                let int_section_y = ((int_loc[1] as i32) - 2048) >> 12;
                let seen_x = int_section_x + sect_x as i32 - (map_side >> 1);
                let seen_y = int_section_y + sect_y as i32 - (map_side >> 1);
                sect_offset = [
                    (seen_x * 4096 + 2048) as f32,
                    (seen_y * 4096 + 2048) as f32,
                    0.0,
                ];
                let _seen = seen_data_interior(cell, seen_x, seen_y, 0);
                map_texture = map_texture_interior(cell, seen_x, seen_y);
            }
        } else {
            let world = world_of();
            let cell_section_x = (player_pos[0] as i32) >> 12;
            let cell_section_y = (player_pos[1] as i32) >> 12;
            let cell_x = cell_section_x + sect_x as i32 - (map_side >> 1);
            let cell_y = cell_section_y + sect_y as i32 - (map_side >> 1);
            sect_offset = [(cell_x * 4096) as f32, (cell_y * 4096) as f32, 0.0];
            if let Some(world_id) = world {
                if let Some(cell) = cell_at(world_id, cell_x, cell_y) {
                    let _seen = seen_data_exterior(cell);
                    map_texture = map_texture_exterior(cell);
                }
            }
        }
        let mut arrays = MapArrays {
            verts: Vec::with_capacity(array_size as usize),
            normals: Vec::with_capacity(array_size as usize),
            uvs: Vec::with_capacity(array_size as usize),
            colours: Vec::with_capacity(array_size as usize),
            triangles: Vec::with_capacity((tile_count * 2 * 3) as usize),
        };
        for y in 0..array_side {
            for x in 0..array_side {
                arrays.verts.push([
                    (x * tile_size) as f32 - map_size as f32 / 2.0,
                    (y * tile_size) as f32 - map_size as f32 / 2.0,
                    0.0,
                ]);
            }
        }
        for y in 0..array_side {
            for x in 0..array_side {
                arrays.normals.push([0.0, 0.0, 1.0]);
                arrays.uvs.push([
                    x as f32 / array_side as f32,
                    1.0 - y as f32 / array_side as f32,
                ]);
                if fog != 0 {
                    let mut world_coord = [x as f32 * pos_size, y as f32 * pos_size, 0.0];
                    world_coord[0] += sect_offset[0];
                    world_coord[1] += sect_offset[1];
                    world_coord[2] += sect_offset[2];
                    let seen_val = fog_sample(&world_coord) as f32;
                    let component = (seen_val as f64 / 4.0) as f32;
                    arrays.colours.push([component, component, component, 0.0]);
                } else {
                    arrays.colours.push(default_colour);
                }
            }
        }
        for y in 0..tile_side {
            for x in 0..tile_side {
                let side = array_side;
                if (y % 2) ^ (x % 2) != 0 {
                    arrays.triangles.push(((y + 1) * side + x) as u16);
                    arrays.triangles.push((y * side + x) as u16);
                    arrays.triangles.push((y * side + x + 1) as u16);
                    arrays.triangles.push((y * side + x + 1) as u16);
                    arrays.triangles.push(((y + 1) * side + x + 1) as u16);
                    arrays.triangles.push(((y + 1) * side + x) as u16);
                } else {
                    arrays.triangles.push(((y + 1) * side + x + 1) as u16);
                    arrays.triangles.push(((y + 1) * side + x) as u16);
                    arrays.triangles.push((y * side + x) as u16);
                    arrays.triangles.push((y * side + x) as u16);
                    arrays.triangles.push((y * side + x + 1) as u16);
                    arrays.triangles.push(((y + 1) * side + x + 1) as u16);
                }
            }
        }
        let shape = create_shape(array_size as u16, &arrays, 1, 0, (tile_count * 2) as u16);
        attach_child(node, shape, 1);
        let translate = [
            ((map_size * sect_x as i32) as f64 + map_size as f64 / 2.0 - seen_size as f64 / 2.0)
                as f32,
            ((map_size * sect_y as i32) as f64 + map_size as f64 / 2.0 - seen_size as f64 / 2.0)
                as f32,
            0.0,
        ];
        set_translate(shape, translate);
        if let Some(texture) = map_texture {
            let property = create_texture_property();
            texture_property_set(property, texture);
            texture_property_call(property, 0);
            texture_property_mode(property, 2);
            shape_attach_property(shape, property);
        }
    }
    let mut player_loc = player_position();
    let map_world_center: [f32; 3];
    if is_interior() {
        let cell = player_cell().expect("canon dereferences the cell");
        let position = player_position();
        let mut int_loc = [0.0f32; 3];
        convert_position(cell, &position, &mut int_loc, 1);
        let sect_x = ((int_loc[0] as i32) - 2048) >> 12;
        let sect_y = ((int_loc[1] as i32) - 2048) >> 12;
        map_world_center = [
            (sect_x * 4096 + 4096) as f32,
            (sect_y * 4096 + 4096) as f32,
            0.0,
        ];
        player_loc = int_loc;
    } else {
        let position = player_position();
        let sect_x = (position[0] as i32) >> 12;
        let sect_y = (position[1] as i32) >> 12;
        map_world_center = [
            (sect_x * 4096 + 2048) as f32,
            (sect_y * 4096 + 2048) as f32,
            0.0,
        ];
    }
    player_loc[2] = 0.0;
    let mut player_offset = [
        player_loc[0] - map_world_center[0],
        player_loc[1] - map_world_center[1],
        player_loc[2] - map_world_center[2],
    ];
    let map_ratio = (map_size as f64 / 4096.0) as f32;
    player_offset[0] *= map_ratio;
    player_offset[1] *= map_ratio;
    player_offset[2] = 0.0;
    let mark = create_marker(
        [0.0, 1.5, 1.0],
        [0.5, -0.5, 1.0],
        [-0.5, -0.5, 1.0],
        [1.0, 0.0, 0.0, 0.0],
        1,
    );
    set_translate(mark, player_offset);
    let cell = player_cell().expect("canon dereferences the cell");
    let angle = (cell_angle(cell) + player_rotation_z() as f64) as f32;
    let rotation = make_rotation_z(base_rotation, angle);
    set_rotate(mark, rotation);
    attach_child(node, mark, 1);
    set_translate(node, player_pos);
    node_update(node, 0);
    node_refresh(node);
    submit(node, 30.0);
    true
}

// ---------------------------------------------------------------------------
// 0x0053b7c0 (canon 41514-42098): speak a sound by name. Name,
// emotion (default 0) and volume (default 50) are extracted (failure
// -> false); the name is copied to the second buffer. A missing
// object returns false; a cast actor with a process field whose check
// fails proceeds — otherwise false. Emotion outside [0, 8) becomes 0;
// volume clamps to [0, 100]. The text is formatted from the name and
// the speak call returns the length; the process setters run with 1
// and the length; the debug print (thread flag) closes.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn speak_sound(
    extract: &mut dyn FnMut(&mut String, &mut i32, &mut i32) -> bool,
    copy_name: &mut dyn FnMut(&str, usize) -> String,
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    actor_check: &mut dyn FnMut(usize) -> bool,
    speak: &mut dyn FnMut(usize, &str, i32, i32) -> f32,
    process_set_a: &mut dyn FnMut(usize, i32),
    process_set_b: &mut dyn FnMut(usize, f32),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str),
) -> bool {
    let mut name = String::new();
    let mut emotion = 0i32;
    let mut volume = 50i32;
    if !extract(&mut name, &mut emotion, &mut volume) {
        return false;
    }
    let _copy = copy_name(&name, 0x200);
    if object.is_none() {
        return false;
    }
    let actor = match cast_actor(object.expect("checked above")) {
        Some(a) => a,
        None => return false,
    };
    let process = match process_of(actor) {
        Some(p) => p,
        None => return false,
    };
    if actor_check(actor) {
        return false;
    }
    if emotion < 0 || emotion >= 8 {
        emotion = 0;
    }
    if volume < 0 {
        volume = 0;
    } else if volume > 100 {
        volume = 100;
    }
    let length = speak(actor, &name, emotion, volume);
    process_set_a(process, 1);
    process_set_b(process, length);
    if print_enabled {
        print_line("The NPC will speak the sound now.");
    }
    true
}

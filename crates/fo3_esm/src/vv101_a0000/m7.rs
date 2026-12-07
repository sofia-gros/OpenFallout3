//! VV-101 batch 7: loaders, resolves and logic bodies. Same seam style:
//! seam results are caller-supplied, calls logged in canon order.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004a3260: setting load: with a file, query continuation, then only for
// the DATA tag dispatch on the key-kind seam: 3 -> read int, 5 -> read
// float, 6 -> read text (size 0) and assign it.
pub fn load_setting(
    file_present: bool,
    chunk_tag: u32,
    key_kind: u32,
    read_int: (bool, i32),
    read_float: (bool, f32),
    text: &str,
    value: &mut (i32, f32, String),
    log: &mut SeamLog,
) -> bool {
    let mut result = false;
    if file_present {
        note(log, "file_more".into());
        if chunk_tag == 0x41544144 {
            match key_kind {
                3 => {
                    note(log, "read_id(int)".into());
                    value.0 = read_int.1;
                    result = read_int.0;
                }
                5 => {
                    note(log, "read_id(float)".into());
                    value.1 = read_float.1;
                    result = read_float.0;
                }
                6 => {
                    note(log, "read_text(0)".into());
                    note(log, format!("setting_assign_text({text})"));
                    value.2 = text.to_string();
                    result = true;
                }
                _ => {}
            }
        }
    }
    result
}

// 004a0ac0: region music load. The file's current chunk decides:
// RDMD-like tag A reads a value (size 0) and returns true; the RDMD tag
// reads a form id and resolves the music; anything else with the RSDD
// gate passed reads the entry array. A null file or a tag matching
// neither gate returns false.
pub struct RegionMusicState {
    pub field08: u32,
    pub music: u32,
}

pub fn load_region_music(
    file_present: bool,
    tag: u32,
    form_id: u32,
    looked_up: u32,
    swap: bool,
    size25c: u32,
    entries: &[[u32; 3]],
    global_valid: &[bool],
    state: &mut RegionMusicState,
    log: &mut SeamLog,
) -> bool {
    if !file_present || (tag != 0x444d4452 && tag != 0x44534452) {
        return false;
    }
    if tag == 0x444d4452 {
        note(log, "read_value(0)".into());
        return true;
    } else if tag == 0x4f4d4452 {
        note(log, "read_id".into());
        if form_id != 0 {
            if swap {
                state.field08 = state.field08.swap_bytes();
                note(log, "field08_swap".into());
            }
            note(log, format!("resolve_id({form_id})"));
            note(log, "lookup_form".into());
            state.music = looked_up;
            return true;
        }
    } else {
        let count = (size25c / 12) as usize;
        if size25c == 4 {
            return false;
        }
        note(log, format!("read_entries({})", count * 12));
        for (i, e) in entries.iter().take(count).enumerate() {
            let mut entry = *e;
            note(log, "placement_new_entry".into());
            if swap {
                entry = [entry[0].swap_bytes(), entry[1].swap_bytes(), entry[2].swap_bytes()];
                note(log, "entry_swap3".into());
            }
            note(log, format!("resolve_id({})", entry[0]));
            if entry[0] != 0 && global_valid.get(i).copied().unwrap_or(false) {
                note(log, "global_check_id".into());
                log.push(format!("list_add(entry{})", i));
            } else {
                note(log, "heap_free(entry)".into());
            }
        }
        note(log, "delete_entries".into());
    }
    true
}

// 004a48e0: debris load: form-type gate 0x52, clear, base load, flag
// call; DATA chunks parse (chance, path, optional flags) into a new
// entry via the create-entry seam; TDOD chunks load the last entry's
// model, or warn and load a temporary model when there is none.
pub struct DebrisLoadState {
    pub last_entry: Option<u32>,
}

pub fn load_debris(
    form_type: u8,
    tags: &[u32],
    more: &[bool],
    data_chunks: &[Option<(u8, String, Option<u8>)>],
    created_entry: u32,
    state: &mut DebrisLoadState,
    log: &mut SeamLog,
) -> bool {
    note(log, "file_form_type".into());
    if form_type != 0x52 {
        return false;
    }
    note(log, "clear_data".into());
    note(log, "base_load".into());
    note(log, "call_00454240(false)".into());
    let mut data_iter = data_chunks.iter();
    for (i, tag) in tags.iter().enumerate() {
        match *tag {
            0x44494445 => {
                note(log, "read_editor_id(512)".into());
                note(log, "set_editor_id".into());
            }
            0x444e424f => note(log, "read_bound".into()),
            0x41544144 => {
                note(log, "read_chunk_data".into());
                if let Some(Some((chance, path, flags))) = data_iter.next() {
                    let f = flags.unwrap_or(0);
                    note(log, format!("create_entry({chance},{path},{f})"));
                    state.last_entry = Some(created_entry);
                }
            }
            0x54444f4d => {
                if let Some(e) = state.last_entry {
                    note(log, format!("entry_model_load({e})"));
                } else {
                    note(log, "warn_no_entry_for_model".into());
                    note(log, "temp_model_load".into());
                }
            }
            _ => {}
        }
        if !more.get(i).copied().unwrap_or(false) {
            break;
        }
    }
    true
}

// 004a6030: water load: type gate 0x23; the DATA chunk reads a
// (u16, u32) pair, optionally swaps both, stores the second as water,
// zeroes the flags and sets the form flags; the DNAM chunk reads 8 bytes
// over the flags pair and conditionally masks and swaps.
pub struct WaterState {
    pub water: u32,
    pub flags: u32,
    pub form_flags: u32,
}

pub fn load_water(
    form_type: u8,
    tags: &[u32],
    more: &[bool],
    pair: (u16, u32),
    dnam_pair: (u32, u32),
    swap: bool,
    version: u32,
    state: &mut WaterState,
    log: &mut SeamLog,
) -> bool {
    note(log, "file_form_type".into());
    if form_type != 0x23 {
        return false;
    }
    note(log, "v018".into());
    note(log, "base_load".into());
    note(log, "call_00454240(0)".into());
    for (i, tag) in tags.iter().enumerate() {
        match *tag {
            0x444e424f => note(log, "v0e0(rec)".into()),
            0x44494445 => {
                note(log, "read_editor_id(0x200)".into());
                note(log, "v134(buf)".into());
            }
            0x41544144 => {
                note(log, "read_pair(8)".into());
                let (mut a, mut v) = pair;
                if swap {
                    a = a.swap_bytes();
                    v = v.swap_bytes();
                }
                let _ = a;
                state.water = v;
                state.flags = 0;
                state.form_flags |= 0xa4d;
                state.form_flags &= 0xbfff_ffff;
            }
            0x4c444f4d | 0x54444f4d => note(log, "load_model".into()),
            0x4d414e44 => {
                note(log, "read_flags(8)".into());
                state.flags = dnam_pair.0;
                state.water = dnam_pair.1;
                if version < 9 {
                    state.form_flags &= 0xbfff_ffff;
                }
                if swap {
                    state.flags = state.flags.swap_bytes();
                    state.water = state.water.swap_bytes();
                    note(log, "data_swap".into());
                }
            }
            _ => {}
        }
        if !more.get(i).copied().unwrap_or(false) {
            break;
        }
    }
    true
}

// 004ac1c0: texture-form load: type gate 0x4f, InitDefaults, base load,
// flag call; DATA is swap-read-swap over the 0x134 block; the three
// texture tags load into their slots; after the loop the two chance
// fields in (0, 1] are scaled by the random seam factor.
pub fn load_texture_form(
    form_type: u8,
    tags: &[u32],
    more: &[bool],
    swap: bool,
    block_swapped: &mut bool,
    chance94: &mut f32,
    chance98: &mut f32,
    rng_factor: f32,
    log: &mut SeamLog,
) -> bool {
    note(log, "file_form_type".into());
    if form_type != 0x4f {
        return false;
    }
    note(log, "init_defaults".into());
    note(log, "base_load".into());
    note(log, "call_00454240(0)".into());
    for (i, tag) in tags.iter().enumerate() {
        match *tag {
            0x41544144 => {
                if swap {
                    *block_swapped = !*block_swapped;
                    note(log, "block_swap".into());
                }
                note(log, "read_block(0x134)".into());
                if swap {
                    *block_swapped = !*block_swapped;
                    note(log, "block_swap".into());
                }
            }
            0x374d414e => note(log, "load_texture(m164)".into()),
            0x324f4349 => note(log, "load_texture(m158)".into()),
            0x4e4f4349 => note(log, "load_texture(m14c)".into()),
            0x444e424f => note(log, "load_bounds".into()),
            0x44494445 => {
                note(log, "read_editor_id(0x200)".into());
                note(log, "set_editor_id".into());
            }
            _ => {}
        }
        if !more.get(i).copied().unwrap_or(false) {
            break;
        }
    }
    if *chance94 <= 1.0 && *chance94 > 0.0 {
        *chance94 *= rng_factor;
    }
    if *chance98 <= 1.0 && *chance98 > 0.0 {
        *chance98 *= rng_factor;
    }
    true
}

// 004b4190: model-form load: type gate 0x4d; MODL group, SDOD, DATA
// (form-id read stored raw), OBND, EDID.
pub fn load_model_form(
    form_type: u8,
    tags: &[u32],
    more: &[bool],
    ids: &[u32],
    field38: &mut u32,
    log: &mut SeamLog,
) -> bool {
    note(log, "file_form_type".into());
    if form_type != 0x4d {
        return false;
    }
    note(log, "base_load".into());
    let mut id_iter = ids.iter();
    for (i, tag) in tags.iter().enumerate() {
        match *tag {
            0x4c444f4d | 0x54444f4d | 0x44444f4d | 0x44534f4d => note(log, "load_model".into()),
            0x53444f4d => {
                note(log, "read_chunk_data".into());
                note(log, "process_chunk_data".into());
            }
            0x41544144 => {
                let v = id_iter.next().copied().unwrap_or(0);
                note(log, format!("read_id({v})"));
                *field38 = v;
            }
            0x444e424f => note(log, "load_bounds".into()),
            0x44494445 => {
                note(log, "read_editor_id(0x200)".into());
                note(log, "set_editor_id".into());
            }
            _ => {}
        }
        if !more.get(i).copied().unwrap_or(false) {
            break;
        }
    }
    true
}

// 004bf7d0: encounter-zone load: type gate 0x61; EDID, OBND, and DATA
// reading 8 bytes into the data pair with only the owner word swapped.
pub fn load_encounter_zone(
    form_type: u8,
    tags: &[u32],
    more: &[bool],
    data_pair: (u32, u32),
    swap: bool,
    data: &mut (u32, u32),
    log: &mut SeamLog,
) -> bool {
    note(log, "file_form_type".into());
    if form_type != 0x61 {
        return false;
    }
    note(log, "base_load".into());
    note(log, "call_00454240(false)".into());
    for (i, tag) in tags.iter().enumerate() {
        match *tag {
            0x44494445 => {
                note(log, "read_editor_id(0x200)".into());
                note(log, "set_editor_id".into());
            }
            0x444e424f => note(log, "read_bounds".into()),
            0x41544144 => {
                note(log, "read_data(8)".into());
                *data = data_pair;
                if swap {
                    data.0 = data.0.swap_bytes();
                }
            }
            _ => {}
        }
        if !more.get(i).copied().unwrap_or(false) {
            break;
        }
    }
    true
}

// 004a1230: grass texture/parent resolution: with a current region, both
// ids are remapped against it before lookup; the texture must have type
// 0x24 to become the object, otherwise a warning fires (two format
// variants by texture presence); the parent is set only when the object
// exists and the grass form has type 0x12, else a warning fires.
pub struct GrassForms {
    pub object: u32,
    pub parent: u32,
}

pub fn resolve_grass(
    has_region: bool,
    texture_lookup: u32,
    texture_type: u8,
    grass_lookup: u32,
    grass_type: u8,
    region_has_name: bool,
    log: &mut SeamLog,
) -> GrassForms {
    let mut out = GrassForms { object: 0, parent: 0 };
    if has_region {
        note(log, "remap_id(object)".into());
        note(log, "lookup_form".into());
        note(log, "remap_id(parent)".into());
        note(log, "lookup_form".into());
    } else {
        note(log, "lookup_form".into());
        note(log, "lookup_form".into());
    }
    if texture_lookup != 0 {
        if texture_type == 0x24 {
            out.object = texture_lookup;
        } else if has_region {
            note(log, format!("warn(fmt_a,{},region_id)", if region_has_name { "region_name" } else { "empty_name" }));
        } else {
            note(log, "warn(fmt_b)".into());
        }
    } else if has_region {
        note(log, format!("warn(fmt_c,{},region_id)", if region_has_name { "region_name" } else { "empty_name" }));
    } else {
        note(log, "warn(fmt_d)".into());
    }
    if out.object != 0 && grass_lookup != 0 {
        if grass_type == 0x12 {
            out.parent = grass_lookup;
        } else {
            note(log, "warn(fmt_e)".into());
        }
    }
    out
}

// 004a4c30: impact-data resolve: five pointer resolutions in canon
// order 80, 84, 94, 90, 70 (warnings only for 90 and 70), then two part
// inits and the flag call — all gated on not-initialised.
pub fn resolve_impact(initialized: bool, ptrs: &mut [u32; 5], looked_up: [u32; 5], log: &mut SeamLog) {
    if initialized {
        return;
    }
    let names = ["ptr80", "ptr84", "ptr94", "ptr90", "ptr70"];
    for i in 0..5 {
        if ptrs[i] != 0 {
            note(log, format!("resolve_id({})", ptrs[i]));
            note(log, "lookup_form".into());
            ptrs[i] = looked_up[i];
            if ptrs[i] == 0 && i == 3 {
                note(log, "warn(fmt_90)".into());
            }
            if ptrs[i] == 0 && i == 4 {
                note(log, "warn(fmt_70)".into());
            }
        }
        let _ = names[i];
    }
    note(log, "part68_init(this)".into());
    note(log, "part54_init(this)".into());
    note(log, "call_00454240(true)".into());
}

// 004a6940: projectile resolve: part init, then seven pointer
// resolutions in order; afterwards the explosion pointer is cleared
// when the flag query fails; flag call last. Gated on not-disabled.
pub fn resolve_projectile(disabled: bool, ptrs: &mut [u32; 7], looked_up: [u32; 7], flag060: bool, log: &mut SeamLog) {
    if disabled {
        return;
    }
    note(log, "part58_init(this)".into());
    for i in 0..7 {
        if ptrs[i] != 0 {
            note(log, format!("resolve_id({})", ptrs[i]));
            note(log, "lookup_form".into());
            ptrs[i] = looked_up[i];
        }
    }
    if !flag060 {
        ptrs[2] = 0;
    }
    note(log, "call_00454240(1)".into());
}

// 004b3430: activator resolve: three part inits, then four sound/water/
// radio resolutions with MASTERFILE warnings; the radio pointer is
// additionally zeroed when its validity query fails.
pub fn resolve_activator(deleted: bool, ptrs: &mut [u32; 4], looked_up: [u32; 4], radio_valid: bool, log: &mut SeamLog) {
    if deleted {
        return;
    }
    note(log, "part5c_init(this)".into());
    note(log, "part68_init(this)".into());
    note(log, "part3c_init(this)".into());
    let msgs = [
        "MASTERFILE: Could not find looping sound",
        "MASTERFILE: Could not find activate sound",
        "MASTERFILE: Could not find water form",
        "MASTERFILE: Could not find radio station",
    ];
    for i in 0..4 {
        if ptrs[i] != 0 {
            note(log, format!("resolve_id({})", ptrs[i]));
            note(log, "lookup_form".into());
            ptrs[i] = looked_up[i];
            if i < 3 {
                if ptrs[i] == 0 {
                    note(log, format!("warn({})", msgs[i]));
                }
            } else {
                if ptrs[i] == 0 || !radio_valid {
                    note(log, format!("warn({})", msgs[i]));
                    ptrs[i] = 0;
                }
            }
        }
    }
    note(log, "call_00454240(true)".into());
}

// 004b6ee0: container resolve: gated on not-initialised; four part inits
// in order 68, 30, 7c, 48; two sound resolutions with warnings; the
// initialised flag is set at the end.
pub fn resolve_container(initialized: bool, ptrs: &mut [u32; 2], looked_up: [u32; 2], log: &mut SeamLog) {
    if initialized {
        return;
    }
    for p in ["part68_init_item", "part30_init_item", "part7c_init_item", "part48_init_item"] {
        note(log, p.into());
    }
    for i in 0..2 {
        if ptrs[i] != 0 {
            note(log, format!("remap_id({})", ptrs[i]));
            note(log, "lookup_form".into());
            ptrs[i] = looked_up[i];
            if ptrs[i] == 0 {
                note(log, "warn(MASTERFILE: Could not find open sound)".into());
            }
        }
    }
    note(log, "set_initialized(true)".into());
}

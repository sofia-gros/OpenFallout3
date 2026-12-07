//! Part 10: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x0052c770 (canon 5810-6116): set the actor target. The target is
// extracted (failure -> false); with a target whose validity check on
// the actor passes, the target setter runs.
// ---------------------------------------------------------------------------

pub fn set_actor_target(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    actor: usize,
    is_valid: &mut dyn FnMut(usize) -> bool,
    set_target: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut target: Option<usize> = None;
    if !extract(&mut target) {
        return false;
    }
    if let Some(target_id) = target {
        if is_valid(actor) {
            set_target(actor, target_id);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052d950 (canon 2756-3065): configure the object. Nine ints are
// extracted (the fifth and sixth start at 1, the rest at 0; failure
// -> false). When the object's check slot passes: the reset slot runs
// with 0, then the configure call receives the ints in canon order
// (a1, a2, a3, a4, a9) followed by the four boolean conversions.
// The object is dereferenced unconditionally by the check (a missing
// object traps, as in canon).
// ---------------------------------------------------------------------------

pub fn configure_object(
    extract: &mut dyn FnMut(&mut [i32; 9]) -> bool,
    object: Option<usize>,
    check: &mut dyn FnMut(usize) -> bool,
    reset: &mut dyn FnMut(usize, i32),
    configure: &mut dyn FnMut(usize, i32, i32, i32, i32, i32, bool, bool, bool, bool),
) -> bool {
    let mut values = [0, 0, 0, 0, 1, 1, 0, 0, 0];
    if !extract(&mut values) {
        return false;
    }
    let obj = object.expect("canon dereferences the object");
    if check(obj) {
        reset(obj, 0);
        configure(
            obj,
            values[0],
            values[1],
            values[2],
            values[3],
            values[8],
            values[4] != 0,
            values[5] != 0,
            values[6] != 0,
            values[7] != 0,
        );
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00533a20 (canon 37622-37939): dump the texture palette. The
// filename (512 buffer, initially empty) is extracted when parameter
// info exists (failure -> false). An empty filename is derived: the
// interior cell gives "TexDump-INT-<cell>.txt"; else the world gives
// "TexDump-<world>.<x>.<y>.txt"; else "TexDump-UNKNOWN.txt"; a still
// empty result falls back to the literal path from the binary. The
// counter adjusts up, the header prints, and the file opens. The
// global texture list is walked (every node counted); nodes with
// renderer data contribute their size to the total and are inserted
// into a 2048-slot table kept sorted by descending size: the scan
// takes the first empty slot or the first slot whose texture is
// smaller (re-reading sizes during the scan), then shifts the tail
// down by one. After the totals line, each occupied slot prints and
// writes one line: source textures take their file name (falling back
// to the texture name, then the unnamed literal), rendered textures
// take the rendered forms; the name is lowercased, categorised by
// path substring in canon order, and the line carries index,
// category, name, dimensions, size in KiB, format name,
// refcount - 1, level letter and class name. The file closes, the
// footer prints, and the counter adjusts down.
// ---------------------------------------------------------------------------

pub struct TextureInfo {
    pub has_renderer_data: bool,
    pub is_source: bool,
    pub file_name: Option<String>,
    pub name: Option<String>,
    pub width: i32,
    pub height: i32,
    pub ref_count: i32,
    pub level: i32,
    pub format_name: String,
    pub class_name: String,
}

#[allow(clippy::too_many_arguments)]
pub fn dump_texture_palette(
    has_params: bool,
    extract: &mut dyn FnMut(&mut String) -> bool,
    interior_cell_name: &mut dyn FnMut() -> Option<String>,
    world_name: &mut dyn FnMut() -> Option<String>,
    grid: (i32, i32),
    adjust_counter: &mut dyn FnMut(bool),
    print_line: &mut dyn FnMut(&str),
    open_file: &mut dyn FnMut(&str, i32, i32, i32),
    file_seek: &mut dyn FnMut(i32, i32),
    file_write: &mut dyn FnMut(&str, usize),
    file_close: &mut dyn FnMut(),
    texture_list: &[usize],
    texture_size: &mut dyn FnMut(usize) -> u32,
    texture_info: &mut dyn FnMut(usize) -> TextureInfo,
) -> bool {
    let mut filename = String::new();
    if has_params && !extract(&mut filename) {
        return false;
    }
    if filename.is_empty() {
        if let Some(cell) = interior_cell_name() {
            filename = format!("{}-INT-{}.txt", "TexDump", cell);
        } else if let Some(world) = world_name() {
            filename = format!("{}-{}.{}.{}.txt", "TexDump", world, grid.0, grid.1);
        } else {
            filename = format!("{}-UNKNOWN.txt", "TexDump");
        }
        if filename.is_empty() {
            filename = "D:\\\\TexDump.txt".to_string();
        }
    }
    adjust_counter(true);
    print_line("TEXTURES: <<< DUMPTEXTUREPALETTE results");
    open_file(&filename, 1, 0x2800, 0);
    file_seek(0, 0);
    let mut textures: Vec<Option<usize>> = vec![None; 0x800];
    let mut total: u32 = 0;
    let mut count = 0i32;
    for &texture in texture_list {
        count += 1;
        let info = texture_info(texture);
        if info.has_renderer_data {
            let size = texture_size(texture);
            total = total.wrapping_add(size);
            let mut found: i32 = -1;
            let mut j = 0usize;
            while j < 0x800 && found == -1 {
                match textures[j] {
                    None => found = j as i32,
                    Some(existing) => {
                        if texture_size(existing) < size {
                            found = j as i32;
                        }
                    }
                }
                j += 1;
            }
            if found != -1 {
                let found = found as usize;
                let mut k = 0x7ffusize;
                while k > found {
                    textures[k] = textures[k - 1];
                    k -= 1;
                }
                textures[found] = Some(texture);
            }
        }
    }
    let totals = format!(
        "TEXTURES: Total Textures = {} @ {:.2} Mb",
        count,
        total as f64 / 1048576.0
    );
    print_line(&totals);
    for i in 0..0x800usize {
        if let Some(texture) = textures[i] {
            let info = texture_info(texture);
            let mut name: String;
            let mut is_rendered = false;
            if info.is_source {
                let mut nm: Option<&str> = info.file_name.as_deref();
                if nm.map_or(true, |s| s.is_empty()) {
                    nm = info.name.as_deref();
                }
                if nm.map_or(false, |s| !s.is_empty()) {
                    name = nm.unwrap_or_default().to_string();
                } else {
                    name = "UNNAMED SOURCE TEXTURE".to_string();
                }
            } else {
                is_rendered = true;
                match info.name.as_deref() {
                    Some(nm) if !nm.is_empty() => {
                        name = format!("RENDERED_TEXTURE ({})", nm);
                    }
                    _ => {
                        name = "RENDERED_TEXTURE (none)".to_string();
                    }
                }
            }
            name = name.to_lowercase();
            let mut category = "SYSTEM";
            if !is_rendered {
                let lower = name.as_str();
                if lower.contains("\\armor\\")
                    || lower.contains("\\creatures\\")
                    || lower.contains("\\characters\\")
                    || lower.contains("\\pipboy3000\\")
                    || lower.contains("\\weapons\\")
                    || lower.contains("\\decals\\")
                    || lower.contains("\\projectiles\\")
                {
                    category = "ACTOR";
                } else if lower.contains("\\fonts\\") || lower.contains("\\interface\\") {
                    category = "MENUS";
                } else if lower.contains("\\effects\\") || lower.contains("\\gore\\") {
                    category = "EFFECTS";
                } else if lower.contains("\\sky\\") {
                    category = "SKY";
                } else if lower.contains("\\lod\\") {
                    category = "LOD";
                } else if lower.contains("\\water\\") {
                    category = "WATER";
                } else {
                    category = "MISCREF";
                }
            }
            let size = texture_size(texture);
            let line = format!(
                "TEXTURES: {}:\t{}\t{}\t{}x{}\t{}\t{}\trefcount {}\t{}\t{}\r\n",
                i + 1,
                category,
                name,
                info.width,
                info.height,
                size >> 10,
                info.format_name,
                info.ref_count - 1,
                if info.level == 3 { "L" } else { "H" },
                info.class_name
            );
            print_line(&line);
            let bytes = line.len() + 1;
            file_write(&line, bytes);
        }
    }
    file_close();
    print_line("TEXTURES: >>> DUMPTEXTUREPALETTE results");
    adjust_counter(false);
    true
}

// ---------------------------------------------------------------------------
// 0x00521f20 (canon 21163-21493): force an actor value. The value
// index and amount are extracted (failure -> false). With a cast
// actor: when the definition's flag bit 14 is clear, the delta
// (amount as double minus the current value, narrowed to float) is
// applied with mode 0; when the bit is set and the global debug flag
// is on, the cannot-modify line prints with the value's name. Format
// read from the binary.
// ---------------------------------------------------------------------------

pub fn force_actor_value(
    extract: &mut dyn FnMut(&mut u32, &mut i32) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    definition_flags: &mut dyn FnMut(u32) -> u32,
    current_value: &mut dyn FnMut(usize, u32) -> f64,
    modify_value: &mut dyn FnMut(usize, u32, f32, i32),
    debug_flag: bool,
    value_name: &mut dyn FnMut(u32) -> String,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut actor_value = 0u32;
    let mut amount = 0i32;
    if !extract(&mut actor_value, &mut amount) {
        return false;
    }
    if let Some(actor) = cast_actor() {
        let flags = definition_flags(actor_value);
        if ((flags >> 14) as u8 & 1) == 0 {
            let desired = amount as f64;
            let delta = (desired - current_value(actor, actor_value)) as f32;
            modify_value(actor, actor_value, delta, 0);
        } else if debug_flag {
            let name = value_name(actor_value);
            print_line(format!(
                "Actor Value '{}' cannot be modified in scripts or the console.",
                name
            ));
        }
    }
    true
}

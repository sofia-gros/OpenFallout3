//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c07.rs

#[cfg(test)]
#[path = "c07_tests.rs"]
mod tests;

pub struct PathInfo {
    /// String length (the original resolves the 0xffff sentinel through
    /// strlen; the resolved length is supplied here).
    pub len: usize,
    pub default_path: String,
    pub path: String,
}

pub struct FormRec {
    pub type_: u32,
    pub editor_id: String,
    pub a8_bit: bool,
    pub icon: Option<PathInfo>,
    pub texture: Option<PathInfo>,
    pub biped_path: Option<String>,
    pub biped_default: String,
}

/// 0x0043e5c0: when the global skip flag is set or there is no form map,
/// do nothing. Otherwise, for each form in map order: icon forms first,
/// else texture forms, else biped forms, logging missing assets exactly
/// as in the trace (the type-name lookup is a seam).
#[allow(clippy::too_many_arguments)]
pub fn validate_forms(map_present: bool, forms: &[FormRec], skip_all: bool,
                      icon_flag: bool, texture_flag: bool,
                      file_exists: &mut dyn FnMut(&str) -> bool,
                      type_name: &mut dyn FnMut(u32) -> String,
                      event: &mut dyn FnMut(&str)) {
    if skip_all { return; }
    if !map_present { return; }
    for f in forms {
        if let Some(icon) = &f.icon {
            if icon_flag && (f.type_ != 0x1e || f.a8_bit) {
                if icon.len == 0 {
                    event(&format!("FORMS: Icon missing for {} '{}'.", type_name(f.type_), f.editor_id));
                } else {
                    let buf = format!("{}{}", icon.default_path, icon.path);
                    if !file_exists(&buf) {
                        event(&format!("FORMS: Icon '{}' missing for {} '{}'.", icon.path, type_name(f.type_), f.editor_id));
                    }
                }
            }
        } else if let Some(tex) = &f.texture {
            if texture_flag {
                if tex.len == 0 {
                    if f.type_ != 7 && f.type_ != 0x41 {
                        event(&format!("TEXTURES: Texture missing for {} '{}'.", type_name(f.type_), f.editor_id));
                    }
                } else {
                    let buf = if f.type_ != 0x12 {
                        format!("{}{}", tex.default_path, tex.path)
                    } else {
                        format!("{}\\Landscape\\{}", tex.default_path, tex.path)
                    };
                    if !file_exists(&buf) {
                        event(&format!("TEXTURES: Texture '{}' missing for {} '{}'.", tex.path, type_name(f.type_), f.editor_id));
                    }
                }
            }
        } else if let Some(path) = &f.biped_path {
            if icon_flag {
                if path.is_empty() {
                    event(&format!("FORMS: Icon missing for {} '{}'.", type_name(f.type_), f.editor_id));
                } else {
                    let buf = format!("{}{}", f.biped_default, path);
                    if !file_exists(&buf) {
                        event(&format!("MENUS: Icon '{}' missing for {} '{}'.", path, type_name(f.type_), f.editor_id));
                    }
                }
            }
        }
    }
}

/// 0x0043c590: remove an entry from the table: when the entry exists and
/// its index is below the count, clear the slot, decrement `used` when
/// the slot was occupied, and decrement `count` when the index was the
/// last one (compared as (count - 1) truncated to u16).
pub fn remove_table_entry(entry_index: Option<u32>, entries: &mut [u32],
                          count: &mut u16, used: &mut u16) {
    if let Some(index) = entry_index {
        if index < *count as u32 {
            let slot = &mut entries[index as usize];
            let old = *slot;
            *slot = 0;
            if old != 0 { *used -= 1; }
            if index == (*count).wrapping_sub(1) as u32 {
                *count -= 1;
            }
        }
    }
}

pub struct Creature {
    pub selector: u32,
    pub data: u32,
}

/// 0x0042e8e0: cast the model to a creature (seam result supplied); when
/// it succeeds, take its selector, copy its path into a 260-byte buffer
/// and truncate it just after the last '\\', dispatch the load, and when
/// a context is present run both processor queries, applying and
/// disposing/freeing each non-null result in order.
pub fn process_model(creature: Option<Creature>, model_path: &str, mode: i32, flags: i32,
                     context_present: bool,
                     first_result: &mut dyn FnMut() -> Option<u32>,
                     second_result: &mut dyn FnMut() -> Option<u32>,
                     event: &mut dyn FnMut(&str)) {
    let saved_flags = flags;
    if let Some(c) = creature {
        let mut path = model_path.to_string();
        if let Some(pos) = path.rfind('\\') {
            path.truncate(pos + 1);
        }
        event(&format!("dispatch:{}:{}:{}:{}:{}", c.selector, c.data, mode, saved_flags, path));
        if context_present {
            if let Some(payload) = first_result() {
                event(&format!("apply_result:{payload}:{mode}:{saved_flags}"));
                event("dispose_result");
                event("free_result");
            }
            if let Some(payload) = second_result() {
                event(&format!("apply_result:{payload}:{mode}:{saved_flags}"));
                event("dispose_result");
                event("free_result");
            }
        }
    }
}

/// 0x0042be50: under memory context 0x33, take the cached model for the
/// name when present (setting flag bit 0 and returning it); otherwise
/// open the file and, when the stream loads it, create the model; on
/// failure log whether the file could not be found or could not be
/// loaded. The context is restored on exit.
pub fn load_kf(name: &str, map_hit: Option<u32>, file_present: bool, stream_ok: bool,
               ctx: &mut i32,
               make_model: &mut dyn FnMut(&str) -> u32,
               event: &mut dyn FnMut(&str)) -> Option<u32> {
    let saved = *ctx;
    *ctx = 0x33;
    let result = if let Some(model) = map_hit {
        event("flags_or_1");
        Some(model)
    } else if file_present && stream_ok {
        Some(make_model(name))
    } else {
        event(&format!("MODEL ERROR: Could not {} file '{}'.", if file_present { "load" } else { "find" }, name));
        None
    };
    *ctx = saved;
    result
}

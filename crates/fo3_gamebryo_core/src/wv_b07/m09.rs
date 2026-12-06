//! m09: factories, dispatch, formulas and resize logic.
use crate::common::*;

// ---- 00546e00: condition-object factory ----

/// Type 0, 1 or 2 constructs the matching object flavour; anything else
/// yields null.
pub fn create_condition_object(record_type: i32, trace: &mut Trace) -> Option<u8> {
    match record_type {
        0 => {
            ev(trace, "create-type0".into());
            Some(0)
        }
        1 => {
            ev(trace, "create-type1".into());
            Some(1)
        }
        2 => {
            ev(trace, "create-type2".into());
            Some(2)
        }
        _ => None,
    }
}

// ---- 00556140: form use dispatch ----

/// Resolve the item for the form first. Type 40 routes to the user's
/// form call; a resolved item receives the use call with the low flag
/// bit and -1; otherwise a named-cast log fires with the form's name or
/// the default text. Then the form's wrapper list, when present, has
/// every child's item resolved and used the same way. Always true.
#[allow(clippy::too_many_arguments)]
pub fn use_form_dispatch(
    form_type: u8,
    has_item: bool,
    flags: u32,
    cast_name: Option<&str>,
    default_text: &str,
    children_with_items: &[bool],
    trace: &mut Trace,
) -> bool {
    ev(trace, "resolve-item".into());
    if form_type == 40 {
        ev(trace, "user-form-call".into());
    } else if has_item {
        ev(trace, format!("item-use:{}:-1", flags & 1));
    } else {
        let name = cast_name.unwrap_or(default_text);
        ev(trace, format!("log-unnamed:{}", name));
    }
    for (i, has) in children_with_items.iter().enumerate() {
        if *has {
            ev(trace, format!("child-use:{}:{}:-1", i, flags & 1));
        }
    }
    true
}

// ---- 0055e110: path change setter ----

/// The input is copied to a stack buffer first. The compare: both null
/// is equal; a null stored string against a copy, or a non-null copy
/// against a null stored string, compares unequal via the
/// (copy==null)*2-1 formula; otherwise a case-insensitive compare.
/// Equal returns false; otherwise the path is set and true returned.
pub fn set_path_if_changed(stored: Option<&str>, new_text: &str) -> bool {
    let compare = compare_path(stored, Some(new_text));
    if compare == 0 {
        return false;
    }
    true
}

fn compare_path(stored: Option<&str>, copy: Option<&str>) -> i32 {
    if let Some(c) = copy {
        if let Some(s) = stored {
            return if s.eq_ignore_ascii_case(c) { 0 } else { 1 };
        }
    } else if stored.is_none() {
        return 0;
    }
    (copy.is_none() as i32) * 2 - 1
}

// ---- 00542910: block reset ----

pub fn reset_block(trace: &mut Trace) -> [u8; 0x3c] {
    ev(trace, "memset:34:60".into());
    ev(trace, "zero:70".into());
    [0; 0x3c]
}

// ---- 00544300: object clone ----

/// Allocate and construct; set the clone's string from this object's
/// first field; copy the sub-object through its copy routine; copy the
/// first trailing word — the second word is *not* copied.
pub fn clone_object(
    own: (i32, u16, u16),
    trace: &mut Trace,
) -> (i32, u16, u16) {
    ev(trace, "alloc-object".into());
    ev(trace, format!("set-string:{}", own.0));
    ev(trace, "copy-sub".into());
    (own.0, own.1, 0)
}

// ---- 00546c20: condition chain evaluation ----

/// result starts true. Entries are fetched by increasing index starting
/// at 0; only operation 0x46 entries evaluate: the callee writes a
/// double, and result becomes (value == 1.0). Non-matching operations
/// leave result untouched.
pub fn evaluate_conditions(entries: &[(u16, f64)]) -> bool {
    let mut result = true;
    for (operation, value) in entries {
        if *operation == 0x46 {
            result = *value == 1.0;
        }
    }
    result
}

// ---- 005550f0: NPC health formula ----

/// Level from the base data, clamped up to 1. With a non-zero health
/// field: (offset + attribute) * mult + (useBase ? health : 0) +
/// (level - 1) * levelMult, truncated to int; a zero health field
/// yields 0. Negative results clamp to 0.
pub fn npc_health(
    level_raw: u16,
    health_field: u32,
    use_base: bool,
    attribute: u8,
    offset: f32,
    mult: f32,
    level_mult: f32,
) -> i32 {
    let mut level = level_raw as i32;
    if level < 1 {
        level = 1;
    }
    let mut result = if health_field != 0 {
        ((offset + attribute as f32) * mult
            + if use_base { health_field } else { 0 } as f32
            + (level - 1) as f32 * level_mult) as i32
    } else {
        0
    };
    if result < 0 {
        result = 0;
    }
    result
}

// ---- 00543cf0: named-owner difference ----

/// Cast failure means different. Name presence must match on both
/// sides; two present names compare with the CRT string compare. Then
/// the member predicate, then the value word.
pub fn named_owner_differs(
    cast: Option<(Option<&str>, bool, u16)>,
    own_name: Option<&str>,
    own_value: u16,
) -> bool {
    let (other_name, member_differs, other_value) = match cast {
        None => return true,
        Some(p) => p,
    };
    if (own_name.is_some() && other_name.is_none())
        || (own_name.is_none() && other_name.is_some())
    {
        return true;
    }
    if let (Some(a), Some(b)) = (own_name, other_name) {
        if a != b {
            return true;
        }
    }
    if member_differs {
        return true;
    }
    if own_value != other_value {
        return true;
    }
    false
}

// ---- 00546b50: perk field reset ----

/// Stores the five default bytes in order and returns false.
pub fn reset_perk_fields(state: &mut [u8; 5]) -> bool {
    state[0] = 0;
    state[1] = 0;
    state[2] = 1;
    state[3] = 1;
    state[4] = 0;
    false
}

// ---- 00548d90: array resize policy ----

pub struct ResizeState {
    pub has_data: bool,
    pub size: u32,
    pub capacity: u32,
}

/// Length 0: with data, a trim frees it and zeroes capacity; size
/// zeroes regardless (inside the data branch only). Length above
/// capacity: allocate fresh when capacity is 0, else grow through the
/// helper; capacity and size become length. Length below size: size
/// becomes length, and a trim at or under a quarter capacity shrinks
/// through the helper. Otherwise size becomes length.
pub fn resize_array(state: &mut ResizeState, length: u32, trim: bool, trace: &mut Trace) {
    if length == 0 {
        if state.has_data {
            if trim {
                ev(trace, "free-data".into());
                state.has_data = false;
                state.capacity = 0;
            }
            state.size = 0;
        }
    } else if length > state.capacity {
        if state.capacity == 0 {
            ev(trace, format!("allocate:{}", length));
            state.has_data = true;
            state.capacity = length;
            state.size = length;
        } else {
            ev(trace, format!("grow:{}:{}", length, state.size));
            state.capacity = length;
            state.size = length;
        }
    } else if length < state.size {
        state.size = length;
        if trim && length <= (state.capacity >> 2) {
            ev(trace, format!("shrink:{}", length));
            state.capacity = length;
        }
    } else {
        state.size = length;
    }
}

// ---- 00554530: idle directory construction ----

/// Set the name string, initialise both arrays with their flag word
/// set, and zero the 0x30-byte data block.
pub fn construct_idle_directory(trace: &mut Trace) {
    ev(trace, "set-name".into());
    ev(trace, "init-array:first".into());
    ev(trace, "init-array:second".into());
    ev(trace, "zero-data:48".into());
}

// ---- 00557bc0: worn-object initialisation walk ----

/// The slot walk runs i from 0 to 21 with canon's in-loop remapping:
/// slots 3 and 5 are deferred (the counter skips them, and the 20/21
/// iterations are redirected to 3/5, which then restore the counter).
/// The effective visit order is 0,1,2,4,6,7,...,19,3,5. Each visited
/// slot fetches its worn item; a present item's object goes through the
/// use dispatch, and a false result logs the "need support" message
/// with the slot name and the object's name.
pub fn init_worn_objects(
    has_reference: bool,
    has_biped: bool,
    slot_objects: &[Option<bool>; 22],
    trace: &mut Trace,
) {
    if !has_reference || !has_biped {
        return;
    }
    let mut i: i32 = 0;
    while i <= 21 {
        if i == 3 || i == 5 {
            i += 1;
        } else if i == 20 {
            i = 3;
        } else if i == 21 {
            i = 5;
        }
        let slot = i as usize;
        if let Some(use_ok) = slot_objects[slot] {
            ev(trace, format!("fetch-slot:{}", slot));
            if !use_ok {
                ev(trace, format!("log-need-support:{}", slot));
            }
        }
        if i == 3 {
            i = 20;
        } else if i == 5 {
            i = 21;
        }
        i += 1;
    }
}

// ---- 0055e8e0: block destruction with global cleanup ----

/// Global counter zeroes; a present global buffer is freed and its
/// pointer nulled; the two global words clear (0x4A before 0x48); the
/// member pointer, when present, is saved-called then freed.
pub fn destroy_block(
    global_buffer: &mut bool,
    member: Option<u32>,
    trace: &mut Trace,
) -> (u16, u16) {
    ev(trace, "zero-global-counter".into());
    if *global_buffer {
        ev(trace, "heap-free-global".into());
        *global_buffer = false;
    }
    let words = (0u16, 0u16);
    if let Some(m) = member {
        ev(trace, format!("member-save:{}", m));
        ev(trace, format!("heap-free-member:{}", m));
    }
    words
}

// ---- 00541380: SLSD record body read ----

/// Null file returns. The file's current type must equal the SLSD code
/// or nothing is read. The 0x18-byte body reads in; with the file's
/// swap flag set, the first dword and the qword at offset 8 are
/// byte-swapped (the remaining dwords are not).
pub fn read_slsd_record(
    file_type: Option<u32>,
    swap: bool,
    body: [u8; 0x18],
    trace: &mut Trace,
) -> Option<[u8; 0x18]> {
    let ty = file_type?;
    if ty != 0x4453_4c53 {
        return None;
    }
    ev(trace, "read-data:24".into());
    let mut out = body;
    if swap {
        let mut f00 = u32::from_le_bytes(out[0..4].try_into().unwrap());
        f00 = f00.swap_bytes();
        out[0..4].copy_from_slice(&f00.to_le_bytes());
        let mut f08 = u64::from_le_bytes(out[8..16].try_into().unwrap());
        f08 = f08.swap_bytes();
        out[8..16].copy_from_slice(&f08.to_le_bytes());
    }
    Some(out)
}

// ---- 005451c0 / 005451d0: type-3 payload accessors (two layouts) ----

pub fn payload_if_type3(data: Option<u32>, data_type: u8) -> Option<u32> {
    if data_type == 3 {
        return data;
    }
    None
}

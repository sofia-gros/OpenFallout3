//! Eighth group of the 004a0000 block: multi-base construction, the
//! dialogue-start body, geometry helpers, and block-copy bodies.

/// Result of the multi-base construction.
pub struct ConstructedForm {
    pub tables: [&'static str; 6],
    pub form_type: u8,
    pub field78: u32,
    pub field7c: u32,
    pub field80: u32,
    pub active: bool,
    pub field88: u32,
    pub field8c: u32,
}

/// 0x004b90c0: construction installs the six base vtable seams in
/// initializer order, zeroes fields 0x78/0x7c/0x80, clears the active
/// flag, zeroes fields 0x88/0x8c, and sets the form type to 0x1c.
pub fn construct_multi_base() -> ConstructedForm {
    ConstructedForm {
        tables: ["base_a", "name", "base_b", "base_c", "base_d", "component"],
        form_type: 0x1c,
        field78: 0,
        field7c: 0,
        field80: 0,
        active: false,
        field88: 0,
        field8c: 0,
    }
}

/// Fields set by the in-place construction.
pub struct InPlaceFields {
    pub active: u8,
    pub value14: i32,
    pub value0c: i32,
}

/// 0x004a38c0: registers the global object through the seam, installs
/// the vtable seam, then clears active, zeroes value14, and sets
/// value0C to -1.
pub fn construct_in_place(events: &mut Vec<&'static str>) -> InPlaceFields {
    events.push("register_global");
    events.push("install_vtable");
    InPlaceFields { active: 0, value14: 0, value0c: -1 }
}

/// Seams for the dialogue-start body.
pub struct DialogueSeams<'a> {
    /// The holder's speaker for the reference's extra data (consulted
    /// in the player-target branch and again in the non-actor branch).
    pub holder_speaker: &'a dyn Fn() -> Option<u64>,
    pub ref_is_actor: bool,
    pub target_is_base: bool,
    pub target_base_form: u64,
    /// The speaker's package: (package type, package target form).
    pub speaker_package: &'a dyn Fn() -> Option<(u8, u64)>,
}

/// 0x004a7a80: starts dialogue. When the target is the player and the
/// reference's holder has a speaker, a subtitle is queued through the
/// subtitle seam and the body returns false. Otherwise the speaker is
/// the reference itself when it is an actor, else the holder's speaker
/// after linking and flagging the reference. With a speaker: a player
/// target triggers the menu and say seams; another target starts the
/// conversation unless the speaker's type-0x1c package already
/// targets the target form. Returns true on those paths.
pub fn start_dialogue(
    reference: u64,
    target: u64,
    player_token: u64,
    owner_field84: u32,
    subtitle_value: f32,
    seams: &DialogueSeams,
    events: &mut Vec<String>,
) -> bool {
    if target == player_token {
        if let Some(speaker) = (seams.holder_speaker)() {
            let _ = speaker;
            events.push(format!("subtitle:{}", subtitle_value));
            return false;
        }
    }
    let speaker: Option<u64>;
    if seams.ref_is_actor {
        speaker = Some(reference);
    } else {
        events.push("link_reference".to_string());
        events.push("set_flag_80000000".to_string());
        speaker = (seams.holder_speaker)();
    }
    let target_form = if !seams.target_is_base {
        seams.target_base_form
    } else {
        target
    };
    if let Some(sp) = speaker {
        if target == player_token {
            events.push("menu_open".to_string());
            events.push(format!("say:{}:{}:{}", sp, owner_field84, 1));
        } else if let Some((pkg_type, pkg_target)) = (seams.speaker_package)() {
            if pkg_type == 0x1c && pkg_target == target_form {
                return true;
            }
            events.push(format!("start_conversation:{}", target_form));
        } else {
            events.push(format!("start_conversation:{}", target_form));
        }
    }
    true
}

/// A short point for the bound-diagonal body.
#[derive(Clone, Copy)]
pub struct ShortPoint {
    pub x: i16,
    pub y: i16,
    pub z: i16,
}

/// 0x004b2220: diagonal length of the bound: delta is min - max in
/// wrapping short arithmetic; the squared length sums the int squares
/// as unsigned; the length is the double square root of the sum read
/// as a signed int, narrowed to float, times the scale seam.
pub fn bound_diagonal(min: ShortPoint, max: ShortPoint, scale: f64) -> f32 {
    let dx = min.x.wrapping_sub(max.x);
    let dy = min.y.wrapping_sub(max.y);
    let dz = min.z.wrapping_sub(max.z);
    let a = (dx as i32) * (dx as i32);
    let b = (dy as i32) * (dy as i32);
    let c = (dz as i32) * (dz as i32);
    let sum = (b as u32).wrapping_add(a as u32).wrapping_add(c as u32);
    let len = ((sum as i32) as f64).sqrt() as f32;
    (len as f64 * scale) as f32
}

/// 0x004bbca0: fills the 3x3 matrix as an X-axis rotation from the
/// sine/cosine seam pair.
pub fn rotation_x(angle: f32, sincos: &dyn Fn(f32) -> (f32, f32)) -> [[f32; 3]; 3] {
    let (s, c) = sincos(angle);
    [
        [1.0, 0.0, 0.0],
        [0.0, c, s],
        [0.0, -s, c],
    ]
}

/// 0x004a7450: reset, open the model with the three chunk tags in
/// order, and finish.
pub fn model_open_sequence(events: &mut Vec<(&'static str, u32)>) {
    events.push(("reset", 0));
    events.push(("model_begin_a", 0x4C44_4F4D));
    events.push(("model_begin_b", 0x5444_4F4D));
    events.push(("model_begin_c", 0x5344_4F4D));
    events.push(("finish", 0));
}

/// The three block ranges copied by the block-copy bodies, in order:
/// (offset, size).
pub const BLOCK_RANGES: [(usize, usize); 3] = [(0x58, 0x5c), (0xb4, 0x54), (0x18, 0x40)];

/// 0x004aaf40: resolves the argument through the cast seam; on
/// success it registers the resolved form and copies the three
/// blocks in order.
pub fn cast_and_copy_blocks(cast_ok: bool, events: &mut Vec<(&'static str, usize, usize)>) {
    if cast_ok {
        events.push(("register_resolved", 0, 0));
        for (off, size) in BLOCK_RANGES {
            events.push(("copy_block", off, size));
        }
    }
}

/// 0x004afb90: reset, write the component, and finish.
pub fn write_component_sequence(events: &mut Vec<&'static str>) {
    events.push("reset");
    events.push("write_component");
    events.push("finish");
}

/// 0x004a8510: when the owner exists, creates its extras with type
/// 0x50 through the create seam.
pub fn create_extras(owner_present: bool, events: &mut Vec<i32>) {
    if owner_present {
        events.push(0x50);
    }
}

/// 0x004aaec0: copies the three blocks from the source looked up by
/// id 0x3d through the lookup seam, or zeroes the same three blocks
/// when no source exists.
pub fn copy_or_zero_blocks(source_present: bool, events: &mut Vec<(&'static str, usize, usize)>) {
    for (off, size) in BLOCK_RANGES {
        if source_present {
            events.push(("copy_block", off, size));
        } else {
            events.push(("zero_block", off, size));
        }
    }
}

/// 0x004ad660: when the form is of the flora type (seam), it is added
/// through the add seam.
pub fn add_if_flora(is_flora: bool, events: &mut Vec<&'static str>) {
    if is_flora {
        events.push("add_form");
    }
}

/// 0x004b4120: one-time init without an error path: when not
/// initialized, the sub-object initializes; a present item is
/// registered against the default handle seam and replaced by the
/// create seam's result (possibly none); the flag is set last.
pub fn init_once_quiet(
    initialized: bool,
    item: Option<u32>,
    default_handle: i32,
    created: Option<u32>,
    events: &mut Vec<(&'static str, u32)>,
) -> Option<u32> {
    let mut item = item;
    if initialized {
        return item;
    }
    events.push(("init_sub", 0));
    if let Some(id) = item {
        events.push(("register", id));
        let _ = default_handle;
        item = created;
    }
    events.push(("set_flag", 1));
    item
}

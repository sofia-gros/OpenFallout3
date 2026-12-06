//! Small stateful functions and constructors (addresses in MAPPING.md).
//! Virtual calls and callees are event-log seams; nothing is invented.

use std::collections::VecDeque;

// ---------- 0059fbf0 ----------
/// Object whose flag word at offset 0x30 is toggled.
pub struct ObjectFlags {
    pub flags: u32,
}
/// 0059fbf0: through the getter seam (None = null object), clear flag
/// bit 0 when enabling, set it when disabling.
pub fn toggle_object_flag(object: Option<&mut ObjectFlags>, enable: bool) -> bool {
    let object = match object {
        Some(o) => o,
        None => return false,
    };
    if !enable {
        object.flags |= 1;
    } else {
        object.flags &= !1;
    }
    true
}

// ---------- 0059fc70 ----------
/// Geometry object: flag word plus an optional property byte (the
/// property object's byte at offset 0x1a, via the property seam).
pub struct GeometryFlag<'a> {
    pub flags: i32,
    pub property: Option<&'a mut u8>,
}
/// 0059fc70: the object itself is the slot-call seam result. Argument
/// 0xff only sets flag bit 0; any other value clears it and writes the
/// property byte when a property exists.
pub fn set_geometry_flag(object: Option<&mut GeometryFlag>, arg: u8) -> bool {
    let object = match object {
        Some(o) => o,
        None => return false,
    };
    if arg == 0xff {
        object.flags |= 1;
        return true;
    }
    object.flags &= !1;
    if let Some(byte) = object.property.as_deref_mut() {
        *byte = arg;
    }
    true
}

// ---------- 00587960 ----------
/// A kill-list: head-first queue of optional item ids plus the separate
/// count field the body tests.
pub struct KillList {
    pub items: VecDeque<Option<i32>>,
    pub count: i32,
}
impl KillList {
    pub fn new(items: Vec<Option<i32>>) -> Self {
        let count = items.len() as i32;
        KillList { items: items.into(), count }
    }
    fn drain(&mut self, list_name: &str, log: &mut Vec<String>) {
        while self.count != 0 {
            match self.items.front() {
                Some(&Some(id)) => {
                    log.push(format!("kill({})", id));
                    log.push(format!("pop{}", list_name));
                    self.items.pop_front();
                    self.count -= 1;
                }
                _ => break,
            }
        }
    }
}
/// The three kill-lists of the owner, in body order.
pub struct ListOwner {
    pub list88: KillList,
    pub listbc: KillList,
    pub listf0: KillList,
}
/// 00587960: optionally run the action, then drain list88 (flag c),
/// listbc (flag b) and listf0 (flag d), in that order.
pub fn clear_lists(owner: &mut ListOwner, a: bool, b: bool, c: bool, d: bool, log: &mut Vec<String>) {
    if a {
        log.push("action".to_string());
    }
    if c {
        owner.list88.drain("88", log);
    }
    if b {
        owner.listbc.drain("bc", log);
    }
    if d {
        owner.listf0.drain("f0", log);
    }
}

// ---------- 005885b0 ----------
/// Field-for-field result of the animation-data constructor. Fields the
/// body never assigns are zero-initialised in the draft (the canon
/// leaves them indeterminate; see MAPPING.md).
#[derive(Default)]
pub struct AnimDataDefaults {
    pub name: String,
    pub keyframes: [(i32, u32); 12],
    pub default_offset: [f32; 3],
    pub unkc: u32,
    pub unk130: f32, pub unk134: f32, pub unk138: f32, pub unk13c: f32,
    pub unk140: f32, pub unk144: f32, pub unk148: u32, pub unk14c: bool,
    pub unk150: f32, pub unk154: f32, pub unk158: f32, pub unk15c: f32,
    pub unk160: f32, pub unk164: f32, pub unk168: f32, pub unk16c: f32,
    pub unk170: f32, pub unk174: u32, pub unk178: f32, pub unk17c: f32,
    pub unk188: bool, pub unk189: bool, pub unk18a: bool, pub unk18b: bool,
    pub unk18c: bool, pub unk18d: bool, pub unk18e: bool, pub unk18f: bool,
    pub unk190: bool, pub unk191: bool, pub unk194: f32,
    pub unk1a0: u32, pub unk1a4: u32,
}
/// 005885b0: constructor — keyframe (type, channels) pairs in member
/// order, the default offset from the global-point seam (assigned
/// twice in the body), and the scalar defaults in body order. `name`
/// is the global fixed-string seam.
pub fn anim_data_defaults(name: &str, default_offset: [f32; 3]) -> AnimDataDefaults {
    let mut d = AnimDataDefaults {
        name: name.to_string(),
        keyframes: [(1, 15), (1, 15), (2, 17), (0, 16), (3, 1), (1, 15),
                    (2, 17), (2, 17), (0, 16), (0, 16), (3, 1), (3, 1)],
        ..Default::default()
    };
    d.unk1a0 = 0;
    d.unk1a4 = 0;
    d.unkc = 0;
    d.default_offset = default_offset;
    d.unk194 = 0.0;
    d.unk178 = 0.0;
    d.unk17c = 0.0;
    d.unk18b = false;
    d.unk140 = 0.0;
    d.unk188 = false;
    d.unk144 = 0.0;
    d.unk18c = false;
    d.unk138 = 0.0;
    d.unk18e = false;
    d.unk13c = 0.0;
    d.unk191 = false;
    d.unk130 = 0.0;
    d.unk174 = 0;
    d.unk134 = 0.0;
    d.unk148 = 0;
    d.unk150 = 0.0;
    d.unk14c = true;
    d.unk154 = 0.0;
    d.unk189 = true;
    d.unk158 = 0.0;
    d.unk18d = false;
    d.unk15c = 0.0;
    d.unk160 = 0.0;
    d.unk164 = 0.0;
    d.unk168 = 0.0;
    d.unk16c = 0.0;
    d.unk170 = 0.0;
    d.default_offset = default_offset;
    d.unk18f = false;
    d.unk190 = false;
    d
}

// ---------- 0059b390 ----------
/// Result of the tree render-resources constructor.
pub struct TreeResources {
    pub has_owner: bool,
    pub timer: f32,
    pub unk18: bool,
    pub unk19: bool,
    pub unk1a: bool,
    pub feature: u8,
    pub material_revision: u32,
    pub alpha_flags: u16,
    pub alpha_threshold: u8,
    pub flags_value: u32,
    pub global_float: f32,
    pub map_params: (u32, u32, u32),
}
/// 0059b390: constructor — material with white colour (revision bumped
/// by the colour setter), alpha property flag arithmetic in body order
/// (0xec | 0x200, then (f & 0xf3ff) | 0x1000, threshold 0x54, then
/// f & 0xfffe), flags object (3), three global calls, the global float
/// converted from the global int seam, and the instance map (2, 0x25,
/// 0xc). `feature_byte` and `global_int` are the global seams.
pub fn tree_resources(feature_byte: u8, global_int: u32, log: &mut Vec<String>) -> TreeResources {
    log.push("create_material".to_string());
    log.push("set_color(1,1,1)".to_string());
    let material_revision = 1; // colour setter increments the revision
    log.push("create_alpha".to_string());
    let mut alpha_flags: u16 = 0xec;
    alpha_flags |= 0x200;
    alpha_flags = (alpha_flags & 0xf3ff) | 0x1000;
    let alpha_threshold = 0x54u8;
    alpha_flags &= 0xfffe;
    log.push("create_flags(3)".to_string());
    log.push("call_a(4)".to_string());
    log.push("call_b(1)".to_string());
    log.push("call_c(1)".to_string());
    let global_float = global_int as f32;
    log.push("set_global_float".to_string());
    log.push("create_map(2,37,12)".to_string());
    TreeResources {
        has_owner: false,
        timer: 0.0,
        unk18: true,
        unk19: true,
        unk1a: false,
        feature: feature_byte,
        material_revision,
        alpha_flags,
        alpha_threshold,
        flags_value: 3,
        global_float,
        map_params: (2, 0x25, 0xc),
    }
}

// ---------- 0059ffc0 ----------
/// Currently attached program-object id (the smart-pointer member).
#[derive(Default)]
pub struct AttachState {
    pub current: Option<i32>,
}
/// 0059ffc0: attach a new program object: release the old one through
/// the program, attach the new one with flag 1, then assign the
/// pointer. `has_program` is the program-getter seam result.
pub fn attach_program(state: &mut AttachState, arg: Option<i32>, has_program: bool, log: &mut Vec<String>) {
    let arg = match arg {
        Some(a) => a,
        None => return,
    };
    if !has_program {
        return;
    }
    if let Some(old) = state.current {
        log.push(format!("release_old({})", old));
    }
    log.push(format!("attach({},1)", arg));
    state.current = Some(arg);
    log.push(format!("assign({})", arg));
}

// ---------- 005999e0 ----------
/// 005999e0: draw the object, bracketed by factory activate/deactivate
/// when the factory has no active object. `context` is the owner
/// context (None selects the global default context seam, logged as
/// `default`); `factory_active` is the factory's active-object seam.
pub fn render_with_context(context: Option<i32>, factory_active: Option<i32>, log: &mut Vec<String>) {
    let had_active = factory_active.is_some();
    if !had_active {
        match context {
            Some(c) => log.push(format!("activate({},0)", c)),
            None => log.push("activate(default,0)".to_string()),
        }
    }
    log.push("draw".to_string());
    if !had_active {
        log.push("deactivate".to_string());
    }
}

// ---------- 00593f80 ----------
/// Lazily created string holder.
#[derive(Default)]
pub struct LazyString {
    pub text: Option<String>,
}
/// Thread-local tag cell (canon initial value 59).
pub struct TlsTag {
    pub tag: u32,
}
/// 00593f80: when the string is missing and the text is non-null,
/// create it under a scoped tag change to 57 (restored on exit).
/// Always returns true.
pub fn lazy_init_string(state: &mut LazyString, text: Option<&str>, tls: &mut TlsTag, log: &mut Vec<String>) -> bool {
    if state.text.is_none() {
        if let Some(text) = text {
            let previous = tls.tag;
            tls.tag = 57;
            log.push("tls_set(57)".to_string());
            log.push("create_string".to_string());
            state.text = Some(text.to_string());
            log.push(format!("set_text({},0)", text));
            tls.tag = previous;
            log.push(format!("tls_restore({})", previous));
        }
    }
    true
}

// ---------- 00598f90 ----------
/// Morph file seam: first entry name and its vertices.
pub struct MorphFile {
    pub first_name: String,
    pub vertices: Vec<[f32; 3]>,
}
/// 00598f90: hair morph-data constructor — only for a first entry named
/// "HairMorph" (case-insensitive); the differential then holds one
/// point per vertex, copied component-wise (x, y, z each read from the
/// same vertex, as in the body). None means no differential was made.
/// (A file with no entries at all dereferences entry 0 in the canon —
/// undefined behaviour, out of scope; the seam always carries a first
/// entry.)
pub fn hair_morph_init(input: Option<&MorphFile>) -> Option<Vec<[f32; 3]>> {
    let input = input?;
    if !"HairMorph".eq_ignore_ascii_case(&input.first_name) {
        return None;
    }
    let mut points = Vec::with_capacity(input.vertices.len());
    for v in &input.vertices {
        points.push([v[0], v[1], v[2]]);
    }
    Some(points)
}

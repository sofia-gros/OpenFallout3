//! WB3 core bundle, part A: particle rotation modifiers, collision-object
//! motion-type changes, old-format rigid body conversion, geometry data
//! array replacement, and actor / ragdoll controller helpers.
//!
//! Every function follows the original computation trace: condition order,
//! iteration order, assignment order, side effects and constants. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters.

/// Link step for a rotation modifier: after the base link, streams older
/// than the version gate refill every rotation speed slot with the
/// modifier's own initial speed value.
pub fn rotation_modifier_link_object(
    link_base: &mut dyn FnMut(),
    stream_version: u32,
    speeds: Option<&mut [f32]>,
    speed_count: u16,
    initial_speed: f32,
) {
    link_base();
    if stream_version < 0x1400_0002 {
        if let Some(speeds) = speeds {
            for us in 0..speed_count {
                speeds[us as usize] = initial_speed;
            }
        }
    }
}

/// Field set compared by the rotation modifier equality test.
#[derive(Clone, Copy, PartialEq)]
pub struct RotationModifierFields {
    pub initial_speed: f32,
    pub initial_speed_variation: f32,
    pub random_speed_sign: bool,
    pub initial_angle: f32,
    pub initial_angle_variation: f32,
    pub use_random_axis: bool,
    pub axis: [f32; 3],
}

/// Rotation modifier equality: base-class equality, then each field in
/// order, with the axis comparison negated at the end of the chain.
pub fn rotation_modifier_is_equal(
    base_equal: bool,
    dest: &RotationModifierFields,
    this: &RotationModifierFields,
    axis_equal: &mut dyn FnMut(&[f32; 3], &[f32; 3]) -> bool,
) -> bool {
    base_equal
        && dest.initial_speed == this.initial_speed
        && dest.initial_speed_variation == this.initial_speed_variation
        && dest.random_speed_sign == this.random_speed_sign
        && dest.initial_angle == this.initial_angle
        && dest.initial_angle_variation == this.initial_angle_variation
        && dest.use_random_axis == this.use_random_axis
        && !axis_equal(&dest.axis, &this.axis)
}

/// Field set loaded by the field modifier binary load.
#[derive(Clone, Copy, Default)]
pub struct FieldModifierFields {
    pub influence: f32,
    pub attenuation: f32,
    pub distance_limit: f32,
    pub max_distance_squared: f32,
    pub field_flag: bool,
    pub enable_max_distance: bool,
}

/// Field modifier load: base modifier first, then the influence; the four
/// extra values and the world-aligned flag only exist at or above the
/// version gate; the max-distance flag and the light vector load always run.
pub fn field_modifier_load(
    load_base_modifier: &mut dyn FnMut(),
    file_version: u32,
    read_float: &mut dyn FnMut() -> f32,
    read_byte: &mut dyn FnMut() -> u8,
    fields: &mut FieldModifierFields,
    load_light_vector: &mut dyn FnMut(),
) {
    load_base_modifier();
    fields.influence = read_float();
    if file_version >= 0x1400_0002 {
        fields.attenuation = read_float();
        fields.distance_limit = read_float();
        fields.max_distance_squared = read_float();
        let world_aligned = read_byte();
        fields.field_flag = world_aligned != 0;
    }
    let use_max_distance = read_byte();
    fields.enable_max_distance = use_max_distance != 0;
    load_light_vector();
}

/// Per-particle rotation angle advance: angle += elapsed * speed; an angle
/// past ten revolutions resets to zero, otherwise whole revolutions are
/// subtracted one at a time. The maximum uses the global pi constant,
/// passed in here.
pub fn update_rotation_angles(
    time: f32,
    angles: Option<&mut [f32]>,
    speeds: &[f32],
    z_values: &[f32],
    vertex_count: u16,
    pi: f32,
    radians_per_revolution: f32,
) {
    if let Some(angles) = angles {
        let max_angle = 10.0f32 * pi;
        for us in 0..vertex_count {
            let i = us as usize;
            let elapsed = time - z_values[i];
            let difference = angles[i] + elapsed * speeds[i];
            angles[i] = difference;
            if difference > max_angle {
                angles[i] = 0.0;
            } else {
                while angles[i] > radians_per_revolution {
                    angles[i] -= radians_per_revolution;
                }
            }
        }
    }
}

/// Modifier state read by the per-particle rotation initializer.
#[derive(Clone, Copy)]
pub struct RotationModifierState {
    pub use_random_axis: bool,
    pub rotation_axis: [f32; 3],
    pub initial_angle: f32,
    pub initial_angle_variation: f32,
    pub initial_speed: f32,
    pub initial_speed_variation: f32,
    pub random_speed_sign: bool,
}

/// Initialize one new particle's rotation axis, angle and speed. The random
/// axis is built from a random z angle and a random rotation about it; the
/// two-pi range constant arrives as a parameter.
#[allow(clippy::too_many_arguments)]
pub fn update_particle_rotation(
    state: &RotationModifierState,
    axes: Option<&mut [[f32; 3]]>,
    angles: Option<&mut [f32]>,
    speeds: &mut [f32],
    index: u16,
    two_pi: f32,
    unit_random: &mut dyn FnMut() -> f32,
    symmetric_random: &mut dyn FnMut() -> f32,
    fast_cos: &mut dyn FnMut(f32) -> f32,
    fast_sin_cos: &mut dyn FnMut(f32) -> (f32, f32),
) {
    let i = index as usize;
    if let Some(axes) = axes {
        if state.use_random_axis {
            let z_angle = unit_random() * 3.1415927f32;
            let cos_z = fast_cos(z_angle);
            let r = (1.0f32 - cos_z * cos_z).sqrt();
            let angle_difference = unit_random() * two_pi;
            let (cos, sin) = fast_sin_cos(angle_difference);
            axes[i] = [r * sin, r * cos, cos_z];
        } else {
            axes[i] = state.rotation_axis;
        }
    }
    if let Some(angles) = angles {
        angles[i] =
            state.initial_angle + state.initial_angle_variation * symmetric_random();
        let mut speed =
            state.initial_speed + state.initial_speed_variation * symmetric_random();
        if state.random_speed_sign && !(unit_random() > 0.5f32) {
            speed = -speed;
        }
        speeds[i] = speed;
    }
}

/// One rigid body as seen by the motion-type change: whether the physics
/// object exists, its current motion type byte, and the wrapper flags.
#[derive(Clone, Copy, Default)]
pub struct MotionTypeBody {
    pub hk_present: bool,
    pub hk_motion_type: u8,
    pub flags: u32,
}

/// Collision object motion-type change. The body comes from the passed
/// object when it resolves to a rigid body, otherwise from the wrapper's
/// own body; a missing physics object reads as motion type 7. Fixed-motion
/// rules, the global lock, and the queued world update follow the original
/// order exactly.
#[allow(clippy::too_many_arguments)]
pub fn collision_object_set_motion_type(
    obj_body: Option<usize>,
    own_body: Option<usize>,
    bodies: &mut [MotionTypeBody],
    motion_type: i32,
    update: bool,
    is_fixed_motion: &mut dyn FnMut(u8) -> bool,
    lock: &mut dyn FnMut(),
    unlock_count: &mut dyn FnMut() -> i32,
    release_owner: &mut dyn FnMut(),
    set_motion: &mut dyn FnMut(usize, i32) -> bool,
    get_type: &mut dyn FnMut(usize) -> i32,
    is_motion_type_queued: &mut dyn FnMut(i32) -> bool,
    refresh: &mut dyn FnMut(usize),
    world_update: &mut dyn FnMut(usize),
) {
    let rb = match obj_body {
        Some(id) => Some(id),
        None => own_body,
    };
    let rb = match rb {
        Some(id) => id,
        None => return,
    };
    let current = if bodies[rb].hk_present {
        bodies[rb].hk_motion_type
    } else {
        7
    };
    if current as i32 == motion_type {
        return;
    }
    if motion_type == 1 && is_fixed_motion(current) {
        return;
    }
    lock();
    let ok = set_motion(rb, motion_type);
    if unlock_count() == 0 {
        release_owner();
    }
    if !ok {
        return;
    }
    let after = if bodies[rb].hk_present {
        bodies[rb].hk_motion_type
    } else {
        7
    };
    if is_fixed_motion(after) {
        bodies[rb].flags |= 8;
    } else {
        bodies[rb].flags &= !8;
    }
    if update {
        let t = get_type(rb);
        if is_motion_type_queued(t) && bodies[rb].hk_present {
            refresh(rb);
            world_update(rb);
            refresh(rb);
        }
    }
}

/// Destination record filled by the old-format conversion.
#[derive(Clone, Copy, Default)]
pub struct OldFormatDestination {
    pub converted_start: u32,
    pub converted_end: u32,
    pub start: u32,
    pub end: u32,
    pub flag08: u8,
}

/// Old-format rigid body conversion: with fewer than six sub-records the
/// body is rebuilt through a scratch record, the destination adopts the
/// converted range, and a log line naming the source file is emitted; the
/// empty name falls back to "Please". Otherwise the new-format reader runs.
/// Returns the code produced before the branch, as the original does.
#[allow(clippy::too_many_arguments)]
pub fn rigid_body_convert_old_format(
    get_result_code: &mut dyn FnMut() -> i32,
    get_destination: &mut dyn FnMut() -> Option<usize>,
    destinations: &mut [OldFormatDestination],
    arg_count: u32,
    alloc_pre: &mut dyn FnMut(&mut [u8; 192]) -> i32,
    total: &mut i32,
    convert: &mut dyn FnMut(&[u8; 192], &mut OldFormatDestination),
    file: &str,
    name: &str,
    log_tag: u32,
    log: &mut dyn FnMut(i32, u32, &str, u32, u32),
    read_new_format: &mut dyn FnMut(),
) -> i32 {
    let r = get_result_code();
    let destination = get_destination();
    if arg_count < 6 {
        let mut pre = [0u8; 192];
        let done = alloc_pre(&mut pre);
        *total += done;
        if let Some(d) = destination {
            let dest = &mut destinations[d];
            convert(&pre, dest);
            dest.start = dest.converted_start;
            dest.end = dest.converted_end;
            dest.flag08 = 1;
        }
        let name = if name.is_empty() { "Please" } else { name };
        let message = format!(
            "File {} contains an old bhkRigidBody! {} re-export\n",
            file, name
        );
        log(1, 0x234f_2250, &message, log_tag, 0x22a);
    } else {
        read_new_format();
    }
    r
}

/// Geometry data array slots replaced by the set-arrays call. Slots are
/// opaque handles; zero means absent.
#[derive(Clone, Copy, Default)]
pub struct GeomDataArrays {
    pub vertices: usize,
    pub normals: usize,
    pub colors: usize,
    pub textures: usize,
    pub vertex_count: u16,
    pub triangle_points: u16,
}

/// Replace the geometry arrays: each replaced array is released through the
/// shared object (reference count) or the memory manager (deallocate),
/// depending on sharing; the bound is recomputed from the new vertices when
/// an active quantity exists; the triangle-points word keeps its high bits.
#[allow(clippy::too_many_arguments)]
pub fn geom_data_set_arrays(
    data: &mut GeomDataArrays,
    shared: bool,
    new_vertices: usize,
    new_normals: usize,
    new_colors: usize,
    new_textures: usize,
    vertex_count: u16,
    num_texture_sets: u16,
    nbt_method: u16,
    dec_ref_count: &mut dyn FnMut(),
    deallocate: &mut dyn FnMut(usize),
    active_vertex_quantity: &mut dyn FnMut() -> u16,
    compute_bound_from_points: &mut dyn FnMut(u16, usize),
) {
    if shared {
        if new_vertices != data.vertices {
            dec_ref_count();
        }
        if new_normals != data.normals {
            dec_ref_count();
        }
        if new_colors != data.colors {
            dec_ref_count();
        }
        if new_textures != data.textures {
            dec_ref_count();
        }
    } else {
        if new_vertices != data.vertices {
            deallocate(data.vertices);
        }
        if new_normals != data.normals {
            deallocate(data.normals);
        }
        if new_colors != data.colors {
            deallocate(data.colors);
        }
        if new_textures != data.textures {
            deallocate(data.textures);
        }
    }
    data.vertex_count = vertex_count;
    data.vertices = new_vertices;
    data.normals = new_normals;
    let active = active_vertex_quantity();
    if active != 0 && data.vertices != 0 {
        compute_bound_from_points(active, data.vertices);
    }
    data.colors = new_colors;
    data.textures = new_textures;
    data.triangle_points = (data.triangle_points & 0xffe) | (num_texture_sets & 1) | nbt_method;
}

/// Quaternion/translation/scale transform produced by the conversion.
#[derive(Clone, Copy, Default)]
pub struct QsTransform {
    pub rotation: [f32; 4],
    pub translation: [f32; 4],
    pub scale: [f32; 4],
}

/// Convert an orientation/translation/scale transform: the quaternion is
/// taken from the orientation, stored in (y, z, w, x) lane order and
/// normalized; the translation is scaled by the global unit factor (passed
/// in) with its fourth lane coming from an unwritten scratch slot (passed
/// in); the scale broadcasts to all four lanes.
pub fn qs_transform_convert(
    orientation: &[f32; 9],
    translate: [f32; 3],
    scale_value: f32,
    unit_factor: f32,
    temp_w: f32,
    quat_from_orientation: &mut dyn FnMut(&[f32; 9]) -> [f32; 4],
    normalize_quat: &mut dyn FnMut(&mut [f32; 4]),
    out: &mut QsTransform,
) {
    let q = quat_from_orientation(orientation);
    out.rotation = [q[1], q[2], q[3], q[0]];
    normalize_quat(&mut out.rotation);
    out.translation = [
        translate[0] * unit_factor,
        translate[1] * unit_factor,
        translate[2] * unit_factor,
        temp_w,
    ];
    out.scale = [scale_value, scale_value, scale_value, scale_value];
}

/// Ragdoll controller flag and pose storage.
#[derive(Clone, Copy, Default)]
pub struct RagControllerFlags {
    pub control: u8,
    pub active: u8,
    pub state: u8,
    pub pose_a: [f32; 4],
    pub pose_b: [f32; 4],
    pub dirty_a: u8,
    pub dirty_b: u8,
}

/// Set the ragdoll controller enabled state: the stored state derives from
/// the control/active flags unless control is set, in which case the old
/// state is kept; disabling zeroes both poses (pose B's w lane is written
/// before its xyz lanes) and marks both dirty.
pub fn rag_controller_set_enabled(c: &mut RagControllerFlags, enabled: u8) {
    let state: i32 = if c.control == 0 {
        if c.active != 0 && enabled != 0 {
            1
        } else {
            0
        }
    } else {
        c.state as i32
    };
    c.state = state as u8;
    if enabled == 0 {
        c.pose_a[0] = 0.0;
        c.pose_a[1] = 0.0;
        c.pose_a[2] = 0.0;
        c.pose_a[3] = 1.0;
        c.pose_b[3] = 1.0;
        c.pose_b[0] = 0.0;
        c.pose_b[1] = 0.0;
        c.pose_b[2] = 0.0;
        c.dirty_b = 1;
        c.dirty_a = 1;
    }
}

/// One scene object for the recursive bone append.
#[derive(Clone)]
pub struct BoneObject {
    pub name: String,
    pub parent: i32,
    pub local_rot: [f32; 4],
    pub local_trans: [f32; 3],
    pub children: Vec<i32>,
    pub is_node: bool,
}

/// One appended bone array entry.
#[derive(Clone, Copy)]
pub struct BoneArrayEntry {
    pub obj: i32,
    pub rot: [f32; 4],
    pub trans: [f32; 3],
}

/// Recursively append bones: the lookup key uses the object itself, except
/// the non-accumulating root bone, which keys through its parent. A found
/// bone is appended with its current local transform, then receives the key
/// object's local rotation and translation. Children are visited in order,
/// skipping absent ones.
pub fn bone_append_recursive(
    objects: &mut [BoneObject],
    obj: i32,
    find_bone: &mut dyn FnMut(i32) -> i32,
    entries: &mut Vec<BoneArrayEntry>,
    construct_element_array: &mut dyn FnMut(usize),
) {
    let key_obj = if objects[obj as usize].name == "Bip01 NonAccum" {
        objects[obj as usize].parent
    } else {
        obj
    };
    let bone = find_bone(key_obj);
    if bone >= 0 {
        let b = bone as usize;
        let entry = BoneArrayEntry {
            obj: bone,
            rot: objects[b].local_rot,
            trans: objects[b].local_trans,
        };
        let idx = entries.len();
        entries.push(BoneArrayEntry {
            obj: 0,
            rot: [0.0; 4],
            trans: [0.0; 3],
        });
        construct_element_array(idx);
        entries[idx] = entry;
        let src_rot = objects[key_obj as usize].local_rot;
        let src_trans = objects[key_obj as usize].local_trans;
        objects[b].local_rot = src_rot;
        objects[b].local_trans = src_trans;
    }
    if objects[obj as usize].is_node {
        let children = objects[obj as usize].children.clone();
        for child in children {
            if child >= 0 {
                bone_append_recursive(objects, child, find_bone, entries, construct_element_array);
            }
        }
    }
}

/// Ragdoll controller reset state, field by field.
#[derive(Clone, Copy, Default)]
pub struct RagdollCtlState {
    pub active: bool,
    pub unk41: bool,
    pub unk43: bool,
    pub unk222: bool,
    pub unk223: bool,
    pub unk21e: bool,
    pub unkb3: bool,
    pub vec120: [f32; 4],
    pub vec170: [f32; 4],
    pub unk180: bool,
    pub unk130: bool,
    pub unk28d: bool,
    pub unkb2: bool,
    pub unk1b8: f32,
    pub unk1e8: f32,
    pub unk1ec: bool,
    pub unk1bc: bool,
    pub unk221: bool,
    pub unk290: f32,
    pub unk228: i32,
    pub unk28f: bool,
    pub unk294: i32,
}

/// Ragdoll controller reset: only while active. The old unk222 value arms
/// unk223; both pose vectors reset to (0, 0, 0, 1); every bone motion flag
/// clears; the trailing zero-trip loop of the original is kept as written.
/// `motions` holds one entry per bone that has a motion object.
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_ctl_reset(
    s: &mut RagdollCtlState,
    b: bool,
    detach_pendulums: &mut dyn FnMut(bool),
    motions: &mut [Option<bool>],
    has_skeleton: bool,
    reattach: &mut dyn FnMut(),
) {
    if s.active {
        let old = s.unk222;
        s.unk41 = false;
        s.unk43 = false;
        s.unk222 = false;
        if old {
            s.unk223 = true;
        }
        s.unk21e = false;
        s.unkb3 = false;
        s.vec120 = [0.0, 0.0, 0.0, 1.0];
        s.vec170 = [0.0, 0.0, 0.0, 1.0];
        s.unk180 = true;
        s.unk130 = true;
        if s.unk28d {
            detach_pendulums(false);
        }
        if has_skeleton {
            for m in motions.iter_mut() {
                if let Some(flag) = m {
                    *flag = false;
                }
            }
        }
        s.unkb2 = false;
        s.unk1b8 = 0.0;
        s.unk1e8 = 0.0;
        s.unk1ec = false;
        s.unk1bc = false;
        s.unk221 = false;
        s.unk290 = 1.0;
        s.unk228 = 0;
        s.unk28f = false;
        s.unk294 = 0;
        if b {
            reattach();
        }
        for _j in 0..0 {
            // The original loop's bound is the constant zero; it never runs.
        }
    }
}

/// Node flag setup: computes the recursive-flag byte from the converted
/// node's flag word, reads the nested motion type (default 7), applies the
/// creature-wide flag pass when the type is not 6, and finally runs the
/// bone append plus a zero-time update when both inputs are present.
/// Returns the two output values.
#[allow(clippy::too_many_arguments)]
pub fn node_flag_setup(
    converted_present: bool,
    node_flags: u16,
    flag6: &mut dyn FnMut(u16) -> bool,
    set_flag_recursive: &mut dyn FnMut(),
    nested_present: bool,
    nested_motion_type: u8,
    set_node_flags_recursive: &mut dyn FnMut(),
    has_node_and_param2: bool,
    bone_append: &mut dyn FnMut(),
    update: &mut dyn FnMut([bool; 5], f32),
) -> (i8, u32) {
    let flag: i8 = if !converted_present || (node_flags & 0x20) == 0 || flag6(node_flags) {
        0
    } else {
        1
    };
    if flag != 0 {
        set_flag_recursive();
    }
    let val: u32 = if nested_present {
        nested_motion_type as u32
    } else {
        7
    };
    if val != 6 {
        set_node_flags_recursive();
    }
    if has_node_and_param2 {
        bone_append();
        update([false; 5], 0.0);
    }
    (flag, val)
}

/// Actor collision chain: when the object, its first child and its first
/// grandchild all resolve as nodes with children, the grandchild's target
/// is cast and the resulting shape is switched to mode 6 with both value
/// setters applied. The trailing collision effect call always runs.
pub fn actor_collision_chain(
    chain_resolves: bool,
    cast_inner: Option<usize>,
    set_mode: &mut dyn FnMut(usize, i32),
    set_value_a: &mut dyn FnMut(usize),
    set_value_b: &mut dyn FnMut(usize),
    apply_effect: &mut dyn FnMut(),
) {
    if chain_resolves {
        if let Some(s) = cast_inner {
            set_mode(s, 6);
            set_value_a(s);
            set_value_b(s);
        }
    }
    apply_effect();
}

fn add4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn mul4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn shuffle4(v: &[f32; 4], imm: u8) -> [f32; 4] {
    [
        v[(imm & 3) as usize],
        v[((imm >> 2) & 3) as usize],
        v[((imm >> 4) & 3) as usize],
        v[((imm >> 6) & 3) as usize],
    ]
}

fn rcp4(v: &[f32; 4]) -> [f32; 4] {
    [1.0 / v[0], 1.0 / v[1], 1.0 / v[2], 1.0 / v[3]]
}

/// Inverse position vector: subtracts the translation, applies the
/// quaternion inverse rotation built from cross/dot terms plus the global
/// rotation offset (passed in), doubles the result, then scales by the
/// reciprocal of the scale vector refined with one Newton step. The
/// original's initial reciprocal is the hardware approximation; the
/// refinement arithmetic is reproduced exactly.
pub fn inverse_position_vector(
    t: &[[f32; 4]; 3],
    p: &[f32; 4],
    rotation_offset: [f32; 4],
) -> [f32; 4] {
    let d = sub4(p, &t[0]);
    let q = t[1];
    let w4 = shuffle4(&q, 0xff);
    let qd = mul4(&q, &d);
    let dot0 = qd[2] + (qd[1] + qd[0]);
    let c1 = mul4(&shuffle4(&q, 0xc9), &shuffle4(&d, 0xd2));
    let c2 = mul4(&shuffle4(&q, 0xd2), &shuffle4(&d, 0xc9));
    let cr = sub4(&c2, &c1);
    let mut r = mul4(&add4(&mul4(&w4, &w4), &rotation_offset), &d);
    r = add4(&r, &mul4(&[dot0; 4], &q));
    r = add4(&mul4(&cr, &w4), &r);
    let v = add4(&r, &r);
    let s = t[2];
    let rc = rcp4(&s);
    let e = mul4(&mul4(&rc, &s), &rc);
    mul4(&sub4(&add4(&rc, &rc), &e), &v)
}

/// Ragdoll animation controller state bytes.
#[derive(Clone, Copy, Default)]
pub struct RagdollAnimController {
    pub b41: u8,
    pub b42: u8,
    pub b43: u8,
    pub b222: u8,
    pub b223: u8,
    pub b220: u8,
    pub b21d: u8,
    pub b21e: u8,
    pub b28e: u8,
    pub has_partner: bool,
}

/// Ragdoll animation controller per-frame update: steps the partner when
/// idle, shuffles the state bytes in the original order, and — when the
/// saved flag byte is set and b28e is clear — walks the entry list applying
/// the body call to each entry that has a target. The original returns the
/// second "now" value on its early path; the fall-through path leaves the
/// same value in place here.
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_anim_controller_update(
    c: &mut RagdollAnimController,
    partner_step: &mut dyn FnMut(),
    chain_present: bool,
    entries: &[bool],
    entry_count: i32,
    apply_to_entry: &mut dyn FnMut(usize),
) -> i32 {
    if c.b41 == 0 && c.has_partner {
        partner_step();
    }
    let old = c.b222;
    let flag = c.b42;
    let now = (c.b220 != 0) as i32;
    c.b41 = flag;
    c.b43 = 0;
    c.b222 = now as u8;
    if old != 0 && now as u8 == 0 {
        c.b223 = 1;
    }
    let now2 = (c.b21d != 0) as i32;
    c.b21e = now2 as u8;
    if c.b28e != 0 || flag == 0 {
        return now2;
    }
    if chain_present {
        for i in 0..entry_count {
            if entries[i as usize] {
                apply_to_entry(i as usize);
            }
        }
    }
    now2
}

/// Owned parts released by the actor destructor sequence.
#[derive(Default)]
pub struct ActorOwnedParts {
    pub ref_list: Vec<usize>,
    pub part_4c: Option<usize>,
    pub part_48: Option<usize>,
    pub part_54: Option<usize>,
    pub part_88: Option<usize>,
    pub part_248: Option<usize>,
}

/// Actor destructor sequence: release every listed reference, clear and
/// free the 0x48 part, release the 0x48-offset reference, destroy and free
/// both 0x38 parts, run the string-table checks (releasing each string
/// whose handle word reads exactly 2), then destroy and free the 0x30
/// array part.
#[allow(clippy::too_many_arguments)]
pub fn actor_destructor_sequence(
    parts: &mut ActorOwnedParts,
    remove_reference: &mut dyn FnMut(usize),
    clear_arrays: &mut dyn FnMut(usize),
    destroy_part: &mut dyn FnMut(usize),
    free_object: &mut dyn FnMut(usize, usize),
    check_string_a: &mut dyn FnMut(),
    string_a_word: &mut dyn FnMut() -> Option<i32>,
    release_string_a: &mut dyn FnMut(),
    string_b_word: &mut dyn FnMut() -> Option<i32>,
    release_string_b: &mut dyn FnMut(),
) {
    let n = parts.ref_list.len();
    for i in 0..n {
        let id = parts.ref_list[i];
        remove_reference(id);
    }
    parts.ref_list.clear();
    if let Some(p) = parts.part_4c {
        clear_arrays(p);
        free_object(p, 0x48);
    }
    if let Some(p) = parts.part_48 {
        remove_reference(p);
    }
    if let Some(p) = parts.part_54 {
        destroy_part(p);
        free_object(p, 0x38);
    }
    if let Some(p) = parts.part_88 {
        destroy_part(p);
        free_object(p, 0x38);
    }
    check_string_a();
    if string_a_word() == Some(2) {
        release_string_a();
    }
    if string_b_word() == Some(2) {
        release_string_b();
    }
    if let Some(p) = parts.part_248 {
        destroy_part(p);
        free_object(p, 0x30);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_angles_wrap_and_reset() {
        let mut angles = [3.0f32, 100.0];
        let speeds = [1.0f32, 0.0];
        let z = [0.0f32, 0.0];
        update_rotation_angles(
            1.0,
            Some(&mut angles),
            &speeds,
            &z,
            2,
            std::f32::consts::PI,
            std::f32::consts::TAU,
        );
        assert!((angles[0] - 4.0).abs() < 1e-6);
        assert_eq!(angles[1], 0.0);
    }

    #[test]
    fn rag_controller_disable_zeroes_poses() {
        let mut c = RagControllerFlags {
            control: 0,
            active: 1,
            state: 0,
            pose_a: [1.0, 2.0, 3.0, 4.0],
            pose_b: [5.0, 6.0, 7.0, 8.0],
            dirty_a: 0,
            dirty_b: 0,
        };
        rag_controller_set_enabled(&mut c, 0);
        assert_eq!(c.state, 0);
        assert_eq!(c.pose_a, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(c.pose_b, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(c.dirty_a, 1);
        assert_eq!(c.dirty_b, 1);
    }

    #[test]
    fn geom_data_triangle_points_mask() {
        let mut d = GeomDataArrays {
            triangle_points: 0xffff,
            ..Default::default()
        };
        geom_data_set_arrays(
            &mut d,
            false,
            0,
            0,
            0,
            0,
            0,
            3,
            0x10,
            &mut || {},
            &mut |_| {},
            &mut || 0,
            &mut |_, _| {},
        );
        assert_eq!(d.triangle_points, 0xffe | 1 | 0x10);
    }
}

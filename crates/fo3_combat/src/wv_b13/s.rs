//! Batch S drafts.
use crate::Log;

// 0x007c8790: reset node transform: call set-flag (0) virtual; node =
// get node; null returns. node scale = |1.0|. node again (second call):
// if present: node position = position (virtual); build the rotation
// matrix from angles (z, x, y); node rotation = it. If node id != 0 and
// the registry check (id) passes: unregister (id) — the id getter is
// called three times in canon. Call the global update (node).
pub fn reset_node_transform(
    has_node: bool,
    node_id: i32,
    registry_check: bool,
    position: [f32; 3],
    angles: [f32; 3],
    matrix_from: impl Fn(f32, f32, f32) -> [f32; 9],
    log: &mut Log,
) -> Option<([f32; 3], [f32; 9], f32)> {
    log.rec("set_flag(0)");
    log.rec("get_node()");
    if !has_node {
        return None;
    }
    let scale = 1.0f32.abs();
    log.rec("get_node()");
    let rot = matrix_from(angles[2], angles[0], angles[1]);
    log.rec("position_virtual()");
    if node_id != 0 && registry_check {
        log.rec("unregister(node_id)");
    }
    log.rec("global_update(node)");
    Some((position, rot, scale))
}

// 0x007c8890: launch impulse: if bit3 of flags or bit2 clear, return. If
// the registry does not contain field_c, return. node = get 3d; null
// returns. Attach helper (node, 0, 1, 1); node update (default data);
// attach helper (node, 1, 1, 1); p = (node field 0x6c, 0x78, 0x84);
// scale = sibling float; p.x *= scale; p.y *= scale (volatile read in
// canon); p.z *= scale; add velocity (node, p, 1); call virtual at
// 0x48 with 4.
pub fn launch_impulse(
    flags: u32,
    registry_contains: bool,
    has_node: bool,
    node_fields: [f32; 3],
    scale: f32,
    log: &mut Log,
) -> Option<[f32; 3]> {
    if (flags >> 3) & 1 == 1 || (flags >> 2) & 1 == 0 {
        return None;
    }
    if !registry_contains {
        return None;
    }
    log.rec("get_3d()");
    if !has_node {
        return None;
    }
    log.rec("attach_helper(node,0,1,1)");
    log.rec("node_update(default)");
    log.rec("attach_helper(node,1,1,1)");
    let p = [node_fields[0] * scale, node_fields[1] * scale, node_fields[2] * scale];
    log.rec("add_velocity(node,p,1)");
    log.rec("virtual_48(4)");
    Some(p)
}

// 0x007c89a0: move-and-measure: old = aim position (virtual); call the
// move sibling (value, &pos, 0xf); new = aim position; delta = new -
// old; store delta into the vector at 0xfc; accumulator += length of
// the stored vector (the length helper). Returns the new accumulator.
pub fn move_and_measure(
    aim_positions: [[f32; 3]; 2],
    value: f32,
    accumulator: &mut f32,
    log: &mut Log,
) -> [f32; 3] {
    log.rec("aim_position()");
    log.rec("move_sibling(value,&pos,0xf)");
    let _ = value;
    log.rec("aim_position()");
    let delta = [
        aim_positions[1][0] - aim_positions[0][0],
        aim_positions[1][1] - aim_positions[0][1],
        aim_positions[1][2] - aim_positions[0][2],
    ];
    *accumulator += (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
    delta
}

// 0x007c8be0: apply point impulse: ref null or ref kind != 1 returns.
// base = ref + ref's signed byte offset; null returns (always non-null
// in practice). node = base node; null or !active returns. body null
// returns. body type (at +0xd8) >= 6 returns. r = holder value; r =
// scale helper (r, node, 1); r == 0 returns. impulse = direction *
// shared double constant (per component, double math); point = position
// * constant; len = length of impulse; if len > 0: normalize impulse
// (3-component normalize scaling all 4 components by the inverse in
// canon — the w component here is 0). impulse *= r (all four). Call the
// body wake; apply point impulse (impulse, point).
pub fn apply_point_impulse(
    has_ref: bool,
    kind: u8,
    has_node: bool,
    node_active: bool,
    has_body: bool,
    body_type: i32,
    holder_value: f32,
    scaled_r: f32,
    direction: [f32; 3],
    position: [f32; 3],
    shared_const: f64,
    log: &mut Log,
) -> Option<([f32; 3], [f32; 3])> {
    if !has_ref || kind != 1 {
        return None;
    }
    if !has_node || !node_active || !has_body {
        return None;
    }
    if body_type >= 6 {
        return None;
    }
    let _ = holder_value;
    let r = scaled_r;
    if r == 0.0 {
        return None;
    }
    let mut imp = [
        (direction[0] as f64 * shared_const) as f32,
        (direction[1] as f64 * shared_const) as f32,
        (direction[2] as f64 * shared_const) as f32,
    ];
    let pt = [
        (position[0] as f64 * shared_const) as f32,
        (position[1] as f64 * shared_const) as f32,
        (position[2] as f64 * shared_const) as f32,
    ];
    let len = (imp[0] * imp[0] + imp[1] * imp[1] + imp[2] * imp[2]).sqrt();
    if len > 0.0 {
        // canon normalize3: inverse from length squared, 0 when zero
        let l2 = imp[0] * imp[0] + imp[1] * imp[1] + imp[2] * imp[2];
        let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
        imp = [imp[0] * inv, imp[1] * inv, imp[2] * inv];
    }
    imp = [imp[0] * r, imp[1] * r, imp[2] * r];
    log.rec("body_wake()");
    log.rec("apply_point_impulse(imp,pt)");
    Some((imp, pt))
}

// 0x007c8dc0: init voice check: form = base form; if form bit3 of
// flags60 clear, return. length = form length field == 0xffff ?
// strlen(form text) : field. Zero returns. owner = field at 0xf4;
// actor = (owner and owner virtual-100 check) ? owner : null. If owner
// null, return. If owner virtual (0) returns true, return. If owner
// virtual (next) returns true, return. If actor present and actor check
// true, return. Call the init sibling (owner, this).
pub fn init_voice_check(
    form_bit3: bool,
    length_field: u16,
    text_len: usize,
    has_owner: bool,
    owner_is_actor_type: bool,
    owner_check_a: bool,
    owner_check_b: bool,
    actor_check: bool,
    log: &mut Log,
) {
    if !form_bit3 {
        return;
    }
    let length = if length_field == 0xffff { text_len } else { length_field as usize };
    if length == 0 {
        return;
    }
    if !has_owner {
        return;
    }
    if owner_check_a || owner_check_b {
        return;
    }
    if owner_is_actor_type && actor_check {
        return;
    }
    log.rec("init_sibling(owner,this)");
}

// 0x007c91a0: attach holder: if the node virtual returns null, return.
// owner = base.owner70; if no owner or bit5 of flags (disabled), return.
// holder.set(owner.create(this, node again, 0)) — the node virtual is
// called a second time for the argument.
pub fn attach_holder(has_node: bool, has_owner: bool, flags: u32, log: &mut Log) {
    log.rec("node_virtual()");
    if !has_node {
        return;
    }
    if !has_owner || (flags >> 5) & 1 == 1 {
        return;
    }
    log.rec("owner_create(this,node,0)");
    log.rec("holder_set(created)");
}

// 0x007c93e0: projectile save: call the base save (buffer); then write
// in canon order: word c8 (4), float cc (4), float d4 (4), float d0 (4),
// float d8 (4), float dc (4), float e0 (4), float e4 (4), float e8 (4),
// ref f8, ref fc, ref 100, position (0xc), float 110 (4), byte 118 (1),
// float 124 (4), transform matrix (0x24 via the raw writer), transform
// translation (0xc), transform scale (4), float ec (4), float f0 (4),
// float f4 (4). cause ref = cause pointer ? cause.ref : 0xffffffff;
// write (4). has = word144 present (1 byte); if has: word144 save
// (buffer). count = 0; position marker = buffer position; walk the
// impact list from its head node: item = node item; if item: item save
// (buffer); count++. Backpatch count at the marker. Write byte 90 (1).
pub fn projectile_save(item_presence: &[bool], has_extra: bool, cause_ref: Option<u32>, log: &mut Log) -> u32 {
    log.rec("base_save(buf)");
    for tag in [
        "w_word_c8", "w_float_cc", "w_float_d4", "w_float_d0", "w_float_d8", "w_float_dc",
        "w_float_e0", "w_float_e4", "w_float_e8", "w_ref_f8", "w_ref_fc", "w_ref_100",
        "w_position", "w_float_110", "w_byte_118", "w_float_124", "w_transform_matrix",
        "w_transform_translation", "w_transform_scale", "w_float_ec", "w_float_f0", "w_float_f4",
    ] {
        log.rec(tag);
    }
    log.rec(if cause_ref.is_some() { "w_cause_ref(value)" } else { "w_cause_ref(-1)" });
    log.rec("w_has_extra(1)");
    if has_extra {
        log.rec("extra_save(buf)");
    }
    log.rec("mark_position()");
    let mut count = 0u32;
    for present in item_presence {
        if *present {
            log.rec("item_save(buf)");
            count += 1;
        }
    }
    log.rec("backpatch_count()");
    log.rec("w_byte_90");
    count
}

// 0x007c9b90: aim at target (point passed by value): d = target - aim
// position (virtual); unitize d; call the yaw getter virtual (0) (its
// result is discarded in canon); pitch = pitch getter sibling. If the
// base form bit17: scale = 1; else scale = base value at 0x64; if scale
// == 0: pitch = -atan(d.z / (1 - d.z * d.z)). yaw = yaw-from-direction
// helper (d). If scale == 0 or |yaw - yaw getter virtual (0) again| <=
// 2.5: call the yaw setter virtual (yaw). Call the pitch setter sibling
// (pitch).
pub fn aim_at_target(
    target: [f32; 3],
    aim_position: [f32; 3],
    pitch_in: f32,
    base_bit17: bool,
    base_value: f32,
    current_yaw: f32,
    yaw_from_dir: impl Fn([f32; 3]) -> f32,
    unitize: impl Fn([f32; 3]) -> [f32; 3],
    log: &mut Log,
) -> (f32, Option<f32>) {
    let d = unitize([target[0] - aim_position[0], target[1] - aim_position[1], target[2] - aim_position[2]]);
    log.rec("yaw_getter_virtual(0)");
    let mut pitch = pitch_in;
    let scale;
    if base_bit17 {
        scale = 1.0;
    } else {
        scale = base_value;
        if scale == 0.0 {
            pitch = -(d[2] / (1.0 - d[2] * d[2])).atan();
        }
    }
    let yaw = yaw_from_dir(d);
    let mut yaw_set = None;
    if scale == 0.0 || (yaw - current_yaw).abs() <= 2.5 {
        yaw_set = Some(yaw);
        log.rec("yaw_setter_virtual(yaw)");
    }
    log.rec("pitch_setter_sibling(pitch)");
    (pitch, yaw_set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_gates() {
        let mut log = Log::default();
        assert!(launch_impulse(0b100, true, true, [1.0, 2.0, 3.0], 2.0, &mut log) == Some([2.0, 4.0, 6.0]));
        assert!(launch_impulse(0b1100, true, true, [1.0; 3], 2.0, &mut log).is_none());
        assert!(launch_impulse(0, true, true, [1.0; 3], 2.0, &mut log).is_none());
    }

    #[test]
    fn impulse_scaling() {
        let mut log = Log::default();
        let out = apply_point_impulse(true, 1, true, true, true, 3, 5.0, 2.0, [0.0, 0.0, 2.0], [1.0, 0.0, 0.0], 1.0, &mut log).unwrap();
        assert_eq!(out.0, [0.0, 0.0, 2.0]);
        assert!(apply_point_impulse(true, 2, true, true, true, 3, 5.0, 2.0, [0.0; 3], [0.0; 3], 1.0, &mut log).is_none());
        assert!(apply_point_impulse(true, 1, true, true, true, 6, 5.0, 2.0, [0.0; 3], [0.0; 3], 1.0, &mut log).is_none());
    }

    #[test]
    fn save_order() {
        let mut log = Log::default();
        let n = projectile_save(&[true, false, true], true, None, &mut log);
        assert_eq!(n, 2);
        assert_eq!(log.0.last().copied(), Some("w_byte_90"));
    }

    #[test]
    fn aim_cases() {
        let mut log = Log::default();
        let id = |v: [f32; 3]| v;
        let yawf = |_d: [f32; 3]| 1.0f32;
        let (pitch, yaw) = aim_at_target([0.0, 0.0, 0.0], [0.0; 3], 0.5, false, 0.0, 1.2, yawf, id, &mut log);
        assert_eq!(pitch, 0.0);
        assert_eq!(yaw, Some(1.0));
        let (_p, yaw2) = aim_at_target([0.0; 3], [0.0; 3], 0.5, false, 2.0, 5.0, yawf, id, &mut log);
        assert_eq!(yaw2, None);
    }
}

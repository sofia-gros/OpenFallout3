//! NB5 segment D drafts, core side: rigid-body info creation, VATS
//! target masks and the particle rotation modifier family.
//! Unported callees are seam closures.

/// Thread memory context guard plus lazy rigid-body info creation:
/// the context switches to 16 for the duration; a missing info is
/// allocated (0xf0 bytes) and, when a Havok object exists, handed to
/// the owner; the created flag reports which path ran.
pub struct RigidBodyInfoState {
    pub info: Option<i32>,
    pub havok_object: bool,
}

pub fn get_or_create_rigid_body_info(
    state: &mut RigidBodyInfoState,
    set_context: &mut dyn FnMut(i32),
    alloc_info: &mut dyn FnMut() -> i32,
    owner_call: &mut dyn FnMut(i32),
) -> (i32, u8) {
    set_context(16);
    let created;
    if state.info.is_none() {
        let info = alloc_info();
        state.info = Some(info);
        if state.havok_object {
            owner_call(info);
        }
        created = 1;
    } else {
        created = 0;
    }
    set_context(-1);
    (state.info.unwrap(), created)
}

/// Sets one selection's target mask and propagates the selection
/// bit across all 43 mask words: each word gains the bit when the
/// corresponding target bit is set, and loses it otherwise.
pub fn set_target_mask_for_selection(masks: &mut [u64; 43], selected_index: u32, target_mask: u64) {
    let selected_bit = 1u64.wrapping_shl(selected_index);
    masks[selected_index as usize] = target_mask;
    let mut test_bit = 1u64;
    let mut byte_offset = 0usize;
    loop {
        let word = &mut masks[byte_offset / 8];
        if target_mask & test_bit != 0 {
            *word |= selected_bit;
        } else {
            *word &= !selected_bit;
        }
        test_bit <<= 1;
        byte_offset += 8;
        if byte_offset >= 0x158 {
            break;
        }
    }
}

/// The rotation modifier's member block.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct RotationModifier {
    pub initial_speed: f32,
    pub initial_speed_variation: f32,
    pub random_speed_sign: bool,
    pub initial_angle: f32,
    pub initial_angle_variation: f32,
    pub use_random_axis: bool,
    pub rotation_axis: [f32; 3],
}

/// Copies the modifier members after the base-class copy.
pub fn rotation_copy_member_data(
    src: &RotationModifier,
    dst: &mut RotationModifier,
    base_copy: &mut dyn FnMut(),
) {
    base_copy();
    dst.initial_speed = src.initial_speed;
    dst.initial_speed_variation = src.initial_speed_variation;
    dst.random_speed_sign = src.random_speed_sign;
    dst.initial_angle = src.initial_angle;
    dst.initial_angle_variation = src.initial_angle_variation;
    dst.use_random_axis = src.use_random_axis;
    dst.rotation_axis = src.rotation_axis;
}

/// Advances every particle's rotation angle by its speed over the
/// elapsed time since its z-value timestamp; angles beyond ten
/// revolutions reset to zero, others wrap by whole revolutions.
pub fn update_rotation_angles(
    time: f32,
    angles: Option<&mut [f32]>,
    speeds: &[f32],
    z_values: &[f32],
    vertex_count: u16,
) {
    const PI: f32 = 3.1415927;
    if let Some(angles) = angles {
        let max_angle = 10.0 * PI;
        let radians_per_revolution = 2.0 * PI;
        for us in 0..vertex_count as usize {
            let elapsed = time - z_values[us];
            let difference = angles[us] + elapsed * speeds[us];
            angles[us] = difference;
            if difference > max_angle {
                angles[us] = 0.0;
            } else {
                while angles[us] > radians_per_revolution {
                    angles[us] -= radians_per_revolution;
                }
            }
        }
    }
}

/// A freshly created modifier record: table token, four zeroed
/// floats, three global default floats, and the two flag bytes.
#[derive(Clone, Copy, Default)]
pub struct CreatedModifier {
    pub table: u32,
    pub floats: [f32; 4],
    pub defaults: [f32; 3],
    pub flag34: u8,
    pub flag35: u8,
}

pub fn create_modifier(
    arg: i32,
    table_token: u32,
    defaults: [f32; 3],
    init: &mut dyn FnMut(&mut CreatedModifier, i32),
) -> CreatedModifier {
    let mut modifier = CreatedModifier {
        table: table_token,
        floats: [0.0; 4],
        defaults,
        flag34: 1,
        flag35: 0,
    };
    init(&mut modifier, arg);
    modifier
}

/// The debug string array: items, capacity and growth step.
pub struct StringArray {
    pub items: Vec<i32>,
    pub capacity: usize,
    pub growth: usize,
}

impl StringArray {
    fn append(&mut self, value: i32, set_size: &mut dyn FnMut(&mut StringArray, usize)) {
        let index = self.items.len();
        if index >= self.capacity {
            let new_size = index + self.growth;
            set_size(self, new_size);
        }
        if self.items.len() == index {
            self.items.push(value);
        } else {
            self.items[index] = value;
        }
    }
}

/// Builds the rotation modifier's debug strings: the base strings,
/// then eight formatted entries (header, two speeds, sign flag, two
/// angles, axis flag, axis point), each appended with the array's
/// grow-on-demand rule.
pub fn add_rotation_strings(
    modifier: &RotationModifier,
    strings: &mut StringArray,
    base: &mut dyn FnMut(&mut StringArray),
    format_header: &mut dyn FnMut() -> i32,
    format_float: &mut dyn FnMut(u8, f32) -> i32,
    format_bool: &mut dyn FnMut(u8, bool) -> i32,
    format_point: &mut dyn FnMut([f32; 3]) -> i32,
    set_size: &mut dyn FnMut(&mut StringArray, usize),
) {
    base(strings);
    let v = format_header();
    strings.append(v, set_size);
    let v = format_float(1, modifier.initial_speed);
    strings.append(v, set_size);
    let v = format_float(2, modifier.initial_speed_variation);
    strings.append(v, set_size);
    let v = format_bool(3, modifier.random_speed_sign);
    strings.append(v, set_size);
    let v = format_float(4, modifier.initial_angle);
    strings.append(v, set_size);
    let v = format_float(5, modifier.initial_angle_variation);
    strings.append(v, set_size);
    let v = format_bool(6, modifier.use_random_axis);
    strings.append(v, set_size);
    let v = format_point(modifier.rotation_axis);
    strings.append(v, set_size);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_propagation() {
        let mut masks = [0u64; 43];
        set_target_mask_for_selection(&mut masks, 3, 0b101);
        assert_eq!(masks[3], 0b101);
        assert_eq!(masks[0], 0b1000);
        assert_eq!(masks[1], 0);
        assert_eq!(masks[2], 0b1000);
    }

    #[test]
    fn angle_wrap() {
        let mut angles = vec![6.0f32];
        update_rotation_angles(1.0, Some(&mut angles), &[1.0], &[0.0], 1);
        assert!(angles[0] > 0.7 && angles[0] < 0.72);
    }
}

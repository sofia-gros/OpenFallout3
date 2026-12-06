//! Small value and channel computations from the animation
//! library: channel-index maps, stored-handle reads through an
//! optional data block, and single-field accessors. Each function
//! reproduces the original body's evaluation order, constants
//! and early returns exactly; data blocks are modelled by the
//! fields the body actually reads, at the same relative order.

/// Channel result for a spline colour interpolator: channel 0
/// yields 3, every other channel yields 0.
pub fn spline_colour_channel_result(channel: u16) -> i32 {
    if 0 == channel {
        3
    } else {
        0
    }
}

/// Handle value for a spline colour channel: a nonzero channel
/// yields 0xffff, channel 0 yields the stored colour handle.
pub fn spline_colour_handle_for_channel(stored_handle: u32, channel: u16) -> u32 {
    if channel != 0 {
        return 0xffff;
    }
    stored_handle
}

/// Stored point handle for a spline point channel: a nonzero
/// channel yields 0xffff, channel 0 yields the stored handle.
pub fn spline_point_handle_for_channel(stored_handle: u32, channel: u16) -> u32 {
    if channel != 0 {
        return 0xffff;
    }
    stored_handle
}

/// Channel count code for a colour channel: channel 0 yields 4,
/// every other channel yields 0.
pub fn colour_channel_count_code(channel: u16) -> u32 {
    if 0 == channel {
        4
    } else {
        0
    }
}

/// Transform channel code: channel 0 yields 3, channel 1 yields
/// 4, channel 2 yields 1, any other channel yields 0.
pub fn transform_channel_code(channel: u16) -> u32 {
    match channel {
        0 => 3,
        1 => 4,
        2 => 1,
        _ => 0,
    }
}

/// Spline transform channel code: channels 0, 1 and 2 each yield
/// 3, any other channel yields 0.
pub fn spline_transform_channel_code(channel: u16) -> u32 {
    match channel {
        0 => 3,
        1 => 3,
        2 => 3,
        _ => 0,
    }
}

/// Equality of a channel against a zero-initialised local: the
/// result is 1 only for channel 0, otherwise 0.
pub fn channel_equals_zero(channel: u16) -> i32 {
    let zero: u16 = 0;
    (zero == channel) as i32
}

/// Converts the byte result of a spline-data load into a
/// boolean: true exactly when the load result is nonzero.
pub fn spline_load_result_as_bool(load_result: u8) -> bool {
    load_result != 0
}

/// Converts the result of a stream helper into a byte boolean:
/// 1 when the helper reports true, 0 otherwise.
pub fn stream_helper_result_as_byte(helper_result: bool) -> i8 {
    let mut result: i8 = 0;
    result = if helper_result { 1 } else { 0 };
    result
}

/// The three optional sub-objects hanging off a point
/// interpolator's data block, read in stored order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointDataLinks {
    pub link_at_8: usize,
    pub link_at_12: usize,
    pub link_at_16: usize,
}

/// Reads one link of a point interpolator: without a data block
/// the result is null (0); with one, the link selected by
/// `which` (0 = the link 8 bytes in, 1 = the link 12 bytes in,
/// 2 = the link 16 bytes in) is returned. Each of the three
/// original bodies reads exactly one of these links.
pub fn point_interpolator_link(data: Option<&PointDataLinks>, which: u32) -> usize {
    let data = match data {
        Some(data) => data,
        None => return 0,
    };
    match which {
        0 => data.link_at_8,
        1 => data.link_at_12,
        _ => data.link_at_16,
    }
}

/// The key count stored in a float interpolator's data block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FloatDataHeader {
    pub key_count: i32,
}

/// Without a data block the key count reads as 0; with one, the
/// stored count is returned.
pub fn float_interpolator_key_count(data: Option<&FloatDataHeader>) -> i32 {
    let data = match data {
        Some(data) => data,
        None => return 0,
    };
    data.key_count
}

/// A byte field inside a float data block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FloatDataByteField {
    pub value: u8,
}

/// Without a data block the byte reads as 0; with one, the
/// stored byte is returned.
pub fn float_data_byte(data: Option<&FloatDataByteField>) -> u8 {
    let data = match data {
        Some(data) => data,
        None => return 0,
    };
    data.value
}

/// The third integer of an integer array block.
pub fn third_integer_value(block: Option<&[i32; 3]>) -> i32 {
    let block = match block {
        Some(block) => block,
        None => return 0,
    };
    block[2]
}

/// A short field inside a morph data block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MorphDataShortField {
    pub value: u16,
}

/// Without a data block the short reads as 0; with one, the
/// stored short is returned.
pub fn morph_data_short(data: Option<&MorphDataShortField>) -> u32 {
    let data = match data {
        Some(data) => data,
        None => return 0,
    };
    data.value as u32
}

/// Light type name selection: the stored flag's low bit picks
/// "Ambient" when set and "Diffuse" when clear.
pub fn light_type_name(flag: u8) -> &'static str {
    let mut result = "Ambient";
    if flag & 1 == 0 {
        result = "Diffuse";
    }
    result
}

/// A rotation-data mode field: assigning any value other than
/// 3 stores 3, assigning 3 stores 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RotationDataMode {
    pub mode: i32,
}

pub fn set_rotation_data_mode(state: &mut RotationDataMode, value: i32) {
    state.mode = if value != 3 { 3 } else { 0 };
}

/// Writes a flip controller's stored float into the output.
pub fn flip_controller_float_value(stored: f32, out: &mut f32) {
    *out = stored;
}

/// Both key-time outputs are set to 0.0.
pub fn zero_key_time_range(begin: &mut f32, end: &mut f32) {
    *begin = 0.0;
    *end = 0.0;
}

/// Registry counters for the geometry morpher update tasks:
/// resetting stores 0 in the first counter and copies the
/// fourth counter into the third; the second counter is not
/// touched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MorpherTaskRegistry {
    pub first_counter: u32,
    pub second_counter: u32,
    pub third_counter: u32,
    pub fourth_counter: u32,
}

pub fn reset_morpher_task_registry(registry: &mut MorpherTaskRegistry) {
    registry.first_counter = 0;
    registry.third_counter = registry.fourth_counter;
}

/// Entry pointer arithmetic for a multi-target blend array:
/// the entry address is the base plus the index times 0x30.
pub fn blend_entry_address(base: usize, index: u16) -> usize {
    base + index as usize * 0x30
}

/// Reads the target pointer stored two pointer slots into the
/// indexed target object of a multi-target controller.
pub fn multi_target_entry(targets: &[usize], index: u16) -> usize {
    targets[index as usize]
}

/// Sets a spline control handle only when the index is 0.
pub fn set_handle_if_first_index(handle_slot: &mut u32, handle: u32, index: u16) {
    if index == 0 {
        *handle_slot = handle;
    }
}

/// Sets a point control handle only when the channel is 0.
pub fn set_point_control_handle_if_channel_zero(handle_slot: &mut u32, handle: u32, channel: u16) {
    if channel == 0 {
        *handle_slot = handle;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_codes_match() {
        assert_eq!(spline_colour_channel_result(0), 3);
        assert_eq!(spline_colour_channel_result(2), 0);
        assert_eq!(transform_channel_code(0), 3);
        assert_eq!(transform_channel_code(1), 4);
        assert_eq!(transform_channel_code(2), 1);
        assert_eq!(transform_channel_code(9), 0);
        assert_eq!(spline_transform_channel_code(2), 3);
        assert_eq!(spline_transform_channel_code(3), 0);
        assert_eq!(colour_channel_count_code(0), 4);
        assert_eq!(colour_channel_count_code(1), 0);
        assert_eq!(channel_equals_zero(0), 1);
        assert_eq!(channel_equals_zero(1), 0);
    }

    #[test]
    fn optional_reads_match() {
        assert_eq!(float_interpolator_key_count(None), 0);
        assert_eq!(
            float_interpolator_key_count(Some(&FloatDataHeader { key_count: 7 })),
            7
        );
        assert_eq!(third_integer_value(None), 0);
        assert_eq!(third_integer_value(Some(&[1, 2, 3])), 3);
        assert_eq!(spline_colour_handle_for_channel(42, 0), 42);
        assert_eq!(spline_colour_handle_for_channel(42, 1), 0xffff);
    }

    #[test]
    fn misc_values_match() {
        assert_eq!(light_type_name(1), "Ambient");
        assert_eq!(light_type_name(0), "Diffuse");
        let mut mode = RotationDataMode::default();
        set_rotation_data_mode(&mut mode, 5);
        assert_eq!(mode.mode, 3);
        set_rotation_data_mode(&mut mode, 3);
        assert_eq!(mode.mode, 0);
        assert_eq!(blend_entry_address(0x1000, 2), 0x1000 + 0x60);
        let mut registry = MorpherTaskRegistry {
            first_counter: 9,
            second_counter: 8,
            third_counter: 7,
            fourth_counter: 6,
        };
        reset_morpher_task_registry(&mut registry);
        assert_eq!(registry.first_counter, 0);
        assert_eq!(registry.second_counter, 8);
        assert_eq!(registry.third_counter, 6);
    }
}

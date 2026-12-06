//! Interpolator and controller state changes from the
//! animation library: value setters that drop the key data,
//! guarded forwards to a held data object, and type queries
//! answered by the held object. Callees that are separate work
//! rows are reached through seam closures; the order of the
//! guard, the call and the assignments matches the original
//! bodies element for element.

/// A colour with four float components, in stored order.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColourValue {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

/// Bool interpolator state: setting the value first clears the
/// held key data, then stores the new value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoolInterpolatorState {
    pub has_bool_data: bool,
    pub bool_value: bool,
}

pub fn set_bool_value(state: &mut BoolInterpolatorState, value: bool) {
    state.has_bool_data = false;
    state.bool_value = value;
}

/// Colour interpolator state: setting the value first clears
/// the held key data, then stores the new colour.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColourInterpolatorState {
    pub has_colour_data: bool,
    pub colour_value: ColourValue,
}

pub fn set_colour_value(state: &mut ColourInterpolatorState, value: ColourValue) {
    state.has_colour_data = false;
    state.colour_value = value;
}

/// Bool interpolator construction: the flag is stored, the key
/// array starts empty and the key count starts at zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyBasedBoolState {
    pub flag: bool,
    pub has_key_array: bool,
    pub num_keys: u32,
}

pub fn new_key_based_bool_state(flag: bool) -> KeyBasedBoolState {
    KeyBasedBoolState {
        flag,
        has_key_array: false,
        num_keys: 0,
    }
}

/// Float interpolator construction from a pose value: the value
/// is stored, the data pointer starts empty and the last key
/// index starts at zero.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FloatInterpolatorState {
    pub float_value: f32,
    pub has_float_data: bool,
    pub last_key_index: u32,
}

pub fn new_float_interpolator_state(pose_value: f32) -> FloatInterpolatorState {
    FloatInterpolatorState {
        float_value: pose_value,
        has_float_data: false,
        last_key_index: 0,
    }
}

/// Forwards the start time and maximum distance to the held
/// float data, but only when data is present.
pub fn forward_time_range_to_float_data(
    has_data: bool,
    start_time: f32,
    maximum_distance: f32,
    data_update: &mut dyn FnMut(f32, f32),
) {
    if has_data {
        data_update(start_time, maximum_distance);
    }
}

/// Forwards the start time and maximum distance to the held
/// rotation data, but only when data is present.
pub fn forward_time_range_to_rotation_data(
    has_data: bool,
    start_time: f32,
    maximum_distance: f32,
    data_update: &mut dyn FnMut(f32, f32),
) {
    if has_data {
        data_update(start_time, maximum_distance);
    }
}

/// Forwards the start time and maximum distance to the held
/// transform data, but only when data is present.
pub fn forward_time_range_to_transform_data(
    has_data: bool,
    start_time: f32,
    maximum_distance: f32,
    data_update: &mut dyn FnMut(f32, f32),
) {
    if has_data {
        data_update(start_time, maximum_distance);
    }
}

/// Forwards the start time and maximum distance to the held
/// path data, but only when data is present.
pub fn forward_time_range_to_path_data(
    has_data: bool,
    start_time: f32,
    maximum_distance: f32,
    data_update: &mut dyn FnMut(f32, f32),
) {
    if has_data {
        data_update(start_time, maximum_distance);
    }
}

/// Adds a boolean key to the held bool data, but only when data
/// is present.
pub fn add_bool_key_if_data_present(
    has_data: bool,
    first: f32,
    second: f32,
    add_key: &mut dyn FnMut(f32, f32),
) {
    if has_data {
        add_key(first, second);
    }
}

/// Sets the active time range on every blend entry, in index
/// order from zero up to the entry count.
pub fn set_active_time_range_on_all_blends(
    ranges: &mut [(f32, f32)],
    value_a: f32,
    value_b: f32,
) {
    for range in ranges.iter_mut() {
        *range = (value_a, value_b);
    }
}

/// Assigns an empty interpolator reference into the indexed
/// slot of a multi-target holder.
pub fn assign_empty_interpolator_ref(slots: &mut [bool], index: u32) {
    slots[index as usize] = false;
}

/// Type query answered by the held interpolator: whether it is
/// of the correct type for a blend tread transform.
pub fn interpolator_is_correct_type(is_correct_type: bool) -> bool {
    is_correct_type
}

/// Type query answered by the held interpolator: whether it is
/// a quaternion interpolator.
pub fn interpolator_is_quaternion(is_quaternion: bool) -> bool {
    is_quaternion
}

/// Type query answered by the held interpolator: whether it
/// controls a transform.
pub fn interpolator_controls_transform(controls_transform: bool) -> bool {
    controls_transform
}

/// Type query answered through the held interpolator's virtual
/// entry for blend point interpolators.
pub fn interpolator_virtual_type_query(virtual_result: bool) -> bool {
    virtual_result
}

/// A note's time is copied from the text entry and the call
/// always reports success.
pub fn copy_note_time_from_entry(entry_time: f32, note_time: &mut f32) -> bool {
    *note_time = entry_time;
    true
}

/// Reads a float held behind a pointer stored in an alpha
/// controller: the value fifteen floats into the pointed-to
/// block is written to the output reference.
pub fn alpha_controller_indirect_float(block: &[f32; 16], out: &mut f32) {
    *out = block[15];
}

/// Transform data summary read: without data all three outputs
/// are zeroed and the result is zero; with data the outputs are
/// the short, integer and byte stored in the data block and the
/// result is its trailing integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TransformDataSummary {
    pub short_value: u16,
    pub int_value: i32,
    pub byte_value: u8,
    pub trailing_value: i32,
}

pub fn read_transform_data_summary(
    data: Option<&TransformDataSummary>,
    short_out: &mut u32,
    int_out: &mut i32,
    byte_out: &mut u8,
) -> i32 {
    if let Some(data) = data {
        *short_out = data.short_value as u32;
        *int_out = data.int_value;
        *byte_out = data.byte_value;
        return data.trailing_value;
    }
    *short_out = 0;
    *int_out = 0;
    *byte_out = 0;
    0
}

/// Equality between two spline objects: the base equality must
/// hold, the sub-object comparison must report no difference,
/// and the trailing fields must be equal — checked in that
/// order, returning false at the first failure.
pub fn spline_objects_equal(
    base_equal: bool,
    sub_object_differs: bool,
    trailing_field_a: u32,
    trailing_field_b: u32,
) -> bool {
    if !base_equal {
        return false;
    }
    if sub_object_differs {
        return false;
    }
    trailing_field_b == trailing_field_a
}

/// Equality between two colour spline objects, with the same
/// check order as the point variant.
pub fn spline_colour_objects_equal(
    base_equal: bool,
    sub_object_differs: bool,
    trailing_field_a: u32,
    trailing_field_b: u32,
) -> bool {
    if !base_equal {
        return false;
    }
    if sub_object_differs {
        return false;
    }
    trailing_field_b == trailing_field_a
}

/// Equality between two streamable objects: the identity check
/// must hold, then the integer fields must be equal.
pub fn streamable_objects_equal(identity_matches: bool, field_a: i32, field_b: i32) -> bool {
    if !identity_matches {
        return false;
    }
    field_b == field_a
}

/// Interface equality: the base check must hold, then the
/// interface comparison result decides — nonzero means equal.
pub fn interface_objects_equal(base_matches: bool, interface_compare_result: u8) -> bool {
    if !base_matches {
        return false;
    }
    if interface_compare_result != 0 {
        return true;
    }
    false
}

/// A channel-gated virtual query: for channel zero the virtual
/// result is fetched and the query is true exactly when that
/// result is not greater than zero; other channels are false.
pub fn channel_zero_virtual_query(channel: u16, virtual_result: u32) -> bool {
    if channel == 0 {
        return !(0 < virtual_result);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_clear_data_first() {
        let mut state = BoolInterpolatorState {
            has_bool_data: true,
            bool_value: false,
        };
        set_bool_value(&mut state, true);
        assert!(!state.has_bool_data);
        assert!(state.bool_value);
        let mut colour = ColourInterpolatorState {
            has_colour_data: true,
            colour_value: ColourValue::default(),
        };
        set_colour_value(
            &mut colour,
            ColourValue {
                red: 1.0,
                green: 0.0,
                blue: 0.0,
                alpha: 1.0,
            },
        );
        assert!(!colour.has_colour_data);
        assert_eq!(colour.colour_value.red, 1.0);
    }

    #[test]
    fn guarded_forwards_match() {
        let mut calls = 0;
        forward_time_range_to_float_data(false, 1.0, 2.0, &mut |_, _| calls += 1);
        assert_eq!(calls, 0);
        forward_time_range_to_float_data(true, 1.0, 2.0, &mut |a, b| {
            calls += 1;
            assert_eq!((a, b), (1.0, 2.0));
        });
        assert_eq!(calls, 1);
    }

    #[test]
    fn summary_and_equality_match() {
        let (mut s, mut i, mut b) = (9, 9, 9);
        assert_eq!(read_transform_data_summary(None, &mut s, &mut i, &mut b), 0);
        assert_eq!((s, i, b), (0, 0, 0));
        assert!(spline_objects_equal(true, false, 4, 4));
        assert!(!spline_objects_equal(true, true, 4, 4));
        assert!(!spline_objects_equal(false, false, 4, 4));
        assert!(interface_objects_equal(true, 1));
        assert!(!interface_objects_equal(true, 0));
    }
}

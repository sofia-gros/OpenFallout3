//! Path builder state: the filter layer of the navmesh path
//! builder (RTTI class PathBuilder).
//!
//! The water filter for the triangle search accepts every
//! candidate: its body loads the constant true and returns it,
//! discarding its four integer parameters (the caller cleans up
//! sixteen bytes of arguments, matching the four parameters).

/// Path builder state. No field accessor is proven for it in
/// this slice; its proven behaviour is the water filter below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PathBuilderState {
    _pad_0x0: [u8; 0],
}

impl Default for PathBuilderState {
    fn default() -> Self {
        // The state carries no proven fields, so the all-zero
        // value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl PathBuilderState {
    /// Water filter for the location triangle search: always
    /// accepts, returning true for any four parameters.
    pub fn find_triangle_for_location_water_filter(
        &self,
        _arg0: i32,
        _arg1: i32,
        _arg2: i32,
        _arg3: i32,
    ) -> bool {
        true
    }
}

#[cfg(test)]
mod acc6_tests {
    use super::*;

    #[test]
    fn acc6_water_filter_always_accepts() {
        let s = PathBuilderState::default();
        assert!(s.find_triangle_for_location_water_filter(0, 0, 0, 0));
        assert!(s.find_triangle_for_location_water_filter(-1, 42, 7, 1_000_000));
    }
}

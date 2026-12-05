//! Screen dimension globals: two free accessors convert the
//! stored integer screen dimensions to float. The stored values
//! start at 640 (width) and 480 (height) in the original's data
//! section and are rewritten by its display-mode code from the
//! adapter mode; the tile and loading-menu layout code consumes
//! them as floats. The integer-to-float conversion is the exact
//! one the original performs (a 32-bit integer load converted to
//! floating point).

/// The pair of stored screen dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenDimensionsState {
    /// Stored screen width in pixels.
    pub width: i32,
    /// Stored screen height in pixels.
    pub height: i32,
}

impl Default for ScreenDimensionsState {
    fn default() -> Self {
        // The initial values stored in the original's data section.
        Self { width: 640, height: 480 }
    }
}

impl ScreenDimensionsState {
    /// Stored width converted to float.
    pub fn width_as_float(&self) -> f32 {
        self.width as f32
    }
    /// Stored height converted to float.
    pub fn height_as_float(&self) -> f32 {
        self.height as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_dimension_defaults_and_conversion() {
        let d = ScreenDimensionsState::default();
        assert_eq!(d.width_as_float().to_bits(), 0x4420_0000);
        assert_eq!(d.height_as_float().to_bits(), 0x43f0_0000);
        let d2 = ScreenDimensionsState { width: 1920, height: 1080 };
        assert_eq!(d2.width_as_float(), 1920.0);
        assert_eq!(d2.height_as_float(), 1080.0);
    }
}

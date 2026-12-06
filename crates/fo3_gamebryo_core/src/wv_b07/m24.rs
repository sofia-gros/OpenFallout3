//! m24: hash-map value release.
use crate::common::*;

// ---- 00553a00: map pair-array release ----

/// Iterate the hash map: for each value, release every element of its
/// first array (slot-10 call with 1) and remove all, then the same for
/// its second array.
pub fn release_map_values(values: &[(usize, usize)], trace: &mut Trace) {
    for (vi, (a, b)) in values.iter().enumerate() {
        for i in 0..*a {
            ev(trace, format!("release:{}:first:{}", vi, i));
        }
        ev(trace, format!("remove-all:{}:first", vi));
        for i in 0..*b {
            ev(trace, format!("release:{}:second:{}", vi, i));
        }
        ev(trace, format!("remove-all:{}:second", vi));
    }
}

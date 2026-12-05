//! Bounding-shape class constants: the occlusion plane and the
//! multi-bound AABB classes each carry a virtual member that
//! returns a constant integer (a shape-kind value in the
//! bounding-volume family). The AABB class carries two of them:
//! 24 and 36, in adjacent virtual slots.

/// Occlusion plane state (RTTI class BSOcclusionPlane). Its
/// proven member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct BsOcclusionPlaneState;

impl BsOcclusionPlaneState {
    /// Constant integer member: returns 30.
    pub fn constant_int_30(&self) -> i32 {
        30
    }
}

/// Multi-bound AABB state (RTTI class BSMultiBoundAABB). Its
/// proven members are constant returns, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct BsMultiBoundAabbState;

impl BsMultiBoundAabbState {
    /// Constant integer member: returns 24.
    pub fn constant_int_24(&self) -> i32 {
        24
    }
    /// Constant integer member: returns 36.
    pub fn constant_int_36(&self) -> i32 {
        36
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bound_shape_constants() {
        assert_eq!(BsOcclusionPlaneState.constant_int_30(), 30);
        assert_eq!(BsMultiBoundAabbState.constant_int_24(), 24);
        assert_eq!(BsMultiBoundAabbState.constant_int_36(), 36);
    }
}

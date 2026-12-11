//! Port implementation signatures with placeholder bodies.
//! Generated so the adapter forwarders can be type-checked without
//! the main tree. Bodies are replaced by the real implementations
//! when the adapters are grafted into the tree.
pub fn unwired<T>() -> T { panic!("unwired") }

/// canon 0x006988b0
pub fn slot_006988b0(_this: usize) -> () { unwired() }

/// canon 0x006989d0
pub fn slot_006989d0(_this: usize) -> () { unwired() }

/// canon 0x0069bb30
pub fn slot_0069bb30(_this: usize) -> () { unwired() }

/// canon 0x006fd3d0
pub fn slot_006fd3d0(_this: usize) -> () { unwired() }

/// canon 0x007f9320
pub fn slot_007f9320(_this: usize) -> () { unwired() }

/// canon 0x007f9940
pub fn slot_007f9940(_this: usize) -> () { unwired() }

/// canon 0x00abb070
pub fn slot_00abb070(_this: usize, dt: f32) -> () { unwired() }

//! Module m08: the file-scope data row (ledger S022 line 498). The
//! audit found seven file-scope globals referenced across the bodies
//! of this canon file with no counterpart in the port. This module is
//! their data draft: one state record holding each global with the
//! role the ledger trace records for it. It is data, not behaviour:
//! the bodies that use these globals reach them through their seams,
//! and this record fixes their names, types and initial state
//! (all zero / empty, as static storage starts).

/// The seven file-scope globals of the 0x00ba0000 block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileGlobals {
    /// Instance counter, incremented in the tree constructor
    /// (0x00bbeb20's owner type).
    pub instance_counter: u32,
    /// Critical section guarding the registry (opaque lock storage,
    /// modelled as its 24 bytes of zeroed state).
    pub critical_section: [u32; 6],
    /// The registry slot that receives the object in the register
    /// function at 0x00ba8140 (identity id, none at start).
    pub registry: Option<u32>,
    /// Handle assigned from the constructor's field at 0x0c.
    pub assigned_handle: u32,
    /// The shared allocator global: every allocation and free in this
    /// file's bodies goes through it. Modelled as a marker — the
    /// allocator's own internals are modernization-layer state, but
    /// its identity as this file's single allocator is part of the
    /// data layout.
    pub allocator_present: bool,
    /// The pointer list cleared by the clear function at 0x00bab300.
    pub pointer_list: Vec<u32>,
    /// The count read by the count function at 0x00ba9e40.
    pub stored_count: u32,
}

pub fn file_globals_initial() -> FileGlobals {
    FileGlobals {
        allocator_present: true,
        ..Default::default()
    }
}

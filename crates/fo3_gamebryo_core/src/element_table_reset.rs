//! Container element whose secondary table pointer is reset to a shared
//! table during container cleanup sweeps.
//!
//! Original behaviour (verified against the binary): the reset writes the
//! shared table address into the field at offset +4 and touches nothing
//! else. Callers walk element arrays and invoke this on every element.

/// Address of the shared secondary table restored into each element.
pub const SHARED_SECONDARY_TABLE: usize = 0x00DC_4DC0;

/// One element of the swept containers: a leading word followed by the
/// secondary table pointer at offset +4.
#[repr(C)]
pub struct ContainerElement {
    pub head: u32,
    pub secondary_table: usize,
}

impl ContainerElement {
    /// Restore the secondary table pointer to the shared table.
    pub fn reset_secondary_table(&mut self) {
        self.secondary_table = SHARED_SECONDARY_TABLE;
    }
}

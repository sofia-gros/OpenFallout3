//! Archive file accessors: the archive file's dword field, the
//! compressed archive file's dword field, and the audio load
//! task's constant byte. Each struct carries only what its
//! accessor body proves.


/// Archive file state (RTTI class ArchiveFile). Its proven field is the dword at 0x154.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ArchiveFileState {
    _pad_0x0: [u8; 340],
    /// Field at byte offset 0x154.
    pub field_0x154: i32,
}

impl Default for ArchiveFileState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl ArchiveFileState {
    /// Dword field at byte offset 0x154.
    pub fn field_0x154(&self) -> i32 {
        self.field_0x154
    }
}


/// Compressed archive file state (RTTI class CompressedArchiveFile). Its proven field is the dword at 0x168.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompressedArchiveFileState {
    _pad_0x0: [u8; 360],
    /// Field at byte offset 0x168.
    pub field_0x168: i32,
}

impl Default for CompressedArchiveFileState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl CompressedArchiveFileState {
    /// Dword field at byte offset 0x168.
    pub fn field_0x168(&self) -> i32 {
        self.field_0x168
    }
}

/// Audio load task state (RTTI class AudioLoadTask). Its
/// proven member is a constant return, so no field is proven
/// yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioLoadTaskState;

impl AudioLoadTaskState {
    /// Constant byte member: returns 2.
    pub fn constant_byte_2(&self) -> i8 {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_file_field() {
        let mut s = ArchiveFileState::default();
        s.field_0x154 = 0x1234_5678;
        assert_eq!(s.field_0x154(), 0x1234_5678);
        assert_eq!(std::mem::size_of::<ArchiveFileState>(), 0x158);
    }

    #[test]
    fn compressed_archive_file_field() {
        let mut s = CompressedArchiveFileState::default();
        s.field_0x168 = -2_147_483_647;
        assert_eq!(s.field_0x168(), -2_147_483_647);
        assert_eq!(std::mem::size_of::<CompressedArchiveFileState>(), 0x16c);
    }

    #[test]
    fn audio_load_task_constant() {
        assert_eq!(AudioLoadTaskState.constant_byte_2(), 2i8);
    }
}

//! fo3_save のエラー型。

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("bad magic: not a FO3SAVEGAME file")]
    BadMagic,
    #[error("unexpected end of data at offset {offset}: needed {needed} more bytes")]
    UnexpectedEof { offset: usize, needed: usize },
    #[error("invalid spacer byte 0x{found:02X} at buffer offset {offset} (expected 0x7C '|')")]
    InvalidSpacer { offset: usize, found: u8 },
    #[error("section size mismatch: {0}")]
    SizeMismatch(String),
    #[error("directory mismatch for {field}: file says {stored}, computed {computed}")]
    DirectoryMismatch {
        field: &'static str,
        stored: u32,
        computed: u32,
    },
    #[error("invalid change record: {0}")]
    InvalidRecord(String),
    #[error("invalid BLOK block structure: {0}")]
    InvalidBlock(String),
    #[error("{0} trailing bytes after the string table")]
    TrailingBytes(usize),
    #[error("unsupported save version {0} (expected 48)")]
    UnsupportedVersion(u32),
}

pub type Result<T> = std::result::Result<T, SaveError>;

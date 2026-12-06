//! # fo3_vfs
//!
//! Fallout 3 仮想ファイルシステム (Virtual File System) ライブラリ。
//!
//! 参照元:
//! - `references/openmw/components/vfs`

pub mod error;
pub mod fixed_tables;
pub mod inflate;
pub mod inflate_modes;
pub mod inflate_modes2;
pub mod inflate_run;
pub mod manager;

pub use error::VfsError;
pub use manager::{normalize_path, VfsManager};

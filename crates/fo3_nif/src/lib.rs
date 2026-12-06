//! # fo3_nif
//!
//! Fallout 3 NIF (v20.2.0.7) ファイルパーサー。
//!
//! すべての実装は `references/nifxml/nif.xml` および `references/nifskope` の仕様に厳密に準拠しています。

pub mod bhk_runtime_dtors;
pub mod blocks;
pub mod collision;
pub mod file;
pub mod main_sdm;
pub mod header;
pub mod stream;
pub mod stream_load_save;
pub mod types;

pub use blocks::*;
pub use collision::*;
pub use file::NifFile;
pub use header::{NifError, NifHeader};
pub use stream::NifStream;
pub use types::*;

//! # fo3_bsa
//!
//! Fallout 3 (BSA v104) アーカイブパーサーおよびファイル抽出ライブラリ。
//!
//! 参照元:
//! - `references/openmw/components/bsa/compressedbsafile.hpp`
//! - `references/openmw/components/bsa/compressedbsafile.cpp`
//! - `knowledge/bsa_v104_format.md`

pub mod crc32;
pub mod hash;
pub mod header;
pub mod reader;

pub use crc32::crc32_shift_right_8;
pub use hash::{generate_hash, hash_directory_and_file, hash_filename, hash_folder};
pub use header::{archive_flags, BsaError, BsaHeader};
pub use reader::{BsaArchive, BsaFileEntry};
pub mod archive_accessors; 
pub mod b069_zlib_blocks;
pub mod b069_zlib_core;
pub mod b069_zlib_deflate;
pub mod b069_zlib_inflate;
#[cfg(test)]
mod b069_zlib_inflate_refill_tests;
pub mod b069_zlib_state;
pub mod canon_archive;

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

pub mod wv_b24_m01_strings;
pub mod wv_b24_m02_cleanup;
pub mod wv_b24_m03_matrix;
pub mod wv_b24_m04_heap;
pub mod wv_b24_m05_containers;
pub mod wv_b24_m06_records;
pub mod wv_b24_m07_tree;
pub mod wv_b24_m08_globals;

/// Ordered record of observable side effects (frees, seam calls,
/// handler invocations). Draft bodies append here in call order so
/// tests can compare against the original trace.
pub type Events = Vec<String>;

pub fn ev(events: &mut Events, what: &str) {
    events.push(what.to_string());
}

/// A 3-component float point, copied by value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// A 3x3 float matrix in row-major order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Matrix3 {
    pub m: [f32; 9],
}

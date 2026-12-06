//! 波B1-6a 下書き: f3blk_00aa0000_o2.cpp の <50行帯 64件。
//! 未同定の呼び先・大域値は seam（クロージャ）で受け取る。ポインタは識別子値 (u32) で表す。
pub mod s01;
pub mod s02a;
pub mod s02b;
pub mod s03a;
pub mod s03b;
pub mod s04;

/// s02a + s02b の再エクスポート。
pub mod s02 {
    pub use crate::reatk_b1_aa0000a::s02a::*;
    pub use crate::reatk_b1_aa0000a::s02b::*;
}

/// s03a + s03b の再エクスポート。
pub mod s03 {
    pub use crate::reatk_b1_aa0000a::s03a::*;
    pub use crate::reatk_b1_aa0000a::s03b::*;
}

//! B121 バンドル（台帳 G021、canon f3blk_007c0000_o2.cpp）の下書きモジュール群。

pub mod common;
pub mod m01_proj_a;
pub mod m02_proj_b;
pub mod m03_proj_c;
pub mod m04_save_load;
pub mod m05_impact;
pub mod m06_combat_a;
pub mod m07_combat_b;
pub mod m08_combat_c;
pub mod m09_move_a;
pub mod m10_move_b;
pub mod m11_rest_a;
pub mod m11_rest_b;
pub mod m12_rest_c;
pub mod m13_rest_d;
pub mod m14_rest_e;
pub mod m15_rest_f;
pub mod m16_rest_g;
pub mod m17_rest_h;
pub mod m18_proj_d;

/// テスト用の横断 re-export。
#[cfg(test)]
pub mod prelude {
    pub use crate::b121::common::*;
    pub use crate::b121::m01_proj_a::*;
    pub use crate::b121::m02_proj_b::*;
    pub use crate::b121::m03_proj_c::*;
    pub use crate::b121::m04_save_load::*;
    pub use crate::b121::m05_impact::*;
    pub use crate::b121::m06_combat_a::*;
    pub use crate::b121::m07_combat_b::*;
    pub use crate::b121::m08_combat_c::*;
    pub use crate::b121::m09_move_a::*;
    pub use crate::b121::m10_move_b::*;
    pub use crate::b121::m11_rest_a::*;
    pub use crate::b121::m11_rest_b::*;
    pub use crate::b121::m12_rest_c::*;
    pub use crate::b121::m13_rest_d::*;
    pub use crate::b121::m14_rest_e::*;
    pub use crate::b121::m15_rest_f::*;
    pub use crate::b121::m16_rest_g::*;
    pub use crate::b121::m17_rest_h::*;
    pub use crate::b121::m18_proj_d::*;
}

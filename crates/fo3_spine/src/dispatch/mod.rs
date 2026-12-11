//! ディスパッチ層: 背骨 VA ごとに、正典の復号署名を持つ関数を1件ずつ置く。
//! 各本体は実状態（state）と seam バックエンドで実働化する。
//! 部品の所在は配線マップ（machine-verify/wiring-main/wiring-map-v2.tsv）が正。
#![allow(dead_code)]

mod call_va;
mod init_slots;
mod rest_slots;

pub use call_va::{call_va, has_slot};
pub use init_slots::*;
pub use rest_slots::*;
pub mod wired_init;
pub mod wired_rest;

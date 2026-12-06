//! 波B1-1 再下書き: 原典ファイル f3blk_004e0000_o2.cpp (0x004e0000 帯) の
//! カテゴリB保留行のうち、本体が自己完結して回収できた関数の Rust 下書き。
//! 未同定の呼び出し先・大域値は seam (クロージャ) にしてあり、値は発明していない。
//! 各関数の原典アドレスは証拠としてコメントに残す。

pub mod dispatch;
pub mod flags;
pub mod list_ops;
pub mod math;

//! 波B1-1b 再下書き: 原典ファイル (0x004e0000 帯) のカテゴリB保留行のうち
//! 本体 61-120 行の帯 (93 行) の Rust 下書き。
//! 未同定の呼び出し先・大域値は seam (解決済み値/クロージャ/イベントログ) にしてあり、
//! 値は発明していない。各関数の原典アドレスは証拠としてコメントに残す。

pub type Log = Vec<&'static str>;

pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m04b;
pub mod m05;
pub mod m05b;
pub mod m06;
pub mod m06b;
pub mod m07;
pub mod m08;

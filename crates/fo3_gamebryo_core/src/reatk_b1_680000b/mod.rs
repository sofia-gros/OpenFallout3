//! 波B1-8b: f3blk_00680000_o2.cpp カテゴリB 101–200行帯 61行の下書き。
//! 未同定の呼び先・大域値は seam（引数・クロージャ・イベントログ）として受け取る。
//! イベントログは呼び出し順序のトレース記録用。

pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m05;
pub mod m06;
pub mod m07;
pub mod m08;
pub mod m09;
pub mod m10;
pub mod m11;

/// 呼び出し順序を記録する seam ログ。
pub type Log = Vec<&'static str>;

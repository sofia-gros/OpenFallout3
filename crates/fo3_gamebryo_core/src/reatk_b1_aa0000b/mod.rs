//! 波B1-6b（f3blk_00aa0000 カテゴリB保留行 50-99行帯 87行）の下書き。
//! 未同定の呼び先・大域値は named seam（引数・クロージャ）として受け取る。
//! ポインタは識別子値（u32）で表す。イベント順序は Log で観測する。

pub mod m01;
pub mod m02;
pub mod m03;
pub mod m04;
pub mod m05;
pub mod m06;
pub mod m07;
pub mod m08;

/// 副作用の発生順序を記録するイベントログ。
pub type Log = Vec<&'static str>;

/// イベントを1件記録する。
pub fn ev(log: &mut Log, name: &'static str) {
    log.push(name);
}

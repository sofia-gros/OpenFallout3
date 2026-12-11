//! 生成モジュールの VA 実行表（機械生成）。

pub mod part00;
pub mod part01;
pub mod part02;
pub mod part03;

use fo3_generated::Env;

/// VA に対応する生成関数（引数なし形）があれば実働 Env で実行する。
pub fn exec_generated(va: u32, env: &mut Env) -> bool {
    if part00::exec(va, env) { return true; }
    if part01::exec(va, env) { return true; }
    if part02::exec(va, env) { return true; }
    if part03::exec(va, env) { return true; }
    false
}

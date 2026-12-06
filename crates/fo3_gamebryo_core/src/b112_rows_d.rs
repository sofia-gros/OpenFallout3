//! B112 行グループ D（台帳 G019、アドレス 0x0074axxx–0x0075cxxx 帯の残り）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

pub mod part1;
pub mod part2;

pub use part1::*;
pub use part2::*;

#[cfg(test)]
mod tests;

//! 波B1-3e3 下書き: f3blk_006a0000_o2.cpp カテゴリB 最後の1行 0x006b61b0（本体1,535行）。
//! 大半は vtable／フィールドの stand-in 宣言で、実ロジックは末尾の
//! シーングラフ取得補助処理（f01）とメイン関数（f02、後段は f03）。
//! 副作用は seam イベント列として記録し、純粋計算は値で返す。
pub mod common;
pub mod f01;
pub mod f02;
pub mod f03;

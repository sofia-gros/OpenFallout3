//! 本体背骨: 正典 WinMain の呼出列を実状態の上で駆動する層。
//! 検証済みモデル・生成済みコード・正典準拠の実装を、実物の状態と
//! seam バックエンドで配線する。viewer 系クレートには依存しない。
#![allow(dead_code, unused_variables, non_snake_case)]
pub mod adapters;
pub mod backends;
pub mod canon_impls;
pub mod dispatch;
pub mod entry;
pub mod gentable;
pub mod impls;
pub mod platform;
pub mod seams;
pub mod state;
pub mod unwired;
pub mod wiring;
pub mod wiring_status;

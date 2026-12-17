//! プレイヤーのロコモーション: 状態定義と経路表 (`state`)、
//! 状態機械 (`machine`) の 2 モジュール構成。

mod machine;
mod state;

pub use machine::{LocomotionStateMachine, LocomotionVariant};
pub use state::LocomotionState;

//! # fo3_script
//!
//! Fallout 3 (Gamebryo 2.6) スクリプト VM & 条件式評価エンジン。
//!
//! - `opcodes`: スクリプト命令セット & 関数テーブル
//! - `conditions`: `CTDA` 会話/スクリプト条件評価エンジン
//! - `vm`: スクリプト仮想マシンカーネル (状態管理、Result Script 実行)
//! - `scda`: SCDA バイトコードインタプリタ (実機の実行経路)
//! - `scda_table`: SCDA 関数テーブル (インデックス・名前・引数仕様)
//! - `parser` / `ast_vm` / `functions`: SCTX ソーステキスト解釈系。
//!   実機は SCTX を実行しないため、コンパイル済みスクリプトの
//!   ランタイム経路ではない (デバッグ補助として隔離)。

pub mod clock;
pub mod conditions;
pub mod coverage_state;
pub mod event;
pub mod scda;
pub mod scda_extended;
pub mod scda_table;
pub mod opcodes;
pub mod parser;
pub mod quest;
pub mod vm;
pub mod world_state;

pub use conditions::{
    condition_error_count, condition_function_value, evaluate_conditions,
    evaluate_conditions_ex, evaluate_single_condition, evaluate_single_condition_ex,
    reset_condition_error_count, ConditionContext, ConditionError, ConditionSubject,
    ConditionWorld, PLAYER_REF_ID,
};
pub use event::{EventDispatcher, GameEvent, ScriptInstanceContext};
pub use opcodes::opcodes as opcode_constants;
pub use quest::QuestManager;
pub use vm::{PlayerAgeRequest, PlayerFaceData, ScriptError, ScriptVm, VmMapMarker, VmMapMarkerRow};
pub use world_state::{PlayerEquipOp, PlayerInventoryOp};

pub mod ast_vm;
pub mod functions;
pub mod extract_args;
pub mod reatk_b141;
pub mod vv132_520000;
pub mod vv133_520000;
pub mod vv134_520000;
pub mod vv135_520000;
pub mod nextwave_6e_b140;
pub mod reatk_6e_b1;
pub mod reatk_6e_b1a;
pub mod reatk_6e_b1b;
pub mod reatk_6e_b1c;
pub mod reatk_6e_b1c2;
pub mod reatk_6e_b1d;
pub mod reatk_6e_b1d2;
pub mod reatk_6e_b1d3;
pub mod reatk_6e_b1d4;
pub mod reatk_6e_r5;
pub mod reatk_6e_wvf6e;
pub mod vv141_6e0000;
pub mod vv139_520000;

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

pub mod conditions;
pub mod event;
pub mod scda;
pub mod scda_table;
pub mod opcodes;
pub mod parser;
pub mod quest;
pub mod vm;

pub use conditions::{
    condition_error_count, condition_function_value, evaluate_conditions,
    evaluate_conditions_ex, evaluate_single_condition, evaluate_single_condition_ex,
    reset_condition_error_count, ConditionContext, ConditionError, ConditionSubject,
    ConditionWorld, PLAYER_REF_ID,
};
pub use event::{EventDispatcher, GameEvent, ScriptInstanceContext};
pub use opcodes::opcodes as opcode_constants;
pub use quest::QuestManager;
pub use vm::{ScriptError, ScriptVm};

pub mod ast_vm;
pub mod functions;

// B1-12d 下書き配置 (f3blk_00500000 >500行帯 8行): スクラッチ正本とバイト同一。
pub mod camera;
pub mod compile_a;
pub mod compile_b;
pub mod eval;
pub mod exact_a;
pub mod extract;
pub mod world;

//! FO3SAVEGAME (`.fos`) セーブ/ロード — Phase 6。
//!
//! 原典 `Fallout3.exe` v1.7.0.3 の `BGSSaveLoadGame` 系 (699 関数クラスタ)
//! を Ghidra デコンパイルから再構成したもの。形式の根拠は
//! `~/workspace/openfallout3/phase6-notes/FORMAT.md` に集約されている。
//!
//! - [`SaveFile`]: ファイル全体の読み書き。**全バイト領域がモデル化**
//!   される: 未解釈の領域 (グローバルデータ payload、末尾文字列表、
//!   ヘッダ第 4 フィールド等) も名前付きでそのまま保持し、黙って
//!   読み飛ばすことはない。ディレクトリのオフセット・件数は読み取り時に
//!   実測と照合される。
//! - [`payload`]: 変更レコード payload の spacer 文法と、根拠のある
//!   TESQuest / TESScript ペイロードのモデル (BLOK 分割は旧方言用)。
//! - [`global_data`]: グローバルデータ payload のうち文法が確定した
//!   タイプ 1 (プレイヤー／ワールド位置状態) のモデル。他タイプは
//!   [`SaveFile`] が不透明に保持する。
//! - [`state`]: `ScriptVm` との状態マッピング。マッピングされる面と
//!   されない面 (後続フェーズ入力) はモジュール冒頭に明記されている。
//!
//! 実セーブでの検証は 2026-12-04 に完了した: オーナーの実 `.fos`
//! 10 件 (Operation: Anchorage 期) が全件パース成功し、書き戻しは
//! 全件バイト完全一致した。Phase 6 の合成由来モデルからは、ヘッダ
//! 文字列 3 スロットの意味取り違えと、QUST payload のフレーミング
//! (BLOK ではなく spacer 文法) を実セーブが是正した。詳細は
//! `~/workspace/openfallout3/SAVE-VERIFY-STATUS.md`。

pub mod buffer;
pub mod error;
pub mod file;
pub mod global_data;
pub mod header;
pub mod payload;
pub mod record;
pub mod runtime_block;
pub mod state;

pub use error::{Result, SaveError};
pub use file::{GlobalDataEntry, SaveFile};
pub use global_data::{PlayerWorldState, GLOBAL_DATA_TYPE_PLAYER_WORLD};
pub use header::{SaveHeader, BODY_VERSION, SAVE_MAGIC, SAVE_VERSION};
pub use payload::{QuestBlock, ScriptBlock, ScriptVar, ScriptVarValue};
pub use record::{ChangeRecord, QUEST_TYPE_INDEX};
pub use runtime_block::{EngineRuntimeState, GLOBAL_DATA_TYPE_ENGINE_RUNTIME};
pub use state::{EngineSaveState, QuestSaveState, SaveMeta};
pub mod load_save_accessors; 

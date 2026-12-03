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
//! - [`payload`]: 変更レコード内の BLOK ブロック分割と、根拠のある
//!   TESQuest / TESScript ペイロードのモデル。
//! - [`state`]: `ScriptVm` との状態マッピング。マッピングされる面と
//!   されない面 (後続フェーズ入力) はモジュール冒頭に明記されている。
//!
//! 実セーブでの検証は、本 PC に実 `.fos` が存在しないため保留中
//! (合成セーブでの往復テストで代替)。ゲームを起動してセーブを
//! 作ることはオーナーの許可なしに行わない。

pub mod buffer;
pub mod error;
pub mod file;
pub mod header;
pub mod payload;
pub mod record;
pub mod state;

pub use error::{Result, SaveError};
pub use file::{GlobalDataEntry, SaveFile};
pub use header::{SaveHeader, BODY_VERSION, SAVE_MAGIC, SAVE_VERSION};
pub use payload::{QuestBlock, ScriptBlock, ScriptVar, ScriptVarValue};
pub use record::{ChangeRecord, QUEST_TYPE_INDEX};
pub use state::{EngineSaveState, QuestSaveState, SaveMeta};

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
pub mod load_save_accessors;
pub mod holds_a;
pub mod holds_b;
pub mod holds_c;
pub mod holds_d;
pub mod holds_e;
pub mod holds_f;
pub mod holds_g;

#[cfg(test)]
mod tests_1;
#[cfg(test)]
mod tests_2;
#[cfg(test)]
mod tests_3;

/// Ordered seam-call recorder shared by all modules.
#[derive(Default, Debug)]
pub struct Rec {
    pub log: Vec<String>,
}
impl Rec {
    pub fn new() -> Self { Self::default() }
    pub fn push(&mut self, s: String) { self.log.push(s); }
}

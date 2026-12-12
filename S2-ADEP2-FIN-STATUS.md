# S2-ADEP2-FIN STATUS (統合担当レーン)

対象: A-DEP2 15 VA (drafted.tsv 権威)
- 004487d0 依存8件: 00546190, 005463d0, 00546920, 00547920, 0054a620, 0055e470, 0055ead0, 0055efa0
- 0054a930 依存7件: 00551130, 00554cd0, 00555180, 005552e0, 00557cd0, 0055f490, 0055f640
- named_holds: 空 (実測: ヘッダ行のみ)

## 着手時実測
- 統合クローン ~/workspace/openfallout3/vm-drafts/adep2: HEAD da77641, ブランチ adep2, clean (実測確認済み)
- 下書き側テスト: 21 passed / 0 failed (スクラッチ側、引き継ぎ情報)

## PLACEMENT 主張との照合 (配置前 grep 実測)
1. 配置先 fo3_esm: 一致。BASE に crates/fo3_esm 存在、lib.rs は `pub mod` 登録方式。
2. **不一致**: PLACEMENT は「3モジュール間に `use crate::`/`super::` 参照なし」と主張するが、
   実測では chunk_loaders_b.rs:4 に `use crate::chunk_loaders_a::{le_u32, ChunkFileA};` が実在する。
   → 実測を正とする。帰結: PLACEMENT 提案名 adep_chunk_loaders_* へ改名すると当該参照の
   書き換えが必要になりバイト同一配置と両立しない。先例 (集約・原名保持) に従い、
   モジュール名は元の chunk_loaders_a / chunk_loaders_b / predicate_users のまま
   fo3_esm へ配置する (fo3_esm 内に同名ファイルなし、衝突なしを実測)。
   これにより src 3ファイルは完全バイト同一配置が可能。
3. tests/trace_tests.rs は `adep2_scratch::...` を使用 → 統合テストの use 行は
   書き換え対象 (調整コミットで別開示)。src 内 #[cfg(test)] モジュールは存在しない
   (grep 実測 0件) ので、クレート内テストの crate:: 保持問題は発生しない。
4. A2 の explicit_callees.rs: 本クローンの fo3_esm に存在しない (grep 実測 0件、
   004487d0/0054a930 の文字列も crates/ 全体で 0件)。BASE は INI2 スナップショットの
   ため A2 着地は本クローンに含まれていない。→ 実コードの呼び出し可能シームは
   本クローン内に実在しない。

## 相互呼び出しの配線判断
- 004487d0 (タグ取得) / 0054a930 (述語) は下書き内で名前つきシーム/純粋述語として
  データモデル化されている。上記の通り統合先に実在する呼び出し可能シームがないため、
  **配線しない (書き換えない)**。データモデル化された呼び出しの書き換えは捏造に当たる。
  配線は検証フェーズのシーム接続工程事項として申し送る。

## 禁止識別子 grep (配置前)
- スクラッチ src + tests: FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ = 0件 (実測)

## 配置 (完了)
- 配置先: crates/fo3_esm/src/ — chunk_loaders_a.rs (274行, sha256 194a627d…),
  chunk_loaders_b.rs (230行, 563fdb25…), predicate_users.rs (309行, 51c872ee…)
  の3ファイルを **バイト同一** 配置 (cmp + sha256 一致を実測)。
  PLACEMENT 提案名 adep_* は採用せず原名保持 (理由は照合2項の通り)。
- lib.rs に pub mod chunk_loaders_a / chunk_loaders_b / predicate_users を登録。
- コミット1 (配置): 0d38c63 — flock テスト実行前にローカルコミット済み。
- 調整コミット: 4142aa5 — tests/adep2_trace_tests.rs を配置。スクラッチ版との
  差分は use 行3行の `adep2_scratch::` → `fo3_esm::` のみ (diff 実測で当該3行のみ)。
- 禁止識別子 grep (配置後, 新規4ファイル): 0件。
- 備考: 統合先リポジトリ AGENTS.md の400行上限に対し tests ファイルは607行。
  トレーステストの完全性 (バイト同一性) を優先し分割しなかった (申し送り)。

## テスト (完了)
- flock: 要求 2026-12-06T20:08:08Z / 取得 同時刻 (S2-ADEP2-FIN-flock.log)。
  CARGO_BUILD_JOBS=2, PATH は flock 内側で export, 私有 CARGO_TARGET_DIR
  (.target-adep2, 使用後削除済み)。Cargo.lock は生成されず (yanked pin 問題なし、
  兄弟クローンからのコピー不要だった)。
- 試行1: cargo check -p fo3_esm --offline = 成功 (警告2件, unused_mut, 既存由来含む)。
  cargo test -p fo3_esm --offline = TEST_EXIT 0 (ただし表示 tail で内訳が切れた)。
- 試行2 (内訳取得のための再実行, 温まった target): TEST_EXIT 0。
  - lib ユニットテスト: 358 passed / 0 failed
  - **adep2_trace_tests (自レーン分): 21 passed / 0 failed** (スクラッチ側 21 と一致)
  - 既存統合テスト群: environment_fixtures 9, navm_walk 1, real_character 6,
    real_effects 8, real_environment 5, real_esm 6, real_navm 2, doc 0
  - **fo3_esm 合計: 416 passed / 0 failed**
- hk_string_ptr 失敗: なし。fo3_vfs 既存失敗: 対象外 (本レーンは fo3_esm のみ実行)。
- 作業ツリー: テスト後 clean (生成物は全て削除済み)。push なし (ローカルのみ)。

## 申し送り事項
- UB 記録2件 (MAPPING 由来, データモデル化のまま保持・書き換えていない):
  (1) 005552e0: 原典の int[32] テーブルへの範囲外インデックス読みは未定義動作。
      移植側は範囲外で 0 を返すデータモデル化を採用 (100% 対象外の UB 扱い)。
  (2) 0055f640: len==0xFFFF の要素は text に対する strlen で長さ判定する
      データモデル化 (null テキスト扱いを含む)。
- 配線: 004487d0 / 0054a930 への呼び出しはデータモデル化のまま未配線。
  本クローンに A2 の explicit_callees.rs が含まれていないため、検証フェーズの
  シーム接続工程で A2 着地ツリーと合わせて接続判断が必要。
- tests ファイル607行はリポジトリ規範 (400行上限) 超過 — 検証フェーズで
  分割するかは別途判断。

## 段階記録
- [x] 配置前照合
- [x] 配置 + コミット (0d38c63, 4142aa5)
- [x] テスト (416 passed / 0 failed, 自レーン分 21/21)

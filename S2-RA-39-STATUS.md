# S2-RA-39 状態 — 独立再監査 行 00b43510 最終形（VV-33F 修正分、台帳 G007）

- レーン: RA-39（独立再監査レーン。判定者≠実装者 — 本レーンは対象コードを書いていない。判定のみ、修正なし、台帳フリップなし、push なし）
- 対象行: VA 00b43510（release scan）、`src/bsshader/boltshader.cpp`、台帳 G007
- 対象修正: VV-33F @ `1803b1a`（"VV-33F: record per-item type query (key 3) inside bolt release scan"）、clone `~/workspace/openfallout3/vm-drafts/vv-33f`、ファイル `crates/fo3_gamebryo_core/src/bolt_shader.rs` + `bolt_shader/tests.rs`
- 照合資料: 正典 `f3_decomp/src/bsshader/boltshader.cpp` の当該関数本文（606–660 行）を本レーンが直接精読、台帳 `audit/chunks/ledger-G007.tsv` の canon トレース、S2-RA-30-STATUS.md（MISMATCH の指摘内容）、S2-VV-33F-STATUS.md（申し送りは鵜呑みにせず diff と本文で再確認）
- 実行リスク通知について: 本レーンの exec 結果に execution-risk 通知は付かなかった（付いた場合はオーナー事前承認 2026-12-07 14:57 に基づき記録の上で継続する旨を申し送り済み）。

## 自前テスト結果（TEST LEG）

- 手順: vv-33f から `git clone --local` で `~/workspace/openfallout3/vm-drafts/ra-39` を新規作成、HEAD = `1803b1a` を確認（作業ツリー clean）。
- 実行: `flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、private `CARGO_TARGET_DIR`（ra-39-target、実行後に削除済み）、cargo は toolchain 1.99.1 の PATH を使用。
- 結果: `cargo test -p fo3_gamebryo_core bolt_shader` → **6 passed / 0 failed**（1013 件フィルタ外）。実装者報告のベースライン 6/6 と一致。
  - 内訳: segment_count_depends_on_level_and_caches / shape_geometry_matches_quad_strip_layout（行 00b43640）、spawn_attaches_clone_and_sets_up_property / spawn_with_non_shader_property_returns_none（行 00b43980）、release_scans_matches_and_frees_cache_at_zero / release_records_type_query_per_item_in_scan_order（本行、新規回帰テスト含む）、全て ok。

## 正典トレース（本レーンが本文から再導出）

`FUN_00bc1470(pOwner, pWanted)`:
1. `pOwner == 0 || pWanted == 0` → 即 return（カウンタ減算なし）。
2. `i = 0`、`0 < m_a8` の間 do-while: `item = m_a0[i]`; **item != 0 のときだけ `r = item->FUN_00a59d30(3)`（引数 3）**、item == 0 のとき `r = 0`（呼び出しなし）。`r == 0` → bMatch = 0、そうでなければ `bMatch = (r->m_1c == 0xe)`。`v = bMatch ? r : 0`。`v != 0 && v == pWanted` のときだけ `pOwner->Slot3c(i)`。`i++`。
   - トレース要素: 問い合わせ呼び出しは反復ごと・項目非 null のときだけ発生し、引数は 3、その反復の Slot3c より前に現れる（問い合わせ→（一致時のみ）スロット呼び出しの交互順序）。
3. ループ後: `--DAT_01201f54 > 0` なら return。そうでなければ `DAT_01201f58 != 0` のとき DecRefCount して `= 0`、**その後に** `DAT_01201f54 = 0`。
- 台帳 G007 の canon トレースは本文と完全一致することを確認した。

## 要素単位の判定（最終形 `release_matching_bolts` @ 1803b1a）

### (1) 問い合わせ呼び出しの発生・引数・ゲート — 一致

- ループ内（`for i in 0..count`、count = items.len() = m_a8 対応）で、`Some(item)` の反復ごとに `item.query_by_type(PROPERTY_LOOKUP_TYPE)` を**その場で呼び出す**。`PROPERTY_LOOKUP_TYPE = 3`（bolt_shader.rs:18、定数定義を直接確認）→ 引数は正典どおり **3**。
- `None`（項目 null）の反復では呼び出しは発生せず結果は `None`（正典の `r = 0` 分岐と対応）。
- ゲート: 結果 `None` → 不一致（正典 `r == 0 → bMatch = 0`）。結果ありでも `type_code == SHADER_TYPE_CODE (0xe)` のときだけ候補 `Some(r)`、それ以外は不一致。候補が `wanted.identity` と一致したときだけスロット呼び出し（正典のポインタ同一性 ↔ identity トークンの対応は RA-30 で確定済みの表現）。
- 注記（判定に影響しない）: `query_by_type` の被呼出側本体（保持済み結果を返すシーム）は正典の被呼出関数 FUN_00a59d30 自体の行ではなく、本行のトレース要素は「呼び出しの発生・引数 3・順序」である。本ファイルの行1ストリーム設定・行2初期化呼び出し (0,0) と同じ「外部呼び出しを引数まで記録するシーム」様式であり、RA-30 が PASS とした様式と同一基準で一致と判定する。

### (2) 問い合わせとスロット呼び出しの交互順序 — 一致

- 所有者に発生順の単一列 `call_trace: Vec<BoltReleaseCall>` を追加。反復ごとに、項目が存在すれば `TypeQuery { index: i, key: 3 }` を（ゲート判定より前に）記録し、一致した反復ではその後に `SlotCallback { index: i }` を記録する。したがって列は正典の呼び出し順「問い合わせ(i) →（一致時）スロット(i) → 問い合わせ(i+1) → …」と正確に対応する。
- 記録の push が `query_by_type` の返却直後である点は、同一反復内の相対順序（スロット記録より前）を変えず、間に他の外部呼び出しは介在しないためトレース要素として一致。

### (3) その他の要素が不変であること — 一致

- diff（1803b1a）は本行の経路への追加のみ: `query_by_type` シーム新設、`BoltReleaseCall` 列挙型新設、`call_trace` フィールド追加、ループ内の呼び出し＋記録、テスト 1 件追加。以下は diff に現れず従来どおり（RA-30 で一致確認済みの要素を最終形でも再確認）:
  - 所有者 null または対象 null → カウンタ減算なしで即 return。
  - 既存の `slot_calls` 記録（引数 i、呼び出し順）。
  - ループ後の生存カウンタ減算（`wrapping_sub(1)` = 正典の前置 `--`）、`> 0` ならキャッシュ保持で return。
  - 0 以下ならキャッシュ済み参照を解放・クリアした**後に**カウンタを 0 に設定する順序。

### (4) 新規回帰テストの実効性 — 一致（発生・引数・交互順序を実際に固定している）

- `release_records_type_query_per_item_in_scan_order`: 項目列 [None, 一致項目(identity 7, 0xe), 同一性不一致(8, 0xe), 種別コード不一致(7, 3), 結果なし項目(Some, query_result None)] に対し、`call_trace == [TypeQuery{1,3}, SlotCallback{1}, TypeQuery{2,3}, TypeQuery{3,3}, TypeQuery{4,3}]` を検証。
  - 発生: 添字 0（null 項目）では問い合わせが無く、存在する全添字（結果なし項目の添字 4 を含む）で発生することを固定。
  - 引数: 全記録の key が 3 であることを固定。
  - 交互順序: SlotCallback{1} が TypeQuery{1} の直後・TypeQuery{2} の前にあることを固定。
  - あわせて `slot_calls == [1]` とカウンタ 3 → 2 の減算も確認。修正前の形（問い合わせ呼び出しも call_trace も無し）では成立しない検証であり、回帰テストとして実効性がある。

### (5) 同ファイルの他 2 行への影響 — なし

- diff の変更範囲は行 00b43510 の経路とテストヘルパー（`owner_with` への `call_trace: Vec::new()` 初期化追加、テスト専用）に限定され、行 00b43640（共有形状の取得/生成）・行 00b43980（スポーン）のコードには一切触れていない。
- 本レーンのテストレグで両行のテスト 4 件が引き続き合格（上記内訳参照）。RA-30 の PASS 判定は維持される。

## 判定

- 00b43510（release scan）: **PASS** — RA-30 の MISMATCH 要素（項目ごとの種別 3 問い合わせ呼び出しの発生・引数 3・Slot3c との交互順序）は最終形で再現され、残りの全要素も正典トレースと一致する。未証明要素は無い。
- 自前テスト: **6 passed / 0 failed**（実装者報告 6/6 と一致）。ただし判定はテストの緑ではなく上記の要素照合に基づく。
- **ファイル `src/bsshader/boltshader.cpp` は 3/3（00b43640 PASS / 00b43980 PASS / 00b43510 PASS）となり、merge-ready である。**
- 台帳の編集・フリップ・コード修正・push はしていない。private target は削除済み。

# S2-RA-45-STATUS — 独立再監査 RA-45（判定者≠実装者）

- 実施: 2026-12-07 JST / VM only / オーナー事前承認 2026-12-07 14:57（本プロジェクトの build/test/git は事前承認済み）。execution-risk 通知による停止は発生しなかった。
- 対象行: 00d9ea80（hkpendofstepcallbackutil.cpp / ledger-G255）— VV-MECH-F2 の修正（commit `271aa63`、clone `vm-drafts/vv-mech-f`）の最終形を判定。
- 作業クローン: `vm-drafts/ra-45`（vv-mech-f から `git clone --local`、`271aa63` に checkout、identity 設定済み）。テスト後 target は削除済み。
- 正典は自ら再読: `f3_decomp/src/havok/physics/dynamics/collide/contactlistener/util/hkpendofstepcallbackutil.cpp`（本体 589–660行、キー関数 1017–1021行、マージ本体 1037–1081行）。台帳トレース: `audit/chunks/ledger-G255.tsv` 行 00d9ea80。
- 移植側: `crates/fo3_physics/src/b050_end_of_step.rs`（最終形を全行読解、`git show 271aa63` の差分も確認）。
- 台帳の編集・flip・コード修正・push はしていない。

## 判定: **PASS**

### (1) キー計算と比較 — 正典と完全一致

- 正典キー（`GetKey8b0`, 1019–1020行）: `((unsigned __int64) obj->m_kPointA->m_iOwnerObjectOffset << 32) | obj->m_kPointB->m_iOwnerObjectOffset`。
- 移植 `merge_key()`: `((self.point_a_owner_offset as u64) << 32) | self.point_b_owner_offset as u64`。A を上位32bit、B を下位32bit、64bit 複合 — 計算トレース一致。フィールドは `u32` で正典の `unsigned int m_iOwnerObjectOffset`（310行）と同幅。
- 正典マージ（`FUN_00d9e8b0`, 1037–1081行）: 新規列が空（`pkA == pkAEnd`）なら早期 return。主ループは `GetKey(new) < GetKey(out)` のときだけ新規側を取り、それ以外（同キーを含む）は既存列側を取る。両側ドレイン後 `SwapThreeInts` で結果を既存列へ渡し、`pkNew->m_uiLogicalSize = 0`。
- 移植 `merge_entries_by_object`: `new_entries.is_empty()` で早期 return → `av.merge_key() < bv.merge_key()` のときだけ新規側、それ以外は既存側（同キー→既存側優先）→ 両側ドレイン → `*out_entries = merged; new_entries.clear()`（新規列は統合後に空）。全分岐・順序が一致。

### (2) その他の要素 — RA-31 の proven set から不変

`git show 271aa63` の差分は (a) 構造体への2フィールド追加と `merge_key()`、(b) マージ比較1行とその doc、(c) テスト3件のみ。本体 `run_end_of_step` には一切触れていない。最終形と正典本体（589–660行）・台帳トレースの対応:

- タイマ "TtEndOfStepCbs" 記録 → バッチ統合シーム → 配列整形シーム の呼び出し順: 一致。
- 整列は `m_sort` 真かつ `source.len() > 1` のときだけ QuickSort、その後マージ（正典: `if (m_src.m_iElementCount > 1) QuickSortEntries(...)` → `FUN_00d9e8b0`）: 一致。
- 非整列分岐: `extend_from_slice` で src の順に追記し `source.clear()`（正典: obj/a/b を順にコピー後 `m_src.m_iElementCount = 0`）: 一致。
- 通知走査: 全エントリを順に `info_flags & 0xc != 0` で通知（正典: `flags26 & 0xc` → `FUN_00d9e2e0(pObj, e->a, e->b)`）: 一致。
- `*state_flag = 0`（正典 `unk4 = 0`）の位置は通知走査の後・終了タイマ "Et" の前: 一致。
- 注記（本行の範囲外、RA-31 と同じ扱い）: 正典の整列比較子 `S_00d9ec40_Less` は同キー＋ `m_order` タイブレークを持つが、移植では呼び出し側シーム（`less` 引数）であり、本行 00d9ea80 のトレース要素は「less.c = 0 の設定と QuickSort 呼び出し」まで。比較子本体は別行（00d9ec40）の領分で、本行の判定には含めない。

### (3) 回帰テスト2件 — 実際に識別力あり

- `merge_entries_uses_owner_offset_key_not_object_id`: 新規 X（object=1, キー=(5,0)）vs 既存 Y（object=2, キー=(3,0)）。キー比較では `key(X) < key(Y)` は偽 → Y 先行で結果 [2,1]。旧来の object 比較（1 < 2）なら X 先行 [1,2] となり失敗する入力であり、RA-31 の反例そのもの。正しく識別する。
- `merge_entries_equal_keys_take_existing_first`: 両列ともキー (7,7)、識別子は 1 vs 2。同キー → 既存側先行 [2,1]。object 比較なら [1,2] で失敗するため、同キーのタイブレーク規則も識別する。
- 両テストともマージ後に新規列が空であることも検証している。

### (4) 文書化された逸脱（interleave テストのフィクスチャ）— **正当**と判定

- 正典のマージ意味論から再導出する: 全エントリ同キー (0,0) の場合、新規列 [1,4]・既存列 [2,3] のマージは「同キーでは既存側を取る」により [2,3,1,4] になる（VV-MECH-F2 の実測と一致）。つまり仕様どおり既定 0 にすると失敗するのは実装ではなく、旧 object キー意味論（キーが識別子順に相異なる前提）で書かれた旧テストの期待値 [1,2,3,4] の側である。
- フィクスチャ変更（A 側オフセット＝識別子の値、B=0）は、キー (1,0),(4,0) vs (2,0),(3,0) という相異なる交互キーを明示的に与え、テスト本来の検証意図（両列からの交互取り・ドレイン・新規列の空化）をそのまま保持する。正典ではキーは接触点の所有者オフセットという「データ」であり識別子とは独立なので、この与え方は正典のデータモデルにも忠実。
- 実挙動の差異を隠していない: 全ゼロキーで露呈するはずの「同キー→既存側先行」という挙動は、新規の equal-keys 回帰テストが直接検証している。interleave フィクスチャは比較の両分岐を引き続き通す。よって **masking ではなく正当なフィクスチャ選択**。

### (5) エントリ構築箇所 — 本ファイル外に構築なし

- `vv-mech-f` 全クレートを grep: `EndOfStepEntry` への参照は `b050_end_of_step.rs` のみ。構造体リテラル構築は同ファイルのテスト内クロージャ3件のみで、全て新フィールドを含む形に更新済み。他ファイルの修正は不要だったことを確認。

## テスト（本レーンで自ら実行）

- 手順: `vm-drafts/ra-45`（vv-mech-f から local clone、`271aa63`）/ `flock -w 1800 ~/workspace/.cargo-build.lock` / `CARGO_BUILD_JOBS=2` / private `CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/ra-45-target`（使用後削除済み）/ cargo は toolchain 1.99.1 の PATH を使用。
- コマンド: `cargo test -p fo3_physics b050`
- 結果: **22 passed / 0 failed**（exit 0）。基準値 22/22 と一致。新規回帰2件（`merge_entries_uses_owner_offset_key_not_object_id`、`merge_entries_equal_keys_take_existing_first`）と修正済み `merge_entries_by_object_interleaves` を含む。

## 台帳への申し送り

- 行 00d9ea80: 本再監査で **PASS**。flip 可能。
- hkpendofstepcallbackutil.cpp (G255) の flip-ready 件数: 既存 (a) 11 + RA-31 PASS 2（00d9e4a0, 00d9e680）+ 本行 1 = **14 of 15 queue rows**。
- ただし同ファイルには thunk hold が残るため、**ファイルとしては NOT merge-ready**。
- 本レーンは修正・台帳編集・flip・push を行っていない。

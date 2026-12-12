# S2-VV-33F 状態 — 修正レーン（RA-30 の MISMATCH 行 00b43510）

- レーン: VV-33F（修正レーン。本レーンは判定をしない — 独立再監査（RA）は別レーンが実施する前提）
- 対象行: VA 00b43510（release scan）、`src/bsshader/boltshader.cpp`、台帳 G007
- ベース: vv-33 @ `1ffa288`、作業ツリー `~/workspace/openfallout3/vm-drafts/vv-33f`（`git clone --local`、origin は GitHub URL に再設定、push なし）
- 修正コミット: **`1803b1a`**（"VV-33F: record per-item type query (key 3) inside bolt release scan"）
- 対象モジュール: `crates/fo3_gamebryo_core/src/bolt_shader.rs` + `bolt_shader/tests.rs`
- 実行リスク通知について: ローカル clone の exec 結果に execution-risk 通知が付いた。オーナーの事前承認（2026-12-07 14:57、本プロジェクトの作業全般）および申し送りの指示に基づき、記録した上で作業を継続した（対象は本プロジェクト自身のツリーのローカル複製）。

## 行の分類

- 00b43510: **class (b) fixed-by-me（独立 RA による再判定が必要）**
- 本レーンの範囲はこの 1 行のみ。同ファイルの他 2 行（00b43640 / 00b43980、RA-30 で PASS）は変更していない。

## 正典エビデンス（f3_decomp/src/bsshader/boltshader.cpp、行 00b43510 の関数本文を精読）

正典の解放走査ループ（本文 606–660 行目付近）:

1. 所有者 null または対象 null → 即 return（カウンタ減算なし）。
2. ループ `i = 0 .. m_a8-1` の各反復で:
   - `item = m_a0[i]` を取り、**item が null でないときだけ、その場で項目の種別問い合わせ呼び出しを引数 3 で実行**し結果 `r` を得る（item が null のときは呼び出しなしで `r = 0`）。
   - ゲート: `r == 0` → 不一致。そうでなければ `r->m_1c == 0xe` のときだけ一致候補 `v = r`。
   - `v != 0 && v == pWanted`（同一性）のときだけ所有者のスロット呼び出し `Slot3c(i)`。
   - したがってトレースは「問い合わせ（引数 3）→（一致時のみ）スロット呼び出し」が反復ごとに交互に現れる順序を含む。
3. ループ後: 生存カウンタを `--` し、`> 0` ならキャッシュ保持で return。0 以下ならキャッシュ済み参照を解放・クリアした後にカウンタを 0 に設定。

## 修正内容（ポート側、bolt_shader.rs）

RA-30 の指摘どおり、従来実装はループ内で問い合わせ呼び出しを行わず・記録せず、呼び出し側が事前に用意した `BoltListItem.query_result` を読むだけだった（引数 3 も解放経路に現れなかった）。修正:

- `BoltListItem::query_by_type(key)` をポート側シームとして追加。項目への問い合わせはこの呼び出しとしてループ内で実行される。
- `release_matching_bolts` のループ内で、項目が存在する反復ごとに `query_by_type(PROPERTY_LOOKUP_TYPE)`（= 3）を呼び、その結果を従来どおりゲート（種別コード 0xe ＋同一性）が消費するようにした。項目が無い（`None`）反復では呼び出しは発生しない（正典の null 分岐と一致）。
- 呼び出しの発生・引数・順序をトレースに残すため、所有者 `BoltListOwner` に発生順の呼び出し記録 `call_trace: Vec<BoltReleaseCall>` を追加。`BoltReleaseCall::TypeQuery { index, key }` と `BoltReleaseCall::SlotCallback { index }` が同一列に交互に記録され、問い合わせとスロット呼び出しの交互順序が保持される。これは行1のストリーム設定記録・行2の初期化呼び出し (0,0) 記録と同じ「外部呼び出しを引数まで記録する」様式。
- 既存の `slot_calls` 記録とその他の要素（早期 return、カウンタ減算、キャッシュ解放とカウンタ 0 設定の順序）は変更なし。
- 逆コンパイル由来の識別子はポートコード・コメントに持ち込んでいない（被呼出側はポート側シーム名 `query_by_type` でのみ参照）。
- ファイル行数: bolt_shader.rs は 396 行（リポジトリ規範の 400 行上限内）。

## テスト（TEST LEG）

- 手順: `flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、private `CARGO_TARGET_DIR`（vv-33f-target、実行後に削除済み）、cargo は toolchain 1.99.1 の PATH を使用。
- 実行: `cargo test -p fo3_gamebryo_core bolt_shader`
- 結果: **6 passed / 0 failed**（1013 件フィルタ外）。ベースライン 5/5 の全テストが引き続き合格し、追加した回帰テスト 1 件が合格。
- 追加した回帰テスト `release_records_type_query_per_item_in_scan_order`: 項目列 [None, 一致項目, 同一性不一致項目, 種別コード不一致項目, 結果なし項目] に対し、`call_trace` が `[TypeQuery{1, 3}, SlotCallback{1}, TypeQuery{2, 3}, TypeQuery{3, 3}, TypeQuery{4, 3}]` になること（＝項目が存在する添字でのみ引数 3 の問い合わせが発生し、一致項目では直後にスロット呼び出しが続く交互順序）を検証。あわせて `slot_calls == [1]` とカウンタ減算を確認。

## 申し送り

- 台帳の編集・フリップ・push はしていない。判定は独立 RA レーンに委ねる。

# S2-RA-112 状態（独立再照合: VV-101 / f3blk_004a0000_o2.cpp）

- 対象: VV-101 実装 287 行 + 保留 7 行 = 294 行（implemented.tsv 実測）。
- 結果: **PASS 281 / MISMATCH 6 / 保留 7**。詳細は `~/workspace/openfallout3/ra-112/verdicts.tsv`。
- MISMATCH 6 件:
  - 004abfa0（m8 fade_envelope）: ランプダウン区間で正典の第2引数計算（current − |peak−end|×(delta/ramp_down)）を計算せず、完成済み結果を seam 代入。補助関数 FUN_00401e20 の意味論も正典群に定義なし＝未検証。
  - 004a7330 / 004ba1f0（m5 load_chunks, Collection 系）: 正典に無い FULL/SCRI/DEST アームがガード無しで発火（SCRI は script_id 代入の副作用あり）。
  - 004ada80（m5 load_chunks, FormBase）: 正典に無い SNAM→field74 アームが混入（004a7710 の要素）。
  - 004af7a0 / 004afbb0（m5 load_leveled_list）: GLVL の id 消費が ids.first() で先頭固定（正典は消費順）。
- 重点確認事項:
  - 004a2370: PASS。確保失敗時の null 書き込みは原典由来クラッシュ＝オーナー定義のバグ（クラッシュ）に該当し、None 返却は「バグ修正済み」特殊扱いとして妥当と判定。他経路は要素一致。
  - 004abf50: PASS（条件付き）。構造・型・順序は一致。定数 0x00f4da68 の値の一致は未証明（seam 供給依存）を根拠に明記。
  - 004abfa0: 上記 MISMATCH。
- 保留 7 行: 6 件は理由妥当。**004b1580 は理由に一部誤り**: .rdata 定数群は正典本文にインライン定義あり（DAT_00dc8028 等、実測）。未知は実行時グローバル 2 件のみで seam 供給可能なため、再トリアージを推奨（判定は保留維持）。
- 命名監査: コード内に FUN_/DAT_/Cls_ 由来の識別子は無し。ただし m8.rs:78 のコメントに `FUN_00401e20` の文字列が残る（軽微・コメントのみ）。フィールド名 unk70/unk94 等はオフセット由来の汎用名として許容範囲と判断。implemented.tsv の関数名列は実コードと一部不一致（destroy_noop_* の行）— 記録上の軽微な齟齬。
- 照合方法とカバレッジ（正直な記録）: 正典本文から独立抽出。重点行・共有関数グループ（noop 群/base-only 群/clone/pair/counted/fwdrev/load_chunks/load_leveled_list は正典側を全数確認）・各モジュールの抜粋行は要素トレース全文照合。全 287 行に定数走査（正典 16 進定数 vs 実装）を実施し、フラグ 39 件は全て個別確認（大半は構造体オフセット/RTTI/表記揺れ、実差分は上記 MISMATCH に集約）。抜粋外の行はこの定数走査＋同一モジュール内の検証済みパターンとの構造照合に基づく判定であり、1 行ずつの全文トレースではない。
- テスト: 判定根拠には使用していない。参考として自前実行（flock + CARGO_BUILD_JOBS=2 + 専用 target、cargo test --offline）: **154 passed / 0 failed** を `ra-112/mytest.log` で実読確認。専用 target は削除済み。
- 作業ファイル: `~/workspace/openfallout3/ra-112/`（verdicts.tsv, mytest.log）。

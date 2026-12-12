# S2-VV-87 STATUS (lane VV-87, f3blk_007e0000_o2.cpp 下書きなし5行)

開始: 2026-12-07 22:42 JST

## 正典の根拠（読んだ場所）
- 台帳: `vv-77/ledger_rows.tsv` 各行トレース、`vv-77/classification.tsv`（VV-77確定）。
- 正典本文: `f3_decomp/src/f3staging/f3blk_007e0000_o2.cpp`
  - 007f1410: L3569-3573。`unsigned short r = base(); r += 8; return r;`（base は 005a6960 相当の継ぎ目）
  - 007f9320: L33754-。Obj の vtable フィールドへ基底 vtable アドレス（units.json で実アドレス 0x00e20034 と解決）を代入するのみ。他フィールド書込なし（対照: コンストラクタ 007f9310 は unk04=0 も書く）。
  - 007f9940: L33785-33797。同形、アドレス 0x00e200a8。
  - 00ec1570: L5576-5605 および L6499-（007f9cb0 と同形）。構造体 a..e:int=0、f:float=1.0f、g,h:float=0.0f、i:int=0、j:bool=false を順に書く。
  - 00ec0280: L11883 の `@fnv 0x00ec0280` マーカーが付くのは 007fa0a0 本体（L11884-）であり、本 VA 自体は関数開始ではない。台帳行のシンボルは `__declspec`（007fa0a0 の declspec(noinline) 由来）。

## 行ごとの着地（完了 2026-12-07）
着地先: `step2-scratch-reatk-b1-7e0000/crate/src/m12.rs`（lib.rs に `pub mod m12;` 追加。新規モジュールとしたのは既存 m01–m11 の担当範囲を乱さないため）
- 007f1410: `v007f1410(base_size seam) -> u16` = seam 結果に wrapping_add(8)。定数返しなし（seam の戻り値をそのまま使う）。
- 007f9320: `v007f9320(&mut VtableObj)` = vtable 語だけを 0x00e20034 へ。他フィールド不変をテストで証明。
- 007f9940: `v007f9940(&mut VtableObj)` = vtable 語だけを 0x00e200a8 へ。
- 00ec1570: `v00ec1570(&mut PlayerState)` = a..e=0、f=1.0f32、g=h=0.0f32、i=0、j=false を本文順に書く。
- 00ec0280: コードなし（下記処分参照）

## テスト（実ログ確認済み）
- テストファイル: `step2-scratch-reatk-b1-7e0000/crate/tests/vv87_tests.rs`（7件）
- 実行: flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR（vv-87/target、終了後削除）で `cargo test --test vv87_tests`
- 結果: **7 passed / 0 failed**（ログ `vv-87/cargo-test.log` で確認）。判別点: 007f1410 のラップ挙動（65535→7）と seam 呼出回数=1、9320/9940 の定数の取り違えと他フィールド不変、ec1570 の f=1.0 と他フィールドの区別。
- 注: 初回2回は PATH に cargo がなく実行失敗（コードの問題ではない）。toolchain の絶対パスを PATH に入れて成功。

## 00ec0280 の処分（特定結果）
- 性質: マーカー VA。関数実体は存在せず、指している本体は 007fa0a0（VV-77 で一致判定済み、所在: step2-scratch-reatk-b1-7e0000b/crate/src/b05.rs :: v007fa0a0）。
- 必要な処分: コード実装ではなく台帳側の分類変更。本行は「下書きなし／未実装」ではなく「マーカー行・実体は 007fa0a0 行で照合済み（重複行）」として扱うべき事項であり、台帳管理側への申し送りとする。本レーンでは台帳を変更しない。

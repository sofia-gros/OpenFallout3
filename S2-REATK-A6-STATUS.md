# S2-REATK-A6 STATUS（波A6: 未着手 callee 3件 00600960／00766020／006cd570）

- 開始: 2026-12-06 18:43 JST。VM 側のみ、PC アクセスなし。**完了**。
- フォールバック発動: clone の exec 結果に実行リスク通知が付いたため、任務書のフォールバック条項によりクローン（vm-drafts/reatk-a6、ブランチ reatk-a6-next3 作成済み）内では一切作業せず、独立 scratch クレートで完成。コミット無し（配置は PLACEMENT.md／MAPPING.md でコーディネーター側）。

## 同定結果（3件とも f3_decomp 本体回収＋Fallout3.exe バイナリ照合で完全一致）

- **00600960**: コンテナ要素リセット。バイナリ `c7 41 04 c0 4d dc 00 c3` = [this+4] に共有テーブル 0x00DC4DC0（vtable 様、先頭 0x005fc810 等）を書くだけ。呼び出し側は要素走査ループ群（005eb290 等）。
- **00766020**: メンバ(+0x60)経由の仮想転送ゲッタ。null→0、非null→メンバの vtable slot +0x278 を末尾呼び出しし結果を不変返却（22バイト照合済）。呼び出し側は戻り値をポインタとして使用。
- **006cd570**: 大域ログ単例(0x01079858)への printf 式転送。null→無動作、非null→format＋引数列を転送先 0x006CE770 へ（26バイト、call 相対先の計算一致）。CRT/Win32 サンクではない。
- 同定不能・named-hold 残し: 無し。未定義動作該当: 無し。詳細は step2-scratch-reatk-a6/IDENTIFICATION.md。

## 下書き着地

- step2-scratch-reatk-a6/crate/: element_table_reset.rs（28行）／forwarded_member_getter.rs（33行、seam: ForwardTarget）／debug_log_forward.rs（35行、seam: LogSink）。全て ≤400 行。
- 配置先案（BASE 実在確認済）: element_table_reset・debug_log_forward → crates/fo3_gamebryo_core、forwarded_member_getter → crates/fo3_esm（PLACEMENT.md）。
- 禁止識別子 grep: 自作 .rs に FUN_/DAT_/Cls_/GlobalObjectO2 は 0 件（実測）。

## テスト実測

- テストはトレースのみから実装前に作成（tests/reatk_a6_tests.rs、9件）。
- cargo check --offline --tests ＋ cargo test --offline を単一 flock 内で実行（flock 窓 1s、CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR は使用後削除）。
- test.log 実測行: `test result: ok. 9 passed; 0 failed`。

## 関与行数（解放の上限。依存行の再下書き・台帳 flip は対象外）

- 00600960: 関与5行（単独阻害5）／00766020: 関与5行（単独阻害3）／006cd570: 関与5行（単独阻害5）。合計 関与15行・単独阻害13行が解放に近づく上限。

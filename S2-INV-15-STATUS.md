# S2-INV-15 状態 (調査: 行 007ed3c0 cparent make_command の flags|=6 保留解消) — 完了
- 実施: 2026-12-07 22:53–23:0x JST / VM 内のみ (PC 未使用、コード編集・テスト実行なし)
- 原典同一性: VM 解析コピー Fallout3.exe (p12-3-scratch / work/p3 の2コピー) md5 = cca1519163124089e768cfe336c416a5 (RA-92 と同一、v1.7.0.3)
- 結論: **不一致 (MISMATCH)** — RA-92 の不足証拠2点は両方とも確定した。
  1. FUN_005a85f0(22) 実行直後の flags 初期値 = **0** (正典本文＋機械語の両方で確定)。よって正典の `flags |= 6` は冪等ではなく、flags を 0→6 に変える意味のある変更。構築完了時点の flags = **6** (その後 ctor 内で flags への書込みなし)。
  2. cparent 側に flags|=6 を担う構築コードは **存在しない** (make_command の戻り値・ログに無く、呼び出し側自体が cparent クレート内に無く、pack.rs の flags は PKDT ファイル読込値で別経路)。
- 修正仕様は findings.md 参照 (make_command の戻り値に flags=6 を追加する形が最小)。
- 成果物: inv-15/findings.md、inv-15/dis_007ed3c0.txt / dis_005a8440.txt / dis_005a7740.txt / dis_005a85f0.txt (objdump 抜粋)

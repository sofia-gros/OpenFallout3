# S2-VV-121 状態 — f3blk_00660000_o2.cpp 不一致 110 行 + 下書きなし 5 行の実装レーン

- レーン: VV-121 (実装専任。判定はしない)
- 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00660000_o2.cpp (読み取り専用)
- 入力: vv-120/classification.tsv (対象 115 行 = 不一致 110 + 下書きなし 5)
- 成果物: ~/workspace/openfallout3/vv-121/impl/ (クレート vv121_impl、モジュール 6 本)
- 実装メモ: ~/workspace/openfallout3/vv-121/notes/implementation-notes.md
- 結果: **実装済み 55 行 / 保留 60 行**
- テスト (実測): flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR で `cargo test` を実行し、ログで **22 passed / 0 failed** を確認 (2026-12-08 06:0x JST)。テスト後に target を削除済み。テストが緑であることは一致の証拠ではなく裏付けであり、一致の根拠は各関数の要素トレース (メモと doc コメントに正典根拠位置を記載)。
- 本レーンは PC に触れていない。鍵素材には触れていない。/tmp は使っていない。

## 特記事項

- WV-B14 m12 の誤対応 36 行: 正典本文から対応を作り直し、うち 0066a700/0066aa40/0066ab70/0066acf0/0066ad10/0066adc0/0066ae40/0066aee0/0066b050 等を正典の実関数 (QuantityMenu・RaceSex 系・CtrlCls 等) として実装した。残りは保留分類に理由を記録。
- REATK-R5 スライダ同期 9 行: 全行を正典本文で検証し、「double 除算 → float 化 → float 乗算」の丸め位置で実装済み。
- 下書きなし 5 行: 00668c30/00668760 は MSVC STL std::string::replace 内部実装であり、要素トレースの結果、再現すべき計算は replace の意味論 (移植側の文字列型が提供) で、MSVC 固有バッファ管理は現代化層 (メモリ規格) 相当と判断して保留に分類 (根拠はメモに明記)。00667730/006711e0/00673c40 は大規模本体のため保留。

## 全 115 行の状態

| VA | 状態 |
|---|---|
| 00660980 | 実装済み |
| 00661050 | 実装済み |
| 006611f0 | 実装済み |
| 00661720 | 実装済み |
| 00661d80 | 実装済み |
| 00662bc0 | 実装済み |
| 00662c00 | 実装済み |
| 00662dc0 | 実装済み |
| 00662fb0 | 実装済み |
| 006631f0 | 実装済み |
| 006633e0 | 実装済み |
| 00663620 | 実装済み |
| 00663810 | 実装済み |
| 00664660 | 実装済み |
| 006647d0 | 実装済み |
| 006669f0 | 実装済み |
| 006673f0 | 実装済み |
| 00668580 | 実装済み |
| 006686f0 | 実装済み |
| 00668e40 | 実装済み |
| 006698e0 | 実装済み |
| 0066a3a0 | 実装済み |
| 0066a540 | 実装済み |
| 0066a6c0 | 実装済み |
| 0066a700 | 実装済み |
| 0066aa40 | 実装済み |
| 0066ab70 | 実装済み |
| 0066acf0 | 実装済み |
| 0066ad10 | 実装済み |
| 0066adc0 | 実装済み |
| 0066ae40 | 実装済み |
| 0066aee0 | 実装済み |
| 0066b050 | 実装済み |
| 0066bc70 | 実装済み |
| 0066c6d0 | 実装済み |
| 00671b10 | 実装済み |
| 00673c10 | 実装済み |
| 00674820 | 実装済み |
| 00674eb0 | 実装済み |
| 00676a80 | 実装済み |
| 00679a20 | 実装済み |
| 00679ad0 | 実装済み |
| 00679cb0 | 実装済み |
| 00679dd0 | 実装済み |
| 00679f10 | 実装済み |
| 0067a050 | 実装済み |
| 0067a190 | 実装済み |
| 0067a2b0 | 実装済み |
| 0067a5f0 | 実装済み |
| 0067af30 | 実装済み |
| 0067b400 | 実装済み |
| 0067b530 | 実装済み |
| 0067b660 | 実装済み |
| 0067d150 | 実装済み |
| 0067dd00 | 実装済み |
| 00660030 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00662870 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00663b00 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00663d00 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00664ea0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00666a50 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00666e00 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00667730 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00668760 | ライブラリ内部 (MSVC STL std::string::replace) — 現代化層相当として保留 |
| 00668c30 | ライブラリ内部 (MSVC STL std::string::replace) — 現代化層相当として保留 |
| 00669c30 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066a590 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066b230 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066b3b0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066b8f0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066b9b0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066bad0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066bd10 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066c0c0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066c1e0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066c330 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066c550 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066c7c0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066c8c0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066c9d0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066ca90 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066cb10 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066d300 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066d560 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066d6c0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066e480 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066e530 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066e610 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066e7b0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066fbe0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066fce0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0066ff30 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00670830 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00670a30 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00670e40 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 006711e0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00671c30 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00672d90 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00673c40 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00675660 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 00676260 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 006794c0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067a6c0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067c5a0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067cb60 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067d3b0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067da00 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067db40 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067dff0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067e0f0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067e690 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067e850 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067ed50 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067f1b0 | 保留 (理由は notes/implementation-notes.md の分類を参照) |
| 0067fd70 | 保留 (理由は notes/implementation-notes.md の分類を参照) |

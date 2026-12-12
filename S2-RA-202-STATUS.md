# S2-RA-202 STATUS — f3blk_004e0000_o2.cpp VV-189 match 77行 独立再照合【完了】

- 開始: 2026-12-08 16:05 JST / 完了: 2026-12-08 16:18 JST
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 ✓ (work/p3/Fallout3.exe)
- 対象: vv-189/verdicts.tsv から match 77行を自分で抽出 → ra-202/targets.tsv
- 下書き所在: 77件すべて実在を自分で確認（所在列の誤りなし、本ファイルでは）
- 結果: PASS 75 / MISMATCH 2 (覆り率 2.6%)
  - MISMATCH: 004e5c20 (x87 拡張精度の累積 + sqrt 結果の f32 格納点)、004fe240 (戻り値の真理値逆転 + 名前文字列定数の脱落)
- テスト (自分で実行・実ログ計数、flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済み):
  reatk-b1-e0000: 43 / e0000a: 63 / e0000b: 51 / e0000c: 62 / e0000d: 7 / unbucket: 4 / wv-b08 crate: 9
  合計 239 passed, 0 failed (全緑は一致の証拠ではなく判定は要素トレースに基づく)
- 記録: ra-202/verdicts.tsv (77行)、ra-202/mismatch-details.md、ra-202/test-*.log
- 台帳フリップなし、PC 未接触

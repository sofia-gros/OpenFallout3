# S2-RA-165 STATUS — 独立再照合: f3blk_00600000_o2.cpp 17行 (VV-152修正後)
- 開始: 2026-12-08 09:58 JST
- 対象17行: 006030b0 006061c0 006078c0 00608190 00608510 0060a610 0060ba80 0060d400 0060ee30 0060ee60 0060efe0 0060f590 00610ca0 00611db0 00612210 00612e40 00614060
- バイナリ md5: 自分で確認 cca1519163124089e768cfe336c416a5 一致
- 判定済み: 0/17
- 10:10 正典17関数を原典cppから自分で抽出 (ra-165-scratch/canon/)、vv152差分全hunk精読、バイナリ照合実施: 0x432c00 (fstps/call bff9a0 double sqrt/fstps), 0x6030b0 (pBuffer+0xb8), 0x6061c0 (交互), 0x6078c0 (pop node自身), 0x60ba80 (size再読), 0x60d400 (fldl dc0ac8/fmul/fstps/fadds, 定数LE 000000a09999b93f=(double)0.1f, off 0x9bf4c8), 0x60ee30/ee60 (previous+0x28/next+0x2c), 0x60efe0 (hash 5cc130, 格納順), 0x611db0 (call b38030 3箇所 611dbb/611e2b/611e57), 0x614060 (Name vcall+0x130 x4, 書式文字列 e02e50/e02e90 を off a01850/a01890 で実測一致, flags shift16)
- 判定済み: 17/17 暫定 (テスト実測後に確定)
## 最終結果
- 判定済み: 17/17 — PASS 17 / MISMATCH 0
- 判定一覧: ~/workspace/openfallout3/ra-165-scratch/verdicts.tsv
- テスト実測 (自分で実行・実読): cargo test (flock 直列化, CARGO_BUILD_JOBS=2, 専用 CARGO_TARGET_DIR=ra-165-scratch/target, 実行後削除) — 統合テスト 19件全合格、unit/doc 0件。判定根拠には使っていない。
- 差分範囲 (自分で diff): diff -rq vv-148/crate vs vv-152/crate — 変更は src/part01.rs〜part06.rs のみ + tests/vv152_fixes.rs 新規。lib.rs, Cargo.toml, part07〜part12 は不変。全 hunk を精読し対象17関数の範囲内に閉じていることを確認 (PASS確定済みの他行は不変)。
- バイナリ md5 cca1519163124089e768cfe336c416a5 自分で確認済み。
- 台帳フリップなし。PC 未接触。

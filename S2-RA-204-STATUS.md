# S2-RA-204 STATUS — 完了 (2026-12-08)
対象: VV-195 最終形 (~/workspace/openfallout3/vv-195/crate) 後半23行の独立再照合
バイナリMD5: cca1519163124089e768cfe336c416a5 (playercam-work/Fallout3.exe で自ら確認、期待値一致)
結果: PASS 22 / MISMATCH 1 (004f06c0)
テスト再実行 (自前, flock/CARGO_BUILD_JOBS=2/専用target/実行後削除): 18 passed / 0 failed
mutant (スクラッチのみ): M1 9080符号反転→該当テストFAIL / M2 fec40 strlen先行評価→FAIL / M3 f40f0 格納後inc除去→FAIL / M4 eb950 早期終了除去→VV既存テストは通過・自作probeでFAIL (実装自体はトレース上正)
定数実測: DAT_00db7260 @fileoff 0x9b5c60 = 0xff7fffff (-FLT_MAX) / DAT_00dba730 @0x9b9130 = double 100.0 / DAT_00db3438 @0x9b1e38 = 空文字列
no-draft 再確認: vv-189/va_index.json で21行は索引なし、004e9020/004e9050 は dx1d の seam 呼出先のみ → VV-195 の主張どおり
MISMATCH 004f06c0: バイナリの基底連鎖 (call 0x8f7c10 -> 0x825800) の効果が未実装: +0x04=0、InterlockedIncrement(&DAT_0108ed80)、+0x08=0 が unk0c/unk10 零化より前に実行されるが、実装の CountedObj/CtorGlobals に対応フィールド・カウンタ・手順がない。
作業物: ~/workspace/openfallout3/ra-204/ (scratch-orig / scratch-probe / scratch-m1..m4、target は削除済み)
台帳フリップなし / PC 未接触

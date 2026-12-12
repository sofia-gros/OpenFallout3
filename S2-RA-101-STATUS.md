# S2-RA-101 STATUS — 独立再照合レーン RA-101

- 対象: 正典 `src/f3staging/f3blk_00680000_o2.cpp` のうち VV-78 が「一致」とした 232 行
- 開始: 2026-12-07 23:09 JST。VM 内のみ。PC 不使用。台帳フリップ・push・移植コード編集なし。
- 原典同一性: VM 解析コピー Fallout3.exe md5 = cca1519163124089e768cfe336c416a5（playercam-work と ra-n1 参照コピーで一致を確認）
- 方法: 正典本文（f3_decomp）を `@f3 0xVA` ブロック単位で自分で抽出→下書き本体と要素単位で照合。DAT 実アドレスは f3_decomp/build/units.json の symbols で引く。精度は型宣言＋バイナリ格納幅の両方で確認。

## 進捗
- 23:12 対象 232 行の VA リスト確定（ra-101/match-vas.txt）。正典抽出・下書き所在特定を開始。
- 23:2x batch1（006803b0–00684e40、40行）判定完了: PASS 40。DAT_00dbeb78 は f64 255.0 をバイナリで確認（VV-78 note の「f32」表記は誤り、結論は正）。
- 23:3x batch2（00684e80–00689f90、40行）判定完了: PASS 36 / MISMATCH 4（00689260・00689650・00689d00 は精度、00686800 は counter 幅 — 全てバイナリ/本文裏取り済み、VV-78 の見落とし）。
- 23:5x batch3（0068a070–0068dea0、40行）判定完了: PASS 37 / MISMATCH 3（0068c4e0 pain 増分の f64 チェーン、0068d700 f64 定数が f32 seam に入らない、0068db00 音ゲートの seam 入力欠落 — 全てバイナリ裏取り済み）。

- 00:0x batch4（0068ded0–00698560、40行）判定完了: PASS 37 / MISMATCH 3（00691300 除去意味論、00694bf0 count 幅、00696f50 戻り値条件 — RemoveKey 本体・正典本文で裏取り済み）。

- 00:2x batch5（006985a0–0069d4a0、40行）判定完了: PASS 36 / MISMATCH 4（0069a010 UV 補正 f64、0069a4b0 定数 0x65 誤記、0069b330 閾値比較精度、0069b3f0 f64 チェーン — 定数はバイナリ実測）。

- 00:4x batch6（0069d510–0069ff10、32行）判定完了: PASS 30 / MISMATCH 2（0069e230・0069e2a0 とも閾値比較の f64 化漏れ、0069b330 と同型）。

## 判定集計（全行判定完了）
- PASS 216 / MISMATCH 16 / 保留 0 / 未判定 0（全 232 行）

## テスト（自前実行・ログ裏付け済み）
- 実行: 2026-12-08 00:5x JST、VM 内。`flock -w 1800 ~/workspace/.cargo-build.lock`、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (ra-101/test-target、終了後削除済み)。cargo は ~/.rustup/toolchains/1.99.1 のものを使用。
- 結果: 対象 7 クレート全て exit=0、テスト合計 **325 passed / 0 failed**（各クレートの `test result` 行をログから集計）。内訳: reatk-b1-680000=53、a=78、b=74、c=32、d=29、d2=18、nextwave-b116=41。
- ログ: ra-101/logs/test-*.log（実行スクリプト ra-101/run-tests.sh）。

## 最終結果
- 全 232 行判定完了: **PASS 216 / MISMATCH 16 / 保留 0**
- MISMATCH 16 件は全て VV-78 の見落とし。内訳: 精度 (f64 チェーン・定数・閾値比較) 11 件 — 00689260 / 00689650 / 00689d00 / 0068c4e0 / 0068d700 / 0069a010 / 0069b330 / 0069b3f0 / 0069e230 / 0069e2a0（+0068db00 は seam 入力欠落）、counter 幅 2 件 — 00686800 / 00694bf0、意味論・戻り値 3 件 — 00691300 / 00696f50 / 0069a4b0。
- VV-78 の note 誤り 2 件（判定結論は正）: DAT_00dbeb78 を f32 と記述（実体 f64 255.0）、00685ef0 の counter を int と記述（実体 unsigned short）。
- 成果物: ra-101/verdicts.tsv（全行の判定・根拠・修正仕様）、ra-101/notes-batch1.md 〜 notes-batch6.md（要素単位の根拠詳細）。
- 完了: 2026-12-08 00:5x JST

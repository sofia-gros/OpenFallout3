# S2-REATK-R2 STATUS (VM only)

## 対象確定 (2026-12-06)
- 抽出方法: READY-REATK.tsv を canon_file で絞り、overlap_note 空欄かつ confirmed_ready=yes の行だけを対象にした (python csv で機械抽出)。
- f3blk_005a0000_o2.cpp: 全14行中 13行確定 (除外1行: 005ba830 = globals=1 注記あり)。 brief の13行と一致。
- f3blk_005e0000_o2.cpp: 全10行中 10行確定。brief の10行と一致。
- 計23行: 005a: 005ad370, 005ad440, 005af350, 005b8560, 005b90b0, 005b9270, 005bafb0, 005bb620, 005bb6f0, 005bb800, 005bba50, 005bc940, 005bf390 / 005e: 005eaae0, 005eab60, 005eabd0, 005eac40, 005eacb0, 005eb740, 005eb8d0, 005eba80, 005f13e0, 005fc120

## フォールバック発動
- clone (vm-drafts/reatk-r2, branch reatk-r2-se, identity 設定済) の exec 結果に実行リスク通知が付いたため、フォールバック条項に従いクローン内では作業しない。独立 scratch クレート (step2-scratch-reatk-r2/crate) で本体+テストを完成させ、PLACEMENT.md / MAPPING.md を残す。コーディネーターが FIN を派遣する想定。

## 本体回収・トレース完全性
- 全23行を f3_decomp/src/f3staging/f3blk_005a0000_o2.cpp / f3blk_005e0000_o2.cpp の `// @f3 0x<VA>` ブロックから回収 (bodies.json に保存)。units.json で当該2ファイルの unit 存在を確認。
- 制御構造バランス: 全23行で波括弧開閉 0 (balanced)。IF/FOR/SWITCH/WHILE の喪失を示す行なし。回収不能行 = 0。
- 保留記録: B133 は holds.tsv (body 行数/callees=2/globals=0)、B115 は HOLDS.md (HAND, unmodelled subsystem state)。A4 判定で callee 依存は解消済み。

## named seam / 記録事項
- 005fc120: 定数 DAT_00e02188 は原典 extern 宣言のみで値が無い → 値を捏造せず、呼び出し側が渡す named seam 定数 `far_distance` とした。
- 各行の仮想呼び出し・確保/解放・memcpy 相当 callee は named seam (クロージャ/コールバック) として表現し、計算トレース (順序・回数・引数) は本体どおりに実装する。
- テスト期待値は本体トレースの読み取りだけから先に列挙した (tests の各ケース)。

## 結果 (完了)
- 下書き着地: 23/23行 (named-hold 戻し 0行、未定義動作該当 0行)。
- 成果物: step2-scratch-reatk-r2/crate/ (src: memmove_family.rs 75行 / blk_a.rs 300行 / blk_a2.rs 143行 / blk_e.rs 149行、全て ≤400行) + PLACEMENT.md + MAPPING.md + bodies.json (本体回収記録)。
- フォールバックのため clone へのコミットなし (FIN が配置する)。
- テスト実測 (test2.log の出力行): "running 16 tests" / "test result: ok. 16 passed; 0 failed"。check は check2.log (成功、warning 1件は blk_e の冗長代入で無害)。
- 命名 grep: 自分の .rs に対し FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ は 0件 (VA 数字列のみ doc に記載、識別子としては不使用)。
- flock: 取得待ちは実質なし (2回の実行ともロックは即時取得、実行全体で初回約数秒/2回目1秒)。CARGO_TARGET_DIR は scratch 内に置き使用後削除済み。
- 初回 check の失敗 (テスト側の move エラー3件 + blk_a 443行超過) は一括修正 (FalloffRecord に Copy 追加、blk_a を blk_a/blk_a2 に分割) し、再取得1回で全合格。

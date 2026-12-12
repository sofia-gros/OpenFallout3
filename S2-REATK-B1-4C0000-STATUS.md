# S2-REATK-B1-4C0000 STATUS（波B1-4: f3blk_004c0000_o2.cpp カテゴリB保留行・親レーン）

開始: 2026-12-06 20:31 JST / VM側のみ / PCアクセスなし
事前承認: プロジェクトワークツリーでの git／ビルド／テスト／ファイル配置はオーナー恒常承認済み（2026-11-26＋2026-12-06 11:48）。停止せず完走する。

## 対象確定（決定的規則・機械抽出）
- 方法: integrated_holds.tsv の category=B 行の VA 集合（3,804件ユニーク）と、原典ファイル f3blk_004c0000_o2.cpp（主ファイルのみ、先行親レーンと同一規則）内の `// @f3 0x........` 注記 VA 集合（421件ユニーク）の積集合。
- **対象確定件数: 286行**（target_vas.txt, step2-scratch-reatk-b1-4c0000/ 配下）
- cluster 実測280行との差異（+6）の理由: 以下の6 VA は当ファイルに @f3 注記として実在し category=B 保留であるにもかかわらず FUNCTION-INVENTORY.tsv 自体に行が存在しないため、INVENTORY の canon_file 帰属で数える方式（280行）では数えられなかった。280 + 6 = 286 で一致。
  - 004d3c10, 004d48c0, 004d49b0, 004d7460, 004da3c0, 004dda30
- 注: 分割パート f3blk_004c0000_o2_2.cpp は先行親レーン（B1-1/B1-2/B1-3）と同一規則で対象外（その @f3 ∩ catB は 004db3e0 の1件のみで、INVENTORY 上も _2.cpp 帰属）。

## フォールバック発動（2026-12-06）
- `git clone --local` の exec 結果に実行リスク通知が付いたため、条項どおり **クローン内では作業しない**。
- 以後は独立 scratch クレート `step2-scratch-reatk-b1-4c0000/crate/` で本体＋テストを完成させ、PLACEMENT.md／MAPPING.md を書いて完了する（統合はコーディネーターの FIN 派遣に委ねる）。
- 注: clone 自体（vm-drafts/reatk-b1-4c0000, branch reatk-b1-4c0000, base da77641）は作成されたが、本レーンはその内部で一切作業しない。

## 本体回収＋バランス確認（完了）
- 286件全件を bodies/<va>.cpp に回収。本体総量 33,300行 / 中央値71行 / 最大1,001行。
- 波括弧バランス: **286/286 balanced**（trace_check.tsv に全件記録）。
- 回収不能行: 0件。

## 配置先（PLACEMENT 要旨）
- 実在確認済みクレート: crates/fo3_gamebryo_core（BASE の workspace members に含まれ実在）。詳細は scratch の PLACEMENT.md。

## 進捗
- [x] 対象確定（286行）
- [x] 本体回収＋バランス確認
- [x] テスト期待値（トレース先行）
- [x] 第一群下書き（小さい順・本体総量 約11,000行以内）
- [x] named_holds.tsv（残行）
- [x] cargo check/test（flock単一取得）
- [x] 命名 grep 0件確認

## 最終結果（2026-12-06 完了）
- 対象確定: **286行**（cluster 280との差異+6の理由は冒頭記録のとおり）
- 本体回収: **286/286件**、波括弧バランス **286/286 balanced**（trace_check.tsv）。本体総量33,300行／中央値71行／最大1,001行。回収不能 0件。
- 第一群下書き着地: **56行**（本体行数合計1,431行＝回収チャンク行数基準、scratch クレート crate/src/ の m01〜m05、各モジュール ≤400行、行対応は MAPPING.md／drafted.tsv）
- named-hold 戻し: **230行**（named_holds.tsv に VA・本体行数・理由を全件記録。本体行数分布: <50行 24件 / 50-99行 104件 / 100-199行 54件 / 200-499行 45件 / >=500行 3件。本体は bodies/ に回収・保全済み）
- テスト実測（test.log の出力行から採用）: running 62 tests / test result: ok. 62 passed; 0 failed
- cargo check --offline --tests: exit 0（check.log）。経過: 初回 flock 取得はテスト側の型・借用エラー23件で失敗し全件一括修正、2回目で check 通過・テスト61/62（残1件はテスト期待値の導出ミスで原典トレースに合わせて修正）、3回目で全通過。
- cargo は全て単一 flock 取得内で実行（各回 wall 1〜3s。プライベート CARGO_TARGET_DIR は使用後削除済み）
- 命名 grep: 全 .rs で逆コンパイル識別子パターン 0件（説明的英単語の部分文字列一致も無し）
- コミット: なし（フォールバック経路のため。統合は FIN 派遣に委ねる。PLACEMENT.md / MAPPING.md を scratch に配置済み）

## seam 一覧（主要なもの）
- 仮想スロット／callee 呼び出し（prepare/play/disable/collect/insert/refresh 等）: イベントクロージャ
- 型変換（dynamic_cast 相当）: Option 引数
- ヒープ確保・解放・破棄: イベントクロージャ（サイズ・タグは10進記録）
- 大域値（TLS バイト、時刻の大域値、セル矩形 extent、型トークン）: 引数 seam（値を発明していない）
- コーナー距離計算: 距離 seam クロージャ／参照カウントのゼロ到達判定: 述語クロージャ
- マップの bucket/equal/assign/release/alloc: 個別クロージャ（本体の呼び出し順序を保持）

## 依存行への関与（本体行数とは別欄）
- 下書きした 0x004c1450 は対象行 0x004c13b0・0x004c1120 を呼び、named-hold の 0x004c0a60 は対象行 0x004c0580 を呼ぶ——対象集合内部の相互参照で、解放見込みとして本体行数には混ぜていない。
- 未定義動作として記録のみにしたもの: 0x004dca90（state が無い場合の無条件解参照）、0x004d4e20（DC bit5 かつ target が無い場合の null 解参照）。0x004d3850 の右端分岐 `x - px` は原典どおり忠実に保持（MAPPING.md 記録）。


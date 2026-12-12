# S2-REATK-R5 STATUS (VM only) — 完了 (フォールバック形)

## 対象確定 (決定的規則)
- 解放66行 = GLOBALS-SPEC「解放される注記行」VA一覧 (66件, READY-REATK.tsv と全件突合済み・欠落0)。
- (canon_file, VA) 昇順: 0050系1-2, 0056系3-13, 005a系14, 0060系15-33, **0066系34-48, 006e系49-53, 007a系54-62, 00bc系63-66**。
- 本レーン対象 = 順位34-66位の33行 (MAPPING.md に全表):
  0066a430, 00674eb0, 00675c10, 00679cb0, 00679dd0, 00679f10, 0067a050, 0067a190, 0067a2b0, 0067a3d0, 0067a920, 0067b2e0, 0067b400, 0067b530, 0067b660, 006e2da0, 006e63d0, 006e6580, 006e85e0, 006f0ee0, 007a2e20, 007a9c90, 007aa200, 007aa320, 007aa390, 007ad680, 007bbdb0, 007bbf30, 007bdac0, 00bc6f80, 00bceca0, 00bd3d60, 00bd7cc0

## フォールバック発動
- clone (vm-drafts/reatk-r5, branch reatk-r5-grel2, identity設定済み) の exec 結果に
  実行リスク通知が付いたため、条項どおりクローン内では一切作業しなかった。
- 成果物: 独立 scratch クレート `step2-scratch-reatk-r5/crate/` (本体+テスト完成)、
  `step2-scratch-reatk-r5/PLACEMENT.md` (配置先 fo3_gamebryo_core・登録方法)、
  `step2-scratch-reatk-r5/MAPPING.md` (33行対応表 + named seam 一覧)。
  コミットは無し (FIN が配置・コミットする)。

## 結果
- 下書き着地: **33/33 行**。named-hold 戻し: **0 行**。
- トレース完全性: 33行全件 f3_decomp 本体を bodies/ に回収、波括弧バランス全件一致、喪失性なし。
- モジュール行数: blk0066.rs 350 / blk0066b.rs 136 / blk006e.rs 124 / blk007a.rs 146 / blk00bc.rs 149 (全て ≤400)。
- 命名 grep (FUN_/DAT_/Cls_/GlobalObjectO2, 小文字形含む): 自分の .rs で **0 件**。

## GLOBALS-SPEC 未確定部分に依存する seam (詳細は MAPPING.md)
- vtable 16件のエントリ数下限: 00bc系4件は実テーブルを作らずアドレス識別子定数で保持。
- 0x00e27ed4 二重使用: SCRAP_FLAGS=4 と SCRAP_REQUEST_NAME を分離定義済み。
- 0x00e207a8 のレイアウト未確定: 名前ラッパは get_object seam 側責務とした。
- DATA_ZERO_STATE 埋め込みオブジェクト内部: ヒープ/ロック等は seam に閉じた。
- その他: 7bbdb0 の get 2回呼びを1回に畳む seam、7bbf30 の係数フィールドオフセット、
  00bd3d60 の一覧両端方向 (list-ends) を named seam として記録。

## テスト実測 (ログ行根拠)
- check.log: `cargo check --offline --tests` CHECK_EXIT=0。
- test.log: "running 33 tests" / "test result: ok. 33 passed; 0 failed"。
- 途中経過: 初回 check は Sound の Debug 欠落で失敗→一括修正。再取得2回目はテスト側の
  借用エラー6件 (ライブラリは通過) → RefCell/Cell で一括修正し3回目で check 通過。
  テスト1件 (t7ad680_range) は期待値側の誤り (100^2=10000 は上限未満で範囲内) を
  トレース基準で訂正し最終 run で 33/33 通過。原則1回の再取得を超えた点はここに記録する。
- flock 待ち: 取得3回は即時〜数秒、4回目 (check+test) は他レーン保持のため約59秒
  (コマンド実測 59.759s の大半が待ち)、最終 test は 0.365s。
- プライベート CARGO_TARGET_DIR (step2-scratch-reatk-r5/target) は使用後に削除済み。

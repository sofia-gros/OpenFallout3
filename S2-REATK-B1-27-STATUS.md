# S2-REATK-B1-27 STATUS (B1-27, f3blk_00720000_o2.cpp)

開始: 2026-12-07 04:21 JST / VM側のみ / スクラッチ: step2-scratch-reatk-b1-720000/

## 対象確定 (file∩holds)
- 正典ファイル @f3 VA 総数 654 (unique 654)。カテゴリB保留 VA 総数 3805 (unique)。
- ∩ 実測 = **2件**: 0072b280, 0073a860。クラスタ事前値 (cluster_b_files.tsv) = 2件 → **差 0**。
- 兄弟ファイル: f3blk_00720000_o2_2.cpp (@f3 1件) ∩B = 0件、f3blk_00720000_o2_3.cpp (@f3 2件) ∩B = 0件 → 両方とも除外として記録。
- FUNCTION-INVENTORY: 両 VA とも収録あり (0072b280: ledger-S018 由来, 本体行数欄 240 / 0073a860: 1442)。inventory_missing_candidates は無し (0件)。
- 定義が別ファイルにある VA: 無し (両 VA とも当該ファイル内に定義あり)。

## 既着地照合 (Window 125)
照合先: reatk-a1..a7, reatk-r1..r5, reatk-d1, reatk-b141, ident146 系 (recheck/rel/unk), seam台帳 (seam_ledger.tsv / SEAM-REPORT.md), BASE クレート群, b125 (保留起源レーン)。
- 完全着地: **0件**。両 VA の関数本体はどこにも実装されていない。
- 部分着地: **2件** (データモデルのみ):
  - 0073a860: BASE `fo3_combat/src/ai_process.rs` に HighProcessState / MiddleHighProcessState のレイアウト+アクセサが着地済み。ただしコンストラクタの初期化列は未実装 (BASE の Default は全ゼロで、正典 ctor の unk334=20.0 / unk420=2 / unk32c=1.0 等と矛盾)。→ 通常通り下書きし、PLACEMENT に FIN 照合事項 (BASE 州構造体との字段名・型の整合) を記載。
  - 0072b280: `this` が読む字段 (0x2e4 の i16 等) のレイアウトは BASE ai_process.rs に部分的に存在するが、述語本体は未着地。→ 通常通り下書き、MAPPING に注記。
- 過去の言及は全て保留リストの転記 (B125 由来) であり着地ではないことを確認。

## 本文回収
- bodies/body_0072b280.cpp: 正典ファイル 68388–68591 行、204行。波括弧 10/10 バランス 0。
- bodies/body_0073a860.cpp: 正典ファイル 54385–54900 行、516行。波括弧 19/19 バランス 0。
- 詳細は trace_check.tsv。lossy 行: 無し (両本文とも完全な形で回収、正典は community-match 済みの可読ソース)。

## 第1群
- 対象全2件を第1群とする (本体行数合計は枠 11,000 行に十分収まる)。小さい順: 0072b280 → 0073a860。
- named_holds: 0件予定。

## 進捗
- [x] 対象確定・既着地照合・本文回収
- [x] MAPPING.md (導出表) 作成
- [x] MAPPING.md (導出表) 作成 — 境界値列・バイト順列挙・float→int 確認を含む
- [x] モジュール群1 (0072b280 → target_predicate.rs, 281行) 下書き完了
- [x] 中間 cargo check (群1 の後、独立実行): flock 待ち 0 秒。1回目は PATH 未設定で cargo 不在
      (exit 127、環境要因)、2回目は未作成の群2モジュール欠落 (E0583) のみがエラーで
      target_predicate.rs への診断はゼロ。以後群2を作成して最終実行で緑。
- [x] モジュール群2 (0073a860 → high_process_ctor.rs, 387行) 下書き完了
- [x] 最終実行 (1回の flock 取得内で check + test): flock 待ち 0 秒。
      cargo check --offline --tests exit 0 / cargo test --offline exit 0。
      テスト: **13 passed / 0 failed** (test.log の "test result: ok. 13 passed" 行が根拠)。
- 再取得の内訳: テスト期待値起因 0 / 境界起因 0 / 型起因 0 / 実バグ 0。
  中間 check の失敗2回は上記の環境・未作成モジュール要因のみで、コード起因の再取得は無し。
- grep 検証: 自作 .rs 内の逆コンパイル識別子 (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_) は **0件**。
  字段名 f_2e4 等はオフセット由来の記述名で識別子の転用ではない (判断を記録)。
- 私有 CARGO_TARGET_DIR (step2-scratch-reatk-b1-720000/target) は使用後削除済み。
- named_holds: **0件** (対象全2件を第1群で完遂)。
- inventory_missing_candidates: 0件 (両 VA とも FUNCTION-INVENTORY 収録あり)。

## バイト順列挙の適用結果 (Window 128)
- 両関数とも本文をバイト列挙で確認し、バイト列への多バイト整数書き出しは存在しないことを
  MAPPING に記録。0072b280 の唯一の byte 書き込みは単一バイト値 1 の代入 (バイト順なし)。
  → 列挙の効果: 「書き出し無し」の確認自体が成果で、テストへの追加ケースは発生しなかった。

## シーム/UB の申し送り
- シーム: 0072b280 = 関係チェック/レコード取得(×2)/モード取得(×2)/スケール値/閾値f64定数/
  グローバル byte 2つ。0073a860 = 初期位置定数/リスト確保(×5)/乱数範囲(×2、定数4つ)/
  グローバルカウンタ/f_298 定数。全て名前つきシームで、値は発明していない。
- UB: 0072b280 でレコード取得の2回目だけが null を返す場合、正典は null 参照 (未定義動作)
  → 一致対象外として記録のみ。下書きはその場合 type 検査をスキップする形にした。
- 0073a860 で宣言のみ・本関数未使用の定数2つ (00db8d0c / 00db38b8) はシーム化していない。
- スマートポインタへの null 代入 (ptr_378 / ptrs_34c / ptrs_354 / ptr_424) は正典では
  参照カウント副作用を伴うが、本モデルではトークン 0 の代入としてデータモデル化した。
  FIN のシーム接続時に実ポインタ型へ差し替えること。

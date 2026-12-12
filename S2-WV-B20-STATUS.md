# S2-WV-B20 STATUS — wave-B-20 (canon f3blk_00640000_o2.cpp)
- Lane WV-M47 (drafting only, flip frozen), wave-B-20 started 2026-12-07 08:29 JST.
- Candidates: wave-B-20.tsv (to be measured)
- Step1 landed reconciliation: in progress
## 既着地照合 (実測 2026-12-07)
- 候補 241 (全 ledger-G015、未実装231+中身が違う10)
- drafted.tsv 照合: 0件 (B111/SHORT4 は drafted.tsv 形式を使っていないため STATUS/分類ファイルで照合)
- 既着地 238:
  - B111 本実装 49行 (step2-scratch-nextwave-b111/classification.json の impl リスト)
  - B111 部分着地 188行 (同 partial リスト。未モデル化状態/callee を名前つきシームへ分離した部分版で、コーディネーターのロールアップに算入済み — Window 133 重複行ルールにより本波では再下書きしない)
  - MECH-SHORT4 本実装 1行: 00641f80 (RANGESET、commit 217d863、RA-SHORT4 で検証済み)
  - うち MECH-TJ 本実装 (commit e1aef79, PC) と重なる行: 006446a0/00648130/006482c0/00648310/0065a340/0065d8c0 (006482c0 は B111 impl とも重複)
- vm-drafts 全クローン git log 照合: 実施中 (結果を追記)
- 確定対象 3行: 006538f0 / 00656b60 / 0065a150 (いずれも範囲チェック付きスロット代入、正典本文で全件確認済み)
  -> step2-scratch-wv-b20/targets.tsv、既着地内訳は landed.tsv
- vm-drafts 全クローン git log 照合結果: VA ヒット 0件 (B111 は scratch-fallback でコミットなし、SHORT4/TJ は別クローン/PC 側のため、上の STATUS/分類照合が根拠)
## 下書き (2026-12-07)
- 対象3行を全件下書き: step2-scratch-wv-b20/drafted.tsv (HandlerSlots::set_slot / OffsetSlots::set_slot / MenuEntries::set_entry)
- 正典本文 (f3blk_00640000_o2.cpp) で3件とも台帳トレースと完全一致を確認。HandlerSub の先行フィールドは10個 (台帳の暗黙前提を本文で補正)
- named hold: 0行 (対象3行全件処置済み)
- 逆コンパイル由来識別子 grep: 0件
## FIN配置・スコープテスト (完了 2026-12-07)
- 配置: vm-drafts/wv-b20 (branch wv-b20) crates/fo3_ui/src/wv_b20_rangeset.rs へバイト同一コピー (cmp確認) + lib.rs 登録1行。git add はファイル名明示
- 配置コミット: 9b006d8 (1件のみ、調整コミットなし)
- スクラッチテスト: 3 passed / 0 failed
- スコープテスト (1回、flock, CARGO_BUILD_JOBS=2, private target は scratch 配下): cargo test -p fo3_ui -> exit 0、456 passed / 0 failed (lib 453 + 統合 1+2 + doc 0)。ログ step2-scratch-wv-b20/fin-test.log
- 後片付け: private target (scratch/target-fin と crate/target) 削除済み。クローン clean、HEAD 9b006d8
## 件数検算 (Window 134)
- 候補 241 = 既着地 238 + 対象 3 ✓
- 対象 3 = 下書き 3 + named hold 0 ✓
- flip なし。FULLTEST は回していない

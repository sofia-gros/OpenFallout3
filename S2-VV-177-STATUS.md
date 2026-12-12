# S2-VV-177-STATUS — f3blk_00420000_o2.cpp RA-181 MISMATCH 3行修正

開始: 2026-12-08 13:17 JST
バイナリ md5 自分で確認済み: cca1519163124089e768cfe336c416a5（~/workspace/openfallout3/work/p3/Fallout3.exe）
作業コピー: ~/workspace/openfallout3/vv-177/crate（vv-166/crate の後継コピー、元ツリー無編集）

## 自分での裏付け（RA-181 の記述は主張として扱い、正典＋バイナリで再確認）
- 00435310: 正典本文（ra-181/scratch/canon/00435310.cpp）= DeleteThis() 無引数（vtable slot1）。
  バイナリ 0x435380〜／0x4353b8〜: push eax（参照カウント欄）→ call *0xd9b064
  （InterlockedDecrement）→ ==0 で mov edx,[eax+4]／mov ecx,esi／call edx。
  呼出前に引数 push は無い（2箇所とも）。→ 無引数で確定。
- 004365d0: バイナリ 0x4366a8〜: db 44 24 20（fild dword）→ 7d 06（符号で分岐）→
  d8 05 44 57 db 00（fadd dword 0xdb5744、自分でデコード: f32 4294967296.0 = 2^32）→
  dc 35 48 8c db 00（fdiv qword 0xdb8c48、自分でデコード: double 1000.0）。f32 経由なし。
  座標呼出順: 0x436615 の call 先 = 0x4d3450、0x43661d = 0x4d3430（call 相対を自分で計算）。
  終了側も 0x4366f4 = 0x4d3450 → 0x4366fc = 0x4d3430。すなわち評価順は
  coord_y（第2関数）→ coord_x（第1関数）。書式内の値の並びは (x, y) のまま。
  文字列の空白2個は変更しない（RA-181 裁定で確定済み）。
- 0043ec60: 正典本文 = 比較呼出に同一大域を2回渡す明記。バイナリ 0x43ecd5／0x43ecda:
  68 38 34 db 00 を2回 push → call 0xc009eb。best/cand は引数に関与しない。
  0xdb3438 の先頭バイトは 00（空文字列）であることも自分で確認。

## 進捗
- [x] 対象特定・バイナリ md5 照合・正典3件精読・バイナリ裏付け
- [x] vv-177/crate 作成（vv-166 のコピー）
- [x] 3行の修正（c.rs: refcount_check / move_to_cell_test、e.rs: sort_entries）
- [x] 弁別テスト作成・実行: 本体 t1=31＋t2=18、計49件全合格（実ログ vv-177/test.log で確認）
- [x] 旧形ミューテーション確認（下記）
- [x] target 削除済み（vv-177/target、vv-177/mutant-target とも削除）
- [x] 変更範囲の閉合確認: vv-166 との diff は src/c.rs・src/e.rs・tests/t1.rs・tests/t2.rs のみ。
      c.rs の差分ハンクは refcount_check と move_to_cell_test 内だけ、e.rs は sort_entries 内だけ。
      a.rs/b.rs/d.rs/e2.rs/lib.rs/Cargo.toml は無変更（RA-181 PASS の43行は不変）。

## 行ごとの修正内容と根拠
1. **00435310 (c.rs refcount_check)**: 終了時の破棄呼出を共通シームの
   `delete_this(obj, true)` から、この行専用の無引数シーム `delete_this_no_arg(obj)` へ変更。
   共通シーム自体と他行の使用箇所（00430ae0 等の DeleteThis(true)）は無変更。
   根拠: 正典本文 DeleteThis() 無引数＋バイナリ 0x435380〜／0x4353b8〜 で
   vtable slot1 (mov edx,[eax+4]) 呼出前に引数 push が無いことを自分で確認。
2. **004365d0 (c.rs move_to_cell_test)**:
   - 経過秒: `((elapsed as f32)/1000.0) as f64` を廃し、符号付き32bit→double 変換＋
     負なら 2^32 加算（符号なし化）＋ double 1000.0 除算に変更（f32 経由なし）。
     根拠: バイナリ 0x4366a8〜 fild／fadd dword 0xdb5744 (=2^32, 自分でデコード)／
     fdiv qword 0xdb8c48 (=1000.0, 自分でデコード)。
   - 座標呼出順: 外側ログ2件とも評価順を coord_y → coord_x に変更
     （書式内の値の並び (x, y) は不変）。根拠: バイナリの call 先を自分で計算し
     0x436615→0x4d3450、0x43661d→0x4d3430／0x4366f4→0x4d3450、0x4366fc→0x4d3430。
   - 終了ログ文字列（空白2個）は変更していない。
3. **0043ec60 (e.rs sort_entries)**: 名前取得呼出2回＋name_cmp(best名, cand名) を廃し、
   比較呼出は同一大域の空文字列定数 (EMPTY_GLOBAL) を2回渡す形に変更。
   SortSeams から entry_name を除去。根拠: 正典本文の同一大域2回の明記＋
   バイナリ 0x43ecd5／0x43ecda の push 0xdb3438 ×2 → call 0xc009eb（自分で確認、
   0xdb3438 先頭バイト 00 = 空文字列）。

## 弁別テストと旧形ミューテーション結果
新規/書換えテスト（本体で全合格）:
- t_00435310_delete_this_takes_no_argument（DecRef=0 で無引数破棄のみ記録されること）
- t_004365d0_elapsed_large_value_no_f32（elapsed=u32::MAX: 4294967.29。
  旧 f32 形は 4294967.50 になる入力で弁別、2^31 以上の補正域も同時に通る）
- t_004365d0_exterior_coord_call_order（外側ログ2件とも cy→cx の記録順）
- t_0043ec60_cmp_receives_same_empty_global_twice（引数が同一の空文字列2回、
  ポインタ同一性まで記録。結果0では best 無更新）
- t_0043ec60_cmp_negative_updates_best_with_same_global_args（負でも引数は同一大域2回）

ミュータント (vv-177/scratch/mutant = 本体コピーに旧形3件を再導入。
0043ec60 は旧形の都合でモックに名前取得を足した最小適応あり) の実測:
- t1: 28合格／3失敗 — 失敗は上記 00435310 の1件と 004365d0 の2件ちょうど。
- t2 (--test t2): 16合格／2失敗 — 失敗は 0043ec60 の2件ちょうど。
→ 新規テストはいずれも旧形で失敗し、新形で合格する（弁別性を確認）。
ログ: vv-177/mutant-test.log、vv-177/mutant-test-t2.log。

## テスト実測
- 本体: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、
  専用 CARGO_TARGET_DIR (vv-177/target) で cargo test: t1=31件・t2=18件、計49件全合格。
  ログは vv-177/test.log を実読して数えた。終了後に target は削除済み。
- 台帳フリップなし。PC 未接触。鍵素材未接触。再照合は別 RA レーンの担当。

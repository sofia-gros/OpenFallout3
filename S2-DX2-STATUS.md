# S2-DX2 STATUS (B125 Actor系39 + AIタスクデータ残件3 = 42行)
開始 2026-12-07 06:55 JST。VMのみ。役割: コーディング担当 (DX2)。
## 対象確定 (42行)
- Actor系 union 39行: Actor 17 (00720f20,00721280,007215f0,00721690,007216c0,00721720,007219a0,007219e0,00721af0,00721c50,00721c90,00721d50,00721e10,00721ed0,00722ae0,00723400,007234e0) + Character追加13 (00728250,00728300,00728520,00728690,007289f0,00728a30,00728a70,00728b30,00728da0,00728ef0,00728f50,00729160,00729960) + Creature追加9 (00729e40,00729e70,00729ed0,00729f00,00729f70,00729fa0,00729fe0,0072a010,0072a080)。PlayerCharacter/MagicCaster の行は上記 union の部分集合 (新規なし)。
- タスク残件3行: 00724d00,00725180,00726210。
## 既着地照合 (Window 125)
- 全42 VA を既存 drafted.tsv 群 (find で収集) と grep 照合: ヒット0件。
- D1着地5行 (00725520等) は対象外 (WAVE-PLAN で除外済み、本42行に含まれない)。
- BASE fo3_gamebryo_core/src に42 VA の実装なし (ファイル名・VA grep で確認中、seam_ledger.tsv の言及は台帳記録のみで着地ではない)。
- 結論: 完全着地済み0件、42件全て新規下書き対象として計数。
## レイアウト証明
- Actor/Character/Creature/PlayerCharacter: 各6 COL/6 vtable (主vtable 307/309/307/311スロット)。MagicCaster: 1 COL, vtable 0xe0af3c, 20スロット。全て vtables_all.json (バイナリ実走査) で確定。
- Actor系39行は全件いずれかの確定 vtable のスロット対象 (slot_map.tsv, 39/39)。
- タスク3行: 00724d00=6タスククラス共通 slot2、00725180=DetectionTaskData slot5、00726210=PackageUpdateTaskData slot5 (D1確定7スロットレイアウト再利用)。
## 本文回収
- 42/42 を f3_decomp src/f3staging/f3blk_00720000_o2.cpp から bodies/ へ回収 (帰属は units.json で確認、全件同ファイル)。合計10,096行。波括弧バランス 42/42 OK (trace_check.tsv)。
## 進捗
- [x] 対象確定・既着地照合・slot_map・本文回収
- [ ] layout.rs 生成 / MAPPING.md / 下書き群 / cargo check (中間) / cargo test
- 再開点: layout 生成から。
## 結果 (完了)
- 第1群: 41行 / 本体9,557行を下書き (g1_remap 9, g2_small 10, g3_cast 6, g4_items 7, g5_ser 3, g6_big 6)。
- named_holds: 1行 (00729160, 539行, face-name switch 全文が対象で専用レーン送り)。
- 中間チェックポイント (Window 121): 最初のモジュール群後に独立 cargo check を1回実行し成功 (logs/check1.log)。flock 待ち時間は両回とも実質0秒 (要求→取得が同一秒内)。
- テスト: 初回 16 passed / 1 failed → 原因はテスト期待値側のモック seam の引数インデックス誤り1件 (期待値起因1件、実バグ0件、境界0件、型0件) を修正し再取得1回で 17 passed / 0 failed (logs/test1.log, test2.log)。
- 命名 grep: 逆コンパイル識別子 0件 (修正前1件はコメント中の callee 名で除去済み)。記述的英単語の部分一致なし。
- バイト順列挙: 該当なし (書き出しは全て seam 経由、MAPPING §4)。
- target_priv は削除済み。

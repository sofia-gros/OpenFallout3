# S2-VV-231 STATUS (004ee8a0 add_item, f3blk_004e0000_o2.cpp)

- 開始: 2026-12-08 16:46 JST
- 担当: 004ee8a0 のみ (VV-189 mismatch / VV-192 hold 行)
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe)
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp の f3m_004ee8a0 = 24754〜25291行 (プリアンブル538行: 型定義+inlineヘルパ FUN_0055d310/FUN_008d6f30/FUN_00474a80/FUN_00401170/FUN_0044ddc0/FUN_008d8520/FUN_00493bb0/FUN_00566950) + 本体 25245〜25290 (46行)。VV-192 の「539行級」はプリアンブル込みの数で、本体は46行 — 全文を自分で読了。
- 下書き所在実在確認: vm-drafts/reatk-b1-e0000e/crates/fo3_gamebryo_core/src/reatk_b1_e0000e/m09.rs (249行) の add_item/AddCtx ✓
- バイナリ裏付け (objdump 0x4ee8a0〜0x4eea75): 正典と全点一致。isactor=vt+0x100 (2回呼出), check=vt+0x35c, dead=vt+0x22c(引数0), entry=vt+0x3b8(引数5), process update=vt+0x17c。inline化: base@0x1c (null検査, type byte@+4, cmp 0x1b→+0x30 / 0x2a-0x2b は sub 0x2a して ja で判定→+0x64), cell@0x3c 直接読, process@0x60 直接読 (検査+update用に2回読), flagF8@0xf8・flag181@0x181 直接 cmpb, arg type byte@+4 を cmpb 0x28 で2回読, part object@arg+0xa8 の type を cmpb 0x55, entry->item@+8 直接読。FUN_004e6be0 は 0x4ee90a と 0x4eea5c の2箇所 (いずれも条件付き), FUN_004e8650 は part 成立時のみ, FUN_00619b30 は process/dead/自己比較の後でのみ, FUN_00619160 の後に flag181 読。型は全て byte (movzbl/cmpb) で等値比較のみ — 符号性は不問。
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。下書きツリー無編集。

## 段階
- [x] md5 確認 / verdict 参照 / 正典全文読解 / 下書き読解 / バイナリ裏付け
- [x] 差異列挙・後継修正・テスト・mutant (完了 2026-12-08)

## 差異 (下書き AddCtx/add_item の snapshot 化、全て実在)
1. コンテナ取得 (FUN_0055d310): base_type の事前 snapshot。下書きは 0x1b/0x2a/0x2b の真偽のみで、base 無し・+0x30/+0x64 のオフセット区別・呼出位置 (arg 検査後1回) を喪失。
2. is_actor: snapshot 1値で2箇所 (変更検出の否定側 + 俳優分岐) を代用。正典/バイナリは vt+0x100 を2回呼ぶ。
3. セル取得 (FUN_008d6f30): cell_present snapshot。正典は冒頭 guard と末尾分離前で最大2回読む。
4. FUN_004e6be0: be0_first/be0_second の2値 snapshot。正典は「!is_actor && セル有り」のときだけ1回目、「changedVal 真」のときだけ2回目を呼ぶ (短絡位置の喪失)。
5. FUN_00518df0: CheckEvent(4) のイベント化のみで extra 引数喪失。
6. 所持品追加: inv_result snapshot で呼出自体が無い。FUN_0047e090 取得 + FUN_00481c10(this, arg, b1, count, extra, b2, p1, p2, p3, b3, b4) の引数順・戻り値の格納点を喪失 (下書き InvAdd は count のみ記録)。
7. check (vt+0x35c) / arg 種別バイト読 (FUN_00401170): snapshot。正典は check 短絡の後でのみ種別を読み、種別読は武器分岐と装備分岐で最大2回。
8. 部品判定 (FUN_00474a80): part_is55 snapshot。正典はその場で object 有無 && 種別==0x55 を評価。
9. FUN_004e8650: pred8650 snapshot。正典は部品判定成立時のみ呼ぶ (戻り int、0 でイベント実行)。
10. プレイヤーイベント (DAT_0107a104->FUN_0077a330): 大域参照の間接呼出が単なるイベント化。
11. プロセス取得 (FUN_008d8520): process_present snapshot。正典は guard と update 対象として最大2回読む。
12. dead(0) (vt+0x22c) / this != DAT_0107a104 / FUN_00619b30: dead・is_player_ref・global_b30 の snapshot で短絡順序 (プロセス→dead→自己比較→大域述語) を喪失。
13. FUN_00493bb0 (flagF8): flag_f8 snapshot。正典は種別==40 のときだけバイトを読む。
14. entry(5) (vt+0x3b8) / FUN_0044ddc0: entry_present snapshot で引数5・戻りエントリの item 読 (+8) を喪失。
15. FUN_00619160 / FUN_00566950 (flag181): global_9160・flag181 snapshot。正典は entry 有りのときだけ 9160 を呼び、9160 真のときだけ flag181 を読む短絡 &&。
16. 装備呼出 FUN_00713470/FUN_007198e0: EquipA/B のイベント化で引数 (item, 1, 0, true, false, true) を喪失。
17. 末尾セル分離 (FUN_004de3f0): CellDetach イベント化でセル再読を喪失。
※ 計算自体 (分岐構造・定数 40/0x55/4/5/1/0) は下書きも正典と一致。差異は全て呼出の snapshot 化。

## 修正 (後継: vv-231/crate/src/m09.rs、ファイル粒度で m09 のみ書換、on_physics_move は下書きのまま温存)
- AddCtx/add_item を廃し、AddSeams trait の seam 呼出列として正典位置・順序・回数で再実装。inline ヘルパ (コンテナ取得の +0x30/+0x64、部品判定の 0x55、フラグ述語の !=0) は関数内で意味論を再現。inv_add は InvArgs で正典引数順を運び戻り値を返す。装備呼出は EquipArgs (item,1,0,true,false,true) を運ぶ。プロセス/セルの再読も明示。
- hold 残し: 無し (本体46行+プリアンブル全行を裏付け済み)。

## テスト実測 (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 修正形: 8 passed / 0 failed (tests/add_item.rs、ログ vv-231/test-fixed.log)
- mutant (スクラッチ vv-231/scratch/ でのみ適用、成果物ツリー未適用を grep で確認済):
  - mut-a (末尾 eval_changed 再評価を削除し snapshot 形に戻す): changed_flow FAILED (7 passed/1 failed)
  - mut-b (is_actor を1回評価にキャッシュ): is_actor_evaluated_twice + inv_args FAILED (6 passed/2 failed)
  - mut-c (プロセス読み直しを削除): process_branch FAILED (7 passed/1 failed)
  - ログ: vv-231/test-mut-{a,b,c}.log

# RA-234 独立再照合 STATUS — 004ee8a0 (add_item), 対象: VV-231 最終形

開始: 2026-12-08 17:02 JST

## 段階
- [x] バイナリ md5 確認: cca1519163124089e768cfe336c416a5 — 主張値と一致（自分で md5sum 実行）
- [x] 正典切り出し: f3blk_004e0000_o2.cpp の f3m_004ee8a0 ブロック = 24754〜25291行 = 全538行。本体 = 25245〜25290 = 46行（自計）。プリアンブル部分 = 24754〜25244 = 491行＋閉じ1行。inline ヘルパ8種を自読確認: FUN_0055d310（!base→0 / 0x1b→+0x30 / 0x2a,0x2b→+0x64 / 他→0）、FUN_008d6f30（cell 直接返し）、FUN_008d8520（process 直接返し）、FUN_00493bb0（flagF8!=0）、FUN_00566950（flag181!=0）、FUN_00474a80（object && type==0x55）、FUN_00401170（type バイト返し）、FUN_0044ddc0（item 返し）。isactor は virtual。
- [x] バイナリ照合（objdump 0x4ee8a0〜0x4eea75、自前 disasm を ra-234/disasm.txt に保存）: 正典と全点一致。base@+0x1c null検査→種別バイト movzbl @+4、cmp 0x1b→+0x30、sub 0x2a/cmp 1/ja→+0x64。他種別は関数終了。isactor vt+0x100 を 0x4ee8fc と 0x4ee96a の2回呼出。cell@+0x3c 直接 cmp（冒頭 guard）、FUN_004e6be0 は 0x4ee90a／0x4eea5c の2箇所のみ条件付き呼出。FUN_00518df0 (this,extra,4)。FUN_0047e090→FUN_00481c10（ecx=Inv、引数11個 push、戻り値を result スロットへ格納）。check vt+0x35c の後でのみ arg 種別バイト cmpb 0x28（読1回目）。part object@arg+0xa8 null検査→種別 cmpb 0x55。FUN_004e8650 は部品成立時のみ呼出、test eax で 0 のときのみ DAT_0107a104 を ecx に FUN_0077a330 呼出。process@+0x60 直接 cmp（guard）→dead vt+0x22c 引数0→this と DAT_0107a104 比較→FUN_00619b30 の短絡順。process@+0x60 再読→update vt+0x17c (arg,extra)。種別バイト cmpb 0x28（読2回目）→flagF8@+0xf8 cmpb 0。entry vt+0x3b8 引数5→null検査→FUN_00619160→真のときのみ flag181@+0x181 cmpb 0。装備: entry->item@+8 を読み (item,1,0,true,false,true) で FUN_00713470／FUN_007198e0。末尾: changedVal→FUN_004e6be0 2回目→偽なら cell@+0x3c 再読し FUN_004de3f0(this)。全比較は byte（movzbl/cmpb）等値のみで符号性不問。
- [x] 差異17件の要素単位裏付け: 全17件とも正典＋バイナリで実在を確認（詳細は最終判定に記載）。最終形 m09.rs の add_item は17件全てを正典位置・順序・回数・引数で復元していることを要素単位で確認。
- [x] 最終形（vv-231/crate）との比較: 完了（下記判定）
- [x] テスト再実行＋自作 mutant 弁別: 修正形は自分で再実行し 8 passed / 0 failed（ra-234/test-fixed.log、flock＋CARGO_BUILD_JOBS=2＋専用 CARGO_TARGET_DIR、終了後 target 削除済）。自作 mutant（ra-234/scratch/ のコピーのみ）: mut-ra1（コンテナ種別 0x2b を +0x64 分岐から落とす）→ no_container_stops_after_base_read FAILED（7 passed/1 failed）。mut-ra2（末尾の eval_changed 2回目を削除）→ changed_flow_two_evals_and_cell_reread FAILED（7 passed/1 failed）。弁別性あり。
- [x] 判定記録

## 訂正（判定とは別）
- VV-231 STATUS の行数記述「プリアンブル538行」は厳密には誤り: 538行はブロック全体（24754〜25291、本体46行を含む）の行数であり、プリアンブル部分のみは491行（＋名前空間閉じ1行）。「538＋46」ではない。本体の46行・全文読了という実質は正しい。

## 判定: PASS

根拠は要素トレース（正典本文46行＋プリアンブル inline ヘルパ8種＋バイナリ 0x4ee8a0〜0x4eea75 の自前逆アセンブル、全て自分で確認）。差異17件はいずれも下書き snapshot 化として実在し、最終形（vv-231/crate/src/m09.rs の add_item）は17件全てを復元している:

1. コンテナ取得: base 無し→無効、種別 0x1b→+0x30、0x2a/0x2b→+0x64、他→無効を関数内で再現（バイナリ movzbl/cmp/sub 0x2a/ja と一致）。呼出位置は arg 検査後1回。
2. is_actor: 変更検出の否定側と俳優分岐で独立に2回呼出（バイナリ vt+0x100 ×2）。
3. セル取得: 冒頭 guard と末尾分離前で最大2回読（+0x3c 直接読）。
4. FUN_004e6be0: 「!is_actor && セル有り」のときだけ1回目、「changedVal 真」のときだけ2回目（短絡位置一致）。
5. FUN_00518df0: notify4(extra) で extra を運び、種別4は seam 側で固定（バイナリ push 4 と一致）。
6. 所持品追加: get_inventory の後に inv_add(InvArgs{b1,count,extra,b2,p1,p2,p3,b3,b4}) を呼び、戻り値を result2 に格納（バイナリの push 列・戻り値格納と一致）。
7. check／種別バイト読: check 短絡の後でのみ読み、武器分岐と装備分岐で最大2回（cmpb 0x28 ×2）。
8. 部品判定: part_object_type()==Some(0x55) で object 有無 && 種別==0x55 をその場で評価（object@+0xa8、cmpb 0x55）。
9. FUN_004e8650: 部品成立時のみ呼出、戻り値==0 で次へ進む（canon の ! 呼び出しと等価）。
10. プレイヤーイベント: player_event() として大域参照経由の呼出位置に配置（バイナリ: DAT_0107a104 を ecx にロードして呼出）。
11. プロセス取得: guard と update 直前で最大2回読（+0x60 直接読 ×2）。
12. 短絡順序: process → dead(0) → this!=大域 → FUN_00619b30 の順・否定極性とも一致。
13. FUN_00493bb0: 種別==40 のときだけ flag_f8 を読み、==0 で通過（canon !FUN_00493bb0 ⇔ flagF8==0）。
14. entry(5)／FUN_0044ddc0: entry_item(5) がエントリの item トークンを返す形で引数5・null検査・item 読を保持。
15. FUN_00619160／FUN_00566950: global_9160() && flag181()!=0 の短絡 &&（バイナリ: 9160 偽なら flag181 バイトを読まない）。
16. 装備呼出: EquipArgs{item,1,0,true,false,true} を equip_a/equip_b 両方へ（バイナリ push 列と一致）。
17. 末尾セル分離: changedVal && !eval_changed() のときに cell を再読してから cell_detach（バイナリ +0x3c 再読→FUN_004de3f0(this)）。

注記（MISMATCH ではない）: entry の item 読（+8）はバイナリでは装備呼出直前に行われるが、最終形では entry_item(5) の戻り値として entry 取得時点で得られる。純粋なフィールド読で副作用がなく、他の seam の呼出順序・回数には影響しないため計算トレースとして等価と判定した。

テスト実測（自分で再実行）: 修正形 8 passed / 0 failed。自作 mutant 2種はいずれも弁別失敗（上記）。判定根拠はテストではなく要素トレースに置く。

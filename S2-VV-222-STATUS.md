# VV-222 STATUS — 004ef9b0 (f3blk_004e0000_o2.cpp) — 完了
開始: 2026-12-08 16:44 JST / 完了: 同日
バイナリ md5: cca1519163124089e768cfe336c416a5 自分で確認・一致
正典: f3blk_004e0000_o2.cpp 行43069–43217 (149行、自分で切り出し vv-222/canon_004ef9b0.txt)
バイナリ裏付け: objdump 0x4ef9b0–0x4efb28。Call1D0 (vtable+0x1d0) は最大5回、FUN_004d5230/FUN_004da900/FUN_0040d9a0/FUN_006bd950 (tail jmp)、vtable+0xe8/+0xdc、定数1、kind 比較は 0x0107164c/0x01071654 の格納値との cmp (両者とも .data の BSS 領域＝ファイルバイト無し・実行時値)、GetFirstPos/GetNext のインライン展開 (符号なし jb/jae、KeyToHashIndex は vtable+4) を全て確認。正典本文とバイナリは一致。

## 差異 (VV-189 mismatch を自分で裏付け、全て実在)
- D1 マップ走査の snapshot 化: 下書きは &[Option<(key,val)>] スライス順走査。正典は GetFirstPos (バケット符号なし順) / GetNext (チェーン→切れたら KeyToHashIndex 仮想呼出で次バケット、位置は本体処理前に前進)。
- D2 Call1D0 の snapshot 化: 下書きは key.res を1回読み再利用。正典は判定(#1)・比較(#2)・o1取得(#3)・e8引数(#4)・dc引数(#5) で最大5回再評価。
- D3 FUN_004d5230 の snapshot 化: 下書きは y_inner 欄。正典は #1 成功後に呼び、y有→y->unkA0->unk10、y無→0。
- D4 FUN_004da900 の snapshot 化: 下書きは sub_lookup 欄。正典は skip 判定後に (key,val) で呼び、null→continue。
- D5 e8/dc の受け手・引数: 下書きは call_e8:{res.unk18} / call_dc:{ebp}:1 のログのみ。正典は e8 受け手=#3 の unk18 (ポインタ)、引数=#4 の戻り自体。dc 受け手=検索結果、引数=#5 の戻り自体と定数1。
- D6 kind 定数の snapshot 化: 下書きは関数引数 kind_a/kind_b。正典は組ごとに 0x0107164c/0x01071654 の格納値を読み、短絡 OR (一致時は第2を読まない)。
- D7 key/val null ガード: 下書きはエントリ Option の有無。正典は GetNext 後に key&&val を個別判定。
- D8 map_clear は正典も末尾で無条件 (空マップでも) — ここは下書きと一致、seam 呼出として保持。

## 修正 (後継コピー vv-222/crate、下書き無編集、ファイル粒度)
- m04.rs の sweep_map 一式を書き起こし: Map45/MapItem45 に GetFirstPos/GetNext を正典インライン定義通り転写、被呼出群＋大域値を SweepEnv seam とし正典位置で呼ぶ。MapOwner から res/sub_lookup/y_inner 欄を除去。
- 既知のモデル化1点 (hold ではない): Call1D0 の戻りが null の箇所で正典が ->unk18 を参照する経路 (#2/#3) は未定義動作 (一致対象外の standing rule) のため 0 としてモデル化し、コードに明記。

## テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後 target 削除済)
- 修正形: 19 passed / 0 failed (うち ef9b0 新規9件)。ログ vv-222/test-fixed.log
- mutant (scratch コピーのみ): A=Call1D0 #2 を #1 で代用 → 16 passed/3 failed。B=e8 引数を #3 で代用 → 16/3 failed。C=key!=val ガード除去 → 18/1 failed。D=kind_a をループ前に1回だけ読む → 12/7 failed。全て弁別性あり。ログ vv-222/test-mut{A,B,C,D}.log
- 台帳フリップなし、PC 未接触、鍵素材未接触。再照合は RA レーン担当。

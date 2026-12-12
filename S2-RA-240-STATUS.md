# S2-RA-240 STATUS

対象: f3blk_004e0000_o2.cpp 行 004f19a0 (load_ref、正典本文131行) に対する VV-233 修正の独立再照合
レーン: RA-240（判定者≠実装者。VV-189／VV-233 の記録は主張として扱い、全要素を正典＋バイナリで自己裏付け）

## 判定: PASS

## 前提確認（自己実測）
- バイナリ md5: cca1519163124089e768cfe336c416a5（指定値と一致、~/workspace/openfallout3/work/p3/Fallout3.exe）。
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、プリアンブル 22346〜22628 行（283行）と本文 22629〜22759 行（131行）を自分で切り出して読了。プリアンブルの所在列（LoadForm describe vslot 0x130／type+4、LoadRecord id+0・flags0+5・version+9、LoadManager record+0x84・version+0x80・position+0x14、LoadObject isActor vslot 0x100・reset 0x1cc・actorState 0x21c・formFlags+8・base+0x1c・scale+0x38・extra+0x40・light+0x5c、inline FUN_00440da0=(formFlags>>11)&1／FUN_00440d80=(formFlags>>5)&1、Container()）は実在を確認。
- バイナリ逆アセンブル: objdump 0x4f19a0〜0x4f1db8（ra-240/disasm.txt、自己生成）。PE セクション: .rdata VA 0xd9b000／file off 0x999a00（VA→off = VA−0x401600）。

## 要素トレース（正典⇔バイナリ⇔後継 lib.rs）
1. 書式文字列（.rdata 実バイトを LE デコードで自己取得、正典・後継定数と完全一致）:
   - HDR_REC VA 0xdb6120 (off 0x9b4b20)、HDR_NOREC VA 0xdb60b0 (off 0x9b4ab0)、OVER_REC VA 0xdb5f90 (off 0x9b4990)、UNDER_REC VA 0xdb5f08 (off 0x9b4908)、OVER_NOREC VA 0xdb5ea8 (off 0x9b48a8)、UNDER_NOREC VA 0xdb5e48 (off 0x9b4848)、ファイル名 VA 0xdcebd0 (off 0x9cd5d0) = "c:\_Fallout3\Platforms\Common\Code\Fallout Shared\TESObjectREFR.cpp"。7種全て文字列内容まで一致。
2. 書式呼出の全引数（バイナリ push 列で自己確認）:
   - HeaderBadRec (0x4f1a21〜0x4f1a54): FUN_00455190(record->id) → flags語 = mov 0x5(%edi)（*(u32*)&record->flags0）、version = movzbl 0x9(%edi)、describe = vslot 0x130 呼出結果、id = (%edi)、push 0xac3、push 0xdcebd0、push 0xdb6120 → FUN_00887da0、後始末 0x1c（7引数）。後継 Report::HeaderBadRec の値・順序・取得元と一致。
   - HeaderBadNoRec (0x4f1a5e〜): version = movzbl 0x80(%eax)（管理側 Version()）、0xac3、ファイル名、0xdb60b0、後始末 0x10（4引数）。一致。
   - 末尾 Rec over (0x4f1cc3〜): 書式 0xdb5f90、差分 = end−limit（sub 列）、0xb42、id、describe（vslot 0x130）、version(+9)、flags語(+5)、後始末 0x20（8引数）。under (0x4f1d0b〜): 書式 0xdb5f08、差分 = limit−end。同様に一致。
   - 末尾 NoRec over (0x4f1d5d〜): 書式 0xdb5ea8、差分、ファイル名、0xb42、Version()（movzbl 0x80）、後始末 0x14（5引数）。under: 書式 0xdb5e48。同様に一致。
   - 行番号即値: push 0xac3（2箇所）／push 0xb42（4箇所）をバイナリで確認。
3. 呼出回数・位置・符号なし比較:
   - FUN_006daa00（buffer 判定）: 冒頭 0x4f19e9 と末尾 0x4f1c82 の2回、独立。後継も2回。
   - ヘッダ読取 FUN_006db490(&hdr,4) 0x4f1a03、cmp 0x424c4f4b。start の Position 読取（mov 0x14(%ecx)）は 0x4f1a7d〜でヘッダ読取・報告ブロックの後、長さ読取 FUN_006db490(&len,2) の前。後継の start 取得時点と一致。
   - isActor (vslot 0x100) 呼出箇所はバイナリで5箇所（0x4f19ba 冒頭、0x4f1aea Container 内 actorState ゲート、0x4f1b19 actor2、0x4f1b6b ExtraLoad2 短絡、0x4f1b93 件数A ゲート）＝正典5箇所と一致。後継は都度呼出（snapshot なし）。
   - GetRecord（record フィールド +0x84 読取）: ヘッダ時 0x4f1a17 と末尾 0x4f1c95 の2回再取得。後継も2回。
   - Version 比較: extraFlags 判定は cmp %bl(0x43), 0x80(%ecx) + jae（符号なし）、scale ゲートは cmp + jb（符号なし）。後継は u8 の </>=（符号なし）で一致。Version は都度バイト読取。
   - 末尾: end = Position（0x4f1c9d）、limit = lea (start+length)（u32 wrap）、cmp end,limit + jbe／jae（符号なし）。record 存在時は FUN_00455190 を比較前 0x4f1ca6 で無条件呼出、describe は over／under 分岐内のみ。後継は wrapping_add／wrapping_sub＋u32 比較、検索無条件・describe 条件付きで一致。
   - Container: base = 0x1c(%esi) の null 検査（0x4f1ac7）、type バイト +4、27→+0x30、(type−42)<=1 を ja（符号なし）で 42/43→+0x64、結果の null 検査。後継 container_offset（None→None、27→0x30、42/43→0x64、他→None）と一致。
   - light: flds 0xdb7260（.rdata off 0x9b5c60、LE バイト ffff7fff = f32 bits 0xff7fffff = −FLT_MAX）→ light+8 (c)、続いて +4 (b)=0、+0 (a)=0 の順。後継 LIGHT_DEFAULT = f32::from_bits(0xff7fffff)、格納順 c→b→a で一致。
   - その他: reset は bit11 先行・bit5 短絡（shr 0xb→shr 0x5）、vslot 0x1cc 引数 (0,true)。ExtraLoad1 は or で flags|more。ExtraLoad2 は (flags&extraFlags) 成立時に isActor を呼ばない短絡（test+jne 0x4f1b63）。件数読取 FUN_00454340(&count,2) は A（flags&0x10000000 && !isActor 内）・B（flags&4 常時）とも count=0 でも読取実行、格納先は自前バッファ。scale 読取 FUN_00454340 は +0x38（scale フィールド自体）へ格納し FUN_004ebb30(scale)。追加データ述語 FUN_0040baf0(8) → FUN_00410c10／FUN_00410bb0。いずれも後継と一致。

## テスト再実行（自己実測）
- 条件: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/ra-240/target（終了後削除済み）、cargo 1.99.1。
- 結果: 12 passed / 0 failed（統合テスト12件、ユニット0、doc0）。VV-233 の申告と一致。

## 自作 mutant 弁別（ra-240/scratch 側コピーのみ、成果物無編集）
- mutA: 末尾のフォーム検索を比較後（end!=limit 時のみ）へ移動 → 11 passed / 1 failed（final_equal_still_looks_up_form_but_no_describe_no_report）。弁別済み。
- mutB: start をヘッダ読取前に取得 → 10 passed / 2 failed（start_position_taken_after_header_read、full_order_trace）。弁別済み。
- mutC: HeaderBadRec の version を record->version でなく管理側 Version() から取得 → 11 passed / 1 failed（header_bad_rec_carries_all_format_args）。弁別済み。

## 記録訂正
- なし。VV-233 の差異6群・所在列・テスト申告（12 passed／0 failed、mutant 3種）は全て自己裏付けで正しいことを確認した。なお末尾ブロックでバイナリは record フィールド読取（0x4f1c95）を end 読取（0x4f1c9d）より先に行うが、間に呼出はなく値・副作用は正典順（end→GetRecord）と等価であり差異ではない。
- 台帳フリップなし。PC 不使用。作業物は ~/workspace/openfallout3/ra-240/（disasm.txt、scratch/）。

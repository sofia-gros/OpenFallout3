# S2-RA-244 STATUS (独立再照合: f3blk_004e0000_o2.cpp 行 004ee000 activate / VV-217 修正)

- 実施: 2026-12-08 JST、レーン RA-244（判定者≠実装者。VV-189／VV-192／VV-217 の記録は主張として扱い、全て正典＋バイナリで自己裏付け）
- バイナリ: ~/workspace/openfallout3/work/p3/Fallout3.exe、md5 自認 = cca1519163124089e768cfe336c416a5（期待値と一致）✓
- 正典: f3blk_004e0000_o2.cpp:25472..25654 を自分で切り出し（ra-244/scratch/canon_004ee000.txt、183 行、プリアンブル含む）。本体 25552..25652 = 101 行を実測確認。
- バイナリ命令列: objdump 0x4ee000..0x4ee3c0 を自分で精読（ra-244/scratch/disasm.txt）。PE セクション写像: .text VA 0x401000/off 0x400、.rdata VA 0xd9b000/off 0x999a00、.data VA 0xf46000/off 0xb44200。
- 台帳フリップなし。PC 未使用。鍵素材未接触。/tmp 不使用。作業は ~/workspace/openfallout3/ra-244/ 配下。

## 判定: PASS

VV-217 後継（vv-217/crate/src/m05b.rs、ActSeams トレイト＋activate）の全要素が正典本文とバイナリ命令列に一致する。差異 12 件はいずれも実在し（下書き m05b.rs の BaseKind／linked_result／ActivatorInfo snapshot／log 化を実物で確認、例: 下書き 148-149 行のテレポート部は activator の knocked snapshot 再利用）、後継で全て正典位置の seam 呼出に戻っている。

## 要素単位の根拠（バイナリ VA で裏付け）

1. head: 0x4ee032 で base（[esi+0x1c]）を 1 回ロードし 0x1071698／0x107169c と比較（form_a 一致時は第2比較を skip＝後継の `||` 短絡と一致）。0x4ee04e で FUN_0040c8d0 呼出、非 NULL なら 0x4ee030 へ tail-loop（再帰の末尾呼出最適化）。後継の linked_activate seam（引数素通し）＋flag 格納 skip はこの意味論と一致。
2. bUnconscious: flag758=false 格納は 0x4ee05f（連鎖の前）。IsActor は vtbl+0x100（0x4ee06a）、process は [edi+0x60] を 1 回ロード（0x4ee078）、detection は [ecx+0x28]==0（0x4ee07f）、GetKnockedState は vtbl+0x608（0x4ee087）で ==4。後継の短絡順・process 1 回ロードと一致。
3. プレイヤーブロック: FUN_0061aab0（0x4ee0a1）→true 復帰。unk5a8/unk5aa は player 大域を再ロードして個別読取（0x4ee0b0/0x4ee0b6）。IsInCombatOrSneaking は vtbl+0x1a0・引数 0（0x4ee0c7）、FUN_006f5f50(this=esi)（0x4ee0dc）。msg1: flds [0xdbcbd0]（=2.0f）＋ [0xf65400] のポインタ＋ 0,0,0 push → FUN_0061b850(msg1,0,0,0,2.0f)（0x4ee0fc）→true。後継の引数実体（Msg::ChildrenCannotUse, 0, Icon::None, 0, 2.0）と一致。
4. 永続ロック: flags08>>0x17 &1（0x4ee10e）、self IsActor vtbl+0x100（0x4ee118）、非アクターで true 復帰。後継は self_flags08 読取＋self_is_actor seam で再構成し一致。
5. 型 0x1c ゲート: base 再ロード（0x4ee126）、型バイト cmp 0x1c（0x4ee129）、activator 非 NULL→IsActor→FUN_004e9a10（0x4ee145）先頭バイト 0 で false 復帰。呼出順・位置とも後継と一致。
6. プレイヤー第2ゲート: FUN_004e9a10 の 2 回目呼出が独立位置に実在（0x4ee15d）。型バイトは [ecx+4] を 1 回ロード（0x4ee16a）し 0x23／0x16 と連続比較（レジスタ再利用）。後継は name を 2 回目として再呼出し、form_type 1 回で両比較——バイナリ通り。
7. IsDisabledActivation: base 再ロード（0x4ee179）、型==0x1c のときだけ flags08 & 0x100 を test（0x4ee182）という inline 短絡が実在。後継の inline 展開と一致。
8. cb10/cac0: FUN_0040cb10（0x4ee195）、FUN_0040cac0(activator)（0x4ee1a1）は int 戻りを test eax で ==0 判定。msg2: flds 2.0f、icon 0xdce658 を即値 push、msg は [0xf62e5c] → FUN_0061b850(msg2,0,icon,0,2.0f)（0x4ee1c9）→false。後継と一致。
9. 本体ブロック: FUN_006193c0()==this（0x4ee201/206）。報告部は下記「バイナリ優先2件」参照。FUN_0040baf0(1)（0x4ee267）、FUN_00410bb0(2)（0x4ee274）、FUN_00410c70(activator)（0x4ee27c）、カウンタ囲み＋FUN_004e6c50（0x4ee297）、flag 再読（0x4ee2a2 cmpb [0x1071758]）の上で FUN_006f9c00(this,object,count,true)（0x4ee2c9）、return は flag の再読値（0x4ee2ce mov [0x1071758],%al）。後継と全て一致。
10. 末尾: FUN_0040d000(this,activator)（0x4ee2dc、stack 引数順 esi→edi）、FUN_0040a3f0(0x7c)（0x4ee2e1）。switch は base 再ロード（0x4ee2ea）＋ジャンプ表（表 0x4ee3b8／索引 0x4ee3c8 を自分でデコード）: 0x20/0x21/0x22/0x25→false 復帰（0x4ee1d1）、0x30→true（0x4ee3ae）、0x1c→0x4ee307（テレポート後 default へ fallthrough）、他→default（0x4ee347）。後継の match と一致。
11. テレポート: FUN_0040aac0（0x4ee309）、activator==player 大域比較の後、**プレイヤー大域**の [eax+0x60] を NULL チェックなしでロード（0x4ee31d）し GetKnockedState（vtbl+0x608）!=4 で進行。FUN_00423840（0x4ee331）、cell の [eax+0x24]&1（0x4ee33a）、FUN_004d3740（0x4ee342）。後継は player_process（非 Option）＋process_knocked の新規 seam で再構成し、下書きの activator knocked 再利用とは異なる正しい形。一致。
12. default: FUN_004ed0d0(activator)（0x4ee34a）、base はこの位置で再ロード（0x4ee35d）、Activate は vtbl+0x124（0x4ee362）で引数 (this, activator, abFlag, object, count)。成功時 FUN_006f9c00(...,false)（0x4ee392）、activator!=player で player の FUN_007705f0(activator)（0x4ee3a1、ecx=player 大域）、flag758=true 格納は notify 群の後（0x4ee3a7）。後継と一致。
- 差異なし骨格（flag=false 位置、分岐順序、カウンタ囲み、return 時 flag 再読、0x1c fallthrough、flag=true が notify 後）も後継で保持されていることを命令列と対照して確認。

## バイナリ優先 2 件の自己裏付け

- sprintf 評価順: 報告部で最初の FUN_004526e0 呼出（0x4ee223）の引数は self の base（0x4ee20a で [esi+0x1c] をロードし 0x4ee21e で push）。2 回目（0x4ee232）の引数は activator の base（0x4ee211 で [edi+0x1c] をロードし stack 経由で再ロード）。よって評価順は self 側が先。一方 sprintf（0xc00b80）への積み順は (buffer, format=0xdce640, activator名, 型名, self名) で引数位置は正典通り。VV-217 の主張・後継の実装（self_name を先に評価し report(act_name, type_name, self_name)）と一致。
- getter の seam 回数モデル: **正当と判定**。GetBaseForm／GetFormType／GetCurrentProcess はバイナリでは呼出命令を持たない純粋フィールドロードであり、呼出トレース上そもそも「呼出」は存在しない。トレース観点で意味を持つのはロード回数（介在呼出によるフィールド変化の観測可能性）だけであり、後継はバイナリのロード回数に全位置で一致する: self base は head 1（0x4ee032）／gate1c 1（0x4ee126）／gate2 1（0x4ee167、型バイト 1 回を 0x23・0x16 両比較で再利用）／disabled 1（0x4ee179）／報告 1（0x4ee20a、型名引きと self 名で共用、activator base は別途 1 回 0x4ee211）／switch 1（0x4ee2ea）／default 1（0x4ee35d の再ロード）。process ロードも unconscious 1 回（[edi+0x60]）／teleport 1 回（player 大域 [eax+0x60]）で一致。正典本文の再記述回数（head の二重記述等）よりバイナリが勝つという扱いは正しい。

## 定数・文字列の自己再確認（ファイルオフセット＋実バイト）

- 2.0f: VA 0xdbcbd0／fileoff 0x9bb5d0／LE `00000040` = 2.0 ✓
- msg1: ポインタ変数 VA 0xf65400／fileoff 0xb63600 → 0x00df934c → "Children cannot use that." ✓（変数の指す先まで辿って実物確認）
- msg2: ポインタ変数 VA 0xf62e5c／fileoff 0xb6105c → 0x00df22fc → "This object is activated from somewhere else." ✓
- icon: VA 0xdce658／fileoff 0x9cd058 → "Interface\Icons\Message Icons\glow_message_vaultboy_thinking.dds" ✓
- format: VA 0xdce640／fileoff 0x9cd040 → "'%s' activated %s '%s'" ✓
- 型名表: VA 0xf4a74c、stride 12（命令列でも lea (%ecx,%ecx,2)＋[table+idx*4] で 12 バイト stride を確認）。0x1c→"DOOR"、0x23→"PWAT"、0x16→"TACT"、0x30→"IDLM" を実バイトで確認 ✓
- カウンタ比較の符号性: 0x4ee281 `cmpl $5, 0x1071754` ＋ 0x4ee288 `jge`（0x7d、符号付き）✓。後継の i32 `< 5` と一致。

## テスト再実行（自己実測）

- 後継コピー（ra-244/scratch/crate-fixed）を flock -w 1800 ~/workspace/openfallout3/.cargo-build.lock ＋ CARGO_BUILD_JOBS=2 ＋ 専用 CARGO_TARGET_DIR で実行: **10 passed / 0 failed**（VV-217 申告と一致）。target は終了後削除済。
- 自作 mutant-d（activate_default の flag758=true 格納を notify 群の前に移動＝骨格要素の順序破壊、スクラッチ側コピーのみ）: **9 passed / 1 failed**（default_activate_success_order が失敗）——弁別確認済。
- VV-217 の mutant a/b/c ログも実在を確認（各 9 passed / 1 failed、失敗テストは申告通り block_report_order_and_flag_reread／type1c_gate_and_second_name_call／block_report_order_and_flag_reread）。

## 記録訂正

- なし。VV-217 の記録（所在・行数・定数・評価順・テスト申告）は自分の実測と全て一致した。VV-192 の「184 行」はブロック 183 行の概数として妥当（VV-217 の訂正通り）。

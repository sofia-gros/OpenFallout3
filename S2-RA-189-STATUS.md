# RA-189 STATUS
開始 2026-12-08 13:18 JST
対象: f3blk_00420000_o2.cpp 00425190 の1行 (assign_node 同値時扱い)
被検証: vv-176/crate (VV-176修正後)
状態: 検証開始
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 一致
- セッタ 0x8e9650 自分で逆アセンブル済 (objdump): cmp 0x8e965b / je 0x8e965d->0x8e968a エピローグ, dec/store/inc なし確認中
- diff vv-169 vs vv-176: row_d.rs (doc2行+else除去) と tests 2件追加のみ、他バイト同一を確認
## 判定: PASS (00425190 の1行) — COMPLETE 2026-12-08
- バイナリ (md5 自分で確認 cca1519163124089e768cfe336c416a5): セッタ 0x8e9650 自分で逆アセンブル (ra-189/disasm_setter.txt)。0x8e9659 edi=*(esi) 旧値, 0x8e965b cmp edi,ebx, 0x8e965d je 0x8e968a エピローグ (pop edi/mov eax,esi/pop esi/pop ebx/ret 4)。同値時は dec・store・inc のいずれも実行されず、他の状態変更もなし = 完全 no-op。非同値: dec [0xd9b064] 0x8e9667, 0到達で DeleteThis vcall 0x8e9671-78, store 0x8e967c, inc [0xd9b068] 0x8e9684。
- 正典: f3blk_00420000_o2.cpp:16172 `if (obj != p) { Dec; obj=p; Inc; }` 全体が同値時スキップ。00425190 名前空間側 NodePtr (宣言 :41803, operator= も if(old!=p)) とも一致。
- diff (自分で実行): vv-169→vv-176 は row_d.rs の doc 2行追加＋同値時 else{state.node=Some(new_node)} 除去 と tests/discriminating.rs の新規テスト2件のみ。他ファイル・非同値 dec→store→inc/DeleteThis ブロックはバイト同一。RA-183 PASS の他8行は不変として扱える根拠を確認。
- 修正形 assign_node: old_id!=new_id のときのみ dec→store→inc、同値時は完全に無動作で既存 NodeModel を無変更保持。モデル等価性も妥当 (セッタ自体に attached/child/name はなく、それらは保持 NodeModel 内にあるため「保持モデル無変更」が正確な対応)。
- 自走テスト (ra-189/check に vv-176 コピー＋自作テスト3件, flock -w 1800, CARGO_BUILD_JOBS=2, 専用 target・使用後削除, ログ ra-189/test.log 実読): RA-183 反例 (id1, attached=[(0,1)], child=Some(3), name="held", count3 で保持→同一エントリ "Bip1" 非マッチで再 adopt) → attached・child・name・count 全て不変, deleted 空, 新規ノード生成なし。Notify は保持 child 経由で (55,"held") 発火。自作非同値回帰 (id9 count1→dec 0 で deleted=[9], id1 は 3→4) も通過。継承スイート 23 passed/0 failed、自作 3 passed/0 failed。
- verdict: ra-189/verdicts.tsv に PASS を記録。台帳フリップなし、PC 未接触、コード編集なし (被検証ツリー無変更)。

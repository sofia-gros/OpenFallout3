# S2-VV-220 STATUS (f3blk_004e0000_o2.cpp 行 004ef270 専任)

- 開始: 2026-12-08 16:44 JST
- 担当: 004ef270 のみ (VV-189 mismatch / VV-192 hold)
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 (~/workspace/openfallout3/work/p3/Fallout3.exe、期待値と一致) ✓
- 後継コピー: ~/workspace/openfallout3/vv-220/crate/ (ファイル粒度: 対象ファイル m03.rs の後継のみ。下書きツリー無編集)
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。再照合は別 RA レーン担当。

## 段階
- [x] バイナリ md5 確認
- [x] VV-189 根拠確認 (verdicts.tsv 行260)
- [x] 正典本文切り出し (f3blk_004e0000_o2.cpp 行45200–45344 = 145行、関数本体 45319–45343)
- [x] バイナリ 0x004ef270 逆アセンブル照合 (0x4ef270–0x4ef348)
- [x] 下書き m03.rs::update_tree と要素単位比較 → 差異列挙 (下記)
- [x] 後継修正 + テスト + mutant → 完了 2026-12-08

## 差異の列挙 (下書き update_tree 対 正典+バイナリ)
1. **入口の null ガード欠落**: 正典/バイナリは obj==null で即 false。下書きは &KindNode で表現不能だった。
2. **IsKindOf/GetRTTI の snapshot 化** (VV-189 主張と一致): 下書きは is_kind: bool 入力。正典は仮想 GetRTTI (vtable+0x08) を1回呼び、戻りの base 連鎖 (+0x04) を比較先と順に照合し、null 終端で不一致。呼出の位置・回数・走査順序が下書きに無い。
3. **フォーム解決呼出の snapshot 化**: 下書きは form: Option<FormInfo> 入力 (呼出済みの結果)。正典は IsKindOf 一致後に限り、大域ポインタ (0x0106cdcc) 経由でキー keyB0 (+0xb0) を渡して1回呼ぶ (call 0x0043c570)。不一致時に呼出が起きないこと、キー値、呼出順序 (detach の後) が下書きに無い。
4. **Length の strlen 意味論の欠落**: len38==0xffff 時、正典/バイナリは str34 をバイト走査する strlen。下書きは文字列全体の長さ (text.len()) を使い、先頭/途中に NUL がある場合に diverge する。
5. **IsNode の snapshot 化**: 下書きは as_node: Option 入力。正典は非 null の子ごとに仮想 IsNode (vtable+0x0c) を1回呼び、その戻りで再帰を決める。呼出回数 (null 子では呼ばれない) が下書きに無い。
6. **子走査の再読欠落**: バイナリは sizeA6 と childrenA0 を各反復で再読する (jb/jbe = unsigned 比較)。下書きは Vec イテレータで開始時点の長さ・要素列に固定される。
7. 一致していた要素 (差異なし): detach (引数 true,true) → form 解決 → form 非 null → Length 非ゼロ → countA8 非ゼロの短絡順序、v150(0) → 本体更新の順序と result=true 化、再帰結果の破棄、子を添字順に辿る順序、countA8/sizeA6 の u16 幅。
8. 正典本文側の誤り (バイナリ優先で不採用): 比較先アドレス (本文 DAT_0126a0a8 → 実 0x0116d6ec)、detach 呼出先名 (本文 FUN_00c69ee0 → 実呼出先 0x008d7720)。移植コードには逆コンパイラ由来識別子を使わず、比較先は定数 TARGET_RTTI_ID として即値で裏付けた。

## 修正内容 (後継: vv-220/crate/src/m03.rs の update_tree のみ。他関数は同一振る舞いで転写)
- 引数を Option<&mut KindNode> とし null → 即 false を復元。
- KindNode から is_kind/form 入力を廃し、rtti (GetRTTI 戻り値の連鎖) と key_b0 を保持。update_tree が正典位置で get_rtti イベントを1回発し、base 連鎖を TARGET_RTTI_ID (0x0116d6ec) と順に照合する IsKindOf を実行。
- フォーム解決を lookup seam (&mut dyn FnMut(u32) -> Option<FormInfo>) として detach の直後に key_b0 で1回だけ呼出。不一致時・null obj 時は呼ばれない。
- form_length を strlen 意味論に修正 (NUL バイトで停止)。text None 時は 0 (バグ修正済み特殊扱い、上記参照)。
- 子走査を添字ループに変更し、反復ごとに children.len() と要素を読み直す。非 null 子ごとに is_node イベント (IsNode 呼出) を発し、戻りがノードのときだけ再帰、結果は破棄。
- フォームのクリアは FormInfo::clear (仮想 +0x150 相当) として form_clear イベント、本体更新は update イベントで順序維持。

## テスト実測 (flock -w 1800 ~/workspace/.cargo-build.lock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 修正形: **25 passed / 0 failed** (cargo test 全体。内訳: 移植した既存テスト16件 + 004ef270 新規9件)。ログ: vv-220/test-fixed.log
- mutant (スクラッチ側 vv-220/scratch/ でのみ適用、成果物ツリーへの未適用を grep で確認済):
  - mutant-a (RTTI 走査を先頭のみ照合に戻す): ef270_kind_match_in_base_of_chain FAILED (0 passed/1 failed) — 弁別確認
  - mutant-b (Length を全体長に戻す): ef270_zero_length_and_strlen_nul_forms_do_not_update FAILED — 弁別確認
  - mutant-c (IsNode seam 呼出を削除し snapshot 化): ef270_is_node_called_per_non_null_child_and_result_discarded FAILED — 弁別確認
  - ログ: vv-220/test-mutant-{a,b,c}.log

## hold
- なし (本行は全要素を裏付け・修正できた)。strlen(NULL) のクラッシュ再現のみバグ修正済み特殊扱いとして非再現 (上記)。
- 台帳フリップなし。再照合は別 RA レーン担当。

## バイナリ裏付け (正典本文と食い違う場合はバイナリ優先)
- 入口: esi=引数、test esi,esi → null なら al=0 で即 return (0x4ef275-7c)
- GetRTTI: vtable+0x08 を1回呼出 (0x4ef27d-88)、戻り null なら子走査へ (je 0x4ef309)
- RTTI 走査: cmp eax,0x0116d6ec (0x4ef290、命令即値バイト 3d ec d6 16 01 = ファイルオフセット 0xee690、LE デコード 0x0116d6ec)、不一致なら +0x04 の base を辿り null で終了
  - ※正典本文の比較先 DAT_0126a0a8 はバイナリと食い違う (0x126a0a8 は .reloc 内)。バイナリの 0x0116d6ec (.data BSS 内、実行時構築 RTTI) が正。
- detach 呼出: call 0x008d7720 (0x4ef2a5、push 1, push 1, push esi = (obj,true,true))
  - ※正典本文の FUN_00c69ee0 はバイナリと食い違う (0xc69ee0 は関数途中)。実呼出先は 0x008d7720 (他正典ファイルでも同アドレスが (node,1,1) で呼ばれる)。
- form 解決: eax=[esi+0xb0] (keyB0)、ecx=[0x0106cdcc] (大域ポインタ)、call 0x0043c570 (0x4ef2aa-ba)。null なら子走査へ
- Length: movzwl [form+0x38]、==0xffff なら [form+0x34] を strlen (バイト走査、0x4ef2ce-dd)、他は len38 そのもの。結果 0 なら子走査へ
- countA8: cmpw $0,[esi+0xa8]、0 なら子走査へ (0x4ef2e8-f0)
- 本体: vtable+0x150 を引数 0 で呼出 (0x4ef2f2-fe)、call 0x004e92b0 (0x4ef302)、bl=1 (result=true)
- 子走査: edi=0、sizeA6 ([esi+0xa6]) はループ条件と各反復末尾で再読 (0x4ef30b / 0x4ef335)、childrenA0 ([esi+0xa0]) も各反復で再読 (0x4ef314)。子 null チェック後に vtable+0x0c (IsNode) を呼出 (0x4ef321-26)、非 null なら再帰 (戻り値は破棄、bl に触れない)。比較は jb/jbe = unsigned
- strlen(NULL) ケース: form の len38==0xffff かつ str34==null はバイナリでは null 参照でクラッシュする。正典のバグ (クラッシュ類) であり Rust では再現せず長さ 0 として扱う (バグ修正済み特殊扱い、差異には数えない)

# S2-RA-228 STATUS — 独立再照合 f3blk_004e0000_o2.cpp 行 004efec0 (say_topic)

- 開始: 2026-12-08 16:59 JST / 完了: 2026-12-08 17:2x JST
- 判定者: RA-228（実装者 VV-232・前任 VV-189/VV-192 とは独立。全記録は主張として扱い、正典＋バイナリで自ら裏付け）
- 対象最終形: ~/workspace/openfallout3/vv-232/crate（src/lib.rs 175行, tests/say_topic.rs 421行）
- バイナリ: ~/workspace/openfallout3/work/p3/Fallout3.exe
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 （指定値と一致）
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、正典本文 35982–36016行、プリアンブル 35603行〜（namespace f3_4efec0）

## 判定: PASS

## バイナリ裏付け（objdump 0x4efec0–0x4f01a7、自測）
- 全体フラグ: 冒頭で ds:0xf5e380 を読み保存し `mov DWORD PTR ds:0xf5e380,0x7fffffff`（0x4efee4）。末尾は vd0（slot 0xd0, push 1）→保存値復元→Manager FUN_0078c970 の順で全経路合流（0x4f016e）。
- スロット実測: v100=0x100(test al, je 非actor), v22c=0x22c(push 0, test al, jne 終端), v214=0x214, v308=0x308, v1d8=0x1d8(push 1, actor), v2a0=0x2a0(0,1,1,arg2,topic,actor の順に push), v244=0x244, v248=0x248(push 0), v1d0=0x1d0, vfc=0xfc(test al), v13c=0x13c, v1f4=0x1f4（両字幕分岐）, vd0=0xd0。プリアンブルの宣言と全て一致。
- GetProcess 再読み: Actor の process フィールド [esi+0x60] のロードがバイナリで実測ちょうど7回（0x4eff05 判定 / 0x4eff5a v308① / 0x4eff74 v1d8 / 0x4eff8b v2a0 / 0x4effd7 v308② / 0x4efff4 v244 / 0x4f00cd v248）。正典本文の GetProcess() 7箇所と一致。
- v308 評価2回: 呼出箇所 0x4eff5f と 0x4effdc の2箇所のみ。
- DAT_0107a104 再読み: 0x4eff26（対話生成引数）/ 0x4eff3f（target 格納）/ 0x4f0035（字幕ON発声）/ 0x4f0083（字幕OFF発声）/ 0x4f013c（v13c）の5箇所で毎回ロード。
- dlg 側: edi null 判定後 FUN_006c65c0 → FUN_006c6fc0（結果 eax は次呼出で上書き＝結果破棄の呼出が実在）→ FUN_006c6ee0(0) → FUN_006c6ee0(1) → push 0x40000, lea ecx,[esi+0x40]（extra）, push topic で FUN_00518df0。定数 0x40000 実測。
- extra 側: 2回目 v308 の直後 lea [esi+0x40] で FUN_0040e6b0（結果破棄）→ v244。
- 字幕分岐評価順（バイナリ）: FUN_006193a0 は応答取得 FUN_006c6fc0 の後。ON分岐は [edi] ロード（r->GetText()、Response 先頭フィールド）→ FUN_004e9a10（名前）→ sprintf（0xc00b80、書式 VA 0xdce69c push）の順。OFF分岐は v1f4 呼出・Point コピーの後に [edi] ロード（GetText）。両分岐とも v1f4 呼出あり、その後 FUN_0061b770、続いて v248(0)（d ブロック内）。
- 書式文字列: .rdata fileoff 0x9cd09c の実バイト = `'%s' :%s\0`（自測）。VA 0xdce69c = 同位置。
- 非actor: v1d0 呼出（結果 edi）→ vfc 呼出の順（逆転なし）。vfc 偽なら v1d0 済みで終端へ。model  null なら parent（[esi+0x64]）の v1d0 を呼び結果破棄で終端。非null なら FUN_004e9050(topic) → FUN_00564bf0(this,0,0,0,false) → 真なら info（[eax+0xc]）で FUN_004e9020 → v13c(topic, DAT_0107a104,0,0,0,0) → id（[esi+0xc]）読みは v13c の後 → FUN_00bd0510(&FUN_004e8eb0, id)。
- 符号性: 関数内に jg/ja は存在しない。v214 は正典宣言 int（Actor::v214）、バイナリは test eax,eax + jne の真偽判定のみ。v308/v22c/v100/vfc は正典宣言 bool で test al,al。符号付き/なし比較は要素に存在しない。
- dialogFlag/target: 対話生成の直後 [esi+0x77]=1、続いて [esi+0x68]=DAT値。FUN_00704050(0) は v308①真のとき v1d8 より前。
- 正典本文とバイナリの食い違い: なし（全点一致という VV-232 主張を支持）。

## 差異15件の確認（いずれも下書き側の差異として正典＋バイナリで実在を確認し、最終形で解消を確認）
1. v100 snapshot化 → 最終形 is_actor_kind() を冒頭で1回評価し経路分岐。✓解消
2. GetProcess 7箇所再読み → 最終形は get_process() 明示1回＋ GetProcess()->vX 合成 seam（process_is_speaking×2, process_reset_actor, process_say, process_fetch_dialog, process_clear）6回＝正典位置に7回のプロセスアクセス。✓解消
3. v22c → blocked() は GetProcess 判定の短絡の内側（プロセス無しでは呼ばれない）。引数 false は seam 内包。✓解消
4. v214 → predicate_214() -> i32 を dialogFlag/target の後に1回評価し ==0 で判定（正典 !int と等価、バイナリ test+jne と一致）。✓解消
5. v308 2回評価が1回化 → process_is_speaking() を2位置で別々に評価（順序依存テストで再評価を確認）。✓解消
6. v244 → process_fetch_dialog() を extra_touch の後に評価し真偽で分岐。✓解消
7. 字幕判定 FUN_006193a0 → subtitle_enabled() を応答取得の後に評価。✓解消
8. 名前取得 FUN_004e9a10(this) → speaker_name() を ON分岐で GetText の後に呼ぶ（バイナリ順）。✓解消
9. GetText → response_text() を ON分岐では名前より前、OFF分岐では v1f4 の後に読む（バイナリ順）。✓解消
10. 親 v1d0 等の全入力 snapshot 化 → 全 getter/述語が使用位置で seam 呼出に復帰。✓解消
11. 対話生成呼出欠落・同一 dialog_found 代用 → make_dialog_for_actor（actor,player,0,0,true 相当、flag/target より前）と make_dialog_for_self（this,0,0,0,false 相当、FUN_004e9050 の後）の別 seam に分離。✓解消
12. dlg 側応答取得（結果破棄）欠落 → dialog_fetch_response() を advance と apply(0) の間に保持。✓解消
13. extra への呼出（結果破棄）欠落 → extra_touch() を 2回目 speaking の内側・fetch_dialog の前に保持。✓解消
14. v1f4() 両字幕分岐で欠落 → voice_point() を ON/OFF 両分岐で呼ぶ。✓解消
15. 非actor で v1d0/vfc 順序逆転 → fetch_model() を is_creature_kind() より無条件に先行。model 無しでは fetch_parent_model()（結果破棄、正典は未使用 local への代入のみで等価）。✓解消

## 一致要素の確認（最終形と正典＋バイナリで一致）
- フラグ保存/復元（read → 0x7fffffff 書込 → 末尾 vd0 の後に復元）、dialogFlag・target の代入位置（対話生成直後、v214 より前）、dlg 内イベント順（advance→fetch→apply0→apply1→check 0x40000）、書式文字列 `'%s' :%s`（format! で再現、テスト出力 `'name' :resp` で確認）、v248(0) の位置（発声の後・d ブロック内）、末尾の無条件3処理（set_flag_true → 復元 → manager_update、全経路）。
- 短絡: GetProcess 無しで v22c を呼ばない、v308①偽で FUN_00704050/v1d8 を呼ばない、dlg 無しで dlg ブロックを飛ばす、d 無しで v248 を呼ばない、非actor で dialog 無しでも v13c と解放は実行、id 読みは v13c の後。

## 観察（判定を変えない1点）
- 字幕分岐の発声呼出引数準備: バイナリは DAT_0107a104 を v1f4 呼出より前にレジスタへロードする（呼出規約上の引数準備の前倒し）。正典の式の記載順は `*this->v1f4()` が DAT_0107a104 より前であり、最終形（voice_point → player_ref）は正典の記載順に従う。呼出要素の位置・回数・値への影響はなく、差異とはしない。

## テスト再実行（自測、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=ra-228/target、終了後削除）
- 最終形: 12 passed / 0 failed（VV-232 主張と一致）。ログ: ~/workspace/openfallout3/ra-228/test_orig.log
- 自作 mutant（スクラッチコピーのみ、各専用 target dir）: 全5種が弁別失敗
  - mut1 v308 snapshot化（1回評価を再利用）: 7 passed / 5 failed
  - mut2 非actor vfc→v1d0 順序入替: 9 passed / 3 failed
  - mut3 dlg 側結果破棄呼出の削除: 11 passed / 1 failed (actor_full_path)
  - mut4 字幕OFF順序入替（text→point）: 11 passed / 1 failed (subtitle_off_order)
  - mut5 字幕ON順序入替（name→text）: 11 passed / 1 failed (actor_full_path)
  - 注: 初回の共有 target 実行は別コピーのバイナリ再利用で汚染されたため破棄し、専用 target で再実測した値が上記。

## 過去レーン記録への訂正
- なし。VV-232 の差異15件・一致要素・テスト実測（12 passed、mutant 弁別）の主張は全て自測と一致した。

## 段階
- [x] 開始・md5確認
- [x] 正典本文・プリアンブル切り出し
- [x] バイナリ裏付け
- [x] 最終形との要素比較（差異15件＋一致要素）
- [x] テスト再実行・mutant弁別
- [x] 判定記録: PASS

# S2-RA-222 STATUS — 独立再照合 004ef270 update_tree (f3blk_004e0000_o2.cpp)

開始: 2026-12-08 16:56 JST / 完了: 2026-12-08
判定者: RA-222（実装者 VV-220 とは独立。VV-189/VV-192/VV-220 の記録は主張として扱い、正典＋バイナリで自己裏付け）

## 判定: **MISMATCH**（差異6件中5件＋Length の非null部分は修正一致を確認。残る1要素＝strlen(NULL) の扱いが不一致。下記裁定参照）

## バイナリ md5（自己確認）
- cca1519163124089e768cfe336c416a5（md5sum 自分で実行、期待値と一致）

## 正典
- f3blk_004e0000_o2.cpp 行45200–45344（145行）を自分で切り出し、プリアンブル（RTTI/Form/Node/DataHandler 定義、Length、IsKindOf、v150=Form 仮想末尾、GetRTTI=+0x08、IsNode=+0x0c）も読了。関数本体 45319–45343。

## 裁定: strlen(NULL) の「長さ0で続行」は正当なバグ修正済み特殊扱いではない → MISMATCH
根拠:
1. 原典側証拠: バイナリ 0x4ef2ce–0x4ef2d4 は len38==0xffff 時、str34(+0x34) を無ガードで参照する（mov edx,[eax+0x34]; lea edi,[edx+1]; mov cl,[edx] のバイト走査）。str34==null ならアドレス0読みでクラッシュし、countA8 照合・v150・子走査・戻り値のいずれにも到達しない。クラッシュはバグ定義の3種（経路なし／再現性なし／クラッシュ）の「クラッシュ」に該当し、原典由来もこの証拠で確認できる。
2. 特殊扱いの要件（再現不能 または 手間が見合わない）を満たさない: Rust の panic で「戻り値なく終了し後続処理が走らない」という計算トレースは再現可能であり、先例 004e3dc0 で RA-212 が panic をクラッシュと等価なトレースと判定し無ガード参照が expect 化された事実がそれを示す。実装も form_length の None 分岐を panic/expect に変える1箇所で済み、手間も見合わないとは言えない。
3. 観測可能なトレース差（自己プローブで実証）: 最終形は同条件で false を返し、子走査を実行し、子側の detach/lookup/form_clear/update まで走る（ra-222/test-probe-strlen-null.log: PROBE result=false log=[get_rtti, detach, lookup:3, is_node, get_rtti, detach, lookup:5, form_clear, update]）。正典は親の Length 評価時点で終了するため、この後続は一切起きない。

### 修正レーン向け差異（この粒度でそのまま直せる）
- 対象: vv-220/crate/src/m03.rs `form_length` の `len38 == 0xffff` かつ `text is None` 分岐。現在 `None => 0`（長さ0で続行）。
- 修正: None 分岐を panic にする（例: str34 null を示す expect/panic!）。「バグ修正済み特殊扱い」とするコメントは除去する。
- 注意: len38 != 0xffff の経路では text に触れない現行挙動を維持すること（text=None・len38=3 等の既存テストが該当）。
- テスト: 当該条件の #[should_panic] テストを1件追加する。それ以外の要素・テストへの変更は不要。

## 差異6件・訂正2件の確認結果（全て正典＋バイナリで自己裏付け）
1. 入口 null ガード: **修正一致**。バイナリ 0x4ef270: test esi,esi → null なら xor al,al で即 false、呼出なし。最終形 None→false、ログ・lookup 呼出なし。
2. IsKindOf/GetRTTI: **修正一致**。バイナリ: vtable+0x08 を1回呼出（0x4ef27d-88）、戻り null なら子走査へ、非null は base(+0x04) を辿り各要素を1回ずつ比較。最終形: get_rtti 1回、連鎖を順に照合、一致で break。
3. フォーム解決: **修正一致**。バイナリ: 一致後に限り detach（push 1,1,esi）→ その後 [esi+0xb0] を読み、大域 [0x0106cdcc] を ecx に call 0x0043c570 を1回。最終形: detach ログの後に key_b0 で lookup を1回、不一致/null 時は呼ばれない。
4. Length strlen 意味論: **非null text については修正一致**（バイナリ 0x4ef2c3-0x4ef2df: movzwl len38、0xffff なら str34 を NUL までバイト走査し長さ算出、他は len38 ゼロ拡張。最終形 take_while(!=0) で一致）。**null text のみ上記裁定により MISMATCH**。
5. IsNode: **修正一致**。バイナリ: 非null 子ごとに vtable+0x0c を1回呼出（0x4ef321-26）、null 子では呼ばない、戻り非null のときだけ再帰し結果は破棄（bl 不変）。最終形と一致。
6. 子走査の再読: **修正一致**。バイナリ: sizeA6 は冒頭 cmp（0x4ef30b, jbe=unsigned）と各反復末尾 movzwl 再読（0x4ef335, cmp edi,ecx / jb=unsigned）で、childrenA0 は反復頭で再読（0x4ef314）。正典の宣言型も unsigned int i / unsigned short sizeA6 で符号性一致。最終形: while 条件で children.len() を毎回再評価し添字で毎回要素を読む（Rust モデル上、反復中に長さを変える seam は無く観測トレースは一致）。
- 一致要素（VV-220 主張通り）: 短絡順序 form非null→Length非ゼロ→countA8非ゼロ（バイナリ 0x4ef2bf/0x4ef2e4/0x4ef2e8 の je 連鎖）、v150(0)（vtable+0x150, push 0）→call 0x004e92b0→result=true の順序、再帰結果の破棄、子の添字順走査、countA8/sizeA6 の u16 幅 — 全て確認。
- 訂正1（比較先）: **主張正しい**。バイナリ即値 0x0116d6ec（cmp eax,imm32 @0x4ef290）が正で、正典本文の DAT_0126a0a8（0x0126a0a8）ではない。最終形 TARGET_RTTI_ID=0x0116d6ec 一致。
- 訂正2（detach 先）: **主張正しい**。実呼出先は call @0x4ef2a5 の rel32 先 0x008d7720（関数プロローグ sub esp,0x1c から始まる）。正典本文の 0x00c69ee0 は関数途中（プロローグでない）であり呼出先ではない。

## 過去レーン記録への訂正（判定とは別）
- VV-220 STATUS の即値オフセット記述「命令即値バイト 3d ec d6 16 01 = ファイルオフセット 0xee690」は不正確: 0xee690 は opcode 0x3d の位置で、即値 LE バイト列 ec d6 16 01 は 0xee691–0xee694。値 0x0116d6ec の結論自体は正しい。
- VV-220 STATUS の「strlen(NULL) は差異には数えない（バグ修正済み特殊扱い）」は上記裁定により誤り。

## テスト再実行（自己実測、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、toolchain 1.99.1 直接パス使用、終了後 target 類は全て削除済）
- 修正形（ra-222 へのコピーで実行）: **25 passed / 0 failed**（実ログ ra-222/test-rerun.log、ok 行を実計数25）。VV-220 の主張と一致。ただし全緑は一致の証拠ではなく、判定根拠は上記要素トレース。
- 自己 mutant（スクラッチコピーのみ）: A（RTTI 先頭のみ照合）→ ef270_kind_match_in_base_of_chain FAILED で弁別。B（Length 全体長）→ ef270_zero_length_and_strlen_nul_forms_do_not_update FAILED で弁別。C（is_node 呼出削除）→ ef270_is_node_called_per_non_null_child_and_result_discarded FAILED で弁別。各ログ ra-222/test-mutant-{a,b,c}.log。
- 自己プローブ（strlen NULL）: 上記裁定の通り、現行形が戻り＋子走査＋子の更新まで走ることを実証（ra-222/test-probe-strlen-null.log）。
- 備考: 初回2回は cargo が PATH 外／rustup 既定なしで失敗し、toolchain 直接パスで再実行して上記結果を得た。実行リスクによる停止はなし。

## 規則遵守
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。作業ファイルは ~/workspace/openfallout3/ra-222/ 配下（ログ5件のみ残置、コピーと target は削除済）。

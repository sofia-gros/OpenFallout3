# S2-RA-238 STATUS — 独立再照合: 行 004e4670 (activate_cell, f3blk_004e0000_o2.cpp, 正典548行)

- Lane: RA-238. 判定者≠実装者: VV-189/VV-207/VV-237 の記録は主張として扱い、正典・バイナリで自己裏付け。
- Binary md5 自己確認: cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe) — 指定値と一致。
- 正典は f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行22800- (548行セグメント、プリアンブル込み) を自分で切り出し (ra-238/canon_extract.txt)。バイナリ逆アセンブル 0x4e4670-0x4e49a0 を自分で取得 (ra-238/disasm.txt)。
- 判定: **PASS** (VV-237 の完全転写申告を是認。ただし下記「注記」1件を記録として付す。台帳フリップなし)

## 要素単位の裏付け

### (1) VV-207 部分 (冒頭呼出列・ノード列取得)
- 冒頭順: バイナリ 0x4e4677 call 0x4e31d0 (結果を esi へ保持) → 0x4e4684 call 0x4de740(0,0) → 0x4e468b call 0x4dec50 → 0x4e469b call 0x4d6b80(その bool) → 管理チェック inline (flags24&1 で 0x433540/0x4336a0)。後継の seam 呼出順 root→state5→mgr とイベント列 ResetRefs→SetMode が正典・バイナリと一致。
- 管理真分岐: コントローラ保持時のみ NiPoint3(0.0f; バイナリ fldz) で 0x8264c0、その後無条件 0x4d61f0。后継 ControllerUpdate (controller_present は冒頭で捕捉した局所ポインタの写し——正典も局所変数 pController2 を判定) → ActivateAll で一致。
- 偽分岐: lock-enter 0x409a80 (文字列 0xdcd0a8) → セル取得 0x433c10(this,0) → ノード列 (0xac(%ebp) の &nodes)。後継の get_nodes seam 1回取得はこの形を保持。
- 2パス走査: バイナリは次ノードを処理前に先読み (mov (%ebx)→item, mov 0x4(%ebx)→next) し、next==null で pass++ (add $1,%edi) してから取得済み参照を処理する癖、pass 比較は `cmp $2,%edi; jge` / 末尾 `cmp $2; jl` = 符号付き (正典 `int iPass4` と一致)。後継の index 先行計算・pass 増分位置・i32 比較は全て一致。pass==2 で処理される参照に skip 条件が無いことも正典・バイナリ (edi==0/1 のみ判定) と一致。
- 末尾: LockExit (lock Leave: 0x84(%ebp) の -1 + InterlockedCompareExchange は 0xd9b06c 経由) → arg なら 0x4dc950 → state26=6 (movb $6,0x26(%ebp))。後継の順序と一致。

### (2) VV-237 仮想呼出 seam 化
- 特殊判定: 正典テキストは FUN_007af430() を最大3回 (1回目=null判定のみで値は特殊2種と比較しない、2回目=DAT_01071654 と比較し一致すれば || 短絡で3回目なし、3回目=DAT_0107164c)。バイナリ 0x4e475b-0x4e4770: base フィールド (0x1c(%esi)) 読み→null 判定→cmp 0x1071654→cmp 0x107164c の順序を確認。后継 seam は位置・回数・短絡順序とも正典テキストどおり (1回目の値を比較に使わない点を含む)。
- 設定述語: 正典は count++ の後に1回。バイナリ 0x4e478b: 設定グローバル 0x1079858 の +0x244 フラグを shr $1/test $1 (プリアンブルの FUN_0042ce10 = (flags>>1)&1 と一致)。後継は counted 参照ごとに1回、この位置で settings_check() を評価——一致。なお正典 iCountA は以後未使用 (バイナリでは消去され得る死変数) で、後継が count を保持するのは正典テキスト側に一致し無害。
- 無効ビット: バイナリ 0x4e47ba は flags08 (0x8(%esi)) を読み shr $0xb→bit11、shr $5→bit5 の順で短絡スキップ。正典 FUN_00440da0/FUN_00440d80 と一致し、後継も同順。
- vf100/mode/vf224: バイナリ 0x4e47d6 call *0x100(%edx) (vf100、1回) → 偽なら 0x4e48b6 の vf224 ブロックへ。真なら mode 呼出 0x8257f0 (1回)、真なら同じく vf224 ブロックへ (jne 0x4e48b6)、偽なら dynamic_cast (0xc0050a) → 非null で call *0x240(%edx) (Vf240) と 0x78f2d0。vf224 ブロック: call *0x224(%edx)、真なら call *0x260(%edx) (Vf260)、その後ローダへ合流。后継の `is_vf100 && !mode_check()` / `else if is_vf224()` は評価位置・回数・短絡 (vf224 は「vf100真かつmode偽」のときだけ不評価、mode は vf100 真のときだけ評価) まで一致。
- ローダ: バイナリ 0x4e4843 call 0x428e90 (ref, pCell9, 0) が分岐後に無条件。后継 LoadRef も無条件——一致。
- vf1d0: バイナリ 0x4e484a call *0x1d0(%edx)、test %eax で真偽判定 (正典 int の truthiness)。後継はローダ後に1回評価——一致。その分岐内: 正典テキストはベース取得を再度評価して型 (==0x23) を読み、型一致時のみベース取得をもう一度評価し直して bit30 を読む。バイナリ 0x4e4858: cmpb $0x23,0x4(%eax) (型フィールド offset 4)、0x48(%eax) を shr $0x1e/test $1 (flags48 の bit30、プリアンブル FUN_00452440 と一致)、bit30 真で添付スキップ。后継の再読点2箇所・順序・条件は正典テキストと一致。null の場合はバイナリも 0x4(%eax) で落ちるクラスであり、後継の expect パニックは記録済みの是認形。

### (3) フィールド入力として残る要素の再読点不変性
- RefNode.flags08: inline 読みのみ。bit11 読みと bit5 読みの間に介入呼出は無く (バイナリは単一読みから両ビットを抽出)、不変性は自明に成立。
- RefNode.actor_cast: dynamic_cast 結果は正典でも局所変数 pActor7 に保持され1回だけ判定される写し——不変性不要 (局所写しそのものが正典形)。
- CellCtx.controller_present: 冒頭で捕捉した局所ポインタ pController2 の写し。正典も再読しない。
- BaseInfo の token/ty/bit30: 各 get_base 評価の返り値に対する即時読み (型読みは返却直後、bit30 は2回目返却直後、token 比較も各評価直後) で、読みの前に介入呼出なし。各評価ごとのスナップショットは正典の inline 読みと等価。
- nodes Vec: FUN_009604f0 は &nodes (メンバ先頭アドレス) を返すのみで、pass リセット時の再取得も同一先頭を返す。先読み走査の意味論は index 先行計算で保持。

### 注記 (判定を変えない記録訂正/留保)
- VV-237 の analysis が述べる「ベース取得は最大3回評価」は**正典テキスト上の**評価回数である。バイナリでは FUN_007af430 が inline (`return base;`) のため両箇所とも単一フィールド読みに畳まれている (特殊判定 0x4e475b、vf1d0 分岐 0x4e4858)。ただし正典テキストの反復評価の間には介入呼出・書込みが一切無いため再読点不変性が証明でき、到達可能な全実行で seam 形 (複数評価) とバイナリ (単一読み) の観測挙動は同一である。逆に VV-237 のテストが使う「評価ごとに異なる返り値」のキューは原典では到達不能な seam 契約上の状態であり、弁別は正典テキストの評価構造に対して有効という位置付けで是認する。結果保存型 (VV-207 のフィールド形) も観測等価ではあるが、正典テキスト構造の転写としては VV-237 の seam 形が忠実であり、PASS とする根拠はこの等価性証明＋テキスト構造一致の両方である。

## テスト再実行 (自己実測)
- 固定形 (vv-237/crate の同一コピーを ra-238 スクラッチで実行、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 target、toolchain 1.99.1 直接 PATH): **10 passed / 0 failed**。VV-237 の申告 (10/10) と一致。コピーが後継ツリーと diff 一致することも確認後に削除、target も削除済み。
- 自作 mutant (スクラッチ側コピーのみ、後継ツリー無変更):
  - Mutant A (vf224 を vf100 偽のときだけ評価する形に変更): 9 passed / 1 failed — 失敗は t_vf100_mode_vf224_evaluation_counts のみ。mode 真時に vf224 へ進む構造の弁別を確認。
  - Mutant B (vf1d0 分岐の再読を潰し bit30 を1回目の読みから取る形): 8 passed / 2 failed — 失敗は t_vf1d0_base_reread_bit30_from_second_read / _true_suppresses の2件のみ。再読点の弁別を確認。
- 判定根拠は上記の要素トレースであり、テストは裏付けにすぎない。
- 台帳フリップなし、PC 不使用、鍵素材不接触。

# S2-VV-218-STATUS

対象: f3blk_004e0000_o2.cpp 行 004eed40（apply_to_tree 相当）
一次監査: VV-189 mismatch / 修正レーン VV-192 hold（正典本文が大きく計算トレース全体を裏付け切れない）

## 段階記録
- 2026-12-08 16:44 開始。バイナリ md5 確認済み: cca1519163124089e768cfe336c416a5（期待値と一致）。
- VV-189 verdicts.tsv 行258 の mismatch 根拠を確認（主張として扱い、正典本文で裏付ける）。
  要旨: 正典は a があれば Opt(0.0f, a=1, 他0) で a->vb8(o) 仮想呼出、x=a->xf を FUN_004e5e40(&m,&x)、r=FUN_00424fe0(a) 連鎖で e を取り、e があれば vt->GetRtti(e) の parent 走査で DAT_0126840c 比較、FUN_00424d20(&DAT_01268400,e) / FUN_00424d20(&DAT_012683f4,e) なら e=e->FUN_005693a0() で再判定、該当すれば e->f08 の FUN_0090fe50(&m) か FUN_0090f290(&m)、最後に a->GetNode() の子へ再帰。下書きは呼出列が chain_obj/rtti_has_a/check_b/check_c/transformed/kids の入力に snapshot 化されている。

## 正典本文の切り出し（自分で実施）
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 全 58,374 行。対象関数は 35431〜35568 行（プリアンブル含む）、本体 35515〜35567。
- プリアンブル: Mat は forceinline コンストラクタで対角 (1,1,1,0)・他 0（m[15]=0、単位行列ではない）。Xf は float[13]。Node の xf はオフセット 0x68。vb8 は vtable オフセット 0xb8（スロット46）、GetNode はスロット3。Kids: arr は +0xa0、count は +0xa6 の u16。Chain 連鎖は f10/f8/f10(実体参照)/f8。Rtti: parent は +4、GetRtti は Obj vtable スロット2。Obj の f08 は +8。

## バイナリ実体確認（objdump、Fallout3.exe md5 一致済み）
- 0x4eed40〜0x4eef10 を逆アセンブルし、正典と全要素一致を確認:
  - a の null チェック先頭（test ebx,ebx / je 終了）。Opt: fldz→v=0.0f、バイト列 a=1,b=c=d=e=0。
  - vb8 は [eax+0xb8] 経由の仮想呼出。xf コピーは rep movs 0xd dwords（13個）from a+0x68。
  - Mat 初期化は fldz/fld1 の fst 列で対角 (1,1,1,0) を確認（m[15]=0）。
  - FUN_004e5e40(&m,&x) → FUN_00424fe0(a) の順。連鎖: [+0x10]→[+0x8]→+0x10 のアドレス null チェック（正典の `if (q)` に対応する dead check）→実体→[+0x8] が e。各段で null なら分類を飛ばして GetNode 節へ。
  - GetRtti は [edx+8] 仮想呼出、戻り null 可。parent 走査は [+4] を辿り 0x10f32dc と pointer 比較（A トークン）。
  - FUN_00424d20 の引数順: 第1引数=トークン、第2引数=e（push e → push token の順で cdecl）。呼出順は B(0x10f32d0) → C(0x10f32c4) →（変換後）A(0x10f32dc) → B(0x10f32d0)。3 トークンは .data 内 12 バイト間隔で C<B<A の順（正典の DAT_012683f4 < DAT_01268400 < DAT_0126840c と同配列）。
  - FUN_005693a0 は __thiscall（ecx=e）、戻りが新 e、null チェックあり。再判定の A は走査ではなく FUN_00424d20 経由（バイナリで確認）。
  - isA: s=[e+8]、null でなければ FUN_0090fe50(s,&m)（__thiscall）。isB: FUN_0090f290(s,&m)。
  - GetNode は [eax+0xc] 仮想呼出（スロット3）。count は movzx u16 [+0xa6]、ループ比較は jb（符号なし）。arr は [+0xa0] から毎回読み直し、子へ再帰（ecx=保存した this）。
- 正典本文とバイナリの食い違い: なし。

## 下書きとの差異（要素単位）
対象: vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m03.rs::apply_to_tree（実在確認済み）
1. **呼出列の snapshot 化（VV-189 の指摘どおり）**: FUN_00424fe0 連鎖・GetRtti 走査・FUN_00424d20×最大4回・FUN_005693a0・GetNode が、入力フィールド chain_obj/rtti_has_a/check_b/check_c/transformed/kids に置換され、正典位置での呼出が存在しない。呼出の有無・順序・短絡が検証不能。
2. **null ノードのガード欠落**: 正典は a==null で即 return（vb8 すら呼ばない）。下書きは &TreeNode を受け取り null を表現できず、子要素も null にできない（正典は arr[i] が null でも再帰して即戻る）。
3. **再判定 A の機構違いが隠蔽**: 正典の再判定 A は FUN_00424d20(A,e2) であり、初回の parent 走査とは別機構。下書きは transformed.check_a という bool に潰している。
4. **行列の受け渡し欠落**: 正典は Mat を構築し FUN_004e5e40 で埋め、同じ &m を apply 両呼出へ渡す。下書きは "build_mat" ログのみで Mat 値が存在せず、apply に渡らない。
5. **GetNode の呼出回数・count の意味論欠落**: 正典は GetNode を1回呼び、count(u16) を1回読んで符号なしループ。下書きは kids: Vec の snapshot を走査するのみ。
6. 分類の分岐形（A→B→C→変換→A→B）と f08 の null ガード自体は下書きでも概形は一致。

## 修正（後継コピー ~/workspace/openfallout3/vv-218/crate、下書きツリー無編集）
- src/m03.rs の apply_to_tree 一式のみ書き起こし（他関数は下書きのまま）。ファイル粒度、ツリー丸ごとコピーなし。
- 呼出列を ApplySeams として正典位置で呼ぶ形に変更:
  - node は Option<&TreeNode>（null ガードを表現）。vb8 seam に TreeOpt{v:0.0, a:1, b:0, c:0, d:0, e:0} を渡す。
  - TreeMat::new() は正典コンストラクタどおり対角 (1,1,1,0)・他 0。xf[13] のコピーを build_mat seam へ渡し、同じ &m を apply_a/apply_b seam へ渡す。
  - chain_root seam の戻りを f10/f8/f10/f8 と段ごと null チェックしながら inline で辿る（+0x10 アドレスの dead check はコメントで明記）。
  - get_rtti seam の RttiNode を parent 走査し RTTI_TOKEN_A と同一性比較。is_kind seam は (token, obj) 順で B→C→（transform seam 後）A→B の正典順に呼ぶ。再判定 A は走査でなく is_kind 経由（バイナリ確認どおり）。
  - apply は cur.f08 があればその id に対して呼ぶ。get_node seam は1回だけ呼び、count(u16) を1回読んで index 順に再帰（null 子は即 return）。
- トークンはバイナリ実 VA（C=0x10f32c4 / B=0x10f32d0 / A=0x10f32dc）を同一性 id として使用（値は根拠あり、発明なし）。

## テスト実測（flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済み）
- 修正形: 26 passed / 0 failed（test-fixed.log）。内訳: eed40 系 12 件（新規）＋ m03 他行の既存テスト 14 件。
- mutant（scratch 側コピーのみ、成果物ツリー未適用）: 全6種が失敗し弁別性を確認:
  - mutant-a（B/C 判定順入替）: 6 failed
  - mutant-b（Mat の m[15]=1.0 化）: 9 failed
  - mutant-c（null ガード除去）: 2 failed
  - mutant-d（変換後再判定を B→A 順に）: 2 failed
  - mutant-e（count を無視し配列長で走査）: 1 failed
  - mutant-f（Opt の a=0 化）: 9 failed
- hold: なし。この行の全要素を正典本文＋バイナリで裏付け済み。
- 台帳フリップなし。PC 未接触。鍵素材未接触。再照合は別 RA レーン担当。



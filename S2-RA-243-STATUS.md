# S2-RA-243-STATUS

対象: f3blk_004e0000_o2.cpp 行 004eed40（apply_to_tree）— VV-218 修正の独立再照合
判定: **PASS**（VV-218 の修正は正典＋バイナリの全要素と一致）

## 前提確認（自分で実測）
- バイナリ md5: cca1519163124089e768cfe336c416a5（~/workspace/openfallout3/work/p3/Fallout3.exe、期待値一致）。
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 35431〜35568 行をプリアンブル（Mat forceinline ctor・Xf・Node/Kids/Chain/Rtti/Obj 定義）込みで自分で切り出し。対象本体 35515〜35567。
- 下書き実在確認: vm-drafts/reatk-b1-e0000c/.../m03.rs の apply_to_tree は chain_obj/check_b/check_c/transformed/kids の snapshot 入力形（VV-189/VV-218 の差異主張どおり）。

## 要素トレース（バイナリ 0x4eed40〜0x4eef10 を自分で逆アセンブル）
1. **null ガード**: 先頭 test ebx,ebx / je 終了。vb8 すら呼ばれない。子が null の再帰も同入口で即戻り。crate は Option<&TreeNode> で再現 ✓
2. **Opt**: fldz→v=0.0f、バイト列 a=1,b=c=d=e=0、vb8 は [eax+0xb8] 仮想呼出（スロット46）✓
3. **Mat**: fldz/fld1 の fst 列で対角 (1,1,1,0)（m[0]=m[5]=m[10]=1、m[15]=0、単位行列でない）。xf は a+0x68 から rep movs 13 dwords。FUN_004e5e40(&m,&x) は push x→push &m の cdecl 順で canon と一致。apply A は lea [esp+0x20]=&m を push、apply B も同じ [esp+0x20]=&m を push（＋edx）— 同じ &m が両 apply へ渡る ✓
4. **連鎖**: FUN_00424fe0(a) 後、[+0x10]→test、[+0x8]→test、add +0x10 の je（アドレス dead check、正典 `if(q)` 対応）、deref→test、[+0x8]=e→test。各段 null で分類を飛ばし GetNode 節へ。crate の段ごと null チェック＋dead check コメント明記と一致 ✓
5. **GetRtti**: [edx+8] 仮想呼出（スロット2）、戻り null 可。parent 走査は [+4] を辿り 0x10f32dc と pointer 比較 ✓
6. **FUN_00424d20 引数順**: push e → push token の cdecl（第1引数=トークン、第2引数=e、呼出後 add esp,8）。被呼出側でも [esp+4]=トークン（比較対象）、[esp+8]=オブジェクト（GetRtti 経由）で裏付け。呼出順 B(0x10f32d0)→C(0x10f32c4)→変換後 A(0x10f32dc)→B(0x10f32d0)、最大4回 ✓
7. **トークン実 VA**: C=0x10f32c4 / B=0x10f32d0 / A=0x10f32dc。PE セクション表で自ら確認: .data は VA 0xf46000〜0x117b79c、3点とも .data 内、12バイト間隔で C<B<A ✓（crate の定数と一致）
8. **FUN_005693a0**: mov ecx,e の __thiscall、戻り eax が新 e、null チェックあり。再判定 A は走査でなく FUN_00424d20(A,e2) 経由（バイナリ確認）— crate の is_kind 経由と一致 ✓
9. **apply**: s=[e+8]、null ガード後に FUN_0090fe50(s,&m) / FUN_0090f290(s,&m)（thiscall）。変換後は変換後 e の f08 を使う ✓
10. **GetNode/count**: [eax+0xc] 仮想呼出（スロット3）1回。count は movzwl [+0xa6] で1回読み、初期 jbe・ループ cmp/jb の符号なし比較。arr は [+0xa0] を反復ごとに読み直し、index 順に再帰（ecx=保存した this）。crate は count: u16 を1回読み 0..n 反復で等価 ✓
- 正典本文とバイナリの食い違い: なし。

## 記録訂正・明確化
- 正典の DAT_012683f4/01268400/0126840c は記号名であり、その数値自体はバイナリ実 VA ではない（実 VA は上記 0x10f32xx 系）。ただし大小順 C<B<A と 12 バイト間隔は両者で同一。VV-218 がバイナリ実 VA を同一性 id に採用したのはバイナリ優先規則どおりで正しい。VV-218 の他の主張（差異6件・呼出順・Mat 対角・テスト数）に誤りは見つからなかった。
- 非ブロッキング観察: crate の Kids 走査は arr.len() < count の場合 panic するが、正典/バイナリも arr が count 分有効である前提のトレースであり、seam 契約内の差異ではない。

## テスト再実行（自分で実測、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済み）
- 修正形（vv-218/crate）: **26 passed / 0 failed**（VV-218 申告と一致）。target は ~/workspace/openfallout3/ra-243/target-fixed を使用し削除済み。
- 自作 mutant-g（ra-243/scratch コピーのみ、成果物未適用）: apply 対象を変換後 e の f08 でなく変換前 e0 の f08 に変更 → **24 passed / 2 failed**（eed40_c_true_transform_a_applies_a_on_transformed、eed40_c_true_transform_b_applies_b が失敗）。変換後オブジェクトへの apply が弁別されることを確認。target 削除済み。

- 台帳フリップなし。PC 未接触。鍵素材未接触。

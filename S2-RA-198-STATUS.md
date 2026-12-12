# S2-RA-198 独立再照合ステータス (f3blk_004c0000_o2.cpp / RA-193 MISMATCH 28行 / VV-186 完遂形)
## 開始 (2026-12-08 15:01 JST)
- 判定者 RA-198: 実装者 VV-183/VV-186 とも再照合者 RA-193 とも別人。前任記録は全て主張として扱う。
- バイナリ md5 自分で確認: ~/workspace/openfallout3/work/p3/Fallout3.exe = cca1519163124089e768cfe336c416a5 ✓
- 対象28行: 004c0180 004c0210 004c0260 004c0420 004c0b00 004c0fe0 004c1a50 004c2170 004c2910 004c3050 004c3190 004c3240 004c3500 004c3920 004c6700 004c8ad0 004c90a0 004c92e0 004c9630 004cae90 004cb000 004cc450 004cd700 004cdb00 004ce0d0 004ce270 004ce2c0 004d3340
- 参照先: ~/workspace/openfallout3/vv-186/crate のみ (vv-183/crate は mutant 状態のため参照しない)
- [ ] 正典原文読解+バイナリ検証 (28行) / [ ] 004cae90 裁定 / [ ] 復元4行検証 / [ ] diff 確認 / [ ] テスト実行

## 完了 (2026-12-08)
- **PASS 27 / MISMATCH 1** (対象28行、VV-186 完遂形を正典原文＋バイナリで独立再照合)
- MISMATCH: 004cd700 のみ (下記)
- 判定記録: ~/workspace/openfallout3/ra-198/verdicts.tsv (28行)
- テスト (自分で実行し実ログで計数、flock -w 1800 + CARGO_BUILD_JOBS=2 + クローン別専用 CARGO_TARGET_DIR、終了後 target 削除済): 6クローン全緑、合計 6,327 passed / 0 failed (共通 lib 1,013x6=6,078 + b127=5, base=66, a=24, b=90, c=18, d=46 = 249)。VV-186 の主張値と一致。ただし 004cd700 の alpha 差異は既存テストでは検出されない (テストは呼出列のみ検証し色の値を検証していない) —— テスト全緑は一致の証拠ではないことの実例。
- diff (自分で実行): vm-drafts 比の変更ファイルは対象28行の所在ファイル＋そのテストのみ (b127_state.rs, base m01/m02/m04/m05, b m02/m04/m06/m08/m09, c c01/c03/c04, d m01 + 各 trace tests)。clone a は無変更。src の hunk は全て対象関数内。RA-193 PASS 125行の関数は不変。
- vv-183→vv-186 の差分 (自分で diff): base クローンの4箇所のみ = 復元4行と一致。

## 004cae90 裁定: 下書きが正しい (RA-193 の指摘は誤り、VV-186 の主張が正しい)
- 正典本文 (原文 23465-23529行): GetCache() { if (cache && cache->count) return cache; return 0; } — count!=0 は GetCache の条件に含まれる。
- バイナリ (自分で逆アセンブル、ファイルオフセット = VA-0x400000): 0x4cae90 mov 0x28(%ecx),%eax (cache 読取) → 0x4cae96 test %eax,%eax / je fallback → 0x4cae9a cmpl $0x0,0x4(%eax) (offset 0xcae9a、バイト 83 78 04 00 = count(+4)==0 検査) → 0x4cae9e jne 0x4caecc (本体へ)。count==0 では fallback (0,0,1) 書込 (0x4caea0-) へ落ち、normals (cache+8, 0x4caecc) / shapes (cache+0, 0x4caf05) には到達しない。
- よって下書き fetch_normal の count==0 早期 return (fallback) は正典・バイナリと等価。変更なしで PASS。RA-193 の根拠「count=0 でも normals/shapes を返す」は正典本文ともバイナリとも矛盾する誤り。

## 復元4行の検証 (全て復元形が正典形であることを正典＋バイナリで確認)
- 004c0210: バイナリ 0x4c0216/0x4c0233 で edi->unk0C を2回読取、0x4c0247 で追加呼出後に DAT_01090bb0 読取。復元形 read_key() 2回 + stamp は add 後 = 正しい。mutant 形 (key2=key) は誤り。
- 004c0420: バイナリ 0x4c0539 cmp $0x1c (type==28) の後に 0x4c0540 call 0x4e74a0。復元形 `kind == 28 && has_sub()` の評価順序 = 正しい。mutant 形 (逆転) は誤り。
- 004c8ad0: バイナリ 0x4c8c16 movb $0x54,0x4(%esi) → 0x4c8c1a call 0x4c4f00 → 0x4c8c1f cmp $0x1070c40 → call 0x4553b0。復元形 kind=0x54 = 正しい。mutant 形 0x53 は誤り。
- 004ce270: バイナリ 0x4ce279 push $0x1 → 0x4ce287 call 0x4cb4f0 (Lookup 実体) → 成功時に rec.unk18/unk3C を読み 0x4ce29c call 0x4cb170 (Resolve 実体)。復元形 lookup(key) 実呼出 = 正しい。mutant 形 (Option::None で無呼出) は誤り。
- 前提の検証: mutant.py の置換前文字列が修正形であることは、上記4行すべてで正典・バイナリと独立に一致した。前提は正しかった。

## MISMATCH 1件: 004cd700 (blend_vertex_colours、c04.rs)
- 呼出の修正部 (FUN_004cb4f0 シーム化、FUN_004cb000 を index/vertex40/44/48 で3回呼出) は一致。
- 未修正の差異: 色ヘルパ scale_colour が alpha を scale しない ([c0*k, c1*k, c2*k, c3])。正典 preamble の FUN_004c3830 は operator*= (r,g,b,a 全要素) で、Bバイナリ 0x4c3830 も 0x4c384e-0x4c386f で4要素全てを乗算 (第4要素は 0x4c386c fmuls 0xc(%eax))。FUN_004c37e0 (0x4c37e0) も同様に4要素。よって出力 alpha が (A.a+B.a)*g_outer + C.a となり、正典の ((fa*A.a + fb*B.a)*g_outer + g_c*C.a) と異なる。
- 修正粒度: c04.rs の scale_colour を [c[0]*k, c[1]*k, c[2]*k, c[3]*k] に直す1行。chain の項順序・fx/fy 計算・中間の全要素 scale (FUN_004c37e0 相当) は一致している。
- この差異は VV-183 の変更ではなく下書き以来の既存差異。RA-193 の根拠記述「ブレンドの chain 式自体は4ケースとも一致」は項順序については正しいが、ヘルパの alpha 意味論を見落としていた (根拠記述の誤りとして記録)。

## その他の根拠記述の訂正
- 004cc450: VV-186 の「FUN_004cad60x4」は接線部の本数で、原点分を含めた総数は5回 (正典・修正形とも5回で一致)。
- 正典抽出ファイル (vv-183/scratch/canon/*.cpp) は原本 f3_decomp と照合し末尾改行を除き verbatim であることを自分で確認した上で使用し、本文は原本の行範囲でも読んだ。

## 最終結果
- PASS 27: 004c0180, 004c0210*, 004c0260, 004c0420*, 004c0b00, 004c0fe0, 004c1a50, 004c2170, 004c2910, 004c3050, 004c3190, 004c3240, 004c3500, 004c3920 (呼出総数110を自分で数値確認), 004c6700, 004c8ad0*, 004c90a0, 004c92e0, 004c9630, 004cae90 (裁定: 下書き正), 004cb000, 004cc450, 004cdb00, 004ce0d0, 004ce270*, 004ce2c0, 004d3340 (*=復元行)
- MISMATCH 1: 004cd700 (alpha scale、修正は scale_colour の1行)
- バイナリ md5 = cca1519163124089e768cfe336c416a5 (自分で確認)。台帳フリップなし。PC 未接触。鍵素材未接触。

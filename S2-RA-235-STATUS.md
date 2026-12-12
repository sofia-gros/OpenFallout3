# S2-RA-235 STATUS — 行 004ecbe0 update_activate_lines 独立再照合

- 開始: 2026-12-08 17:02 JST
- 判定者: RA-235（実装者 VV-228 とは独立）
- 対象: f3blk_004e0000_o2.cpp 行 004ecbe0
- 最終形: ~/workspace/openfallout3/vv-228/crate
- バイナリ: ~/workspace/openfallout3/work/p3/Fallout3.exe (md5 期待 cca1519163124089e768cfe336c416a5)

## 段階
- [x] 0. バイナリ md5 確認
- [x] 1. 正典本文・プリアンブル切り出し
- [x] 2. バイナリ実測（呼出位置/順序/番兵/引数/文字列/符号性）
- [x] 3. 最終形との要素単位比較（D1-D9 + バイナリ優先2件 + 大域点整合）
- [x] 4. テスト再実行 + 自作 mutant 弁別確認
- [x] 5. 判定記録

## 要素トレース（RA-235 自測、バイナリ 0x004ecbe0〜0x4ed072）
- md5 一致: cca1519163124089e768cfe336c416a5 ✓
- v1d0 call [vt+0x1d0] 0x4ecc15, null→exit。scene->v0c [vt+0xc] 0x4ecc29, null→exit。
- FindChild: push 0xdce5c8 (="ActivateLine", .rdata fileoff 0x9ccfc8 実バイト `ActivateLine\0` 一意) → FUN_008242a0 で NiFixedString 化、root->v9c [vt+0x9c] 0x4ecc6d。
- obj->v0c 0x4ecc9d → container。container あれば lea container+0x9c call FUN_00aaab30 (ClearChildren) 0x4eccab。
- !enable: root->ve8 [vt+0xe8] push container 0x4eccc6 → jmp exit（changed=false のまま）。最終形の早期 return は観測等価（enable=false ではループ不発・changed 不変）。
- enable: lea this+0x40 call FUN_0040caa0 (GetHead) 0x4ecce0。node==0→exit。
- ループ頭 0x4eccf0: cmp [node+4](next),0 を先に、次に cmp [node],0 (item)、両方 0 で 0x4ed020 へ脱出 = IsEmpty(next==0 && item==0)、順序は next 先行 ✓。
- 本体: other = *node->item (0x4ecd01)、node = node->next を本体処理より前 (0x4ecd03) ✓。
- start: mov 0x108ec68/6c/70 から 3 float を毎イテレーション読む (0x4ecd06-27)。正典本文名 DAT_011f426c と不一致＝バイナリ優先で 0x0108ec68 ✓。.data raw 範囲外 (RVA 0xc8ec68 は .data 仮想内だが raw size 超) ＝実行時グローバル、seam 化妥当。
- 位置取得順: this->v1f4 call 0x4ecd36 が先、other->v1f4 call 0x4ecd45 が後。減算は other − this (fsub は other 成分から this 成分) ✓ バイナリ優先(1) 成立。
- v100 call [vt+0x100] 0x4ecd89、true→引数 (0,0,rotation.z@+0x28)、false→(rotation.x@+0x20, rotation.y@+0x24, z)、call FUN_00823810 0x4ecdb5 ✓。
- 逆行列: call FUN_00475380 0x4ecdc6、失敗 (al==0) で出力 9 float 全て fldz で零化 0x4ecdcf-f1 ✓ 零行列フォールバック。
- スケール: 逆行列乗算の後、毎イテレーション call FUN_004e6d80 0x4ece97、fld1/fdivp で 1/scale ✓。FUN_004e6d80 本体: form=[this+0x1c] null ガード (test/je)、base=[this+0x38]、typeID は movzbl (unsigned char、正典宣言と一致)、0x2a→form+0x1d4、0x2b→form+0x13c を乗算 ✓。
- BuildLine: call FUN_0047a4e0 0x4ecf53、引数列 &start、Params(1,1,1,1)、&delta、Params(0,0,0,1)、push 1 ✓。
- コンテナ生成: container==0 の時のみ operator new 0xac → ctor FUN_0082ea60(0)、名前設定 FUN_008245d0("ActivateLine") 0x4ecfc4、root->vdc [vt+0xdc] (container,1) 0x4ecff5 ✓。
- AttachBuilt: container->vdc (built,1) 0x4ed008 ✓。changed=1 設定 0x4ed010。ループ継続は node(next 済み)!=0 判定。
- 末尾: changed なら root->FUN_008268a0 0x4ed029、Update(0.0f,false,false) を組み立て root->FUN_008264c0 0x4ed054 ✓。
- 符号性: 関数内に jg/ja 等の順序比較は皆無（je/jne/jmp のみ）。型分岐は movzbl+sub+je の等値照合のみで符号性論点なし。正典 typeID=unsigned char と一致。
- 大域点整合: 0x0108ec68 は行 004efb30 では push $0x108ec68 として比較ヘルパ FUN_00914730 へ「アドレス」を渡す（比較相手の大域点）。本行では同アドレスから値を読む start 点。同一の 3-float 大域点を「読む値」と「比較相手アドレス」で使う用法は矛盾なし（同一実体・異なるアクセス形態）。
- 原ドラフト (draft_m05.rs.orig) 実読で D1-D9 の欠落は全て実在を確認（snapshot 化、links.clone()、start_vec 死にフィールド、flat 死にフィールド＋行列 snapshot、スケーループ前1回・form ガードなし、生成時 SetName/Attach なし、RootUpdate 無引数）。

## テスト再実行（RA-235 自測）
- 修正形（vv-228/crate のスクラッチコピー）: act_tests 10 passed / 0 failed（実ログ確認）。VV-228 主張と一致。
- 自作 mutant（スクラッチコピーのみ、各ちょうど1件失敗で弁別成功）:
  - MA 位置取得順入替（OtherPos を ThisPos の前）→ two_links_full_call_order_and_math のみ失敗
  - MB スケールをループ前1回へ巻き上げ → two_links のみ失敗
  - MC 逆行列失敗時フォールバックを inv_mat に変更 → inverse_failure_zeroes_delta のみ失敗
  - MD AttachContainerToRoot イベント削除 → two_links のみ失敗
- 注意: MC の初回は共有 CARGO_TARGET_DIR のため別ツリーの stale バイナリが走り失敗帰属が誤って出た。専用 target dir で再実行し正しい1件失敗を確認（共有 target の既知の罠）。最終形・他 mutant の結果は専用/逐次ビルドで再コンパイルを伴い妥当。
- 終了後 target / target_mc / mutant コピー / crate_test コピーは削除済み。

## 最終形との要素比較（結論）
- D1-D9: いずれも原ドラフトに実在し、最終形では全て解消（呼出イベント化・位置/回数/引数列ともバイナリ実測と一致）。
- バイナリ優先(1) 位置取得順 this→other・減算 other−this: バイナリで確認、最終形一致。
- バイナリ優先(2) start 大域 0x0108ec68 毎イテレーション読み: バイナリで確認、最終形は GlobalStart イベントとして毎イテレーション化し一致。大域点の 004efb30 との整合も確認済み（上記）。
- 残差として記録（MISMATCH としない）: !enable 時の detach 後にバイナリは関数出口へ跳ぶが最終形は早期 return で表現。enable=false では後段（ループ・changed 処理）がいずれも不発で観測等価。正典本文は container=0 代入後に if(enable) へ進む形だが、これも enable=false のため観測等価。

## 判定: PASS
- 行 004ecbe0 の最終形は正典本文＋バイナリ優先事項の全要素（呼出位置・回数・引数列、番兵/前進順序、逆行列零フォールバック、文字列 "ActivateLine"、末尾 RootUpdate(0.0,false,false)、スケール毎イテレーション＋form ガード、符号性）と一致する。

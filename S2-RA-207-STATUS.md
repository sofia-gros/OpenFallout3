# S2-RA-207 STATUS — 独立再照合 004f0de0 (f3blk_004e0000_o2.cpp)

- 開始: 2026-12-08 16:24 JST
- 対象: 正典本文 004f0de0 / VV-203 最終形 ~/workspace/openfallout3/vv-203/crate (m08.rs, tests/t08.rs)
- バイナリ md5: 自分で確認 cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe) 一致
- 正典切り出し: 自分で実施。f3blk_004e0000_o2.cpp の 0-index 37206–38319 = 1113行、VV-203 の canon コピーとバイト同一 (md5 3a9abb68b74b27f43367d9809b7addf8)。ra-207/canon_004f0de0.cpp に保存
- バイナリ実体 (自分で objdump, ra-207/disasm_full.txt): health 符号なし変換 (fild 0x4f102f + jge で 0xdb5744=4294967296.0f の fadds を条件実行、ファイルオフセット10174788で LE デコード確認)、比較定数 0xdb39b8=1.0f (オフセット10167224)、4e6d80 の2回呼出 (0x4f109f/0x4f111d)、operator new サイズ12 (push $0xc @0x4f10cc)、player ブロック (0x4f1271 cmp this,[0x107a104]、0x4f1296 call 584710 (引数 owner+0x9c,0.0,0,1,0,0)、0x4f129b fstps [0x10f2e90])、linked ブロック (40c510 真→!IsDisabled (shr 0xb+not)、偽→IsDisabled、単一 454260 呼出へマージ、55e1d0 は addw -1 @parent+0xa8 にインライン)、475910 の rotation.z 格納 (fstps 0x28(%esi))、finite×3→inf×3 の呼出順 (0xc01895×3 の後 0xc018aa×3、pos/rot 両方)
- DAT_0108ec68 / DAT_010f2e90: .data 仮想範囲内・raw 範囲外 = 実行時ゼロ初期化をセクションテーブルから自分で確認
- FUN_004ebb30 バイナリ実体: 文字列整形を含む大きな関数で this->scale への単純格納ではない → 「格納先を断定しない」seam 判断はバイナリでも支持される
- 要素トレース: 本文全ステップ (初期化早期return〜最終ブロック) を m08.rs と照合済み (詳細は最終報告)
- 段階: [x] バイナリmd5 [x] 正典切り出し [x] プリアンブル精読 [x] バイナリ実体 [x] 要素トレース [ ] テスト再実行 [ ] 自前mutant [ ] 最終判定
- 台帳フリップなし / PC 不接触
- テスト再実行 (自分で実施, flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR, 終了後 target 削除済): 26 passed / 0 failed (実ログ確認)。主張と一致
- 自前 mutant (ra-207/run コピーのみ, 全て弁別成功): MA player書込除去→d1 FAILED / MB 符号付き変換→d2 FAILED / MC 実効スケール素通し→d3 3件 FAILED / MD npc_present無視→d4 FAILED / ME essential値落とし→d5 FAILED / MF mirror反転除去→d6 FAILED。コピーは復元しバイト同一を確認
- d2 テスト期待値: 文字列比較→数値パース比較への変更は正典由来の期待値 (0.5×2^31=1073741824.0) を維持しており、実装へのすり合わせではない (MB mutant が落ちることで裏付け)
- 判定: PASS (詳細は最終報告)。VV-203 根拠記述の訂正1件・観測事項は判定外として記録
- 段階: [x] 全段階完了

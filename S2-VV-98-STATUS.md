# S2-VV-98 STATUS — 一次照合 f3blk_004a0000_o2.cpp

開始: 2026-12-08 00:59 JST 指示 / 実測開始 01:00 JST
正典: src/f3staging/f3blk_004a0000_o2.cpp (51,306行, 関数マーカー626件)
完了: 2026-12-08 (本記録更新時点)

## 対象の実測確定 (台帳 ledger-*.tsv, verdict=第5フィールド, canon_file完全一致)
- 当該ファイル全行: 629行
- 合格 46 / 現代化層 44 / 関数がない未実装 527 / 関数あるが中身が違う 11 / SPLIT-FOLDED 1 / データ差異 0
- 対象 (未合格全て): 583行 (004a0130–004bffe0)。内訳は上記 44+527+11+1。
- 正典本文マーカー (@f3 0xVA) で本文が取れる対象: 580行。マーカーなし3行: 004a29f0 (SPLIT-FOLDED, 親 004a29e0 に包含), 004a8a90・004bc280 (本文は 004b1140 のブロック内 inline 定義として実在し照合済み)。

## 下書き所在の実測 (全て自分の目で .rs 実在を確認)
- step2-scratch-wv-f4a (g1–g11, g2b): 137行
- step2-scratch-reatk-b1-4a0000 (g1a–g1g): 13行
- step2-scratch-cparent (rest.rs): 8行 — 以上メイン 158行
- vm-drafts/b136 (nw_b136_* 8モジュール, コミット bca043f): 115行 (wv-f4a excluded-landed の landed 主張は ROWS.md の行別マッピング + コード実在で検証。モジュール内訳表記は近似で、init 系9行は resets モジュール、access 系19行は setters モジュールに実在)
- vm-drafts/wv-d (wvd3_d.rs): 4行 (004a19f0, 004a2c20, 004ac9e0, 004b1140)
- vm-drafts/BASE fo3_ui/hacking.rs: 004a8bb0 (difficulty_tier)。004a8c50 は B136 と fo3_ui の両方に下書きあり
- 中身が違う 10行: vm-drafts/reatk-b1-4a0000 の fo3_esm records 実装 (from_record) が実在
- named_holds 213行・rest 81行: 全ツリー rg で .rs 実装なしを確認 (言及のみの6行: 004a2370, 004b0ce0, 004b0f60, 004b0fe0, 004bcca0, 004bd2d0 は他行下書き内のシーム/コメント言及で自身の下書きではない)

## 分類結果 (全583行, 詳細は vv-98/classification.tsv)
- 一致: 264 (メイン 156 / B136 105 / wv-d 3)
- 不一致: 24 (メイン 2 / B136 10 / wv-d 1 / records divergent 10 / hacking 1) — 全行に要素単位の修正仕様あり
- 保留: 1 (004a29f0 SPLIT-FOLDED: 独立方境界の証拠なし。親 004a29e0 は一致)
- 下書きなし: 294

### 不一致の主なもの
- 004b21a0 / 004b21e0 (B136 setters): 符号付き short を u16 で零拡張 (バイナリ movswl で裏付け)
- 004ba520 (B136 random): 範囲述語が正典 NOR 構造に対し AND 構造 (真理値表がほぼ反転)
- 004b5a40 (B136 resets): u16 パック値の hi バイトを u32 の最上位バイトに誤配置 (正典 0xff00 vs 下書き 0xff000000)
- 004a6830 (B136 random): 符号なし剰余を i32 の符号付き剰余で計算
- 004ba470 (B136 random): 拡張子なし時に正典が常時書く終端 0 を欠落
- 004a4340 (B136 compare): CountItems (非null件数) をスライス長で置換し定義経路で相違
- 004a7a30 (B136 compare): 004a7a50 との共有化で存在しない第2フラグ条件が混入
- 004bdef0 (B136 compare): forceinline Body 本体が未実装で生産者なきシーム転送のみ
- 004a3ab0 (B136 setters): delete の副作用 (参照数 decrement + 解放) が欠落しスロット零化のみ
- 004b1140 (wv-d): リスト先頭 null 時の登録条件が正典と逆
- 004a8bb0 (fo3_ui): 丸め方式 (切捨て vs round_fpu)・クランプ範囲・符号付きベースティアの3点
- 004aad20 (cparent): +0x9C の 8 バイト memset 欠落
- 004b92b0 (reatk g1g): アニメイベントのゲート欠落と2呼出の統合
- records divergent 10行: from_record (事前パース済み走査) は正典ロードボディと構造的に別物

### 精度のバイナリ裏付け (Fallout3.exe objdump 実測)
- 004a2c20: 全ロード flds・分母は c+c・分子/e は fstps で f32 格納 → 倍精度ストレージなし (一致)
- 004a2670: CRT 倍精度 sqrt 呼出 (0xbff9a0) を確認。二重丸め無害性 (53 ≥ 2*24+2) により f32 sqrt と同値 (一致)
- 004b21a0 / 004b21e0: movswl + fildl で符号拡張を実測 (不一致の根拠)

### 命名指摘
- vm-drafts/BASE/crates/fo3_ui/src/hacking.rs の doc コメントに逆コンパイル由来識別子 FUN_004a8bb0 / FUN_004a8c50 等の記載あり (対象行: 004a8bb0, 004a8c50)
- wv-f4a / reatk / cparent rest.rs / wvd3_d.rs / nw_b136_*.rs には FUN_/DAT_/Cls_ の記載なし (grep 実測 0件)。なお b136 fo3_esm の query.rs と records/dial.rs には FUN_/DAT_ の記載があるが、本対象行の下書きではないため参考記録に留める

## スコープテスト (自分の手で実行・ログ実読。分類の根拠ではなく参考)
全て flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR (終了後削除済み)・cargo test --offline:
- step2-scratch-wv-f4a: 61 passed / 0 failed
- step2-scratch-reatk-b1-4a0000: 14 passed / 0 failed
- step2-scratch-cparent: 64 passed / 0 failed
- vm-drafts/b136 fo3_esm: 全スイート合格 (B136 トレース期待テスト 23 passed を含む。スイート合計 418 passed / 0 failed)
- vm-drafts/wv-d fo3_gamebryo_core: 1199 passed / 0 failed
- vm-drafts/BASE fo3_ui: 453 passed / 0 failed
ログ: vv-98/logs/test-*.log。FULLTEST は未実施 (オーナー停止指示)。

## 進捗
- [x] 対象確定・正典本文抽出 (vv-98/canon/bodies.txt, index.tsv)
- [x] 下書き所在の全数確定 (rg + ROWS.md マッピング + 実在確認)
- [x] 要素トレース照合 (下書きあり 289行全行)
- [x] スコープテスト (関係6クレート)
- [x] classification.tsv 全583行完成 (vv-98/classification.tsv)

## 残件・引き継ぎ事項
- 不一致 24行の修正は本レーンの担当外 (照合のみ)。修正仕様は classification.tsv の fix_spec 列に全行分記載
- 004bbc10 (一致) の sqrt テーブル前提型 [u32; 128]: 添字は最大 0xFF に達しうるため、正典テーブル g_sqrtTableBBC の要素数確認は統合時の確認事項として classification.tsv 根拠欄に記録済み
- 下書きなし 294行 (named_holds 213行は保留理由を根拠欄に転記済み)

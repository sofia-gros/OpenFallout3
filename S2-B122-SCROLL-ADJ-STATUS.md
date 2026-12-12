# S2 B122-SCROLL-ADJ — b122 scroll.rs 版相違の判定と下書き正本の修正（VM 側）

- 状態: **完了（b122 版が誤りと判定し、正本 b122 を原典トレースどおりに修正・コミット済み。スコープドテスト 14 passed / 0 failed）**
- 開始: 2026-12-07 01:01 JST

## 両版の所在
- 先行 bundle 版: クローン `b120`（コミット 0f3e32e）の `crates/fo3_ui/src/scroll.rs`（123 行、md5 a3c5f304…）。対象は VA 00629fc0／0062fc40／0062fd60／0062fe80／0062ffa0／006375d0／0062fb20 の所有者スクロール更新群（scroll_update_* / qlist_update）。
- b122 版: クローン `b122`（コミット 9f3e0b1）の同パス（37 行、md5 7cf10e57…）。対象は VA 00661f20 の単一関数 scroll_step_count。
- vm-drafts 全クローン走査で scroll.rs を持つのはこの 2 クローンのみ。base da77641 には scroll.rs 自体が無い（両版とも新規ファイルで、ステージング transplant の同名競合）。

## 差分の要約（トレース観点）
両版は別々の原典関数群を対象とするが、本体ロジックは同型。決定的な相違は 3 点:
1. 件数源シームの型・意味: b120 = 整数の件数源（u32）を float 化して乗算。b122 = f32 を返す「乱数シーム」として乗算。
2. count=2 の付く分岐: b120 = 外側条件の内側で「n>2 でなければ 2」。b122 = 外側条件の else に「2」を付け、内側 n<=2 では count は初期値 1 のまま。
3. scroll_delta 書き込み位置: b120 = 外側条件の内側（count>1 のとき）。b122 = 外側条件の外（count>1 のとき）。

## 原典照合の判定
- 正典本文: f3_decomp/src/f3staging/f3blk_00660000_o2.cpp 行 17986–18005（VA 00661f20）と f3blk_00620000_o2.cpp 行 15583–15603 付近（VA 00629fc0）。両関数は件数源の呼び先が違うだけで本体トレースは完全同型:
  - primary 無し→即 return。remaining = primary の 0xfb0 trait。count=1 で初期化。
  - elapsed>0 && remaining>0 && remaining<elapsed の内側でのみ: progress = (float)件数源() * (elapsed-remaining)/elapsed、n = (int)丸め(progress)+1、**n>2 なら count=n、そうでなければ count=2**、count>1 なら主タイルへ (elapsed-remaining)/(count-1) を書く。
  - 副タイルがあれば常時 count を書く。外側条件が偽なら count は 1 のまま（副タイルへは 1 が書かれ、主タイルへの書き込みは無い）。
  - 件数源（00661f20 では 0065f9f0）は符号なし整数の件数を返す関数（f3blk_00640000_o2.cpp 行 5540–5556 の同名関数実体も int 件数を返す）であり、乱数ではない。
- **判定: b120 版が正（原典トレース一致）。b122 版が誤り**——上記 3 点すべて原典と異なる。b122 の traces.txt の平坦化トレースは else の付く先を取り違えており、b122 ドラフト時の「期待値側の誤り」開示（scroll の n>2 条件）もこの誤読に起因する。

## 修正
- 対象: b122 クローンの scroll.rs を原典トレースどおりに修正（件数源シームを整数化、分岐構造と書き込み位置を原典どおりに）。b122 のテスト scroll_count_branches も原典トレースから導いた期待値へ修正。
- b120 クローンは無変更（正）。
- 修正内容: scroll.rs — 件数シームを `impl Fn() -> u32`（整数件数、float 化して乗算）に変更し引数名を item_count へ。count=2 を n<=2 の内側分岐へ移し、scroll_delta 書き込みを外側条件の内側へ移動。条件外では count=1 のまま副タイルへ 1 を書く。テスト scroll_count_branches は原典トレース由来の期待値に更新（n>2→3／内側 n<=2→2 で刻み幅 (elapsed-remaining)/1／条件外→1 で主タイル無書き・副タイル 1）。
- コミット: b122 クローン `daaa546`（2 files, +30/-18、ローカルのみ・push なし）。
- 検証: flock 要求 2026-12-06 16:03:21 UTC＝取得同時刻（待ち 0 秒）。`cargo test --offline -p fo3_ui --test b122_trace_expectations` → ログ行「14 passed; 0 failed」（step2-scratch-b122-scroll-adj/test.log）。プライベート CARGO_TARGET_DIR は使用後削除済み。
- 残件: なし。なお次回ステージング transplant では、ファイル同名競合そのもの（b120 版と b122 版が別関数群で scroll.rs を共有）は残る——両版とも正しい内容になったが、統合時は両関数群を 1 ファイルに併記するマージが必要（ステージング側レーンの管轄）。

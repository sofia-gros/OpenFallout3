# S2-VV-113 状態 (VV-112 / f3blk_00640000_o2.cpp MISMATCH25行修正 + 保留解除4行新規実装)
- 開始: 2026-12-08 04:14 JST / 完了: 2026-12-08。仕様: RA-120 verdicts.tsv。各行を正典本文で自己確認し、食い違いは正典優先。
- 実装先: ~/workspace/openfallout3/vv-112/crate (パッケージ vv112_640000)。コミットなし (git外)。PC側・凍結ペイロード未接触。

## 正典自己確認で見つけた仕様との差異 (正典優先で実装)
- 00649e40: 正典では record.values は strcpy 直後だが record.stamp は category の後 (append直前)。RA仕様の「両方 duration 前」は stamp について誤り → 正典順序。
- 006447b0: 正典の係数大域は float 宣言 (積は double 昇格で未丸め)。実装は f64 seam で受ける。
- 0065a680: 正典では tile trait 取得が double 戻り。除算含め全て double、最後に1回だけ float 化。
- 0065e180: 正典の除数大域2件は int 宣言。div を i32 に変更し double 演算→float 化。
- 0065e9f0 / 006578d0 / 00658bf0 / 00646cc0 / 00658db0: RA仕様と正典一致を確認 (float演算・double定数・unsigned切捨て等)。

## MISMATCH 25行: 全件修正完了
- 型・精度系: 006447b0 (f64未丸め比較), 00646cc0 (4110 を now as f32 + delay、DAT_コメント除去含む), 00647f30+0065a4a0 (build_camera: 定数 0.017453292f32→f64、frustum を f32 戻り・正典順序), 006550b0 (u8 wrapping), 006554e0 (f64 減算→f32), 00655df0+00656420 (list_scroll_select: Min 結果を u32 切捨て), 006578a0 (flags を u16 化), 006578d0 (scale f64), 00657ca0 (global_b を f32・bit書込), 0065a680 (上記), 0065a870 (divisor f64), 0065d600 (f64 乗加算・単一丸め), 0065e180 (上記), 0065e9f0 (0.1f32→f64 加算、750判定を float 演算), 00658db0 (endTime 第2分岐を float 加算), 00658bf0 (deadline を f64 積)。
- 構造系6件: 006446a0 (target を Option 化、ref null 時は副作用なし), 00649e40 (values/stamp seam 追加・正典順序), 00649f60 (message_queue_advance: 除去後の先頭を seam 供給 head_after で受ける、idx 非依存), 00658760 (owner_fill_row: indices[current] 値を seam 追加), 00658bf0 (snapshot 条件を (!present || !loading) に反転修正、text を Option<Option<&str>> で2段供給), 0065e050 (starts_with("test") 化、check seam の意味を「正典チェックが false」と明記)。
- 捏造1件: 00657d50 (stream_load: 1.0 placeholder を廃止し stream 読取 float を seam 入力化、rank/limit を u32 比較)。

## 保留解除4行: 全件新規実装完了
- 00652b70 → m4::menu_cycle_key (switch 全case、index は局所変数で書き戻さない正典仕様を確認)
- 00654490 → m4::handler_selection_watch (選択 null での take 分岐は正典側が null 参照=未定義範囲のため seam ログで null マーカー化し明記)
- 0065e350 → m6::note_menu_show (switch 1/2/0,3 fallthrough を機械確認、末尾 0xfa3=1 は全経路)
- 0065e6e0 → m2::map_highlight_nearest (faa==22 のみ走査、highlight クリアは走査順、全マーカー後勝者処理)
- implemented.tsv の4行を 保留→実装 に更新済み。

## 命名監査
- 対象範囲内の DAT_ コメント: m5.rs:431 (action_prompt_label 内) と m6.rs:271-275 (FadeGlobals) を除去済み。
- m4.rs:605 の DAT_ コメントは 00656640 (対象範囲外・条件付きPASS行) のため未接触 (範囲外不干渉の規則による)。次レーンでの除去を推奨。

## テスト (実測)
- flock -w 1800 ~/workspace/.cargo-build.lock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR (vv-113/target、終了後削除) で cargo test --offline を実行。実ログ vv-113/test.log で確認: **49件合格 / 0件失敗、exit 0** (既存26件 + 既存テストの署名追随修正 + VV-113 判別テスト23件)。
- 判別テスト (tests7.rs): 旧形の算術では異なる値になる入力で固定 (例: compass 4110 は now=2^24+1 で float 加算 16777216 vs 旧 f64 経由 16777218、fade timer endTime、double 減算/除算、u8 wrap、u16 切捨て、stream 捏造値 1.0 vs seam 3.5、prefix 判定、head-after 表示)。署名自体が変わる行は旧形ではコンパイル不能。
- 途中の2件失敗はいずれもテスト側の期待値誤り (0xfa3 の10進表記 4003、map テストの座標計算) で、実装は正典どおりのためテストを修正。
- FULLTEST は実行していない (オーナー停止指示中)。作業ファイル: vv-113/canon_targets.txt (正典抽出), vv-113/test.log。

# S2-VV-96 STATUS — RA-104 修正仕様 (MISMATCH 24 + HOLD 1) の適用

開始: 2026-12-08 00:05 JST
仕様: ra-104/verdicts.tsv / S2-RA-104-STATUS.md
方法: 各行を正典本文 (f3_decomp/src/f3staging/f3blk_00680000_o2.cpp) で自己確認してから修正。
if の範囲は文単位・括弧対応で機械的に確認。テストは flock + CARGO_BUILD_JOBS=2 + 専用 target (終了後削除)。

## 行別マップ (アドレス → 編集ファイル)
- 006811b0: step2-scratch-reatk-b1-680000b/crate/src/m01.rs
- 006862f0: step2-scratch-reatk-b1-680000b/crate/src/m03.rs
- 006869d0: step2-scratch-reatk-b1-680000c/crate/src/m03.rs
- 00698310: step2-scratch-reatk-b1-680000/crate/src/m06.rs (+ anim_update_gates テスト復元)
- 00699d80 / 0069e4e0: step2-scratch-reatk-b1-680000a/crate/src/m04.rs
- 00699dc0: step2-scratch-reatk-b1-680000a/crate/src/m05.rs
- 0069d980 / 0069c6f0: step2-scratch-reatk-b1-680000d/crate/src/m05.rs
- 0068beb0: step2-scratch-reatk-b1-680000c/crate/src/m07.rs
- 0068a510: step2-scratch-reatk-b1-680000b/crate/src/m05.rs
- 0068f0d0 / 006931c0 / 0068f570: step2-scratch-reatk-b1-680000d/crate/src/m01.rs
- 00697f00 / 006969b0: step2-scratch-reatk-b1-680000c/crate/src/m10.rs
- 00686ee0 / 00694f20 / 006880d0: step2-scratch-reatk-b1-680000d/crate/src/m02.rs
- 006908e0: step2-scratch-reatk-b1-680000c/crate/src/m04.rs
- 00691390: step2-scratch-reatk-b1-680000d2/crate/src/m02.rs
- 00692c70: step2-scratch-reatk-b1-680000c/crate/src/m09.rs
- 00693aa0: step2-scratch-reatk-b1-680000d2/crate/src/m01.rs
- 006954a0: step2-scratch-reatk-b1-680000d/crate/src/m03.rs
- 0069ecb0: step2-scratch-reatk-b1-680000d/crate/src/m04.rs

## 進捗
(行ごとに追記)
- 006811b0 DONE: 零化を外側 if 直下へ移動、フェードのみ内側。判別テスト (d710=false / m54>=255 でも零化・フェード無し) 追加。
- 006862f0 DONE: deadline/ticks を u32 化、計算は f64→i64→下位32bit。判別テスト 巻き戻し (0xffff_ff00+1000ms→744)。統合テスト trace_expectations_a の deadline 型も u32 へ追随。
- 0068a510 DONE: f32 事前丸め除去 ((u32 as f64)*定数→f32 一回格納)。判別値 raw=16777217 で正典値 0.024543695151805878 を固定、事前丸め形と異なることも assert。
- crate 680000b テスト: exit 0, 83 passed (8+24+24+19+8), 0 failed。log: vv-96/logs/test-b.log
- 00698310 DONE: play のみ条件内、call17/move/follow 無条件化。anim_update_gates の VV-91 期待値を変更前 (kind==1 で [call17,move,follow]) へ復元。
- 00699d80 DONE: tile_active のみ tile 条件内、global_refresh 無条件、flags 解除は state 存在のみ、active=true 無条件。判別テスト差し替え。
- 0069e4e0 DONE: 末尾代入・音響削除を flag の外へ。flag=false 判別テスト差し替え。
- 00699dc0 DONE: apply を related ブロックの外へ (enabled && service のみ)。判別テスト差し替え。
- 006869d0 DONE: キー9/0xb を v==0 ブロック内へ移動 (繰り返し期限の解釈は不変更)。判別テスト差し替え。
- 0068beb0 DONE: (a) 非ヒット時の since_found クリアを無条件化、停止ログのみ動作中条件。(b) dt・減衰を double 計算化。判別値テスト (dt=1000ms で 0.09090910851955414) 追加。
- 00697f00 DONE: 除算を f64 化、f11c を f32 化し angle2 と同値格納。判別テスト追加。
- 006969b0 DONE (保留解消): 機械語で裏取り (0x696a4c-0x696a72: [0x1075b28]!=0 && [0x1075cac]==0 && flag105==0 でリターン先 0x696f34 へ分岐)。units.json のシンボル ?DAT_01075b28@@3_NA / ?DAT_01075cac@@3_NA は bool 大域でアドレスは名前内蔵値と一致。正典他所の IsGamepad() 定義 (同ファイル行14938) でも対は「ゲームパッド入力有効」の意味。seam を gamepad_mode / gamepad_overridden の2入力に置換し、本体で正典式の否定条件を計算。判別テスト追加。
- 00692c70 DONE: 部位相違側は (current!=value || value==255) かつ状態!=1 のときだけフェード無し、それ以外は無条件 fade_to_value。判別テスト追加。
- 006908e0 DONE: ラッチ (中央寄せで立ち呼び出し間保持、選択で消去) を導入し >3/4 ブロックをゲート。第1パスは改善ごとに選択、第2パスに「現在選択中そのものではない && 重複データ一致」条件追加。判別テスト3件追加。
- テスト: crate 680000 exit0 56 passed / crate 680000a exit0 79 passed / crate 680000c exit0 43 passed。全て 0 failed。logs: vv-96/logs/test-{base680000,a,c}.log
- 0068f0d0 DONE: パーセント計算を double 化 (bonus は整数入力へ変更)。判別値 0.29→"28%" 追加。既存テストの 0.7→"70%" は float 形に合わせた値だったため正典値 "69%" へ修正 (double では 69.99… 切り捨て)。
- 0068f570 DONE: bound_x>=1.0 の捏造早期リターンを削除、差し替えは <1.0 の単文のみ。判別テスト追加。
- 006931c0 DONE: 本体を正典フローへ再構成 — 入口ゲート (対象なし/閉鎖中→false)、状態1は点灯処理を lit 時のみ+末尾呼び出し毎回、状態3は末尾処理 (完了済み対象で 3→2、未完了では 2000ms 補完へ)、未完了ブロックは戻らず再計算→完了ブロック (全肢完了 && 次候補なしの時のみ; 準備呼び出し群・e370・条件付き ed00(1)・前回対象 fallback を含む) →次候補→値ループ→第2完了ブロック。判別テスト3件追加。
- 00686ee0 DONE: status_effects_build を再構成 — 保留ゲート反転を修正 (保留中は即戻り、入口で立てて落とさない)、タイルは放射線コンテナのエントリのみから構築 (上限なし)、メイン側に名前付き効果文字列構築 (区切り連結・大きさ0除外・末尾 0x1005 書き込みイベント) を追加、高さは min(8, 採用件数)*タイル高さ。判別テスト3件追加。
- 00694f20 DONE: queue_cancel の先行除去に queued_type != 9 ゲート追加。queue_add はカウンタ増分を型付き判定直後 (部位名経路の即時リターン前) へ移動、戦闘名に (対象あり・武器あり・非近接・武器種別 != 10) サブゲート追加 (不成立時は対象名のみ)。判別テスト3件追加。
- 006880d0 DONE (軽微): status_list 初期化を add_head 13件より前へ移動、パーク一覧初期化直後の call_6863b0 イベント追加。順序判別テスト追加。
- 006954a0 DONE: 本体を再構成 — 前段 (部位タイル構築/ed00(1)/ラッチ/ブロック戻り/可視更新)、スティックはゲームパッド経路のみ右軸 9/10・0x21f1 閾値で flag6/flag10+時刻記録、解放チェーン (d9c0→HS(3) / flag6→HS(3) / d990→HS(2) / flag10→HS(2)) + flag9、0x10 キー状態機械を確定入力より前へ分離、確定は (状態2 && first フラグ) でのみキュー確定+命中率再計算、サイクル後ブロック (状態 != 4)、コスト上書き 0、AP タイル分岐、キャンセル分岐 (後始末して戻る)、AP 不足イベントを tile12_fa3:1 へ修正。判別テスト3件追加。
- 0069ecb0 DONE: controller_body が available 引数を受け取り入口ゲートへ渡すよう修正。判別テスト追加。
- 0069c6f0 DONE: 不足イベント追加 (画面オブジェクト取得、94/FC/104 クリア、150/154/A4 クリア、モデル移動・更新、形状無効化と ZBuffer 付与の分離、光源フォールバックの attach/加算/更新/末尾呼び出し)、スケール適用を読み込み条件から無条件化。判別テスト追加。
- 0069d980 DONE: call_699c10_0 を登録条件の外 (無条件) へ移動、ボタン形状解決イベント追加。判別テスト追加。
- 00693aa0 DONE: CreatedTarget を部位リスト形へ変更 (骨全部 + 武器部位 14、空なら種別2/[-1])、フォールバックは found を変えないよう修正 (fallback_found 入力を廃止)。判別テスト2件追加。
- 00691390 DONE: texture_ok の捏造失敗ゲートを削除 (生成+有効化は無条件)。最終ブロックにルート深度書き込み (trait 0xfa7 == 6006.0 || 102.0 のとき。102.0 は参照 exe の .rdata 0xe04a70 を実読して確定) と clear_flag743e イベント追加。判別テスト追加。

## 最終テスト結果 (flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済み)
- 680000: exit 0, 56 passed, 0 failed (vv-96/logs/test-base680000.log)
- 680000a: exit 0, 79 passed, 0 failed (vv-96/logs/test-a.log)
- 680000b: exit 0, 83 passed, 0 failed (vv-96/logs/test-b.log)
- 680000c: exit 0, 43 passed, 0 failed (vv-96/logs/test-c.log)
- 680000d: exit 0, 49 passed, 0 failed (vv-96/logs/test-d.log)
- 680000d2: exit 0, 21 passed, 0 failed (vv-96/logs/test-d2.log)
- 合計 331 passed, 0 failed。FULLTEST は未実行 (停止指示中)。

## 完了
MISMATCH 24行 + HOLD 1行 (006969b0) の全てに修正を適用し、各行に正典値・正典形で固定した判別テストを付けた。仕様と正典本文が食い違う箇所は無かった (00697f00 の定数 102.0 と 006969b0 のゲートは機械語/.rdata で追加裏取り)。

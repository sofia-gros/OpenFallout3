# S2-VV-168 STATUS (f3blk_00420000_o2.cpp 3行の修正)

- 開始 2026-12-08 13:01 JST。実装レーン（判定はしない。再照合は別 RA レーン）。
- 対象: 0042fa80 / 004346d0 / 004353f0（RA-177 が MISMATCH とした3行）。RA-177 の記述は主張として扱い、下記で正典本文＋バイナリにより自分で裏付け済み。
- バイナリ: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 — 自分で確認（課題値と一致）。
- 正典: f3_decomp/src/f3staging/f3blk_00420000_o2.cpp（46,800行）。

## 裏付け結果（正典本文＋バイナリ、いずれも自分で確認）

### 1. 0042fa80（無条件呼出のガード化）— RA-177 の指摘は正しい
- 正典本文 行37073-37090（Owner::FUN_0042fa80）: `if(related && !asset.value) asset.FUN_00424a00(related->asset);` — related->asset が null でも呼出は実行され、引数に null が渡る。
- バイナリ 0x42fab5-0x42fac9: related(+0x2c) の null 検査→asset.value(+0x30) の 0 検査→`mov eax,[related+0x30]; push eax; call 0x424a00`。引数の null 検査は無く、無条件に push して呼ぶことを実バイナリで確認。
- 下書き（reatk-b1-420000c c12.rs route_task 行64-92）: `related_asset: Option<u32>` に related の有無と asset の有無を畳んでおり、`if let Some(a)` のときだけ assign イベント。related 有・asset=null の場合に呼出が落ちる。欠陥の構造（2つの独立した null 性を1つの Option に畳んだこと）まで特定。
- 他要素: state<4 / tasks 非空（tasks 無しは空扱い）/ state==6 の早期 return 順序、direct 条件の評価順序（asset→player 比較→セル検査→参照検査→追加検査の否定）、特殊判定2件の短絡順序、queue/io 分岐は正典・バイナリ（0x42fad1-0x42fb57）と一致。

### 2. 004346d0（大域再読の snapshot 化）— RA-177 の指摘は正しい
- 正典本文 行32216-32270（Obj4346d0::FUN_004346d0）: 入口で sentinel を読み前半呼出、セル走査の後に `sent2` として大域を読み直し、後半呼出の有無を決める。
- バイナリ: 0x4346e3 `mov ecx,[0x1071564]`（第1読取）→走査→0x43477a `mov ecx,[0x1071564]`（第2読取、別命令で再読）。再読を実バイナリで確認。
- 追加で確認した差異: 格子サイズ大域もバイナリでは走査中に再読される（0x434700 の初回読取に加え、各反復末尾 0x434740 / 0x43476b で再読してループ条件に使う）。下書きは入口の grid_size 固定値で回すため、これも snapshot 化の一種として併せて復元する（条件評価のたびに読み直す形）。
- 下書き（reatk-b1-420000b b07.rs update_cells_flag 行93-140）: 入口引数 `sentinel: u32` を走査前後で再利用。欠陥を確認。
- 他要素（管理大域無しで return、flag 別呼出、状態6/3 の分岐と呼出順序、!flag の管理呼出、子のフラグビット ±1 と通知 (!flag)、時刻 0.0 のノード更新）は正典・バイナリと一致。

### 3. 004353f0（IncRef の脱落）— RA-177 の指摘は正しい
- 正典本文 行17661-17690: `spTexture = FUN_0082f530(...)` はスマートポインタ代入。同ファイル行6928-6940 のスマートポインタ代入定義: 相異なる場合のみ「旧値 DecRef→格納→新値 IncRef」。
- バイナリ: 生成呼出 0x82f530 の直後 0x4354e2-0x4354e5 で代入演算子 0x8e9650 を呼ぶ。その実体（0x8e9650-0x8e968f）: old!=new のとき old 非 null なら InterlockedDecrement（0 で DeleteThis 呼出）→格納→new 非 null なら InterlockedIncrement。順序まで実バイナリで確認。
- 冒頭の `spTexture = 0` はバイナリ 0x435418-0x435439 で旧値 DecRef（0 で DeleteThis）→0 格納の形。下書き assign ヘルパは DecRef のみで、生成結果の代入でも IncRef が落ちる（下書き doc 自身も「代入は旧値を DecRef」とのみ記述、行215-225）。欠陥を確認。
- 他要素（キャッシュ引きで return、種別6、存在確認 && quiet で return、一時停止/再開、後処理、!quiet でログ）は正典・バイナリと一致。

## 作業計画
- 新規クレート ~/workspace/openfallout3/vv-168/crate/ に3関数を正典どおり実装（下書きツリーは無編集）。
- 弁別テスト: 呼出回数・評価時点・参照カウント増減を数えるテストを書き、旧形（下書き相当）に戻したスクラッチで失敗することを確認してから採用。
- テスト実行は flock 直列化・CARGO_BUILD_JOBS=2・専用 target、終了後 target 削除、ログ実読で件数確認。

## 進捗
- [x] 正典・バイナリ裏付け（上記）
- [x] クレート実装
- [x] 弁別テスト＋旧形での失敗確認
- [x] テスト全実行・件数記録

## 実装結果（新規クレート ~/workspace/openfallout3/vv-168/crate/、下書きツリーは無編集）

### 1. 0042fa80 → src/route.rs `route_task`
- 関連の有無 (`has_related`) と関連側資産 (`related_asset: Option`) を分離。
- `has_related && asset が無い` とき引き取り呼び出しを無条件に1回実行し、引数として関連側資産をそのまま（null なら null で）渡し、その値を自前の資産とする。旧形の `Some` ガードを除去。
- 述語（セル検査・参照検査・追加検査・特殊判定2件）はクロージャ化し、正典の評価順序と短絡（特殊224が真なら特殊220は評価されない等）を保持。

### 2. 004346d0 → src/cells.rs `update_cells_flag`
- センチネル入力を値から「大域を読むクロージャ」に変更。入口で1回読み前半呼出を決め、セル走査の後にもう1回読み直して第2呼出を決める（読み取りは管理大域がある場合にちょうど2回）。
- 併せて復元した追加差異: 格子サイズも値からクロージャに変更し、ループ条件の評価のたびに読み直す（バイナリ 0x434740/0x43476b の再読に対応）。

### 3. 004353f0 → src/texture.rs `load_texture` + `assign_smart`
- 代入ヘルパを完全なスマートポインタ代入に復元: 値が相異なる場合のみ「旧値 DecRef（0 で破棄）→格納→新値 IncRef」。順序はバイナリの代入演算子実体 0x8e9650 の順序どおり。
- 冒頭の 0 代入・生成結果の代入の両方に同じヘルパを使用（0 代入では増加なし、同値代入では増減なし）。

## テスト実測（ログを実読して計数）

- 実行方式: `flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 CARGO_TARGET_DIR、終了後に target を削除済み。ログ: vv-168/test-fixed.log / vv-168/test-oldform.log。逆アセンブル証跡: vv-168/dis_42fa80.txt / dis_4346d0.txt / dis_4353f0.txt。
- 修正形: **21 passed / 0 failed**（route 7件・cells 7件・texture 7件）。
- 弁別確認: 3欠陥を旧形に戻したスクラッチコピーでは **12 passed / 9 failed**。失敗したのは各欠陥の弁別テストを含む以下9件で、3欠陥すべてがテストで検出可能であることを確認:
  - route: assign_called_once_with_null_when_related_asset_is_null
  - cells: second_call_uses_reread_value_cleared_during_scan / second_call_uses_reread_value_set_during_scan / sentinel_read_exactly_twice / grid_size_reread_during_scan
  - texture: created_texture_gains_reference_on_assign / assign_decrements_old_then_increments_new / same_value_assign_is_noop / full_order_and_failure_log
- スクラッチコピーと target は削除済み。台帳フリップなし、PC 未接触。

## 完了（2026-12-08）
- 3行とも RA-177 の指摘を正典本文＋バイナリで独立に裏付けたうえで修正。判定は行っていない（再照合は別 RA レーンの担当）。

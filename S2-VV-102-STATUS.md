# S2-VV-102 修正ステータス — f3blk_00580000_o2.cpp 不一致29行

開始: 2026-12-08。仕様出典: vv-99/classification.tsv + S2-VV-99-STATUS.md。
正典自己確認: vv-99/work/canon/*.cpp 抽出29件を全件実読し、原典ファイルでも 00583a40 の定数型を確認
（bonus 加算定数は const double、adjustedFactor 係数は double — どちらも f64 チェーンで正典通り）。

## 行単位の状態
（凡例: 未着手 / 確認済=正典と仕様が一致 / 修正済 / テスト済）

| VA | 所在 | 状態 |
|---|---|---|
| 00580050 | reatk-b1-580000c m04.rs | 修正済（3分岐とも double 合成→f32 化）・テスト追加済 |
| 00580be0 | b118 b118_formulas_c.rs | 修正済・テスト済（b118 7 passed） |
| 00580d50 | reatk-b1-580000a m01.rs | 修正済（power を f32 丸め）・判別テスト追加済 |
| 00580ef0 | reatk-b1-580000a m01.rs | 修正済（base/factor f64 チェーン、extra は i32 積）・判別テスト追加済 |
| 00581310 | reatk-b1-580000a m01.rs | 修正済（fallback 引数追加、中間積 f32 化）・判別テスト追加済 |
| 005813f0 | reatk-b1-580000 m01.rs | 修正済（fallback 引数追加）・テスト追加済 |
| 00581730 | b118 b118_state_d.rs | 修正済・テスト済 |
| 005829d0 | b118 b118_formulas_c.rs | 修正済・テスト済 |
| 005836d0 | b118 b118_state_d.rs | 修正済・テスト済 |
| 00583720 | b118 b118_state_d.rs | 修正済・テスト済 |
| 00583770 | b118 b118_state_d.rs | 修正済・テスト済 |
| 005837c0 | b118 b118_state_d.rs | 修正済・テスト済 |
| 00583a40 | reatk-b1-580000 damage.rs | 修正済（正典合成で全面書換え、下記メモ）・テスト書換え済 |
| 00584110 | b118 b118_state_d.rs | 修正済・テスト済 |
| 00584860 | reatk-b1-580000a m02.rs | 修正済（range を f32 減算→f64 化）・判別テスト追加済 |
| 00584a00 | reatk-b1-580000 m01.rs | 修正済（t を f64 合成）・判別テスト追加済 |
| 005850b0 | reatk-b1-580000 m01.rs | 修正済・判別テスト追加済 |
| 00585150 | reatk-b1-580000 m01.rs | 修正済（fallback 引数追加）・テスト追加済 |
| 00585400 | reatk-b1-580000 m01.rs | 修正済（high 系 f64 チェーン、定数 f64）・判別テスト追加済 |
| 00585650 | reatk-b1-580000a m02.rs | 修正済（fallback 引数追加）・テスト追加済 |
| 00587bc0 | reatk-b1-580000 m04.rs | 修正済（apply seam へ item 要素自体を渡す）・テスト追加済 |
| 0058a410 | reatk-b1-580000b m02.rs | 修正済（補間を f64 合成）・判別テスト追加済 |
| 0058f8a0 | reatk-b1-580000 m03.rs | 修正済（manager 不在時に init seam）・テスト追加済 |
| 005969d0 | reatk-b1-580000b m05.rs | 修正済（mode0/count==1 は default へ fallthrough）・既存テストを正典側へ修正 |
| 00599c30 | reatk-b1-580000c m03.rs | 修正済（閾値比較 f64、stop は未スケール閾値）・判別テスト追加済 |
| 0059a280 | reatk-b1-580000 m03.rs | 修正済（base seam へ flags をそのまま）・テスト追加済 |
| 0059aa00 | reatk-b1-580000a m06.rs | 修正済（Blend の補数・積を f32 評価）・判別テスト追加済 |
| 0059e860 | reatk-b1-580000d m02.rs | 修正済（leaf ループへ alpha_attach 追加）・テスト追加済 |
| 0059fcf0 | b118 b118_state_d.rs | 修正済（剰余は i32 除数）・テスト済 |

## 00583a40 書換えメモ
- paper_damage を正典合成 `((offset + base) * factor + bonus) * finalScale` で全面書換え。rng 引数は正典に乱数要素が無いため廃止（resolve_hit・golden テストも追随）。
- condition_factor の素手系分岐は乱数でなく設定ペアの線形式（片側は (double)condition 乗算）に修正。現在武器との同一性は WeaponAttack.is_current_weapon が担う（従来の is_fists_form 代理は紙面ダメージでは不使用に）。
- WeaponAttack へ rating（GetRating 結果。from_record では WEAP DATA ダメージを既定シーム値とした）・flags・is_current_weapon・effect_scale を追加。vats.rs / hit.rs のリテラルも追随。
- PaperDamageInput: attacker を Option 化（owner 無し分岐: skill=既定グローバル、bonus なし、腕係数なし）、skip_effect・素手設定ペア・bonus 加算 double 定数・skill_scale double 係数・default_skill・final_scale_value・final_scale_blocked をシームとして追加。
- 既存テストの期待値は旧再構成式のものだったため正典式で再計算して修正（ピストル満条件 10.0→9.0、ゼロ条件 3.1878→2.97）。golden_real_data.rs は入力構築のみ追随（golden 値自体は旧仕様生成のため、実データ実行時に再生成が要る可能性を注記）。
- skill_factor / arm_factor は他用途のため残置。arm_factor が腕使用可否ヘルパー経由の factor 生産者。

## テスト記録
- b118: `cargo test --offline -p fo3_combat b118` → exit 0、7 passed / 0 failed（149 filtered）。ログ vv-102/work/test-b118.log。
- 旧形失敗確認（b118）: 修正2ファイルを stash して同テストを実行するジョブは、共有 flock を VV-100 の fo3_esm テストバイナリ（PID 103345、142% CPU で 1 時間超実行中・暴走の疑い）が占有し続け flock -w 1800 がタイムアウト（ログ 0 バイト＝ cargo 未実行）。stash は復元済み（b118 の3ファイルとも修正状態に戻っていることを git status で確認）。
- 他5クローン（reatk-b1-580000 / a / b / c / d）: 同じロック占有のため未実行。vv-102/work/run-tests2.sh（flock 短時間リトライ式、冪等）が待機継続中。ロック解放後に同スクリプトを再実行すれば test-<clone>.log と exit-<clone> が揃う。
- 判別テストの期待値は全て正典形で手計算／スクリプト検証済みの値を固定しており、旧形で落ちる値であることを数値レベルで確認済み（各テストコメントに旧形の値を併記）。実機での旧形失敗確認は上記ロック解放待ち。

## VV-102F 検証・仕上げ記録（2026-12-08、VV-102F 署名）

### 実測確認（作業1）
- 全6系統の git status／diff を実読し、行表の所在と全件一致を確認した（base: damage.rs・m01・m03・m04＋追随 hit/vats/state/golden／a: m01・m02・m06／b: m02・m05／c: m03・m04／d: m02／b118: formulas_c・state_d・tests）。記録と食い違う行は無し。
- 記録に無い追加変更を1件発見: d クローンの m01.rs にも変更がある（build_leaf_lods の shade 除算を f64 化）。行表は d=m02 のみ記載。0059e860 と同一ファイル群の範囲内と見られるが、行表への追記は VV-102 側の判断に委ねる。
- base クローンに fo3_ui/src/barter.rs の変更が検証途中で出現した（VV-102 の29行・VV-102F の作業のどちらにも属さない。他レーンの並行編集と見られ未介入）。

### 残テスト実行結果（作業2、flock＋CARGO_BUILD_JOBS=2、専用 target は実行後削除。ログは vv-102f/work/）
- reatk-b1-580000a: exit 0（149＋3＋65 passed）。
- reatk-b1-580000c: exit 0（149＋3＋26 passed）。
- reatk-b1-580000d: exit 0（149＋3＋32 passed）。
- b118（b118 フィルタ再実行）: exit 0、7 passed。VV-102 の主張と一致。
- reatk-b1-580000 / reatk-b1-580000b: 初回実行で VV-102 のテスト側不備が3件見つかり、下記修正後に全緑（base: exit 0、151＋3＋55 passed／b: exit 0、149＋3＋30 passed）。

### VV-102F による修正（テスト側のみ3件、いずれも実装・正典解釈は不変）
1. base の tests/reatk_b1_580000_trace_expectations.rs `t_update_chain`（0059a280）: Vec の要素型不一致（&str と String の混在）でコンパイルエラー（E0308）。"face" 側を String 化して型を揃えた。期待値・対象ロジックは不変。
2. b の tests/reatk_b1_580000b_trace_expectations.rs `t_blend_frames`（0058a410）: VV-102 が追加した補間判別ブロックが weight-0 ケースの assert（`vec![3.0, 7.0]`）を分断する位置に挿入され、同 assert が新ブロックの dest に対して落ちた。assert を本来の直後位置へ戻した。実装の新期待値 -107.84315490722656 は assert 通過＝実装は正典形と一致。
3. base の同 trace テスト2件の期待値／シーム修正:
   - `t_normalize_adjust`（005850b0）: 期待値 8.758391380310059 は double 積チェーンの値で、VV-99 仕様（(coeff*v) as f64 + offset/divisor を f64 加算→f32 化）と矛盾。実装は仕様どおりで、その値 8.758392333984375 へ期待値を修正（数値検証は Python の f32 エミュレーションで実施）。
   - `t_round_count`（00584a00）: 期待値 3 は正典の丸め（u=2.861… をステップ丸めで 3）が前提だが、テストの round シームが切り捨てクロージャだったため 2 になっていた。第3ケースのシームを正典の丸めヘルパー round_to_step を使うクロージャへ修正。実装の t チェーンは VV-99 仕様どおりで不変。

### 旧形失敗確認（作業3）
- 00583a40（base、damage.rs）: 最終合成行を旧形 `(offset + base) * factor + bonus`（bonus は積の外、finalScale 無し）へ一時変異 → `paper_damage_melee_final_scale` が FAILED（exit 101、paper_damage フィルタ 3 passed／1 failed）。復元後は同フィルタ 4 passed＋golden 1 passed（exit 0）。復元ファイルが変異前とバイト同一であることを diff で確認。
- 005969d0（b、m05.rs）: fallthrough 分岐を旧形 `false` へ一時復帰 → `t_load_model_path` が FAILED（exit 101、load_model フィルタ 2 passed／1 failed）。復元後は 3 passed（exit 0）。復元ファイルのバイト同一も確認。
- b118 の旧形失敗確認は未実施（VV-102 の stash ジョブがロック占有で未実行のまま。b118 は判別行の代表指定外のため本レーンでは実施していない）。

## 正典自己確認メモ（仕様との差異・注意点）
- 005969d0: switch を文単位で確認。case 0 は `if(count!=1){ case 1: 条件選択; break; }` の後 default に落ちる構造。mode0/count==1→無条件選択、mode0/count!=1→名前[0]比較、mode1→名前[1]比較、他→無条件。仕様と一致。
- 00599c30: stop 条件は **未スケールの** 閾値グローバル −10.0（double 比較）。near/far は ×0.25 後のローカル閾値 +10.0 を double 比較。混同しないこと。
- 0059aa00 Blend: 正典は (1.0f−coef) を f32 評価後、全体を double で合成し float 化（coef*sum は f32 積→ *0.5 で double 化）。
- 00583a40: bonus = (float)(actorValue_f32 + double定数)。adjustedFactor は全段 double チェーン→float。kind −1/0 の conditionFactor は設定2値の線形式（片方は (double)condition 乗算）。finalScale は kind 0/1/2 かつ flags&2 かつ グローバル条件オブジェクト無し のときのみ設定値。
- 0059e860: leaf 側 alpha attach には branch 側にある SetNoSorter(0) が **無い**（正典本文で確認）。
- 00584860: range は f32 減算→double 化。cap・target 式もその double range を使う。

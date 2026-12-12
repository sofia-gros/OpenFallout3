# S2-NEXTWAVE-B132 STATUS
- レーン: B132 draft (VM のみ、PC 全面禁止・ゲーム中)
- 開始: 2026-12-06 17:14 JST
- モード: 下書き最大化（flip なし、台帳 TSV 書き換えなし、RA/CK 割当なし）
- 事前承認: プロジェクトワークツリーでの git/ビルド/テストはオーナー事前承認済み（2026-11-26 恒常承認＋2026-12-06 11:48）。実行リスク通知が付いても止まらない。
- 対象: typefamily.tsv の B132 バンドル集合から直接抽出 = 432行（全て ledger-S002.tsv、原典ファイル src/f3staging/f3blk_00420000_o2.cpp）
  - family: HAND 432 / HELD 列: 0行 / GEN-CLEAR: 0行
  - verdict: 関数がない未実装 431 / 関数あるが中身が違う 1
  - VA 範囲: 00420030 – 0044edb0
  - 原典本体: f3_decomp の当該ファイルに 431 件の @f3 マーカー本体を確認（読取専用テキストとして参照）。残り 1 件 VA 0044edb0 は同ファイルにマーカー無し → named-hold 候補（units.json 照合は未実施）。
  - 本体行数分布: <=20行 74 / 21-40行 97 / 41-80行 123 / 81-160行 94 / >160行 43（合計 40,485 行）
- scratch: step2-scratch-nextwave-b132/（rows.tsv, bodies/*.cpp 抽出済み）
- クローン: vm-drafts/b132（git clone --local from BASE、branch nextwave-b132-draft、user.name/email 設定済み、push なし）
- 進捗: 抽出・クローン完了。実装開始。
- 17:2x 実装方針: 配置先 = crates/fo3_gamebryo_core に b132_* モジュール群を追加。呼び先・大域値は名前付きシーム（クロージャ/引数）として分離。テスト期待値はトレースからのみ作成し実装に先行させる。
- 17:3x 第1群実装: b132_values.rs / b132_calls.rs / b132_list.rs（原典 65 本相当）を作成し lib.rs 登録。cargo check+test を flock 取得内で実行中（待ち計測中）。
- 第2群 b132_more.rs（原典 24 本相当）を作成済み（lib.rs 登録は第1群の検証完了後）。
- 注記: 0x00421cf0 の複製ループで原典は value=null のノードでも memcpy を試みる（未定義動作相当）ため、移植側は value 無しノードでは複製をスキップする（オーナー規則: 未定義動作は一致対象外）。

## 最終結果（2026-12-06 18:1x JST）
- 対象行数: 432（全て ledger-S002.tsv、原典 src/f3staging/f3blk_00420000_o2.cpp、HAND 432、HELD 0、GEN-CLEAR 0）
- 実装（下書き）: 107 行 — 配置先 crates/fo3_gamebryo_core/src/b132_values.rs, b132_calls.rs, b132_list.rs, b132_more.rs, b132_more2.rs（全て400行以内、lib.rs 登録済み）。呼び先・大域値・vtable・型トークンは名前付きシーム（クロージャ引数）として分離し発明していない。
- 部分実装: 0 行
- 保留（named-hold）: 325 行 — 行ごとの理由は step2-scratch-nextwave-b132/holds.md に全件記録。内訳: 原典ファイル内に本体マーカー無し 1 行（0x0044edb0、units.json 照合が必要）、大規模本体（>160行）等の未着手 324 行（偽スタブは作らず次波レーン待ち）。
- テスト実測: cargo check --offline --tests 成功。cargo test --offline -p fo3_gamebryo_core b132 → 60 passed / 0 failed（1013 filtered out、実際に60件実行されたことを出力で確認済み）。期待値はトレースからのみ作成。
- 命名 grep: 自分の .rs 全体で FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_ → 0 件。
- flock: 取得3回（初回＋再取得2回）。総所要 run1 882s / run2 1051s / run3 1573s（並行レーン b130/b131 等との競合で待ちが支配的、ビルド自体は最終回 check 9.67s）。再取得が規定の1回を超えた理由: run1/run2 ともテストコード側のコンパイルエラー4件（E0308/E0499、実装コードではなくテストの型推論・借用エラー）で、check.log で全件収集してから一括修正したため。最終回で全緑。
- CARGO_TARGET_DIR はプライベート（target-b132）を使用し実行後削除済み。
- コミット: da5f56b（branch nextwave-b132-draft、ローカルのみ・push なし）
- 台帳 TSV 書き換え・flip: なし。

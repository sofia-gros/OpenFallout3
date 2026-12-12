# S2-VV-85 状態 — INV-14 調査2a／2b の修正レーン

開始: 2026-12-07 22:41 JST。編集対象はスクラッチ
`step2-scratch-reatk-b1-540000/` のみ。PC 不使用、vm-drafts 同期なし。

## 行1: 0054f830 (g1k, creature essential 分岐)

- 適用仕様 (INV-14 調査2a): essential 条件の第2選言を `(!inp.teammate)` →
  `(inp.player_c200 && !inp.teammate)` に変更（既存フィールド使用、1要素）。
- 正典での自己確認: **一致を確認**。
  - `f3_decomp/src/f3staging/f3blk_00540000_o2.cpp` の TESCreature 本体:
    `IsEssential() && !IsInCombat() && activator == player &&
    ((GetHasKnockedState() && !knocked-fun) ||
     (player->c200-gate() && !IsPlayerTeammate())) && !fun3` の形を目視確認。
  - ゲート実体は `f3blk_00440000_o2.cpp` の該当関数で
    `(flags & 0x400) && !(flags & 0x800)` であることを目視確認（定数ではない実ゲート）。
  - 仕様との食い違い: なし。
- 修正: 適用済み。`src/g1k.rs` の essential 条件の第2選言を
  `(inp.player_c200 && !inp.teammate)` に変更（1要素のみ、新規フィールドなし）。
- テスト: 判別テスト `vv85_creature_essential_second_disjunct_needs_player_gate`
  （tests3.rs）を追加。ゲート偽の入力域（essential・非戦闘・activator=player・
  非 knocked・非 teammate・fun3 偽・player_c200 偽）では essential イベント
  （menu:1:target:2 / msg:pickpocket）が一切出ずトレース空であること、
  同入力域で player_c200 真にすると menu:1:target:2 が出ることを固定。
  旧形（!teammate のみ）では前半が失敗する判別力あり。実行結果は下記ログ節。

## 行2: 00558640 (g1h, head attach 生成分岐)

- 適用仕様 (INV-14 調査2b): `HeadAttachIn` に race 有無の入力を追加し生成条件に加える。
  ゲート偽では generate:* を出さず first/second は false のまま（warn:no-roots 経路、
  attach/play なし、skeleton update のみ）。二次要素: 生成結果の各 root の有無も
  入力でモデル化する。
- 正典での自己確認: **一致を確認**。
  - `f3blk_00540000_o2.cpp` の HeadObject 本体:
    `if (!unk1a4 && !unk1a8 && unk110) { unk110->generate(&firstRoot,&secondRoot,this,0,0,0);
    unk1b0 = race-partition の格納; unk1a4 = firstRoot; unk1a8 = secondRoot; }`
    を目視確認。続く `if (!firstRoot && !secondRoot) warn` と root ごとの
    attach ブロックも確認し、生成 root が独立に null になり得る前提を確認。
  - 仕様との食い違い: なし（race-partition の格納元は正典本文では GetRace 経由の
    表現だが、生成が起きたときのみ格納される点は仕様どおり）。
- 修正: 適用済み。`src/g1h.rs`:
  - `HeadAttachIn` に `race_present: bool`（race ポインタ有無）と
    `gen_first: bool` / `gen_second: bool`（生成結果の各 root の有無）を追加。
  - 生成分岐の条件を `model_a.is_none() && model_b.is_none() && inp.race_present`
    に変更。生成時は `first = inp.gen_first; second = inp.gen_second;`
    （旧形の true 固定を廃止）。ゲート偽では generate:* なし・
    warn:no-roots・attach/play なし・update:skeleton のみ（既存の下流経路で再現）。
  - 既存テスト `vv80_head_generate_stores_race_and_caches_roots` は新入力
    （race_present / gen_first / gen_second = true）を設定するよう更新し、
    attach:first / attach:second の確認を追加。
- テスト: 判別テスト2件を追加。
  - `vv85_head_generate_requires_race_present`: 両モデル不在・race 不在で
    generate:* 皆無、warn:no-roots、attach なし、controller:play なし、
    update:skeleton あり、戻り値 false。旧形では失敗する判別力あり。
  - `vv85_head_generated_roots_are_independent`: race 有り・gen_first のみ真で
    attach:first のみ（warn なし）、両方偽で生成イベント後に warn:no-roots・
    attach なし。旧形の true 固定では失敗する判別力あり。

## テスト実行結果（ログ裏付け）

- ログ: `~/workspace/openfallout3/vv-85/cargo-test.log`（最終実行分）。
- 実行方法: スクラッチクレートで `cargo test`、flock
  （`~/workspace/.cargo-build.lock`）＋ CARGO_BUILD_JOBS=2 ＋専用
  CARGO_TARGET_DIR（`vv-85/target`、終了後削除済み）。
- 結果（ログの "test result" 行を実読）: **67 passed; 0 failed**
  （lib テスト 67件。doc テスト等 0件の行がもう1行あり）。
  新規 vv85 テスト3件はいずれも `ok` をログで確認。
- 途中経過: 初回実行は 66 passed / 1 failed。失敗は本レーンのテスト側の
  前提ミス（fun3=true の入力では essential 分岐自体が !fun3 条件で成立しない）
  であり、対象コードの不具合ではなかった。判別域を fun3 偽に直して再実行し全合格。

## 進捗ログ
- 22:41 着手、findings 読了、正典2行＋ゲート実体を自己確認完了。
- 修正2行＋判別テスト3件＋既存生成テストの入力更新を適用。
- cargo test: 初回 66/67（テスト前提ミス1件）→ 修正後 67/67 全合格（ログ裏付け）。
- 専用 CARGO_TARGET_DIR を削除済み。vm-drafts 同期なし、PC 不使用。
- 証明できない点・仕様との食い違い: なし（2行とも正典本文で自己確認し仕様と一致）。

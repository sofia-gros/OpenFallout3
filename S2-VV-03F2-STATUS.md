# S2-VV-03F2 STATUS (修正レーン VV-03F2 / 判定は別レーンの独立再監査)

- 開始: 2026-12-07 15:30 JST
- 対象: 正典 src/f3staging/f3blk_009a0000_o2.cpp、台帳 G029、VA 009bbc70 (create_symmetric_heightfield_agent、b078 系)。
- 作業ツリー: vm-drafts/vv-03 @ 49fc62b3f5f68c98cecb88828d5f4b8734bc4d6e (branch vv-03、rev-parse 実測確認済み、開始時 clean)。
- 欠陥根拠: 独立再監査 RA-03 (S2-RA-03-STATUS.md) の M1–M4。本レーンは判定しない。行の状態は「fixed — awaiting independent re-audit」まで。

## 正典の自分での再確認 (2026-12-07、f3blk_009a0000_o2.cpp 1424行〜の本体 + 台帳 G029 行182)

正典要素:
- C1. アロケータ解決: allocator = DAT_00d9b080(DAT_010f3170) の結果 (MemoryManager*)。
- C2. 確保: allocator->FUN_008f6d30(sizeof(hkpSymmetricAgent<hkpHeightFieldAgent>), 31)。sizeof = vtable 4 + memorySizeAndFlags/referenceCount 語 4 + unk08/0c/10/14 の 4語 16 = **24 (0x18)**。→ 引数は (24, 31)。
- C3. サイズ格納: agent->memorySizeAndFlags = sizeof = **24** (確保直後・構築前)。
- C4. __assume(agent != 0): 非ゼロ前提、実行時分岐なし (対応する移植要素なし=分岐を作らないことで一致)。
- C5. 配置構築: ::new(agent) hkpSymmetricAgent(first, second, input, manager)。そのコンストラクタは内側エージェントへ **(second, first, input, manager)** の順で渡す (ボディ入替、input/manager は順序どおり)。
- C6. return agent (構築したエージェントを返す)。

RA-03 の M1–M4 は上記と一致することを確認: M1=C2 のサイズ引数 24、M2=C3 の値 24、M3=C5 の第3・第4引数 input/manager、M4=C6 の戻り値。順序・ボディ入替・タグ 31 は既に一致 (RA-03 判定どおり)。

## 修正内容 (実施済み)

- 対象は b078_agents.rs の create_symmetric_heightfield_agent のみ。他行のコード・シームには触れない (呼び出し側・テストからの参照は grep で 0 件を確認済み)。
- 兄弟行 forward4 系の確立パターンに倣った: allocate シームは (size, tag) の 2 引数 (forward4 系の alloc と同形)、store_size シームは記録値 1 引数 (forward4 系の record_size と同形)、forward (構築) シームは 4 引数を受けて構築結果を返す形にした。変更はこの関数の呼び出し経路のみで、兄弟行のシーム署名は不変。
- 最終形:
  - 署名: `create_symmetric_heightfield_agent<A: Copy, I: Copy, M: Copy, R>(body_a: A, body_b: A, input: I, manager: M, allocate: &mut dyn FnMut(i32, i32), store_size: &mut dyn FnMut(i32), forward: &mut dyn FnMut(A, A, I, M) -> R) -> R`
  - 本体: `allocate(24, 31); store_size(24); forward(body_b, body_a, input, manager)` (末尾式として返す)

## 要素対応表 (正典 ↔ 最終移植、009bbc70)

| # | 正典要素 | 移植要素 (最終形) | 対応 |
|---|----------|----------|------|
| C1 | アロケータ解決 DAT_00d9b080(DAT_010f3170) | allocate シーム自体が解決済みアロケータの確保操作として注入される (兄弟行と同一のモデル) | 対応 (従前どおり) |
| C2 | 確保 FUN_008f6d30(sizeof=24, 31) — サイズ引数 24 とタグ 31 | `allocate(24, 31)` | **M1 解消**: サイズ引数 24 が現れる。タグ 31 も従前どおり |
| C3 | agent->memorySizeAndFlags = 24 (確保直後・構築前) | `store_size(24)` (allocate の直後・forward の前) | **M2 解消**: 記録値 24 が明示される (forward4 系の record_size(値) と同形) |
| C4 | __assume(agent != 0) (実行時分岐なし) | 分岐なし (何も追加していない) | 対応 |
| C5 | 配置構築: 外側は (first, second, input, manager) を受け、内側エージェントへ (second, first, input, manager) で渡す | `forward(body_b, body_a, input, manager)` — body_a=first, body_b=second | **M3 解消**: 入替済みボディ対の後に input (第3位置)・manager (第4位置) を正典順で渡す |
| C6 | return agent (構築したエージェント) | forward の戻り値 R を関数の戻り値としてそのまま返す (`-> R`) | **M4 解消** |

呼び出し順序: allocate → store_size → forward、正典の C2 → C3 → C5 と同順。

## スコープテスト (実測)

- 2026-12-07 15:3x JST、クローン vm-drafts/vv-03 で実行: flock -w 1800 ~/workspace/.cargo-build.lock + CARGO_BUILD_JOBS=2 + private target (target_priv_vv03f2) + cargo test -p fo3_physics (rustup toolchain 1.99.1 を PATH に明示)。
- 結果: unit **63 passed** / 統合 **1 + 2 passed** / doc 0 / **failed 0**、exit 0。ベースライン (63 + 3, 0 failed) と一致。
- private target は実行後に削除済み。

## 衛生チェック

- 逆コンパイル由来識別子 grep (触ったファイル b078_agents.rs): FUN_ / DAT_ / Cls_ / GlobalObjectO2 いずれも **0 件**。
- git diff は b078_agents.rs の当該関数 + doc コメントのみ (7 insertions / 6 deletions)。他行の変更なし。

## コミット

- vm-drafts/vv-03 (branch vv-03) にローカルコミット: **29f0a8ff7a4a6d76c80b5c60ea0d5a11dd1f0999** "fix(b078): carry size 24, input/manager and return in symmetric heightfield factory" (base 49fc62b)。push していない。作業ツリー clean (git status --porcelain 出力なし)。

## 結論

- 009bbc70: **fixed — awaiting independent re-audit** (本レーンは flip も合格判定もしない。M1–M4 の要素が最終形に現れることは上記対応表のとおりだが、判定は別レーンの独立再監査に委ねる)。
- FULLTEST は実行していない (オーナー停止指示どおり)。台帳・STEP2-STATUS.md・PC 統合ツリーには触れていない。

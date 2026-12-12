# S2-RA-05 STATUS (独立再監査レーン RA-05 / 実装者 VV-03F2・判定者 RA-03 と別人)

- 開始: 2026-12-07 15:33 JST
- 対象: 正典 src/f3staging/f3blk_009a0000_o2.cpp、台帳 G029 行182、VA 009bbc70 — 専用関数 create_symmetric_heightfield_agent (crates/fo3_physics/src/b078_agents.rs)。
- 最終形: vm-drafts/vv-03 @ commit 29f0a8ff7a4a6d76c80b5c60ea0d5a11dd1f0999 (git rev-parse で実測確認済み、作業ツリー clean)。
- 正典: f3_decomp/src/f3staging/f3blk_009a0000_o2.cpp の当該関数本体 (1424行〜) を自分で再読済み。台帳 G029 行182 の正典トレースとも突き合わせ済み (台帳トレースと正典本文は一致)。
- 履歴: RA-03 が MISMATCH (M1–M4 の要素欠落) と判定 → VV-03F2 が修正。本レーンはその修正の独立再監査であり、判定者は実装者と別人。
- コード編集・コミットは一切しない (読み取り専用監査 + テスト実行のみ)。

## 要素記録 (element-v1、正典側 ↔ 移植側)

正典側 (関数本体の計算トレース):
- C1. アロケータ解決: allocator = 解決関数(グローバルキー) の結果 (MemoryManager*)。
- C2. 確保: agent = allocator の確保操作(sizeof(対象型), 31)。対象型のレイアウトは vtable ポインタ 4 + memorySizeAndFlags/referenceCount 語 4 (各 2 バイト) + unk08/unk0c/unk10/unk14 の 4 語 16 = **24 (0x18)**。対称ラッパは追加フィールドなし。→ 引数は (24, 31)。
- C3. サイズ格納: agent->memorySizeAndFlags = sizeof = **24** (確保直後・構築前)。
- C4. 非ゼロ前提: __assume(agent != 0) — 実行時分岐なし。
- C5. 配置構築: return 式で ::new(agent) 対称型(first, second, input, manager) を構築。そのコンストラクタは内側エージェントへ **(second, first, input, manager)** の順で渡す (ボディ入替、input/manager は順序どおり)。
- C6. 戻り値: 構築した agent を返す。
- 呼び出し順序: C1 → C2 → C3 → C5/C6。

移植側 (最終形 29f0a8f、b078_agents.rs 193–197行):
- P1. allocate シーム自体が解決済みアロケータの確保操作として注入される (兄弟行と同一のモデル。RA-03 が従前形でもこの対応を認めた点であり、本行の観測可能要素は確保呼び出し以降)。
- P2. `allocate(24, 31)` — サイズ引数 24 とタグ 31。
- P3. `store_size(24)` — allocate の直後・forward の前、記録値 24。
- P4. 分岐なし (何も追加されていない)。
- P5. `forward(body_b, body_a, input, manager)` — body_a=first、body_b=second と対応づければ (second, first, input, manager) で、正典の内側渡しと同順。
- P6. forward の戻り値 R を末尾式として関数の戻り値でそのまま返す (署名 `-> R`)。
- 呼び出し順序: allocate → store_size → forward。

## 要素対応と M1–M4 の解消確認

| # | 正典要素 | 移植要素 | 対応 |
|---|----------|----------|------|
| C1 | アロケータ解決 | allocate シーム (解決済みとして注入、兄弟行と同一モデル) | 対応 (従前どおり) |
| C2 | 確保 (sizeof=24, 31) | `allocate(24, 31)` | **M1 解消**: サイズ引数 24 が現れる。タグ 31 も一致 |
| C3 | memorySizeAndFlags = 24 (確保直後・構築前) | `store_size(24)` (同位置) | **M2 解消**: 格納値 24 が明示される |
| C4 | __assume (実行時分岐なし) | 分岐なし | 対応 |
| C5 | 内側へ (second, first, input, manager) | `forward(body_b, body_a, input, manager)` | **M3 解消**: 第3位置 input・第4位置 manager が正典順で渡され、ボディ入替も保持 |
| C6 | return agent | forward の結果 R を返す | **M4 解消** |

- 変更範囲の確認: git show 29f0a8f の差分は b078_agents.rs の当該関数とその doc コメントのみ (7 insertions / 6 deletions)。他行のコード・シーム署名に変更なし。本行についても、確保→サイズ格納→構築の順序、タグ 31、ボディ入替、無分岐 (C4) は従前形から変わっておらず、上記以外の計算要素の変更はない。

## 判定

- 009bbc70: **PASS** — 全要素が 1:1 で対応し、RA-03 の M1–M4 はいずれも完全に解消。定数 (24 / 31 / 24)、引数順序、呼び出し順序、戻り値の素通しまで正典トレースと一致する。

## スコープテスト (実測、RA-05 自身が実行)

- 2026-12-07 15:3x JST、クローン vm-drafts/vv-03 @ 29f0a8f で実行: flock -w 1800 ~/workspace/.cargo-build.lock + CARGO_BUILD_JOBS=2 + private target (target_priv_ra05) + cargo test -p fo3_physics (rustup toolchain 1.99.1 を PATH に明示)。
- 結果: unit **63 passed** / 統合 **1 + 2 passed** / doc 0 / **failed 0**、exit 0。ベースライン (unit 63 + integration 3, 0 failed) と一致。
- private target は実行後に削除済み (削除を実測確認)。作業ツリー clean (git status --porcelain 出力なし)。

## 衛生チェック

- 逆コンパイル由来識別子 grep (b078_agents.rs): FUN_ / DAT_ / Cls_ いずれも **0 件**。

## 完了

- 監査完了: 2026-12-07。判定: 009bbc70 = **PASS** (re-flip の前提条件 (a) 要素レベル再監査の記録=本ファイル、(b) スコープテスト全緑=上記実測、(c) 判定者が実装者と別人=RA-05 はいずれも満たす。本レーンは台帳の flip 自体は行わない)。
- FULLTEST は実行していない (オーナー停止指示どおり)。台帳・STEP2-STATUS.md・PC 統合ツリーには触れていない。

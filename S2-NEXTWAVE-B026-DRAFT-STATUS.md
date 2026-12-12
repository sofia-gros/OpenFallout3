# S2-NEXTWAVE-B026-DRAFT — STATUS（完了）

レーン: S2-NEXTWAVE-B026-DRAFT（VM 下書き専用、RA なし、PASS 自己認証なし）
開始: 2026-12-06 13:17 JST / 完了: 2026-12-06 15:05 JST

## セットアップ
- scratch: `~/workspace/openfallout3/step2-scratch-nextwave-b026/`（extract_rows.py は b012 方式、filter_rows.py、rows.json、traces.txt、excluded.json）
- キュー正本 = typefamily.tsv の bundle=B026 集合 = **75 行**（11 ファイル）
- GEN-CLEAR 除外: **5 行**（ledger-G041.tsv:372-376、family=INIT-CALLSTORE、GEN レーン所有）
- named HELD: **1 行**（ledger-G041.tsv:117）→ 保留
- 下書き対象: **69 行** → 実装 63 行／部分着地 6 行／保留 0 行（対象内）
- 作業クローン: `~/workspace/openfallout3/vm-drafts/b026`、branch `nextwave-b026-draft`
- コミット: **2b39edc**（ローカルのみ、push なし）
- テスト: スコープ済み cargo test（flock + CARGO_BUILD_JOBS=2 + scratch 内プライベート target、終了後削除）
  - fo3_gamebryo_core: 25 passed / fo3_physics: 15 passed / fo3_render: 11 passed
  - **合計 51 passed / 0 failed**、触ったファイルの警告 0
- 0056fc20 の戻り値の入れ子曖昧さは f3_decomp 本体で解消（調整なしでも全体乗数と scale を掛けて返す）。

## 実装モジュール（全て 400 行以下）
- fo3_render: b026_shader_manager / b026_tangent_frame / b026_shader_property
- fo3_physics: b026_gravity_gun / b026_collision_agents / b026_plane_build / b026_raycast_obb / b026_obb
- fo3_gamebryo_core: b026_grab_ik_note / b026_staging_cell / b026_staging_save / b026_staging_save_open / b026_staging_globals / b026_staging_frames

## 行別表

| ledger:line | VA | ファイル | 結果 |
|---|---|---|---|
| G007:205 | 00ad57d0 | bsshadermanager.cpp | 実装 |
| G007:211 | 00ada410 | bsshadermanager.cpp | 実装（定数・基準角は引数シーム） |
| G007:214 | 00adaf60 | bsshadermanager.cpp | 実装（接線計算中核＋追加データ経路） |
| G007:220 | 00adbc30 | bsshadermanager.cpp | 実装（取得制御フローを enum 化） |
| G007:221 | 00adbf10 | bsshadermanager.cpp | 実装 |
| G007:224 | 00addeb0 | bsshadermanager.cpp | 部分（判定・フラグ計算は着地、差し替え/シェーダ検索/レンダラ適用はシーム） |
| G007:226 | 00ade130 | bsshadermanager.cpp | 実装 |
| G012:373 | 005688b0 | f3blk_00560000_o2_2.cpp | 実装 |
| G012:375 | 0056ec10 | f3blk_00560000_o2_2.cpp | 部分（AABB 合成は着地、子ごとの変換適用はシーム） |
| G012:376 | 0056edf0 | f3blk_00560000_o2_2.cpp | 部分（セル切替中核は着地、ファントムワープ一式はシーム） |
| G012:377 | 0056fc20 | f3blk_00560000_o2_2.cpp | 実装（定数は引数シーム） |
| G012:378 | 00573570 | f3blk_00560000_o2_2.cpp | 実装 |
| G012:379 | 00578210 | f3blk_00560000_o2_2.cpp | 実装 |
| G012:381 | 0057e0a0 | f3blk_00560000_o2_2.cpp | 部分（外側制御・フラグ/フェード計算は着地、サブステップはシーム＋順序ログ） |
| G017:312 | 006c09c0 | f3blk_006c0000_o2_2.cpp | 実装（破棄順序） |
| G017:319 | 006d4190 | f3blk_006c0000_o2_2.cpp | 実装（書式文字列は引数シーム） |
| G017:320 | 006d4840 | f3blk_006c0000_o2_2.cpp | 実装 |
| G017:321 | 006d4900 | f3blk_006c0000_o2_2.cpp | 実装 |
| G017:322 | 006d51a0 | f3blk_006c0000_o2_2.cpp | 実装 |
| G017:323 | 006d5bf0 | f3blk_006c0000_o2_2.cpp | 実装（接尾辞文字列は引数シーム） |
| G017:324 | 006deb90 | f3blk_006c0000_o2_2.cpp | 部分（モード分岐中核は着地、ファイル実体はシーム） |
| G029:234 | 009c3190 | f3blk_009c0000_o2_2.cpp | 実装 |
| G029:235 | 009c3590 | f3blk_009c0000_o2_2.cpp | 実装 |
| G029:238 | 009c4120 | f3blk_009c0000_o2_2.cpp | 実装 |
| G029:244 | 009c5400 | f3blk_009c0000_o2_2.cpp | 実装 |
| G029:258 | 009c7b80 | f3blk_009c0000_o2_2.cpp | 実装 |
| G029:263 | 009c8710 | f3blk_009c0000_o2_2.cpp | 実装 |
| G029:424 | 009de9f0 | f3blk_009c0000_o2_2.cpp | 実装 |
| G030:221 | 009e2f90 | f3blk_009e0000_o2_2.cpp | 実装（マスク 0xe の原典挙動通り） |
| G030:222 | 009e3220 | f3blk_009e0000_o2_2.cpp | 実装 |
| G030:223 | 009e3540 | f3blk_009e0000_o2_2.cpp | 実装 |
| G030:224 | 009ea550 | f3blk_009e0000_o2_2.cpp | 実装 |
| G030:225 | 009ea810 | f3blk_009e0000_o2_2.cpp | 実装 |
| G030:226 | 009ec920 | f3blk_009e0000_o2_2.cpp | 部分（候補選択フローは着地、数値計算本体はシーム） |
| G030:227 | 009ed140 | f3blk_009e0000_o2_2.cpp | 実装 |
| G041:118 | 008d5950 | small_11060552_32.cpp | 実装 |
| G041:119 | 008d5aa0 | small_11060552_32.cpp | 実装 |
| G041:120 | 008d61d0 | small_11060552_32.cpp | 実装 |
| G041:121 | 008da1d0 | small_11060552_32.cpp | 実装 |
| G041:123 | 008db490 | small_11060552_32.cpp | 実装 |
| G041:124 | 008db4b0 | small_11060552_32.cpp | 実装 |
| G041:384 | 00d83ed0 | small_11060552_45.cpp | 実装 |
| G041:385 | 00d83f40 | small_11060552_45.cpp | 実装 |
| G060:214 | 008be4c0 | bsgrabiknote.cpp | 実装 |
| G060:215 | 008be530 | bsgrabiknote.cpp | 実装 |
| G060:216 | 008be570 | bsgrabiknote.cpp | 実装 |
| G060:217 | 008be5e0 | bsgrabiknote.cpp | 実装（固定文字列は引数シーム） |
| G060:218 | 008be6e0 | bsgrabiknote.cpp | 実装 |
| G060:219 | 008be770 | bsgrabiknote.cpp | 実装 |
| G060:220 | 008be800 | bsgrabiknote.cpp | 実装 |
| G339:12 | 00e45a60 | hkpgravitygun.cpp | 実装 |
| G339:13 | 00e45fb0 | hkpgravitygun.cpp | 実装 |
| G339:14 | 00e45fc0 | hkpgravitygun.cpp | 実装 |
| G339:15 | 00e46000 | hkpgravitygun.cpp | 実装 |
| G339:16 | 00e46140 | hkpgravitygun.cpp | 実装 |
| G339:17 | 00e46260 | hkpgravitygun.cpp | 実装 |
| G349:403 | 009d6190 | blk_00d40000_od_o2_nood_variant.cpp | 実装 |
| G349:404 | 009d6d50 | blk_00d40000_od_o2_nood_variant.cpp | 実装 |
| G349:405 | 009d6db0 | blk_00d40000_od_o2_nood_variant.cpp | 実装 |
| G349:406 | 009e0a70 | blk_00d40000_od_o2_nood_variant.cpp | 実装 |
| G349:407 | 00a06d60 | blk_00d40000_od_o2_nood_variant.cpp | 実装 |
| G349:408 | 00a07620 | blk_00d40000_od_o2_nood_variant.cpp | 実装 |
| S028:180 | 00ce86e0 | f3blk_00ce0000_o2.cpp | 実装（文字列ペアは引数シーム） |
| S028:187 | 00ce8ad0 | f3blk_00ce0000_o2.cpp | 実装 |
| S028:354 | 00cf42f0 | f3blk_00ce0000_o2.cpp | 実装 |
| S028:426 | 00cf6a80 | f3blk_00ce0000_o2.cpp | 実装 |
| S028:457 | 00cf9410 | f3blk_00ce0000_o2.cpp | 実装 |
| S028:459 | 00cf9440 | f3blk_00ce0000_o2.cpp | 実装 |
| S028:526 | 00cffea0 | f3blk_00ce0000_o2.cpp | 実装 |

## 保留・除外（対象外として記録）
| ledger:line | 理由 |
|---|---|
| G041:117 | typefamily 台帳で named HELD |
| G041:372-376（5 行） | GEN-CLEAR（INIT-CALLSTORE）、GEN レーン所有のため除外 |

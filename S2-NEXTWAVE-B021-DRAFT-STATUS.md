# S2-NEXTWAVE-B021-DRAFT — STATUS

レーン: STEP2 下書き（検証は後段フェーズ。本レーンは RA を呼ばず PASS 自己認証をしない）
作業クローン: ~/workspace/openfallout3/vm-drafts/b021（branch nextwave-b021-draft、BASE から local clone）
scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b021/（rows.json / traces.txt / extract_rows.py）

## セットアップ（完了）
- キュー確定: B021 = 16 ファイル × 5 行 = **80 行**（queue.tsv と完全一致を再計算で確認）
- 除外（キュー外、prep の resolved_sets による）: 11 行
  - データ差異 10 行（DATALAYOUT 所有）: G190:7, G191:7, G262:8, G279:13, G280:9, G295:7, G302:14, G305:8, G307:4, G308:4
  - READY-BUFFER 系 1 行: G291:6（VA 009a1f50、関数がない未実装）
  - 詳細は scratch/excluded_rows.json
- GEN-CLEAR 除外: typefamily.tsv 照合の結果、B021 に GEN-CLEAR 行は **0 件**（family は HAND 76 / ACC-LOADRET 1 / SET-2STORE 1 / ACC-CONSTRET 1 / HAND-held 1）
- 保留指定（typefamily held=HELD、queue held_rows と一致）: **3 行** — G236:2（ACC-LOADRET）、G242:7（HAND）、G280:3（ACC-CONSTRET）。下書き対象外として保留記録する
- 下書き対象: **77 行**

## 進捗
- [x] 抽出・照合・クローン作成
- [x] 実装
- [x] スコープ済み cargo test
- [x] ローカルコミット

## 行別結果（暫定、テスト結果で確定）
- 実装 68 行 / 部分 8 行 / 保留 1 行 / 保留指定（held）3 行 = 80 行
- 部分: G190:5（TLS/プロファイルはシーム化）、G236:5（交差シーム引数役割が未確定）、G280:2（未設定時の戻り値は原典未定義＝対象外）、G302:10・G302:12（TLS プロファイルはシーム化）、G305:7（マネージャとエントリ取得はシーム）、G307:2（ソルバ下位処理はシーム）、G307:6（項目内部処理はシーム、末尾の空回りループは転記欠落のため対象外）
- 保留: G279:12（FindModifierConstraintAtom 本体が台帳トレースにも原典ユニットにも宣言しか無い）
- held（prep 指定、下書き対象外）: G236:2、G242:7、G280:3

## 最終結果
- コミット: 183fc40（branch nextwave-b021-draft、ローカルのみ・push なし）
- テスト: `cargo test -p fo3_physics --lib b021`（flock、CARGO_BUILD_JOBS=2、scratch 内プライベート CARGO_TARGET_DIR、toolchain 1.99.1）→ **39 passed / 0 failed**。触ったファイルの警告 0（最終実行の grep で b021 由来警告なし）。target dir は削除済み
- 新規モジュール 16 件（全て 400 行以下）: b021_agents, b021_agents_collection, b021_shapes_a, b021_shapes_b, b021_contact_mgr, b021_contact_pairs, b021_constraints, b021_malleable, b021_phantom, b021_world_maintenance, b021_world_util, b021_gjk, b021_gjk_add, b021_penetration, b021_penetration_batch, b021_mopp（fo3_physics、lib.rs 登録済み）
- 行別内訳: 実装 68 / 部分 8 / 保留 1 / held 3（詳細は上記暫定表の通り確定）
- ファイル別: bvtreeagent3 4実装+1部分、collectioncollectionagent3 5実装、convextranslateshape 5実装、convexverticesshape 5実装、multisphereshape 3実装+1部分+1held、bvshape 4実装+1held、reportcontactmgr 5実装、limitedhinge 5実装、constraintinstance 4実装+1保留、malleable 3実装+1部分+1held、cachingshapephantom 5実装、defaultworldmaintenancemgr 5実装、worldcallbackutil 3実装+2部分、gskmanifoldutil 4実装+1部分、convexpenetrationutil 3実装+2部分、moppcodegenerator 5実装

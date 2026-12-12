# S2-RA-220 独立再照合 — 004f8e60 (m03::replace_model) VV-211 S1〜S6 seam 再設計

- 開始: 2026-12-08 16:53 JST / 完了: 2026-12-08 17:12 JST
- 判定: **PASS**（要素トレース根拠。テスト再実行・自作 mutant 弁別も完了）
- 判定者≠実装者: RA-211/VV-198/VV-211 の記録は主張として扱い、正典とバイナリで裏付け。

## 土台（自分で確認）
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓（自分で md5sum、期待値一致）
- 正典: f3blk_004e0000_o2.cpp 行47940〜48695 を自分で切り出し（ra-220/canon_004f8e60.txt、756行）、プリアンブル（NiPtr/NiFixedString/BSCloningProcess の定義含む）まで全文精読。
- 0x45cd20: 正典（f3blk_00440000_o2.cpp）＋バイナリを自分で objdump。先頭 0x45cd28 で引数 null→false、非 null 時は引数自身へ vtbl+0x18（+0xbc チェック）→ vtbl+0x0c の子（+0xa0 配列/+0xa6 件数）を再帰。VV-211 の S4 主張は正確。
- バイナリ主関数も自分で objdump し RA-211 記載アドレスと全点一致: 取得順 0x4f8eac→0x4f8eba→(0x45dca0)→TLS 3D、ループ条件 0x4f8f64（next 先行短絡）、反復内モデル再取得 0x4f8f75/0x4f8f82、GetScale 0x4f8fe6、Increment 0x4f9050、clone 結果を push して 0x45cd20 呼出 0x4f906d、FindBone 0x4f9081、AddFixedString 0x4f909d、Decrement 0x4f90dc（AttachChild 0x4f90fb より前）、AttachToSkeleton 0x4f9106、AttachNode 0x4f9122、NiPtr 破棄 0x4f9137〜、DeleteThis×2 0x4f9162/0x4f9178、反復末 GetNext 再読 0x4f9182。

## S1〜S6 の確認結果（全て一致）
- S1 一致: 最終形は反復ごとに model_supply を pop_front で消費し get_tes_model/get_model を反復内で発行。パス組立→load_file の順も正典どおり。
- S2 一致: get_biped→get_animation→(reset_transforms)→get_3d を match（switch）前に無条件・正典順で発行し供給を消費。値の使用（0x2a の biped、0x2b の 3D）は取得後に分岐内、という正典構造と一致。
- S3 一致: three_d トークン（Option<u32>）が find_bone / attach_to_skeleton / attach_node の各イベントに同一トークンで保持される。
- S4 一致: skinned 判定は clone.present && clone.skinned（clone 結果オブジェクトへの問合せ、null→false）。source_skinned は分岐に未使用（コード精読で確認）。
- S5 一致: ListNode の next リンクを辿る走査。反復末に get_next イベント＋ nodes から次リンクを実際に再読。IsEmpty は list_check_next 先行、next 無し時のみ list_check_item を評価する短絡を再現し、次ノードで再評価。
- S6 一致: deep+非 null 時のみ smart_ptr_increment（deep_copy 後・skinned 問合せ前）、skinned 分岐内のみ add_fixed_string→get_object_by_name→fixed_string_decrement（attach より前）、attach 後 smart_ptr_decrement＋release_decrefs 時のみ decref、その後 cloning_delete_clone_map→process_map（各 map 存在時のみ）。順序・条件とも正典/バイナリの命令列（逆順破棄含む）と一致。

## D1〜D5・UB の保存（確認済み）
- D1: build_skin_path の 260 バイト有界コピー2回、2回目失敗時は接頭辞のみ（境界テスト含む）。D2: GetScale はロード成功スキンごとに1回、cloning_process_new の前。D3: morpher/skinned/bone 問合せは無条件・正典順。D4: null clone→has_skinned_geometry:null→attach_node。D5: skins 供給不足でも panic なし。
- UB 3経路（バックスラッシュ無し／モデルパス≧260／モデルなし）は対象外フォールバック（項目名のみ）が維持され、到達可能性はその3経路（＋次リンク有り・項目なしの無効呼出経路の空文字代替）のみで、定義済み経路の built_paths/イベントには影響しない。RA-211 の訂正（モデルなしは strrchr 以前に strcpy_s(NULL src) で破綻）も最終形 doc に整合。

## mutant 残存チェック（重点確認事項）— 復元済みを確認
- 最終形 m03.rs は VV-211 のバックアップ m03.fixed.rs と diff 完全一致。
- 最終形に S1 mutant の痕跡なし: model_supply は pop_front 消費（peek/front().cloned 等の凍結形は存在しない）。
- 自分のテスト再実行が最終形そのもので 27/0（下記）— S1 mutant 残存なら s1_ 2件が落ちるため、残存は否定される。

## テスト実測（自分の再実行）
- 修正形（vv-211/crate 本体、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR=ra-220/target、終了後 target 削除済み）: **27 passed / 0 failed**（ra-220/test-rerun.log）。VV-211 主張と一致。
- 自作 mutant（ra-220/scratch-crate のコピーのみ、各回 pristine へ復元）: S1（パス凍結 peek 化）s1_ 0/2 FAILED、S2（取得順入替）s2_ 1/1 中の順序テスト FAILED、S3（3D トークン除去）s3_ 0/1 FAILED、S4（問合せを原 skin へ）s4_ 0/1 FAILED、S5（格納順走査）s5_ traversal FAILED、S6（副作用イベント除去）s6_ 0/4 FAILED — **全て弁別成立**（ra-220/mutant-rerun.log）。VV-211 主張と一致。
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。

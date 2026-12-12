# S2-VV-02 STATUS (検証レーン VV-02 / 新規・独立判定) — 完了

- 開始: 2026-12-07 14:47 JST / 完了: 2026-12-07 15:0x JST / VM only
- 対象 canon file: src/f3staging/f3blk_00a20000_od.cpp (台帳 audit/chunks/ledger-G031.tsv)
- 対象17行 (全て「関数がない未実装」)。同ファイル18行目 00a21830 は現代化層で対象セット外。
- 実測の着地クローン (コーディネータ steer の証拠チェーン確認と一致):
  landed.tsv → S2-NEXTWAVE-B054-FIN-STATUS.md → 実下書きは **vm-drafts/b054** クローン commit 7b1964a
  (crates/fo3_physics/src/b054_havok_contact.rs + b054_havok_gsk.rs + tests/b054_contact_tests.rs)。
  wv-m46 ツリー内には存在しなかった。vv-02 は wv-m46 から clone し、当該3ファイルを
  b054 commit から checkout して byte-identical を cmp で確認 (import コミット be41cf8)。
- element-v1 記録: ~/workspace/openfallout3/step2-scratch-vv-02/element-records.md (全17行、正典本文を再読して照合)
- テストログ: ~/workspace/openfallout3/step2-scratch-vv-02/test-run.log

## 行別判定 (最終)
| VA | 判定 | 移植側の場所 | 備考 |
|---|---|---|---|
| 00a26440 | 合格 (修正後) | b054_havok_contact.rs process_contact_atom | 末尾の owner entity flags &= ~1 が欠落していた → 追加 |
| 00a26f20 | 合格 (修正後・呼出レベル) | b054_havok_contact.rs solve_single_contact | basis/perpendicular を正典ローカル本文から移植、行列合成はシーム化、書戻し順を正典順に |
| 00a29960 | 合格 (修正後・呼出レベル) | b054_havok_contact.rs ClassCopyOwner::copy_class | 列挙/メンバ/既定値の複写を正典の引数・順序のシームに |
| 00a2b910 | 中身が違う (named hold) | b054_havok_agent.rs run_agent_machine | ストリームコマンド列挙の回転ズレは修正。機械本体はバイトストリーム/セクタモデルが必要で現モデルでは表現不能 (要素記録に明記) |
| 00a2c5b0 | 中身が違う (named hold) | 同上 | 同上 (両容器版) |
| 00a2ea30 | 合格 (修正後) | b054_havok_gsk.rs triangle_plane_distance | invLength の 0 ガード欠落 → 追加 |
| 00a2f9e0 | 合格 (修正後・呼出レベル) | b054_havok_gsk.rs gsk_closest_point_normal | 0x09 の w 計算バグ修正、0x12 追加、default は出力不変に |
| 00a30fb0 | 合格 (修正後・呼出レベル) | b054_havok_gsk.rs gsk_linear_cast | 全面書換 (旧版は反復核のみ+上限1024の創作)。支持点/変換/次元削減はシーム |
| 00a32da0 | 合格 (修正後・呼出レベル) | b054_havok_gsk.rs gsk_get_closest_points | 全面書換 (supportState 8/-8、符号付き featureChange、最終法線ブロック、偶数回 A 拡大) |
| 00a35270 | 合格 (修正後・呼出レベル) | b054_havok_manifold.rs extended_gsk_process | 頂点変換・出力構築シーム追加、pointBinB.w=0、bool 戻り値追加 |
| 00a36e30 | 合格 | b054_havok_manifold.rs gsk_manifold_convert_feature | ディスパッチ switch が正典と 1:1 |
| 00a38200 | 合格 (修正後) | b054_havok_manifold.rs gsk_manifold_to_contact_points | garbageCollect を正典ローカル本文から移植。moveVertexIds は分離保持モデルで吸収 (要素記録に明記) |
| 00a3bc00 | 合格 (修正後) | b054_havok_boxbox.rs box_box_check_intersection | 全面書換 (面軸 Dir/Inverse 入替バグ修正、辺軸3組+補助関数を正典本文から移植、シーム無し) |
| 00a3d0e0 | 合格 | b054_havok_boxbox.rs box_box_add_additional_edge | 条件連鎖が正典と 1:1 |
| 00a3d5d0 | 合格 | b054_havok_boxbox.rs box_box_add_additional_edges | xor 4 呼出列が正典と 1:1 |
| 00a3d7c0 | 合格 (修正後・呼出レベル) | b054_havok_boxbox.rs box_box_find_closest_point | 走査のみだった旧版にループ・棄却マーク (-3.40282e+38, 最大8回)・検証配送を実装 |
| 00a3e820 | 合格 (修正後・呼出レベル) | b054_havok_boxbox.rs box_box_calc_manifold | initWork/refreshManifold シーム追加、VALID_POINT=2 のゲートバグ修正、許容誤差 Vec4 化 |

集計: 合格 15/17、 中身が違う (named hold) 2/17 (00a2b910 / 00a2c5b0)。
→ ファイルとしては **未完了 (NOT COMPLETE)**: 上記2行が残るため統合・flip 対象にしないこと。

## テスト (実測)
- cargo test -p fo3_physics (flock + CARGO_BUILD_JOBS=2 + CARGO_TARGET_DIR=target_priv_vv、使用後削除)
  → exit 0: lib 42 passed / b054 統合テスト 7 passed / cell_unload 1 / world_object_debug_strings 2 / doc 0 = 計 52 passed, 0 failed
- 触ったファイルの警告 0。逆コンパイル由来識別子 grep (FUN_/DAT_/Cls_/GlobalObjectO2): 触った全ファイル 0 件。
- ファイル行数: 全モジュール 400 行以下 (gsk 358 / contact 331 / boxbox 289 / manifold 165 / agent 101)。

## コミット (vv-02 clone, branch vv-02, push なし)
- be41cf8 import B054 draft files for verification
- 6d1d873 VV-02 verification fixes (15 of 17 rows)
- git status: clean

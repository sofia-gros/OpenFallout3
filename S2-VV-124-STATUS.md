# S2-VV-124 状態 — RA-129 MISMATCH 16行（f3blk_00660000_o2.cpp）の修正

- レーン: VV-124（実装専任。判定はしていない）
- 正典: `f3_decomp/src/f3staging/f3blk_00660000_o2.cpp`（VA ごとの分割は `vv-120/canon/`）
- 成果物: `vv-124/`（修正済みクレート一式、`diffs/`、`FIXES.md`、テストログ `work/logs/`）
- RA-129 の指摘は全件、正典本文と照合してから修正した。16件すべてで指摘が正典と
  一致することを確認したため、現行形を維持した行は無い。
- バイナリ裏付け（自分で実施）: `work/p3/Fallout3.exe` の LE デコードで
  0xe070e0 = float 6.0、0xe070c4 = "_MaxMenuWidth"、0xe070b4 = "_MinMenuWidth" を確認。
  0x6760c0 の範囲内に InterlockedDecrement 輸入ポインタ 0xd9b064 への call を確認。

## 16行の状態（全行修正済み）

| VA | 下書き | 修正内容 |
|---|---|---|
| 00664000 | wv-b14 m11 `fill_notes_tab` | note_count / player_flag_nonzero 入力を追加し set_showing=(float)count、set_enabled=(float)(フラグ!=0) |
| 00665160 | wv-b14 m15 `update_world_map` | フォールバック解決シームで条件再評価（成功時 B を実行しない）、グローバルフラグ条件、tile 子 0x16 ゲート、release_head 追加 |
| 006655a0 | wv-b14 m15 `local_map_bounds` | 内部セル第2点 c の y に +2048。既存テストの期待値も正典どおりに修正 |
| 00668e80 | wv-d wvd3_s `und_668e80` | consts を 7 スロット化し float 6.0 用 [2] と "_MaxMenuWidth" 名前 id [6] を分離。ボタンループ前に LIST_CLEAR シーム追加 |
| 00669d30 | wv-d wvd3_r `und_669d30` | バッファをループ外保持。kind>=20 はラベル無しで最終項目名を処理し最終レコードの pText に使用 |
| 0066cf90 | wv-b14 m15 `racesex_key` | case 13/14 を start_index から next_of チェーンで解決し、解決 index の next/prev を使う形に |
| 0066d910 | wv-b14 m15 `face_morph` | second_root_present 入力を追加し detach を root ゲート内に |
| 006720c0 | wv-b14 m09 `repair_ratio` | 三項クランプ（NaN→1.0） |
| 00673520 | wv-b14 m01 `repair_blocked` | 余分な項 item_blocked_flag を削除し述語を正典6項構造に |
| 006739e0 | wv-b14 m13 `apply_repair_merge` | RepMin 形クランプ（NaN→1.0） |
| 00675470 | wv-b14 m09 `book_playback_update` | set_unk54 を常時出力、コントローラ更新は RTTI を通った最初の1つだけ |
| 006760c0 | b122 registration `destruct_clear_field` | 代入時に参照カウントをデクリメントし 0 で削除シームを呼ぶ |
| 00676430 | wv-b14 m09 `book_menu_action` | else 分岐の実計算を実装（special_available ゲート、mode==8、act2 の total<limit、v>=10→10／v<=1→1、n!=m でサウンド） |
| 00676b70 | wv-d wvd3_cf `und_676b70` | グループ7 actions=Add、グループ8 の交互 Add 構造＋グループ7 control2 再利用、末尾 0x00675030 と Update/Activate 走査を追加 |
| 0067cf50 | wv-b14 m16 `sort_list_in_place` | 安定ソートを廃止し正典シェルソート（3g+1、limit=(count-1)/9）に |
| 0067f920 | wv-b14 m13 `rebuild_options` | events を f32 化し set_width に float のまま渡す |

詳細と正典根拠・署名変更一覧は `vv-124/FIXES.md`。

## スコープテスト実測（自分で実行し実ログを読んだ結果）

VM 上で flock 直列化（`flock -w 1800 ~/workspace/.cargo-build.lock`、CARGO_BUILD_JOBS=2、
専用 CARGO_TARGET_DIR、実行後 target 削除済み）。対象クレートのみの最小ワークスペースで実行。
ログは `vv-124/work/logs/`。

| ワークスペース | クレート | 結果 |
|---|---|---|
| vv-124/b122 | fo3_ui | 467 passed / 0 failed（450+14+1+2） |
| vv-124/wv-b14 | fo3_ui | 478 passed / 0 failed（450+1+2+25。うち新規 VV-124 テスト 7 件、既存の local_map_bounds 期待値修正 1 件を含む） |
| vv-124/wv-d | fo3_gamebryo_core | 1202 passed / 0 failed（うち新規テスト 1 件: clear 呼び出しと名前スロット分離） |

合計 2,147 件全合格。テスト合格は一致の証拠としては使っていない（根拠は正典本文とバイナリ）。

## 備考

- 命名監査: 修正した10ファイルに逆コンパイラ識別子（FUN_/DAT_/Cls_/GlobalObjectO2）を
  識別子・コメントとして持ち込んでいない（アドレス数値リテラルは下書き既存の様式どおり）。
- PC には触れていない。鍵素材には触れていない。/tmp は使っていない。

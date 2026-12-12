# S2-VV-193 STATUS (f3blk_004e0000_o2.cpp mismatch Q4)

- 開始: 2026-12-08 16:05 JST / 完了: 2026-12-08 17:2x JST
- 担当: VV-189 mismatch 293行を VA 昇順に並べた第4四半期 = 最後74行 (VA 004f1e90..004ff770)。リスト: vv-193/my_vas.txt / vv-193/my_rows.tsv
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 (playercam-work/Fallout3.exe) ✓ 一致
- 成果物: 後継コピー vv-193/crate/{reatk-b1-e0000,reatk-b1-e0000a,...b,...c,...d,...e} のみ編集。下書きツリー無編集。台帳フリップなし。PC 未接触。

## 結果内訳
- 修正済み: 74行 (全行)。全行で VV-189 の主張を正典本文で再確認し、主張どおり snapshot 化等の差異を確認した上で seam 復元等の修正を実施。
- hold: 0行
- 「下書きが正しかった」: 0行 (VV-189 の根拠が誤りだった行は無し)

## 修正済み74行 (VA)
004f1e90, 004f1fa0, 004f2040, 004f2140, 004f21d0, 004f2280, 004f2340, 004f2550, 004f25d0, 004f26c0, 004f2760, 004f27c0, 004f2840, 004f2970, 004f2a30, 004f2df0, 004f2e80, 004f2ef0, 004f3090, 004f3150, 004f31a0, 004f37d0, 004f3990, 004f3a60, 004f3ae0, 004f3b80, 004f3de0, 004f3e40, 004f4000, 004f41c0, 004f4350, 004f4970, 004f4af0, 004f4c30, 004f4e30, 004f4f40, 004f50a0, 004f5430, 004f5600, 004f5730, 004f5a00, 004f5ac0, 004f5b60, 004f5f00, 004f6460, 004f6570, 004f6b40, 004f73e0, 004f7570, 004f76d0, 004f7b70, 004f8140, 004f89a0, 004f91e0, 004f9500, 004f9880, 004fa540, 004fac30, 004face0, 004fafd0, 004fc970, 004fca10, 004fca60, 004fcbb0, 004fd4e0, 004fdb90, 004fdf00, 004fe520, 004fe610, 004fe690, 004fe8d0, 004fea70, 004ff4a0, 004ff770

## 主な修正型
- 呼出の snapshot 化の復元: getter/述語/リスト取得/仮想呼出を seam (&mut dyn FnMut / seams 構造体) として正典位置で呼び、戻り値をその場の判定に使用。複数回評価される呼出 (IsActor, GetComp, FUN_004d5270, slot1D0 等) は回数まで再現。
- 精度: 004fca60/004fdb90 の 0.5 比較を double 演算化、004fd4e0 の 0.75/(W/H) と fTheta を double 演算化、004fcbb0 の Sample 引数を double 演算化、004f6b40 の差分を float 減算→f64 化、004f2a30 の色正規化を (byte/255.0) f64→f32 化。
- 格納点: 004fca10 release_tick を「読む→解放 seam→null 格納」の順に (seam 呼出中はスロット未クリアであることをテストで観測)。
- 範囲: 004fdf00 swap_words を [u32; 49] の 0x34 (index 13) 除外に是正。004fc970 grid_init の2割当を独立条件+要素サイズ 12/4 バイトに分離。
- 書式引数: 004fe690 のエラーイベントに GetName()/GetFormID() 引数を復元、004fe8d0 の書込に Length()+1 を伝播、004ff4a0 の FUN_00454a40 による formId 書換えを後段検索へ伝播 + GetEditorName の2回評価。
- 既定値: 004f5b60 play_dialogue の未生成時ハンドル既定を 0 → -1 に是正 (正典 SoundHandle 既定)。

## スコープ注記 (部分 seam 化)
- 004f2a30: entries seam / RandomFloat seam / 色正規化のみ seam 化。v1d0/GetLight/v90 は未 seam 化 (ログ上観測不能のため)。
- 004f31a0: 主張に挙がった頭部呼出のみ MoveSeams 化。後段 ctx フィールドは未変更。
- 004f9500 disable_ref: 再帰先 (リンク先・子) は既定 seam 群 (全て偽/なし) で再帰する形。子側の children1 走査は維持。
- 004fa540 create_water_body: 非 Box 側の coll/shape 取得はフィールドのまま (主張の対象は PhysicsWorld/IsBox/セル座標/extra 取得)。
- 004f6b40 copy_from: val73 精度テストは値チェックのみで弱い (弁別は他の seam テストで担保)。

## テスト実測 (修正形, cargo test -p fo3_gamebryo_core, flock + CARGO_BUILD_JOBS=2 + 専用 target, 実行後に target 削除済)
- reatk-b1-e0000: 1045 passed / 0 failed (lib 1013 + trace 29 + 3)
- reatk-b1-e0000a: 1033 passed / 0 failed (lib 1013 + trace 20)
- reatk-b1-e0000b: 1109 passed / 0 failed (lib 1013 + t01..t08 計 96)
- reatk-b1-e0000c: 1150 passed / 0 failed (lib 1013 + t01..t09 計 137)
- reatk-b1-e0000d: 1108 passed / 0 failed (lib 1013 + t01..t10 計 95)
- reatk-b1-e0000e: 1176 passed / 0 failed (lib 1013 + t01..t11 計 163)
- ログ: vv-193/test-c.log, test-d.log, test-e.log (他は標準出力で確認)

## mutant 実測 (スクラッチコピー vv-193/mutant/ 上でのみ実施、確認後に削除済。成果物ツリーには未適用)
- 004fca10 (e0000): 格納点を take() 順へ戻す → release_counter_releases_both_slots_at_zero FAILED ✓弁別
- 004fc970 (a): 2割当を単一条件へ戻す → vv193_fc970_grid_init_independent_allocs FAILED ✓弁別
- 004fdf00 (b): 全ワード swap へ戻す → fdf00_swap FAILED ✓弁別
- 004fac30 (c): FUN_00724400 seam を無視 → fac30_argument_paths / fac30_target_kind_calls FAILED ✓弁別
- 004ff770 (d): params memcmp seam を無視 → ff770_param_diff FAILED ✓弁別
- 004fcbb0 (e): canPlace seam を無視 → grass_cannot_place_returns FAILED ✓弁別

## テスト側の誤り是正 (実装は正典どおり、テスト期待値側を修正)
- d t07 f5b60_voice_path_a5_not_a4_no_node: slot1D0 評価回数の期待 1 → 2 (フラグ条件+位置ゲート、正典の評価順どおり)。

# S2-VV-94 STATUS — f3blk_00680000_o2 不一致16行の修正 (RA-101 仕様)

開始: 2026-12-07 23:41 JST。VM 内のみ。編集先は VV-78/VV-91 と同じ
680000 系統スクラッチ群 (step2-scratch-reatk-b1-680000* / step2-scratch-nextwave-b116)。
PC ツリー・凍結ペイロード・vm-drafts には触らない。

## 自己確認メモ (適用前に正典本文＋バイナリで確認)
- 00686800: 正典本文 Owner.count は `unsigned short` ✓。00694bf0 も本文 ListBox.count は `unsigned short`、`int c = count++` ✓。
- 00689260: 本文は float 表記だが RA-101 のバイナリ裏取り (fild+f64補正→fdiv QWORD 1000.0→単一丸め) を採用。判別値: time_ms=16777219 で新 16777.21875 / 旧 16777.220703125。
- 00689650: 本文 Point2G offset は `(int)(FUN_0061e250() * 0.5 + cursor->unk2c)` — 0.5 は double リテラルで和は double→切捨て ✓。
- 00689d00: 本文で camera (DAT_01077304) を両ループ条件で再読、不在時は第2ループに入らず -1 ✓。正規化は本文でも double 経由 ✓。
- 0068c4e0: 本文は `float(...) / 1000.0 * 30.0` 表記だが、タスク指示どおりバイナリの f64 チェーン (0xdb8c48=1000.0 f64、0xdbe1e8=30.0 f64 を pe_read で実測) が正。
- 0068d700: バイナリ 0xdcd110 の実バイト = f64 57.2957763671875 (pe_read 実測)。
  **注記: RA-101 の「f32 では表現不能」は誤り** — この値は 469367/8192 で f32 でも正確に表現できる。ただし演算自体は fmul QWORD (f64) であり、仕様どおり scale: f64 化する (この定数では数値結果は一致するが seam 幅はバイナリ格納幅に一致させる)。
- 0068db00: 本文で音は `!IsBit1()` 時のみ、名前は cam 判定 (FUN_00645c20) で UIVATSEnterFail/UIVATSExit を選択、cleanup は timer unk04||unk00 時のみ、delete は controller 存在時のみ ✓。
- 00691300: 本文は RemoveKey((unsigned int*)walk) — RA-101 が本体 (hkbasesystem) で確認した「キー探索＋最初一致除去＋先頭コピー」方式を採用。
- 00696f50: 本文 `if (c == 0x42 || c == 0x62)` の内側で常時 true 側 ✓。
- 0069a4b0: 本文 `BSShaderAccumulator(BSShaderManager::Interface, 1, 0x2f7)`、Interface=100 ✓ (0x65 は誤記)。
- 0069b330/0069e230/0069e2a0: 本文 `value > DAT + 1.0` — 1.0 は double リテラルで比較は double ✓。境界反例 (threshold=1-2^-24、value=2.0) で判別。
- 0069b3f0: 本文 `Radius() * 3.0 * value`、バイナリ fmul QWORD [0xdc8050]=f64 3.0 (pe_read 実測) ✓。
- 0069a010: RA-101 の実測 (定数は全て double 格納) に基づき f64 で mul+add。判別値を数値探索で確定。

## 行別記録 (16/16 適用完了)
### 精度系 11件
- 00689260 (680000b/m04 node_value_689260): value を f64 中間で計算し格納点で f32 化、time = ((time_ms as f64)/1000.0) as f32。判別テスト: time_ms=16777219。
- 00689650 (680000b/m04 map_inside_689650): オフセットの和を f64 で計算してから切捨て (y 側は scale - (scale*0.5+cursor) の形を保持)。判別テスト: 和 1.99999997 の境界。
- 00689d00 (680000b/m04 selection_compare_689d00): camera_present seam を追加し両ループをゲート (不在時は -1)。正規化は f64 除算→f32 化。判別テスト: カメラ不在で近い点があっても -1。
- 0068c4e0 (680000c/m08 pain_update): pain = ((pain as f64) + ((diff_u32 as f64)/1000.0)*30.0) as f32 (バイナリの f64 が正、本文の float 表記より優先)。判別テスト: diff=2^24+1、開始値 -503316.48 で ≒0.04125 (旧形 0.03125)。
- 0068d700 (680000/m04 compare_target_angles): scale: f32→f64、view_angle = ((view as f64)*scale) as f32。上記のとおり定数自体は f32 正確値のため数値判別は不可能で、型幅の一致としてテストで固定。
- 0068db00 (680000d/m03 vats_exit): VatsExitIn に is_bit1 / cam_mode / timer_dirty / controller_present を追加。音は !is_bit1 のみ・名前は cam_mode で UIVATSEnterFail/UIVATSExit を選択 (旧 "UIVATSExitOrFail" は廃止)、cleanup_input は timer_dirty のみ、delete_controller は controller_present のみ。判別テスト3件。
- 0069a010 (680000b/m08 pick_screen_uv_69a010): uv = ((uv as f64)*(mul as f64)+(add as f64)) as f32 (x/y 両方)。判別テスト: 数値探索で確定した 1ulp 差の値。
- 0069b330 (680000a/m07 timed_fraction): (value as f64) > (threshold as f64) + 1.0。判別テスト: threshold=1-2^-24、value=2.0。
- 0069b3f0 (b116/b116_c scene_radius_call): ((radius as f64)*3.0*(value as f64)) as f32。判別テスト: 122.93053436279297 (旧形 122.93052673339844)。
- 0069e230 (680000b/m10 progress_69e230): (value as f64) > (threshold as f64) + 1.0。判別テスト: 同型境界。
- 0069e2a0 (680000c/m01 timer_update): (v as f64) > (threshold as f64) + 1.0。判別テスト: 同型境界。
### counter 幅 2件
- 00686800 (680000b/m03 AddEntryIn): count: i32→u16 (wrapping_add)、fac_value/count_after も u16。判別テスト: 65535→fac 65535・count_after 0。
- 00694bf0 (680000b/m06 AddEntry2In): 同上。判別テストあり。
### 意味論・定数 3件
- 00691300 (680000/m05 remove_actor_entries): Entry に data (除去キー) を追加。key=entries[i].data、先頭から最初の同 key を除去、次検査位置は先頭除去 (i==0) なら添字1・他は除去後の添字 i (繰り上がり要素を再検査しない)。判別テスト: 隣接重複キーで1件残る／前方の同キーが除去される。
- 00696f50 (b116/b116_b check_class_key): c∈{0x42,0x62} で常時 true、call(0,0) は mode==2 && flag!=0 のときだけ。既存テスト tests_b の旧期待 (mode 1 で false) を正典側へ修正。判別テストあり。
- 0069a4b0 (680000c/m04 rendered_menu_init): 生成モードを 100 (0x64) と明記しイベントを "accum_new:100,1,2f7" へ (旧コメントの 0x65 と "accum_new:2f7" を訂正)。判別テストあり。

## テスト (実ログ裏付け済み)
- 実行: 2026-12-08 00:0x JST、VM 内。flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (vv-94/test-target、終了後削除済み)、cargo test --offline。
- 結果: 対象 7 クレート全て exit=0、合計 **344 passed / 0 failed**。内訳: 680000=56、680000a=79、680000b=81、680000c=35、680000d=32、680000d2=18、b116=43。新規判別テスト (tests/vv94_fixes.rs) は 19 件全て通過。
- 初回実行で 680000 のみ doc コメント位置のコンパイルエラー (関数引数への ///) があり、行コメントへ直して再実行し exit=0 を確認 (ログ差し替え済み)。
- ログ: vv-94/logs/test-*.log (実行スクリプト vv-94/run-tests.sh)。
- FULLTEST は実行していない (オーナー停止指示中)。

完了: 2026-12-08

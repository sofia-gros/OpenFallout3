# S2-VV-81 状態 (VV-76 一次照合の不一致26行修正)

開始: 2026-12-07 22:25 JST
対象: 正典ファイル f3blk_00bc0000_o2.cpp の不一致26行
出典仕様: vv-76/classification.tsv (vv-81/mismatch.json に抽出済み)

## 進捗
- [x] mismatch 26行を抽出 (00bc1a70, 00bc2170, 00bc2830, 00bc5520, 00bc5570, 00bc58c0, 00bc6640, 00bc8120, 00bc8f60, 00bc95f0, 00bc97a0, 00bc99d0, 00bcb240, 00bcb4a0, 00bcb4c0, 00bcb7c0, 00bcd140, 00bcd6e0, 00bce0e0, 00bcf660, 00bd0510, 00bd82e0, 00bd8580, 00bde750, 00bdf740, 00bdff70)
- [x] 各行: 正典自己確認 → 修正 → 判別テスト → 実行 (完了 2026-12-07 22:4x JST)

## 結果サマリ
- 修正 25行 (コード変更あり) + 1行 (00bc8f60) はバイナリで現行下書きが正しいと確定し変更なし (下記)。
- テスト実測 (vv-81/cargo-test.log に統合保存): wv-b03 スクラッチ 137 passed / 0 failed、b137 fo3_gamebryo_core 1013 + 44 passed / 0 failed、BASE fo3_bsa 18 + fo3_render 74 + 1 passed / 0 failed。いずれも flock + CARGO_BUILD_JOBS=2 + 専用 target (終了後削除済み)。
- コミット: b137 = 905fec7 (ローカル、push なし)、BASE = 087c855 (ローカル、push なし)。wv-b03 は git 管理外のためその場編集 (変更一覧は下記行別記録)。
- PC には一切触れていない。MG 凍結ペイロードにも触れていない。

## 行別記録

### wv-b03 スクラッチ (git管理外・その場編集) — テスト 137 passed / 0 failed (vv-81/cargo-test-wvb03.log)
- 00bc1a70 build_rotated_quad: 正典 (f3blk_00ba0000_o2.cpp の FUN_00bae210: sine=(float)sin((float)(angle/DAT_00e31f80))) を自己確認。仕様通り修正 (Heading を f32 化→f64 で unit_factor 乗算→f32、回転側で /unit_factor→f32、sin/cos は f32)。判別テスト quad_rotation_unit_factor 追加 (unit=180/pi で 1/4 回転になること; 旧形は失敗する)。
- 00bc2170 evaluate_curve: 正典本文で (int)(499.0 * t) を確認。index = (499.0f64 * t as f64) as i32 に修正。判別テスト curve_index_uses_double_product (t=0.5791583 で f32 積は 289、f64 積は 288; ステップ形サンプルで露出)。
- 00bc6640 spawn_pairs: 正典本文 (34576-34595) で条件を確認。条件反転を修正 (range > chance のとき本体実行)、t を f64 中間計算に修正。判別テスト spawn_only_above_chance / spawn_raise_uses_double_intermediates (ビット一致判別値あり)。
- 00bcb4c0 collect_archive_matches: 正典本文 (33826-) を確認。create_hashes シームで正規化パスから両ハッシュを計算し、collect シームへ (archive, count, results, dir_hash, file_hash, list, dir) を渡す形に変更。最後の free は results 配列トークン自体 (旧: 0)。判別テスト collect_passes_hashes_and_frees_array。
- 00bc5570 pack_colour: s = (scale_byte as f64 / 255.0) as f32 に修正。
- 00bc58c0 parse_billboard_leaf: float_at_44 = ((byte as f64) / 255.0) as f32 に修正。
- 00bcd6e0 buffered_convert_write: convert シームを (buffer, size, extra_token, a4) に拡張、extra は Option<(usize, usize)>。判別テスト2件。
- 00bd0510 dispatch_callback: dispatch シームを (member, callback_token, value) に拡張。判別テスト dispatch_forwards_callback_token。
- 00bd82e0 update_speed: Length を f32、経過×1000 を u32 wrapping、除算 f32、最終スケールのみ f64 に修正。判別テスト speed_elapsed_product_wraps_32bit。
- 00bc95f0/00bc97a0/00bc99d0 (batch4.rs lookup_folder/lookup_file/lookup_entry): 正典本文 (95f0: 8507-, 97a0: 28351-, 99d0: 35367-) を自己確認し、キャッシュ＋二分探索＋パス検証の正典アルゴリズムへ全面書換え。判別テスト4件 (blocked flag / cached fast path で status 不変 / パス検証 veto / cached loose hit で即 false)。
  - 仕様との食い違い (軽微): VV-76 仕様は 97a0 の cached 経路について「gate 失敗時に即 false」と読める書き方だったが、正典本文は gate 失敗時は二分探索へ進み、即 false は「gate＋ハッシュ一致かつ FUN_00bc8d10 が真」の場合。正典を優先して実装した。
- 00bc8f60 ensure_lazy_buffer: **仕様と正典・バイナリが食い違い**。VV-76 仕様は「unk2C=1 は value>0 の内側のみ」とするが、正典本文 (10349-10371) では unk2C=1 は if(value>0) の外側 (unk20==0 分岐内では無条件)。バイナリ (Fallout3.exe 0xbc8f60) でも 0xbc8f78 の jbe が 0xbc8f88 (mov al,1; mov [esi+0x2c],al) へ飛び、割当てなしでも ready が立つことを確認。**バイナリ優先で現行下書きが正しいと判定し、コードは変更しない**。代わりに正典挙動を固定するテスト lazy_buffer_ready_set_even_without_allocation を追加。
- 備考: vv82_d::tests::toggle_and_worker (VV-82 レーンのモジュール、本レーン未変更) が初回実行でのみ失敗し再実行で合格 — フレーキーな既存テストと記録する。

### b137 クローン (ローカルコミット 905fec7, push なし) — fo3_gamebryo_core テスト 1013 + 44 passed / 0 failed (vv-81/cargo-test-b137.log)
- 00bc5520 color_5520: (x as f64 / 255.0) as f32 へ修正。
- 00bc8120 stream_open_8120 / 00bcb4a0 forward_bool_b4a0 / 00bcd140 delete_file_d140 / 00bce0e0 create_dir_e0e0: path (と mode) 引数を追加しシームへそのまま転送 (e0e0 の第2引数は正典通り 0 をシームへ渡す形に拡張)。判別テスト seam_arguments_forwarded (シームが受け取った引数を記録して検証)。
- 00bc2830 compare_2830: compare シームを (左辺トークン, 0, 左辺長, 右データ先, 右長) の5引数に拡張し、握り潰していた left_length を渡すよう修正。テストで引数列を検証。
- 00bcf660 sound_init: zeros を [i32; 8] へ (正典本文 13115-13130 で 8 本の int ゼロストアを確認)。既存テストの期待値も [0; 8] へ更新。
- 00bd8580 attenuation_8580: 乗算を f64 化。判別値あり: 入力 9977 で旧形 61538 / 正典 61539 (全数探索で差が出る入力を確認して使用)。
- 00bdff70 placement_copy_ff70: dest 引数を追加し dest + 要素数 を返すよう修正。テストで戻り値を検証。

### BASE クローン (divergent 4件) — 作業中
- 00bde750/00bdf740: 正典ヘッダ構造 (EGTHeader: rows,rowBytes,primaryCount,secondaryCount,outputValue + 予約9語 = 0x38 / FaceRegionHeader: pointCount,firstCount,secondCount,metadata + 予約10語 = 0x38) とレコード構造を正典本文 (35877-, 32883-) で自己確認。facegen.rs に正典レイアウトのパーサ parse_texture_records / parse_geometry_regions を追加 (EGT チャンネルは最終行スロットから逆向きに読む正典順序を含む)。FaceRegionEntry.value は仕様の「u32」ではなく正典構造定義の float が正典 — 正典優先で f32 とした (仕様との食い違いとして記録)。
  - 残件として明記: 既存の parse_texture_morph / parse_geometry_morph (実ファイル FREGT003/FREGM002 向け、ビューア経路で使用中) は置き換えていない。正典関数は「マジック確認済みストリームからの読み取り」であり、実ファイル先頭との対応 (マジック分 8 バイトの扱い) は本レーンの証拠範囲では確定できなかったため、併置とした。統合時の判断材料として残す。
- 00bcb240/00bcb7c0: fo3_bsa に canon_archive.rs を新設し、正典の生成手順 (find_archive: 正規化→0xffff 時フラグ導出→ハッシュ対→キャッシュ合体検索→一覧走査＋キャッシュ格納) と構築手順 (construct_archive: 初期化→Good 判定→headerOnly ビット8→ヘッダ検証ビット1→版数フラグ→エントリ割当てと名前表ビット 0x10/0x20→フォルダ読み→時刻印→prepare→0x2800 設定) をシームモデルとして実装。既存 BsaArchive::open / BsaHeader::read (実パーサ) は置き換えていない (正典の両関数はアーカイブ管理側の生成／構築であり、ファイルパーサとは別関数であるため併置が意味的に正しいと判断。記録として残す)。

### /255.0 精度系 (5520/5570/58c0) について
u8 の全 256 値について f32 除算と f64 除算→f32 化の結果が一致することを網羅確認した。したがって値レベルでの判別力は原理的に存在せず、修正は計算トレース (型と順序) の正典一致として実施した。テストは値の固定 (回帰防止) のみ可能で、判別テストとはならない旨を明記する。

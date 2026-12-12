# S2-VV-89 状態 (RA-93 修正レーン: f3blk_00bc0000_o2 不一致34行) — 完了

開始: 2026-12-07 22:57 JST / 完了: 同日。対象スクラッチ: step2-scratch-wv-b03/crate/src/vv82_a〜i.rs のみ変更。PC/MG凍結ペイロード/vm-drafts は無接触。git 管理外のためコミットなし。

## テスト結果 (ログ裏付け)
- `cargo test` (flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後削除): **185 passed / 0 failed**。
  ログ: ~/workspace/openfallout3/vv-89/cargo-test.log（"test result: ok. 185 passed; 0 failed" を実読確認）。
  警告7件は着手前から存在するものと同数（新規警告なし）。移植コード内に FUN_/DAT_ 由来識別子は 0 件（grep 確認）。

## 自己確認済みの根拠
- バイナリ実測 (VM解析コピー work/p3/Fallout3.exe, md5 cca1519163124089e768cfe336c416a5、PEセクション経由で VA→raw 変換):
  0x01069280 u32=65536 / 0x01069160 9値=[65536,65536,10240,65536,10240,10240,10240,10240,10240] /
  0x00db9568 f32 bits=0x7f7fffff (FLT_MAX) / 0x00db8b00 f64=200.0 / 0x00ea869c f32=38.0 /
  0x00dbf098 f64=0.001 / 0x00db85c0="Data\\" / 境界 lower={15.0,-4.0} upper={65.0,4.0} / 0x00db3438=空文字列。
  units.json でも __real@7f7fffff=0x00db9568 等の対応を確認。RA-93 仕様との食い違いは無し（全行、正典優先の発動なし）。
- 正典本文を自分の目で確認した行: 00bc05e0、00bc3760、00bc5700、00bc6320、00bc9d80、00bd8d50、00bcecc0/00bd1120/00bd7da0、
  00bd7dd0、00bdcf90、00bd3440、00bd3720、00bda600、00bcd300、00bcd680、00bce590、00bce9e0、00bd8c80、00bd32e0。

## 行ごとの結果 (34行すべて修正済み・各行に判別テストあり)
- 00bc05e0 (vv82_b): project_uvs の正確な sqrt を fast_sqrt（ビットハック (bits>>1)+0x1fc00000、f32→f64 除算）に変更。テスト: fast_sqrt(2.0)==1.5（正確な sqrt と不一致を明示）。
- 00bc3760 (vv82_a): new_plain_sub_object の fields[1] を 1.0f のビット表現に。テスト: fields[1]==1.0f32.to_bits()、他は全て 0。
- 00bc5700 (vv82_b): normalize_vec3 を新設し逆数乗算形に（leaf_lighting が使用）。テスト: 除算形と丸めが異なるベクトルで乗算形の正確な f32 値を assert。
- 00bc6320 (vv82_a): bit_vector_assign_range の前進分岐 (next_offset > total_bits) に panic を追加（正典の検証呼び出し相当）。テスト: 終端が総ビット数を超える範囲で panic 終了を assert（ハングしない形）。注記: 下書き既存のループ先頭チェックでも一部経路は panic するが、正典どおり前進チェック位置にも guard を置いた。
- 00bc7fc0 (vv82_c): open_located_file に name 引数を追加し mode 1 で元の name を生成シームへ。テスト: write mode で locate を呼ばず元の名前で生成。
- 00bc9a80 (vv82_i): collect_stale_entries の接頭辞を定数 "Data\\" に固定、スキャン第2引数を "" に固定（path_prefix/master_path 引数を撤去）。テスト: probe パスが "Data\\f1.bsa" であることを assert。
- 00bc9d80 (vv82_e): buffered_archive_read の refill 契約を変更: refill はアーカイブバッファ (&mut) を満たし、その直後に set_pos(0)/set_read_size(result) シームを呼び、コピーは refill 後のアーカイブバッファから。テスト: refill が書いたバイトが出力に現れ、呼び出し順 refill→set_pos→set_read_size を assert。
- 00bca160 (vv82_i): read_inflate_stream の status==1 で break 前に remaining_in/avail_out を代入。テスト: status 1 で生成 40 バイトが消費され n_read==40（旧形では 0）。
- 00bca680 (vv82_f): collect_missing_files に existing_results 入力を追加し、results_present 時はそのトークンをそのまま返す。テスト: 4242 を渡して 4242 が返る。
- 00bcacb0 (vv82_c): construct_archive_stream は stored_size を size のまま保持し、別フィールド flag_size_field に n+1 を格納。テスト: stored_size==100、flag_size_field==4。
- 00bcbf10 (vv82_e): open_archive_by_path の create_file シームへ (mapped, 0x40000, 0, a3) を渡す。テスト: シーム引数を記録して assert。
- 00bcc370 (vv82_i): bootstrap_plugin_archives — 拡張子書き換えを「ext 位置で切り捨てて .bsa を付ける」に変更、CONFIGURED_ARCHIVE_SIZES=[65536,65536,10240,65536,10240,10240,10240,10240,10240] と PLUGIN_DATA_PREFIX="Data\\" を定数化（引数撤去）。テスト: "plugin.espxyz" → 照会パス "Data\\plugin.bsa"、kind2 の容量 10240 を assert。
- 00bcd300 (vv82_c): construct_file_stream の先頭で reset_base(false) を呼び、flag 引数を追加して mode 1 で create(0, flag)。テスト: 呼び出し順と (0, true) を assert。
- 00bcd680 (vv82_c): new_zeroed_stream_state の fields を [u32; 12] に。テスト: [0; 12] を assert。
- 00bcdd30 (vv82_c): ensure_buffer_capacity のフォールバックを定数 FALLBACK_BUFFER_SIZE=65536 に固定（引数撤去）。テスト: 初回 alloc 失敗で alloc_size==65536・結果 false。
- 00bce590 (vv82_c): new_file_cache_state の cache_state を 1 に（dvd_layer=0 は不変）。テストで assert。
- 00bce9e0 (vv82_e): scan_archive_directory の長さを (len as u8) 切り詰めで判定・切り捨て。テスト: 260 バイト名で lookup 引数が 3 バイトになることを assert。
- 00bcecc0 / 00bd1120 / 00bd7da0 (vv82_g): scalar_deleting_destroy_with_base に table_token 引数を追加し base シームへ渡す。行ごとの入口 scalar_deleting_destroy_a/b/c が各行のトークン (0x00ea8998 / 0x00ea8424 / 0x00ea8564) を固定。テスト: 3入口がそれぞれ異なるトークンを base へ渡すことを assert。
- 00bd0ef0 (vv82_d): start_worker の register_a へ global_token、register_b へ shared_token、complete へ (handle, shared_token)。テスト: ハンドル 77 が register_a/b に渡らないことを含め順序・値を assert。
- 00bd1d80 (vv82_f): RegistryEntry.alt_field を i32 に変更し直接比較。テスト: alt=300 が一致。
- 00bd2330 / 00bd2410 (vv82_f): handle_message_sound に target_stack を追加し record シームへ渡す。行ごとの入口 handle_message_sound_first (0x24) / _second (0x34) を新設。テスト: record が 0x24 / 0x34 を受け取ることを assert。
- 00bd32e0 (vv82_g): request_sound_load — normalise シームが正規化後の文字列を返し、ハッシュはその文字列、生成は元の path。set_extra_fields は Option<(u32,u32)> を受け、174/178 は第2コールバック成功時のみ格納、unk0C は常時。テスト: 正規化 "ac" のハッシュ 99（元 "ab" は 98）、生成は "ab"、コールバック失敗時は extra=None で out 値は格納。
- 00bd3440 (vv82_h): pump_sound_positions — z_raise を定数 200.0 (f64)、センチネルを定数 (38.0,0.0,0.0) に固定（引数撤去）、エントリに current トークンを追加し release へキーではなく current を渡す（current==0 では呼ばない）。テスト: z が 203.0、release が [901, 902]（キー 11/12 ではない）、stop のセンチネルを assert。
- 00bd3720 (vv82_h): create_sound_with_metadata — post の後・pair コールバックの前にメタデータコールバックを out ポインタなし (None) で2回目呼び出し。metadata シーム型を FnMut(&mut i32, Option<&mut u32>) に変更。テスト: 呼び出しが [Some, None] の2回であることを assert。
- 00bd7dd0 (vv82_g): initialise_audio_device — window_handle 引数を追加し最初に stored_window_handle へ格納、co_initialise(0) をデバイス生成前に追加、set_cooperative(hwnd, 2) に変更、直後に get_caps(0x60) を追加、リスナー位置を定数 f32::MAX に固定（listener_constant 引数撤去）。テスト: 順序 [co0, dev, coop1234/2, caps0x60, prim, query, listener, pos] と位置 [f32::MAX; 3] を assert。
- 00bd8c80 (vv82_g): stop_sound — 0x40 クリアを has_buffer && has_channel の全経路に移動、stop_3d は has_3d のときのみ（引数追加）。テスト: status 書き換え経路でも state の 0x40 が消え、3D 無しでは stop_3d を呼ばない。
- 00bd8d50 (vv82_g): apply_sound_volume — 末尾を正典の入れ子に: チャネル内でのみ、bit10 clear なら second に other・first に damage、bit10 set なら両方 -10000、チャネル不在時は即 false で何も適用しない。ratio を f32 経由（(base as f64/100.0) as f32、other の積は f64 経由）、global 積を (f64 * 100.0) as u16 に精度修正。テスト: bit10 経路で first/second とも -10000、チャネル不在で無適用・false を assert。
- 00bda600 (vv82_h): create_effect_buffer — ガードに output_count == 0 を追加、alloc 直後・カウント増加前に fill_format(format) シームを追加。テスト: output_count 0 で alloc 前に拒否、正常系で format→device の順とカウント増加を assert。
- 00bdb1a0 (vv82_h): play_sound — apply_volume を buffer/channel ブロックの外へ移動し常時呼び出し。テスト: バッファ無しでも apply_volume が呼ばれ結果は false。
- 00bdcab0 (vv82_h): apply_control_matrix の境界を定数 [15.0,-4.0]/[65.0,4.0] に固定（引数撤去）。テスト: 入力 [10,-10] が [14.0,-5.0]（fetch 1.0 差引後）になることを assert。
- 00bdcf90 (vv82_i): load_controls — epsilon を定数 0.001 (f64 比較) に固定（引数撤去）、第2ノルム検査の後に scale_second(i, j, 1.0/norm2) シームを追加。テスト: 10 組全てで scale 0.5 が呼ばれることを assert。

## 残件
なし（34行すべて完了）。同期（MG 側への反映）は本レーンの範囲外。

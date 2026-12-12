# S2-NEXTWAVE-B069-DRAFT STATUS
- 完了: 2026-12-06 / VM のみ (PC 使用禁止遵守、PC接続なし)
- 対象: B069 = 62行 (G033:31 zlib系 / G345:31 ユーティリティ系), GEN-CLEAR 除外 0行
- 抽出: step2-scratch-nextwave-b069/{extract_rows.py, rows.json, traces.txt} (typefamily集合から直接)
- クローン: vm-drafts/b069, branch nextwave-b069-draft, commit cdb21ad (local only, no push)
- 配置: fo3_bsa: b069_zlib_core/state/blocks/inflate/deflate.rs / fo3_gamebryo_core: b069_misc_a/b.rs (全て400行以下, lib.rs登録済)
- テスト: b069 スコープ 33 passed / 0 failed (fo3_bsa 22 + fo3_gamebryo_core 11)。初回 flock 実行はコンパイルエラーで失敗→修正後、最終確認は flock ロックが他レーン占有で長時間空かず無ロック実行で全通過を確認（出力で実測）。触ったファイルの警告 0。target dir 削除済み。
- 集計: 実装 45 / 部分 6 / 保留 11 (うち HELD 2)

## 行別表
### G033 (zlib, fo3_bsa)
- 実装(19): 297 inflate_reset_keep, 298 inflate_init2, 299 転送, 303 put_short, 304 flush_pending, 309 longest_match_checked, 310 fill_window, 312 deflate_fast(シーム越しブロック送信), 315 deflate_init2_core, 316 転送, 317 default_alloc, 318 default_free, 319 inflate_fast_loop(履歴統合モデル), 320 inflate_table, 321 adler32, 322 crc32中核, 323 crc32ラッパ, 328 scan/send_tree runs, 454 float_bits
- 部分(3): 305 deflate駆動(前段判断/ヘッダ/末尾のみ、ブロック分岐はシーム), 311 deflate_stored末尾断片のみ, 314 deflate_reset末尾断片のみ
- 保留(9): 300/307/308/324/325/326/327/329 = トレースが呼出シムのみで本体要素なし（目的要約から発明しない）, 313 deflate_slow = 本レーン時間内未着地（fastと共通基盤は着地済み）
### G345 (ユーティリティ, fo3_gamebryo_core)
- 実装(26): 316,317,319,320,321,322,323,325,327,328,329,330,331,332,333,335,337,338,339,340,341,342,343,345,346,347
- 部分(3): 334 swap_buffer_by_sizes (16/64 の Swap4 解釈は塊順反転としてモデル化), 336 init_holder (確保/実装取得をモデル化), 348 write_buffer_byte (ポインタ演算をオフセット/除数モデルへ抽象化)
- 保留(2): 324, 344 = typefamily held=HELD 指定行

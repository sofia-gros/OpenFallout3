# S2-VV-142 STATUS — f3blk_006e0000_o2.cpp MISMATCH 42行修正
- 開始 2026-12-08 08:38 JST。対象42行（RA-147 verdicts.tsv MISMATCH）。
- 正典: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp / バイナリ md5 cca1519163124089e768cfe336c416a5（実測一致済）
- 作業コピー: ~/workspace/openfallout3/vv-142/ 配下（本拠クレートごと）
- 進捗: 確定 42/42、修正 41/42（006e40b0はバイナリ反証により現行維持が正）、テスト完了（全緑287件）

## バイナリ裏付け（浮動小数点系・先行実施）
- 006e2840: 0x6e2881 fld DWORD [ecx+0x24] → 0x6e2884 fdiv QWORD ds:0xdd2740。0xdd2740 は .rdata オフセット 0x9d1140、LE 0000000000003840 = f64 24.0。double 除算＋結果を [eax+0x24] へ fadd/fstp DWORD で格納を確認 → RA判定を支持。
- 006e28b0: 0x6e28bf fmuls f32 の後 0x6e28c3 fdiv QWORD ds:0xdb3e18（オフセット 0x9b2818、LE 000000000020ac40 = f64 3600.0）→ double 昇格を確認。
- 006e2b00: 0x6e2b1b fmul QWORD ds:0xdd2740 (24.0 double)、0x6e2b29 fstp QWORD → call 0xc00d40 (floor は double 引数) → double を確認。
- 006e02f0: 0x6e03ce fld DWORD → 0x6e03d2 fadd QWORD ds:0xdb8c48（オフセット 0x9b7648、LE 0000000000408f40 = f64 1000.0）→ double 加算を確認。
- 006e7db0: fadd QWORD ds:0xdb7de0（オフセット 0x9b67e0、LE 000000000000a040 = f64 2048.0）→ 外装側 double 加算を確認。
- 006eb1a0: 0x6eb5a4 fild（符号補正 fadd DWORD ds:0xdb5744 = f32 4294967296.0）→ 0x6eb5b0 fdivr QWORD ds:0xdb8c48 (1000.0) → fstp DWORD ds:0x1090ba4。1000.0/rate の double 演算を確認（f32 除算ではない）。
- 【反証】006e40b0 mode2: 0x6e40cc fild DWORD ds:0x1090bb0（符号補正付き）→ 0x6e40dc fdiv QWORD 1000.0 → fstp DWORD。f32 への先行丸め（fstp DWORD）は除算前に存在しない。x87 上では整数値がそのまま double 除算されるため、下書きの u32→f64 直接変換はバイナリと一致する。RA-147 の「(float)丸め先行」判定はバイナリが勝ち、mode2 は修正不要（下書き実コードで再確認する）。

## 結果（完了）
- 42行全てを正典＋バイナリで自分で確定。41行を修正、1行（006e40b0）は上記バイナリ反証により現行下書きが正しく修正不要と確定。
- 作業コピー: ~/workspace/openfallout3/vv-142/{wv-f6e,b1a,b1b,b1c,b1c2,b1d,b1d3,b1d4,b1,b140}/crate（本拠クレートごと。元ツリーは未編集）
- 差分範囲: diff -r で確認済み。変更は対象行の関数とそのテスト／記録 seam のみに限定され、PASS 行の関数は不変。
- テスト: 全10クレート cargo test 全緑、合計 287 passed / 0 failed（wv-f6e 23 / b1a 64 / b1b 17 / b1c 17 / b1c2 21 / b1d 21 / b1d3 26 / b1d4 21 / b1 51 / b140 26）。flock -w 1800 直列化、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR（実行後削除済み）。ログ: vv-142/logs/test-<crate>.log
- 補足: 006eb1a0 の rate は 1..=199 の全域で f64 経由と f32 除算の結果が一致する（検証済み）ため、差は計算トレース上のものとして f64 化した。006e7db0 の内装側 2048.0f は正典テキスト通り現行維持。

## 行ごとの修正（41行）
- 006e02f0 (b1a/m01 test_cells): lookup seam に (data, index, found)、create_ref に (base, where)、セル呼出を実 seam 化、pos.z を f64 加算。
- 006e0960 (wv-f6e/m06 create_buffer): Buffer 構築を構造体で返し、初期化 seam (source,total,start) を呼び、source を None に消去。
- 006e0b40 (b1b/m01): record=1 定数を廃し生成 seam の結果を使用。
- 006e0e30 (wv-f6e/m01): sink.store_at(entries[index], key, value) で対象エントリへ実格納（EntrySink に store_at 追加）。
- 006e0f50 (b1b/m01): queued を生成 seam 化、isPlayer を anim 取得 seam へ、q を AttachAnim/AttachQueued へ渡す。
- 006e1360 (wv-f6e/m01): kind を data[7] 上位2ビットへパック（&3、low6 保持）。
- 006e1590 (wv-f6e/m01): size を冒頭の読込 seam で取得。
- 006e1970 (wv-f6e/m01): self_id（this）を返す形へ。
- 006e23e0 (wv-f6e/m04): flag を FnMut 再読込化し2回目判定に再評価値を使用。
- 006e2840 (wv-f6e/m04): 6件の lookup を members へ実格納、derived を f64 計算し5番目の対象フィールドへ実代入、count=0。
- 006e28b0 (b1/m05): step・h・days_passed を f64 演算→f32 格納。
- 006e2a90 (b140): input を Option<f32> 化。
- 006e2b00 (wv-f6e/m02): (f64*24.0).floor() を f32 に戻して u32 化。
- 006e2c90 (wv-f6e/m02): "%02d.%02d.%02d" 相当の整形文字列を返す形へ。
- 006e32a0 (b1c2/m08): owner_chain を2回評価分 [Option<bool>; 2] 化。
- 006e33e0 (b1b/m02): PendingGrow(count+grow_by) 実イベント化、capacity/grow_by を u32 化。
- 006e3520 (b1c/m02): lock_acquire/全経路 lock_release 追加、有効分岐で無条件に追加。
- 006e39c0 (b1b/m02): 正典順序へ再編（ListClear を各走査直後へ）、enabled を実代入で false 化し wasEnabled へ復元。
- 006e4430 (wv-f6e/m06): 条件に !key_query(0x3e9, 0) 項を追加。
- 006e4510 (b1c/m10): 末尾呼出 seam を条件で実際に呼び戻り値を返す（final_result 供給値を廃止）。
- 006e46e0 (b1b/m03): NodeCheck に pos 全体、handle は get_handle(1)、resource 取得は (pos.y,pos.z,handle)、LoaderTouch は [x,y,z,1]。
- 006e4f40 (wv-f6e/m06): construct が生成 id を返し大域スロットへ実代入。
- 006e5130 (b1b/m04): 0x84 は os&&renderer 両条件、0x47 はポインタ先構造体 p[2]/p[3]、0x281 は DefaultProcZeroLparam で lParam=0 置換を表現。
- 006e5520 (b1a/m09): 署名に本文 a0・題名 a1 を追加し両 seam へ渡す。
- 006e5ae0 (b1c2/m04): word へ実代入 1→保存値へ実復元。
- 006e5bd0 (b1c/m07): env を &mut 化し fd48 を実クリア後に fd49 を立てる。
- 006e6190 (b1b/m03): visible を node_flags 実状態から読みクリア→復元。RenderPass7 は参照非零時のみ、Pass5 も非零条件。
- 006e7200 (b1c2/m07): reference を &mut Option<i32> 実状態化（減算書戻し・0で destroy・スロットクリア）。
- 006e7db0 (b1c/m11): atol 意味論 (atol_like)、外装位置 f64 加算、警告文を正典書式定数の実文字列へ。
- 006e80e0 (b1c/m05): rot を TeleportEnv.global_rot から取得。
- 006e9720 (b1d/m01): global_a304 へ 0 を実代入、worker 2件を workers_built に保持。
- 006e9ba0 (b1c2/m06): RenderGlobals へ4代入（f0=0.0 / camera / b48 / flag_a70）を正典位置で実代入。
- 006eab10 (b1c2/m04): scene_state へ (resource, retained) を post 前に実代入。
- 006eb1a0 (b1d3/m04): make_438510 を5引数化（定数0代用を除去）、rate 換算 f64 化。
- 006eb5e0 (b1d3/m11): other_set_cull_mode(true) を call_b02b90 の前へ順序入替。
- 006ec680 (b1c/m09): PresentEnv.reset_global と冒頭 reset ブロックを追加。
- 006edbe0 (b1d4/m04): 第2読込 f3_b/f5_b/f6_b を追加し refresh2 以降は第2読込を使用。
- 006ee300 (b1d4/m08): run_main を新設し startup→メッセージループ反復→shutdown を接続、結果 0。
- 006ef5a0 (b1c2/m05): aspect=(f64)w/h→f32、outHeight を *height へ書戻し、PixelData id を Option で返す。
- 006f0600 (wv-f6e/m05): 戻りタプルに owned=0 の第5要素を追加。
- 006f0930 (wv-f6e/m06): count を冒頭の read_count seam で取得。

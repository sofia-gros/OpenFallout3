# S2-RA-185-STATUS — 0043a670 独立再照合（完了）

開始: 2026-12-08 13:11 JST / 完了: 2026-12-08
対象: 正典ファイル f3blk_00420000_o2.cpp の 0043a670 の1行のみ（VV-172 最終形の再照合、判定のみ・コード無編集）

## 判定: PASS

## 根拠（全て正典本文とバイナリで独立に裏付け。VV-172/VV-163 の記録は主張として扱い未採用で検証）
- 正典範囲を自己確認: f3blk_00420000_o2.cpp 行30387–31317（931行）、関数本体は相対行792–929。VV-172 の canon 抽出（vv-172/scratch/canon/0043a670.cpp）は正典と完全一致。
- バイナリ md5 自己確認: cca1519163124089e768cfe336c416a5。
- 高さ: 正典相対920行 `DAT_0116f29c = ReloadHeight(0);` は呼出形。実装は height_call(0) シームで復元（snapshot 化なし）。バイナリ 0x43abb8 `flds 0x116f1fc` は ReloadHeight のインライン実体（大域読取）と整合。
- 先頭 world 分岐: 正典相対794–799行。バイナリ 0x43a699 で name(+0x88) を検査し、0x43a6ac と 0x43a6bb で 501cc0 を2回呼び、615b90(point,15) と 615310(point) へ別々に渡すことを自己確認。実装は handler_of_name 2回評価＋handler_b90(point,15)＋handler_p310(point) で一致。
- root: 正典相対854–855行 bare 評価＋ReloadDropFlag()→FUN_008d69e0。実装は root_eval 破棄→drop_flag→root_reset69 の順で一致。root_eval は全体で3回（bare、相対864行の条件、相対871行の条件）——テストでも自己実行で確認。
- 評価順: バイナリ 0x43a70c で main の current フィールド読取 → 0x43a714 で scene の 4d5110 呼出の順を自己確認。実装は main_current→scene_key の順で一致。一致時のみ main_clear(0)。
- mode 呼出は最大3回（相対816・858・927行）で実装と一致。lock 判定は相対901行 `!DAT_0106f621 || FUN_0052a5e0()` の短絡どおり実装され、flag_f621 偽では lock_check を呼ばない。Release は相対121行どおり depth-- 後に 0 のときだけ CAS。
- 末尾 handler: バイナリ 0x43abd0 が name(+0x88) を無検査で ecx に入れ 501cc0 を呼び、[eax+4] の非零を 0x116f29b へ格納——null 検査なしの無条件評価を自己確認。実装も無条件。
- 中心計算: バイナリ 0x43ab76〜 fild grid→fld 0.5(0xdb7de8)→fadd→fld 4096.0(0xdb8d70)→fmul→fstps f32。実装は f64 演算→f32 格納で一致。
- 定数の自己再デコード（.rdata/.data、LE）: 4096.0 double @fileoff 0x9b7770 = 000000000000b040／0.5 double @0x9b67e8 = 000000000000e03f／フェード初期値 f32 0.3 @0xb47558 = 9a99993e（実装は setting_value の実行時フィールド読取で定数返しでない）／大域ポイント @0xb707a4 = (0.0, 1.0, 0.0)（実装は global_point の値渡し実行時読取）。
- **パス文字列（重要）**: バイナリ fileoff 0x9b7550 のバイト列は小文字 `"c:\_Fallout3\Platforms\Common\Code\Fallout Shared\TES.cpp"`（57バイト、終端 NUL まで自己読取）。正典本文（相対910行）は `"D:\_Fallout3\..."` と食い違う。原則どおりバイナリが勝ち、実装の SOURCE_PATH はバイナリのバイト列と完全一致することを確認した。バイナリ内に正典の D: 版文字列は存在しない（検索結果 -1）。
- 本体の全経路を自分で走査し、上記以外の差異は残っていない: flag217=false、name_call(resource)、ad3b60(0)、root_set_process(1) 無条件、sceneTmp 値コピーと FUN_008d7dc0(0) 相当の scene_field=0 化の位置、contains 真偽の activate/set36 分岐、savedX センチネル3分岐（reload_check は else-if でのみ・saved リセット位置含む）、main_b0→player_item(0)→main_33e0 の順、interior の grid flags &= ~1 と call_615510(1) 無条件、state_b/update_pos(!state_b)、cell_at→cells_check→transition(1,cellA)、!mode の audio(4)、shader/reset_a/reset_b/mgr_d の順序、position=(x,y,0)→adjust_z 書戻し→flag7ba0 false→place(position, 大域ポイント, 1.0f)→true、playing 二重評価（相対879・897行）、fade(true, 設定値, true)、terrain 4呼出の順序、scene_done 偽時の tex_refresh 2回（各読取は呼出直前）、outdoor→skyCount!=0 時のみ tex_set_mode(3)→obj_update→call_619550(0)、playing 時の reset_a2 と menus 無し又は state!=0x17 の event(2)、lock ブロック内の call59(1)×2 と wait 時の sky_flush、文脈 (29,true,パス,3434) と TLS 保存・復元、node の DecRef は文脈破棄より前（逆順破棄）、else の zone Clear（DecRef＋ポインタ0化）、flag_cf81=true、prev_center=center、flag_cafc=false の読戻しによる flag_f29a、末尾 mode 偽時の pathing。
- 観察（不一致ではない）: (a) バイナリは中心 x を center/prev 両方へ格納してから y を計算するが、間に観測可能な呼出はなく最終状態は同一。(b) 正典の FUN_00454b50 はインラインの純粋ゲッタで、条件と引数で2回現れるが副作用がなく、実装の name_str 1回評価と計算トレースは同一。

## テスト自己実行（裏付けとしてのみ記録）
flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR（ra-185/target、使用後削除）で cargo test を自分で実行し実ログを読んだ: 統合テスト7件全合格（full_order_and_state、center_is_f64_computation、sentinel_branches、lock_short_circuit_and_release、tail_handler_unconditional_and_text_branches、fade_playing_menus_sky_guards、root_eval_count_and_scene_key_mismatch）。判定の根拠は正典＋バイナリ照合であり、テスト全緑は根拠にしていない。

台帳フリップなし。PC 未接触。verdict は ra-185/verdicts.tsv に記録。

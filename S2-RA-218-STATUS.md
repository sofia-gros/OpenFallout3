# S2-RA-218 STATUS
対象: f3blk_004e0000_o2.cpp 行 004f9c50 (m07::set_animation, 正典1055行) — VV-212 M1修正の独立再照合
開始: 2026-12-08 16:48 JST
状態: 開始
- バイナリ md5: 自分で確認済 cca1519163124089e768cfe336c416a5 (期待値と一致) — Fallout3.exe at work/p3/
- 正典: 自分で sed 27518-28572 切り出し 1055行 (ra-218/canon_mine.txt)、VV-212/RA-208 切出しと完全一致。プリアンブル読了 (ControllerManager::SetFlag8, FUN_0044dc70 宣言 line621 等)。
- M1 正典裏付け: 当該呼出は本文873行目 (ファイル28390) `activated = FUN_0044dc70(this, open, 1);` の1回のみ。直後は Idle/SpecialIdle 検索へ直行。activated の読みは本文908行目 `if (!activated)` のみ。真の場合の追加呼出・ストアなし。
- M1 バイナリ裏付け: 自前 objdump 0x4fa100-0x4fa400 (ra-218/disasm_mine.txt): 0x4fa1cb call 0x44dc70 (push 1/open/this)、0x4fa1d3 結果を [esp+0x23] へ格納のみ、次は 0x4fa1d7 Idle 名ロード→0x4fa1f5/0x4fa22d の 0x44dbf0 呼出。次の読みは 0x4fa258 の比較 (if !activated 相当)。間に条件付き呼出・ストアなし。
- diff: 自分で diff -r vv-202/crate vv-212/crate → m07.rs 136-138 の3行削除のみ、他全ファイル一致を確認。
- 後段分岐: m07.rs 最終形で if !activated {flag8_on, mgr_play0, play_seq0...} の後 mgr_play0+flag8_off が無条件実行 → 正典 (SetFlag8(true)->FUN_0045c7f0->...->FUN_0045c7f0->SetFlag8(false)) と一致。バイナリでも 0x4fa260 orw $8 (on), 0x4fa26b call 45c7f0, 0x4fa2c1 call 45c7f0 (2回目/無条件合流), 0x4fa2ce andw ~8 (off) を確認。
状態: プローブとテスト再実行へ
- 自作プローブ裏付け: ra-218/probe_old (vv-202) と probe_new (vv-212) に同一 examples/probe.rs を置き同一4シナリオ実行 (flock/CARGO_BUILD_JOBS=2/専用target、終了後target削除)。diff probe_old.txt probe_new.txt = `12d11 < activate` と `29d27 < activate` のみ。activated=true の A(sequence無し)・B(Idle有り) で "activate" 1行除去のみ、activated=false の C・D は完全一致。後段は不変: A新 mgr_play0=1回・flag8_off有・flag8_on無、C mgr_play0=2回・flag8_on/off有 — 正典どおり。VV-212 のプローブ主張と一致。
- テスト弁別不能の自己確認: t07.rs に完全一致文字列 "activate" の参照は無し (activate_check のみ)。activated=true を使うテスト manager_no_sequence_activated_still_plays_manager_once は mgr_play0 回数と flag8 のみ検証し "activate" の有無を検証しないため、削除前後とも通過する。判定根拠は要素トレース (正典+バイナリ) に置く。
- テスト再実行 (自分で実行、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=ra-218/target、rustup 1.99.1、終了後 target/testcopy 削除済): **130 passed / 0 failed, exit 0** (ra-218/test_mine.log)。内訳 t01=7 t02=8 t03=8 t04=9 t05=16 t06=15 t07=31/31 t08=14 t09=10 t10=12 (+lib 0, doc 0)。VV-212 主張と一致。注: 初回2回は rustc/rustdoc が PATH 外で doctest 起動失敗 (exit101、テスト本体は130/0) — 環境要因であり PATH を toolchain bin に通した3回目で exit 0 を確認。コード側の失敗ではない。
- D1-D6・UB hold 5件の保存: diff -r が m07.rs 3行削除のみであるため、他21ファイルはバイト単位で同一、m07 内の他要素も同一。m07 の UB 注記 (header の race fetch、seq0 無検査、get_race、saved 復元の各コメント) も最終形に残存を目視確認。よって RA-208 が合格とした項目は最終形に保存されている。
- 訂正事項: なし。RA-208 / VV-212 の根拠記述に誤りは見つからなかった (H5 分類文言訂正は RA-208 側の訂正として既に記録済みで、本件判定に影響なし)。

## 判定: **PASS**
004f9c50 (m07::set_animation) に対する VV-212 の M1 修正は正典・バイナリと100%一致する。削除された "activate" イベントには正典・バイナリ双方に対応する呼出・ストアが存在せず、削除後の後段分岐 (if !activated 読み、mgr_play0 回数、flag8 on/off) は正典どおり。残差異なし。
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。
- 完了: 2026-12-08

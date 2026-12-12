# S2-VV-162 状態 — f3blk_00620000_o2.cpp 2行修正 (RA-173 MISMATCH の修正)
- 開始: 2026-12-08 12:08 JST
- 対象: 0062b620 (use workbook echo 条件) / 006275f0 (短絡喪失3件+副次1件)
- バイナリ: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 (自分で md5sum 確認済、指定値と一致)
- 作業場所: ~/workspace/openfallout3/vv-162/crate (vv-160/crate のコピー、元ツリー無編集)。scratch は vv-162/scratch/
- 台帳フリップなし・PC未接触・鍵素材接触なし

## RA-173 主張の独立裏付け (正典本文 + バイナリで自分で確認)
- [x] 0062b620 workbook: 正典 extract L743-745 (canon L24744+827行ファイル内) — menu が非null なら tile cast の成否によらず無音、echo は else (menu==null) のみ。バイナリ: 0x62c0e0 call beaf00(0x402 push @0x62c0db)、RTTI cast @0x62c0e9、cmp 0 @0x62c0f1 → je 0x62c127 が echo site (push 0xe042e0 / call 0x62b4e0 @0x62c12d)。menu≠0 時は第2 cast @0x62c105、失敗時 je 0x62c806 (echo でない)、成功時 call 0x635360 @0x62c117 → jmp 終了。RA 主張と一致。
- [x] 006275f0 (A): 正典 extract L1290-1292 — be97a0(2,0)/(3,0)/(0,0)/(1,0) を ! の && で連結。バイナリ: 0x627a0d cmpb 0x4d4、be97a0 @0x627a27 (2,0) test→jne 0x627a81 で残り全てスキップ、@0x627a40 (3,0) jne スキップ、@0x627a58 (0,0)、@0x627a70 (1,0)、全て 0 の時のみ call 0x61ef80 @0x627a7c。短絡を確認。
- [x] 006275f0 (B): 正典 extract L1668-1671。バイナリ: call 0x61eb20 @0x6289f4、test→je 0x628a4f (偽なら be97a0 一切なし)、be97a0(0xe,1) @0x628a0e jne で第2項スキップ、be97a0(0xe,2) @0x628a28 je で打ち切り、be8410(0xf,0) @0x628a42 は (0xe,*) 非0 の時のみ到達。RA 主張と一致。
- [x] 006275f0 (C): 正典 extract L1787。バイナリ: be97a0(0x1c,1) @0x628d41、test→je 0x628df6 でブロック全体スキップ、6301b0(true) @0x628d55 は非0 の時のみ、続いて 62d760(0x3ef) @0x628d5f、jne スキップ。現行実装は mgr_6301b0 を条件前に無条件呼出 (f275f0.rs L407)。RA 主張と一致。
- [x] 006275f0 副次 prefTile: 正典 extract L1682 — pmenu->GetTile() を becf60 の receiver と beabd0 の receiver で2回評価。現行実装は menu_tile 1回 (f275f0.rs L858)。タスク指示どおり2回評価へ戻す。

## 修正 (全て完了、hold なし)
- [x] 0062b620 (vv-162/crate/src/f2b620.rs): book_menu_open シームの bool を3値 enum `BookMenuState { NoMenu, MenuWithoutBookTile, BookTileOpened }` に変更し、呼出側は `== NoMenu` の時のみ echo。正典 extract L743-745 + バイナリ 0x62c0f3 je 0x62c127 (echo は menu==null のみ) / 0x62c10f tile cast 失敗時 je 0x62c806 (無音) が根拠。それ以外の経路は無編集。
- [x] 006275f0 (A) (f275f0.rs): b4d4 ブロックを `b4d4 && {controls+ctrl_key(2,0)==0} && {…(3,0)} && {…(0,0)} && {…(1,0)}` の短絡チェーンに復元 (借用規則のため各項はブロック内で controls を束縛、評価順序・短絡は正典どおり)。根拠: 正典 extract L1290-1292 + バイナリ 0x627a27/40/58/70 の各 test→jne 0x627a81。
- [x] 006275f0 (B): bremapped を `fn_61eb20() && { (0xe,1) || (0xe,2) } && { ctrl_key8410(0xf,0)==0 }` の単一 && チェーンに復元。ガード偽では (0xe,*)・(0xf,0) は一切呼ばれない。根拠: 正典 extract L1668-1671 + バイナリ 0x6289f4 je 0x628a4f / 0x628a0e / 0x628a28 / 0x628a42。
- [x] 006275f0 (C): 条件前に巻き上げられていた mgr_6301b0(true) を && チェーン第2項のブロック内へ戻した (ctrl_key(0x1c,1) 非0 の時のみ呼出→続いて mgr_62d760(mgr,0x3ef))。根拠: 正典 extract L1787 + バイナリ 0x628d41 test→je 0x628df6、0x628d55 call 6301b0、0x628d5f call 62d760。
- [x] 006275f0 副次: prefTile 構築で menu_tile を cf60 receiver と abd0 receiver で2回評価に復元。根拠: 正典 extract L1682。
- [x] 弁別テスト: 呼出記録モック (ctrl_key/ctrl_key8410 の引数列、mgr_6301b0/62d760/menu_tile/61ef80 の回数、BookMenuState 切替) で新規12件追加 (f275f0 +9、f2b620 +3)。
- [x] 弁別性証明: scratch/oldform-crate に旧形ロジック (A 無条件評価 / B 旧ブロック / C 巻き上げ / prefTile 単一評価 / workbook は bool 潰し相当の `!= BookTileOpened` で echo) を再現して同テストを実行 → 33 passed / 7 failed。失敗は弁別テストちょうど7件 (b4d4 短絡×2、remapped guard_false、mgr_fetch_waits、pref_tile、workbook_menu_without_book_tile、remapped_second_probe_hit は prefTile 回数経由)。アンカー系 (全0で発火・第1 probe ヒット・mgr 実行時・NoMenu echo・BookTileOpened 無音) は両形で合格。ログ: vv-162/scratch/oldform-test.log。
- [x] テスト実行 (修正形): flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 target (vv-162/target、使用後削除済) で `cargo test` を自分で実行し実読 — **40 passed / 0 failed** (従来28 + 新規12)。ログ: vv-162/test1.log。scratch 側 target も削除済。
- 台帳フリップなし・PC未接触・鍵素材接触なし。再照合は別 RA レーンの担当 (本レーンは判定しない)。

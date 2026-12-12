# S2-RA-175 状態 — f3blk_00620000_o2.cpp 2行 独立再照合 (VV-162 修正形の検証)
- 開始: 2026-12-08 12:12 JST / 完了: 2026-12-08 12:16 JST
- 対象: 0062b620 / 006275f0 (正典 f3blk_00620000_o2.cpp)
- バイナリ: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 (自分で md5sum 確認済、タスク指定値と一致)
- 被検証物: vv-162/crate (編集なし)。実装者 (VV-162)・前回判定者 (RA-173) の記録は主張として扱い、正典本文+バイナリで独立裏付け済み
- 台帳フリップなし・PC未接触・鍵素材接触なし・/tmp 未使用

## 進捗
- [x] diff 確認: vv-160/crate → vv-162/crate の変更は f2b620.rs と f275f0.rs のみ (diff --brief で確認。f22520/f26070/lib.rs/Cargo.* は無変更 → RA-173 PASS の 00622520/00626070 は不変として扱える)。f2b620.rs の変更は enum 追加・シーム署名・呼出条件・テストのみ、f275f0.rs の変更は (A)(B)(C)+prefTile の4箇所+テスト計装のみ
- [x] 0062b620 照合済 → PASS
- [x] 006275f0 照合済 → PASS
- [x] テスト自己実行 (裏付けのみ): flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 target (ra-175/target、使用後削除済) で cargo test を自分で実行し実読 — 40 passed / 0 failed。判定根拠は正典+バイナリの要素トレースであり、テストは根拠にしていない
- [x] verdicts.tsv 作成: ~/workspace/openfallout3/ra-175/verdicts.tsv

## 判定根拠 (要約、全文は verdicts.tsv)
### 0062b620: PASS
- 正典 canon L25485-25488: menu 非null なら tile cast 成否によらず無音、echo は menu==null の else のみ、FUN_00635360 は tile 非null 時のみ
- バイナリ (自分で objdump 確認): 0x62c0e0 call beaf00(0x402)、cast @0x62c0e9、cmp 0 @0x62c0f1 → je 0x62c127 が唯一の echo site (push 0xe042e0 / call 0x62b4e0 @0x62c12d); menu≠0 時は第2 cast @0x62c105、失敗時 je 0x62c806 (無音)、成功時 call 0x635360 @0x62c117
- 修正形: 3値 enum BookMenuState {NoMenu, MenuWithoutBookTile, BookTileOpened}、echo は == NoMenu の時のみ。3経路行列 (menu==null / menu≠0+tile成功 / menu≠0+tile失敗) で echo 有無・635360 呼出有無とも正典・バイナリと一致、写像の取り違えなし

### 006275f0: PASS
- (A) 正典 canon L26861-26865 + バイナリ 0x627a0d ゲート (cmpb 0x4d4)、be97a0 @0x627a27 (2,0) / @0x627a40 (3,0) / @0x627a58 (0,0) / @0x627a70 (1,0) 各 test→jne 0x627a81、全0時のみ 0x61ef80 @0x627a7c。修正形の && チェーン (項ごと controls() fetch 含む) は短絡点まで一致
- (B) 正典 canon L27239-27242 + バイナリ call 0x61eb20 @0x6289f4 → je 0x628a4f (偽なら probe 一切なし)、(0xe,1) @0x628a0e jne で第2 probe スキップ、(0xe,2) @0x628a28 je で打ち切り、be8410(0xf,0) @0x628a42 は (0xe,*) 非0 時のみ到達。修正形の単一 && チェーンは引数列・順序・到達条件とも一致
- (C) 正典 canon L27358 + バイナリ be97a0(0x1c,1) @0x628d41 → je 0x628df6、6301b0(true) @0x628d55 は非0時のみ、続いて 62d760(0x3ef) @0x628d5f。修正形は mgr_6301b0 を && チェーン第2項内へ復帰、巻き上げ解消、後続呼出順序も一致
- 副次 prefTile: 正典 canon L27253 の GetTile() 2回評価に対し、修正形は menu_tile 2回呼出に復元済み

## 最終判定
- 0062b620: PASS
- 006275f0: PASS
- 台帳フリップなし・PC未接触・鍵素材接触なし

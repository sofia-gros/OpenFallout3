# Phase 2 ハーネス試作レーン STATUS

- 2026-12-10 開始。背景資料（PLAN.md Phase 2、レーンC報告、Phase 0 pc-measure キット）を確認済み。
- 次: PC 前提確認（VS2005 ツールチェーン実在確認）＋校正セットの located 行の棚卸し。
- 2026-12-10 PC 前提確認: VS2005 は PC に未導入（インストール・展開済み・ISO のいずれも無し）。f3_decomp tools/get_vs2005.py の手順で Vista SDK ISO から展開する方針に決定。VM に 7z を導入し ISO をダウンロード中。
- 校正行の棚卸し: located 277 行（PASS 124 / MISMATCH 152 / SPECIAL 1）。パイロット批次を確定: F=数式2行（00581a30, 00582720）、Q=スクリプトクエリ MISMATCH 4行（0050f530, 00512b00, 005122d0, 00512110）、S=設定初期化 PASS 19行。クラス単位の located 集中度が低く「各数十行」は単一パイロットでは届かない見込み（報告書で明記）。
- 10:33 ISO SHA-1 一致確認（5d28463d...）。VM で get_vs2005.py 展開（1809 files / 169MB）
- 10:36 PC 転送+SHA-256 検証一致。cl.exe 14.00.50727.762 起動確認 → 任務1: ツールチェーンは PC に無かったが正規手順で取得・配置完了
- 10:36-10:39 正典3ユニット ビルド成功（f3blk_00580000: 1,121,028B / f3blk_00ca0000: 3,208,644B / f3blk_00500000: 946,922B）
  - f3blk_00500000 は CP932 でコメント内 UTF-8（— / ✓）が化けて構文エラー → BOM 付きコピーを mirror ツリー（include はジャンクション）で回避。量産時の必須知見
- 10:40 FUN_00581a30 / FUN_00582720 のコンパイル結果が原典 exe とリロケーション除きバイト一致を独立確認 → 実コンパイラ前提は実証済み
- 10:48 canon ドライバ両方リンク成功（driver_f.exe / driver_q.exe）
- 10:52 両ドライバ全ケース実行完了（F=225, Q=53, 例外なし）。Q1 の印刷イベント+書式文字列解決、Q3 の FILD 精度プローブ（16777217 が PC24 でも正確）を確認
- 10:58 Rust ハーネス（PC 上 cargo release ビルド）実行完了。differ 初回比較:
  - 00581a30 (PASS): 102/102 完全一致
  - 00582720 (PASS): ゲーム実 CW(007f) では全一致。PC53/PC80 でのみ 18 件の 1〜数 ulp 差（x87 過剰精度の実測）
  - Q 4行 (MISMATCH): 数値・イベント構造は全ケース一致、差は印刷文字列の表現のみ（正典書式文字列 vs 移植キー）
  - bool 戻り値の EAX 上位バイトは正典側の残渣 → AL のみ比較に修正済み
  - 実測: 正典 1ケース中央値 ~1.5ms（スナップショット律速）、呼出自体 ~0.5-1.2µs
- 11:15 S バッチ正典側実行: driver_sca / driver_sf4 は exit 0（CRT 起動時の初期化子群を init-mgr セル＋無武装スタブガードで通過）。driver_sce は起動時初期化子内で 0xC0000005、main 未到達（ce ユニットは引数バイト復号不能スタブ 71 件、ca/f4 は 0 件）。ce 1 行は正典未実行として記録
  - SCA1 実測イベント列: FUN_00403080（ensure）→ harness_vtbl_1（Register、引数=設定セル）→ _atexit（EVAUX でクリーンアップ関数名 FUN_00d8c750 まで復号）。OBJ 読戻し vtbl=00db3a94 / value=44000000 / name=fCombatSearchCheckInvestigateMaxDistance
  - SF41 実測: FUN_00430ff0（thiscall、a0=名前セル、a1=値ビット 40400000 を値渡し）＋ EVSTR で名前解決 ＋ _atexit → FUN_00d963c0
- 11:2x S バッチ移植側実行（rharness、ports_s.rs に verbatim クロージャ＋観測用アダプタ）＋ differ_s 比較:
  - ca 9 行: 名前・値・イベント形状・クリーンアップ関数名は全行一致。**vtbl が全行不一致**（正典 0x00db3a94 vs 移植定数 0x00db8684）→ 全行 DIFF（vtbl 次元）
  - f4 9 行: 名前・値は全行一致。正典=初期化ごと atexit 登録 vs 移植=一括クリーンアップ → 全行 DIFF（cleanup 形状次元、移植ファイル頭書きにも明記のモデル差）
  - ce 1 行: 移植側実行済み、名前・値は exe 抽出値と一致
  - 実測時間: 正典ケース中央値 1.89 ms、移植ケース中央値 1.4〜3.1 µs、呼出は正典 1.6〜2.3 µs / 移植 0.1〜0.4 µs
- 完了: HARNESS-PILOT-REPORT.md を作成。実行 25 行（F/Q 6 行 278 ケース＋S 19 行）、偽合格ゼロ。公式台帳は不変更

## 量産化レーン（分類 E 前段）2026-12-10 開始
- 前提確認済み: HARNESS-PILOT-REPORT.md、裁定4件（11:25、STEP2-STATUS.md 末尾）。located_joined.json は 275 行（PASS 124 / MISMATCH 150 / PASS(per-brief) 1、90 ユニット）。
- 計画: (1) ドライバ量産化（書込み監視スナップショット、.data/.bss 範囲、復号不能スタブの宣言解決、ce 型の二分探索）(2) located 全行実行 (3) S 同族全行スイープ (4) コスト実測と外挿。
- 子レーン並行: S 同族台帳センサス、LoadBinary クラス解析（どちらも VM テキスト解析）。

## 量産化レーン進捗（2026-12-10）
- 子レーン A（S 同族センサス）完了: 厳密同族 1,727 行（ca 1,305＝全行 f3blk_00ca0000_o2.cpp、f4 422＝全行 f004_0.cpp。他ユニットへの広がりなし）。うち未実行で台帳「合格」のままの行が 1,709 行（ca 1,296＋f4 413）＝同型の差が広がっていれば取り消し候補。グレー 1,477 行（合格 335）も別枠で全件リスト化（s_family_census.tsv/.md）。試作18行は台帳側で既に「中身が違う」へ変更済み（11:25 裁定の取り消し）。
- 任務1(b) 復号カスケード完成（prod/demangle2.py＋srcdecl.py＋undname_resolve.py）: 試作スタブ全 8,349 関数のうち 8,348 件を解決（99.99%）。内訳 demangle2（型逆参照なし）8,244／undname 95／正典宣言 9。方法間の不一致ゼロ。試作デコーダの ctor バグ（引数あり ctor を 0 と誤判定、56 件）も実測で確認・修正。未解決 1 件（?FUN_00ba2e10@Vec@w58e510、by-value Iter の sizeof が単位間で不一致）のみ '?' として残し、実際に呼ばれた場合は実行側で検出する。
- 子レーン B（LoadBinary 解析）は実行中。
- 任務1(a)(c) driver2 完成・回帰合格（prod/driver2.cpp）: スタブ BSS を絶対シンボル（COFF section -1 = IMAGE_SYM_ABSOLUTE。-2 は DEBUG でリンク解決されないことを実測）で固定 VA 0x20000000 の MEM_WRITE_WATCH 領域へ移し、カスタム入口で CRT 起動前に commit。ダーティページ方式の fill 復元＋差分に切替え、イメージ .data も追跡対象化（MAP の非正典シンボルを含むページは除外）。試作4バッチ（F/Q/SCA/SF4）全ケースで意味トレースが試作と完全一致（アドレス正規化後）。新規に観測された .data 書込みは CRT の遅延初期化ワード（初回のみ・MAP 除外ページ内）で正典状態ではない。速度はケース内実測で 2.2〜3.7 倍（Q 1.78→0.81 ms/件、SCA 3.62→0.97 ms/件）。OS  quirk: WoW64 の GetWriteWatch は戻り値 FALSE・GLE=0 でも count/アドレスを正しく返す（wwtest.cpp で実測）ため戻り値は使わない。
- 任務1(b) mkstubs2 完成（prod/mkstubs2.py）: 提供ライブラリ＝SDK+VC 全 lib（CRT 含む）、_atexit のみ強制スタブ、という試作レシピを再現確認（sca/sf4 は名前集合完全一致）。__imp_ セルは .data に配置しリンカがスタブアドレスで初期化。
- 任務1(b) ce 型の隔離に成功: 障害はユニット唯一のモジュール初期化子 ??__EDAT_01076a8c（SettingsCE86E0 グローバルの動的初期化）の _initterm 経由実行に局在（prod/supervise.cpp の DebugAPI 監視で呼び出し経路 __cinit→??__E と障害 EIP=スタブ文字列セル先頭を実測。FUN_0043b7f0 登録×5＋_atexit の後に発生）。 .CRT$XCU のリロケーション型を ABSOLUTE(0) に書き換えて初期化子を無効化するとドライバは完走し、行サンクをケースとして直接呼ぶ方式（SEH 保護下）で ce 行 0x00ce6ed0 の実行・照合が可能になった（canon: FUN_0043b7f0 に name=iConsoleVisibleLines:Menu, value=0x0f ＋ atexit、移植側イベントモデルと一致）。なお生バイトをゼロにしてもリンカがリロケーションで上書きするため無効化にはリロケーション型の書換えが必要（実測）。ルートコーズの最終特定（_initterm 経由でのみ落ちる理由）は未完として記録。
- 任務3 S スイープ完了: ca 1,305 行中 1,298 行が「不一致」（失敗次元は vtbl のみ: 正典 0x00db3a94 vs 移植 0x00db8684、全行均一。identity/shape/cleanup は全行一致）、7 行は identity/vtbl 未観測で未実行。f4 422 行は全行「不一致」（失敗次元は cleanup 形状のみ: 正典=初期化ごと atexit、移植=一括登録。identity は全行一致、うち6行は当初 artifact 由来の誤判定を exe の BSS 尾部ゼロフィル修正で解消）。台帳 PASS 行への含意: ca/f4 の PASS 1,709 行中 1,702 行が実測不一致、7 行未観測（sweep_verdicts_ca.tsv / sweep_verdicts_f4.tsv）。
- 任務2 located 275 行: 実行判定 25 行（一致2／不一致22／実行済みだが未確定1）、未実行 250 行は全行理由つき（located_verdicts.tsv）。偽合格ゼロ再確認: gt=PASS で実行した行は確認2・反証18、gt=MISMATCH で実行した行は確認4・反転0。
- 任務1(d): 「46 行」の内実は真の LoadBinary 21 行（子レーン解析 loadbinary_analysis.md）。順次フィクスチャ可能 11 行分のバイト列フィクスチャを生成済み（fixtures/、prod/stream_fixture.py）。正典側の偽ストリーム差し込みドライバは次段。
- 量産化一式は prod/ に集約（driver2.cpp, mkstubs2.py, coffkit2.py, demangle2.py, srcdecl.py, undname_resolve.py, gensweep.py, sweep_judge.py, port_tables.py, exe_data.py, xcu.py, supervise.cpp, stream_fixture.py, located_classify.py）。成果物は PRODUCTION-REPORT.md。

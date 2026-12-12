# S2-UNLOCK-DELDTOR 状態

開始: 2026-12-06 13:17 JST / VM のみ / クローン: vm-drafts/deldtor-unlock (branch unlock-deldtor-draft)

## 調査済み（証拠）
- 保留34行 = SPEC (step2-scratch-mech-deldtor-draft/SPEC.md) の Held 表と一致。理由A（中核自体が未実装作業行）= 5行: 00427b40 / 0056b760 / 005ffdd0 / 00b220e0 / 00bfa6d0。理由B = 29行（うち 00b2c310 は B+C）。
- A中核の台帳トレース取得済み（audit/chunks/ledger-*.tsv）＋ f3_decomp 本体確認済み:
  - 004256f0 (LoadedFile系): ガード表字2種＋条件付きログ＋全域インターフェース slot14＋メモリ解放＋unk0C slot0(1)
  - 0056b480 (HavokFileStreambufWriter中核): 基底クリーンアップガード（表字 0xde71c4→0xdcc494）＋ target&&owns のとき destroy(target,1)
  - 005ffac0 (PathingLOSGridMap): 本体はマップ全走査 teardown 呼出のみ。teardown 本体も decomp で確認（ロック→各要素 teardown+解放→マップクリア→ロック解放）
  - 00b215a0 (シャドウシーン光源クラス dtor): decomp shadowscenelight.cpp に本体あり（要素列は台帳トレースと一致）
  - 00bfa080 (文字列所有者): data 非nullで解放→data=0, capacity=0, length=0
- 所有者未同定2行の再同定試行（identify.py、exe md5 は SPEC と同一系統の p12-3-scratch/Fallout3.exe）:
  - 00b220e0: 静的ヒットは .rdata 0xe9e7b0 の1件のみ。前方120ワード走査で COL なし。直前ワードは 0x47ae147b / 0xbf847ae1（ポインタでないハッシュ状）。中核 00b215a0 の静的ヒットは 0件。
  - 00b2c310: 静的ヒットは .rdata 0xe9ef88 の1件のみ。COL なし（直前ワード 0）。中核 00b2c2b0 の静的ヒット 0件。
  - → 両行とも RTTI 根拠の同定は不成立。証拠つきで保留継続（下記）。

## 方針
- A 4行（所有者同定済み）: 中核本体を要素単位で実装＋シェル完全実装。
- 00b220e0: 中核本体（00b215a0）は同定済みのため要素単位で実装。シェルは所有者未同定のため保留。
- B 28行: シェル機械部（中核呼出→flag検査→解放）は全行分を下書き。中核は台帳で現代化層分類・移植モデルなしのため、名前つきシーム（関数ポインタ引数）として明示する部分実装。Havok 系中核（0056b700/0056c1e0/00962850/009814b0）は所有者方針で Havok 自体が現代化層＝中核本体は適合させずシームのみ（裁定）。
- 00b2c310: 所有者未同定のためシェルも保留。

## 進捗
- [x] 調査・同定試行
- [x] 中核実装 (deldtor_unlock_cores.rs, 289行): 5中核すべて要素単位で実装（00b215a0 含む）
- [x] シェル実装 (deldtor_unlock_shells.rs, 226行): 完全シェル4件＋シームつき部分シェル28件の台帳と実行部3種
- [x] テスト作成 (deldtor_unlock_tests.rs, 392行, 10テスト)
- [x] テスト実行: rustup 1.99.1 直接PATH + flock + CARGO_BUILD_JOBS=2 + scratch内プライベート target で `cargo test -p fo3_gamebryo_core deldtor` → **10 passed / 0 failed**（1013件はフィルタ外）。target dir は削除済み。
- [x] ローカルコミット: fff0242（branch unlock-deldtor-draft、ベース da77641）

## 最終結果（34行）
- 完全実装（中核＋シェル）4行: 00427b40 (CRT 0x14) / 0056b760 (SIZED cat 0x1a) / 005ffdd0 (CRT 0x54) / 00bfa6d0 (CRT 0x20)
- 中核のみ実装・シェル保留 1行: 00b220e0（中核 00b215a0 は同定済みで実装。所有者は RTTI 同定不成立のためシェル保留）
- 部分（シェル機械部＋中核は名前つきシーム）28行: B行のうち 00b2c310 を除く全行。台帳 SEAM_SHELLS に解放方式・サイズ/カテゴリ即値を全件記録。うち Havok 中核4行（0056b700/0056c1e0/00962850/009814b0）は現代化層裁定として中核本体を適合させていない。
- 保留 1行: 00b2c310（所有者未同定 B+C、中核の静的ヒットも0件）

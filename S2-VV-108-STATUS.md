# S2-VV-108 状態（VV-101 修正: f3blk_004a0000_o2.cpp 不一致6行＋保留1行再トリアージ）

## 正典自己確認（仕様 RA-112 を鵜呑みにせず本文で機械確認済み）
- 正典抽出: `~/workspace/openfallout3/vv-108/canon/*.cpp`、検証スクリプト `vv-108/verify.py`。
- チャンク case 定数（機械抽出）: 004a7330 と 004ba1f0 の case 集合は同一で {EDID 0x44494445, OBND 0x444e424f, MODL系 0x4c444f4d/0x44444f4d/0x44534f4d/0x54444f4d, SDOD 0x53444f4d} のみ。FULL(0x4c4c5546)/SCRI(0x49524353)/DEST(0x54534544,0x44545344) は無い。
- 004ada80 の case 集合には FULL/SCRI/DEST/MANM(0x4d414e4d) はあるが SNAM(0x4d414e53) は無い（SNAM→field74 は 004a7710 の要素）。
- 004af7a0/004afbb0: GLVL case は 0x474c564c で実装定数と一致。本文は呼出ごとに次 id を読む（消費順）。
- 004abfa0: 関数全体の括弧対応を機械確認。本文ランプダウン行: `current = seam_fn(end, current - Abs(peak-end) * (delta / ramp_down))`、引数は全て float 宣言。
- 004b1580: 括弧対応を機械確認。.rdata 定数は本文インライン定義（double 格納、全12値）。lower-clamp 定数は本文では extern のみだが units.json の `__real@bff0000000000000`（= -1.0）で値を確認。未知は実行時グローバル2件（float 格納）のみ → seam 供給。**その2件の値の一致は未証明**（seam 供給側の責務）。
- 004b1580 第1分岐内の乱数による target 代入経路は、外側条件 `!(flags & 0x48)` の再判定のため到達不能（正典本文で確認）。到達可能な要素のみ実装し、コードコメントに記録。

## 行単位の結果（全行 完了）
- 004abfa0（m8.rs fade_envelope）: 完了。ランプダウンで arg2 = current - (peak-end).abs() * (delta/ramp_down) を f32・正典順に計算し、seam を関数形 `seam_fn(end, arg2)`（`&dyn Fn(f32,f32)->f32`）で適用。定数 seam は廃止。m8.rs:78 コメントの逆コンパイル由来識別子文字列も除去（grep で残存なし確認）。
- 004a7330 / 004ba1f0（m5.rs load_chunks）: 完了。FULL/SCRI/DEST の各アームに Collection/CollectionPrefixed を除外するガードを追加し、両種別ではログも副作用も無しに無視（他種別では正典通り維持＝共有実装のためアーム自体は存続）。
- 004ada80（m5.rs load_chunks）: 完了。FormBase の SNAM(0x4d414e53) アームを削除。FormWithSound/Activator のアームは維持。
- 004af7a0 / 004afbb0（m5.rs load_leveled_list）: 完了。GLVL の id を `ids.first()` から反復子による消費順読み取りへ変更。
- 004b1580（m5.rs update_phase_or_target、新規）: 再トリアージ実装完了。正典インライン定数（double 精度で計算し f32 へキャスト、正典の型昇格順）を使用し、実行時グローバル2件は PhaseSeams の seam 供給（**値の一致は未証明**とコメント・implemented.tsv に明記）。implemented.tsv の行を hold → implemented に更新。

## テスト（実ログ裏付け）
- 実行: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR（vv-108/target、終了後削除）、cargo test --offline。ログ `~/workspace/openfallout3/vv-108/test.log` を実読: **158 passed / 0 failed**（従前154 + 新規4）。
- 判別テスト（正典形で固定）: collection_ignores_form_only_chunks（SCRI が script_id を変えない）、form_base_ignores_snam、leveled_glvl_consumes_ids_in_order（GLVL 2回で消費順の最終値66）、phase_update_b1580、fade の arg2 検証（seam_arg2 で -7 / 13、max seam で 3）。
- 旧形フォールバック確認: m5 の旧形を復元した複製（vv-108/oldform、検証後削除）で上記3テストが実際に FAILED することを `vv-108/oldform-test.log` で確認。fade は旧形が定数 seam でシグネチャ自体が関数形と非互換（arg2 検証は定数返却では -7/13 にならず不合格）。
- 初回実行で phase テストの期待値ミス（オブジェクト存在時はデフォルト位相ではなく実フィールドを読む）が1件失敗 → テスト側を正典に合わせて修正し再実行で全通過。実装側の不具合ではなかった。
- FULLTEST は実行していない（オーナー停止指示）。コミットなし（対象クレートは git 外）。PC 側ツリー・凍結ペイロードには不接触。

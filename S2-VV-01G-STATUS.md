# S2-VV-01G-STATUS — マイクロフィニッシャーレーン VV-01G

- 対象正典ファイル: src/f3staging/f3blk_005c0000_o2_2.cpp（台帳 ledger-G013）
- 対象行: 005c6320 expand_neighbors の残り1要素 HOLD-EXPAND-CROSS-THRESHOLD-B の解消のみ。
- 作業クローン: ~/workspace/openfallout3/vm-drafts/vv-01f（branch vv-01f、開始時 HEAD 5cc86f0、clean）。push はしない（ローカルコミットのみ）。
- スクラッチ: ~/workspace/openfallout3/step2-scratch-vv-01g/

## 開始記録（2026-12-07）
- オーナー事前承認: プロジェクト自身の出力（git／ビルド／テスト）に対するフラグでは止まらない立場規則に加え、オーナーは 2026-12-07 14:57 JST に本プロジェクトのクローン内での git 操作・編集・ビルド・テストを明示承認済み。本レーンはその承認を引用して作業する。

## 確定値の証拠（本レーンが自ら再検証済み）
- ~/workspace/openfallout3/f3_decomp/build/units.json:
  - 101358行: `"__real@bfb99999a0000000": "0x00e00da8"`
  - 101971行: `"?g_thresholdB@f3m_005c6320@@3NB": "0x00e00da8"`
  - 同一アドレス 0x00e00da8 に「第2交差閾値グローバル」と「倍精度定数の MSVC エンコーディング」の両名が載る。
- ビットパターン復号（python3/struct で実測）: 0xBFB99999A0000000 → -0.10000000149011612。10進リテラル -0.10000000149011612 の to_bits は 0xBFB99999A0000000 と一致し、単精度 -0.1 の倍精度昇格とも一致する。
- 結論: 第2交差閾値 = -0.10000000149011612（ビットパターン 0xBFB99999A0000000）。

## 変更（実施中）
- b022_search_c.rs: 勾配係数と同じ流儀で固定定数 CROSS_THRESHOLD_B: f64 = -0.10000000149011612 を追加。ExpandHooks::cross_threshold_b フィールドを削除。モジュール冒頭の保留記述を解消済みの記述に更新。
- b022_search_d.rs: 比較2箇所（endpoint==0 のとき cross2、そうでないとき cross1 を閾値と比較する正典の構造・順序は不変）で hooks.cross_threshold_b を CROSS_THRESHOLD_B に置換。テスト側のフック構築から当該フィールドを除去し、CROSS_THRESHOLD_B.to_bits() == 0xBFB99999A0000000 を assert するテストを追加。

## ✅ VV-01G 完了記録（2026-12-07）
- コミット: ff95333（clone vm-drafts/vv-01f、branch vv-01f、ベース 5cc86f0 の上、ローカルのみ・push なし、作業ツリー clean）
- テスト実測: cargo test -p fo3_navigation（flock -w 1800 / CARGO_BUILD_JOBS=2 / private target target_priv_vv、実行後削除）→ **15 passed / 0 failed**（ベースライン 14/0 ＋ 新規ビットパターンテスト cross_threshold_b_bit_pattern が緑）
- 逆コンパイル識別子スキャン（FUN_／DAT_／Cls_／GlobalObjectO2）: 触れた2ファイルで 0 件。cross_threshold_b の残存は新規テスト関数名のみ（フックフィールド・呼び出し側は全て除去済み。他の ExpandHooks 利用箇所はクレート内に存在しないことを grep で確認）。
- 要素確認: 005c6320 の第2交差閾値要素は、正典側（外部倍精度グローバルを比較箇所で読む）と移植側（固定定数 CROSS_THRESHOLD_B を同じ比較・同じ順序で読む）が値・構造・順序すべて一致。これにより VV-01 の記録＋VV-01F2 の要素記録＋本レーンの要素記録（step2-scratch-vv-01g/element-records.md）で、本ファイル6行全ての要素がカバーされた。
- 結論: 正典ファイル src/f3staging/f3blk_005c0000_o2_2.cpp は **COMPLETE**（6/6行が合格レベル＋スコープテスト全緑）。保留 HOLD-EXPAND-CROSS-THRESHOLD-B は解消。
- 統合ツリー（vm-drafts/integrate）・PC 統合ツリー・監査台帳には触れていない（統合と flip はコーディネーター側）。

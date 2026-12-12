# S2-RA-133 状態 — VV-124 修正16行（f3blk_00660000_o2.cpp）の独立再照合

- レーン: RA-133（独立再照合専任。実装はしていない。台帳フリップはしていない）
- 正典: `f3_decomp/src/f3staging/f3blk_00660000_o2.cpp`（VA ごとの分割は `vv-120/canon/`、読み取り専用として使用）
- バイナリ: `work/p3/Fallout3.exe`（自分で LE デコード／逆アセンブルを実施）
- 判定: **PASS 16行 / MISMATCH 0行**（詳細は `ra-133/verdicts.tsv`）

## 判定内訳

| 分類 | VA | 結果 |
|---|---|---|
| 計算・値（6） | 006760c0 / 00668e80 / 006720c0 / 006739e0 / 0067f920 / 006655a0 | 全 PASS |
| 処理・呼出（5） | 00669d30 / 00676b70 / 00675470 / 00665160 / 0066d910 | 全 PASS |
| 条件・構造（5） | 00673520 / 00676430 / 00664000 / 0066cf90 / 0067cf50 | 全 PASS |

## 自分で実施したバイナリ裏付け

- 0xe070e0 のバイト列 `00 00 c0 40` = float 6.0、0xe070c4 = "_MaxMenuWidth"、0xe070b4 = "_MinMenuWidth" を PE セクション経由の LE デコードで確認 → 00668e80 の consts[2]（0xfaa トレイト値）と consts[6]（最大幅の名前 id）の分離は正しい。
- 0x6760c0 を objdump で確認: `[edi+8]` を読み test し、輸入ポインタ 0xd9b064（InterlockedDecrement）を ebp へロード、参照カウント `[esi+4]` へ lea → 006760c0 の DecRefCount は実在し、修正の順序（デクリメント→0 で削除→フィールドを 0）も一致。

## VV-124 の解釈留保（00675470）の検証結果

- **留保は正しい。** 正典 Sequence のフィールド宣言は `float unk30, unk34` で、比較式は `sequence->unk34 < sequence->unk30 && unk48 > 0`。sequence_state を (unk34, unk30) の順とする解釈は正典の出現順と一致する。修正は unk54 をコントローラ存在時に常時書き、コントローラ更新を RTTI（FUN_00424d50）通過の最初の1つだけにしており、正典と一致。

## スコープ外変更の確認

- `diff -rq` で vv-124 の3クレートと元下書き（vm-drafts）を比較: 差分があるのは対象10ソースファイル＋テストファイル（wv_b14_trace_expectations.rs）＋各ワークスペースの Cargo.toml（検証用最小ワークスペースの新設、FIXES.md の申告どおり）のみ。**差分範囲外のソース変更は無い。**
- 署名変更11件は、クレート内に内部呼出側を持たないリーフ関数への追加とテスト側の追随のみで、呼出側トレースへの影響は無い（grep で確認）。

## スコープテスト実測（自分で実行し実ログを読んだ結果）

VM 上で flock 直列化（`flock -w 1800 ~/workspace/.cargo-build.lock`、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、実行後 target 削除済み）。ワークスペース全体を実行し、実ログは `ra-133/logs/`。

| ワークスペース | ワークスペース全体 | うち対象パッケージ（VV-124 と同スコープ） |
|---|---|---|
| vv-124/b122 | 879 passed / 3 failed | fo3_ui: 467 passed / 0 failed（VV-124 の申告と一致） |
| vv-124/wv-b14 | 890 passed / 3 failed | fo3_ui: 478 passed / 0 failed（VV-124 の申告と一致） |
| vv-124/wv-d | 1597 passed / 0 failed | fo3_gamebryo_core: 1202 passed / 0 failed（VV-124 の申告と一致） |

- 対象パッケージ合計 **2,147 passed / 0 failed** で VV-124 の実測申告と完全一致。
- b122 / wv-b14 の各3件の失敗は同一の fo3_vfs `dump_dialog_menu` テスト（test_find_tai / test_read_tai_content / test_check_tai_entries）で、Windows のゲームデータパス `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data` の BSA を直接開くため VM ではファイルが無く失敗するもの。VV-124 の差分に fo3_vfs は含まれず、**今回の修正とは無関係な既存の環境依存失敗**。
- テスト結果は判定の根拠には使っていない（判定根拠は正典本文とバイナリ）。

## 備考

- PC には触れていない。鍵素材には触れていない。/tmp は使っていない（作業場所は `ra-133/`、テスト用 target は同所に作り削除済み）。

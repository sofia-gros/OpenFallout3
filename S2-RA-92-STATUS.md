# S2-RA-92 状態 (独立再照合: f3blk_007e0000_o2.cpp, VV-77 一致233行) — 完了
- 実施: 2026-12-07 22:42–22:5x JST / VM 内のみ (PC 未使用)
- 原典同一性: VM 解析コピー Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 (2コピー一致、v1.7.0.3)
- 方法: 正典本文 (f3_decomp/src/f3staging/f3blk_007e0000_o2.cpp / _2.cpp) と台帳 (ledger-G022 系 vv-77/ledger_rows.tsv) を RA-92 自身の抽出 (ra-92/extract_ra92.py) で取得し、233行全件を要素単位 (条件式原文・代入/計算順序・呼出順序・定数とその型・格納幅) で再トレース。精度は型宣言と格納幅の両方から全行確認。

## 判定集計 (全233行、詳細は ra-92/verdicts.tsv)
- PASS: 230
- MISMATCH: 2
  - 007fb080 (centred_7fb080): 正典 `* 0.5` は double リテラルで乗算は倍精度評価→float 格納。下書きは f32 乗算。2の冪乗算ゆえ数値結果は全入力でビット一致するが、演算の型がトレース要素であり、VV-77 自身が不一致67行に適用した型基準 (007e1510 等) と免除は整合しない。修正仕様: `((value() - b as f32 * a) as f64 * 0.5) as f32`
  - 007fb0d0 (centering_offset_7fb0d0): 正典 `/ 2.0` も double 除算。下書きは f32 除算。同基準で不一致。修正仕様: `((centre() - count as f32 * value) as f64 / 2.0) as f32`
- 保留: 1
  - 007ed3c0 (cparent make_command): flags|=6 が下書きの戻り値・ログに現れず rest.rs コメント記載のみ。不足証拠 = FUN_005a85f0(22) 実行直後の flags 初期値と cparent 側で flags|=6 を担う構築コードの有無。他要素 (useForm 切替・attach/delete 順・param・type19/scale-1.0/enabled) は一致。

## 特別検証
- 台帳「中身が違う」反転2行 (007ea260/007ea710): 反転は妥当と確認。007ea260 は aux34 を委譲継ぎ目 (FUN_007b7650) として表現し port の raw f32 書込差異を解消、書込順・form 順・2リスト count backpatch 一致。007ea710 は sub_load/resolve_bound 継ぎ目・insert(0) prepend+null skip・空 faction→None で port 4差異を全て解消、読込サイズ列 [4,4,1,4,4,1,4] 一致。
- 継ぎ目畳み込み: 定数返却が正典自身の定数/既定値である行 (007e1fe0 の RET true、007e9230 の RET false、007f9d00 の RET 0、007fa960 の FUN_00ec1570 リセット既定値モデル — 正典本体 f3blk_007e0000_o2.cpp:5591 で裏取り) は一致。正典が callee 結果を返す箇所で定数を返す行は無かった。
- 007e3f20: FUN_004c4bd0 は float&/float* の in-place clamp (正典署名を直接確認) であり下書きの clamp 代入は等価。
- 正典本文が o2 ファイル外の5行 (007ed3c0/007ee150/007ee7d0/007f2a20/007f3200) は台帳トレース＋他ファイル原文で裏取り (007ed3c0 のみ上記保留)。
- 007fb120: 正典原文 (同ファイル 6840行) を直接確認し一致。

## テスト結果 (RA-92 が自分の手で実行、ログは ra-92/test-*.log)
- step2-scratch-nextwave-b117: exit 0 — 20+10 件 pass、0 failed (test-b117.log)
- step2-scratch-reatk-b1-7e0000a: exit 0 — 39 pass、0 failed (test-reatk-a.log)
- step2-scratch-reatk-b1-7e0000b: exit 0 — 58 pass、0 failed (test-reatk-b.log)
- vm-drafts/cparent fo3_esm: exit 0 — 全バイナリ ok、0 failed (最大バイナリ 417 pass、test-cparent.log)
- step2-scratch-reatk-b1-7e0000 (base): **実行不可** — cargo build が exit 101。src/m10.rs:90 の E0308 ×2 (対象233行外の v007eaf40/v007e9750 領域のタプル型不一致) と、統合テスト trace_expectations*.rs の旧シグネチャ呼び出し (E0061 計15件) が原因の既存破損 (build-reatk.log / test-reatk.log / test-reatk-lib.log)。このクレートの下書き行はトレース判定のみで、テスト裏付けなし。
- 実行条件: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (ra-92/target-*、終了後削除済み)

## 成果物
- ra-92/verdicts.tsv (233行全件: PASS/MISMATCH/保留＋要素根拠・修正仕様・不足証拠)
- ra-92/packets.txt (正典×下書き対照、RA-92 抽出)、ra-92/canon_bodies.json / draft_bodies.json、テストログ一式

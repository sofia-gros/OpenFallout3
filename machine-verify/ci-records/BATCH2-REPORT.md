# BATCH2-REPORT — 原典記録 CI 量産・第2バッチ（生成済み・未判定の易クラス 681 行）

実施: 2026-12-11（VM + GitHub Actions のみ。オーナー PC は不使用）
判定: proofmass の differ（`differ_tl.py`、無改造）をバッチ別に実行。台帳への反映はしていない。

## 結論（実測）

母集団 681 行の判定結果:

| 区分 | 行数 |
|---|---|
| PASS | 207 |
| EXC-ONLY | 12 |
| DIFF | 106 |
| UNEXECUTED | 356 |
| 合計 | 681 |

- 判定まで到達したのは 415 行（casemeta に入った駆動可能行）。残り 266 行は method 行の fixture ゲートで記録生成前に除外（内訳は §5）。
- **2段化の効果**: 第1バッチの DIFF 9 件中 5 件は「実 stubmap 無しで生成したドライバに GB 読戻しが入らない」測定系制約だった。本バッチでは stage1 で実 stubmap を確定させてからドライバを再生成する2段化を入れ、**DIFF の次元に GB 系はゼロ**（§4）。2段化は目的を達成した。

## 1. 母集団と前処理（VM）

- 対象: proofjudge の `work/unjudged681.json`（681 VA）。gen8 再実行結果と突合し、重複 VA 3 件（00a72440 / 00a76960 / 00d53200）は def_unit を持つ行に一意化。
- 内訳: free 322 / method 356 / ctor 2 / dtor 1、165 def_units。
- 再生成（gen8 vmrun バンドル）: 681/681 成功、アダプタ全行成功。
- ケース生成: free は casegen で 322 行 / 3,262 ケース。method は calibration と同一意味論の fixture スクリーンで 359 行 → ok 111 / skip 248、build_m_tl のゲートを通ったのは **93 行 / 28 ユニット**（ゲートは弱めていない）。
- 駆動可能行（casemeta）: **415 行**（free 322 + method 93）をユニット単位で 6 バッチに分割（各 69–70 行 / 18–22 ユニット）。

## 2. バッチ構成と CI run

ワークフロー `canon-records/build-canon-records.yml` を workflow_dispatch 化し、入力 `batch` で対象を切り替える形に変更。stage ごとにパッケージを branch `ci/windows-build` へ Git Data API で push。

### Stage 1（実 stubmap 確定用）

| batch | run id | 結果 |
|---|---|---|
| b01 | 48714874139 → 再走 48717297416 | success（初回は commit-back 競合と .cmd 終了コード問題の切り分けのため再走） |
| b02 | 48716006163 | success |
| b03 | 48716022317 | success |
| b04 | 48716037387 | artifact 完備（Build ステップの見かけ failure は §6 の cmd 性質） |
| b05 | 48716053799 | Run 中に method ドライバ（f3blk_00aa0000）が無限ループ → 手動 cancel。gb_tables 等は artifact に残存し回収済み |
| b06 | 48716965178 | success（初回 48716069081 は空白入りユニットパスの引用不足で失敗 → 修正後） |

stage1 の gb_tables 統合: **389 エントリ解決 / 15 未解決**（415 行分）。

### 2段化（本バッチの中心作業）

1. stage1 の実 stubmap から gb_tables を確定（上記）。
2. free ドライバ: gendriver を実 gb_tables で再生成（302 行分。記号なし 17 行・undname なし 3 行はドライバ無し）。
3. method ドライバ: patch_gb で再パッチ（実テーブル入り 8 ユニット。残り 20 ユニットはグローバル不使用のためダミーが正）。
4. run.cmd の全ドライバ実行を watchdog（tools/run_guard.ps1、120 秒/ドライバ）経由に変更。

### Stage 2（本記録）

| batch | run id | 結果 |
|---|---|---|
| b01 | 48719398540 | success |
| b02 | 48719415188 | success |
| b03 | 48719433249 | success |
| b04 | 48719450479 | success |
| b05 | 48719466751 | success（00aa0000 method ドライバは watchdog が 120 秒で停止、REXIT=3） |
| b06 | 48719483720 | success |

記録は全て artifact から回収（commit-back は build-windows の writeback と競合して欠ける場合があるため artifact を正とした）。

## 3. 判定結果（バッチ別、駆動可能 415 行）

| batch | PASS | EXC-ONLY | DIFF | UNEXECUTED | 計 |
|---|---|---|---|---|---|
| b01 | 14 | 1 | 48 | 7 | 70 |
| b02 | 27 | 1 | 34 | 7 | 69 |
| b03 | 35 | 1 | 1 | 32 | 69 |
| b04 | 32 | 7 | 16 | 14 | 69 |
| b05 | 50 | 1 | 3 | 15 | 69 |
| b06 | 49 | 1 | 4 | 15 | 69 |
| 計 | **207** | **12** | **106** | **90** | **415** |

証跡: `ci-records/batch2/verify/b0*/verdicts_tl.jsonl`（行別 verdict・diff 次元・ケース詳細）、同 `results/`（原典記録と Rust 側結果の実物）。

## 4. DIFF 106 行の内訳（ケース単位の次元集計）

- EV-count 115 ケース: **全て canon > rust**（原典の方が呼び出しイベントが多い）。b01 の 47 行・b02 の 32 行と staging ブロック系ユニットに集中。生成 Rust 側で extern 呼び出しが落ちている系統的パターン。
- CANON-EXC 285 ケース（DIFF 行内）: 原典が例外を上げるケースで他次元も不一致。
- RET-eax 25 / WR-arena 19 / RET-f32 14 ケース。
- **GB 系の次元はゼロ** — 2段化で第1バッチの GB 読戻し欠落（DIFF 5 行分）は再現しなかった。

## 5. UNEXECUTED 356 行の内訳

### 記録生成前の除外 266 行（全て method 行の fixture ゲート）

- スクリーン除外 248 行の主な理由: screen genfail 系（非スカラ代入・switch・未モデル呼び出し等、スクリーン自身の保守的除外）、ポインタフィールド読み（fixture モデルの範囲外）。
- build_m_tl ゲート除外: 「no mangled symbol (dem)」48 行（prep データ側の欠落。calibration でも 7/116 に存在した既知の gap）を含む。
- ctor 2 / dtor 1 は method 側に含まれ駆動対象外。

### 判定対象内 UNEXECUTED 90 行

- canon-missing 75 行（958 ケース）: 原典記録が無い。主因は CI 側のドライバリンク失敗 — **method ドライバ 10/28 ユニットが LNK2019 でリンク不可**（fixture が要求するクラス ctor 記号を原典ユニットが export していない。例: f3blk_005a0000 の 22 行）。free ドライバも 3 ユニットでリンク失敗（007f9990 を含む）。b05 の f3blk_00aa0000 method 行は watchdog 停止のため記録なし。
- canon-reterr 5 行（149 ケース）: 原典ドライバが全ケース RETERR（SET 解決系）。
- rust-missing 5 行（43 ケース）: Rust 側の実行結果なし（b04 の 1 チャンクは実行時ハングでタイムアウト）。
- rust-reterr 5 行（13 ケース）。
- ハーネス compile 除外 6 行（00d82540 / 00d81a50 は E0499 多数、006c4eb0 / 00c67fa0 / 00c67fae / 00df2740）: 全て UNEXECUTED。生成コードの借用形状の欠陥で、assemble_tl の除外機構（calibration にも前例あり）を使用。

## 6. 付随して判明した基盤側の事実

- **cmd の ERRORLEVEL 性質**: `echo` は ERRORLEVEL を消さないため、生成 .cmd の終了コードは「最後のリンク」の成否で決まる。対策として全 .cmd を `exit /b 0` 終端に統一（バッチ1の「Build failure」も同因だった可能性が高い）。
- **artifact ダウンロードは可能**（バッチ1の「不可」結論は誤り）: リダイレクトを raise せず捕捉すれば署名付き URL が得られ、認証なしで取得できる。回収は全てこの経路。
- **run_guard の穴**: Start-Process が失敗（exe 不在）しても PowerShell の非終了エラーで REXIT=0 に化ける。リンク失敗ユニットの Run が「成功」に見えたのはこのため。判定は results ファイルの有無で行ったので結論には影響なし。
- **空白入りユニットパス**（`distant terrain system`）: units.cmd の mirror.py 引数を引用符で囲む必要があった。
- **Rust ハーネスのコンパイル壁**: staging ブロック系ユニットの生成関数は 1 関数 460–588 KB の近重複（同一ユニット内で 99.7% の行が共通）。全体を 1 crate にすると rustc が SIGKILL（VM 8 GB）。バッチ別 crate + opt-level 引下げ + codegen-units=16 で全 9 crate（b01 は 4 分割）のビルドを完了させた。
- **実行時ハング**: 原典側は f3blk_00aa0000 method ドライバ、Rust 側は b04 の一部ケースで無限ループ。いずれも watchdog / タイムアウトで隔離し、該当行は UNEXECUTED として記録。

## 7. 残件（次バッチ以降の候補）

- method ドライバの LNK2019（ctor 記号不在）10 ユニット分の記録生成 — ドライバ生成側の fixture 構築方法の拡張が必要。
- fixture ゲート除外 266 行（dem 記号 gap 48 行・スクリーン除外）— prep 側の被覆拡張が必要。
- EV-count（canon > rust）の系統差 — 生成器側の extern 呼び出し欠落として生成レーンへ渡すのが妥当。
- 台帳反映は本レーンでは行っていない（判定と証跡まで）。

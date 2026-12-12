# FULL-RERUN-REPORT — 全数再実行（17,396 行）最終集計

集計日: 2026-12-11。集計スクリプト: `rerun/aggregate_vmrun.py`（analyze_rerun.py の理由正規化を流用）、生集計: `rerun/aggregate_vmrun.json`、残件一覧: `vmrun/gen8/out/full/residue.tsv`（finalize_residue.py で再生成済み: generated=2861 / residue=14535 / total=17396）。

## 集計の入力（正本の明記）

- **入力は VM 側 results.jsonl**（`vmrun/gen8/out/full/results.jsonl`、17,396 行）。VM 側実行は PC 側と同一の凍結スナップショット（gen5 統合＋convert/brace/delete パッチ＋emit R1〜R3、2026-12-11 00:48 凍結）を使用し、VM ログ末尾 `TOTAL todo=17396 ok=2861 recorded=17396` で全行完走を確認した。
- 実行構成（VM）: ワーカー 2、行キャップ 45 秒、PYTHONUTF8=1。PC 側構成（ワーカー 10・同キャップ）とはワーカー数のみ異なる。
- **PC 側の部分結果（3,273 行）との合流は不要**: VM 側が同じ凍結スナップショットで全 17,396 行をカバーしているため、母集団としては VM 側が正本。PC 復旧後に行うのは VA 重複の突き合わせのみ（本書末尾の注記参照）。
- スナップショットの範囲外（含まれない）: typedb 接続、__sync モデル化、emit R4 以降の変更。本集計は「typedb 接続前」パイプラインの全数値である。
- 生成成功は合格ではない。合否の判定は実行一致ハーネスの仕事であり、本書は生成段までの到達度集計である。

## 総生成率

| | ok | 全行 | 生成率 |
|---|---|---|---|
| 旧パイプライン全数実行（記録値） | 1,318 | 17,396 | 7.58% |
| **今回（改良パイプライン、VM 正本）** | **2,861** | **17,396** | **16.45%** |

- 差分は +1,543 行（2.17 倍）。ただし行単位の増減内訳（増えた行・減った行＝回帰の分類）は、旧パイプラインの行単位結果ファイルが PC 側 `out/full-prev-20261210/` にのみ存在し PC 到達不能のため、**PC 復旧後に analyze_rerun.py で実施する**（本書では実施していない）。
- ok 行の内訳（kind 別）: method 1,786 / free 1,058 / dtor 14 / ctor 3。

## 失敗段階別の内訳

| stage | 行数 | 全体比 | 内容 |
|---|---|---|---|
| ok | 2,861 | 16.45% | 生成成功 |
| emit | 13,810 | 79.38% | 変換規則・モデル不足で emit 段失敗（残件のほぼ全て） |
| locate | 482 | 2.77% | 定義ユニットの特定に失敗（全件 "not located in # candidate units"） |
| convert | 121 | 0.70% | C++ 側の構文・型の未対応形 |
| verify | 118 | 0.68% | 全件 signature mismatch（宣言側と定義側の所有者名不一致＝対応付けの失敗） |
| timeout | 4 | 0.02% | 45 秒キャップ超過 3 件＋ワーカー死亡 1 件（詳細は後述） |

## クラス別内訳（triage 分類との結合、(va, unit) キー）

| クラス | 行数 | ok | 生成率 |
|---|---|---|---|
| 易 | 2,547 | 778 | 30.55% |
| 中 | 9,250 | 1,344 | 14.53% |
| 難 | 4,956 | 681 | 13.74% |
| 特殊（S） | 641 | 58 | 9.05% |
| 分類キー不一致 | 2 | 0 | —（timeout 行、注記参照） |

サブクラス別（生成率の低い順に要点）:

| サブクラス | 行数 | ok | 生成率 |
|---|---|---|---|
| H2_alloc（確保・解放） | 1,204 | 43 | 3.57% |
| S1_no_va | 246 | 0 | 0.00% |
| H6_indirect_ambig | 16 | 0 | 0.00% |
| M4_large | 10 | 0 | 0.00% |
| M0_unclassified_body | 5 | 0 | 0.00% |
| M2_ptr_param（ポインタ引数メソッド） | 5,837 | 621 | 10.64% |
| H4_ptr_manip | 737 | 86 | 11.67% |
| S2_no_body | 395 | 58 | 14.68% |
| H3_ctor_dtor | 483 | 81 | 16.77% |
| M1_method | 1,621 | 287 | 17.71% |
| H1_ptr_return | 2,516 | 471 | 18.72% |
| M3_fp | 653 | 140 | 21.44% |
| M5_virtual | 1,124 | 296 | 26.33% |
| E2_accessor | 1,209 | 369 | 30.52% |
| E1_free | 1,338 | 409 | 30.57% |

読み取り:
- 易クラスでも 30.5% 止まりで、易の失敗 1,769 行中 1,702 行が emit 段。易の律速はクラス固有の難しさではなく、呼出先・宣言の対応付け（下記 emit 理由の最大群）である。
- 難クラスは一律に低いわけではなく、H1（ポインタ返値）18.7% に対し H2（確保）3.6% と極端に低い。確保系はモデル自体が無いことが数字に出ている。
- 行数の最大群 M2（5,837 行）が 10.6% と低く、全体率を最も強く押し下げている。

## 残件の分類（失敗理由の正規化集計）

emit 段 13,810 行の理由群（ファミリー合算）:

| 理由群 | 行数 | 備考 |
|---|---|---|
| method declaration only | 4,909 | 宣言のみで定義側に届かない＝対応付け（宣言⇔定義）の失敗が最大群 |
| extern struct conflict（所有者名横断の合算） | 2,566 | 同名構造体の所有者衝突。Owner 297 / Entry 244 / Link 241 / Item 231 / Node 179 / Form 138 他 |
| unmodeled call（extern・自由関数でない） | 1,472 | 未モデルの呼出先 |
| unresolved struct（local 他） | 1,312 | 構造体レイアウト未解決 |
| call of non-function expression | 247 | |
| unmodeled variadic call | 205 | |
| method call on non-struct ptr | 174 | |
| EXC ValueError（'0x' の int 化） | 145 | パーサ側の不具合系 |
| struct construction（Setting 他） | 51+ | |
| その他（47 行以下×多数） | 残り | 全量は aggregate_vmrun.json 参照 |

- locate 482 行は全件「候補ユニット内に定義が見つからない」。
- convert 121 行: 型種別 DEPENDENT 40 / asm 文 26 / throw 式 21 / binop token 20 他。
- verify 118 行は全件 signature mismatch で、宣言エントリの所有者名と clang 側の所有者名が一致しない（対応付けの失敗として数える）。

総括: 残件 14,535 行のうち、対応付けに起因するもの（method declaration only 4,909＋verify 118＋locate 482＝5,509 行）が最大の塊であり、emit のモデル不足（unmodeled call・struct 系）が続く。これは主軸を対応付けへ移した 2026-12-11 の方向判断と整合する。

## timeout 行の扱い

timeout は 4 行のみ（45 秒キャップ）:

| VA | unit | 理由 |
|---|---|---|
| 00ac68e0 | src/gamebryo2.2/corelibs/niparticle/nipsysupdatetask.cpp | 45 秒キャップ超過 |
| 00ac68e0 | src/havok/physics/utilities/actions/mousespring/hkpmousespringaction.cpp | 45 秒キャップ超過 |
| 00ac68e0 | src/fallout/ai/combat/missileprojectile_o2_variant.cpp | 45 秒キャップ超過 |
| 00931eb0 | src/f3staging/f3blk_00920000_od.cpp | ワーカー死亡（crash/OOM 疑い） |

- この 4 行は **600 秒キャップでの再試行対象**として記録する。再試行の手順上の注意（STATUS.md 既記）: results.jsonl に stage="timeout" として記録済みのため、そのまま再実行しても再試行対象から外れている。再試行時は対象行を results.jsonl から除いてから `GEN8_ROW_CAP=600` で fast_full_gen.py を再実行すること。
- ワーカー死亡の 1 行（00931eb0）はキャップの問題ではないため、再試行時は単独で原因を確認する。

## VA 重複・キー整合の注記

- (va, unit) キーでは 17,396 行すべて一意（重複キー 0 件）。母集団キーは (va, unit) であり、VA 単独では 45 VA が複数ユニットに現れる（超過 290 行）。これらは別行として正しく数えられている。
- triage の classes.jsonl との結合で 2 行のキー不一致を確認: 行リスト側は VA 00ac68e0 を 3 ユニットで持ち（上記 timeout の 3 行）、triage 側は 1 ユニット分のみ。また triage 側の hkpbroadphaseborder.cpp の 2 行（VA '-' と 00e10760）は実行側の行リストに無い。クラス別集計の分母が triage 報告値（中 9,251／特殊 642）と 1〜2 行ずれるのはこのため。台帳側の欠陥リスト案件として記録に留める（本レーンでは修正しない）。
- PC 側部分結果との VA 重複突き合わせは PC 復旧後に行う（合流自体は不要、上記のとおり）。

## 成果物

- 本書: `gen8/rerun/FULL-RERUN-REPORT.md`
- 残件一覧: `gen8/rerun/vmrun/gen8/out/full/residue.tsv`（14,535 行＋ヘッダ）
- 生集計: `gen8/rerun/aggregate_vmrun.json`、集計スクリプト: `gen8/rerun/aggregate_vmrun.py`
- 入力: `gen8/rerun/vmrun/gen8/out/full/results.jsonl`（VM 正本）
- 公式台帳は変更していない。オーナーの PC には触っていない。

# S2-VV-120 状態 — f3blk_00660000_o2.cpp 未確定行の一次照合（分類のみ）

- レーン: VV-120（一次照合・分類専任。実装・フリップはしていない）
- 正典: `~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00660000_o2.cpp`（42,990 行、読み取り専用）
- 成果物: `~/workspace/openfallout3/vv-120/classification.tsv`（対象全 354 行: VA / 分類 / 根拠の要約 / 正典の根拠位置）
- テスト: **未実測**（分類レーンのためテストは実行していない。cargo check 等の既存記録は一致の証拠として使っていない）

## 対象行の確定方法

- 台帳チャンク `~/workspace/openfallout3/audit/chunks/ledger-*.tsv`（8 フィールド、第 5 フィールドが判定）を機械抽出した。
- 当該ファイルの行は `ledger-G016.tsv` のみに存在し、canon_file 値は `src/f3staging/f3blk_00660000_o2.cpp`（ベア名では 0 件になる点に注意）。
- 全行数は **380 行**: 関数がない未実装 354 / 合格 23 / 現代化層 3。
- **未確定対象 = 未実装 354 行**。旧ランドスケープの「242 行」は根拠として使っていない（242 は偶然にも WV-B14 の下書き済み件数と一致するだけだった）。
- 対象一覧は `vv-120/targets.tsv`、正典本文は VA ごとに `vv-120/canon/<va>.txt` へ分割し、行範囲を `vv-120/canon_ranges.json` に保持した。
- 判定は要素トレース（条件評価と順序、反復回数と順序、代入・計算・呼出の順序、副作用、定数、演算の型と丸め位置）で行った。if の範囲は正典本文の括弧対応で確認した。**台帳の平坦化トレースより正典本文を優先**した（00664660、0066a3a0、REATK-R5 の range 型などで本文がトレースと食い違い、本文が正しかった）。

## 下書き所在探索の範囲と結果（分類に先立ち横断実施）

VV-117 の前例（専用下書き系の見落としで全面訂正）を受け、分類前に横断探索を行った。

- 探索範囲: `vm-drafts/` 配下の全クローン（約 488）に対する VA 文字列の横断 grep（`rg -F -f vas.txt -l -g '*.rs'`）、加えて各系の filemap・drafted 一覧・状態ファイル。
- 結果の突合（合計が対象 354 と正確に一致する）:

| 下書き系 | 件数 | 所在 |
|---|---|---|
| NEXTWAVE-B122 | 84 | `vm-drafts/b122/crates/fo3_ui/src/`（array_ops, delegation, filter_list, list_destroy, navigation, registration, reindex, scroll, select_scroll, selection, small_ops, sort_array, tile_state） |
| REATK-R5 | 15 | `vm-drafts/reatk-r5/crates/fo3_gamebryo_core/src/reatk_r5_blk0066.rs` / `reatk_r5_blk0066b.rs` |
| WV-B14 | 242 | `vm-drafts/wv-b14/crates/fo3_ui/src/wv_b14/m01..m16.rs`（対応は `step2-scratch-wv-b14/drafted.tsv`） |
| WV-D3 | 8 | `vm-drafts/wv-d/crates/fo3_gamebryo_core/src/wvd3_{q,cn,s,r,cg,ci,cl,cf}.rs`（巨大関数 8 件） |
| 下書きなし | 5 | 下記 |
| **合計** | **354** | |

- 下書きなし 5 行: 00668c30、00668760（WV-B14 の named hold = MSVC STL `std::string::replace` 内部実装として除外されたもの）、00667730、006711e0、00673c40（全クローン grep と各系の drafted 一覧・filemap のいずれにも存在しない）。
- B122 の自称「346 行中 implemented 84」は、その状態ファイルの主張として扱い、対象 354 との突合で検証した（B122 未収録の 8 行は WV-B14 が後から下書きしていた）。

## 分類集計

| 分類 | 件数 |
|---|---|
| 一致 | 239 |
| 不一致 | 110 |
| 保留 | 0 |
| 下書きなし | 5 |
| **合計** | **354** |

### 不一致の主なパターン（系別）

- **WV-B14 m12 の 36 行は全件不一致**: drafted.tsv の VA 対応自体が誤っており、正典の関数（QuantityMenu キー処理、RaceSexMenu の option 構築、回転・補間の数値計算など）と下書きの関数が別物。
- **REATK-R5 のスライダ同期 9 行**: 正典本文は「double で除算 → float 化 → それから float 乗算」の順だが、下書きの `scaled()` / `clamp_convert` は乗算まで f64 で行う（丸め位置の相違）。有効時の変換式は一致。
- **引数の脱落**: callback（0066a700、006698e0）、text（0066c6d0、00671b10）、value/item（WV-B14 m04 の 6 行ほか）、index/trait/duration（0067a5f0）など、下書きの署名に正典の引数が無く seam へ渡せないもの。
- **条件の欠落・無条件化**: fade の alpha 条件（0067af30、0067dff0、0067e0f0、0067ed50）、mark_byte の条件（006794c0）、mode 0x1c のゲート（00666e00）、非 modern 時のカーソル計算（00663b00）など。
- **型・精度**: f32 除算 vs 正典の double 除算（00660980、0067cb60）、f32 乗算 vs double 昇格（00674820、006673f0 の分計算）、f32 scale vs double 定数 DAT_00dc2d10（0066e7b0）、f32 の powi/sqrt/atan2 vs C の double 版（00660030）、float 値を i32 へ切り捨てるイベント（00672d90、0067fd70）。
- **順序・構造**: クリア順の逆転（00664ea0）、グローバルの再読欠落（0067c5a0）、フォールバック経路での余分な配置呼出（00662870）、子取得の呼出回数と型判定の対応（00674eb0）。
- 保留は 0 件: 正典クラッシュ回避だけが差異の行は無かった（null ガード等の回避を含む行は、いずれも他の実差異を併せ持っていたため不一致とした）。

## 命名監査

- 本ファイルの対象行に実際に使われた下書きファイル全て（B122 の 13 モジュール、WV-B14 の m01–m16、REATK-R5 の 2 ファイル、WV-D3 の 8 ファイル）を対象に `FUN_` / `DAT_` / `Cls_` / `GlobalObjectO2` を grep した: **残存 0 件**。
- 参考（本ファイルの対象外）: B122 の他モジュール（hacking.rs、barter.rs、lockpick.rs、conv.rs、settings.rs、gamepad.rs、lib.rs）には逆コンパイラ識別子が残存する。本レーンの対象行では未使用のため分類には影響しない。

## 備考

- 分類の作業記録は `vv-120/verdicts.py`（VA ごとの分類・下書き所在・根拠）。
- 本レーンは PC に触れていない。鍵素材には触れていない。/tmp は使っていない（作業物は全て `vv-120/` 配下）。

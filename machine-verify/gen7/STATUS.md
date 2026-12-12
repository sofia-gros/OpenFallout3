# gen7-prod レーン STATUS（Cpp2Rust unsafe 実運用化の実測）

開始: 2026-12-10。方針（マネージャー訂正）: 本命への切り替えは「決定」ではなく、シム全面適用＋正典前処理の状態での実測が出るまで保留。本レーンの最初の納品物は (1) その状態での全数変換率の実測（段階内訳つき、自前生成器の物差しと比較可能な形）、(2) 実行比較の標本拡大。

## 環境（復旧済み）

- clang 23.1.8 は rootfs リフレッシュで消失していたため、/var/cache/apt/archives の .deb から /home/hatch/opt/llvm23 へ展開し直した（/home 配下なので再リフレッシュでも消えない）。`prod/env.sh` を source すれば LD_LIBRARY_PATH 等が揃う。
- cpp2rust バイナリ（gen7/work/cpp2rust/build/）は不足ライブラリ 0 で動作。A' パイプライン（canon/src/f3twins/f025_0.cpp）で変換が通ることを確認済み。
- rustup toolchain 1.100.0 / nightly-2026-11-11 は /home に残存。

## 計画

1. 正典前処理: canon → canon2（機械的前処理専用コピー）、stubs2 → stubs3。失敗クラス（FUN_ 二重宣言の型衝突、名前空間内 operator new/delete、WinAPI 宣言衝突、__m128/_mm_ 衝突、ヘッダ不足、DAT_ リンケージ、fabsf 再定義、__asm ブロック等）をクラスごとに解消し、解析率を実測で上げる。
2. グローバルシム生成器: 全ユニット出力から定義（グローバル／関数／型）を収穫し、他ユニット参照の dangling をシムで埋める。rustc エラーを駆動源にする反復適用。
3. A' 標本 36 ユニットで検証（24.6% → シム適用後の率を実測）。
4. 全数 17,396 行（gen8 の residue.tsv 母集団）で変換＋コンパイル検査＋行帰属。段階内訳は自前生成器と同じ locate/convert/emit/verify/ok で出す。
5. 実行比較（B）の標本拡大: ケースのあるユニットで変換＋シム済み出力をハーネス判定。
6. CPP2RUST-PROD-REPORT.md に集計。

## 進捗

- 2026-12-10 開始。環境復旧と A' パイプラインの動作確認まで完了。
- 正典前処理（prod/preprocess.py）: 静的規則 R1（同一 inline 定義の重複除去）/ R2（_mm_ 等イントリン宣言除去）/ R3（名前空間内 operator new/delete の除去・巻き上げ）/ R5（typedef の throw() 除去）/ R6（DAT_ 無サイズ配列定義の extern 化）を全 1,712 ユニットへ適用済み（245 ファイル変更、3,150 アクション。R2 が 2,959 件で最多）。extern "C" ブロック内の宣言を C リンケージとして同一視する修正が fabsf/sqrtf 再定義クラスの根治になった。
- スタブ追加（stubs3）: d3d9.h（最小）、<algorithm>（最小）、windows.h へ MSVC CRT 宣言（_byteswap_*、_splitpath_s 等）を追加。
- R4（clang 駆動の競合解消、prod/fix_file.py）: 競合名ごとに候補（定義優先／先勝ち／各候補保持）を clang エラー数で採点。受け入れ基準は「対象名の競合エラー数が減ること」。全ユニットへの適用（fix_all.py）を実行中。
- シム生成器（prod/shim.py + harvest.py）: 実装完了し検証済み。
  - 収穫: 全出力から自由関数／メソッド（型ごと）／型定義（struct/enum/trait/alias）／静的変数を索引化（サフィックス除去キー）。
  - 値の解決順: DAT_（単位内 C++ 宣言から型を翻訳し LazyCell 静的変数を生成）→ 定義ユニットの収穫関数（unreachable スタブ）→ 収穫静的変数 → 単位内 C++ 宣言からのスタブ（CRT は libc/Rust メソッドへ委譲、他は unreachable）→ CRT 数学関数の正準シグネチャ。
  - 型: 収穫した完全定義を優先（フィールド数最大）、無ければ不透明スタンドイン。E0404（trait 位置の構造体）は trait 定義へ差し替え。E0609（フィールド不足）はフィールドを持つ最富定義へ差し替え。
  - 修復: 継承を表す空の `impl Base for Derived`（Base が構造体として定義されている場合）を除去（E0404 の一因）。
  - 検証（旧 out2/bout の 46 ファイル索引）: f025 アクセサ単位は DAT_ 静的変数 23 個のシムで完全コンパイル（実測）。大規模単位 f3blk_007c0000_od は生エラー 161 → シム項目 103 個で E0425（dangling）が 0 に。残存は E0599（メソッド不足）/ E0609（フィールド不足）/ E0308（型不一致）で、いずれも索引の網羅性に依存するため全数索引で再測する。
  - 落とし穴を 2 件修正: rustc の JSON 診断は stderr に出る（stdout だけ読むと全て「エラーなし」になる）。ファイル名に '.' を含むと crate 名エラーで即死するため --crate-name を固定。
- 全数実行（prod/run_full.py）: convert（全ユニット変換）→ harvest（全数索引＋DAT_ 型表）→ shim（行を持つユニット＋定義ユニット）→ attrib（行帰属）の 4 フェーズ、再開可能。帰属の物差しは A' と同一（関数の範囲内に rustc エラーが無ければ ok）＋ファイル完全コンパイルの厳格値を併記。
- 母集団: gen2/out/coverage_remaining.jsonl の 17,396 行（実 VA 17,149 + 擬似行 247）。シンボルは dataset.tsv（14,116 行）＋ units.json ＋ VA 直接照合（FUN_<va>）で補完。
- 解析率（実測）: 静的規則＋R4 適用後の clang 解析は **1,611/1,712 = 94.1%**（gen7 記録の 81.6% から +12.5pt）。R4 は 46 ファイルで成功、49 ファイルは競合以外の理由（不完全型へのメンバアクセス等の意味エラー）で未解消。
- 事故と復旧（2026-12-10 19:35 前後）: VM のメモリ逼迫（他レーンの e2e 等と競合）で変換波の cpp2rust が無言で死に、失敗マーカー 1,543 件が量産された。マーカーは mtime キー方式のため、後段の convert がそれを「実測済み失敗」と誤認し、収穫が 169 ファイルだけで走った。対策: 全マーカーを破棄し、convert_job に「診断なし失敗＝クラッシュとして再試行し、CRASH マーカー（キャッシュ対象外）にする」硬化を入れて全変換をやり直し中。教訓: 失敗の記録は「エラーテキストがある場合だけ」を実測として扱う。
- 第2の事故（同日 20:05 前後）: VM リフレッシュ復旧の過渡期に libz3.so.4 が一時的に読めず、cpp2rust が起動直後に死んで再び大量の「失敗」が記録された。対策: libz3 を deb から /home/hatch/opt/z3 に展開し LD_LIBRARY_PATH に追加（rootfs リフレッシュ耐性）。ローダエラーもクラッシュ扱いに追加。
- 変換フェーズ完了（実測）: **1,131/1,712 ユニット変換成功（66.1%）**。失敗 581 の内訳: cpp2rust 中止（TU がコンパイルできない）442、CRASH マーカー（環境要因・未測定扱い、再試行対象）88、clang 診断 39、その他 12。なお clang 単体解析の 94.1% との差は、cpp2rust が libclang 経由で意味エラーにも中止するため。
- シム改善（2026-12-10 21:30 前後）: ①TRAIT_RE が `pub unsafe trait` にマッチせず trait メソッドが収穫から漏れていた欠陥を修正（IMemoryHeap::Allocate 等）。②trait 上のメソッドを、呼び出し側の構造体への固有 impl として貸し出すフォールバックを追加。③スタブヘッダ（windows.h/string.h 等 171 宣言）を宣言ソースに追加し、Interlocked* や _stricmp が解決可能に（_stricmp は strcasecmp へ委譲）。
- 全数実行完了（2026-12-11 00:27 JST、実測）: 段階内訳は **ok 898 / verify 34 / emit 1,428 / locate 8,034 / convert 7,002**（全 17,396 行）。ok 率 5.2%。ただし行の 78.8% は「ユニット自体が変換できない」側にあり、変換できたユニット内で関数が見つかった行に限れば ok は 898/2,360 = 38.1%。詳細と失敗クラス分析は CPP2RUST-PROD-REPORT.md。
- 実行比較 B 拡大（実測）: casemeta 287 行・113 ユニットのうち、ハーネスが組み上がって実行できたのは 3 ユニット（f025_0 の 20 ケース群ほか）。61 ユニットは変換出力なし、47 ユニットはハーネス側コンパイル失敗。判定（differ_calib.py、正典結果は gen/calib/results の全 113 ユニット分）: **PASS 27 行 / DIFF 0 行 / UNEXECUTED 250 行**＋differ 内蔵の除外指定 10 行（gen8 ハーネス側の事情で本評価とは無関係）。実行できた行は全て正典一致。
- 納品完了（2026-12-11）: CPP2RUST-PROD-REPORT.md（全数内訳・失敗クラス・B 結果・組み立て向け情報）を作成。本レーンの作業はここまで。ルート確定はマネージャー／オーナーの判断。

## 組み立てレーン向け: 成果物の置き場所と形式（2026-12-11 00:50 時点、全数実行は完了済み）

全て VM 上: `~/workspace/openfallout3/machine-verify/gen7/prod/full/`（PC 側コピーはまだ無い。必要ならこのディレクトリを丸ごとコピーすること）。

| パス | 内容 | 形式 |
|---|---|---|
| `full/rs/<unit>.unsafe.rs` | Cpp2Rust 生出力（変換成功 1,136/1,712 ユニット）。ファイル名はユニット相対パス（canon src/ 起点）の `/` を `_` に変えたもの + `.unsafe.rs` | Rust ソース（unsafe モデル） |
| `full/rs_shim/<unit>.unsafe.rs` | グローバルシム適用後の出力（シム検査対象 1,193 ユニットのうち出力が書けた 730 件）。単体コンパイル検査済みの状態はこちら | 同上＋末尾にシム項目 |
| `full/unit_results.jsonl` | ユニット単位のコンパイル可否: `unit` / `status`（ok=完全コンパイル / errors / no-rs=変換失敗 / exc / timeout）/ `error_codes` / `shim_items` | JSONL |
| `full/row_results.jsonl` | 行（17,396）ごとの対応索引: `va` / `unit` / `fn`（出力内の Rust 関数名）/ `rs`（出力ファイル名）/ `stage` / `strict_ok`（そのファイル全体がコンパイル成功なら true） | JSONL |
| `full/harvest.json` | 全出力からの定義索引: `fns`（自由関数）/ `methods`（型→メソッド）/ `types` / `statics`。キーはサフィックス（_<番号>）を除いた基本名 | JSON |
| `full/dat_global.json` | DAT_ グローバルの型表（53,141 件、単位内宣言から翻訳） | JSON |
| `full/summary.json` | 段階内訳の集計 | JSON |
| `full/bharness/` | 実行比較 B のハーネスと `results_rust.txt`、`b_report.json` | 混在 |

コンパイル方法（単体検査の再現）: `rustc --edition 2024 --crate-type lib --crate-name prod_unit <file> --extern libcc2rs=<gen7/work/cpp2rust/build/libcc2rs-target/release/liblibcc2rs.rlib> --extern libc=<.../build/libc/.../liblibc-*.rlib> -L dependency=gen7/work/rlibs`。環境は `prod/env.sh` を source すると揃う。

**取り込み時の注意（重要）**:
- シム項目は「コンパイルを通すための足場」であって実装ではない。他ユニット関数への参照は `unreachable!()` 本体のスタブ、DAT_ 等のグローバルはユニットごとに独立した零初期化 LazyCell で置いてある。**そのままリンクしても正しく動かない**。実体への差し替えには `harvest.json`（定義の所在）と `row_results.jsonl`（行→関数名→ファイル）の索引を使うこと。
- 変換は clang に i686-pc-windows-msvc を渡して行ったが、Rust 出力はホスト（x86_64）の rustc でコンパイル確認している。ポインタ幅前提（32bit 前提のキャスト等）は意味の面で未検証。
- `status=ok` のユニットは 152 行分（strict_file_ok_rows）だけが「ファイル全体コンパイル成功」。行単位の ok（898）は「その関数の範囲内にエラーが無い」基準で、ファイル内の他所にエラーが残る場合を含む。

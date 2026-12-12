# CI-RECORDS-REPORT — 原典側実行記録を GitHub Actions で作る準備

2026-12-11 実測・調査（VM のみ。push・Actions 実走は GitHub 認証の整備後）。
制約どおり `gen8/calib-tl/work/`（.git クローンと Fallout3.exe を含むツリー）には触れていない。

## 結論（可行性）

**可能。ただしツールチェーンは本物の VS2005 SP1 を CI 内で取得する形でのみ可能。**
現代のツールチェーン（VS2022 の MSVC／clang-cl）への置換は、ドライバ側の技術的
制約以前に「正典ユニットのコード生成が原典 exe とバイト一致する」という
オラクルの前提そのものが崩れるため不可。VS2005 は Microsoft 公式の Vista SDK
ISO から `f3_decomp/tools/get_vs2005.py` で展開する正規手順があり、ISO の URL が
現在も生きていることを実測した（§2）。残る不明点は「cl.exe 14.00 が
windows-latest の OS（Server 2022/2025 系）で実際に起動するか」で、これは
初回実走のスモークでしか確認できない（§5）。

成果物:
- ワークフロー: `build-canon-records.yml`（ci/windows-build ブランチの
  `.github/workflows/` に build-windows.yml と並べて追加できる形）
- 初回対象 VA リスト: `va_list.txt`（20 件）
- 形式検証の証跡: `verify/`（入力サブセットと differ 出力）

## 1. ドライバの棚卸し（既存 233 VA 分の記録がどう作られたか）

原典側記録は2系統のドライバで作られている。どちらも「正典ユニット .obj
（f3_decomp の C++ を VS2005 でコンパイル）＋生成スタブ .obj」をリンクした
x86 exe で、ケースファイルを読んで対象関数を実行し、結果をテキストで書く。

### 共通: ツールチェーンと正典ユニットのコンパイル

- コンパイラ: **VS2005 SP1、cl 14.00.50727.762**（Fallout 3 本体をビルドした
  コンパイラそのもの）。取得は `f3_decomp/tools/get_vs2005.py`:
  Vista SDK ISO（1,237,436,416 バイト、SHA-1
  `5d28463daaa755450d697c850dd622d1f8b580ae`）から VC/ と SDK/ を展開
  （インストール不要、ファイルコピーのみ。VM 側の実物は
  `phase2/vs2005/`、169 MB）。
- 環境: `PATH=<root>\vs2005\VC\bin`、`INCLUDE=VC\include;SDK\Include`、
  `LIB=VC\lib;SDK\Lib`（phase2/prod/build2.cmd、gen8/calib-tl/extra.cmd）。
- 正典ユニット: ソースに **UTF-8 BOM を付けた mirror コピー**を
  `cl /nologo /c /MT /O2 /GS /EHsc /Gy /I<source>\include` でコンパイル。
  BOM 化は日本語 Windows の CP932 解釈でコメント内 UTF-8 が構文エラーを
  誘発する問題への対策として実測で確立した手順（HARNESS-PILOT-REPORT §1）。
  ソースツリーは PC では `A:\Project\OpenFallout3-source`、VM では
  `~/workspace/openfallout3/f3_decomp`（ピン f5bac1b、`src/f3staging/`・
  `src/f3twins/`・`include/` を含む）。
- 正典コードの正しさの担保: VS2005 でコンパイルした関数の機械語が原典 exe と
  DIR32 リロケーションを除きバイト一致することを試作で実測済み
  （FUN_00581a30 / FUN_00582720）。これが「再実行＝原典の記録」になる根拠。

### free 行: driver2_calib 系

- ドライバ生成: `gen/calib/pc/gendriver.py` が `phase2/prod/driver2.cpp` を
  雛形に、行ごとの型付き呼出ラッパ（undname 宣言から生成、GB 読戻しフック付き）
  を持つ `driver2_calib_<tag>.cpp` を単体ごとに生成。
- スタブ生成（VM 側 Python）: `phase2/prod/mkstubs2.py`＋`coffkit2.py`＋
  `demangle2.py` がユニット .obj の未定義シンボルからスタブ .obj と
  stubmap を生成。引数バイト数の復号は demangle2 → dbghelp の
  UnDecorateSymbolName → 正典宣言のカスケードで 8,349 件中 8,348 件解決済み。
- ケース生成（VM 側 Python）: `gen8/calib-tl/casegen_tl.py`（ゲーム実 CW 007f、
  fill 00、軸ケース＋シード付きランダム＋グローバル変種）、単体 stubmap に
  対する SET 名解決は `resolve_sets_tl.py` → `cases_resolved/`。
- ビルド／実行コマンド生成: `gen/calib/pc/gen_cmds.py`
  （units.cmd = ユニット compile、drivers.cmd = ドライバ compile+link、
  run.cmd = 実行）。リンクは単体 .obj＋スタブ .obj（試作系では
  `link /ENTRY:harness_entry /MAP`）。
- ドライバ本体の要点（driver2.cpp）: カスタム入口 `harness_entry` が CRT 起動
  前に 0x20000000 へ MEM_WRITE_WATCH 領域を確保し、ケースごとに
  GetWriteWatch のダーティページだけでスナップショット差分を取る
  （WoW64 での GetWriteWatch の戻り値 quirk への対処込み、PRODUCTION-REPORT §1）。

### method / ctor / dtor 行: driver_m 系

- ドライバ生成: `gen8/calib-tl/build_m_tl.py` が `phase2/harness/driver.cpp`
  系の単体ドライバ `drivers_m/driver_m_<tag>.cpp` を生成（this オブジェクトの
  フィクスチャモデル、ケースは this 3 変種 × 引数 4 セット＋使用グローバルの
  SET）。GB テーブルは stubmap 確定後に `patch_gb.py` で差し込む。
- ビルド／実行: `gen8/calib-tl/gen_cmds_m.py` が .cmd を生成。
  `cl /nologo /c /MT /O2 /GS /EHsc` → link（単体 .obj＋スタブ .obj＋
  kernel32/user32/gdi32/advapi32/shell32/ole32/uuid/winmm/ws2_32、
  失敗時は /FORCE:MULTIPLE で再試行）→ `cases_m_resolved` に対して実行。

### 記録の形式（出力）

- 出力ファイル: free は `results_canon_<単体タグ>.txt`、method は
  `results_canon_m_<単体タグ>.txt`。既存分は `gen8/calib-tl/final_results/`
  に 134 ファイル（233 VA 分）。
- 中身は行指向テキスト: `HDR`（BSS/TLS/スナップショット寸法）、
  `ROW <va> GEN`、`CASE <id> target=.. cw=007f`、`RET eax=.. edx=.. f32=..`
  （f64・out64 等は次元に応じて）、`EV`（スタブ呼出・PRINT・atexit 等の
  イベント列）、`WR`/`WRSUM`（アリーナ書込み）、GB 読戻し、`TIME`、`ENDCASE`。

## 2. 可行性の切り分け（現代ツールチェーンで代替できるか）

### VS2005 を CI で取得する経路 — 実測で生存確認

- ISO の URL（download.microsoft.com）は **2026-12-11 に HEAD で HTTP 200 を
  実測**（Last-Modified: 2025-02-17）。SHA-1 はスクリプトに固定されており、
  ワークフローでも certutil で照合する。
- `get_vs2005.py` は Python 3 と 7-Zip だけで動き、Windows でも同じ手順
  （スクリプト冒頭に明記）。展開物は約 250 MB（VM 実物 169 MB）。
  actions/cache のキーに ISO の SHA-1 を使えば、1.24 GB のダウンロードは
  初回のみにできる。
- 実行環境: ツールチェーンもドライバも x86 で、x64 Windows の WoW64 で動く
  （所有者 PC の Windows 11 で全工程の動作実績あり。GetWriteWatch の
  WoW64 quirk も対処済み）。

### 現代ツールチェーンへの置換 — 不可（理由は実測とソース検査に基づく）

1. **正典ユニットは現代 MSVC では「原典」にならない。** 記録の意味は
   「原典 exe とバイト一致するコード生成で再実行した結果」であり、
   VS2022（v143）のコード生成・CRT・例外モデル・浮動小数点の扱いは
   VS2005 と異なる。コンパイルが通っても、測る対象が別のバイナリになる。
   （正典ソース自体は比較的素直で、標本ユニット f3blk_00460000_o2.cpp には
   `for each`／stdext／hash_map のような旧 constructs は無かった。壁は
   表層の構文ではなく意味論とコード生成の同一性。）
2. **ドライバは MSVC x86 専用構文に深く依存する。** driver2.cpp /
   driver.cpp とも `__asm {}` ブロックを多用する: TLS 取得の
   `mov eax, dword ptr fs:[0x2C]`、FPU 制御ワードの fnstcw/fldcw、
   呼出直後のレジスタ捕捉など（driver2.cpp の 153–154 行、224 行、
   662–709 行ほか。SEH の `__try/__except` も各 9 箇所）。
   **clang-cl は MSVC 形式の `__asm` ブロックをサポートしない**ため、
   clang 経路はハーネス中核の書き換えなしには成立しない。現代 MSVC の
   x86 は `__asm` を受理するのでドライバ単体なら移植の余地はあるが、
   (1) により正典側が動かせない以上、意味がない。
3. ドライバは VS2005 の CRT（/MT、libcmt）と VS2005 のリンカ挙動
   （絶対シンボルで固定 VA に置くスタブ BSS、カスタム入口での
   mainCRTStartup 呼出し）に結びついており、現代 CRT では起動経路の
   前提が変わる。
4. なお本 VM には clang が無く（g++ のみで Windows/MSVC ヘッダを
   処理できない）、現代フロントエンドでの構文チェック自体は VM では
   実行できなかった。上記の判定はソース検査と試作時の実測に基づく。

### 判定

CI では **VS2005 実物を取得・展開して使う**のが唯一の正道で、その経路は
再現可能に設計できた。現代ツールチェーン化は「別物になる」ため採らない。

## 3. ワークフロー（build-canon-records.yml）

ci/windows-build ブランチ（ci-build レーン準備済み、コミット 66f0b1b）の
`.github/workflows/` に build-windows.yml と並べて追加する形で作成した。

流れ: checkout → f3_decomp をピン留め取得（ソースと get_vs2005.py）→
ISO をダウンロードし SHA-1 照合（ツールチェーンは cache）→ get_vs2005.py で
展開 → 準備パッケージ（canon-records/job/）の units.cmd / stubs.cmd /
drivers.cmd を実行 → run.cmd でドライバを実行 → `results_canon_*.txt` と
ログを artifact 化。

入力契約（VM 側 prep が生成してコミットするもの）:
`canon-records/va_list.txt`（対象 VA）、`canon-records/job/`（units.tsv、
casemeta.json、gb_tables.json、ドライバ源、cases_resolved/、
cases_m_resolved/、stubmap、パスを job 相対に書き換えた各 .cmd）、
`canon-records/tools/`（mkstubs2.py 等の生成器一式）。

初回バッチは `va_list.txt` の 20 件: 全数再実行で生成済み・原典記録なし・
free 行・スカラー署名のみ、かつ校正でコンパイル実績のある単一ユニット
`src/f3staging/f3blk_00460000_o2.cpp` に集中させた（ドライバのビルドが
1 本で済み、初回スモークの切り分けが容易）。

## 4. 記録の受け渡し形式の検証（実測）

CI 産の記録は同一ドライバが同一形式で書くため、VM 側 differ
（proofmass/differ/differ_tl.py）がそのまま読めるはずである。これを既存記録で
検証した: final_results から free 1 ファイル＋method 1 ファイル
（どちらも f3blk_00460000 系）だけを results_dir に置き、results_rust.txt を
添えて differ を実行した。

- 結果: 収録された 6 行全てが、校正ベースライン（verdicts_baseline_mine）
  と **完全一致** — 0046c090 / 0046c290 / 004756c0 / 0047cb00 = PASS、
  00464d70 / 00475660 = EXC-ONLY。それ以外は canon-missing で UNEXECUTED
  （期待どおり）。証跡は `verify/`（入力と verdicts_subset.jsonl）。
- 注意（受け渡しの前提）: differ の判定には記録ファイルの他に、VM 側の
  casemeta（n_cases・kind・unit 等）、gb_tables、cases_resolved が対象 VA 分
  揃っている必要がある。新規 VA では prep がこのメタデータも生成する
  （記録だけ作っても判定は UNEXECUTED-canon-missing になる）。

## 5. 不足資産・残る不明点

- **calib-tl/work/ 内にしか無い可能性のあるもの**: 校正本番で free 行に
  使った .cmd 生成の実物は同ツリー内と推測されるが、本レーンでは触れて
  いない。同等物は gen/calib/pc（gen_cmds.py / gendriver.py）と
  phase2/prod（build2*.cmd）に揃っており、パイプラインの再構成に
  支障はない。ただし校正当時の free 行コマンド列とのバイト単位の同一性は
  未確認。
- **undname2.exe のソース所在が未確認**: スタブの引数バイト数復号と
  ドライバ宣言パースに使う dbghelp の UnDecorateSymbolName ヘルパは
  PC で自作された exe で、そのソースは範囲外ツリーの外では見つからなかった。
  ランナーには dbghelp.dll（Windows 標準部品）があるため、必要なら
  VS2005 の小物として再作成できる。対象行の undname TSV を prep で
  用意する進め方でも回避可能。初回 prep の作業項目として残す。
- **gen_cmds.py / gen_cmds_m.py の固定パス**: `A:\Project\openfo3-harness` と
  `A:\Project\OpenFallout3-source` が埋め込まれている。ワークフローは
  job 相対パスに書き換えた .cmd を入力契約としたため、この書き換えは
  初回 prep の作業に含まれる。
- **ランナー実走でしか分からない点**（初回スモークの確認項目）:
  (a) windows-latest イメージに 7-Zip が同梱されているか
  （get_vs2005.py は `C:\Program Files\7-Zip\7z.exe` も探す）、
  (b) cl.exe 14.00 が Server 2022/2025 系で起動するか、
  (c) ドライバ exe が WoW64＋MEM_WRITE_WATCH 前提で完走するか、
  (d) ISO ダウンロードの所要時間（1.24 GB、cache 前提で初回のみ）。
  いずれも VM からは検証不能で、認証整備後の初回実行で切り分ける。
- **casemeta の拡張**: 新規 VA の判定には §4 のとおりメタデータ側の生成が
  必須で、これは regen→casegen の prep 工程（VM 側）の担当。CI は記録の
  生成までを受け持つ。

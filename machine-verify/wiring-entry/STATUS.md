# 入口フロー配線レーン（wiring-entry）STATUS

担当: 入口関数 0x006ee300 の実引数の流れの再現＋CRT 起動の選択的再生。
成果物は本フォルダのクレート `fo3-entry-wiring`（src/entry_winmain.rs /
crt_prestage.rs / globals.rs / win32.rs / slots.rs）。統合先ツリーは
直接編集していない。公式台帳は変更していない。数値はすべて実測
（正典ソース＋Fallout3.exe 実体の逆アセンブル照合）。

検証: `cargo check` 通過（flock＋CARGO_BUILD_JOBS=2、私有 target）。
プローブ: pe_probe.py / pe_probe2.py / pe_probe3.py / pe_probe4.py /
pe_probe5.py（本フォルダ。対象 exe は work/p3/Fallout3.exe、
15,038,976 バイト）。

## 1. 入口関数の同定（実測）

- 0x006ee300 は **WinMain**。所属ユニット src/f3staging/f3blk_006e0000_o2.cpp、
  サイズ 3,385 バイト（units.json）。定義側の型は Ghidra の回復型
  `(HINSTANCE, uint, uint, uint)` だが、呼出側ユニット
  （f3blk_00c00000_o2_3.cpp）の宣言は正規の WinMain 型
  `int __stdcall FUN_006ee300(void* hInstance, void* hPrevInstance, char* lpCmdLine, int nCmdShow)`。
- 呼出元は CRT 起動部 FUN_00c05def（__tmainCRTStartup）ただ 1 箇所。
  バイナリでも直接呼出は 0x00c05f61 の 1 件のみ（.text 全走査で確認）。
  その直前の push 列が正典と完全一致:
  push ecx（nCmdShow = dwFlags&1 ? wShowWindow : **10**）、
  push eax（FUN_00c15b4a の戻り = lpCmdLine）、push 0（hPrevInstance）、
  push 0x400000（&__ImageBase = hInstance）、call。
- 呼出規約: stdcall、4 引数×4 バイト。バイナリの戻りは `ret 0x10`
  （0x006ef036）。フレームは FPO 形式で、引数は esp 相対。
- **本体が読む引数は hInstance のみ**。根拠2点:
  (1) 正典本体（65941–66395 行）で param_2/3/4 の参照は 0 件。
  (2) バイナリで入口フレームの引数スロット [esp+0x2f0/0x2f4/0x2f8]
      （第 2–4 引数）の参照は 0 件。第 1 引数は 0x006ee318 で
      `mov edi, [esp+0x2ec]` と edi に載せて使い回す。
- hInstance の実使用箇所 4 点（正典＋バイナリで一致）:
  1. WNDCLASSA.hInstance（バイナリ: 構造体 +0x10 へ edi を書く）
  2. LoadIconA(hInstance, 0x65)（バイナリ: push 0x65 / push edi）
  3. CreateWindowExA の hInstance 引数
  4. グローバル管理オブジェクトの ctor FUN_006e9720(hwnd, hInstance)
     （バイナリ 0x006ee7ee: push edi / push ebp(=HWND) / mov ecx, eax
      = Allocate86(0xa4) の戻り、の thiscall 形）
- WinMain 本体はコマンドラインを一切解釈しない。正典の未使用ローカル
  （arguments5 等）は Ghidra の残骸。解釈は CRT 側（前段）で済んでいる。
- 文字列定数は exe 実体から確定: ミューテックス名 "Fallout3GameMutex"
  (0x00e114bc)、既起動メッセージ (0x00e11488)、リモート拒否メッセージ
  (0x00e11454)、キャプション "Error" (0x00de72a0)、クラス名セルの
  初期値 → "Fallout3" (0x00f6dd88 → 0x00e11018)、"FALLOUT.INI"
  (0x00f6dd8c)、"FalloutPrefs.ini" (0x00f6dd94)、レジストリキー
  "Software\\Bethesda Softworks\\Fallout" (0x00e113e8)、
  "FalloutLauncher.exe" (0x00e113d4)、"ExitData.mhd" (0x00e113c4)。
- セル読み書きの幅はバイナリで確定: 0x0107a1d8 は dword 比較、
  0x0106fcc4 は byte 比較（2 箇所）、0x010904f8 は dword 比較、
  0x0108f208 / 0x0108ee09 / 0x00f6e04c は byte 書き。
  0x0117c000 の allocTag 書きはフィールドオフセット経由で本体に
  生アドレスが現れない（§4 の申し送り参照）。

## 2. 初期化の呼び出し列と実装の形

- 全列（初期化→ウィンドウ生成→初期化後半→メインループ→終了列）を
  src/entry_winmain.rs に実引数つきで転写した。骨組み entry.rs が
  リテラル 0 を渡していた箇所はすべて正典の実値（セル読み・アクセサ
  戻り・関数ポインタ・hInstance・HWND）に置き換えた。
- 骨組みとの機械照合: 骨組みの VA 列 104 件はすべて本実装に含まれ、
  本実装は骨組みが省いた 46 VA を追加する（未確定署名だった群、
  メモリ文脈メソッド群 00404xxx、パス構築 00c007fc/00c00fcc、
  メインループ本体の呼出群）。最初の順序相違は 00539ff0 の 5 連呼を
  骨組みが平坦化した箇所で、本実装の順序が正典本体どおり。
- 正典の細部の保存: メモリ有効化ブロック（00aa5e70 ほか 5 呼出）は
  正典どおり 2 回繰り返す。プロセッサ数の「1 なら 2」丸めも 2 回。
  単例ゲッタは呼出箇所ごとに毎回呼ぶ（変数へ束ねない）。
  ランチャ再起動分岐の ShellExecuteA 戻り判定（!= 0 で終了）も
  正典の形のまま（0 のときだけ初期化へ落ちる）。
- ローカル変数 startupState3 は正典で 0 を書くだけで読まれないため省略。
  ローカルオブジェクト（メモリ文脈・終了テキスト）はアドレスだけが
  スロットへ流れるため 0x100 バイトの置き場で表した（真の大きさは
  構造体台帳側の確定事項、§4）。

## 3. gen8 経路の試行結果（生成ではなく再構成を選んだ理由）

- 行 006ee300 は dataset.tsv で「合格」のため gen8 の残存母集団
  （coverage_remaining.jsonl）に含まれず、全数生成の対象外。
- それでも gen8 の e2e.attempt を当該行に直接試行した（13.8 秒）:
  結果は stage="convert" で失敗、理由は
  "transparent wrapper arity CursorKind.UNEXPOSED_EXPR (children: )"。
  フロントエンドは定義ユニットを正しく特定したが、アダプタが
  子を持たない透過ラッパで落ちた（try_gen8_entry.py に再現手順）。
- よって実装の形は ASSEMBLY-REPORT §2-2 のもう一方の選択肢である
  **再構成**とした。生成側の対処（アダプタ規則の追加）は emit 改善
  レーンの領分として申し送る。
- 参考の観測（台帳は変更しない）: dataset.tsv の当該行には
  「全 14 クレートを検索しても本体の操作を行う移植側関数は無い」
  という監査注記が付いている。入口の実装は本レーンの再構成が
  初めての実体になる。

## 4. CRT 起動の選択的再生（統合レーン申し送りへの回答）

### 停止機構の特定（バイナリ実測）

- malloc（FUN_00c063f5）は冒頭で _crtheap セル **[0x117a32c]** を読む。
  0 のままだと HeapAlloc(NULL) が常に失敗し、_newmode セル
  [0x117a488] が非ゼロのため _callnewh (FUN_00c1715b) の戻りで
  関数先頭（0x00c0640c）へ跳ぶ再試行に入る。これが統合レーンの
  実測した無限再帰／溢れの正体。SBH モードセル [0x117a640] も
  未初期化だと分岐が正典と変わる。
- 統合レーンが試した FUN_00c0c968 は初期化関数ではない。バイナリでは
  malloc 自身が未初期化分岐の中で呼ぶ補助（FUN_00c1c120(3) を 2 回と
  FUN_00c0c7c8(0xfc)/(0xff) を呼ぶ）で、ヒープは作らない。
  「0 を返して連鎖が解けなかった」という実測と整合する。

### 初期化関数の同定（バイナリ＋正典）

- FUN_00c160ab = **_heap_init**: HeapCreate((flag==0), 0x1000, 0) の
  ハンドルを [0x117a32c] へ書き、FUN_00c16050 の戻りを [0x117a640]
  へ書く。モード 3 なら FUN_00c16652(0x3f8) を呼び、失敗時は
  HeapDestroy して 0 を返す。
- FUN_00c0c362 = **_mtinit**: GetModuleHandleA＋GetProcAddress で
  FLS 系 4 関数をセル 0x1179b70..7c へ解決（欠ければ TLS 系へ
  フォールバック）、TlsAlloc の結果を [0x106b1b4] へ書き、
  FUN_00c164ab（ロック初期化）を呼び、主スレッドの _tiddata
  （_calloc_crt(1, 0x214)）を確保してスレッド ID を書く。
- FUN_00c06999 = **_cinit**: 冒頭で [0xeaaa6c] の関数ポインタを
  検証関数 FUN_00c163f0 経由で引数つき呼出（FP 初期化を含む段）、
  FUN_00c0b93f、テーブル 0xdb3050..0xdb3074 の _initterm_e
  （エラーはそのまま伝播）、FUN_00c00d1f(0xc1602c)、
  0xd9b4b4..0xdb304c の全ポインタ走査（C++ 静的コンストラクタ）、
  末尾で [0x117b794] が非ゼロなら (0, 2, 0) で呼ぶ。
- FUN_00c1270e = **_ioinit**（正典本体で確認）: ioinfo 表を
  FUN_00c0ab7f(32, sizeof(ioinfo)) で確保し DAT_0117a660 /
  DAT_0117a644 へ設定、STARTUPINFO の継承ハンドルを取り込む。
- FUN_00c16008: テーブル範囲 0xef1960..0xef1960（空）の _initterm。
  本イメージでは無操作とバイナリで確定。正典順序の保存のため再生する。
- FUN_00c16105 = **__security_init_cookie**: 既定値 0xBB40E64E と
  比較し、時刻／PID／TID／TickCount／QPC の XOR で [0x106ab70] と
  補数 [0x106ab74] を書く。PE 入口スタブ FUN_00c05fcf が
  __tmainCRTStartup の前に呼ぶ（正典で確認）。
- FUN_00c05dae = マネージ判定（COM ディレクトリの有無）。終了経路の
  分岐にのみ効き実 exe では 0。再⽣しない。

### 前段の設計（src/crt_prestage.rs に実装）

正典順序のまま次の列を実行する。失敗時は正典の致命エラー番号を
Err で返す（28=ヒープ、16=MT、27=IO、8=引数、9=環境、18=版情報確保、
255=GetVersionExA、その他は _cinit の戻り値）。

0. FUN_00c16105（クッキー）
1. 版グローバル 5 セルの再現（GetVersionExA、正典の計算式どおり）
2. FUN_00c160ab(1)（_heap_init）— **今回の停止への直接の対処**
3. FUN_00c0c362()（_mtinit）
4. FUN_00c16008()（空テーブル、無操作）
5. FUN_00c1270e()（_ioinit）
6. _acmdln / _aenvptr の 2 セル書き（GetCommandLineA / FUN_00c15ed3）
7. FUN_00c15e1a()（_setargv）
8. FUN_00c15ba7()（_setenvp）
9. FUN_00c06999(1)（_cinit: 静的コンストラクタ全走を含む）
10. FUN_00c15b4a() → lpCmdLine を成果物として入口へ渡す

正典との意図的な相違は 1 点だけ: 正典は失敗時に致命エラー表示の
後にプロセスを終了するが、前段は番号を返して判断を呼出側に残す。
__try/__except の包みと WinMain 復帰後の終了経路（atexit 実行を
含む）は初期化ではないため再生しない。後者は背骨の最上位が
正典どおり exit(mainret) を呼ぶ形になる、という申し送りに留める。

前提（統合レーン側）:
- ローダの配置・再配置・輸入解決が完了していること。
- 前段は主スレッドで 1 回だけ、入口本体の前に実行すること。
- _cinit の静的コンストラクタがイメージ TLS（.tls テンプレート
  680 バイト、統合レーン実測）を使う場合に備え、主スレッドへの
  TLS 供給はローダ側の前提条件。_mtinit 自身はホストプロセスの
  TlsAlloc を使うため TLS 供給なしでも動く。

## 5. 統合への申し送り

- fo3_main の起動列は「ローダ → globals::IMAGE_BASE の設定 →
  crt_prestage::run() → entry_winmain::run(h_instance, 0,
  outcome.lp_cmd_line, n_cmd_show)」とする。h_instance は正典では
  &__ImageBase、すなわち**保持イメージの配置ベース**を渡す。
  n_cmd_show は正典の式（GetStartupInfoA の dwFlags&1 ?
  wShowWindow : 10）で呼出側が算出する。
- 骨組み dispatch との署名相違（統合時に要調整）: FUN_006e9720 /
  FUN_00617ca0 / FUN_00bc8140 は thiscall コンストラクタ（骨組みは
  自由関数として平坦化）、FUN_006e49d0 は (this, 1)（骨組みは
  (0, false)）、FUN_00404eb0 系はメモリ文脈 this つき、
  FUN_00c24b70 はメソッド形と自由関数形の両方が正典に実在する。
- FUN_005dc960 は独立した関数入口を持たず 0x005dc8d0 の途中
  （+0x90）にある。FFI 側でその形に解決すること。
- 名前付きスロット（Allocate86 / Player86 / GetFieldac /
  SetExitCallback / SetCallback / Stop / SetLoading / ClearFlag /
  GetDevice / TestCooperativeLevel / GetString / SetRunning /
  UpdateState86 / ClearTarget / delete）は VA 確定が呼出規約
  レーンの作業。
- globals::set_alloc_tag は 0x0117c000 構造体内の allocTag の
  バイトオフセット待ち（データレイアウト台帳側の確定事項）。
- アクセサ FUN_00408d60 の戻りは byte ポインタと置いた
  （FUN_00aa5e70 の引数で byte と確定。条件判定 2 箇所も同前提）。
- 生成側への申し送り: アダプタの「子を持たない UNEXPOSED_EXPR
  透過ラッパ」規則が入れば入口行も生成対象に戻れる。

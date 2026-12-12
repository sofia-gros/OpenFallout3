# 呼出・識別子・仮想ディスパッチ桶レポート（gen5 レーン）

対象: 生成器の全数再計測（gen2、2026-12-10 14:5x、成功 1,615/17,396 = 9.3%）で
失敗した行のうち、呼出まわりの4桶 **3,389 件**（未モデル呼出 1,749／未解決識別子
861／仮想呼出 755／未モデルメソッド呼出 24）。
本レーンの成果物は本レポートと、gen5/ 配下のパッチ一式（gen2 への差分）。
公式台帳は変更していない。生成成功は合格ではない（判定はハーネス校正の領分）。

作業コピー gen5/ は gen2 のコードのコピーで、ベースライン再現性は
259 行の重なりで run2 と理由まで完全一致を確認した（差異 0）。

---

## 1. 分類（実物の呼出形ごと、全数）

分類器は gen5/classify.py（理由文字列からの機械分類、詳細は classify.json）。

### 1.1 未モデル呼出 1,749 件

| 形 | 件数 | 中身（上位） |
|---|---|---|
| FUN-extern-not-free | 460 | FUN_00c0050a ×52、FUN_00ac67c0 ×14、FUN_008a1850 ×9、FUN_008a7500 ×9。呼出先 VA は単位索引にあるが、その単位では自由関数として定義されていない |
| named-other | 432 | SaveBinary 17、LinkObject 11、LoadBinary 9、GetManagerControlled 7、AppendCameraPathEntries 5、IsEqual 5 ほか多数。ほぼ全てが「修飾なしメソッド呼出」（基底クラスや他単位のメソッドを素名で呼ぶ形） |
| FUN-extern-unit-unknown | 315 | FUN_00aa13e0 ×30、FUN_00c85750 ×20、FUN_00c32f60 ×12、FUN_00c00610 ×11、FUN_00c007fc ×11。VA が単位索引に無い |
| named-Win32 | 140 | InterlockedDecrement 41、InterlockedIncrement 35、EnterCriticalSection 30、TlsGetValue 20、GetTickCount 6、GetCurrentThreadId 2、InitializeCriticalSection 2、DeleteCriticalSection 1、QueryPerformanceFrequency 1、Sleep 1、WaitForSingleObject 1 |
| FUN-extern-decl-only | 134 | FUN_00455190 ×18、FUN_0044a2d0 ×10 ほか。索引の単位に宣言しか無い |
| named-CRT | 91 | sqrt 32、strcmp 11、strcpy_s 10、sqrtf 8、memcmp 6、rand 5、floor 4、cos 4、fmod 2、atan 2、abs 2、sin 2、tolower 1、strchr 1、pow 1 |
| named-intrinsic | 70 | _byteswap_ulong 28、_ReadWriteBarrier 18、__ArrayUnwind 14、__assume 7、_byteswap_ushort 3 |
| named-Gamebryo | 42 | _NiMalloc 13、NiMalloc 8、NiFreeAlias 7、NiFree 4、_NiFreeAlias 3、NiBinaryStreamSave 2、_NiFree 2、NiStricmp 1、NiMemAlloc 1、NiStreamLoadBinaryD8616 1 |
| DAT-fnptr-global | 39 | DAT_00d9b09c ×12、DAT_00d9b080 ×12、DAT_00fdf05c ×2 ほか。関数ポインタ大域変数経由の呼出 |
| named-fnv-helper | 26 | fnv_FloatToInt 14、fnv_EnterCriticalSection 6、fnv_SinCos 3、fnv_NiStreamGetTexture 1、fnv_TransformVectors 1、fnv_TransformPoints 1 |

### 1.2 未解決識別子 861 件

| 形 | 件数 | 中身 |
|---|---|---|
| ident-fieldlike | 433 | list 16、count 14、entries 10、process 10、flags 10、first 9、head 9、source 8…。素のメンバ名参照 |
| ident-fieldlike-decomp | 364 | unk40 9、unk1C 8、unk0C 7、unk08 7、unk60 5、m_08 5…。逆コンパイル名のメンバ参照 |
| ident-keyword | 57 | void 34、static_cast 20、reinterpret_cast 3 |
| ident-CONSTANT | 7 | FLT_MAX 5 ほか |

**根本原因（実測で確定）**: fieldlike 系 797 件の支配的原因は decl.py の
アクセスラベル処理。`split_top` はクラス本体を `;` と波括弧でしか割らないため
`public:` が直後の最初のメンバと融合し（`public: int unk00;` が1項目になる）、
`parse_struct_body` のラベル判定は「ラベル単独の項目」しか拾わないため、融合した
項目がフィールド解析に落ちて `unknown type at 'public'` で ParseError → 構造体
全体が未解決スタブ（フィールド 0）になり、そのクラスのメソッド本体中の素の
メンバ名が全部「unknown identifier」になる。実証: Target_49cfb0
（f3blk_00480000_o2.cpp）は unk00〜unk60 を宣言するのに未解決・0フィールドで
再現した。同じく FUN_0046ffe0 クラス（f3blk_00460000_o2.cpp）も未登録だった。

- void 34 件: cpp.py の宣言文判定（try_parse_decl）の開始語に `void` が無く、
  本体途中の `void* p;` が式として解析されて落ちる（実証: 005d9f90）。
- static_cast / reinterpret_cast 23 件: cpp.py に C++ キャスト式の解析が
  無く、`static_cast` が識別子として残り `<` が比較になっていた
  （実証: 00ada410 BSShaderManager::SetFOV）。

### 1.3 仮想呼出 755 件

静的型::メソッド名の形で多数の異なるペア（NavigationList::GetAt ×7、
Object::get ×5、NiObjectNET::GetRTTI ×4、Ref::Get3D ×3、Owner::Query ×3…）。
従来の生成器は仮想メソッド呼出を一律に GenFail にしていた。decl.py は
メソッドごとの `virtual` フラグしか持たず、vtable のスロット番号は
どこにも存在しなかった。

### 1.4 未モデルメソッド呼出 24 件

プリミティブ型・void ポインタ等へのメソッド呼出形。内訳: ('prim','char') ×7、
('ptr',('prim','void')) ×7、('arrayref',('prim','char')) ×3、
('ref',('ptr',struct)) ×3、('prim','int') ×1、('ptr',('ptr',struct)) ×1、
('strlit',) ×1、('ref',('ptr',struct Task)) ×1。
実例（00436200）: `DAT_01079ca4 -> FUN_006daa00()` — DAT_ 大域変数が
void* 型で宣言されている単位では、指す先の構造体が分からずメソッド呼出に
ならない。00d37690 のように、理由が呼出先（再帰生成した extern 関数）の
内側から伝播している行もある（この桶の理由は「依存閉包内で最初に当たった形」）。

### 1.5 形ごとの根本原因（呼出側、実測）

- **FUN-extern-decl-only の主因は名前空間マージの上書き**（実証済み）:
  f3blk 単位は関数ごとのブロックを `namespace f3m_* { }` で包んで連結した
  ファイルで、各ブロックは使う extern を再宣言する。decl.py の名前空間
  マージは `dict.update` で後勝ちのため、本体つき定義が後続ブロックの
  宣言のみエントリに消されていた。FUN_00455190 は本体つき定義が
  f3blk_00440000_o2.cpp の 12347 行に実在するのに decl-only と判定された
  （同名の宣言は同ファイル内に 8 件）。さらに同一ブロック内でも
  宣言→定義の順序で同じ上書きが起きうる（_parse_function の無条件代入）。
- **FUN_00c0050a は CRT の __RTDynamicCast**: その単位
  （f3twins/small_11060714_01.cpp）では `extern "C" PVOID __cdecl
  FUN_00c0050a(PVOID, LONG, PVOID, PVOID, BOOL)` と宣言されるだけで、
  そもそも PVOID 等の Win32 型名を知らず署名解析自体が失敗していた
  （単位全体で "unknown type at 'PVOID'"）。本体は exe の CRT 領域にある。
  引数は (obj, vfdelta, srcTD, dstTD, isRef) で、TD は型記述子へのポインタ。
  一部のブロックでは TD が `&DAT_...` でなく生の整数アドレス定数
  （0xf46e68 等）で渡される（実証: 0041dd20 のブロック）。
- **FUN-extern-unit-unknown は2種に分かれる**（exe バイト実測）:
  (a) 実在する CRT 関数で正典単位に割り当てられていないもの
  （FUN_00c00610、FUN_00c007fc、FUN_00c01530、FUN_00c01e8b は関数らしい
  プロローグを持ち、CRT レーンの crt_closure.json に helper として実在）。
  (b) 関数の中ほどを指す壊れた呼出先（FUN_00aa13e0 は `00 00` から始まり
  命令の途中、FUN_00c32f60 は int3 パディング手前、FUN_00c85750 は
  仮想呼出シーケンスの途中）。正典データ側の欠陥で、ソースからは
  生成できない。
- **DAT-fnptr-global**: 宣言は実在する（例: `extern void (__stdcall*
  DAT_00d9b09c)(void*);`）が、decl.py の大域変数解析が
  呼出規約つき関数ポインタ宣言子 `(__stdcall* NAME)` を読めず未登録だった。
  DAT_00d9b09c / DAT_00d9b0a0 は CRT のロック関数ポインタ対。
- **named-other の主形は修飾なしメソッド呼出**: 基底クラスのメソッドを
  素名で呼ぶ（SaveBinary、LoadBinary 等）。ブロック内情報だけでは
  所有クラスが分からない。もう一つの形は `Base::Method(...)` の
  修飾呼出で、cpp.py が修飾子を捨てていたため素名呼出に化けていた
  （実証: 00c20ae0 の `CC20AE0Modifier :: LoadBinary ( kStream )`）。

---

## 2. 実装したモデル（パッチ）

パッチは gen5/ の作業コピーで開発し、§4 の差分ファイルとして納品する。
gen/ と gen2/ には触っていない。

### 2.1 decl.py

1. **アクセスラベル除去**: parse_struct_body で各項目の先頭にある
   `public:` / `private:` / `protected:` の連続を剥がしてから振り分ける。
   fieldlike 797 件の支配的原因への対処。
2. **本体つき定義の優先**: _parse_function の登録を「本体ありは宣言のみに
   勝つ」に変更（関数・メソッド共通）。名前空間マージにも同じ規則を適用
   （_merge_fn_table）。ついでに名前空間マージで、解決済み構造体が
   未解決スタブに上書きされないようにした。
3. **関数ポインタ大域変数**: cpp.py の parse_type で、関数ポインタ宣言子の
   括弧内にある呼出規約語（__stdcall 等）を読み飛ばすようにし、
   `void (__stdcall* DAT_...)(void*)` が ("ptr", ("func", ...)) として
   登録されるようにした。登録されれば既存のトークンディスパッチ経路が
   そのまま働く。

### 2.2 cpp.py

4. **キャスト式**: static_cast / reinterpret_cast / const_cast を
   ("cast", 型, 式）へ、dynamic_cast を ("dyncast", 型， 式）へ解析する。
5. **修飾名の保持**: `A::B::name` を ("qident", 修飾子列， 名前）として保持
   （従来は最終要素だけに潰していた）。値としての使用は従来どおり最終要素。
6. **宣言開始語の追加**: try_parse_decl に void / volatile と TYPEDEFS 名を
   追加（`void* p;` が宣言として読める）。
7. **Win32/CRT/stdint 型名表（TYPEDEFS)**: PVOID、DWORD、LONG、BOOL、
   HANDLE、SIZE_T、uint32_t、__int64 等を parse_type が引けるようにした。
   構造体名として実在する名前には適用されない。

### 2.3 emit.py — ライブラリ呼出モデル（_intrinsic 拡張）

8. **CRT 数学**: sqrt/sin/cos/tan/atan/atan2/exp/log/floor/ceil/pow/fmod と
   f 付き単精度版、abs、rand（env.crt_rand = MSVC CRT の線形合同法そのもの）。
   超越関数のビット一致は CRT レーンの移植コアの領分で、ここでは
   生成レベルのモデルとして置く（§5 の注意）。
9. **CRT 文字列/メモリ**: strcmp/memcmp（バイト差分形のループを生成コードに
   展開）、strcpy_s、memmove_s、strchr、tolower（ASCII 範囲）、NiStricmp。
10. **Win32**: InterlockedIncrement/Decrement/CompareExchange/Exchange
    （単一スレッドでは読み替え＋書き戻しが正確な意味論）、
    EnterCriticalSection/LeaveCriticalSection/InitializeCriticalSection/
    DeleteCriticalSection（引数を評価して no-op)、TlsGetValue/TlsSetValue
    （env の TLS ベクタ)、GetTickCount（env.tick、既定 0)、
    GetCurrentThreadId（env.thread_id)、QueryPerformanceFrequency
    （10 MHz を書き込む)、Sleep（no-op)、WaitForSingleObject（0 を返す）。
11. **コンパイラ組込**: _byteswap_ulong/ushort/uint64（swap_bytes)、
    _ReadWriteBarrier 等（no-op)、__assume（引数を評価しない)、
    __ArrayUnwind（引数を評価して no-op。例外経路専用ヘルパ）、_alloca
    （env.alloc)。
12. **Gamebryo メモリ**: NiMalloc/_NiMalloc/NiMemAlloc（env.alloc)、
    NiFree 系（no-op)。fnv_FloatToInt は既存の float→int 変換
    （x87_to_i64 = _ftol 意味論）で受ける。atexit は引数を解決して 0
    （登録の観測はプロセス終了時で、関数単位ケースの外）。
12b. **fnv_ ヘルパの実体（計測中に判明）**: fnv_EnterCriticalSection /
    fnv_LeaveCriticalSection は正典単位内で `extern "C"
    __declspec(dllimport)` 宣言された Win32 ラッパで、本体定義は
    正典ツリーに存在しない。fnv_SinCos は fnv_asm_helpers.h の x87
    ヘルパ（角度の sin/cos を参照引数2つへ書く）。この3つは
    intrinsic としてモデル化した（クリティカルセクションは no-op、
    SinCos は libm の sin/cos を f32 に丸めて書く。x87 fsincos との
    ビット一致は CRT レーンの校正事項）。その他の fnv_ 名
    （fnv_NiStreamGetTexture 等）は名前解決を先に試す。

### 2.4 emit.py / gen.py — 名前による呼出解決

13. **名前つき自由関数の跨単位解決（named resolver)**: 単位索引の
    シンボルを demangle して「自由関数名 → 定義単位」の索引を作り、
    呼出の引数型と一致する本体つき定義が一意な場合だけ採用する
    （曖昧・不一致は失敗のまま。推測では結ばない）。名前空間つき自由関数は
    名前空間を所有者とするメソッド形で登録されている場合も拾い、
    static のものだけ呼ぶ。
14. **修飾呼出 `Base::Method(...)`**: 修飾子クラスから _find_method で
    解決し、仮想ディスパッチを抑制して直接呼ぶ（C++ の意味論どおり）。
    this は修飾子サブオブジェクト、さらに定義クラスサブオブジェクトへ
    2段で調整する。フラットな逆コンパイルクラス（基底情報なし）は
    オフセット 0 の規約で受ける。
15. **素名メソッド呼出の所有者特定**: メソッドシンボル索引で名前を持つ
    所有者を列挙し、静的型の基底であることがソース階層で証明できる
    所有者がちょうど1つなら、そのメソッドとして解決する。それでも
    決まらない場合は、原典バイナリの呼出グラフ（配線レーンの
    canon_edges_union.tsv、216,370 辺）で「この関数の直接の呼出先のうち
    その名前を持つものがちょうど1つ」ならそれを採用する
    （バイナリが正典。複数候補は失敗のまま）。
16. **__RTDynamicCast / FUN_00c0050a**: 型記述子 VA から exe イメージの
    名前文字列（TD+8 の ".?AV<クラス名>@@"）で対象クラスを特定し、
    §2.5 と同じ候補表で「動的型が対象クラスまたはその派生なら
    サブオブジェクトへのポインタ、でなければ null」を生成する。
    TD が整数定数で渡される形にも対応。vfdelta ≠ 0 は未対応のまま失敗。

### 2.5 emit.py / gen.py — 仮想ディスパッチ（vtable 値， スロット）

17. **ディスパッチャ生成**: 仮想呼出は、静的型とメソッドごとに生成される
    ディスパッチャ関数 `g*_vdisp_N(env, obj, args...)` を経由する。
    ディスパッチャは obj 先頭の vptr ワードを読み、(vtable 値， スロット）
    で決まるターゲット表と照合する。表の材料は配線レーンが原典バイナリ
    から抽出した RTTI vtable センサス（wiring/analysis/vtables.json:
    2,913 vtable、型名・col_offset・スロット順ターゲット VA) で、
    候補クラスごとに「そのクラスのそのサブオブジェクト用 vtable の
    VA」と「スロットのターゲット VA → 単位索引で引いた定義関数」を
    組み立てる。
    - スロット番号の決定: 第一経路はセンサス（静的型自身の vtable の中で、
      そのメソッドの最終オーバーライダの VA が入っている位置）。
      駄目ならソース宣言順のウォーク（基底の主 vtable ＋ 自分の新規仮想を
      宣言順に継ぎ足し、オーバーライドは基底スロットを維持）。
    - 照合キー: vtable VA そのもの（ハーネスケースが与えるオブジェクトは
      原典イメージの vptr を持つ）と、その vtable 大域変数
      （DAT_<va> 名）の実体化アドレス（生成したコンストラクタが書く vptr)。
      後者のために env に obj_base_peek（実体化済み大域変数の基底を
      覗くだけで実体化しない）を追加した。
    - this 調整: ターゲットが期待する定義クラスサブオブジェクトへの
      調整量は、候補クラスのレイアウトから
      （定義クラスのオフセット − 静的型サブオブジェクトのオフセット）
      で計算する。レイアウトが引けない候補は表に入れない。
    - どのキーにも一致しない vptr はゼロ戻り値（間接呼出のトークン
      ディスパッチと同じ既存の割り切り: モジュール自身のコードからは
      生じない値で、原典でも観測可能な乖離としてハーネス差分に出る）。
    - クラスの vtable VA の特定: センサスの型名一致（実名クラス）、
      またはコンストラクタ/デストラクタ本体が書く `&DAT_<va>` の走査
      （逆コンパイル名クラス。同単位・自単位ファイル全体・メソッド
      シンボル索引経由の他単位まで探す）。
    - 修飾呼出（§2.4-14）はディスパッチを経由しない。
    - dynamic_cast（cpp の dyncast と __RTDynamicCast）も同じ候補表の
      仕組みで受け、成功時は対象サブオブジェクトへのポインタを返す。

### 2.6 genharness/env.rs

18. obj_base_peek、tls_get/tls_set、tick_count、thread_id フィールド、
    crt_rand（MSVC CRT rand の状態遷移そのもの）を追加。

---

## 3. 解消件数の実測

測定方法: gen2 の coverage_run2.jsonl の当該行を、パッチ適用後の gen5
生成器で再実行（coverage.attempt 相当）。「解消」= 生成が成功した行数
（合格ではない）。ベースライン再現性は 259 行で run2 と完全一致を確認済み。

VM の競合が激しく全数計測は完了していないため、形ごとに「母数 /
計測済み / 生成成功（ok）/ 障害解消（unblocked = まだ失敗するが元の
形では失敗しておらず、後段の別レーンの形に移った）」を併記する。
計測チェーン（`run_measure.sh`）は本納品後も継続し、`aggregate.py`
を再実行すれば最新集計（`aggregate.json`）が得られる。

| 形 | 母数 | 計測済 | ok | 障害解消 | 備考 |
|---|---|---|---|---|---|
| named-Win32 | 140 | 51 | 30 | 21 | 計測済の全行で Win32 呼出自体は解消 |
| named-CRT | 91 | 30 | 17 | 10 | 同上（残りは後段の形で失敗） |
| named-intrinsic | 70 | 39 | 23 | 16 | 同上 |
| named-fnv-helper | 26 | 26（全数） | 4 | 19 | 全行で fnv_ 呼出自体は解消 |
| DAT-fnptr-global | 39 | 10 | 1 | 7 | DAT_ 呼出自体は 8/10 解消 |
| FUN-extern-decl-only | 134 | 76 | 1 | 43 | 名前解決は機能（44/76 で元の障害解消）。ok が低いのは定義側の再帰生成が後段の形で落ちるため |
| FUN-extern-not-free | 460 | 30 | 0 | 19 | RTDynamicCast 等は解消。残りは §2 のメソッド形など |
| FUN-extern-unit-unknown | 315 | 5 | 0 | 0 | 標本が小さく結論保留（(a) は名前解決経路で解消見込み、(b) は正典データ欠陥） |
| named-other | 432 | 19 | 1 | 11 | SaveBinary 等は名前解決で前進 |
| named-Gamebryo | 42 | 1 | 0 | 0 | 標本不足。モデルは malloc/free 系を実装済み |
| ident-fieldlike | 433 | 43 | 1 | 17 | アクセスラベル修正で構造体は解決するが、行自体は後段（extern 構造体競合・未宣言の局所名等）で落ちるものが多い |
| ident-fieldlike-decomp | 364 | 19 | 4 | 9 | 同上 |
| ident-keyword | 57 | 10 | 2 | 7 | void / cast は解消 |
| ident-CONSTANT | 7 | 0 | — | — | 未計測（FLT_MAX は emit 側で対応済み） |
| method-on-type | 24 | 2 | 0 | 1 | 標本不足 |
| virtual | 755 | 63 | 20 | 43 | **計測済 63 行すべてで仮想ディスパッチ自体の障害は解消**（20 行は生成成功、43 行は後段の形へ移動） |
| **合計** | **3,389** | **424** | **104** | **223** | 計測済のうち 327/424（77%）で元の障害が解消 |

回帰ガード: run2 の成功行から抽出した 9 行は全て生成成功のまま
（劣化なし）。ただし標本が小さい点に注意。

読み方: 「ok」だけが生成器カバレッジに直接効く数字で、「障害解消」
は当該レーンの仕事（呼出・識別子・仮想の障害除去）が済んだことの
証跡である。ok 率が形で大きく違うのは、行の失敗理由が「最初に
当たった障害」しか記録しないためで、1 つの障害を除くと次の障害が
見える（gen2 の run2 でも同じ遷移が観測された）。

## 4. 納品物（パッチ）

- gen5/patch/decl.py.patch / cpp.py.patch / emit.py.patch / gen.py.patch /
  genharness-env.rs.patch — gen2 の同名ファイルへの unified diff。
  適用先は gen2（拡張レーンが統合）。gen5/ 自体がパッチ適用済みの
  作業コピーで、差分の正本はこちら。
- 測定データ: gen5/patched.jsonl（先行測定分）、gen5/m_*.jsonl（形別測定）、
  gen5/regress.jsonl（回帰ガード）、gen5/classify.json（分類の全数表）。
- 補助スクリプト: gen5/classify.py / measure.py / measure2.py /
  regress.py / buildcheck.py / probe.py / probe2.py / aggregate.py
  （集計。再実行で aggregate.json を更新）/ run_measure.sh（計測
  チェーン。納品時点では m_declonly まで進行し継続中。完了すると
  measure_chain.done が置かれる）。

生成 Rust のコンパイル確認: 新規に生成可能になった行から仮想ディスパッチ
2 行・キャスト 1 行・f3blk 仮想 1 行を取り、genharness に組み込んで
`cargo check` が通ることを確認した（警告のみ）。このとき生成された
ディスパッチャは候補クラスの vtable VA が特定できない行では腕（アーム）
ゼロ＝常時ゼロ戻り値で、その行の生成成功は「ディスパッチ先不明のまま
ゼロを返す」形である点に注意（§5）。

## 5. 残件・注意（判定側で見るべき点）

- **超越関数（sin/cos/atan/pow 等）のビット一致**: 原典 CRT は SSE2 コアに
  独自多項式を持つ（CRT レーンの closure 解析）。本レーンのモデルは
  Rust の libm 呼び出しで、生成は通るがビット一致は CRT レーンの
  移植コアへの差し替えが前提。校正で差が出るはずの規則系として明示する。
- **sqrt の NaN ペイロード**: 負入力時の NaN 符号/ペイロードが原典 x87/CRT
  と Rust の sqrt で異なりうる（校正レーンの既知論点）。
- **strcmp/memcmp の戻り値**: 最初に異なるバイトの差分を返す形で実装した。
  MSVC CRT の最適化実装が符号のみ（-1/0/1）を返す版だと差が出る。
  校正での確認事項。
- **EnterCriticalSection 等の no-op 化**: CRITICAL_SECTION 内部状態の
  書き換えはモデル化していない。単一スレッド実行でロック取得が競合
  することはないが、構造体メモリの差分として観測される可能性は残る。
- **GetTickCount は 0 固定**: 原典は起動後ミリ秒でケース依存にできない。
  相対比較しか意味を持たない行でのみ正しい。
- **QueryPerformanceFrequency は 10 MHz 固定**: 実行機依存の値を
  現行 Windows の標準値で置いた。実機と違う場合は差になる。
- **仮想ディスパッチの腕ゼロ問題**: 候補クラスの vtable VA が特定できない
  行ではディスパッチャに腕が無く、呼出はゼロ戻り値になる。生成成功と
  数えるが、判定では不一致になる見込みが高い。腕が1つ以上ある行と
  腕ゼロの行は測定データから区別できる（生成モジュールの vdisp 関数を
  数える）。改善の余地は「逆コンパイル名クラスと実名クラスの対応付け」
  （RTTI の型名と逆コンパイル名を結ぶ情報が正典内に乏しい）。
- **FUN-extern-unit-unknown の (b) 種**（関数途中への呼出）は正典データ
  欠陥として分類した。生成器側では直せない。(a) 種の CRT 関数は
  CRT レーンの closure に実体があり、機械語保持または CRT 移植側で
  受けるのが筋。
- **未モデルメソッド呼出（DAT_ 大域変数の void* 型）**: 単位ごとに違う
  宣言型のうち、正しい構造体型を他単位から引く「大域変数型の跨単位合意」
  は本レーンでは未実装（構造体の合意形成と同じ仕組みが要る）。
- **_mm_store_ps 等の SSE 組込**（named-other 内 4 件）は未対応。
- **FUN-extern-not-free の残り**: FUN_00ac67c0 のように、VA のシンボルが
  メソッド（別クラスの AppendModifierInfo）で、呼出側が自由関数として
  呼んでいる形は、呼出グラフ＋名前の突合せで届く場合があるが、
  this の有無が確定できないものは失敗のままにしてある。

## 6. 台帳への影響

なし（本レーンは台帳を変更していない。生成成功は合格ではない）。

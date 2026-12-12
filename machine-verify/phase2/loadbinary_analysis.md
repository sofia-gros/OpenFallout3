# パーティクル系 LoadBinary クラス解析（分類 E 前段・VM ソース解析のみ）

2026-12-10。対象は `located_joined.json`（275 行）のうち試作報告
（`HARNESS-PILOT-REPORT.md` §7(b)）が「パーティクル LoadBinary クラス、located MISMATCH 46 行」
と呼んだ群。正典本体は `f3_decomp/src/<unit>`、移植側は located の `port_file` を全件読んで判定した。
行ごとの明細は `loadbinary_rows.tsv`（46 行）。

## 0. 結論の要点

- **「46 行」は実在するが、その内訳の呼称が違う。** 46 は「移植先ファイル名に `particles.rs`
  を含む located MISMATCH 行」の総数として正確に再現できる（内訳: `fo3_nif/src/blocks/particles.rs`
  側と `fo3_render/src/particles.rs` 側。located 全体では同条件で MISMATCH 46 / PASS 3）。
  しかし正典本体を読んで LoadBinary 相当と判定できるのは **46 行中 21 行だけ** で、
  残り 25 行は Update / IsEqual / Clone / 生成（乱数）/ 衝突応答など、ストリーム入力を
  一切取らない関数だった。「46 行全部がストリームフィクスチャ待ち」という前提は成り立たない。
- 21 行の実行可能性分類: **順次バイト列フィクスチャで実行可能見込み 11 行 /
  追加の状態構築が必要 10 行**（25 行は「その他＝そもそも LoadBinary ではない」）。
- **バイト列の供給点は未定義シンボルのスタブではない。** 全 21 行で、実バイト読取りは
  NiStream オブジェクトが保持する NiBinaryStream 内の **`m_pfnRead` 関数ポインタ**を
  経由する（§2）。つまりフィクスチャ生成器は「スタブがバッファへ供給する」形ではなく、
  **ドライバが用意した偽 NiBinaryStream（`m_pfnRead` = ドライバ側リーダ関数）を
  NiStream フィクスチャオブジェクトに差し込む**形になる。基底クラスの LoadBinary 等の
  未定義シンボルは従来どおりスタブでよいが、それらはバイトを消費しない（消費するのは
  `m_pfnRead` 経由の読取りだけ）点が重要: 正典側の消費バイト列は、対象関数自身の
  `m_pfnRead` 呼出列でのみ決まる。
- 移植側 reader は全行とも `std::io::Read` + `byteorder::ReadBytesExt` の前方順次読みで、
  バージョン引数を持たない（BS202 固定形）。正典側のバージョンフィールド分岐に対応物は
  移植側に無いので、バージョンで読取り量が変わる正典行は、フィクスチャ側で
  NiStream オブジェクトのバージョンフィールドを設定して初めてケースが決まる（§4）。

## 1. 任務1: 「46 行」の真偽と LoadBinary 21 行の特定

### 46 の出所（再現確認）

`located_joined.json` を `port_file` に `particles.rs` を含み `gt == MISMATCH` で絞ると
ちょうど **46 行**。試作報告の数字はこの数え方でのみ再現する。参考までに別の数え方では:

- 正典ユニットがパーティクル系（`niparticle/*.cpp`, `src/nipsys*.cpp`, `bsshader/particleshader*.cpp`）
  の located 行は 38 行（MISMATCH 37 / PASS 1）で、46 にはならない。
- 背景資料に挙がっていた `src/f3staging/f3blk_00680000_o2.cpp` は located 66 行が
  **全行 PASS** で、この群には 1 行も含まれない（無関係）。

### LoadBinary の判断基準（明記）

正典関数本体（宣言ではなく定義）を読んで、次の両方を満たすものを LoadBinary 相当とした:

1. 引数（または引数オブジェクト経由）でストリームを受け取る。型名は `NiStream` /
   `NiStream&` / `*Stream` 構造体 / unit ローカルのスタンドイン型を問わない。
   例外として `0x00851e50`（引数は `void* owner`、本体が `owner+0x250` から
   ストリームを取り出す）も本体がストリーム読取りを行うため含めた。
2. 本体（基底呼出を除く本体固有部分）が、そのストリーム経由でオブジェクトの
   フィールドへ値を読み込む。

関数名に LoadBinary / Load / Read を含んでも本体が読まないもの、本体がストリームを
持たない Update 等は除外した。全 46 行の本体を確認し、ストリーム系呼出
（Stream/Read/Load 系識別子）が本体に現れるのは上記基準の 21 行だけだったことも
機械的に裏取りした。

### LoadBinary 相当 21 行（VA 一覧）

| VA | 正典関数（ファイル:行） | 本体固有の読取り（基底・スタブ分を除く） |
|---|---|---|
| 0x008b63b0 | `FUN_00a3d410_cls::LoadFromStream`（nicolordata.cpp:537、NiColorData） | u32 count、count>0 で u32 type、その後関数テーブル経由でキー列（可変長） |
| 0x008cd460 | `NiBoolInterpolatorA536::FUN_00a53600`（niboolinterpolator.cpp:766） | bool 1B |
| 0x00864470 | `SaverA9A2::FUN_00a9a230`（nifogproperty.cpp:473、NiFogProperty） | u16 + f32 = 6B |
| 0x00849070 | `Prop::FUN_00a7e7b0`（nibillboardnode_o2_variant.cpp:429） | バージョン条件付き u16（旧版は 0B） |
| 0x00851e50 | `FUN_00a87520_shell::ReadEntries`（bssegmentedtrishape.cpp:630） | u32 count + エントリ毎 9B |
| 0x008381d0 | `NiTimeController_Luna::FUN_00a6d5e0`（nitimecontroller.cpp:499） | u32 + f32×4 = 20B |
| 0x00ab5120 | `f3m_00ab5120::Controller::FUN_00ab5120`（f3blk_00aa0000_o2.cpp:12092） | u16 count = 2B |
| 0x00abf7a0 | `FUN_00c1fca0_cls::LoadCylinderEmitter`（nipsyscylinderemitter.cpp:170） | f32×2 = 8B |
| 0x00abfb90 | `PSysSphereEmitter::FUN_00c20080`（nipsyssphereemitter.cpp:162） | f32 = 4B |
| 0x00abff30 | `FUN_00c20440_cls::FUN_00c20440`（nipsysboxemitter.cpp:180） | f32×3 = 12B |
| 0x00ac3120 | `S_00c236b0_Obj::LoadFromStream`（nipsysgravitymodifier.cpp:358、NiPSysGravityModifier） | 12B + バージョン条件で +8B / +4B |
| 0x00ac4d90 | `S00c25340_Data::FUN_00c25340`（nipsysdata_o2_variant.cpp:698、NiPSysData） | バージョン・事前状態依存の可変長（u8、f32×N、u16×2 等） |
| 0x00ac5a20 | `FUN_00c26410_cls::FUN_00c26410`（bsstrippsysdata.cpp:1088、BSStripPSysData） | u16 + f32 + f32 + u8 = 11B（+ 基底依存の割当ループ） |
| 0x00ac64b0 | `FUN_00a57130_shell::FUN_00a57130`（nipsysmodifierctlr.cpp:61、NiPSysModifierCtlr） | 本体固有のバイト読取りなし（基底 + SerializeString、共にスタブ） |
| 0x00acaa80 | `FUN_00c2a610_cls::LoadGrowFadeModifier`（nipsysgrowfademodifier.cpp:161） | f32+u16+f32+u16+f32 = 16B |
| 0x00acc980 | `FUN_00c2c4f0_cls::FUN_00c2c4f0`（nipsysdragmodifier.cpp:175、NiPSysDragModifier） | f32×3 = 12B（+ NiStream vtable スロット12 呼出） |
| 0x00ace810 | `BC2E370Emitter::FUN_00c2e370`（nipsysboundupdatemodifier.cpp:334） | u16 = 2B |
| 0x00acefe0 | `BombLoader::FUN_00c2eb80`（nipsysbombmodifier.cpp:418、NiPSysBombModifier） | f32×2 + u32 enum×2 = 16B |
| 0x00acf660 | `NiPSysAgeDeathModifier_c2f200::FUN_00c2f200`（nipsysagedeathmodifier.cpp:543） | u8 = 1B |
| 0x00ac8530 | `NiPSysSphericalCollider::FUN_00c28070`（nipsyssphericalcollider.cpp、NiPSysSphericalCollider） | バージョン条件付き f32（旧版は 0B） |
| 0x00ac8580 | `SphericalColliderReader::ReadSphericalCollider`（nipsyssphericalcollider.cpp:370） | f32 = 4B（+ NiStream vtable スロット12 `ReadObject` 呼出） |

内訳: パーティクル系ユニット由来が 14 行、それ以外（nianimation / nimain / f3staging 由来だが
移植先が `fo3_nif/src/blocks/particles.rs` のため 46 に混入）が 7 行。

### LoadBinary でない 25 行

Update 系 13（0x00ac0bc0, 0x00b28f90, 0x00b29e00, 0x00ac1b20, 0x00ac25f0, 0x00ac90a0,
0x00ac97f0, 0x00acd7d0, 0x00acead0, 0x00acf470, 0x00ad1cf0, 0x00aaa910, 0x00ab9060）、
生成系（行列引数＋rand）2（0x00abf550, 0x00abfcc0）、IsEqual 系 3（0x00ac0f70, 0x00ac4840,
0x00ac52d0）、Clone 系 2（0x00ac4d30, 0x00ac59c0）、衝突判定・応答 2（0x00ac7fb0, 0x00ac8280）、
回転割当（Update 系）1（0x00ac0cb0）、スケール計算 1（0x00aca800）、
グローバル状態読取り 1（0x00b27590）。これらはバイトストリームではなく
「オブジェクト状態＋スカラ引数（＋乱数シード）」のフィクスチャが要る別クラスで、
本 TSV では「その他」に分類し理由を各行に書いた。

## 2. 任務2: 正典側のストリーム界面

### 共通の実読取り経路（全行に共通する骨格）

各ユニットのローカル定義（スタンドイン構造体）が示す形は一貫している:

- `NiStream` 本体は大きな構造体で、末尾寄りフィールドに基底ストリームへのポインタを持つ。
  オフセットはユニットごとに **+0x24C**（例: nitimecontroller.h の `m_pUnderlyingStream`、
  nipsysgravitymodifier.cpp の `S_00c236b0_Stream`、f3blk_00aa0000_o2.cpp の `m_pkIstr`）か
  **+0x250**（例: nipsyssphereemitter.cpp の `GameStream::input`、bssegmentedtrishape.cpp の
  `owner+0x250`、nipsyssphericalcollider.cpp の `StreamView::Input()`）。
- 基底ストリーム（NiBinaryStream 相当）の読取り関数ポインタの型は全行共通で

  ```cpp
  unsigned int (__cdecl *m_pfnRead)(NiBinaryStream* pkThis, void* pvBuffer,
      unsigned int uiBytes, unsigned int* puiComponentSizes, unsigned int uiNumComponents);
  ```

  引数は (1) 基底ストリーム自身、(2) 書込み先バッファ、(3) 総バイト数、
  (4) 要素サイズ配列へのポインタ、(5) 要素数。**戻り値は実際に読んだバイト数**で、
  呼出側はそれを位置カウンタ（`m_uiStreamFlags` / `absolutePosition` / `position` /
  `bytesRead` / `m_uiPos`）に加算する。本解析の対象関数では常に
  `uiNumComponents = 1`、要素サイズ = `sizeof(T)` で呼ばれていた。
- 関数ポインタの格納オフセットはユニットのスタンドイン定義ごとに違う
  （+0x08 の例: nipsyssphericalcollider.cpp の `NiBinaryStream::_8`、
  +0x0C の例: nipsyscylinderemitter.cpp の `CylinderEmitterBinaryStreamView::read`、
  nipsysbombmodifier.cpp の `BinaryInput::read`、nipsyssphereemitter.cpp の `BinaryStream::read`）。
  フィクスチャ構築はユニットごとの構造体レイアウトに従う必要があり、一律のオフセットでは作れない。
- 本体内のヘルパ（`Load<T>` テンプレート、`ReadBinaryValue`、`BinaryRead`、`S_BinRead`、
  `ReadFloat`、`ReadScalar`、`ReadEnum`）は全てユニット内定義（inline/template）で、
  最終的に上記 `m_pfnRead` へ落ちる。`ReadEnum` は u32 一時変数へ読んでからキャスト
  （nipsysbombmodifier.cpp の `BinaryInput::ReadEnum`）、`ReadScalar` は総バイト数引数を
  実装側で 1 に固定して呼ぶ（nipsysagedeathmodifier.cpp の `NiBinaryStream_c2f200::ReadScalar`）。

### スタブ対象（未定義シンボル）になる呼出

対象関数のユニット内では宣言のみで定義が無いため、ハーネスの未定義シンボルとして
スタブ化されるもの: 基底クラスの LoadBinary / LoadStream 系
（例: `NiPSysVolumeEmitter::LoadBinary`, `NiParticlesData::LoadBinary`,
`NiPSysModifier::LoadBinary` 相当の `FUN_00c318b0` 等）、`ResetStreamState`、
`NiStream::SerializeString`（0x00ac64b0）、対象解決系
（0x008cd460 の `FUN_00a64620()` = NiBoolData* を返す、0x00ab5120 の
`stream->FUN_0082b5d0()` = int を返す）、NiPoint3 等メンバの LoadBinary
（0x00acefe0 の `axis.LoadBinary`、0x00ac3120 の `m_1C.FUN_00a59be0`）、
割当系（0x00ac4d90 の `_NiMalloc` / `operator new(g_memoryManager)`、
0x00ac5a20 の `FUN_00aa1070`）。これらはイベントとして記録でき、バイトは消費しない。
**注意**: 実物では基底 LoadBinary が前段のバイト列を消費する。ハーネスで基底を
スタブ化する限り、ケースのバイト列は「本体固有部分の列」として切り分けて供給する
設計になる（移植側も基底 read を含む全文を読むので、アダプタ側で基底分を
スキップするか、基底分も含めて正典側スタブの消費 0 と突き合わせるかの
どちらかが必要。これは量産側のケース設計事項として明記する）。

### スタブ化できない呼出（vtable 経由）2 件

- 0x00acc980（Drag）: `void** vt = *reinterpret_cast<void***>(&stream); vt[12](&stream, m_pParent)`
  — NiStream オブジェクト自身の vtable スロット 12 呼出。未定義シンボルではないので
  スタブ差し替えが効かない。フィクスチャ側で NiStream の先頭に偽 vtable を置き、
  スロット 12 にドライバ側関数を入れる必要がある。
- 0x00ac8580（SphericalColliderReader）: `StreamView::ReadObject`（vtable スロット 12、
  純粋仮想として宣言）も同種。本体では `reader.ReadObject(linkId())` と書かれ、
  引数はリンク ID フィールド（this+0x2c）の値渡し。その後 `Input()->ReadFloat` で 4B 読む。

### 関数テーブル経由 1 件

- 0x008b63b0（NiColorData）: 読んだ type 値で `DAT_011f3a98[unk10](pStream, unkc, n)` を
  引く（nicolordata.cpp:537 の本体、`DAT_011f3a98` は `extern void(__cdecl*[])(S_a3d410_Stream*, int, unsigned)`）。
  これはデータシンボル側の関数ポインタ配列であり、ハーネスではデータスタブのセルに
  実読取り関数（またはドライバ側の型別リーダ）のポインタを差し込まないと呼出自体が成立しない。

## 3. 任務3: 移植側の読取り界面

対象ファイル `vm-drafts/BASE/crates/fo3_nif/src/blocks/particles.rs`（1890 行）の
全 `read` 実装に共通する形:

- 型: `pub fn read<R: Read>(reader: &mut R) -> io::Result<Self>`。`R` は
  `std::io::Read` の任意実装で、実メソッドは `byteorder::ReadBytesExt` の
  `read_u8 / read_u16::<LittleEndian> / read_i32 / read_u32 / read_f32`。
  自前ヘルパは `read_bool`（u8 を読んで `!= 0`、同ファイル:14）と
  `read_refs`（i32×count、同ファイル:18）。
- 読取り単位はプリミティブ単位の前方順次読みのみ。シーク・巻戻し・長さプレフィクス
  一括読みは無い。途中で入力が切れると `io::Error` で即座に中断する（`?` 伝播）。
- 構造は再帰: 基底構造体の `read` を先に呼んでから固有フィールドを読む
  （例: `NiPSysBoxEmitter::read` = `NiPSysEmitterCore::read` → i32 → f32×3）。
  共通基底の消費量: `NiPSysModifier::read` = u32+u32+i32+bool = 13B、
  `NiTimeController::read` = i32+u16+f32×4+i32 = 26B、
  `NiPSysCollider::read` = f32+bool+bool+i32×4 = 22B。
- バージョン引数は無い。全て FO3 世代（BS202）固定形として書かれている。
  例外的に件数依存の可変長は `NiPSysData::read`（subtexture offsets 数 u16、
  256 は 0 件扱いの特例、同ファイル:1070）と `KeyGroup::read`（types.rs:
  num_keys u32 + interpolation u32 でキー形が変わる）、
  `BSSegmentedTriShape::read`（u32 件数 × 9B、同ファイル:1511）にある。
- 正典との読取り列の対応が本体レベルで確認できる例:
  GrowFade は固有部 16B が順序・幅とも一致（正典 `LoadGrowFadeModifier` vs
  `NiPSysGrowFadeModifier::read`）。BSStripPSysData の末尾 11B
  （u16+f32+f32+bool）も一致。一方 NiTimeController は正典が u32 flags＋f32×4 の
  20B なのに対し移植は前後に i32 リンク 2 つを挟み flags が u16 の 26B、
  NiPSysAgeDeathModifier は正典本体が 1B しか読まないのに対し移植は
  bool の後に i32 spawn_modifier を読む、など読取り列自体の差が複数行にある
  （これが台帳 MISMATCH の内実の一部かどうかは実行でしか確定しない。本解析では
  「列が違う」という事実のみを記録する）。

## 4. 任務4: フィクスチャ設計の結論

### 必要なフィクスチャ部品（全 21 行共通の土台）

1. **偽 NiBinaryStream オブジェクト**: 先頭ワード群＋所定オフセットに
   ドライバ側リーダ関数のポインタ（`m_pfnRead` 形）を置いたメモリブロック。
   リーダは (バッファ, 総バイト数) に対してケースのバイト列を現在位置から
   コピーし、読んだバイト数を返す。要素サイズ配列と要素数は、本解析の範囲では
   常に (sizeof(T), 1) だったので、単なる順次コピーで足りる。
2. **偽 NiStream オブジェクト**: ユニットごとのレイアウトで、基底ストリーム
   ポインタ（+0x24C または +0x250）に 1. を指す値を置く。行によっては追加で
   バージョンフィールド（+0xD8 の `m_uiNifVersion`/`m_uiFileVersion`、
   +0x04 の `m_uiUserVersion`、ヘッダ内 `uiVersion`）と、
   0x00849070 では +0x284 の `m_usOldFlags` 事前値が要る。
3. **対象オブジェクト（this）の初期状態**: 大半の行は「フィールドへ上書きするだけ」
   なのでゼロ初期化で足りるが、0x00ac4d90 / 0x00ac5a20 は基底スタブが設定するはずの
   フィールド（`m_usVertices`, `m_pkRotations` の有無、`m_08`, `m_80`）を
   事前に置く必要があり、0x00851e50 は owner 内のエントリ配列領域が要る。
4. **スタブ戻り値の制御**: 割当系スタブ（`_NiMalloc` 等）は書込み可能な
   アリーナ領域を返すこと、対象解決系スタブ（0x008cd460 の `FUN_00a64620`）は
   NiPointer 代入が参照カウント操作を行うため NULL か偽オブジェクトを返すこと。

### 「単なる順次バイト列で足りるか」への答え

- **11 行は足りる**（TSV の「順次バイト列フィクスチャで実行可能見込み」）。
  本体固有の読取りが固定長・順次で、ケースは (a) 本体固有バイト列、
  (b) 上記 1+2 の定型フィクスチャ、だけで決まる。読取りサイズ列の事前計算は不要
  （呼出ごとに sizeof(T) が決まっているため、生成器はフィールド列を連結するだけ）。
- **10 行はバイト列だけでは決まらない**（「追加の状態構築が必要」）。理由の内訳:
  バージョンフィールドで読取り量が変わる 4 行（0x00849070, 0x00ac3120,
  0x00ac8530、それに複合要因の 0x00ac4d90）、vtable スロット 12 の偽 vtable が要る
  2 行（0x00acc980, 0x00ac8580）、関数テーブルへの実関数差し込みが要る 1 行
  （0x008b63b0）、this / owner の事前状態と割当スタブ領域が要る 3 行
  （0x00851e50, 0x00ac5a20, 0x00ac4d90）、スタブ戻りポインタの制御が要る 1 行
  （0x008cd460。0x00ac4d90 と重複する行があるため合計は 10）。
  この群では、ケースごとに「バージョンフィールド値・事前状態・期待読取りサイズ列」を
  セットで生成する事前計算が要る。特に 0x00ac4d90 は読取り列が
  (NifVersion, header uiVersion, m_usVertices, hasRotations) の組合せで変わるため、
  サイズ列の事前計算なしにバイト列を組み立てられない。
- **自動生成可能性**: 11 行の A 群は、フィールド列の定義（TSV の stream_interface 欄）
  からバイト列生成器を機械生成できる。B 群も、バージョン値と事前状態をケース
  パラメータとして外から与えれば生成は自動化できるが、パラメータ空間の設計
  （どのバージョン組合せをケースにするか）は人手の判断が残る。
  0x008b63b0 は type 値ごとのキー読取り関数の実体が本ユニット外にあるため、
  その実体（または型別リーダの仕様）が揃うまで自動生成の対象外とするのが安全。

### 移植側との突き合わせ方（設計上の注意）

移植側 `read` は基底込みの全文を 1 本の `Read` から読む。正典側は基底が
スタブ化され本体固有分しか消費しない。したがって同一バイト列を両側に流すには、
正典側ドライバで「基底スタブが消費したことにするプレフィクス」を読み飛ばすか、
移植側アダプタで基底分を先に消費してから対象 read を呼ぶ分割が要る。
分割点は行ごとに TSV の port_reader 欄（基底 read と固有フィールドの境界）から取れる。

## 5. 任務5: 分類サマリ

| 分類 | 行数 | VA |
|---|---|---|
| 順次バイト列フィクスチャで実行可能見込み | 11 | 0x008381d0, 0x00864470, 0x00ab5120, 0x00abf7a0, 0x00abfb90, 0x00abff30, 0x00ac64b0, 0x00acaa80, 0x00ace810, 0x00acefe0, 0x00acf660 |
| 追加の状態構築が必要 | 10 | 0x00849070, 0x00851e50, 0x008b63b0, 0x008cd460, 0x00ac3120, 0x00ac4d90, 0x00ac5a20, 0x00ac8530, 0x00ac8580, 0x00acc980 |
| その他（LoadBinary ではない） | 25 | TSV 参照（Update/IsEqual/Clone/生成/衝突/計算/状態読取り） |

成果物: 本ファイルと `loadbinary_rows.tsv`（46 行全件、列:
va / gt / unit / canon_fn / port_file / port_fn / is_loadbinary /
stream_interface / port_reader / fixture_class / fixture_notes）。

## 6. 本解析の限界

- 基底 LoadBinary 群と SerializeString、NiPoint3 系メンバ読取りの実消費量は、
  対象ユニット内に定義が無いため本解析では確定していない（スタブとして
  観測される前提で分類した）。実消費量が必要になったら、それらが定義される
  ユニット側の解析が別途要る。
- located の対応自体が近似の行がある（例: 0x00ac64b0 は移植側に専用 read が無く
  最も近い構造体で代用、0x00ab5120 は専用 read を同定できなかった）。
  試作報告 §4 が指摘する索引側の課題と同種で、本解析は located の対応を
  前提として分類している。
- 実行はしていない。分類は全て正典・移植両本体の静的読解に基づく。

# S2-INV-07 — niparticleinfo.cpp の2件ホールド（G072:421 ctor / G072:423 LoadBinary）のバイナリ証明

- レーン: INV-07（READ-ONLY 調査、コード変更なし、台帳フリップなし）
- 日時: 2026-12-07 18:19–18:21 JST
- 対象: canon file `src/gamebryo2.2/corelibs/niparticle/niparticleinfo.cpp`（ledger chunk G072）
  - Q1: row 421, VA `00ad16b0` ctor — グローバル既定点 `0x0108ec68` の初期値
  - Q2: row 423, VA `00ad1770` LoadBinary — 点ロード callee の実体と読み取り挙動
- 先行記録: VV-39（`S2-VV-39-STATUS.md`）が上記2行をホールド。手法は INV-03/04/05/06 の先例に従う。

## バイナリ同一性

- 使用コピー（VM 側）: `~/workspace/openfallout3/playercam-work/Fallout3.exe`
  - Length 15,038,976、SHA-256 `03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107`（本レーンで再測）
- PC 原典でも再確認（`ssh-pc.sh` 経由、読み取り専用 PowerShell `Get-FileHash`）:
  `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe` の SHA-256 =
  `03CF5ADA02FCF789FCF4639E05127D545FF3F69363B926709B8F0C3F8AD29107`（同一、INV-03〜06 とも一致）。

## PE レイアウト（実測、PE offset 0x118、8 sections、image base 0x00400000）

| section | RVA | VirtualSize | SizeOfRawData | PointerToRawData |
|---|---|---|---|---|
| .text | 0x00001000 | 0x009995FD | 0x00999600 | 0x00000400 |
| .rdata | 0x0099B000 | 0x001AA67C | 0x001AA800 | 0x00999A00 |
| .data | 0x00B46000 | 0x0023579C | 0x00126800 | 0x00B44200 |
| .tls | 0x00D7C000 | 0x000002A9 | 0x00000400 | 0x00C6AA00 |
| CONST | 0x00D7D000 | 0x0000001F | 0x00000200 | 0x00C6AE00 |
| .rsrc | 0x00D7E000 | 0x000EBB2C | 0x000EBC00 | 0x00C6B000 |
| .reloc | 0x00E6A000 | 0x00100A62 | 0x00100C00 | 0x00D56C00 |
| .code… | 0x00F6B000 | 0x00001000 | 0x00000200 | 0x00E57800 |

変換式: `fileOffset = PointerToRawData + (VA − 0x400000 − sectionRVA)`。

---

## QUESTION 1 — ctor（VA 00ad16b0）がコピーするグローバル既定点の値

### 結論: 証明できた（PROVEN）— 既定点は (0.0f, 0.0f, 0.0f)

グローバルは専用の `.bss` セクションではなく `.data` セクション内にあるが、そのアドレスは
`.data` の **raw data の範囲外（VirtualSize のみで覆われる末尾領域）** に落ちるため、
ロード時にゼロフィルされることがセクションヘッダから証明できる。推測ではなく PE 構造上の帰結である。

### 証拠

1. **ctor の機械語が参照する実アドレス**（objdump 逆アセンブル、関数 VA `0x00ad16b0`、file offset `0x6D0AB0`、
   units.json でも同ユニット `niparticleinfo.cpp` の `??0FUN_00c31e50_cls@@QAE@XZ` @ `0x00ad16b0`、size 50 と一致）:

```
00ad16b0: fldz
00ad16b2: mov  eax, ecx
00ad16b4: mov  ecx, [0x0108ec68]     ; m_kValue.x のコピー元
00ad16ba: mov  [eax], ecx
00ad16bc: mov  edx, [0x0108ec6c]     ; m_kValue.y
00ad16c2: mov  [eax+4], edx
00ad16c5: mov  ecx, [0x0108ec70]     ; m_kValue.z
00ad16cb: fsts [eax+0xc]             ; m_fXValue = 0.0f (fldz)
00ad16ce: mov  [eax+8], ecx
00ad16d1: fsts [eax+0x10]            ; m_fYValue = 0.0f
00ad16d4: xor  ecx, ecx
00ad16d6: fstps [eax+0x14]           ; m_fZValue = 0.0f
00ad16d9: mov  [eax+0x18], cx        ; m_usFirstValue = 0
00ad16dd: mov  [eax+0x1a], cx        ; m_usSecondValue = 0
00ad16e1: ret
```

   canon の `DAT_011f426c`（Ghidra 表記）に対応する実 VA は、機械語の絶対参照が示す通り
   **`0x0108ec68`** であり、x/y/z の3要素は `0x0108ec68 / 0x0108ec6c / 0x0108ec70` から
   4バイトずつコピーされる。台帳トレースの他の要素（3 float = 0.0f、2 ushort = 0）も機械語と一致。

2. **セクション判定**: VA `0x0108ec68` → RVA `0xC8EC68`。`.data`（RVA `0xB46000`）内、
   セクション内オフセット = `0x148C68`。
   - `.data` の `SizeOfRawData = 0x126800` → raw data が覆うのはセクション内オフセット `0x000000–0x1267FF` のみ。
   - `.data` の `VirtualSize = 0x23579C` → 仮想イメージ上はオフセット `0x23579B` まで存在。
   - 対象オフセット `0x148C68` は `0x126800` 以上 `0x23579C` 未満、すなわち **raw data の末尾より
     `0x22468` バイト先** にあり、ファイル内に対応バイトを持たない。
   - y/z の `0x148C6C` / `0x148C70` も同じ領域内。
   - PE ローダは VirtualSize > SizeOfRawData の部分をゼロで埋める（PE 仕様上の保証動作）ため、
     この12バイトはロード時点で全て `0x00` であることが証明される。

3. **（注意）ファイルオフセット `0xC8CE68` のバイトは証拠にならない**:
   単純な変換式で得られる file offset `0xC8CE68` にあるバイト（`00 E2 86 60 7C BA B2 5C 66 0B 0C E3 …`）は
   別セクションの raw 領域を誤って読んだもので、このグローバルの格納値ではない。
   上記2の通り、このアドレスにはファイル側の格納バイト自体が存在しない（ゼロフィル領域）。
   したがって「.data の raw バイトを float として読む」という手順はこのアドレスには適用できず、
   正しい証明はセクションヘッダの VirtualSize / SizeOfRawData 比較によるものである。

4. **デコード結果**: 12バイト全て `0x00` → float32 ×3 = **0.0f, 0.0f, 0.0f**。
   よって ctor が m_kValue にコピーする既定点は (0, 0, 0) で確定する
   （VV-39 が禁じた「仮定としての (0,0,0)」ではなく、バイナリ構造からの証明）。

---

## QUESTION 2 — LoadBinary（VA 00ad1770）の点ロード callee の実体と挙動

### 結論: 証明できた（PROVEN）— callee は VA 0x00823eb0 で、x/y/z 順に3回の4バイト読みを行う

### callee の同定

- LoadBinary 本体（VA `0x00ad1770`、file offset `0x6D0B70`、units.json size 222 と一致）の機械語:
  - `00ad177e: call 0x00823eb0` — 第1引数として stream（`[esp+0x1c]`）を push し、`ecx = this`（= `m_kValue` の点）
    で呼ぶ。canon の `m_kValue.LoadBinary(kStream)` に対応。
  - `00ad1783: cmp dword [esi+0xd8], 0x0a030005 / jae` — バージョンゲート（canon の
    `GetFileVersion() < 0x0a030005`、フィールドオフセット +0xD8 は canon の C31F10Stream レイアウトと一致）。
  - `00ad1794: call 0x00823eb0` — ゲート内、`ecx = lea [esp+0x14]`（ローカル点 kRotationAxis）で同じ callee を呼ぶ。
  - その後の float×3 / ushort×2 の読みは本体にインライン展開された stream 要素ロード
    （基底 stream `[esi+0x24c]` の関数ポインタ `[+8]` を、サイズ 4/4/4/2/2、count 1 で呼ぶ）であり、
    台帳トレース・VV-39 の確認済み要素と一致。
- **callee = VA `0x00823eb0`**。units.json ではユニット `src/gamebryo2.2/corelibs/nimain/nipoint3.cpp` 内の
  `?LoadBinary@NiColor@@QAEXAAVNiStream@@@Z`、size **123**（`0x00823eb0–0x00823f2a`、逆アセンブルの
  `ret 4` 終端 `0x823f28` と一致）として登録されている。
  すなわち点（NiPoint3）と色（NiColor）はどちらも float×3 のレイアウトで、canon が保持するのは
  この1つの実体のみ（VV-39 の言う「nimain/nipoint3.cpp には類似の color load しかない」はこの関数を指す）。
  LoadBinary の2つの呼び出し箇所は両方ともこのアドレスを呼んでおり、点ロードの実体はこれ以外に存在しない。

### callee の機械語（VA 0x00823eb0、file offset 0x4232B0）— 読み取り挙動のバイト証拠

呼び出し規約は呼び出し側と同一パターン: 基底 stream = `[引数stream + 0x24c]`、読み取り関数ポインタ =
`[基底stream + 8]`、引数は (stream, dest, size=4, &sizeVar(=4), count=1) を push し、戻り値を
`[基底stream + 4]`（消費バイト数カウンタ）へ加算する。これは canon の
`C31F10BinaryStreamLoad(*kStream.m_pUnderlyingStream, &value)`（T=float、uiNumEls=1）の
インライン展開そのものである。

| # | 読み取り命令位置 | dest（アドレス証拠） | サイズ証拠 | 順序 |
|---|---|---|---|---|
| 1 | `0x823ec9: push 4` / `0x823ecb: push edi`（edi = ecx = this）/ `0x823ed5: call [ecx]`（関数ポインタ） | **this + 0（x）** | push 即値 `0x4`、sizeVar へも `movl $0x4, [esp+0x24]`、count は `push 1` | 1番目 |
| 2 | `0x823eea: push 4` / `0x823eec: lea eax, [edi+4]` / `0x823eef: push eax` / `0x823ef9: call [ecx]` | **this + 4（y）** | push 即値 `0x4`、sizeVar `movl $0x4, [esp+0x38]`、count `push 1` | 2番目 |
| 3 | `0x823f0e: push 4` / `0x823f10: add edi, 8` / `0x823f13: push edi` / `0x823f1d: call [eax]` | **this + 8（z）** | push 即値 `0x4`、sizeVar `movl $0x4, [esp+0x4c]`、count `push 1` | 3番目 |

- 3回とも他の読み取り・分岐・書き込みは間に存在しない（`0x823eb0–0x823f28` 全体を逆アセンブル済み）。
- 各読み取りの後に `add [esi+4], eax`（消費カウンタ加算）があり、canon の `BinaryRead` ラッパの
  `m_uiStreamFlags += read` に対応する副作用順序まで一致する。

### 判定

- callee `0x00823eb0` は **float を x（+0）→ y（+4）→ z（+8）の順に、4バイトずつ3回、
  stream 読み取りプリミティブ（基底 stream の関数ポインタ経由）で読む**。これはバイナリの機械語から
  直接証明された事実であり、VV-39 のホールド理由（「3× f32 x/y/z 読みは未証明の仮定」）は解消される。
- 本レーンは READ-ONLY のため台帳のフリップは行わない。再判定は親レーン側で。

## まとめ

| 問い | 結果 |
|---|---|
| Q1: グローバル既定点 `0x0108ec68` の値 | **証明済み: (0.0f, 0.0f, 0.0f)** — `.data` 内だが raw data 範囲外（オフセット 0x148C68 ≥ SizeOfRawData 0x126800、< VirtualSize 0x23579C）のためロード時ゼロフィル |
| Q2: 点ロード callee の挙動 | **証明済み** — callee = VA `0x00823eb0`（units.json: nipoint3.cpp の `?LoadBinary@NiColor@@QAEXAAVNiStream@@@Z`、size 123）、x/y/z 順に 4バイト読み ×3 を stream プリミティブ経由で実行 |

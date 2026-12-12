# S2-INV-06 — bsstrippsysdata.cpp GetViewerStrings (row 00ac5c50) 書式文字列の実バイト証明

Lane: INV-06 (read-only investigation). Date: 2026-12-07 (JST).
No code, ledger, or tree was edited; nothing was flipped. The canon exe was read as data only, never executed.
Method: INV-03 / INV-04 precedents (PC-side PowerShell byte reads via `ssh-pc.sh`, windowless, read-only;
local VM copy of the same exe used only for objdump disassembly after its SHA-256 was verified identical).

## 結論 (先に)

**証明できた。ただし前提が1つ違う: 関数 00ac5c50 自身が渡す文字列は `%` を含む書式テンプレートではない。**
関数が各フォーマットヘルパーへ渡すのは**ラベル文字列**であり、書式テンプレート (`%s = …`) はヘルパー内部の
定数である。両方を実バイトで取得したので、ポート下書きの `"m80 = {}"` 形式のラベル文言は原典と一致しない
ことが確定した (実際のラベルは下表)。CORR-02 の差し戻し理由 (テンプレート未検証) は本調査で解消できる。

### 関数が渡すラベル文字列 (実測)

| # | 原典名 | 実アドレス (VA) | ファイルオフセット | 実バイト (hex) | 文字列 | 対象フィールド | ヘルパー |
|---|---|---|---|---|---|---|---|
| 1 | `str_010be5ec` | `0x00e8d1bc` | `0xA8BBBC` (11058108) | `75 73 4D 61 78 50 6F 69 6E 74 43 6F 75 6E 74 00` | `"usMaxPointCount"` | m80 (u16, +0x80) | FUN_00a7d490 @ `0x00847ce0` |
| 2 | `str_010be5dc` | `0x00e8d1ac` | `0xA8BBAC` (11058092) | `66 53 74 61 72 74 43 61 70 53 69 7A 65 00` | `"fStartCapSize"` | m84 (f32, +0x84) | FUN_00a7d550 @ `0x00847dd0` |
| 3 | `str_010be5d0` | `0x00e8d1a0` | `0xA8BBA0` (11058080) | `66 45 6E 64 43 61 70 53 69 7A 65 00` | `"fEndCapSize"` | m88 (f32, +0x88) | FUN_00a7d550 @ `0x00847dd0` |
| 4 | `str_010be5c4` | `0x00e8d194` | `0xA8BB94` (11058068) | `62 44 6F 5A 50 72 65 50 61 73 73 00` | `"bDoZPrePass"` | m8c (u8/bool, +0x8c) | FUN_00a7d370 @ `0x00847b90` |

全て `.rdata` 内、NUL 終端あり (各文字列の直後が `00`)。空白・`%` 変換は一切含まれない。

### ヘルパー内部の書式テンプレート (実測) — 生成される最終文字列

| ヘルパー | テンプレート VA | 実バイト (hex) | テンプレート | 生成例 |
|---|---|---|---|---|
| FUN_00a7d330 @ `0x00847b50` (名前ヘッダ) | `0x00e235b0` | `2D 2D 2D 20 25 73 20 2D 2D 2D 00` | `"--- %s ---"` | `--- BSStripPSysData ---` (後述) |
| FUN_00a7d490 @ `0x00847ce0` (u16) | `0x00e235f0` | `25 73 20 3D 20 25 68 75 00` | `"%s = %hu"` | `usMaxPointCount = <u16>` |
| FUN_00a7d550 @ `0x00847dd0` (float) | `0x00e235fc` | `25 73 20 3D 20 25 67 00` | `"%s = %g"` | `fStartCapSize = <float>`, `fEndCapSize = <float>` |
| FUN_00a7d370 @ `0x00847b90` (bool, 真) | `0x00e235c8` | `25 73 20 3D 20 74 72 75 65 00` | `"%s = true"` | `bDoZPrePass = true` |
| FUN_00a7d370 @ `0x00847b90` (bool, 偽) | `0x00e235bc` | `25 73 20 3D 20 66 61 6C 73 65 00` | `"%s = false"` | `bDoZPrePass = false` |

**訂正事項 (台帳/RA-19 の記述と異なる点)**: m8c 用ヘルパー FUN_00a7d370 (`0x00847b90`) は
「unsigned-int ヘルパー」ではなく **bool ヘルパー**である。機械語が第2引数のバイトを 0 と比較し
(`80 7C 24 14 00` / `cmp byte ptr [esp+0x14], 0`)、非ゼロなら `"%s = true"`、ゼロなら `"%s = false"` を
sprintf 系 (`0x007ff7e0`) へ push する。台帳 canon_trace と RA-19 の "unsigned-int helper" 表記は
この点で原典と違う (ラベル文字列そのものには影響しない)。

## 1. バイナリ同一性 (PC 実測)

- File: `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe` (owner PC, read-only via ssh-pc.sh)
- Length = 15038976, FileVersion = 1.7.0.3, SHA-256 = `03CF5ADA02FCF789FCF4639E05127D545FF3F69363B926709B8F0C3F8AD29107`
  — INV-03 / INV-04 の値と完全一致。VM 側コピー (`playercam-work/Fallout3.exe`) も同一ハッシュ。
- PE (PowerShell で解析): PE offset `0x118`, 8 sections, image base `0x00400000`.
  `.text` RVA `0x1000` / RawPtr `0x400`; `.rdata` RVA `0x99B000` / VSize `0x1AA67C` / RawPtr `0x999A00`.
  変換式: `fileOffset = RawPtr + (VA − 0x400000 − sectionRVA)`。

## 2. 関数の実アドレスと機械語 (push 即値が決定的証拠)

- `f3_decomp/build/units.json` unit 1231 (`src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp`):
  function `0x00ac5c50`, size **338** bytes; symbols map が
  `_str_010be5ec → 0x00e8d1bc`, `_str_010be5dc → 0x00e8d1ac`, `_str_010be5d0 → 0x00e8d1a0`,
  `_str_010be5c4 → 0x00e8d194` を与える。
- 関数先頭ファイルオフセット = `0x6C5050` (7098448)。PC から読んだ 338 バイトと objdump 逆アセンブルが一致。
  ラベルを push する命令 (cdecl: 値を先に push、ラベルを後に push = 引数順は (label, value)):

```
00ac5c98: movzx ecx, word [edi+0x80]     ; m80
00ac5c9f: push  ecx
00ac5ca0: push  0x00e8d1bc               ; "usMaxPointCount"
00ac5ca5: call  0x00847ce0               ; FUN_00a7d490 (u16 helper)
00ac5cd8: fld   dword [edi+0x84]         ; m84 (f32 -> double 昇格して渡す)
00ac5ce2: push  0x00e8d1ac               ; "fStartCapSize"
00ac5ce7: call  0x00847dd0               ; FUN_00a7d550 (float helper)
00ac5d1a: fld   dword [edi+0x88]         ; m88
00ac5d24: push  0x00e8d1a0               ; "fEndCapSize"
00ac5d29: call  0x00847dd0               ; FUN_00a7d550
00ac5d64: push  0x00e8d194               ; "bDoZPrePass" (値は movzx edx, byte [edi+0x8c] を push)
00ac5d69: call  0x00847b90               ; FUN_00a7d370 (bool helper)
```

- push 即値 4 件は units.json の symbols map と**全件一致**。台帳/原典テキストの識別子名に埋め込まれた
  アドレス (`0x010be5ec` 等) は実アドレスではない (INV-04 と同じ罠): その VA の実バイトは
  `.data` の float データ (`44 A0 81 2A …` 等) で文字列ではないことを PC 読みで確認済み。
- 先行要素: `00ac5c5a: call 0x00ac5000` (基底 GetViewerStrings FUN_00c255b0) が最初、という台帳順序も一致。
- 各 Add は ArrHdr の Grow (`0x00555790`) / SetAt (`0x005b3880`) のインライン展開で、ヘルパー呼び出しごとに繰り返される。

## 3. ラベル文字列ブロックの周辺 (連続性チェック)

`0x00e8d194` から 64 バイトの実測 (PC):
`bDoZPrePass\0` `fEndCapSize\0` `fStartCapSize\0` `\0` (パディング) `usMaxPointCount\0` と連続して並ぶ
ラベルテーブルであり、4 文字列ともこの 1 ブロック内に収まる (メモリ上の並び順は呼び出し順とは異なる)。
オフセットずれで隣の文字列を拾った可能性は、各 push 即値が文字列先頭に正確に一致することで排除される。

## 4. 第1要素 (RTTI 名ヘッダ) について

- 機械語: `00ac5c5f: mov eax, ds:0x0116ec60` → `push eax` → `call 0x00847b50` (FUN_00a7d330)。
  このヘルパーは引数を `char*` として strlen ループで走査し、`"--- %s ---"` (`0x00e235b0`) で整形する。
- `0x0116ec60` は BSStripPSysData の RTTI オブジェクト (台帳 row 00c25ee0 が `RET &g_01202680` とするもの)。
  その第1 dword が名前ポインタであることは、静的初期化子 `0x00d833c0` が
  `push 0x00e8c0a8` / `push 0x0116ec50` (基底 RTTI) / `mov ecx, 0x0116ec60` / `call 0x007bb010` (RTTI ctor)
  という形でこのオブジェクトを名前引数 `0x00e8c0a8` 付きで構築することから裏付けられる。
- `0x00e8c0a8` の実バイト (PC 実測): `42 53 53 74 72 69 70 50 53 79 73 44 61 74 61 00` = **`"BSStripPSysData"`**
  (units.json symbol `??_C@_0BA@ENLCIICD@BSStripPSysData?$AA@ → 0x00e8c0a8` とも一致)。
  よって第1要素の生成文字列は `--- BSStripPSysData ---` である。
  (注: RTTI オブジェクト本体は .data の BSS 領域にあり初期値はファイルに存在しないため、
   この名前は「初期化子の引数」という経路で証明したもので、直接のポインタ読みではない。)

## 5. ヘルパー内部テンプレートの読み取り経路

各ヘルパーの逆アセンブルで push される定数アドレスを特定し、その VA のバイトを PC から読んだ:
- FUN_00a7d330 (`0x00847b50`): `push 0x00e235b0` → `"--- %s ---"`
- FUN_00a7d490 (`0x00847ce0`): 値を `movzx eax, word [esp+0x18]` で読み、`push 0x00e235f0` → `"%s = %hu"`
- FUN_00a7d550 (`0x00847dd0`): 値を `fld dword [esp+0x18]` → double 昇格し、`push 0x00e235fc` → `"%s = %g"`
- FUN_00a7d370 (`0x00847b90`): `cmp byte [esp+0x14], 0` で分岐し、`push 0x00e235c8` (`"%s = true"`) /
  `push 0x00e235bc` (`"%s = false"`)
いずれも sprintf 系関数 `0x007ff7e0` へ (buffer, size, format, label, value) の順で渡される。

## 結論の要約 (判定レーン向け)

- row 00ac5c50 の未検証点は解消した。原典の生成文字列は次の 5 件 (基底クラス分は基底行の担当):
  1. `--- BSStripPSysData ---`
  2. `usMaxPointCount = %hu` (m80, u16)
  3. `fStartCapSize = %g` (m84, f32)
  4. `fEndCapSize = %g` (m88, f32)
  5. `bDoZPrePass = true / false` (m8c, bool — 台帳の uint 表記は訂正が必要)
- ポート下書きの `"m80 = {}"` / `"m84 = {}"` 等のラベル文言は原典に存在しない。再判定・実装は判定/実装レーンの仕事であり、本レーンは台帳・コードに一切触れていない。

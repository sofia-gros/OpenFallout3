# S2-INV-08 — bsdistanttreeshader.cpp row 00b38710 (UpdateLighting) の2定数のバイナリ証明

- レーン: INV-08（READ-ONLY 調査、コード変更なし、台帳フリップなし）
- 日時: 2026-12-07 18:20–18:2x JST
- 対象: canon file `src/bsshader/bsdistanttreeshader.cpp`（ledger chunk G007）、row `00b38710`
  = `ZTree::UpdateLighting`
- 問い: VV-34 / VV-34F が HOLD とした2値 — (1) B9Point3 normalise（canon名 FUN_004a0c10）の
  閾値定数（台帳ラベル DAT_01017cf8）、(2) デフォルト色（台帳ラベル DAT_011a9bd0）— を
  原典 Fallout3.exe v1.7.0.3 のバイナリから証明または反証する。

## 結論: 両方とも証明できた（PROVEN）

| # | 定数 | 実VA | 値 |
|---|---|---|---|
| 1 | normalise 閾値（台帳 DAT_01017cf8） | `0x00DB88E0`（.rdata） | **float32 `0x358637BD` = 9.999999974752427e-07（≈ 1e-6f）** |
| 2 | デフォルト色（台帳 DAT_011a9bd0） | `0x00F73210`（.data） | **4×float32 = (0.0, 0.0, 0.0, 1.0)** |

台帳ラベルに埋め込まれたアドレス（`0x01017CF8` / `0x011A9BD0`）は両方とも実VAではない
（INV-05/06 と同じ罠。下記 §4 で実バイトによる反証あり）。

## 0. バイナリ同一性と PE レイアウト

- 使用コピー（VM側）: `~/workspace/openfallout3/playercam-work/Fallout3.exe`
  - SHA-256 `03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107`
    （課題指定のハッシュ、および INV-03/04/05 が原典と照合済みの値と一致）。
- **PC原典でも直接再確認**（`ssh-pc.sh` 経由、読み取り専用 PowerShell）:
  `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe` の SHA-256 =
  `03CF5ADA02FCF789FCF4639E05127D545FF3F69363B926709B8F0C3F8AD29107`（同一）、Length 15038976。
  下記の全バイト（閾値・色・両関数の先頭）を PC 原典からも読み、VM コピーと一致を確認した。
- PE（実測、INV-03/05 と一致）: image base `0x00400000`。
  `.text` VA `0x00401000` / RawPtr `0x400`; `.rdata` VA `0x00D9B000` / VSize `0x1AA67C` / RawPtr `0x999A00`
  （Characteristics 読み取り専用）; `.data` VA `0x00F46000` / VSize `0x23579C` / RawPtr `0xB44200` / RawSize `0x126800`。
  変換式: `fileOffset = RawPtr + (VA − sectionVA)`。

## 1. 問い1: normalise 閾値 = float32 1e-6f（PROVEN）

### 1a. 被呼び出し関数の同定

- canon staging `blk_00b80000_o2.cpp:20762` の `B9Point3::FUN_004a0c10()` 本体:
  `n = sqrt(x²+y²+z²); if (n > DAT_01017cf8) { inv=1/n; … } else { x=y=z=0 }`。
  同ファイル `:20252` の宣言は `extern const double DAT_01017cf8;` — **この型宣言は誤り**
  （バイナリは float32。§1c）。
- `units.json` で bsdistanttreeshader ユニット（unit 20）はこの関数を
  `?FUN_004a0c10@ZVec@@QAEXXZ → 0x00468D00` として import しており、実アドレスは **`0x00468D00`**。
  実装ユニット unit 150（`f3blk_00460000_o2.cpp`）にも `0x00468D00`、サイズ 128 バイトの関数として存在。
- UpdateLighting 本体（`0x00B38710`、881バイト）からの呼び出しも実測:
  `0x00B38964: call 0x00468D00`（light->unkF0 の3 dword をスタックに積んでから）。

### 1b. 機械語における閾値のロード箇所

被呼び出し関数 `0x00468D00` の逆アセンブル（objdump）:

```
00468d04: fld    DWORD PTR [esi+0x4]     ; y
00468d07: fld    DWORD PTR [esi]         ; x
00468d09: fld    DWORD PTR [esi+0x8]     ; z  → 二乗和を計算
00468d1c: fstp   DWORD PTR [esp+0x4]     ; length² を保存
00468d24: call   0x00BFF9A0              ; sqrt
00468d35: fld    DWORD PTR ds:0x00DB88E0 ; ★ 閾値ロード (D9 05 E0 88 DB 00 = FLD m32)
00468d3b: fld    DWORD PTR [esp+0x4]     ; length
00468d3f: fcom   st(1)                   ; length と閾値を比較
00468d45: test   ah,0x41
00468d48: jne    0x00468D71              ; 条件外 → fldz で x/y/z を全て 0 に
00468d4a: fld1 / fdivrp                  ; 逆数 1/length
00468d52–6b: 各成分に逆数を乗算して書き戻し
```

canon の計算トレース（guard → 逆数乗算 / else ゼロ化）と完全に対応する。

### 1c. 閾値そのもののバイト証拠

- ロードサイト: `0x00468D35`（FLD m32 — **単精度ロード**。よって定数は float32 であり、
  canon staging の `extern const double` 宣言は原典と異なる）。
- 実VA: **`0x00DB88E0`**、セクション **`.rdata`**、ファイルオフセット **`0x9B72E0`**
  （= 0x999A00 + (0xDB88E0 − 0xD9B000)）。
- 生バイト（4バイト、VM・PC両方で実測一致）: **`BD 37 86 35`**
- デコード: float32 ビット `0x358637BD` → **9.999999974752427e-07**（1e-6 の float32 最接近値）。
- 独立した裏付け（Source A）: `units.json` の symbols map に
  `__real@358637bd → 0x00DB88E0` が被呼び出し関数の実装ユニット unit 150
  （`f3blk_00460000_o2.cpp`）を含む多数のユニットに現れ、ビット列が実バイトと完全一致。
  同ユニットには型付きシンボル `?DAT_00db88e0@@3MA`（const float）も存在。
- 書き換えの不存在: `.rdata` は読み取り専用セクションであり、全 `.text` 走査でも
  `0x00DB88E0` への直接ストア命令は0件（参照はロードのみ51件）。実行時計算値ではない。

## 2. 問い2: デフォルト色 = (0.0, 0.0, 0.0, 1.0)、4×float32（PROVEN）

### 2a. 実VAの解決

- `units.json` unit 20（bsdistanttreeshader）の symbols:
  `?DAT_011a9bd0@@3UZColor@@A → 0x00F73210`。実VAは **`0x00F73210`**。
- 同一VAは他ユニットで `g_kDefaultColor`（skyshader）、`BLACK`（nicolorextradata の ColorA）、
  watershader では const（`@@B`）シンボルとして現れる — 「黒のデフォルト色」という役割と整合。

### 2b. 機械語における消費のされ方（レイアウトの根拠）

UpdateLighting（`0x00B38710`）はこのアドレスから **4 dword を連続ロード** し、
4成分ベクトルとしてコピーする。出現は3箇所、全て同じ形:

- 霧あり・start==end==0 の分岐: `0x00B387C4–0x00B387EC` —
  `[0xF73210]→[esi+0x94]`, `[0xF73214]→[esi+0x98]`, `[0xF73218]→[esi+0x9C]`, `[0xF7321C]→[esi+0xA0]`
  （canon `unk94 = DAT_011a9bd0` に対応）。
- モード15（DAT_011f91b8==15）の分岐: `0x00B388BE–0x00B38915` —
  同じ4 dword を `[esi+0xCC..0xD8]`（canon unkCC）と `[esi+0xBC..0xC8]`（canon unkBC）の両方へ。
- よってレイアウトは **4×float32（16バイト）** で確定（3成分ではない）。

### 2c. 色そのもののバイト証拠

- 実VA: **`0x00F73210`**、セクション **`.data`**、ファイルオフセット **`0xB71410`**
  （= 0xB44200 + (0xF73210 − 0xF46000)）。セクション内オフセット `0x2D210` は RawSize `0x126800`
  の範囲内であり、BSS（ファイルに存在しない領域）ではなく**ファイルに初期値を持つ**。
- 生バイト（16バイト、VM・PC両方で実測一致）:
  **`00 00 00 00 00 00 00 00 00 00 00 00 00 00 80 3F`**
- デコード（float32×4）: **(0.0, 0.0, 0.0, 1.0)** — 成分順はメモリ順そのまま
  （unk94/unkBC/unkCC の第1〜第4成分へ順にコピーされる）。
  隣接の次の4 dword（`0xF73220`〜）も全て `00 00 80 3F` = 1.0 が並ぶ定数ブロック内にある。
- 書き換えの不存在: 全 `.text` 走査で `0x00F73210–0x00F7321C` への直接ストア命令は0件。
  参照は全てロード（mov reg, ds:…）か、仮想呼び出しへアドレスを渡す push 2件
  （`0x0047C6BE`, `0x00659AE8` — 色ポインタを引数として渡す読み取り型の使用）のみ。
  静的初期化子による事前書き込みの形跡もない。

## 3. 判定（再判定レーン向け）

- row `00b38710` の HOLD 理由2件は両方とも解消できる:
  - normalise 閾値（seam input `normalise_threshold`）= **1e-6f**（float32 ビット `0x358637BD`、
    正確値 9.999999974752427e-07）。
  - デフォルト色（seam input の default colour）= **(0.0f, 0.0f, 0.0f, 1.0f)**（4×float32）。
- 副次的な台帳/canon 訂正事項: staging の宣言 `extern const double DAT_01017cf8` は型が誤りで、
  実体は **const float**（FLD m32 + `__real@358637bd` + `?DAT_00db88e0@@3MA` の三点が一致）。
  100%一致の観点では比較は float32 で行われる（x87 上では 80bit に拡張されるが、ロードされる
  定数自体は float32）。
- 本レーンは READ-ONLY のため台帳のフリップ・コード変更は一切行っていない。

## 4. 参考: 台帳ラベルの埋め込みアドレスの実バイト（反証）

- VA `0x01017CF8`（.data、file offset `0xC15EF8`）の実バイト:
  `70 F4 E3 00 00 00 00 00 …` — ポインタ様のデータであり float 閾値ではない。
- VA `0x011A9BD0` は `.rsrc` 内に落ち、実バイト `D0 64 74 31 9A 8F 16 A0 …` — 色データではない。
- どちらのアドレスも対象関数の機械語からは参照されていない。

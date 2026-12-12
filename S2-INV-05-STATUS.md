# S2-INV-05 — nimatrix3.cpp row 00823590 の半π定数のバイナリ証明

- レーン: INV-05（READ-ONLY 調査、コード変更なし、台帳フリップなし）
- 日時: 2026-12-07 18:14–18:16 JST
- 対象: canon file `src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp`（ledger chunk G071）、row `00823590`
  = `S_00a592c0_Matrix3::DecomposeToEulerAngles(float&, float&, float&) const`
- 問い: この関数が使う半π定数は、canon 内記述「1.5707964」の通りか。CORR-02（2026-12-07）が
  「バイナリのデータから証明されていない」として差し戻した件の原典証明。

## 結論: 証明できた（PROVEN）

**バイナリが使う定数は float32 `0x3FC90FDB` = 1.5707963705062866… であり、canon 記述「1.5707964f」と一致する。**
定数は float32（単精度）であり、double ではない。

## 証拠

### 1. 関数の同定（units.json）

- `f3_decomp/build/units.json` の `src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp` ユニット内:
  - `?DecomposeToEulerAngles@S_00a592c0_Matrix3@@QBE_NAAM00@Z` — **アドレス `0x00823590`、サイズ 318 バイト**
    （`0x00823590`–`0x008236CD`）。台帳 row 00823590 と一致。

### 2. バイナリ同一性

- 使用コピー（VM 側）: `~/workspace/openfallout3/playercam-work/Fallout3.exe`
  - Length 15,038,976、SHA-256 `03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107`
  - INV-03 / INV-04 が原典と照合済みのハッシュと一致。
- **PC 原典でも直接再確認**（`ssh-pc.sh` 経由、読み取り専用 PowerShell）:
  `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe` の SHA-256 =
  `03CF5ADA02FCF789FCF4639E05127D545FF3F69363B926709B8F0C3F8AD29107`（同一）。
  下記ファイルオフセット `0xB70770` の 8 バイトも PC 原典で `DB 0F C9 3F 00 00 80 3F` と一致を確認。
  関数先頭（file offset `0x422990`）の 16 バイト `51 56 8B F1 D9 46 08 D9 5C 24 04 D9 44 24 04 DC` も一致。

### 3. PE レイアウト（実測、image base `0x00400000`、INV-03/04 と一致）

| section | RVA | VirtualSize | PointerToRawData |
|---|---|---|---|
| .text | 0x00001000 | 0x009995FD | 0x00000400 |
| .rdata | 0x0099B000 | 0x001AA67C | 0x00999A00 |
| .data | 0x00B46000 | 0x0023579C | 0x00B44200 |

変換式: `fileOffset = PointerToRawData + (VA − 0x400000 − sectionRVA)`。

### 4. 機械語における定数の出現（objdump 逆アセンブル、関数 0x00823590–）

ASin はこの関数にインライン展開されている。定数は **メモリ参照 `flds [0x00F72570]`** として現れる
（即値ではない）:

- `0x0082359F`: `fcoml [0x00DC0438]` — ASin 入力のクランプ判定（double 比較）。
  `0x00DC0438`（.rdata、file offset `0x9BEF38`）の 8 バイト = `00 00 00 00 00 00 F0 BF` = **double −1.0**。
- `0x008235A7`: `flds [0x00F72570]` — 範囲外のときに返すクランプ値としてロード。
- `0x008235BF`: `call 0x00C03200` — 本物の asin（CRT）。
- `0x008235D0`: `flds [0x00F72570]` — 再ロードされ x87 スタックに残り、そのまま
  Decompose 本体の比較 `IF(rfYAngle < DAT)` / `IF(rfYAngle > −DAT)` の境界値として使われる
  （`0x00823601` の `fcom %st(1)`、`0x00823610`–`0x00823612` の `fchs` + `fcompp`）。
- つまり台帳トレースの `DAT_011a9444` が指す実体は、実バイナリでは **VA `0x00F72570`** の
  float32 である（Ghidra 側のアドレス表記とは異なるが、参照箇所・役割はトレースと完全に対応）。
  なお実バイナリの VA `0x011A9444` は PE セクション表では `.rsrc` 内に落ち、コードからも
  参照されていない（関数 318 バイト内に `0x011A9444` への参照は存在しないことをバイト走査で確認）。

### 5. 定数そのもののバイト証拠

- 場所: VA **`0x00F72570`**、セクション **`.data`**、ファイルオフセット **`0xB70770`**
  （= 0xB44200 + (0xF72570 − 0x400000 − 0xB46000)）。
- 生バイト（4 バイト）: **`DB 0F C9 3F`**
- デコード: float32 ビット表現 `0x3FC90FDB` → **1.5707963705062866**（π/2 の float32 最接近値。
  10 進で丸めると 1.5707964 — canon 記述通り）。
- 隣接 dword（VA `0x00F72574`）= `00 00 80 3F` = float32 1.0f で、データ配置としても整合。
- double ではないことの確認: ロード命令が `flds`（単精度ロード）であり、8 バイトとして読むと
  後続の 1.0f と連結した無意味な値になる。計算トレース上も float として入る。

### 6. 副次確認（同ユニット `AcosClamped` @ 0x008227E0）

- 同じインライン・クランプ・パターンで、`flds [0x00E20764]`（.rdata、file offset `0xA1F164`）=
  `DB 0F 49 40` = float32 **π（3.1415927410125732）** を返す。定数配置のパターンの整合性を確認。

## 判定

- row 00823590 の半π定数は **float32 0x3FC90FDB（1.5707964f）で確定**。CORR-02 の差し戻し理由
  （未証明）は本調査のバイト証拠により解消される。
- 本レーンは READ-ONLY のため台帳のフリップは行わない。再フリップの判断は親レーン側で。

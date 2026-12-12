# S2-INV-04 — nipath.cpp SkipPathPrefix 接頭辞定数の実バイト証明 (ledger-G074, RA-37 hold 解除材料)

Lane: INV-04 (read-only investigation). Date: 2026-12-07 (JST).
No code, ledger, or tree was edited. The canon exe was read as data only, never executed.
Owner pre-authorization (2026-12-07 14:57 JST) applied; no execution-risk stop occurred.
Scratch (scripts): `~/workspace/openfallout3/inv-04-scratch/` (`pe_read.py`, `pe_read2.py`, `scan_refs.py`).

## 結論 (先に)

**証明できた。最終形の置き方は正しい:**

| 定数 (原典テキスト名) | 実アドレス (VA) | 実バイト | 文字列 | NUL |
|---|---|---|---|---|
| `str_010a2564` | `0x00e2c5d0` | `5c 5c 00` | `"\\"` (バックスラッシュ2文字) | あり (+2) |
| `DAT_01013444` | `0x00db4aa0` | `5c 00` | `"\"` (バックスラッシュ1文字) | あり (+1) |

- `str_010a2564` = `"\\"` は SkipPathPrefix の**第1分岐** (比較長 2、UNC 接頭辞) で使われる。
- `DAT_01013444` = `"\"` は**第2分岐** (比較長 1、単一ルート) で使われる。
- RA-37 が排除できなかった代替 ("//" と "/") は実バイトで**否定**された。
  バックスラッシュ形がバイナリ実測で確定したため、008a0360 / 008a0440 の hold 理由
  (定数中身の未証明) は消滅する。再判定は判定レーンの仕事であり、本レーンは台帳・コードに触れていない。

**重要な前提訂正**: 台帳/原典テキストの識別子名に埋め込まれたアドレス
(`0x010a2564` / `0x01013444`) は、リンク済みイメージにおける文字列データの実アドレスでは**ない**
(証拠は §4)。実アドレスは units.json のシンボルマップが与える `0x00e2c5d0` / `0x00db4aa0` であり、
SkipPathPrefix 自身の機械語がその2アドレスだけを push している (§5)。

---

## 1. バイナリ同一性チェック

- 使用コピー: `~/workspace/openfallout3/playercam-work/Fallout3.exe` (VM 側コピー、VV-30F 参照のもの)。
- Length = **15,038,976** — INV-03 値と一致。
- SHA-256 = `03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107`
  — INV-03 値 `03CF5ADA…AD29107` と完全一致 (小文字表記)。
- 念のため第2コピー `work/p3/Fallout3.exe` もハッシュし、同一値を得た。
- PE ヘッダを自前スクリプトで解析: PE offset `0x118`、signature `PE\0\0`、machine `0x014C`、
  8 sections、optional-header magic `0x10B` (PE32)、**image base `0x00400000`** — INV-03 と一致。

## 2. セクション表 (実測、VA は RVA 表記)

| section | VA(RVA) | VirtualSize | PointerToRawData | SizeOfRawData |
|---|---|---|---|---|
| .text | 0x00001000 | 0x009995FD | 0x00000400 | 0x00999600 |
| .rdata | 0x0099B000 | 0x001AA67C | 0x00999A00 | 0x001AA800 |
| .data | 0x00B46000 | 0x0023579C | 0x00B44200 | 0x00126800 |
| .tls | 0x00D7C000 | 0x000002A9 | 0x00C6AA00 | 0x00000400 |
| CONST | 0x00D7D000 | 0x0000001F | 0x00C6AE00 | 0x00000200 |
| .rsrc | 0x00D7E000 | 0x000EBB2C | 0x00C6B000 | 0x000EBC00 |
| .reloc | 0x00E6A000 | 0x00100A62 | 0x00D56C00 | 0x00100C00 |
| .code… | 0x00F6B000 | 0x00001000 | 0x00E57800 | 0x00000200 |

`.rdata` VA (絶対) = 0x400000 + 0x99B000 = `0x00D9B000` — INV-03 の値と一致。
変換式: `fileOffset = PointerToRawData + (VA − imageBase − sectionRVA)`。

## 3. units.json クロスチェック (`f3_decomp/build/units.json`)

- `"?
...[truncated 5333 chars]
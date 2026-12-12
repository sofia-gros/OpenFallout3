# S2-RA-43 — 独立再監査: nipath.cpp (ledger-G074) RA-37 hold 2行の再判定 + テストレッグ

対象ファイル: src/gamebryo2.2/corelibs/nisystem/nipath.cpp
判定対象: vm-drafts/vv-29f @ bfa7f03, module `crates/fo3_gamebryo_core/src/b016r_path.rs`
判定者≠実装者: RA-43 は当該コードを書いていない。
Owner pre-authorization (2026-12-07 14:57 JST) 適用。execution-risk 停止なし。

## 結論 (先に)

- **008a0360 RemoveParentDirSegments: PASS** (full pass、条件付きではない)
- **008a0440 BuildAbsolutePath: PASS** (full pass、継承 hold も消滅)
- **nipath.cpp は 4/4 merge-ready である。** 残り2行 (008a0290 / 008a0300) は
  VV-29F 判定で drafted のまま一致 = flip-ready のまま変わらず、本2行の PASS で
  ファイル単位の統合が可能になった。
- テストレッグ (RA-37 が実施できなかった分): **11 passed / 0 failed** — VV-29F の
  申告ベースライン 11/11 と一致 (今回は RA-43 の実測)。

台帳行は反転していない。コードは修正していない。push していない。

---

## 1. INV-04 証拠チェーンの自前検証 (決定的ポイント)

### 1a. バイナリ同一性 (自前 PE 解析で再導出)

- 使用コピー: `~/workspace/openfallout3/playercam-work/Fallout3.exe` (VM 側、読み取りのみ)。
- Length = 15,038,976。SHA-256 =
  `03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107`
  — INV-03 の `03CF5ADA…AD29107` と完全一致。
- 自前スクリプトで PE を解析: PE offset 0x118、PE32 (magic 0x10B)、8 sections、
  image base 0x00400000、`.rdata` RVA 0x99B000 / PointerToRawData 0x999A00
  — INV-03/INV-04 の値と一致。

### 1b. 2バイト位置の実測 (VA→file offset は自前変換)

| VA | file offset | 実バイト | 文字列 |
|---|---|---|---|
| 0x00e2c5d0 | 0xA2AFD0 (.rdata) | `5c 5c 00` | `"\\"` (バックスラッシュ2文字 + NUL) |
| 0x00db4aa0 | 0x9B34A0 (.rdata) | `5c 00` | `"\"` (バックスラッシュ1文字 + NUL) |

INV-04 の主張どおり。RA-37 が排除できなかった代替 "//" / "/" は実バイトで否定された。

### 1c. 識別子埋め込みアドレスは実アドレスでないことの確認

- 0x010a2564 / 0x01013444 を同じ変換で読むと `.data` 内の非文字列バイト
  (`1f be fe 9d…` / `01 00 00 00…`) であり、文字列ではない。INV-04 の前提訂正は正しい。

### 1d. units.json シンボルマップ (自前検索)

`f3_decomp/build/units.json` の symbols に:
- `?str_010a2564@@3PADA` → `0x00e2c5d0` (1件)
- `?DAT_01013444@@3PADA` → `0x00db4aa0` (1件)
- 補強: MSVC 文字列リテラルシンボル `??_C@_01KICIPPFI@?2?$AA@` → `0x00db4aa0` (8件)

### 1e. 分岐役割の対応 (原典テキストで確認)

`f3_decomp/src/gamebryo2.2/corelibs/nisystem/console/nipath_console.cpp` の
SkipPathPrefix (@fnv 0x00aa2c50):
- 第1分岐: `FUN_00aa1370(szPath, str_010a2564, 2) == 0` → `strchr(szPath+2, 0x5c)+1`
  (比較長 2、UNC)。→ 定数は `"\\"` (0x00e2c5d0 の実バイト) ✓
- 第2分岐: `FUN_00aa1370(szPath, DAT_01013444, 1) == 0` → `goto skip` で +1
  (比較長 1、単一ルート)。→ 定数は `"\"` (0x00db4aa0 の実バイト) ✓

### 1f. 機械語クロスプルーフ (自前で追加確認)

SkipPathPrefix 本体の機械語 (実 VA 0x008a0730 付近、`.text`) を直接読んだ:
- `6a 02 68 d0 c5 e2 00 56 e8…` = push 2; push 0x00e2c5d0; push path; call strncmp系
  → 一致時 `6a 5c 83 c6 02 56 e8…` = push 0x5c; push path+2; call strchr、`+1` して返す。
- 続いて `6a 01 68 a0 4a db 00 56 e8…` = push 1; push 0x00db4aa0; push path; call
  → 一致時は +1 経路へ。
- その後ドライブ分岐: toupper、`[path+1]==':'` (0x3a)、`(c-0x41) > 0x19` 判定、
  +2、`[path]==0x5c` なら +1 — 原典テキストと同一順序・同一定数。
- 0x00e2c5d0 の push はイメージ全体でこの1箇所だけ (0x8a0737)。

証拠チェーンはバイナリ実バイト・シンボルマップ・原典テキスト・機械語の4点で一致した。

### 注記: INV-04 STATUS ファイル自体の欠損

`S2-INV-04-STATUS.md` はディスク上で §3 冒頭で途切れており、末尾に切り捨て
マーカー文字列が埋め込まれた不完全な状態だった (§4–§6 が読めない)。
そのため本判定は INV-04 の本文ではなく、上記のとおり一次資料 (バイナリ、
units.json、原典テキスト、機械語) からの自前再導出のみに基づく。
結論は INV-04 の主張と一致するが、INV-04 ファイルの修復は別途必要
(本レーンは他レーンのファイルを編集しない)。

## 2. 最終形の定数確認 + RA-37 証明済み要素のドリフト確認

- vv-29f の HEAD = `bfa7f037693001994851d3586a9280a17935abe2`、作業ツリー clean
  — RA-37 判定時から不変 (ドリフトなし)。
- `skip_path_prefix_len` (b016r_path.rs):
  - 第1分岐: `len >= 2 && path[0] == b'\\' && path[1] == b'\\'` → 位置2以降で最初の
    `'\\'` の次を返す。定数 `"\\"` = 証明済みバイト列と一致し、分岐も正しい側 ✓
    ('\\' が無い場合は末尾を返す — 原典 UB の安全な代用、対象外。RA-37 記録どおり)
  - 第2分岐: `len >= 1 && path[0] == b'\\'` → 1 を返す。定数 `"\"` = 証明済み
    バイト列と一致し、分岐も正しい側 ✓
  - ドライブ分岐: `byte_at(1) != b':' || upper - b'A' > 0x19` → 0、+2 後に
    `'\\'` なら +1 — RA-37 証明済みのまま ✓
- RA-37 が証明した他要素も最終形に現行のまま存在することを目視確認:
  `is_relative_path` の述語順序・定数 25、`end` の1回計算 (`byte_strlen(path)+1`、
  ループ内再計算なし)、`path[found] = 0` を書いてから直前区切りを逆向き走査、
  区切りなし時の src = found+4 (無条件)、remaining > 0 のときだけ同回数コピー、
  remaining <= 0 で開始位置への NUL 書きなし、`build_absolute_path` の
  長さ取得順序・append 条件・total 式・溢れ契約 (空文字列化 + 0)・連結順序・
  callee 呼び出し・戻り値 strlen。
- 観察 (判定に影響しない): 同関数の doc コメントは定数を「分岐構造から一意に
  導かれる値」と書いたままである。今回バイナリ実測で証明されたため内容自体は
  正しいが、根拠の記述としては実測証明に更新するのが正確 — コメント文面のみの
  話であり計算トレースの要素ではないため PASS を妨げない。

## 3. テストレッグ (RA-43 実測)

- クローン: `~/workspace/openfallout3/vm-drafts/ra-43`
  (`git clone --local` from vv-29f、branch `nextwave-b016-rest-draft`、
  HEAD = bfa7f03、origin は GitHub URL に再設定、push していない)。
- 実行: `flock -w 1800 ~/workspace/.cargo-build.lock`、
  `CARGO_BUILD_JOBS=2`、private `CARGO_TARGET_DIR` (ra-43/target-ra43、実行後に削除済み)、
  cargo は `/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` を PATH 先頭。
- コマンド: `cargo test -p fo3_gamebryo_core b016r_path`
- 結果: **11 passed / 0 failed / 0 ignored** (1050 filtered out)。
  内訳には UNC 形式 (`parent_segments_after_unc_prefix`:
  `"\\\\srv\\a\\..\\b"` → `"\\\\srv\\b"`) と単一ルート形式
  (`parent_segments_after_root_prefix`: `"\\a\\..\\b"` → `"\\b"`) が含まれ、
  今回証明された定数に依存する経路が実際に緑であることも確認した。
- VV-29F 申告ベースライン 11/11 と一致。FULLTEST は回していない (オーナー停止指示)。

## 4. 行別判定

### 008a0360 RemoveParentDirSegments — PASS
RA-37 が証明した全要素が不変の最終形に残り、唯一の未証明要素だった
SkipPathPrefix 接頭辞定数はバイナリ実測で `"\\"` / `"\"` と確定し、
最終形の置き方 (第1分岐=2文字 UNC、第2分岐=1文字ルート) と一致した。
未証明要素は残っていない。hold 理由は消滅。

### 008a0440 BuildAbsolutePath — PASS
自前要素は RA-37 証明どおり全て一致。継承 hold の発生源 (callee の定数) が
証明されたため継承も消滅。未証明要素は残っていない。

## 5. 結論

- 008a0360: **PASS**
- 008a0440: **PASS**
- **nipath.cpp は 4/4 merge-ready** (008a0290 / 008a0300 は flip-ready のまま、
  本2行が PASS となりファイル単位の統合が可能)。
- 台帳反転・コード修正・push はいずれもしていない (判定レーンの範囲外)。

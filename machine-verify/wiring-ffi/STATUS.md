# wiring-ffi レーン STATUS（2026-12-10 実測）

担当: 配線機構のうち「スロット別 FFI の機械生成」（ASSEMBLY-REPORT §2 項目3）。
統合先ツリー（PC の openfo3-body32）は直接編集していない。統合は統合レーンが行う。

## 成果物

- 生成器（VM: `~/workspace/openfallout3/machine-verify/wiring-ffi/`）
  - `sigdecode.py` — MSVC マングル名の構造デコーダ（呼出規約・型 AST・後方参照）
  - `extract_targets.py` — 生成対象母集団と外部直接参照の抽出
  - `gen_ffi.py` — 振り分け表＋FFI 型の生成器
  - `verify_conv.py` — 呼出規約の実証（実 exe の ret 即値との照合）
- 生成クレート `fo3-wiring-ffi`（依存なし、edition 2021）
  - VM: `wiring-ffi/crate/`（`src/dispatch.rs` + `dispatch_data_0..4.rs`、`src/ffi_00..08.rs`、`src/lib.rs`）
  - PC: `A:\Project\openfo3-wiring-ffi\crate`（単体検証用コピー。統合ツリーとは別）

## 実測値

### 振り分け表（dispatch）

- 総エントリ: **24,945**
  - GENERATED（gen8 生成済み）: 732
  - RUST_LEDGER（台帳合格の手書き Rust）: 3,113
  - RETAINED（原典機械語保持）: 14,491（T1 237 / T2 13,676 / T3 578）
  - COMPAT（互換スタブ行き）: 6,609
- 背骨 fo3_spine 112 VA の内訳: RUST_LEDGER 41 / RETAINED 55 / COMPAT 16 / GENERATED 0

### FFI 型生成

- FFI 対象スロット（RETAINED + COMPAT）: **21,100**
- 生成成功: **16,568**（関数開始点＋シンボルがある対象では 16,568 / 17,149 = **96.6%**）
- 生成失敗 4,532 の内訳:
  - not_a_function_start 3,612（振り分け専用エントリ。関数実体がない）
  - aggregate_param 580（値渡し集約型パラメータ。サイズ情報源が未整備のため保留）
  - start_known_no_symbol 285
  - no_symbol 54
  - member_pointer 1
  - decode_fail 0 / unsupported_convention 0 / varargs_non_cdecl 0

### デコーダ（sigdecode.py）

- コーパス全数（units.json の 63,681 関数）で復号成功 **63,550 = 99.794%**
- 失敗は 131 件のみで、全て `@FUN_…@16` 形式の非マングル文字列（シンボルではない）
- 型後方参照テーブルの規則を実証で確定:
  - テーブルは引数リスト専用（戻り値の型は含めない）
  - 登録されるのは符号化 2 文字以上の型のみ（`_N` 等は登録、1 文字基本型は不登録）
  - 通常の複合型は符号化開始時点でスロットを取る（`PAX` の後方参照 = void*）
  - 関数ポインタ型 (P6/Q6) とメンバ関数ポインタ型 (P8) は符号化を読み終えた後にスロットを取る
  - 原典ソースの実署名 7 件（InitTile、List::FUN_0062e600、BuildCachePath、ParticleUpdater ほか）と全件一致

### 呼出規約の実証（verify_conv.py）

- 復号した署名から予測した「呼び出し側が戻り時に除去するスタック量」と、実 Fallout3.exe の `ret` 即値を照合
- **11 グループ全てで判定サンプル 2,467 件が 100% 一致**（不一致 0）
- 実証で確定した規則:
  - 規約表: A/B = __cdecl、C/D = __pascal（Rust 非対応。ただし FFI 対象には 0 件）、E/F = __thiscall、G/H = __stdcall、I/J = __fastcall
  - 値渡し集約型の戻り値は隠し sret パラメータ（スタック +4、`this` の直後に挿入。FFI 戻り型は sret ポインタとして表現する）
  - __stdcall のメソッドは `this` をスタックに載せる（+4）
  - __fastcall は [this?] + [sret?] + 引数の順で ECX/EDX に先行 2 個（4 バイト以下）まで載る

### ビルド確認（PC、単体）

- `cargo build --target i686-pc-windows-msvc`（CARGO_TARGET_DIR は私有）: **成功、1.48 秒、警告 0**
  - デコーダ修正前は誤った `()` パラメータ由来の FFI 安全性警告が 601 件あったが、後方参照規則の修正で消滅した

## 入力スナップショットの注意

- 入力（`inputs/residue_pc.tsv`、`inputs/results_pc.jsonl`）は PC の gen8 全数実行が進行中に取得したスナップショット。生成器は決定的で再実行可能なので、gen8 完了後に `gen_ffi.py` を再実行すれば GENERATED 件数が最新化される。

## 次の課題（このレーンの範囲外・引き継ぎ事項）

- aggregate_param 580 件: 値渡し集約型のサイズ/レイアウト情報源が必要（gen8 `struct_index2.json` は宣言テキストのみでサイズを持たない）
- 統合レーンへ: sret 形式と stdcall の `this` スタック渡しはローダ/アダプタ側の前提になる。FFI 型はアドレス解決を持たず、解決はローダ側の責務として `lib.rs` に明記済み
- TLS 567 件の設計判断は従来どおりオーナー提示待ち（このレーンでは決めない）

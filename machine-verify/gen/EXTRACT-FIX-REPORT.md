# extract 修正レポート（2026-12-10、extract 修正レーン）

S 同族の生成物判定（phase2/S-REPLACE-REPORT.md）で残った不一致 6 行
（f4、identity のみ）の原因だった、生成器の exe 読み取り欠陥を修正し、
再生成と PC ハーネス再判定まで実施した。**公式台帳は変更していない**
（flip はマネージャーの仕事）。数字はすべて実測。

## 結論

- 修正済み extract.py で再生成した S 生成物を PC ハーネスで再判定した結果:
  **1,727 行中 一致 1,726／不一致 0／未実行 1**（未実行は従来どおり
  0x00cb8d10）。不一致 6 行はすべて全次元一致に転じた。他行の判定は
  1 行も動いていない（行単位で旧判定と突き合わせて確認済み）。
- 正典ドライバ側の同種汚染の実測範囲は、同じ 6 行のみ（後述）。

## 欠陥と修正

- 欠陥: `gen/extract.py` の `Image.va_to_off` が
  `vaddr <= rva < vaddr + max(vsize, rawsize)` の範囲でファイルオフセットを
  返していた。.data のように raw size < virtual size のセクションでは、
  ゼロ初期化末尾（BSS 相当）の VA までファイル後方バイトへのオフセットに
  化け、別領域の文字列バイト等を読んでいた。
- 実測したセクション形状（Fallout3.exe）: .data は VA 0x00f46000、
  raw size 0x126800（raw 終端 VA 0x0106c800）、virtual size 0x23579c
  （仮想終端 VA 0x0117b79c）。ゼロ末尾は **1,109,916 バイト**。
  同種の末尾は `.code\q\x01` セクションにも 3,584 バイトある。
- 修正（パッチ: `gen/extract-fix/extract.py.patch`、修正後全文:
  `gen/extract-fix/extract.py`）:
  - `read(va, n)` をセクション認識型に書き換え。raw 範囲内はファイル
    バイト、ゼロ末尾は 0 を返す（境界をまたぐ読みもバイト単位で処理）。
  - `cstr` は修正後の `read` 経由にした（ゼロ末尾の VA は空文字列）。
  - `va_to_off` は raw 範囲外の VA で KeyError を投げるようにした
    （ファイルオフセットが存在しないため）。リポジトリ内の利用者は
    extract.py 自身のみで、外部モジュールは `read/u32/u8/cstr` を使用。
  - `extract_block`（正典ソース抽出）は無変更。
- 競合回避: メソッド対応レーンが gen/ で作業中のため、gen/ 本体には
  手を入れていない。パッチは同一内容の 3 コピー
  （gen/extract.py、gen2/extract.py、phase2/sreplace/gen_src/extract.py、
  いずれもバイト同一を確認）すべてに `--dry-run` 相当の適用確認済みで、
  適用後のファイルが修正後全文と一致することも確認した。
  **適用はマネージャー調整後**に各コピーへ当てること。

## 検証（すべて実測）

検証スクリプト: `gen/extract-fix/validate_extract_fix.py`（全項目 OK）。

1. 対象 6 行の値セル（cases_sweep_f4.txt の SET 行から特定）:

   | 行 VA | 値セル VA | 修正前 | 修正後 | ExeData（独立実装） |
   |---|---|---|---|---|
   | 0x00c8d120 | 0x0106f970 | 206c6564 | **00000000** | 00000000 |
   | 0x00c8d210 | 0x0106f7a0 | 0e007b00 | **00000000** | 00000000 |
   | 0x00c8d300 | 0x0106f9b8 | 75666572 | **00000000** | 00000000 |
   | 0x00c97b50 | 0x010717f0 | 6e696469 | **00000000** | 00000000 |
   | 0x00ce60d0 | 0x010758cc | 2d20bed0 | **00000000** | 00000000 |
   | 0x00ce6190 | 0x01075924 | d0bdd0b5 | **00000000** | 00000000 |

   全セルが .data ゼロ末尾内。修正後の値は exe 静的値 0 と一致。
2. 境界・等価性: raw 終端をまたぐ読みは末尾側が 0 になること、ゼロ末尾
   全域（ストライド標本 1,124 点＋末尾全域スイープ）で 0 を読むこと、
   セクション外 VA は従来どおり KeyError。独立実装 ExeData
   （phase2/prod/exe_data.py、全セクション標本）との不一致 0 件。
   raw-backed な VA では修正前と全標本一致（15,093 点、差分 0）＝
   既存の正しい読みへの回帰なし。試作 ca 9 行の抽出チェックも
   修正前後とも 9/9 OK。
3. 再生成: 修正済み抽出器で S 同族全行を再生成
   （`gen/extract-fix/regen/gen_s.rs`）。生成成否は従来と同一
   （成功 1,726／失敗 1＝0x00cb8d10）。判定済み gen_s.rs との差分は
   **6 行の登録値リテラルが 0x00000000 に変わっただけ**で、他の
   1,720 行はバイト同一。
4. PC ハーネス再判定: 再生成 gen_s.rs を PC
   `A:\Project\openfo3-harness\sreplace\genharness_s` へ送り
   （SHA-256 一致を確認）、run_sreplace.cmd でビルド・両 sweep 実行
   （BUILD/RUNCA/RUNF4 とも exit 0。他レーンの重い PC 実行が無いことを
   プロセス確認してから実施。PC 側の旧結果ファイルは
   `*.bak-extractfix` に退避）。判定器 differ_sreplace.py で再判定した
   結果（`gen/extract-fix/sreplace_recheck/sreplace_verdicts.tsv`）:
   一致 1,726／不一致 0／未実行 1。旧判定との行単位差分は対象 6 行の
   不一致→一致のみ。

## 正典ドライバ側の同種汚染の影響範囲（実測）

- **S sweep のケースデータ側は汚染なし**: gensweep.py が使う
  phase2/prod/exe_data.py は最初からゼロ末尾を 0 として扱う正しい
  実装で、6 行の manifest 真値も最初から 00000000 だった。
- **正典実行トレース側の汚染は 6 行のみ**: 再コンパイル済み正典
  ユニットのデータ再構成が誤値を保持し、実行トレースが誤値を示した行は、
  判定器の「canon-trace != manifest」警告の件数で数えて **ちょうど 6 行**
  （対象 6 行と同一）。ca 側・他 f4 行に同種の警告は 0 件。
  なお量産レーン自身の sweep 判定では、BSS 尾部ゼロフィルの修正により
  下書き側 6 行の identity 誤判定は解消済み（phase2/STATUS.md 記録）。
- **生成側の依存行も 6 行のみ**: S 同族全行の生成を計装し、生成器が
  読んだ全 VA を行単位で記録した（`gen/extract-fix/regen/reads.tsv`）。
  ゼロ末尾セルを読む行は対象 6 行だけで、ca 1,305 行は 0 件。
- **潜在的な露出面**: 正典ソース全体では相異なる DAT_ VA 53,646 件の
  うち **25,512 件が .data ゼロ末尾内**にある（ゼロ初期化グローバル群。
  `.code\q\x01` 末尾への参照は 0 件）。これらは通常は初期値を exe から
  読む必要がないため実害は出ないが、「exe ファイルイメージから初期値を
  読む」処理が raw オフセット対応付けを使うと即座に誤値になる。
  今回実害が確認されたのは上記 6 行のみ。
- **申し送り**: gen2/extract.py もバイト同一の欠陥コピーであり、
  gen2 側で生成済みの行がゼロ末尾セルから値を読んでいた場合は
  同じ誤値を埋め込んでいる可能性がある。gen2 へのパッチ適用後に、
  生成済み行の再生成・差分確認を推奨する（本レーンでは未実施）。

## 成果物（~/workspace/openfallout3/machine-verify/gen/extract-fix/）

- `extract.py`（修正後全文）、`extract.py.patch`（3 コピー共通）
- `validate_extract_fix.py`（検証スクリプト、全項目 OK で実行済み）
- `regen/gen_s.rs` / `regen/gen_log.tsv` / `regen/reads.tsv` /
  `regen/gen_s.diff`（再生成と計装記録）
- `sreplace_recheck/sreplace_verdicts.tsv`（再判定の行単位結果）
- `gen_src_patched/`（検証に使った抽出器コピー一式）

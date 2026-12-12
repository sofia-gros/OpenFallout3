# CI 実行記録レーン — 実走レポート（2026-12-11 継続レーン）

目的: build-canon-records ワークフローを実走させ、対象 20 VA の原典側実行記録を GitHub Actions の Windows ランナーで生成し、VM 側 differ で判定に使えることを確認する。オーナーの PC は不使用（ビルド・テスト全面禁止のため）。公式台帳は変更していない。

## 結論（実測）

- **実走成功**: run **48709216049**（2026-12-11 03:54–03:56 UTC）が全ステップ success。VS2005 SP1（Vista SDK ISO 展開）の実ツールチェーンで正典ユニットをコンパイルし、対象 **20 行・351 ケース全件** の原典側実行記録を生成した。
- **differ 判定確認済み**: 生成記録を proofmass の differ_tl.py で実際に判定 → 20 行の内訳は **PASS 3 / EXC-ONLY 8 / DIFF 9**（詳細 §4）。記録形式は既存校正記録と同一で、そのまま判定に使えることを実走で確認した。
- 記録ファイル: `retrieved/48709216049/results_canon_src_f3staging_f3blk_00460000_o2_cpp.txt`（49,236 バイト、HDR + 20 ROW + 351 CASE + 351 ENDCASE）。

## 1. 初回 run の失敗切り分け

- run **48704815382**: step 3「Fetch f3_decomp」が 0 秒で failure。ジョブログは API のリダイレクト仕様で取得できないため、VM から upstream（github.com/momusdigital/f3_decomp）へ同じコマンドを実走して再現切り分けした。
  - 短縮 SHA `f5bac1b`: `git fetch --depth 1 origin f5bac1b` → `fatal: couldn't find remote ref f5bac1b`（**再現確認**）。
  - 完全 SHA `f5bac1b54fc8fde16294c1d6779f27407d0a117b`: fetch 成功（**確認**）。
  - → ワークフローの `F3_DECOMP_REF` を完全 SHA に修正（恒久対策として理由を yml 内コメントに明記）。

## 2. VM 側 prep（入力パッケージの生成）

作業一式は `prep/`、push したパッケージは `prep/package/canon-records/`（ブランチ ci/windows-build の commit 6fea7571 以降）。

- **regen**: vmrun バンドル（全数再走と同一の生成系）で 20 行全件 ok。モジュール+アダプタ+manifest を取得。署名は units.json の mangled シンボルと全件一致。
- **analysis → casegen**: casemeta 20 行、ケース **351 件** を生成（casegen_tl 本番形そのまま）。used_globals を持つ行は 6 行（SET プレースホルダ 10 グローバル）。
- **undname 問題の解消**: undname2.exe（dbghelp）のソースは gen8/calib-tl/work/ 外に存在しないため、MSVC デマングラ **`prep/demangle_synth.py`** を新規作成し、undname 形式の宣言テキストを合成した。検証は3重:
  1. 既存行 00464d70 で、校正パイロットの undname_pilot.tsv（dbghelp 実出力）と**完全一致**。
  2. 対象 20 行全件で、正典ソースの定義・casemeta と署名（呼出規約・戻り型・引数）が一致。
  3. demangle2 の callee-clean バイト数と全件整合（__cdecl 群=0、__fastcall 0046c300=4）。
- **gendriver**: 20 行全件 buildable（problems=0）で単体ドライバを生成。生成ドライバは CI 上で VS2005 コンパイル成功（CEXIT=0）。
- **.cmd 群**: gen_cmds.py の本番形（units/stubs/drivers/run）をワークスペース相対化して作成。固定パス A:\Project\... は排除。
- **SET 解決の置き場所の変更**: 実 stubmap はコンパイル済み .obj からしか得られず VM 側では用意できないため、stubs.cmd の末尾で resolve_sets_tl.py を **CI 内実行** する形に変更（ワークフローの入力契約コメントに明記）。CI 内での解決結果は SET 287 件全件解決・未解決 0（VM 側スタブマップ無しでは 0/287）。
- **stubs は2パス**: pass1 で undname 必要リスト（50 名）を出し、demangle_synth（型 backref を使うシンボルは本番カスケードの信頼規則に倣い保守的に除外）で合成 TSV を作って pass2 で本解決。提供ライブラリ = SDK+VC 全 lib・_atexit のみ強制スタブ（phase2 本番レシピどおり）。
- **結果回収の仕組み**: コネクタ API はリダイレクト拒否のため artifact を直接落とせない。ワークフロー末尾に、結果とログを同一ブランチの `records-out/<run-id>-<attempt>/` へコミットバックするステップを追加（push トリガのパスの外なので再発火しない。permissions は contents: write に変更）。初版の別ブランチ+worktree 方式は run 48708312511 で失敗したためこの方式に切替えた。

## 3. 実走の経過

| run | 結果 | 内容 |
|---|---|---|
| 48704815382 | failure (step 3) | 短縮 SHA で f3_decomp fetch 失敗（§1） |
| 48708312511 | failure (step 7) | fetch/ISO 展開は成功。ユニット compile が C1083（後述）で失敗し連鎖。コミットバック初版も失敗 |
| 48708714806 | failure (step 7) | コミットバック改版が成功しログ回収 → 原因確定: ミラーに include/ ツリーが無く、正典ソースの `#include "../../include/layout_support.h"` が解決できない（C1083）。ドライバ自体のコンパイルは成功していた |
| **48709216049** | **success（全ステップ）** | mirror.py に include/ ツリーのミラーを追加して解消。以下はこの run の実測 |

run 48709216049 の内訳（UTC）:
- Fetch f3_decomp 5 秒 / ISO ダウンロード+SHA-1 検証 40 秒 / VS2005 展開 6 秒（7-Zip はランナーに同梱あり、cl.exe 14.00 起動確認。展開済みツールチェーンは actions/cache に保存された）
- Build 63 秒: ミラー 604 ファイル → ユニット compile EXIT=0 → mkstubs2（関数スタブ 1,282・データ 559・__imp_ 2・TLS 10。解決段: demangle2 1,232 / srcdecl 35 / demangle2-tainted 3 / **未解決 12**）→ SET 解決 287/287 → ドライバ compile/link 成功（初回リンク試行で成立）
- Run 1 秒: ドライバ実行 REXIT=0、全 351 ケースを記録

未解決スタブ 12 件は全てテンプレート/演算子等の特殊名（S46f470_MapBase のインスタンス化、PointerMap 等）で、本番カスケードでも dbghelp 以外では解けない class。demangle_synth はこの 50 件（要 undname 群）には寄与しなかった（対象がテンプレート/メンバ/特殊名中心で、合成器の対応範囲外または backref 保守除外）。対象 20 行の記録への影響は §4 の判定結果の範囲で観測される。

## 4. differ 判定の確認（VM 側、実測）

手順: CI 産の gb_tables.json（実 stubmap で解決済み）と cases_resolved を回収し、proofmass/differ を複製した `verify/` で判定。Rust 側は prep の regen から assemble_tl で crate を組み立て直し（20 行・競合 0）、CI 解決済みケースファイルでハーネスを実行 → results_rust.txt（20 ROW / 351 CASE、原典側と完全一致するケース集合）。

判定結果（20 行・351 ケース全件を両側で実行・比較）:

- **PASS 3**: 00468ef0 / 00468fb0 / 00475a70
- **EXC-ONLY 8**: 00464df0 / 00464e20 / 00465120 / 00469000 / 0046c300 / 0046e6b0 / 004756f0 / 00475970 — 比較可能ケースは全一致。差分は原典側だけが例外を投げるケースのみ（ヌル/不正ポインタ系。校正・proofmass で確立した EXC-ONLY の意味論どおり）
- **DIFF 9**:
  - **GB-missing-canon（5 行）**: 004706c0 / 004750c0 / 004750e0 / 00477b00（この次元のみ）、004759f0（他次元併存）。原因は測定系の既知の制約: ドライバ生成時点（VM prep）では実 stubmap が無く gb_tables が全件 unresolved だったため、生成ドライバに GB 読戻し行が入らなかった。戻り値の比較自体は成立している（004759f0 を除く4行は戻り値差分なし）。**次バッチでの恒久対策 = ドライバ生成を2段化**（CI で stubmap を先に作ってコミットバック → VM でドライバ再生成 → 再 run）するか、stub シンボル名を VM 側で予測生成する。
  - **WR-arena / WR-bytes（2 行）**: 00468cd0（31 ケース中 4）、00468f10（7 ケース中 1）。ポインタ返値+構造体ポインタ行で、ptrmodel レポートが量産前
...[truncated 1206 chars]
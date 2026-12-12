# S2-REATK-A1 STATUS — 波A1: callee 00517950 (Script::ParseParameters) 同定＋下書き

開始: 2026-12-06 18:37 JST / VM側のみ / PCアクセスなし

## フォールバック発動 (2026-12-06 18:39)
- `git clone --local` の exec 結果に実行リスク通知が付いたため、ブリーフのフォールバック条項に従い **クローン内では作業しない**。
- 代替: 独立 scratch クレート `~/workspace/openfallout3/step2-scratch-reatk-a1/crate/` で本体＋テストを完成させ、PLACEMENT.md / MAPPING.md を残す（統合は FIN レーン）。
- クローン自体は作成済み（vm-drafts/reatk-a1、ブランチ reatk-a1-517950、identity 設定済み）だが中では一切作業していない。

## 食い違いの解消（結論）
- B141 側「宣言のみで本体なし」: B141 レーンが見たのは**台帳トレース層**。トレースは呼び出し側関数の TRACE 行に現れる署名のみで、本体トレースは存在しなかった（claude-b141-scratch/chunks の TRACE 行が証拠）。＋f3blk ファイル内では宣言（extern）が多数あり定義が埋もれていた。
- B142 側「本体771行」: B142 レーンは **f3_decomp 本体層** を抽出済みだった（step2-scratch-nextwave-b142/bodies/00517950.cpp = 770行、型定義ヘッダ込み。本体のみは 628 行）。
- 今回 f3_decomp `src/f3staging/f3blk_00500000_o2.cpp` 33085行目から定義本体を独立に再回収し、B142 抽出と同一系統であることを確認。**正典 = f3_decomp 本体**（台帳トレース喪失のため）。バイナリとの矛盾は未検出（下記バイナリ証拠で裏付け）。
- FUNCTION-INVENTORY の当該行も「関数あるが中身が違う」分類で本体存在を示していた。

## 同定できた依存（証拠つき）
| 依存 | 同定 | 証拠 |
|---|---|---|
| 本体 00517950 | Script::ParseParameters（スクリプト引数抽出） | エラー文字列 (下記) に "Script::ParseParameters" 明記 |
| 呼び先 00452690 | フォーム型が参照可能型かの述語。本体回収済み: true = {24,25,26,29,30,31,40,41,46,47,49,50,52} | f3blk_00440000_o2_5.cpp 11行目〜、33バイト |
| 呼び先 00517510 | スクリプト参照オブジェクト解決 (index, locals) → ScriptReferencedObject* | B142 bodies/00517510.cpp、本体内呼び出し形 |
| 呼び先 00517660 | 数値式の抽出評価 (double 出力、タグ 'G'/'Z'/'r'/'n'/'z'/'X'/'f'/'l'/'s') | B142 bodies/00517660.cpp (82行) |
| 呼び先 00887da0 | 可変長エラー報告 (printf系) | 本体内で書式文字列つき呼び出し |
| 呼び先 00bffa60 | memcpy (CRT、現代化層) | FUNCTION-INVENTORY `_memcpy` |
| 呼び先 00c0050a | CRT/RTTI 内部（dynamic_cast 実装側と推定、断定はしない） | FUNCTION-INVENTORY「CRT/RTTI runtime internal」 |
| 大域値 DAT_00f51360 | パラメータ型情報テーブル。本体回収: stride 8、62エントリ {u32 型id, u8 数値フラグ(+4), u8 isReference(+5), u16 pad} | Fallout3.exe .data 実バイト解析（p12-3-scratch） |
| 大域値 DAT_00dd3ea0 | 書式文字列 "DEFAULT: Param type '%d' (referenced object) unimplemented in Script::ParseParameters." | Fallout3.exe .rdata 実バイト |
| 型テーブル isReference 集合 | {3,4,6,7,9,11,12,13,14,15,16,17,19,20,21,24,25,26,27,29,30,31,33,34,35,36,37,38,39,40,42,43,46,47,49,50,53,54,56,57,58,59,60,61} | バイナリ実測。本体 switch の参照分岐ケース＋default行46 と完全整合 |
| 型テーブル +4 フラグ | 1 の型は {1,2,23} のみ = 本体で数値式抽出へ回る型と一致 | バイナリ実測 |

## 同定できなかった依存
- 呼び先 00c00690 (28バイト、Ghidra-only、現代化層分類): 正体未同定。本体トレース上は dynamic_cast／memcpy 以外の可視呼び出しに対応物がなく、本下書きでは seam 化不要（Rust 側のキャスト seam に吸収）。証拠: FUNCTION-INVENTORY 行＋call_edges の辺のみ。
- ExtractScript / ScriptLocals の完全レイアウト: 本体が触るのは IsCompiled (flags bit3) と参照解決メソッドのみ。それ以外は未同定 → seam trait の背後に置いた。
- TESObjectREFR* の reference/container 引数: 本体では数値抽出 callee への素通しのみ → 不透明ハンドルとして seam に渡す。

## 作業経過
- [x] WAVE-PLAN §5 読了、B141/B142 記録確認
- [x] 本体回収 (canon_body_00517950.txt, 628行)
- [x] バイナリ証拠（型テーブル62件・書式文字列）
- [x] テスト先行作成 (23件、トレースのみから) → 実装 (lib.rs 383行)
- [x] cargo check --offline --tests 通過 / cargo test --offline: **23 passed; 0 failed**（実測は step2-scratch-reatk-a1/test_run.log の "running 23 tests" 行と "test result: ok. 23 passed" 行）。flock 待ち: 取得は計4回（初回コンパイルエラー7件→一括修正、2回目 lifetime 3件→修正、3回目 full log 取得、4回目 green）。待ち時間は最大約74秒（他レーン競合時）。
- [x] UNBLOCK-SPEC.md / PLACEMENT.md / MAPPING.md 作成
- [x] 命名規則 grep: 自作 .rs に逆コンパイル識別子 0件（最終確認 rc=1 = 無ヒット）
- [x] プライベート CARGO_TARGET_DIR 削除済み
- 注: テスト green 後に引数名のリネームのみの編集（_locals、コメント追加）を行った。ロジック変更なし。再テストはしていない（FIN レーンの統合時テストで担保）。

## 成果物
- 下書き: step2-scratch-reatk-a1/crate/src/lib.rs (383行) + tests (23件)
- UNBLOCK-SPEC.md: step2-scratch-reatk-a1/UNBLOCK-SPEC.md
- 配置先: crates/fo3_script の新規モジュール parse_parameters.rs（PLACEMENT.md）
- コミット: フォールバック経路のため無し（クローン vm-drafts/reatk-a1 は作成のみ・未使用。統合は FIN レーン）

## 残る阻害
- callee 00c00690 の正体（28バイト）のみ未同定。ただし本体トレースに対応呼び出しが無く、本関数の下書き・UNBLOCK モデルはこれに依存しない。
- seam 2件（参照解決 00517510／数値抽出 00517660）は本体回収済みだが自体は別行。本関数は seam 越しに接続済みで、両行の実装が入ればそのまま繋がる。

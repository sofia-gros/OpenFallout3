# S2 FULLTEST CYCLE27 — 下書き込みステージング対象・第2回（全体ビルド＋全体テスト、PC・ウィンドウ非表示）

- 状態: **完了（ビルド成功／テスト全件通過、新規失敗 0 件、衝突による未実行テスト 0 件）**
- 開始: 2026-12-07 01:01 JST 指示受領。第1回実行は B122-SCROLL-ADJ 差分反映のため中断し、第2回実行で完走。
- 対象: A:\Project\openfo3-staging26（branch staging26、CYCLE26 確定 HEAD 5700a0b から育成）。**int6 本体（HEAD 417d80b 不変を終了時実測）とショートカット先 exe には触っていない**。
- 実行方式: schtasks /IT なし（セッション0・ウィンドウ非表示、実行後タスク削除済み）、cargo は cmd.exe 経由＋C:\Users\metal\.cargo\bin\cargo.exe、CARGO_BUILD_JOBS=6、メモリ85%監視。

## ステージング最新化（新規取り込み）
- STEP2-STATUS 最新記録（Window 124、21:08）で下書き累計 **22,626 行**不変・新規着地なし。
- VM vm-drafts の全 git クローン HEAD（218 件＝217 クローン＋BASE）を、CYCLE26 で fetch 済みの bundle refs 218 件と全件照合 → **差分 0 件**（BASE/base の表記差のみ）。よって本サイクルの新規取り込みは **0 件**、取り込み済み下書きは台帳累計 **22,626 行**（全 217 クローン・296 コミット、CYCLE26 と同一）。

## Window 124 改善: 同名テストファイルのリネーム取り込み（実施済み・目標達成）
- CYCLE26 で不採用だった tests/trace_expectations.rs 6 件を、ステージング側でのみ帯サフィックス付きにリネームして取り込み（下書き正本・着地記録には不触）。転送は SHA-256 全件一致を確認。ステージングコミット **2d58462**（6 files, +2,397 行）。
- リネーム一覧と実行結果（いずれも全件 passed）:
  - reatk-b1-580000d → crates/fo3_combat/tests/trace_expectations_580000d.rs — **30 passed**
  - reatk-b1-5c0000d → crates/fo3_gamebryo_core/tests/trace_expectations_5c0000d.rs — **20 passed**
  - reatk-b1-680000d → crates/fo3_gamebryo_core/tests/trace_expectations_680000d.rs — **29 passed**
  - reatk-b1-680000d2 → crates/fo3_gamebryo_core/tests/trace_expectations_680000d2.rs — **18 passed**
  - reatk-b1-6e0000d2 → crates/fo3_gamebryo_core/tests/trace_expectations_6e0000d2.rs — **14 passed**
  - reatk-b1-7e0000b → crates/fo3_gamebryo_core/tests/trace_expectations_7e0000b.rs — **58 passed**
  - 合計 **169 テストが新たに実行され全件通過**。**衝突による未実行テストは 0 件**（CYCLE26 の 6 ファイル未実行 → 解消）。

## B122-SCROLL-ADJ 差分反映（2026-12-07 01:04 受領、第1回実行を中断して反映）
- 判定結果（B122-SCROLL-ADJ）: b122 版 scroll.rs が誤り（原典トレースの else 取り違え等3点）、b120 版が正。下書き正本 b122 クローンは修正済み（コミット **daaa546**、fo3_ui b122_trace_expectations テスト 14/0 で検証済み）。
- 両版は同一関数の版相違ではなく対象関数群が別々（b120 版 = VA 00629fc0 等7関数の所有者スクロール更新群、b122 版 = VA 00661f20 の scroll_step_count 単一関数）で、同名新規ファイル crates/fo3_ui/src/scroll.rs の競合だった。
- 反映内容: 第1回実行（01:04 開始）を schtasks /End＋cargo 強制終了で中断（BUILD_EXIT=1 はこの中断によるもの。結果には算入しない。ログは fulltest-cycle27/status-run1.txt に保全）。ステージング現行 scroll.rs が b120 版と一致（CRLF 正規化でバイト一致）を実測確認のうえ、**b120 版 scroll.rs に修正済み b122 tip（daaa546）の scroll_step_count を併記マージ**（計 162 行、関数群は互いに素で競合なし、**マージ不能部分なし＝除外 0 件**）。b122 テスト **b122_trace_expectations.rs（14 テスト）を実行対象に復帰**。ステージングコミット **e0b89bd**（2 files, +276 行）。
- **b122 テストの実行結果: 14 passed / 0 failed**（復帰初回で全件通過。CYCLE26 第1回の E0425 競合は解消）。

## 結果（第2回実行、PC 時計 2026-12-07 01:06:20–01:18:45）
- **ビルド: 成功（BUILD_EXIT=0、01:06:27–01:07:40、cargo build --offline --all-targets、コンパイルエラー 0 件）**
- **テスト: 完走（TEST_EXIT=0、–01:18:45、cargo test --offline --no-fail-fast）— 11,205 passed / 0 failed / 2 ignored（総数 11,207、テストバイナリ 239 本）**
  - CYCLE26 の 11,022 passed から **+183 件**（リネーム取り込み 169＋b122 復帰 14）が新たに実行され、全件通過。バイナリ数も 232 → 239（+7）と一致。
- 失敗全件リスト: **なし（新規失敗 0 件、既知失敗の再発もなし）**。
- 観測項目:
  - ① `playercam_probe::probe_megaton_runtime_sim`（fo3_viewer）= **ok（passed）**
  - ② `hk_string_ptr::tests::assign_returns_the_holder_itself` = **ok（passed）**（flaky 疑いの単発失敗もなし）
  - ③ fo3_vfs `test_dump_dialog_menu` = **ok（passed）**（PC 実データパスあり、従来どおり）
- メモリ: 観測サンプル最大 **57.0%**（第1回中断時点。その他サンプル 41.3–56.8% で推移、85% に接近せず、JOBS=6 を全程維持）。※サンプリング間隔が粗いため「観測最大」として記録する。
- ディスク: 開始 **C: 32.72 GB / A: 83.03 GB**（いずれも 30 GB 下限以上のため掃除なし）→ 終了 **C: 32.72 GB / A: 82.82 GB**（下限以上）。
- 後片付け: schtasks MuseFulltestC27 は削除済み。ステージング最終 HEAD = **e0b89bd**、作業ツリー clean。int6 は HEAD 417d80b 不変・未変更（実測確認）。
- ログ類: ~/workspace/openfallout3/fulltest-cycle27/{build.log, test.log, status.txt（第2回）, status-run1.txt（第1回中断）, staging27-runner.ps1, clones-heads.txt, bundle-refs.txt, renamed-tests/（リネーム元ファイル）, b122-merge/（scroll_b120.rs／scroll_b122_fixed.rs／scroll_merged.rs／b122_trace_expectations.rs／scroll_staging_current.rs）}
- 統合ツリーへの変更・コミット・push・exe ビルド: なし（ステージングツリー A:\Project\openfo3-staging26 のみ）。

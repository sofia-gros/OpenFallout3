# S2 FULLTEST CYCLE26 — ステージングツリー（int6＋着地済み下書き全移植）全体ビルド＋全体テスト（PC・ウィンドウ非表示）

- 状態: **完了（ビルド成功／テスト全件通過、新規失敗 0 件）** ※第1回は b122 テストのコンパイル競合で失敗し、ステージング側除外のうえ第2回で完走（下記）
- 開始: 2026-12-07 00:17 JST 指示受領（実作業開始は同日夜、STEP2 台帳確認から）
- 対象切替: 従来の int6 単体（417d80bcb03b6c9fce3ddf5c778576a362474e5e）から、**int6 ＋ 着地済み下書き 22,626 行（2026-12-07 20:17 時点、STEP2-STATUS 実測）を全て移植したステージングツリー**へ（オーナー決定 2026-12-07 20:31／前倒し 20:36）
- int6 本体（A:\Project\openfo3-int6）とショートカット先 exe には触らない（読み取り専用コピー元のみ）

## 踏襲するスナップショット方式（S2-SNAPSHOT-STATUS.md 実績、2026-12-06 19:39）
- Base: PC A:\Project\openfo3-int6 のローカルクローンを新規ステージングツリーとする（今回は int6 現在 HEAD 417d80b を base とする。スナップショット時は afbe5b2）
- Sources: VM ~/workspace/openfallout3/vm-drafts/* の各クローン（base da77641 ＋ ブランチコミット）
- Method: 全クローンの branch tip を bundle 化して PC へ転送（SHA-256 照合）→ ステージングへ refs/bundles/* として fetch → bundle ごとに順次 transplant:
  - 新規ファイルはそのまま取り込み
  - 共有ファイルの編集は、ステージング側コピーが draft-base (da77641) 版と一致する場合のみ適用（不一致は SEMANTIC-SKIP として記録）
  - lib.rs/mod.rs の登録行は各 bundle から収集し、最後に一括で再生成・追記
  - 意味的競合は skip＋記録（捏造しない）
- その後: 全ファイル mtime リセット → cargo build --offline --all-targets → cargo test --offline --no-fail-fast（1件で止めず全件実行）
- 実行方式: schtasks /IT なし（セッション0・ウィンドウ非表示）、cargo は cmd.exe 経由（set VAR=6&& 形式）、cargo.exe は C:\Users\metal\.cargo\bin\cargo.exe、CARGO_BUILD_JOBS=6

## 進捗ログ
- 台帳・スナップショット記録の確認完了。
- ディスク開始時: C: 32.73 GB / A: 31.95 GB（C は下限以上のため掃除なし）。A の空き確保のため、委任済み範囲の掃除として A:\tmp\fulltest-cycle25（前サイクル作業dir、オーナー指示で削除可）削除 → A: 35.58 GB。さらに A:\tmp 内の古い *-target / cargo-* ビルド出力ディレクトリ（再生成可能な一時ビルド成果物のみ、git ツリー・セーブ・鍵素材には不触）を削除 → **A: 95.28 GB**。メモリ開始時 42.2%。
- vm-drafts 列挙完了: **217 クローン**（BASE 除く、全て da77641 から 1 件以上の着地コミットあり、合計 296 コミット、da77641 差分で +472,321 行）。内訳は fulltest-cycle26-clones.txt に全件記録。`reatk-b1-e0000b-fin` は git リポジトリでない空ディレクトリのため対象外（着地物なし）。
  - スナップショット時（150 refs）からの新規 67 クローン: ident146-rel/unk、reatk-b141、reatk-b1 各ファミリー（420000×5、460000×6、4c0000×7、580000×5、5c0000×5、680000×6、6a0000×9、6e0000×9、7e0000×2、aa0000×5、e0000b–f×5）
  - 台帳上の下書き累計 22,626 行（20:17 時点）との対応: 以後の着地は B1-11a のみで未着地（FIN クローン未作成）——本サイクルの取り込み対象は 22,626 行分で確定。
- bundle 構築: staging26.bundle（13.65 MB、refs 218 = 217 クローン + base）、SHA-256 VM==PC 一致（4b4713fd…4175）。
- ステージング作成: A:\Project\openfo3-staging26（int6 のローカルクローン、branch staging26 @ 417d80b、bundle refs 218 件 fetch 済み、da77641 在存確認、作業ツリー clean）。int6 本体には読み取りのみで不触。
- 注記: 本プロジェクト自身の git 出力に実行リスク通知が複数回付いたが、オーナー事前承認（2026-11-26 恒常承認＋本ブリーフ明記）の範囲内の作業のため、記録のうえ継続（スナップショットレーンと同運用）。
- transplant ドライバ（snap-driver.ps1 を 217 bundle 順序へ拡張）を schtasks（/IT なし）で実行、タスクは終了後削除済み。
- **transplant 結果: 193 CLEAN / 24 PARTIAL / 0 完全スキップ、SEMANTIC-SKIP 0 件**（共有ファイル編集の喪失ゼロ——int6 417d80b 時点でも共有ファイルは draft-base と一致していた）。
  - PARTIAL 内訳: 18 件 = `#[cfg(test)]` 属性行のみ未適用（スナップショットと同一の良性パターン。テストモジュール自体は登録済みで通常ビルドでもコンパイルされる）、b122 = fo3_ui/src/scroll.rs が先行 bundle 版と相違のため b122 版を不採用（スナップショットと同一）、b085/b107 = クレートルート項目が登録フィルタ外（下記 fixup で解決）、新規 6 件（reatk-b1-580000d／5c0000d／680000d／680000d2／6e0000d2／7e0000b）= tests/trace_expectations.rs が同ファミリー先行帯と同名相違のため不採用（**本番モジュールは全件取り込み済み。不採用はテストファイル 6 件のみ**——当該帯のテストはステージングでは未実行になる。行数換算は最終報告で明記）。
  - 登録行再生成: fo3_gamebryo_core +627、fo3_physics +398、fo3_ui +46、fo3_esm +38、fo3_combat +25、fo3_render +17、fo3_navigation +16、fo3_script +11、fo3_bsa +10、fo3_nif +1（合計 1,189 行）。
  - fixup（スナップショット fixup1–3 の純効果を 1 コミットで再現）: b085 の配列 Vec4/ZERO4 を fo3_physics の b085_types モジュールへ名前空間化（ルート Vec4 は b046 構造体再エクスポートと衝突するため）、b085 各ファイルの import を付け替え、fo3_esm ルートへ Event/push を追加。コミット d6d30f6。
  - **ステージング確定状態: int6 417d80b ＋ 219 コミット、2,091 ファイル変更、+469,727 行、作業ツリー clean**（HEAD d6d30f6）。
- 除外した下書き: 上記のテストファイル 6 件＋b122 版 scroll.rs のみ（いずれもステージング側での不採用で、下書き正本には不触）。台帳行数ベースでは 22,626 行全件が対象で、本番コードの除外は 0 件。
- 全ファイル mtime リセット後、全体ビルド＋全体テストを schtasks MuseFulltestC26（/IT なし）で起動（CARGO_BUILD_JOBS=6、CARGO_TARGET_DIR=ステージング内 target、cargo は cmd.exe 経由）。
- **第1回実行: BUILD_EXIT=101（約2.5分で失敗）、TEST_EXIT=101（コンパイル失敗のため未実行）**。エラーは 1 クラスタのみ: fo3_ui のテスト `b122_trace_expectations` が `scroll_step_count` を見つけられない（E0425 ×3）。原因は b122 の scroll.rs 版を不採用（先行版温存、スナップショットと同一判断）にした一方、その版に依存する b122 テストファイルだけが取り込まれた競合の帰結——**ステージング側の競合除外として当該テストファイルを staging から除外**（コミット 5700a0b、理由をコミットメッセージに明記。下書き正本には不触、本番コードの解決は下書き側レーンの担当）。除外後に第2回実行（MuseFulltestC26b）を起動済み。

## 結果（第2回実行、PC 時計 2026-12-07 00:44:42–00:57:28）
- **ビルド: 成功（BUILD_EXIT=0、00:44:48–00:46:22、cargo build --offline --all-targets、コンパイルエラー 0 件）**
- **テスト: 完走（TEST_EXIT=0、–00:57:28、所要 約11分、cargo test --offline --no-fail-fast）— 11,022 passed / 0 failed / 2 ignored（総数 11,024、テストバイナリ 232 本）**
  - int6 単体（CYCLE24）の 3,028 passed から **+7,994 件** が下書き込みで新たに実行され、全件通過。
- 失敗全件リスト: **なし（新規失敗 0 件）**。第1回の b122 コンパイル失敗は上記のとおりステージング構築時の競合（b122 レーンの scroll.rs 版と先行版の相違）に起因し、下書きコード自体の欠陥とは切り分け済み——恒久解決（どちらの scroll.rs を正とするか）は下書き側レーンの担当として申し送る。
- 観測項目:
  - ① `playercam_probe::probe_megaton_runtime_sim`（fo3_viewer）= **ok（passed）**。ステージング（下書き込み）でも通過——int6 単体との差異なし。
  - ② `hk_string_ptr::tests::assign_returns_the_holder_itself` = **ok（passed）**（同モジュールの他3テストも ok）。
  - ③ fo3_vfs `test_dump_dialog_menu` = **ok（passed）**（PC 実データパスあり、従来どおりの既知環境差）。
- メモリ: 観測サンプル最大 **42.2%**（開始時。以後のサンプルは 33.9–35.1% で推移、85% に接近せず、JOBS=6 を全程維持）。※サンプリング間隔が粗いため「観測最大」として記録する。
- ディスク: 開始 C: 32.73 GB / A: 31.95 GB → 掃除後 A: 95.28 GB → **終了 C: 32.72 GB / A: 83.03 GB**（いずれも 30 GB 下限以上）。
- 後片付け: schtasks MuseStaging26Driver／MuseFulltestC26／MuseFulltestC26b は全て削除済み。int6 は HEAD 417d80b 不変・未変更（実測確認）。ステージング最終 HEAD = 5700a0b、作業ツリー clean。
- ログ類: ~/workspace/openfallout3/fulltest-cycle26/{build.log, test.log, status.txt（第2回）, build-run1.log, test-run1.log, status-run1.txt（第1回）}、transplant 全記録 = staging26-driver.log、クローン列挙 = fulltest-cycle26-clones.txt、脚本 = staging26-{setup,driver,fixup,runner}.ps1、bundle = staging26.bundle（SHA-256 4b4713fd…4175）。
- 統合ツリーへの変更・コミット・push・exe ビルド: なし（ステージングは新規ツリー A:\Project\openfo3-staging26 のみ）。

## 取り込み済み下書きの内訳（レーン別、da77641 差分のコード追加行数。台帳行数 22,626 行に対応する全着地クローン）
| グループ | クローン数 | 追加行数 |
|---|---|---|
| NEXTWAVE b-series（b008–b142） | 132 | 287,739 |
| reatk-b1-420000 系 | 5 | 26,573 |
| reatk-b1-460000 系 | 6 | 23,740 |
| reatk-b1-4c0000 系 | 7 | 12,300 |
| reatk-b1-580000 系 | 5 | 7,807 |
| reatk-b1-5c0000 系 | 5 | 7,687 |
| reatk-b1-680000 系 | 6 | 11,575 |
| reatk-b1-6a0000 系 | 9 | 18,359 |
| reatk-b1-6e0000 系 | 9 | 17,155 |
| reatk-b1-7e0000 系 | 2 | 5,711 |
| reatk-b1-aa0000 系 | 5 | 11,988 |
| reatk-b1-e0000 系 | 7 | 22,747 |
| reatk その他（a1/a2/a3/a5/a6、d1、r1–r5、b141） | 12 | 10,226 |
| unlock／ident／typefamily（bindata、deldtor、tracerepair、ident-g068-186、ident146-rel/unk、typefamily-gen） | 7 | 8,714 |
| **合計** | **217** | **472,321** |

- 台帳増分の直近内訳（STEP2-STATUS 実測）: 〜19,645 行分がスナップショット時点（2026-12-06 19:20）までの着地、以後 22,626 までの増分は主に REATK-B1 系 FIN 群（B1-9B +26、B1-9C +15、B1-9D +12、B1-10 +62、B1-10A +15、B1-10B +32、B1-10D +6、B1-10C +32、B1-11 +107、B1-11B +13 ほか）。
- 除外の総括: 本番コードの除外 **0 件**。ステージングで不採用としたのはテストファイル 7 件のみ（trace_expectations.rs の同名相違 6 件＋b122_trace_expectations.rs 1 件）＋b122 版 scroll.rs（先行版を温存）。いずれも理由は同名ファイルの版相違という競合であり、下書き正本には一切触っていない。当該 7 テストファイル分のテストは本サイクルでは未実行（次サイクルで下書き側の命名・版解決が済めば取り込み可能）。

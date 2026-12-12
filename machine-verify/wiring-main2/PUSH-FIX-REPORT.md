# PUSH-FIX-REPORT — wiring-main2 push 完遂と書き戻し再トリガー防止

実施: 2026-12-11（小規模修正レーン）。対象ブランチ: `ci/windows-build`
（sofia-gros/OpenFallout3）。公式台帳は変更していない。PC への配置はしていない。

## 1. push の完遂（第1依頼）

### 問題
旧 `push_wiring.py` は変更 blob 約2,700件分を単一の tree 作成リクエスト
（base_tree＋全エントリ）で送り、GitHub から HTTP 502 が2回連続で返って停止した。

### 対策（push_wiring.py を書き換え）
- **ディレクトリ単位のサブツリーを bottom-up で作成**する方式に変更。
  スコープ（crates/fo3_spine・crates/fo3_generated）内の全11ディレクトリを
  それぞれ独立した tree オブジェクトとして作成し、crates tree → ルート tree は
  base_tree への単一エントリ差し替えで組み上げる。
- 巨大ディレクトリ `crates/fo3_generated/src/mods`（2,691エントリ）は、
  200件ずつの chunk を base_tree チェーンで積み上げる（単一リクエストを小さく保つ）。
- 各ディレクトリの tree SHA を **ローカルで git と同一の方式で計算**し
  （git mktree との一致を単体検証済み。ディレクトリ名のソート規則含む）、
  GitHub の返した SHA と一致しなければ中断する。
- リモートと SHA が一致するディレクトリは作成を省略（再利用）。
- blob は push_cache.json の検証済みキャッシュを再利用し、**再アップロード 0 件**
  （今回の実行で新規アップロードした blob は 0）。
- HTTP 403／429 は即時中断・再試行なし。5xx は冪等な tree 作成に限り bounded retry。

### 結果（実測）
- 新コミット: **670dc25cfff653f1b4f8a696e362b778f35ded0d**
  （親: ecd12cd6）。ref `ci/windows-build` を移動済み。
- 検証: リモート tree を再帰取得し、スコープ内 blob **2,726 件全てが
  ローカル作業ツリーと SHA 一致**することを確認済み。

## 2. build-windows の結果（第1依頼・続き）

- run **48766483040**（push トリガー、670dc25c）: **failure**。
  失敗ステップは **Step 6「Build release x86_64 (viewer + main + generated)」**
  （cargo build）。書き戻しステップは成功し、ci-result コミット faf98666 が積まれた。
- **根本原因（VM 上で x86_64-pc-windows-msvc ターゲットの cargo check により再現）**:
  ```
  error[E0308]: mismatched types
    --> crates/fo3_spine/src/platform.rs:366:20
  364 | pub unsafe extern "system" fn game_wnd_proc(...) -> isize
  366 |         Some(v) => v,
      |                    ^ expected `isize`, found `i64`
  ```
  `backends::window_message`（crates/fo3_spine/src/backends.rs:254）の戻り値が
  `Option<i64>`、一方 `game_wnd_proc` は `#[cfg(windows)]` 専用で戻り値 `isize`。
  i64 と isize は同幅でも別型のため Windows でのみ型エラーになる。
  Linux では game_wnd_proc 自体が存在しないため、wiring-main2 レーンの
  VM ビルド（成功報告）では検出できなかった。
- **必要なコード修正（このレーンでは未実施。コードレーン向け）**:
  どちらか一方で型を揃える1行修正。
  - 案A: `window_message` の戻り値を `Option<isize>` に変更する,または
  - 案B: platform.rs:366 を `Some(v) => v as isize,` に変更する。
- このため今回のコミットに対する **ビルド成果物（artifact）は生成されていない**
  （Upload ステップは skipped）。上記修正が入った後の run で
  artifact `openfo3-windows-x86_64` が取得先になる。

## 3. 書き戻し再トリガーの調査と対策（第2依頼・オーナー指摘）

### 調査結果（実測）
05:15–05:16 UTC に同一コミット c750d97 へ連続起動していた件:
- build-windows 1回（05:15:30、push トリガー、正規の起動）。
- build-canon-records **6回（05:16:13–05:16:53）は全て `workflow_dispatch`
  イベント**だった（run 48719398540 ほかの `event` フィールドで確認）。
  つまり **書き戻し push による再トリガーは起きていなかった**。
  連続起動の実体は、batch-2 レーンによる短時間の dispatch 集中である。
- さらに構造上も、build-canon-records には push トリガーが無く、その書き戻し
  コミットメッセージには既に `[skip ci]` が含まれていた。両ワークフローの
  書き戻し push は actions/checkout の GITHUB_TOKEN で行われており、
  GITHUB_TOKEN の push は仕様上ワークフローをトリガーしない。
- ただし同時間帯の CI／API トラフィック集中（dispatch 6連＋書き戻し push 群）が、
  後のレート制限（403）の遠因になったというオーナーの見立てとは矛盾しない。

### 潜在リスク（今回塞いだもの）
現行定義のままでも再トリガーは起きていなかったが、次の2点は
「設定変更や token の扱いが変われば再トリガーが成立する」潜在リスクだった:
1. build-windows の書き戻しコミットメッセージに `[skip ci]` が無かった
   （自ワークフローの再トリガーは paths-ignore の `ci-result/**` でだけ防がれていた）。
2. build-windows の paths-ignore が `records-out/**`（build-canon-records の
   書き戻し先）をカバーしていなかった。canon-records 側の `[skip ci]` が
   失われれば、書き戻し push が build-windows をトリガーし得た。

### 対策（コミット abaea9b3122f05f6165c7a10dfd32667f3b5e249）
`.github/workflows/build-windows.yml` に2点の変更:
- `on.push.paths-ignore` に `- 'records-out/**'` を追加。
- 書き戻しコミットメッセージを
  `ci: build result for run ${{ github.run_id }} [skip ci]` に変更。
- build-canon-records.yml は変更不要（dispatch 専用＋書き戻しに `[skip ci]` 済み）。
- ローカル作業ツリー（wiring-main2/tree/.github/workflows/build-windows.yml）
  にも同内容を反映済み。なお ci-build/tree・ci-build/gitwork 配下の旧コピーは
  旧版のまま（過去レーンの作業ツリー。本線はリモートブランチが正）。

### 対策の検証（実測）
- 修正コミット abaea9b3 の push では run が作られなかった。原因は修正コミット
  自身のメッセージに文字列 `[skip ci]` が含まれていたためで、
  **[skip ci] が実際に run を抑止することの裏返しの実証**になった。
- 検証のため build-windows を workflow_dispatch で手動起動（run **48767880922**、
  対象 abaea9b3）: 修正済みワークフローで正常に走り、書き戻しコミット
  **1be8241** のメッセージは `ci: build result for run 48767880922 [skip ci]`
  となり、その push による **後続 run は発生しなかった**。
  （run 自体の結論は failure だが、失敗ステップは §2 と同じ Step 6 の
  E0308 で、ワークフロー側の問題ではない。）

## 4. 現在のブランチ先端
1be8241（bot 書き戻し）← abaea9b3（ワークフロー修正）← faf98666（bot 書き戻し）
← 670dc25c（wiring push 本体）。

## 5. 残件
- §2 の E0308 修正（コードレーン担当）。修正が push されれば build-windows が
  通常どおり起動し、成功すれば artifact `openfo3-windows-x86_64` に
  fo3_main.exe／fo3_viewer.exe が入る。その後マネージャーがオーナー PC へ配置する。

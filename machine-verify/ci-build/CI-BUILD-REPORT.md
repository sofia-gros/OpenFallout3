# CI ビルド移行レーン 最終報告（再開レーン、2026-12-11）

## 結論

**push の準備は完了したが、GitHub への push は未実施。** ブロッカーは前任のコネクタ経路（App の 403／承認タイムアウト）ではなく、**この VM に GitHub への書き込み認証が存在しない**こと。オーナーの許可（gh CLI 使用可）を受けて git／gh CLI 経路へ切り替えたが、下記のとおり全ての認証経路が閉じていることを実測した。制約どおり、迂回は試みず停止した。

## 実測した認証状況（2026-12-11、本レーン）

| 経路 | 結果 |
|---|---|
| `gh auth status` | "You are not logged into any GitHub hosts"（未ログイン） |
| 環境変数 GH_TOKEN / GITHUB_TOKEN | 両方とも長さ 0（未設定）。`gh api user` は「GH_TOKEN を設定せよ」と返す |
| git credential helper | global／system とも設定なし |
| git HTTPS push | `fatal: could not read Username for 'https://github.com': terminal prompts disabled`（exit 128） |
| git SSH push（22番、および ssh.github.com:443） | egress プロキシ（198.19.0.1:3128）が接続をリセット。鍵交換以前のネットワーク段で遮断 |

読み取り専用の匿名 HTTPS は到達可能（`git ls-remote` で main HEAD = 4cba389853f727339831f5117caabc956d9c72d9 を確認、記録と一致）。

## 完了した準備（push 可能な状態で保存済み）

- 作業リポジトリ: `~/workspace/openfallout3/machine-verify/ci-build/gitwork/`
  - GitHub main を depth-1 で取得し、HEAD が記録どおり 4cba389 であることを照合。
  - ブランチ **`ci/windows-build`**（ワークフローの push トリガー名に一致）を作成。
  - ci-build/tree の内容を重ねた差分は、前任の実測どおり **接ぎ木3クレート（fo3_spine／fo3_main／fo3_generated）の追加＋Cargo.toml の members 追加＋.github/workflows/build-windows.yml の追加のみ**。削除・その他の変更なし（git status で再検証済み）。
  - コミット **66f0b1b**「ci: add Windows build workflow and graft crates (fo3_spine/fo3_main/fo3_generated）」、親は main@4cba389。git user.name/user.email はローカル設定済み（OpenFallout3 CI lane <ci-build@local>）。
- ワークフロー（前任作成、変更なし）: windows-latest、x86_64 release ビルド（fo3_viewer／fo3_main／fo3_generated）、call_edges.bin の base64 復元、exe の artifact 化（openfo3-windows-x86_64、保持14日）、結果ファイル ci-result/build-result.txt のブランチ書き戻し。

## 未実施（認証が前提）

- `git push origin ci/windows-build` — 未実施。**Actions の run id は存在しない**（run 自体が起動していない）。
- Actions のビルド結果確認、artifact の取得可能性確認 — push 後に実施。

## 再開手順（認証が用意されれば残りは数分）

1. VM で gh の認証を有効化する（例: オーナーが `gh auth login` を行う、またはトークンが環境／Secure Vault 経由で供給される）。鍵素材・トークンの値をチャットやファイルに書く必要はない。
2. `gh auth setup-git`（credential helper の設定）。
3. `cd ~/workspace/openfallout3/machine-verify/ci-build/gitwork && git push origin ci/windows-build` — push と同時にワークフローが起動する。
4. 結果の観測: ブランチ上の `ci-result/build-result.txt`（ワークフローが書き戻す）と公開 API（api.github.com/repos/sofia-gros/OpenFallout3/actions/runs）。

## 制約の遵守

- 鍵素材（SSH 秘密鍵・トークン・認証情報ファイル）には触れていない（読んでもコピーしてもいない）。SSH の疎通確認は鍵ファイルを開かずに行い、接続リセットの結果のみを記録した。
- オーナーの PC は不使用。リリース公開なし。公式台帳は変更なし。作業は ci-build/ 内に閉じ、cargo target は作っていない（本レーンではローカルビルド未実施）。ディスク空き 86G（開始時・終了時とも）。

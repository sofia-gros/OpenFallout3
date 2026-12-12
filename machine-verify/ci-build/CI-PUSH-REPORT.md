# CI push 実行レーン 最終報告（2026-12-11）

## 結論

**push と Actions 実行は完走した。build-windows は成功し、exe の artifact が取得可能な状態になった。**

- ブランチ `ci/windows-build` を GitHub の sofia-gros/OpenFallout3 に作成し、ワークフロー2本（build-windows.yml、build-canon-records.yml）を配置した。
- build-windows の最新 run（head 61d039e0）は **success**。artifact `openfo3-windows-x86_64` が上がっている。
- 起動・描画確認は CI では行っていない（本レーンの範囲外）。

## 資格情報と経路

- オーナーが Secure Vault 経由で登録した資格情報を、コネクタ `custom.github` として使用。ドキュメントは `~/workspace/custom-connectors/custom.github/CONNECTOR.md` に作成済み（作法は custom-connector-setup スキルに従った）。
- 検証（実測）: `GET /user` が HTTP 200 で login `sofia-gros`。`GET /repos/sofia-gros/OpenFallout3` の permissions は admin／push とも true。資格情報の値そのものは読み出していない（サロゲート経由のみ）。
- git の HTTPS push に資格情報を渡す経路は使わず、**Git Data API**（blobs → tree → commit → ref）で push を実施した。実行スクリプトは `push_via_api.py`（本ディレクトリ）。

## push の内容と検証

- ローカル正本: gitwork のコミット `66f0b1b`（親＝main@4cba389853f727339831f5117caabc956d9c72d9）。変更 148 ファイル（接ぎ木3クレート追加＋Cargo.toml members＋build-windows.yml）。
- 全 148 blob を API で作成し、**全 blob の SHA と最終 tree の SHA（aa8864e93410878f7cf9c04aeff39314e383b403）がローカル git のオブジェクト ID と完全一致**することを確認してから ref を作成した。
- API 側コミットは `17ec5120faa2ede1f7708bb6979904a863e80c59`（tree と親はローカルと同一。コミット SHA 自体はローカルの 66f0b1b と異なるが、内容は tree の一致で担保されている）。
- 2つ目のコミット `61d039e072c616361049418b4ec980d018a225b5` で `.github/workflows/build-canon-records.yml` を追加し、ref を更新した。
- その後、ワークフロー自身の結果書き戻しコミットによりブランチ先端は `51cc89bfd3d1ede8ba7fe2afbdc2e5658ae2744a`（ci-result/build-result.txt）。
- 途中で tree 作成リクエストが接続断で1回失敗したが、blob／tree／commit は内容アドレス型で冪等なため、再実行で安全に完走した（重複や不整合なし）。

## Actions の結果（実測、2026-12-11 03:18–03:24 UTC）

| run id | ワークフロー | head | 結果 |
|---|---|---|---|
| 48704813752 | build-windows | 17ec5120 | failure（ただし下記） |
| 48704815263 | build-windows | 61d039e0 | **success** |
| 48704815382 | build-canon-records | 61d039e0 | failure（下記） |

- run 48704813752: ビルド工程（release x86_64 ビルド）と artifact アップロードは **成功**。失敗したのは最終ステップ「Report result back to branch」のみ。原因は、実行中にマネージャー側が ref を 61d039e0 へ更新したため、旧 head 前提の書き戻しが競合したこと。run 48704815263 では同ステップも成功している。
- artifact: run 48704813752 から `openfo3-windows-x86_64`（id 16482652066、4,352,521 bytes）、run 48704815263 から同名 artifact（id 16483356728、4,352,520 bytes）。
- run 48704815382（build-canon-records）: step 3「Fetch f3_decomp (canon sources + get_vs2005.py)」で失敗し、後段はスキップ。今回はワークフローの配置までが範囲で、入力パッケージ（canon-records/）の prep が別途要ることは既知。fetch ステップ自体の失敗理由の切り分けは、記録生産の後続レーンで行うこと（ジョブログは API のリダイレクト仕様のため本レーンのヘルパーでは取得していない）。

## 残件

- build-canon-records の実行には、入力パッケージの prep と step 3 の失敗切り分けが必要（後続レーン）。
- CI 産 exe の起動・描画確認は未実施（GPU／画面のある環境が要る）。
- リリース公開はしていない。公式台帳は変更していない。オーナーの PC は使っていない。

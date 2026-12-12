# CI ビルド移行レーン STATUS

開始: 2026-12-11 08:2x JST（オーナー明言: 本人 PC でこのビルドを実行すると PC が 100% 落ちるため、PC ビルドは今後行わない。代替は GitHub Actions の Windows ランナー）
目標: 今朝 PC で通った構成（graft-tree＋fo3_generated 合算ビルド、x86_64 release）を GitHub Actions（windows-latest）で再現し、exe を artifact として取得可能にする。リリース公開はしない。公式台帳は変更しない。オーナーの PC には一切触らない。

## ディスク規律（マネージャー指示 2026-12-11）
- VM ディスク: 開始時 /home/hatch 空き 68G（250G 中）。60G を割ったら停止して報告。
- ツリー複製は ci-build/tree の1回のみ。cargo の target は ci-build 内に限定し、終了時に削除。
- 生成物・中間ファイルは本ディレクトリ内に閉じる。

## 前提確認（実測）
- ステージング正本: machine-verify/assembly64/work/tree（31MB、1,547 ファイル、UTF-8 21.3MB）。今朝 PC で x86_64 release ビルド成功・起動・描画確認まで到達した構成（ASSEMBLY-64-REPORT.md）。
- GitHub main（4cba389）の crates は 14 個。接ぎ木分 fo3_spine / fo3_main / fo3_generated は main に存在しない（ブランチ側で追加する差分）。
- VM の gh CLI は未ログイン、git credential helper も無し → push は GitHub コネクタ（push-files）経由のみ。コネクタの snapshot 制約: 1回あたり 2,000 ファイル / UTF-8 16MiB まで、バイナリ不可。
- バイナリは6件のみ: docs/*.png ×5（ビルド不要）と crates/fo3_spine/src/call_edges.bin（1.73MB、fo3_spine が include_bytes! で必要）。後者は base64 テキスト化して載せ、ワークフロー内で復元する。
- VM ツリー内の fo3_generated は旧形式 lib.rs（包み無し）で、そのままではコンパイルできない。修正済み make_generated_crate.py で再生成し、VM の Rust ツールチェーン（~/.cargo/bin）で fix_generated.py 相当の機械的選別を行う（fo3_generated は依存ゼロのため単体ビルドで選別可能）。
- GitHub MCP には Actions の dispatch／状態取得ツールが無い。観測は公開 API（api.github.com の actions/runs）と、ワークフロー自身がブランチへ書き戻す結果ファイル（ci-result/build-result.txt）で行う。

## 進行
- 08:2x 前提確認完了。ツリー複製と fo3_generated 再生成へ。
- ci-build/tree にツリー複製（1,547 ファイル、31MB、検証済み）。空き容量は複製後も 68G を維持。
- fo3_generated を修正済み make_generated_crate.py で再生成（包み形式、134 モジュール）。VM の cargo 1.100.1 で fix_generated 相当の機械的選別を実施: **131 モジュールで standalone ビルド OK**（除外 3 件: m_007bca90 / m_00b66700 / m_00d9e860。PC の 563→522 と同じ方式）。選別結果は tree へ反映済み、check-crate と target は削除済み。
- call_edges.bin を base64 化し tree/crates/fo3_spine/src/call_edges.bin.b64（2.34MB）として配置。ワークフロー内で復元する。
- GitHub main の Cargo.toml とローカルツリーの差分は接ぎ木 3 クレートの追加のみと実測で確認（ツリーの出自＝main@4cba389＋接ぎ木＋生成クレートで確定）。
- ワークフロー .github/workflows/build-windows.yml を tree 内に作成済み（windows-latest、timeout 240 分、rust-cache、artifact upload、結果ファイルのブランチ書き戻し付き）。
- **停止中（承認待ち）**: ブランチ作成 create_branch は GitHub App 側 403（Resource not accessible by integration）。代替として push-files でのブランチ同時作成を試みたが、**egress 承認がタイムアウトし未実行**。push 本体は未実施。承認が得られれば、manifest 作成→2バッチ push→ワークフロー push の順で即再開できる状態。
- 未実施: ブランチ作成、ツリー push、Actions 実行と結果確認、CI-BUILD-REPORT.md。

## 再開レーン（2026-12-11、git／gh CLI 経路）

- オーナー明言「GitHub CLI（gh）は使っていい」を受け、コネクタ経路を破棄し git／gh CLI で再開。
- 作業リポジトリを ci-build/gitwork/ に構築: GitHub main を depth-1 取得（HEAD 4cba389、記録と照合一致）、ブランチ **ci/windows-build** を作成、tree を重ねた差分が接ぎ木3クレート＋Cargo.toml＋ワークフローのみであることを git status で再検証、コミット **66f0b1b** を作成。push 可能な状態で保存済み。
- **新たなブロッカー（実測）: この VM には GitHub 書き込み認証が無い。** gh 未ログイン、GH_TOKEN／GITHUB_TOKEN は空、credential helper なし、HTTPS push は Username を読めず失敗（exit 128）、SSH は egress プロキシが接続リセット（22番・443番とも）。制約どおり迂回せず停止。
- CI-BUILD-REPORT.md を作成済み（認証状況の実測表と、認証が用意された後の再開手順を記載）。Actions は未起動のため run id は存在しない。

## CI push 実行レーン（2026-12-11、Secure Vault 資格情報＋Git Data API）

- オーナーが GitHub トークンを Secure Vault 経由で登録（コネクタ custom.github として接続）。コネクタドキュメントを ~/workspace/custom-connectors/custom.github/ に作成し、GET /user（login sofia-gros）と対象リポジトリの push 権限を実測で確認。資格情報の値は読み出していない。
- push は Git Data API で実施（push_via_api.py）: 148 blob と tree の SHA がローカル 66f0b1b と完全一致することを検証してから ref を作成。API 側コミット 17ec5120（内容は同一）＋ build-canon-records.yml 追加コミット 61d039e0 でブランチ ci/windows-build を作成。
- Actions: build-windows run 48704815263（head 61d039e0）が **success**、artifact openfo3-windows-x86_64 を確認。先行 run 48704813752 はビルド成功・結果書き戻しステップのみ競合で failure。build-canon-records run 48704815382 は step 3（f3_decomp 取得）で failure（配置までが今回の範囲、切り分けは後続レーン）。
- 最終報告: CI-PUSH-REPORT.md。

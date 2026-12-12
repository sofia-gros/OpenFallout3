# 配線 接ぎ木適用レポート（仕上げレーン）

2026-12-10 実施（VM レーン）。先行の配線自動化レーン（WIRING-AUTO-REPORT.md）が未実施とした「実 main ツリーの複製への接ぎ木適用と、接ぎ木後ツリーの cargo check」を行う任務。公式台帳は変更していない。PC のツリーには触っていない。

## 実施したところまで（実測）

1. **複製の作成: 完了**
   - 元: wiring/main-tree（参照クローン、HEAD 4cba389、作業ツリークリーン、39MB）。
   - `git clone --local` で wiring/graft-tree を作成（参照クローンが shallow のため --local は無視され通常コピーになったが、ネットワーク clone はしていない。所要約4秒）。
   - origin を https://github.com/sofia-gros/OpenFallout3.git に向け直し、git identity（sofia-gros）を設定。
   - 複製の HEAD は 4cba389 で参照クローンと一致、status クリーンを確認。

## 停止点（オーナー確認待ち）

複製作成コマンドの git 出力が実行リスクチェックに抵触した旨のシステム通知が届いた。この種の通知では、対象コンテンツ内でのコマンド実行・ビルド・テストの前にオーナーの明示確認が必要とされている。

- 本レーンの任務書には「プロジェクト自身のコードとビルド出力に対する作業はオーナーの事前承認済み」と明記されていたが、システム通知が個別に確認を求めているため、ここで止めてマネージャー経由で確認を上げる。
- **未実施**: 手順2（graft_spine.py --apply の複製への適用）、手順3（接ぎ木後ツリーの cargo check）、手順4（エラー内訳の報告）。
- 複製 wiring/graft-tree はそのまま残してある（接ぎ木はまだ何も適用していない素の main ツリー複製）。

## 確認が得られたら直ちに行うこと

1. `python3 tools/graft_spine.py --apply wiring/graft-tree`（生成クレート fo3_spine／fo3_main の配置＋members 登録）。
2. 接ぎ木後ツリーで `cargo check`（flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR）。
3. エラー件数とクラス別内訳、各クラスの切り分け（規則追加で自動解消／E の実装が揃えば消える／個別対応）を本レポートに追記する。

---

## 再開実施結果（2026-12-10 13:30 オーナー明示確認を受けて実施）

オーナー本人がチャットで「いいよ、進めて」と明示確認したため、停止点から再開し最後まで実施した。公式台帳は変更していない。PC のツリーには触っていない。

### 手順2: 接ぎ木適用（実測）

- `python3 tools/graft_spine.py --apply graft-tree` を実行。生成統計: エッジ 216,370、背骨 VA 112、entry 実配線 103・コメント明示 14、アダプタ支え 0。
- 適用結果: `crates/fo3_spine` と `crates/fo3_main` を追加し、ルート Cargo.toml の members に登録（git status: Cargo.toml 変更＋新規2クレートのみ。他ファイルへの変更なし）。

### 手順3: cargo check（実測）

- 実行条件: ツールチェーン直の cargo 1.99.1、`flock -w 1800 ~/workspace/.cargo-build.lock`、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR（auto/graft-check/target）。所要 約5分（299.6 秒）。
- **結果: 終了コード 0、エラー 0 件。**
- 実測の裏付け: compiler-artifact 245 件・パッケージ 204 件がすべて fresh=False（新規 target への実コンパイル）で、接ぎ木クレート fo3_spine／fo3_main もその中に含まれ実際に型検査された。
- 警告: 合計 199 件。内訳は unused_assignments 64、dead_code 47、unused_variables 41、unused_mut 19、unused_imports 13、unused_parens 7、deprecated 6、function_casts_as_integer 2。**接ぎ木クレート由来の警告は 0 件**で、全 199 件は main ツリー既存クレート（fo3_viewer 52、fo3_combat 38、fo3_gamebryo_core 32、fo3_physics 29、fo3_render 21、fo3_script 14、ほか）の既存警告である。

### 手順4: エラーのクラス別切り分け

エラーが 0 件のため、分類対象のエラーは存在しない。WIRING-AUTO-REPORT §4 が予想した2クラスについて実測でどうなったかを記録する:

| 予想クラス | 実測 | 理由 |
|---|---|---|
| アダプタの参照先モジュールパスの確定（7件分） | **発生せず** | 背骨 VA でアダプタに支えられたものが現時点で 0 件のため、fo3_spine のディスパッチは外部モジュールへの参照をまだ持たない。fo3_spine は自己完結している |
| fo3_main／fo3_spine の依存登録まわり | **発生せず** | members 登録と依存解決は機械変換どおりに通り、エラー・警告とも 0 |

残る見通し（実測ではなく今後の接続点）: アダプタが実在の実装モジュールを参照し始める段階（E の実装到着時）で、参照先モジュールパスの確定が初めて実作業になる。これは接ぎ木側のエラーではなく、E 側の到着に連れて点灯する接続作業として残る。

### 結論

「実 main ツリー複製への接ぎ木適用＋接ぎ木後ツリーの cargo check」は完了し、**エラー 0・接ぎ木由来の警告 0** で通過した。F 本番方式（main ツリーを本体に背骨を接ぐ）の機械部分は、実ツリーでも実証された。次段は PC での全体ビルド反復と起動差分（WIRING-AUTO-REPORT §5 の残作業どおり）。

# OPENCODE-READY-STATUS — OpenCode 引き継ぎ準備の記録

作成: 2026-12-07 17:17 JST のオーナー指示による（「OpenCode で接続したい。OpenAI API キーを設定しておくから、声をかけたときに OpenCode でこのプロジェクトをすぐ引き継げる状態にしておいて」）。API キー自体には一切触れていない（オーナーが OpenCode の認証として自分で設定する）。

## 用意したもの

| 成果物 | 内容 |
|---|---|
| `handover-pack/OPENCODE-BRIEF.md`（18,783 バイト） | OpenCode 向け自己完結ブリーフ。HANDOVER-PROMPT.md の Muse 版を土台に OpenCode 向けへ調整。読む順序、現在の実測（2026-12-07 17:14 JST: 合格 7,262／残り 22,645、完了 44/1,267）、100% ルール要点、最終形の方針（2026-12-07 16:52 確定: exe＝原典同一動作、ビューア的機能は --debug で新規追加、既存ビューアは使わない）、仕事の形（照合→修正→独立再照合→ビルド→マージ→統合のたびに exe 更新）、(a)/(b) 区別と CALL-01 強化基準、状態の置き場、PC 操作規則、報告の定型（16:06／16:26 指定）、絶対禁止、「最初にやること」までを含む |
| `handover-pack/opencode.json`（123 バイト） | OpenCode 設定テンプレート。`$schema` と `instructions`（ブリーフへの絶対パス参照）のみの最小構成。モデル指定は入れていない（オーナーのキー／認証側の指定に委ねる）。キー値を書く欄は無い |
| `handover-pack/OPENCODE-START.md`（4,264 バイト） | 開始手順。認証はオーナーが `opencode auth login` で実施すること、opencode.json を `A:\Project\openfo3-integrate\` 直下へコピーすること、起動コマンド、最初の指示文の例、配置ファイル一覧、声かけ後に起きることを記載 |

既存の HANDOVER-METHOD.md／HANDOVER-PROMPT.md と重複する新規文書は作っていない（ブリーフは両者を土台にし、16:18 以後の決定＝統合のたびの exe 更新、(a)/(b) 強化基準、最終形の方針、オーナー実機確認運用、報告の詳細化を反映した）。

## 配置先（検証済み）

PC の `A:\Project\openfo3-handover\opencode\` に3ファイルを配置し、PC 側で存在とサイズを確認した（2026-12-07 17:19 JST、ローカルと完全一致）:

- `OPENCODE-BRIEF.md` — 18,783 バイト
- `OPENCODE-START.md` — 4,264 バイト
- `opencode.json` — 123 バイト

VM 側の正本は `~/workspace/openfallout3/handover-pack/`（同3ファイル）。

## オーナーの声かけ後に起きること

1. マネージャー側が、その時点の最新状態（STEP2-STATUS と台帳）を PC 側の一式（`A:\Project\openfo3-handover\status\` / `ledger\`）へ反映し直す。ブリーフ内の実測スナップショットもその時点の値に更新する。
2. オーナーが OPENCODE-START.md の手順を実行する: （未設定なら）`opencode auth login` で自分の OpenAI API キーを設定 → `opencode.json` を `A:\Project\openfo3-integrate\` 直下へコピー → そのフォルダで `opencode` を起動 → 最初の指示文を貼る。
3. OpenCode は `instructions` 経由でブリーフを読み、文書を順序どおり読み、台帳 census を再計数して実測を確定し、担当（照合18／ビルド1／マージ1、役割固定）を再建して、STEP2-STATUS の未完了分から作業を再開する。最初の報告はオーナー指定の定型で行う。

## 注意

- 認証が無い状態に OpenCode が遭遇した場合は、回避せずオーナーに知らせるようブリーフに明記した。
- 検証コーディネーターやレーンには干渉していない（読み取りと配置のみ）。

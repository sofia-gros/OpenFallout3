# OpenFallout3

<p align="center">
  <img src="docs/5.png" alt="OpenFallout3 Character & NPC Assembly" width="850">
</p>

<p align="center">
  <img src="docs/6.png" alt="出産シーン — CG00 (Vault 101)" width="850">
</p>

<p align="center">
  <strong>Fallout 3 (Gamebryo 2.6) エンジンを Rust でゼロから再実装するオープンソースプロジェクト（開発中）</strong>
</p>

## プレイ動画

[![OpenFallout3 実機プレイ動画](https://img.youtube.com/vi/g_dMAandEzE/hqdefault.jpg)](https://youtu.be/g_dMAandEzE)

https://youtu.be/g_dMAandEzE

<p align="center">
  <strong>日本語</strong> | <a href="README.en.md">English</a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.80%2B-orange.svg?logo=rust" alt="Rust 1.80+"></a>
  <img src="https://img.shields.io/badge/Graphics-wgpu%20(Vulkan%2FDX12%2FMetal)-blue.svg?logo=wgpu" alt="wgpu (Vulkan/DX12/Metal)">
  <img src="https://img.shields.io/badge/Physics-Rapier3D-red.svg" alt="Rapier3D">
  <img src="https://img.shields.io/badge/Architecture-Gamebryo%202.6-success.svg" alt="Gamebryo 2.6">
  <img src="https://img.shields.io/badge/Tests-6000%2B%20Passing-brightgreen.svg" alt="Tests: 6000+ Passing">
</p>

## 現在できること

- **完全なロードオーダー読み込み** — 本体と5つの DLC を含む読み込み順を解決し、ゲームデータを読み込む。
- **ワールドの描画と歩行** — 屋外のワールドスペースと室内セルを描画し、その中を歩いて回れる。
- **キャラクターとアニメーション** — NPC を服装・装備・髪型まで組み立てて描画し、キーフレームアニメーションを再生する。
- **移動と当たり判定** — 地形や建物に沿って移動し、斜面や階段を上り下りする。
- **セーブデータ** — 原典のセーブを読み込み、書き戻すことができる。
- **ムービー再生** — ゲーム内の Bink ムービーを再生する。

<p align="center">
  <img src="docs/1.png" alt="Capital Wasteland World Space" width="750">
</p>

<p align="center">
  <img src="docs/2.png" alt="Megaton Interior Cell Walkthrough" width="750">
</p>

## ソースからビルド

動作には以下が必要です。

- **Rust** — 1.80 以上（最新の stable 推奨）
- **Fallout 3 のゲームデータ** — Steam 版または GOG 版の正規インストール（`Fallout3.esm` と `Data/*.bsa`）
- **GPU** — Vulkan 1.2、DirectX 12、Metal のいずれかに対応した環境

```bash
git clone https://github.com/sofia-gros/OpenFallout3.git
cd OpenFallout3
cargo build --release
```

ゲームの起動例です。

```bash
# ニューゲームで起動する
cargo run --release -p fo3_game -- newgame "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
```

テストは全ワークスペース分が用意されています（6,000件超）。

```bash
cargo test --workspace
```

<p align="center">
  <img src="docs/3.png" alt="Havok Collision Wireframes" width="750">
</p>

<p align="center">
  <img src="docs/4.png" alt="Exterior Exploration and Terrain Physics" width="750">
</p>

## プロジェクトの現状

本プロジェクトは開発中であり、完成したゲームではありません。

ゲーム本体 (`fo3_game`) が起動し、ニューゲームから **Vault 101 序盤 (CG00〜CG02) を経て GOAT 試験当日 (CG03) の教室到着まで**、実機で進行することを確認しています。

実機で確認済みの進行範囲:

- **CG00 (出産シーン)** — Bink ムービー、遺伝子プロジェクターでのキャラメイク（性別・種族・顔・髪・名前）、Camera1st モーション
- **CG01 (幼児編)** — 父親・アマタとの会話、音声・リップシンク・字幕進行
- **CG02 (10歳の誕生日)** — Pip-Boy 3000 授与、BB ガン射撃・ラッドローチ戦、父親との写真撮影イベント（ANIO `aoCamera.NIF` / `CameraFlash.NIF` 複数アタッチ・トリガー判定）
- **CG03 (GOAT 試験当日)** — 父親との会話完了による操作復帰（`6 -> 10`）、教室・生徒イベントへの遷移と着席トリガー到達

接続済みの主なもの:

- クエスト・会話・条件評価 (`QUST` / `DIAL` / `INFO` / `CTDA`)
- スクリプト VM とトリガーボリューム
- HUD・通知・Pip-Boy・Pause メニュー・ゲーム内時計
- ドアの鍵・キー判定、NavMesh 経路探索、家具着席 (`BSFurnitureMarker` / `FURN.MNAM`)
- 原典仕様のカメラ（アニメーションする Camera1st ノード）・V.A.T.S. 基盤

既知の課題・現在修正中の項目:

- **CG03 / GOAT 試験会場** — `DisablePlayerControls 0 0 1` の省略引数既定値（`FUN_00527950`）による視点回転・視点切替ロック（ソース修正済み・次回ビルド反映待ち）、プロジェクター背後壁 (`VRmWallScreen01`) のルート変換二重適用、生徒 7 名の `Find` 家具着席未対応によるステージ進行停止 (`55 -> 60`)
- **NPC AI / アニメーション / 家具** — 非椅子マーカー (`WallMarker` 等) への誤着席、着席位置・向き整合、発話中の移動継続・対面維持、旋回時の逆向き歩行（ムーンウォーク）、単発アイドル終了遷移
- **プレイヤー着席カメラ** — 着席時の向き同期・アイレベル補正・三人称視点切替

完成版のリリース時期は未定です。

本ソフトウェアに Fallout 3 のゲームアセット（テクスチャ、メッシュ、サウンド、マスターファイル等）は含まれていません。動作には、利用者自身が所有する正規のゲームデータが必要です。本プロジェクトは Bethesda Softworks および ZeniMax Media と提携・承認・支援の関係にはありません。すべての商標はそれぞれの所有者に帰属します。

## ライセンス

MIT ライセンスで公開しています。詳細は [LICENSE](LICENSE) を参照してください。

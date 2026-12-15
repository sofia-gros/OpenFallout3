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

ビューアの起動例です。

```bash
# メガトンのワールドスペースを開く
cargo run --release -p fo3_game -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "MegatonWorld"

# モリアティの酒場（室内セル）を開く
cargo run --release -p fo3_game -- cell "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "MegatonMoriartysSaloon"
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

ゲーム本体 (fo3_game) が起動し、ニューゲームから出産シーン (CG00) を経て幼児編 (CG01) の開始まで、実機で進行することを確認しています。クエストと会話の流れ、音声と字幕、性別・名前・種族のキャラメイクまでが通っています。

接続済みの主なもの:

- クエストと会話の流れ
- HUD と通知
- ゲーム内時計
- ドアの鍵・キー判定
- 原典仕様のカメラ（アニメーションする Camera1st ノード）

現在は、実機で挙動を原典と照合しながら、残りのメニューや演出、DLC 側の条件などを順に接続している段階です。各部の挙動は、原典の動作に合わせて実装しています。完成版のリリース時期は未定です。

本ソフトウェアに Fallout 3 のゲームアセット（テクスチャ、メッシュ、サウンド、マスターファイル等）は含まれていません。動作には、利用者自身が所有する正規のゲームデータが必要です。本プロジェクトは Bethesda Softworks および ZeniMax Media と提携・承認・支援の関係にはありません。すべての商標はそれぞれの所有者に帰属します。

## ライセンス

MIT ライセンスで公開しています。詳細は [LICENSE](LICENSE) を参照してください。

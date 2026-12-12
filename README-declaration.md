# OpenFallout3

<p align="center">
  <img src="docs/5.png" alt="OpenFallout3 Character & NPC Assembly" width="850">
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
  <a href="https://wgpu.rs/"><img src="https://img.shields.io/badge/Graphics-wgpu%20(Vulkan%2FDX12%2FMetal)-blue.svg?logo=webgpu" alt="wgpu"></a>
  <a href="https://rapier.rs/"><img src="https://img.shields.io/badge/Physics-Rapier3D-red.svg" alt="Rapier3D"></a>
  <a href="AGENTS.md"><img src="https://img.shields.io/badge/Architecture-Gamebryo%202.6-success.svg" alt="Gamebryo 2.6"></a>
  <img src="https://img.shields.io/badge/Tests-3028%20Passing-brightgreen.svg" alt="Tests: 3028 Passing">
</p>

---

## 概要 (Overview)

**OpenFallout3** は、Bethesda Softworks の金字塔 RPG『Fallout 3』を最新の PC 環境で快適・堅牢・高フレームレートでプレイできるようにすることを目指し、ゲーム基盤エンジン（Gamebryo 2.6）を Rust 言語によってゼロから愚直に再実装するオープンソースプロジェクトです。

Morrowind の再実装プロジェクトである OpenMW などの先例に学びつつ、オリジナルのバイナリ形式（マスターファイル `Fallout3.esm`、アーカイブ `*.bsa`、メッシュ `*.nif`、キーフレームアニメーション `*.kf`）を直接読み込み、レンダリング、骨格スキニング、剛体アタッチメント、レベルドアイテム解決、Havok コリジョンデータの変換と物理演算、リアルタイムキャラクターコントローラーを最新の低レベルグラフィックス API（wgpu）上に構築しています。本体と全 DLC を含む完全なロードオーダー読み込みとワールドの描画・歩行は動作しています。スクリプト VM、戦闘・VATS、AI、セーブ/ロード等のゲームシステムは部品として実装・検証が進んでおり、ゲームとして統合する作業と、エンジン全体の挙動の精度向上と検証を継続しています。

## プロジェクトの現状 (Project Status)

**本プロジェクトは開発中であり、完成したゲームではありません。** 現在の到達点は次のとおりです。

- エンジンとゲームシステム全体を対象とした実装の第一巡は書き終え、現在はそれらの部品を一つずつ検証しながら単一のツリーへ統合する段階にあります。
- 現在起動できるビルドはビューアです。本体と全 DLC を含む完全なロードオーダーでワールドが読み込め、描画と歩行ができ、既存セーブの読み込みと書き戻しが動作します。
- 実プレイのクエスト／会話の流れ、HUD、ゲーム内時計、ドアの鍵・キー判定、オリジナルのゲームカメラは、現在の起動可能ビルドにはまだ接続されていません。

完成版のリリース時期は未定です。進捗は本リポジトリの更新履歴でお知らせします。

---

## 主な機能とアーキテクチャ (Key Features)

### 1. アセット・バイナリパーサー (`crates/fo3_*`)
- **fo3_esm**: `Fallout3.esm` の直接ストリーミング走査。`CELL`, `REFR`, `LAND`, `STAT`, `DOOR`, `LIGHT`, `NPC_`, `ARMO`, `HAIR`, `LVLI` レコードのデシリアライズに対応（データ読み込み層。読み込んだデータを扱う処理系の実装状況はロードマップ参照）。
- **完全なロードオーダー対応**: 本体 `Fallout3.esm` と全 DLC（Operation: Anchorage / The Pitt / Broken Steel / Point Lookout / Mothership Zeta）を含むプラグイン読み込み順の解決と、全レコード種別のパース。
- **レベルドアイテム (LVLI) 再帰展開エンジン**: 多重にネストされた配給リスト（武器・防具・弾薬）を幅優先探索 (BFS) で末端の具象アイテムまで自動解決。
- **fo3_bsa**: Bethesda Archive 形式 (BSA v104) のハッシュインデックス検索、zlib リアルタイムストリーミング解凍。
- **fo3_vfs**: 複数の BSA アーカイブとルーズファイルを統合し、Windows/POSIX 間の大文字小文字・パスセパレータ差分を透過的に吸収する仮想ファイルシステム。
- **fo3_nif**: Gamebryo 2.6 NIF (`v20.2.0.7`, `User Version 11`, `User Version 2 34`) のバイナリブロック解析。`NiNode`, `BSFadeNode`, `NiTriShape`, `NiTriStrips`, `NiAlphaProperty`, `bhkRigidBody`, `bhkPackedNiTriStripsShape`, `NiSkinInstance`, `BSDismemberSkinInstance` を忠実に再現。

<p align="center">
  <img src="docs/1.png" alt="Capital Wasteland World Space" width="750">
</p>

### 2. GPU レンダリングエンジン (`crates/fo3_render`, `crates/fo3_viewer`)
- **wgpu (Vulkan / DirectX 12 / Metal)**: 高効率かつモダンな低レベル描画パイプライン。
- **マテリアル & シェーダー表現**: ディフューズマップ、法線マップ（Tangent / Bitangent 従法線ベクトル計算対応）、グローマップのサンプリング。
- **ランドスケープ（地形）マルチテクスチャリング**: セル単位のベーステクスチャ（BTXT）および標高・傾斜に基づくブレンドレイヤー（ATXT）のアルファ合成スプラット。
- **Gamebryo レンダリングシーケンス準拠**: 不透明パス（深度書き込みあり）と、カメラ距離ソートを伴う半透明（アルファブレンド / アルファテスト）パスの厳格な分離。
- **ライティング・環境再現**: ディレクショナルライト（太陽光）、セルアンビエントライト、環境フォグ、配置点光源（LIGHT レコード）を再現。
- **シャドウマッピング & 天候・イメージスペース効果**: 2048 テクセルの PCF シャドウマップ、気象（`WTHR`）とイメージスペース調整（`IMGS` / `IMAD`）による空・霧・色調の再現。

<p align="center">
  <img src="docs/2.png" alt="Megaton Interior Cell Walkthrough" width="750">
</p>

### 3. 物理エンジン・キャラクタコントローラー (`crates/fo3_physics`)
- **Havok コリジョン変換**: NIF 内の Havok 物理ブロック（Box, Sphere, Capsule, ConvexHull, TriMesh）および ESM の LAND 標高グリッドを物理エンジンへマッピング。
- **剛体衝突 & ワイヤーフレーム可視化**: 複雑な複合形状（Compound）や複数メッシュの結合処理。デバッグ用の物理ワイヤーフレーム描画をリアルタイムトグル可能。
- **Kinematic Character Controller (KCC)**: 重力加速度、斜面登坂、階段の自動昇降（ステップイン）、接地判定、衝突スライド移動を実装。
- **ハイブリッドカメラ**: 全体周回用オービットカメラと、一人称ウォークスルー歩行モードのワンキー切り替え。

<p align="center">
  <img src="docs/3.png" alt="Havok Collision Wireframes" width="750">
</p>

### 4. キャラクター・スキニング & アニメーション & 装備システム (`crates/fo3_render`, `crates/fo3_esm`)
- **NiSkinData / BSDismemberSkinInstance スキニング**: スケルトンボーン階層への頂点ウェイト変形、バインドポーズ逆行列計算、四肢切断ゴアキャップの初期カリング。
- **Gamebryo KF キーフレーム再生**: `NiTransformInterpolator`（線形/Slerp補間）および B-Spline 補間（Cox-de Boor基底）による骨格姿勢制御。
- **ボーンオーバーライド保全 (`BoneTransformOverride`)**: 移動キーのない関節の並進量を潰さず、手首・指関節の正確な関節長・スパン（約 9.8 units）を数学的に維持。
- **マルチパーツアクター合成**:
  - **頭部**: 人種別頭部メッシュ、眼球（左右）、口内（上下歯・舌）の剛体追従（`Bip01 Head`）。
  - **衣装・防具**: 胴体服、帽子、ヘルメット、手袋のスロット自動判定。ヘルメット時の頭髪非表示、帽子着用時の刈り込み髪型（`Hat` シェイプ）の排他カリング。
  - **手部**: 手袋装備時の手袋 NIF 優先ロード、男女別素手メッシュの自動割り当て。
  - **武器マウント**: 右手配下の `"Weapon"` ボーン（位置: X=49, Y=1.8, Z=81）へのライフル・ピストル・警棒等の自動アタッチ。
  - **髪色ティント**: `HCLR` カラー定義および自然なフォールバックパレットによる正確な髪色再現。

<p align="center">
  <img src="docs/4.png" alt="Exterior Exploration and Terrain Physics" width="750">
</p>

---

## 主な実装更新履歴 (Major Updates & Changelog)

| 日付 | マイルストーン・実装内容 | 主な更新コンポーネント |
| :--- | :--- | :--- |
| **2026-12-07** | **実装の第一巡が完了し、検証・統合フェーズへ移行 (First Full Implementation Pass Complete — Verification & Integration Phase)**<br>・エンジン本体とゲームシステム全体を対象とした実装の第一巡を書き終えた<br>・現在は部品ごとに検証しながら単一のツリーへ統合する作業を進めている（実プレイで一貫して動作する完成状態ではない） | 全クレート |
| **2026-12-05** | **ゲームシステム部品の実装と検証: 戦闘・VATS・AI・キャラクター (Game System Parts: Combat, VATS, AI, Character)**<br>・**戦闘 & VATS**: 武器・弾薬データに基づくダメージ計算、命中・クリティカル判定、VATS の確率計算を部品として実装し、差分検証を通過（ターゲティング等の実プレイへの統合は実装中）<br>・**AI パッケージ**: `PACK` パッケージの処理（移動・待機・追従・戦闘行動）と経路探索（`NAVM` ナビメッシュ）を部品として実装・検証（実プレイで NPC を動かす統合は実装中）<br>・**キャラクター & Pip-Boy**: キャラクター生成、ステータス・Perk・インベントリ管理、Pip-Boy 画面の各ページを部品として実装（実プレイでの表示・操作は実装中） | `fo3_esm`<br>`fo3_script`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-12-04** | **セーブデータ & メディア (Save Data & Media)**<br>・**セーブデータ読み書き**: 実際のセーブデータを読み込み、バイト一致で書き戻せる往復処理を実装（プレイ中のセーブ / ロード操作への接続は実装中）<br>・**会話音声 & リップシンク**: `INFO` 会話音声データと `.lip` リップシンクデータの読み込み・解析（実プレイでの会話再生は実装中）<br>・**ムービー**: Bink 形式ムービー全35本のデコード検証（外部デコーダ経由。エンジン内再生は実装中） | `fo3_esm`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-12-04** | **環境・天候・レンダリング強化 (Environment, Weather & Rendering)**<br>・**天候表現**: `WTHR` 天候定義に基づく空・雲・霧・降水の表現（時間経過による遷移はゲーム内時計の実装待ち）<br>・**イメージスペース効果**: `IMGS` / `IMAD` による被写界深度・色調補正等の画面効果<br>・**シャドウマッピング**: 2048 テクセル PCF シャドウによる動的影 | `fo3_render`<br>`fo3_viewer` |
| **2026-12-03** | **データ基盤: 完全ロードオーダー & スクリプト実行基盤 (Data Foundation: Load Order & Scripting)**<br>・**完全なロードオーダー**: 本体 + 全 DLC のプラグイン解決と全レコード種別のパース完了<br>・**スクリプト VM**: ゲーム内スクリプトバイトコードの解釈実行エンジンを部品として実装（全スクリプトでの差分検証を通過。実プレイへの接続は実装中）。条件式（`CTDA`）評価エンジン（対応関数は実装・検証中）<br>・**効果システム（部品）**: マジックエフェクト（`MGEF`）のアーキタイプに基づく効果適用・バランス計算の実装と検証 | `fo3_esm`<br>`fo3_bsa`<br>`fo3_script` |
| **2026-09-13** | **Phase 10: イベント駆動スクリプトシステム & クエスト進行 (Event-Driven Scripting & Quest Engine)**<br>・**オブジェクトスクリプト & イベントブロック結合**: `REFR` / `DOOR` / `CONT` / `ACTI` の `SCRI` サブレコード解決、`Begin OnActivate` / `OnAdd` / `OnEquip` / `GameMode` ブロック別ディスパッチ（部品として実装）<br>・**イベントディスパッチャー & アクティベート抑制**: `OnActivate` 優先実行と、スクリプト内 `Activate()` による遅延開閉の処理を部品として実装（実プレイの操作への接続は実装中）<br>・**VM 命令セット & 制御構造拡張**: `If` / `ElseIf` / `Else` / `EndIf` 構文解析、変数代入、オブジェクト参照修飾命令 (`Ref.Command`)、`SetStage` / `GetStage`<br>・**メガトンでの検証ケース**: 「Moriarty's Saloon」を題材に、スクリプトのステージ進行処理を部品として実装・単体検証（会話・ターミナル操作・キャビネット解錠を含むクエスト進行は、現在の起動可能ビルドでは動作しない） | `fo3_esm`<br>`fo3_script`<br>`fo3_viewer` |
| **2026-09-13** | **Phase 9: スクリプト VM & 会話・2D UI レンダラー (Script VM & Dialogue UI)**<br>・**フォント & 2D UI レンダラー (`crates/fo3_render/ui`)**: 実機 `.fnt` (OpenMW `fontloader.cpp` 準拠) パース、フォールバックビットマップフォント、最前面 2D オーバーレイ描画パイプライン<br>・**ESM スクリプト・会話・ターミナル解析 (`crates/fo3_esm`)**: `SCPT` (バイトコード/ソース/ローカル変数)、`GLOB`、`DIAL` / `INFO` (24バイト `CTDA` 条件式 / Result Script)、`TERM` (メニュー項目・本文・Result Script)<br>・**スクリプト VM エンジン (`crates/fo3_script`)**: 条件式評価エンジン、ローカル/グローバル変数ストレージ、クエストステージ進行、所持品判定・付与、解錠状態管理、Result Script 実行<br>・**会話ダイアログ & ターミナル UI（部品）(`crates/fo3_viewer/ui`)**: `dialog_menu.xml` / `terminal_menu.xml` 準拠レイアウトとリアルタイムフォントレンダリングを部品として実装（実プレイでの会話・ターミナル操作への接続は実装中） | `fo3_esm`<br>`fo3_script`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-09-12** | **Phase 6-D: GPU ハードウェアスキニング (GPU Skinning Engine)**<br>・**ボーンパレット Uniform バッファ (`GpuBonePalette`)**: 毎フレームの CPU 頂点スキニングおよび頂点バッファ再転送 (`write_buffer`) を撤廃し、シェーダー内での 4 ボーン LBS (Linear Blend Skinning) へ完全移行<br>・**Gamebryo 2.6 `NiSkinPartition` パイプライン**: NIF パーティションのボーンパレットインデックス・ウェイトを GPU 頂点属性 (`location 6, 7`) として転送し、80 ボーンの合成行列 $P_k = M_{\text{bone}} \cdot B_{\text{bone}} \cdot S_{\text{root}}$ を GPU 上で並列評価<br>・**アクターアニメーション描画の大幅な高速化**: 複数 NPC の同時描画時の CPU 負荷を最小化 | `fo3_render`<br>`fo3_viewer` |
| **2026-09-12** | **装備品解決エンジン & アクタービジュアル修正**<br>・**レベルドアイテム (`LVLI`) 再帰展開**: ネストされた配給リストを BFS 走査し、Vault 101 警備員のヘルメット・服・武器や Lucas Simms の中国軍アサルトライフル等の装備欠損を解決<br>・**Havok コリジョン誤認識防止**: 武器 NIF の `ColGroupInfo` 誤認を排除し、右手の `"Weapon"` ボーンへ銃・近接武器を正確にマウント<br>・**剛体 Uniform 初期同期**: 帽子・ヘルメット・髪型・武器の初期姿勢バッファ同期<br>・**指先潰れ解消 (`BoneTransformOverride`)**: 移動キー非保持ボーンのバインドポーズ関節長を100%維持<br>・**髪色ティント補正**: `HCLR` 未定義アクターへの自然色フォールバック | `fo3_esm`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-09-11** | **Phase 6-C: セル内アクター配置 & 自動全身合成 (In-Cell NPC Assembly)**<br>・室内・屋外セル内の `ACHR` / `NPC_` レコードを自動検出し、男女別スケルトン・素体・頭部・目・口内・手先を一括アセンブリ<br>・アイドルアニメーション (`ttnpchappysubtlelistena.kf`) の自動同期再生<br>・四肢切断ゴアキャップの初期状態カリング | `fo3_render`<br>`fo3_viewer` |
| **2026-09-08** | **Phase 6-B: キーフレームアニメーションプレイヤー (`AnimationPlayer`)**<br>・`NiTransformInterpolator`（線形・Slerp補間）および B-Spline（Cox-de Boor基底）姿勢補間<br>・スケルトンボーンの階層的 FK（順運動学）再計算パイプライン構築 | `fo3_render` |
| **2026-09-07** | **Phase 6-A: スキニングエンジン & NIF アニメーションブロック解析**<br>・`NiSkinData`, `NiSkinPartition`, `BSDismemberSkinInstance` の解析と CPU スキニング<br>・バインドポーズ逆行列計算と頂点ブレンド | `fo3_nif`<br>`fo3_render` |
| **2026-09-05** | **Phase 5: 物理シミュレーション統合 (Rapier3D / KCC)**<br>・NIF 内 Havok 物理形状および ESM 地形標高グリッドの剛体変換<br>・リアルタイム Kinematic Character Controller、重力・登坂・接地判定・衝突スライド、FPS 歩行モード実装 | `fo3_physics`<br>`fo3_viewer` |
| **2026-09-03** | **Phase 4: ESM 空間配置 & マルチセルストリーミング**<br>・`Fallout3.esm` 直接走査による CELL / REFR / LAND / STAT / DOOR / LIGHT 空間配置再現<br>・メガトンおよびキャピタル・ウェイストランドの広域マルチセルストリーミング表示 | `fo3_esm`<br>`fo3_viewer` |
| **2026-09-01** | **Phase 1〜3: ファイル基盤・NIF ジオメトリ解析・wgpu レンダリング**<br>・BSA v104 解凍、仮想ファイルシステム (VFS)<br>・NIF ジオメトリ解析、法線マップ、半透明ソート、地形スプラット | `fo3_bsa`<br>`fo3_vfs`<br>`fo3_nif`<br>`fo3_render` |

---

## ワークスペース構成 (Workspace Architecture)

```
OpenFallout3/
├── crates/
│   ├── fo3_gamebryo_core/  # Gamebryo 2.6 基本型、数学、トランスフォーム計算
│   ├── fo3_esm/            # ESM / ESP マスターファイルパーサー (LVLI 再帰展開対応)
│   ├── fo3_bsa/            # BSA アーカイブリーダー (v104, zlib 解凍)
│   ├── fo3_vfs/            # 仮想ファイルシステム (Virtual File System)
│   ├── fo3_nif/            # NIF ジオメトリ & コリジョンブロックパーサー
│   ├── fo3_physics/        # 物理シミュレーション (Rapier3D / KCC キャラクタコントローラー)
│   ├── fo3_script/         # スクリプト VM、条件式評価エンジン (CTDA)、変数量子化
│   ├── fo3_render/         # wgpu レンダリングパイプライン、シーングラフ、スキニング、アニメ、2D UI
│   └── fo3_viewer/         # インタラクティブ 3D セル / ワールド / アクタービューアー
├── docs/                   # スクリーンショット・技術仕様書
├── knowledge/              # バイナリ仕様書・Gamebryo 設計ドキュメント
└── references/             # 一次文献 (nif.xml, NifSkope, OpenMW C++ ソース)
```

---

## 必要環境・ビルド方法 (Prerequisites & Build)

### 動作要件
- **Rust**: 1.80 以上 (最新の stable ツールチェーン推奨)
- **Fallout 3**: Steam 版または GOG 版の正規インストールデータ（`Fallout3.esm` および `Data/*.bsa`）
- **GPU**: Vulkan 1.2、DirectX 12、または Metal に対応したグラフィックス環境

### ビルド
```bash
git clone https://github.com/sofia-gros/OpenFallout3.git
cd OpenFallout3
cargo build --release
```

### 全単体テストの実行 (3,028 件合格)
```bash
cargo test --workspace
```

---

## 実行方法 (Viewer Usage)

`fo3_viewer` を使用して、室内セル、広域ワールドスペース、単体アクター、NIF メッシュを直接探索できます。

### 1. 室内セル (Interior Cell) の読み込み
アクター（NPC）、光源、ドア、静的オブジェクト、コリジョンが一括生成されます。

```bash
# Vault 101 エントランス (警備員のヘルメット・制服・武器・住民を描画)
cargo run --release -p fo3_viewer -- cell "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "Vault101a"

# メガトン・モリアティの酒場 (Colin Moriarty, Gob, Nova 等の住民と服装・髪型)
cargo run --release -p fo3_viewer -- cell "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "MegatonMoriartysSaloon"

# スプリングベール小学校
cargo run --release -p fo3_viewer -- cell "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "SpringvaleSchool01"
```

### 2. ワールドスペース (World Space) の読み込み
メガトンやキャピタル・ウェイストランドの広域地形、建物、配置 NPC を探索できます。

```bash
# メガトン (Lucas Simms 保安官の帽子・コート・中国軍アサルトライフル保持)
cargo run --release -p fo3_viewer -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "MegatonWorld"

# キャピタル・ウェイストランド広域 (Wasteland)
cargo run --release -p fo3_viewer -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "Wasteland" -1 2

# ワシントンD.C. 廃墟地区 (DCWorld01)
cargo run --release -p fo3_viewer -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "DCWorld01"
```

### 3. アクター全身結合 & アニメーション再生 (Actor)
```bash
# ウェイストランド防具 + アイドルアニメーション（頭部・両目・口内・手先・指が連動）
cargo run --release -p fo3_viewer -- actor "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "meshes\armor\wastelandclothing01\outfitm.nif" "meshes\characters\_male\idleanims\ttnpchappysubtlelistena.kf"
```

### 4. NIF メッシュ単体の読み込み
```bash
cargo run --release -p fo3_viewer -- "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "meshes\weapons\1handpistol\10mmpistol.nif"
```

---

## 操作方法 (Controls)

| キー / マウス操作 | 機能 |
| :--- | :--- |
| **Tab / M** | カメラモード切替（オービット周回 ⇔ FPS 歩行モード） |
| **V** | 一人称 ⇔ 三人称（肩越し追従）視点切替 |
| **W / A / S / D** | 前進 / 左移動 / 後退 / 右移動（FPS 歩行モード時） |
| **Shift** | 歩行 / 走行 切替（Walk ⇔ Run） |
| **Space** | ジャンプ / 上昇（FPS 歩行モード時） |
| **マウス移動** | 視線回転（Look） |
| **マウス左ドラッグ** | カメラ回転（オービットモード時） |
| **マウス右ドラッグ** | カメラ平行移動（Pan）（オービットモード時） |
| **マウスホイール** | ズームイン / ズームアウト（三人称時・一人称シームレス遷移、オービット時） |
| **C** | Havok コリジョンワイヤーフレーム表示切替 (Collision ON/OFF) |
| **F** | セル環境フォグ表示切替 (Fog ON/OFF) |
| **L** | ビューアー補助ヘッドライト切替 (Light ON/OFF) |
| **R** | カメラ注視点自動再フォーカス |
| **E** | インタラクト（ドア遷移など一部のみ。鍵付きドアの開閉、アイテム拾得、NPC 会話、ターミナル操作は実装中） |
| **T** | ターミナル画面の戻る操作（会話・ターミナル UI は実装中） |
| **Esc** | ビューアー終了 |

---

## 開発ロードマップ (Roadmap)

| フェーズ | 目標と概要 | 状態 |
| :--- | :--- | :--- |
| **Phase 1: ファイル基盤** | BSA v104 解凍、仮想ファイルシステム (VFS) | **完了** |
| **Phase 2: 3Dメッシュパース** | Gamebryo 2.6 NIF コアノード、ジオメトリ、マテリアル解析 | **完了** |
| **Phase 3: レンダリング** | wgpu、法線マップ、スペキュラ、半透明ソート、地形スプラット | **完了** |
| **Phase 4: ESM セル配置** | CELL、REFR、STAT、LAND、LIGHT レコードによる空間配置再現 | **完了** |
| **Phase 5: コリジョン・物理** | Havok コリジョン変換、Rapier3D 統合、リアルタイム KCC 移動 | **完了** |
| **Phase 6-A/B: スキニング・アニメ** | NiSkinData スキニング、KF 補間、マルチパーツアクター結合 | **完了** |
| **Phase 6-C: セル内アクター配置 & 装備解決** | 室内・屋外セル内での全 NPC 自動組み立て、LVLI 再帰展開、帽子・武器・服スロット解決 | **完了** |
| **Phase 6-D: GPU スキニング** | 頂点シェーダー内でのボーンパレット参照による描画負荷低減 | **完了** |
| **Phase 7: インタラクション** | クロスヘア物理レイキャスト（壁遮蔽判定）、一部ドアの開閉アニメーション、コンテナ蓋分離、アイテム拾得 & インベントリの部品実装（鍵・解錠判定は未対応） | **進行中（部分実装）** |
| **Phase 8: キャラクター & カメラ** | プレイヤーアクター組み立て、一人称/三人称視点の切替（ビューア実装。原典のゲームカメラは実装中）、KF駆動ロコモーションステートマシン（Walk/Run/Jump） | **進行中** |
| **Phase 9: スクリプト VM & 会話・UI** | DIAL/INFO 会話トピック、TERM ターミナル画面、フォント & 2D UI レンダラー、CTDA 条件式、Result Script VM 実行 | **進行中（部分実装）** |
| **Phase 10: イベント駆動スクリプト & クエスト進行** | オブジェクトスクリプト結合、イベントブロック別ディスパッチ (`OnActivate`)、制御構造 (`If/Else`)、QUST クエストステージ進行、メガトン検証ケース（部品レベル） | **進行中（部分実装）** |
| **Phase 11: ゲームシステム** | 戦闘・VATS、AI パッケージ & ナビメッシュ経路探索、キャラクター生成 & Pip-Boy、効果（MGEF）システム | **進行中（部分実装）** |
| **Phase 12: セーブ/ロード & メディア** | セーブデータ読み書き、会話音声 & リップシンク、Bink ムービーのデコード検証、天候・イメージスペース効果 | **進行中** |
| **Phase 13: 挙動検証 & 移植性** | エンジン全体の挙動の精度向上と検証、Vulkan でのマルチプラットフォーム対応（Android 含む） | **進行中** |

---

## 既知の課題・現在対応中の項目 (Known Issues / In Progress)

1. **デバッグ用マーカーの除外**: Gamebryo エディタ・デバッグ用マーカー等に物理コリジョンが生成されてしまう不具合の是正。
2. **アクター表示の整合性**:
   - NPC の目（Eye）メッシュの再消失問題の調査・復旧。
   - インベントリ内に複数装備を所持する NPC の装備選定ルール（Fallout 3 実機システム準拠）。
   - NPC アクターに対する物理当たり判定（コリジョン）の付与。
3. **キャラクター生成の再現精度**: 顔生成（FaceGen）パラメータに基づく NPC の顔立ちの再現精度の向上。
4. **Zファイティング干渉**: 同一座標・同一位置に重なる壁・床などのメッシュ同士が明滅する問題の解消。
5. **鍵付きドア**: 鍵・ピッキング判定が未実装のため、鍵付きドア（40件）は現在開きません。
6. **HUD とゲーム内時計**: HUD は照準のみで、ゲーム内時計は停止したままです。
7. **ゲームカメラ**: 現在のカメラはビューア用です（原典のゲームカメラは実装中）。マウス視点の左右が反転する既知の問題があります。

---

## 注意事項・免責事項 (Disclaimer)

- 本ソフトウェアはオープンソースのゲームエンジン再実装であり、Fallout 3 のゲームアセット（テクスチャ、メッシュ、サウンド、マスターファイル等）は一切含まれていません。動作にはユーザー自身が所有する正規のゲームデータが必要です。
- 本プロジェクトは Bethesda Softworks または ZeniMax Media と提携、承認、支援されたものではありません。
- すべての商標および登録商標は、それぞれの所有者に帰属します。

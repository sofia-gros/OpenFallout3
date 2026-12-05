# OpenFallout3

<p align="center">
  <img src="docs/5.png" alt="OpenFallout3 Character & NPC Assembly" width="850">
</p>

<p align="center">
  <strong>Fallout 3 (Gamebryo 2.6) エンジンを Rust でゼロから完全エミュレート再実装するオープンソースプロジェクト</strong>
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
  <img src="https://img.shields.io/badge/Tests-2144%20Passing-brightgreen.svg" alt="Tests: 2144 Passing">
</p>

---

## 概要 (Overview)

**OpenFallout3** は、Bethesda Softworks の金字塔 RPG『Fallout 3』を最新の PC 環境で快適・堅牢・高フレームレートでプレイできるようにすることを目指し、ゲーム基盤エンジン（Gamebryo 2.6）を Rust 言語によってゼロから愚直に再実装するオープンソースプロジェクトです。

Morrowind の再実装プロジェクトである OpenMW などの先例に学びつつ、オリジナルのバイナリ形式（マスターファイル `Fallout3.esm`、アーカイブ `*.bsa`、メッシュ `*.nif`、キーフレームアニメーション `*.kf`）を直接読み込み、レンダリング、骨格スキニング、剛体アタッチメント、レベルドアイテム解決、Havok 物理演算、リアルタイムキャラクターコントローラーを最新の低レベルグラフィックス API（wgpu）上に構築しています。本体と全 DLC を含む完全なロードオーダー読み込み、スクリプト VM、戦闘・VATS、AI、セーブ/ロードまで、ゲーム全体を構成するサブシステムの実装が一通り揃い、現在はエンジン全体の挙動の精度向上と検証を継続しています。

---

## 主な機能とアーキテクチャ (Key Features)

### 1. アセット・バイナリパーサー (`crates/fo3_*`)
- **fo3_esm**: `Fallout3.esm` の直接ストリーミング走査。`CELL`, `REFR`, `LAND`, `STAT`, `DOOR`, `LIGHT`, `NPC_`, `ARMO`, `HAIR`, `LVLI` レコードの完全デシリアライズ。
- **完全なロードオーダー対応**: 本体 `Fallout3.esm` と全 DLC（Operation: Anchorage / The Pitt / Broken Steel / Point Lookout / Mothership Zeta）を含むプラグイン読み込み順の解決と、全レコード種別のパース。
- **レベルドアイテム (LVLI) 再帰展開エンジン**: 多重にネストされた配給リスト（武器・防具・弾薬）を幅優先探索 (BFS) で末端の具象アイテムまで完全自動解決。
- **fo3_bsa**: Bethesda Archive 形式 (BSA v104) のハッシュインデックス検索、zlib リアルタイムストリーミング解凍。
- **fo3_vfs**: 複数の BSA アーカイブとルーズファイルを統合し、Windows/POSIX 間の大文字小文字・パスセパレータ差分を透過的に吸収する仮想ファイルシステム。
- **fo3_nif**: Gamebryo 2.6 NIF (`v20.2.0.7`, `User Version 11`, `User Version 2 34`) のバイナリブロック完全解析。`NiNode`, `BSFadeNode`, `NiTriShape`, `NiTriStrips`, `NiAlphaProperty`, `bhkRigidBody`, `bhkPackedNiTriStripsShape`, `NiSkinInstance`, `BSDismemberSkinInstance` を忠実に再現。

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
- **マルチパーツアクター完全合成**:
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
| **2026-12-05** | **ゲームシステム統合: 戦闘・VATS・AI・キャラクター (Game Systems: Combat, VATS, AI, Character)**<br>・**戦闘 & VATS**: 武器・弾薬データに基づくダメージ計算、命中・クリティカル判定、VATS のターゲティングと確率計算<br>・**AI パッケージ**: `PACK` パッケージの実行系（移動・待機・追従・戦闘行動）と経路探索（`NAVM` ナビメッシュ）<br>・**キャラクター & Pip-Boy**: キャラクター生成、ステータス・Perk・インベントリ管理、Pip-Boy 画面の各ページ | `fo3_esm`<br>`fo3_script`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-12-04** | **セーブ / ロード & メディア再生 (Save/Load & Media)**<br>・**セーブデータ読み書き**: 実際のセーブデータを読み込み、書き戻して再度読み込める往復処理を実装。プレイヤー状態・クエスト進行・所持品を保持<br>・**会話音声 & リップシンク**: `INFO` 会話音声の再生と `.lip` リップシンクデータの同期<br>・**ムービー再生**: Bink 形式ムービー（タイトルムービー等）のデコード・再生 | `fo3_esm`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-12-04** | **環境・天候・レンダリング強化 (Environment, Weather & Rendering)**<br>・**天候システム**: `WTHR` 天候定義に基づく空・雲・霧・降水の遷移<br>・**イメージスペース効果**: `IMGS` / `IMAD` による被写界深度・色調補正等の画面効果<br>・**シャドウマッピング**: 2048 テクセル PCF シャドウによる動的影 | `fo3_render`<br>`fo3_viewer` |
| **2026-12-03** | **データ基盤の完成: 完全ロードオーダー & スクリプト実行 (Data Foundation: Load Order & Scripting)**<br>・**完全なロードオーダー**: 本体 + 全 DLC のプラグイン解決と全レコード種別のパース完了<br>・**スクリプト VM の本格実行**: ゲーム内スクリプトバイトコードの解釈実行、条件式（`CTDA`）の全関数対応<br>・**効果システム**: マジックエフェクト（`MGEF`）のアーキタイプに基づく効果適用・バランス計算 | `fo3_esm`<br>`fo3_bsa`<br>`fo3_script` |
| **2026-09-13** | **Phase 10: イベント駆動スクリプトシステム & クエスト進行 (Event-Driven Scripting & Quest Engine)**<br>・**オブジェクトスクリプト & イベントブロック結合**: `REFR` / `DOOR` / `CONT` / `ACTI` の `SCRI` サブレコード解決、`Begin OnActivate` / `OnAdd` / `OnEquip` / `GameMode` ブロック別ディスパッチ<br>・**イベントディスパッチャー & アクティベート抑制**: Eキー操作と連動した `OnActivate` 優先実行、スクリプト内 `Activate()` による遅延開閉<br>・**VM 命令セット & 制御構造拡張**: `If` / `ElseIf` / `Else` / `EndIf` 構文解析、変数代入、オブジェクト参照修飾命令 (`Ref.Command`)、`SetStage` / `GetStage`<br>・**実機クエスト垂直スライス**: メガトン「Moriarty's Saloon」におけるクエスト進行（コリン・モリアティとの会話・ターミナル・キャビネット解錠と連動したステージ進行） | `fo3_esm`<br>`fo3_script`<br>`fo3_viewer` |
| **2026-09-13** | **Phase 9: スクリプト VM & 会話・2D UI レンダラー (Script VM & Dialogue UI)**<br>・**フォント & 2D UI レンダラー (`crates/fo3_render/ui`)**: 実機 `.fnt` (OpenMW `fontloader.cpp` 準拠) パース、フォールバックビットマップフォント、最前面 2D オーバーレイ描画パイプライン<br>・**ESM スクリプト・会話・ターミナル解析 (`crates/fo3_esm`)**: `SCPT` (バイトコード/ソース/ローカル変数)、`GLOB`、`DIAL` / `INFO` (24バイト `CTDA` 条件式 / Result Script)、`TERM` (メニュー項目・本文・Result Script)<br>・**スクリプト VM エンジン (`crates/fo3_script`)**: 条件式評価エンジン、ローカル/グローバル変数ストレージ、クエストステージ進行、所持品判定・付与、解錠状態管理、Result Script 実行<br>・**会話ダイアログ & ターミナル実機 UI (`crates/fo3_viewer/ui`)**: `dialog_menu.xml` / `terminal_menu.xml` 準拠レイアウト、リアルタイムフォントレンダリング、キーボード選択と Result Script 即時連動 | `fo3_esm`<br>`fo3_script`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-09-12** | **Phase 6-D: GPU ハードウェアスキニング (GPU Skinning Engine)**<br>・**ボーンパレット Uniform バッファ (`GpuBonePalette`)**: 毎フレームの CPU 頂点スキニングおよび頂点バッファ再転送 (`write_buffer`) を撤廃し、シェーダー内での 4 ボーン LBS (Linear Blend Skinning) へ完全移行<br>・**Gamebryo 2.6 `NiSkinPartition` パイプライン**: NIF パーティションのボーンパレットインデックス・ウェイトを GPU 頂点属性 (`location 6, 7`) として転送し、80 ボーンの合成行列 $P_k = M_{\text{bone}} \cdot B_{\text{bone}} \cdot S_{\text{root}}$ を GPU 上で並列評価<br>・**アクターアニメーション描画の大幅な高速化**: 複数 NPC の同時描画時の CPU 負荷を最小化 | `fo3_render`<br>`fo3_viewer` |
| **2026-09-12** | **装備品解決エンジンの完成 & アクタービジュアル完全修正**<br>・**レベルドアイテム (`LVLI`) 再帰展開**: ネストされた配給リストを BFS 走査し、Vault 101 警備員のヘルメット・服・武器や Lucas Simms の中国軍アサルトライフル等の装備欠損を完全解決<br>・**Havok コリジョン誤認識防止**: 武器 NIF の `ColGroupInfo` 誤認を排除し、右手の `"Weapon"` ボーンへ銃・近接武器を正確にマウント<br>・**剛体 Uniform 初期同期**: 帽子・ヘルメット・髪型・武器の初期姿勢バッファ同期<br>・**指先潰れ解消 (`BoneTransformOverride`)**: 移動キー非保持ボーンのバインドポーズ関節長を100%維持<br>・**髪色ティント補正**: `HCLR` 未定義アクターへの自然色フォールバック | `fo3_esm`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-09-11** | **Phase 6-C: セル内アクター配置 & 自動全身合成 (In-Cell NPC Assembly)**<br>・室内・屋外セル内の `ACHR` / `NPC_` レコードを自動検出し、男女別スケルトン・素体・頭部・目・口内・手先を一括アセンブリ<br>・アイドルアニメーション (`ttnpchappysubtlelistena.kf`) の自動同期再生<br>・四肢切断ゴアキャップの初期状態カリング | `fo3_render`<br>`fo3_viewer` |
| **2026-09-08** | **Phase 6-B: キーフレームアニメーションプレイヤー (`AnimationPlayer`)**<br>・`NiTransformInterpolator`（線形・Slerp補間）および B-Spline（Cox-de Boor基底）姿勢補間<br>・スケルトンボーンの階層的 FK（順運動学）再計算パイプライン構築 | `fo3_render` |
| **2026-09-07** | **Phase 6-A: スキニングエンジン & NIF アニメーションブロック解析**<br>・`NiSkinData`, `NiSkinPartition`, `BSDismemberSkinInstance` の完全解析と CPU スキニング<br>・バインドポーズ逆行列計算と頂点ブレンド | `fo3_nif`<br>`fo3_render` |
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

### 全単体テストの実行 (2,144 件合格)
```bash
cargo test --workspace
```

---

## 実行方法 (Viewer Usage)

`fo3_viewer` を使用して、室内セル、広域ワールドスペース、単体アクター、NIF メッシュを直接探索できます。

### 1. 室内セル (Interior Cell) の読み込み
アクター（NPC）、光源、ドア、静的オブジェクト、コリジョンが一括生成されます。

```bash
# Vault 101 エントランス (警備員のヘルメット・制服・武器・住民を完全描画)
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

### 3. フルアクター全身結合 & アニメーション再生 (Actor)
```bash
# ウェイストランド防具 + アイドルアニメーション（頭部・両目・口内・手先・指が完全連動）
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
| **E** | インタラクト（ドア遷移、ドア/箱の開閉、アイテム拾得、NPC会話、ターミナルアクセス） |
| **T** | 会話終了 / ターミナル画面戻る・ログアウト |
| **Esc** | ビューアー終了 |

---

## 開発ロードマップ (Roadmap)

| フェーズ | 目標と概要 | 状態 |
| :--- | :--- | :--- |
| **Phase 1: ファイル基盤** | BSA v104 解凍、仮想ファイルシステム (VFS) | **完了** |
| **Phase 2: 3Dメッシュパース** | Gamebryo 2.6 NIF コアノード、ジオメトリ、マテリアル完全解析 | **完了** |
| **Phase 3: レンダリング** | wgpu、法線マップ、スペキュラ、半透明ソート、地形スプラット | **完了** |
| **Phase 4: ESM セル配置** | CELL、REFR、STAT、LAND、LIGHT レコードによる空間配置再現 | **完了** |
| **Phase 5: コリジョン・物理** | Havok コリジョン変換、Rapier3D 統合、リアルタイム KCC 移動 | **完了** |
| **Phase 6-A/B: スキニング・アニメ** | NiSkinData スキニング、KF 補間、マルチパーツアクター結合 | **完了** |
| **Phase 6-C: セル内アクター配置 & 装備解決** | 室内・屋外セル内での全 NPC 自動組み立て、LVLI 再帰展開、帽子・武器・服スロット解決 | **完了** |
| **Phase 6-D: GPU スキニング** | 頂点シェーダー内でのボーンパレット参照による描画負荷低減 | **完了** |
| **Phase 7: インタラクション** | クロスヘア物理レイキャスト（壁遮蔽判定）、NIF シーケンスドア開閉（Vault101扉/スライド扉/通常扉）、コンテナ蓋分離、アイテム拾得 & インベントリ | **完了** |
| **Phase 8: キャラクター & カメラ** | プレイヤーアクター組み立て、一人称腕/三人称全身シームレス切替、GMST実機カメラ（目線124/右肩越しX30/レイキャスト壁抜け防止）、KF駆動ロコモーションステートマシン（Walk/Run/Jump） | **完了** |
| **Phase 9: スクリプト VM & 会話・UI** | DIAL/INFO 会話トピック、TERM ターミナル画面、フォント & 2D UI レンダラー、CTDA 条件式、Result Script VM 実行 | **完了** |
| **Phase 10: イベント駆動スクリプト & クエスト進行** | オブジェクトスクリプト結合、イベントブロック別ディスパッチ (`OnActivate`)、制御構造 (`If/Else`)、QUST クエストステージ進行、メガトン実機垂直スライス | **完了** |
| **Phase 11: ゲームシステム** | 戦闘・VATS、AI パッケージ & ナビメッシュ経路探索、キャラクター生成 & Pip-Boy、効果（MGEF）システム | **完了** |
| **Phase 12: セーブ/ロード & メディア** | セーブデータ読み書き、会話音声 & リップシンク、Bink ムービー再生、天候・イメージスペース効果 | **完了** |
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

---

## 注意事項・免責事項 (Disclaimer)

- 本ソフトウェアはオープンソースのゲームエンジン再実装であり、Fallout 3 のゲームアセット（テクスチャ、メッシュ、サウンド、マスターファイル等）は一切含まれていません。動作にはユーザー自身が所有する正規のゲームデータが必要です。
- 本プロジェクトは Bethesda Softworks または ZeniMax Media と提携、承認、支援されたものではありません。
- すべての商標および登録商標は、それぞれの所有者に帰属します。

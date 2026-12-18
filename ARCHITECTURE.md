# OpenFallout3 アーキテクチャ & モジュール責務マップ (Codebase Index)

本ドキュメントは、各クレートおよびファイルの責務を定義したインデックスです。
コードの調査・機能追加・修正時は、まず本ファイルを参照して対象ファイルをピンポイント特定してください。

---

## 1. クレート一覧と責務 (Crates Overview)

| クレート名 | 責務概要 | 主な依存 |
| :--- | :--- | :--- |
| **`fo3_gamebryo_core`** | Gamebryo 2.6 基礎数学・幾何データ構造 (`NiTransform`, `NiBound`, `Color3/4`) | `glam` |
| **`fo3_bsa`** | Bethesda Archive (`.bsa`) の解凍・読み込み・ハッシュ計算 | `flate2`, `byteorder` |
| **`fo3_esm`** | `Fallout3.esm` バイナリパース、全レコード型定義、クエリAPI | `fo3_gamebryo_core` |
| **`fo3_nif`** | Gamebryo 2.6 NIF (`v20.2.0.7`) 3Dメッシュ・骨格バイナリパーサー | `fo3_gamebryo_core` |
| **`fo3_vfs`** | 仮想ファイルシステム (Loose files と BSA アーカイブのマウント優先度解決) | `fo3_bsa` |
| **`fo3_navigation`** | ナビメッシュ (`NAVM`) レコード解析および A* 経路探索アルゴリズム | `fo3_esm`, `glam` |
| **`fo3_physics`** | Havok コリジョン変換 (`bhk*`)、Rapier 3D 物理、キャラクタコントローラ | `fo3_nif`, `rapier3d` |
| **`fo3_render`** | wgpu レンダリングパイプライン (PBR, スキニング, アニメーションKF, UI XML) | `wgpu`, `fo3_nif` |
| **`fo3_script`** | GECK スクリプト構文解析 (AST), VM, イベントディスパッチ, 条件式 (`CTDA`) 評価 | `fo3_esm` |
| **`fo3_save`** | FO3SAVEGAME (`.fos`) セーブ/ロード (原典 `BGSSaveLoadGame` 再構成。ヘッダ/クエスト/スクリプト変数/プレイヤー配置 (グローバルデータ タイプ 1) の往復は `fo3_game` 接続済み、ACHR/REFR 系変更レコードは未接続) | `fo3_esm`, `fo3_script` |
| **`fo3_combat`** | 原典 `Fallout3.exe` 準拠の戦闘・ダメージ計算・V.A.T.S. モデル (命中ダメージ解決は `fo3_game` 接続済み、V.A.T.S. は未接続) | `fo3_esm` |
| **`fo3_ui`** | ロックピック/ハッキング/売買/INI/XInput 挙動モデル (一部 `fo3_game` 接続済み) | `fo3_esm`, `fo3_bsa`, `fo3_vfs` |
| **`fo3_engine`** | ゲーム実行状態の中核ライブラリ (`GameState` とフレーム更新 `GameState::update`、統合ロード、AI、戦闘接続、UI 状態モデル、音声進行。winit 依存なし) | `fo3_esm`, `fo3_script`, `fo3_render`, `fo3_physics` 他 |
| **`fo3_game`** | ゲーム exe 本体 (入り口・ウィンドウ・入力取得・描画・HUD・Bink・音声出力の提示部)。旧 `fo3_viewer` は S8-8 で削除し、本クレートが後継 | `fo3_engine` 経由で全クレート統合 |
| **`fo3_testbed`** | メッシュ単体検証・スタンドアロン表示用テストバイナリ | `fo3_render`, `fo3_vfs` |

---

## 2. 主要クレート別モジュール詳細マップ

### `crates/fo3_esm` (マスターデータ)
- `src/reader.rs`: ESM レコード・グループの低レベルバイナリ読み込み
- `src/master.rs`: `EsmMasterContext`（全レコードのインメモリハッシュマップ管理）
- `src/query.rs`: FormID / EditorID によるレコード高速検索クエリ
- `src/records/*.rs`: 個別レコード型定義 (`npc.rs`, `cell.rs`, `quest.rs`, `dial.rs`, `scpt.rs` 等)

### `crates/fo3_render` (描画エンジン)
- `src/pipeline.rs`: wgpu レンダリングパイプライン、シェーダー管理、Uniformバッファ
- `src/mesh.rs`: GPU 頂点バッファ・インデックスバッファの構築
- `src/gpu_skin.rs`: ハードウェアボーンスキニング (`NiSkinInstance`) 計算
- `src/tri.rs`: `.tri` (FRTRI003) FaceGen モデルのパースと評価
- `src/lip.rs`: `.lip` リップシンクデータのパースとデータモデル
- `src/face_binding.rs`: TRI モーフのジオメトリバインドと毎フレーム評価 (リップシンクの形状適用、NIF↔TRI はインデックス恒等)
- `src/animation.rs`: KF アニメーションコントローラー、補間、ポーズ適用
- `src/sequence.rs`: Gamebryo 2.6 `NiControllerSequence` 複数アニメーション合成・ブレンド
- `src/facegen.rs`: EGM / EGT フェイスモーフ・テクスチャ生成
- `src/scene/actor.rs`: アクターインスタンス (`RenderActorInstance`) 階層管理
- `src/scene/bones.rs`: ボーン階層のワールド変換行列計算
- `src/ui/`: フォント描画、テキストバッチ
- `src/ui_xml/`: 実機 HUD XML (`.xml`) / テクスチャアトラス (`.tai`) パース & ランタイム描画
- `src/post.rs`: IMGS / IMAD 駆動の HDR ポストチェーン (`PostChain` / `ImageSpaceState`)。露出の目の順応は原典 fill 未同定のため不適用 (シーム S18D-3)
- `src/rendered_view.rs`: レンダリング済みメニュー機構 (`RenderedView`): NIF シーンをオフスクリーン描画し UI テクスチャとして登録する (原典 FORenderedMenu 相当)。SPECIAL ブック / RaceSex 顔領域が消費者

### `crates/fo3_script` (スクリプト & クエスト)
- `src/parser/`: GECK スクリプトソースコードの字句解析 (`lexer.rs`)、AST (`ast.rs`)、構文解析 (`parser.rs`)
- `src/ast_vm.rs`: AST ステートメント (`Set`, `If`, `Call`) の直接評価
- `src/vm.rs`: `ScriptVm`（変数ストア、FormID解決、組み込み関数呼び出し）
- `src/event.rs`: `EventDispatcher`（スクリプトイベント `GameMode`, `OnActivate` 等のキュー処理）
- `src/conditions.rs`: 実機条件式 (`CTDA`) 評価 (`GetStage`, `GetScriptVariable`, `GetIsID` 等)
- `src/quest.rs`: `QuestManager`（クエストステージ遷移、目的ログ管理）
- `src/functions/*.rs`: 組み込み命令の実装 (`actor.rs`, `dialogue.rs`, `movement.rs`, `state.rs` 等)

### `crates/fo3_engine` (ゲーム実行状態の中核)
- `src/lib.rs`: `GameState` 定義 (スクリプト VM・マスターデータ・AI・戦闘・所持品・プレイヤー・ストリーミング・音声進行など実行状態の全て)
- `src/frame.rs`: フレーム更新の継ぎ目定義 (`FrameInput` 入力スナップショット、`FrameSeams` 提示側リソース群、`MovieOutput` トレイト、`sync_orbit_camera_from_player`)
- `src/physics_backend.rs`: 物理バックエンド境界 (`PhysicsBackend` トレイト、Step 9)。エンジンのワールド操作は本トレイト越しに統一し、現行実装は Rapier のみ (固有メソッドへの転送)。所有・生成とハンドル型は具体型のまま残す継ぎ目としてモジュール冒頭に明記
- `src/renderer_backend.rs`: 描画バックエンド境界 (`RendererBackend` トレイト、Step 10)。エンジンのシーン操作 (レジストリ参照・シーン提出・スキニング追従) は本トレイト越しに統一し、現行実装は wgpu の `RenderScene` のみ (固有メソッド／フィールドへの転送)。所有・生成と描画実行は提示側の具体型に残す継ぎ目としてモジュール冒頭に明記
- `src/update.rs`: `GameState::update` — フレーム更新本体 (プレイヤー模擬→Bink→テレポート→パッケージ→ストリーミング→AI→音声→アクター→スクリプト評価→通知)。署名に winit/wgpu 型を含めない
- `src/update_scripts.rs`: `GameState::update_scripts` — 時計進行・保留イベント消化・モード別スクリプトディスパッチ (MenuMode 中は GameMode と時計を凍結)。`update.rs` から切り出し
- `src/update_actors.rs`: アクター群のフレーム更新 (アニメーター追随・プレイヤー/ NPC アクター更新・キャラメイク固定カメラ)
- `src/streaming.rs`: `GameState::merge_streamed_grid` / `unload_streamed_cells` (ストリーミングのマージ／アンロード手順本体)
- `src/types.rs`: `GameTarget` (起動・ロード対象の指定。旧称 `ViewerTarget`)
- `src/init.rs`: マスターコンテキスト・VFS の初期化
- `src/loader/mod.rs`: `load_scene` エントリポイントおよび `LoadedSceneResult` 定義
- `src/loader/finder.rs`: ターゲットセル・近傍セル・ワールドスペースのセル探索 (所有プラグインを開いて本体を読み、FormID を全体空間へ変換)
- `src/loader/cell_index.rs`: 全マスター横断のセル／ワールドスペース索引 (FormID・グリッド枠から所有プラグインと本体位置を引く、Step 19)
- `src/loader/plugin_resolve.rs`: ロードオーダーのキャッシュと所有プラグイン解決、FormID の全体化 (`globalize`) ／局所化 (`localize_id`)、セル本体の全体化 (セル本体のマルチマスター読込、Step 19)
- `src/loader/cell.rs`: セル内配置メッシュ (REFR)・光源収集および GPU シーン初期化
- `src/image_space.rs`: 基礎イメージスペース解決 (原典 `Cell::FUN_004d5690` の解決順: XCIM → 既定 Interior 0x160 / Exterior 0x161)
- `src/loader/actor.rs`: セル内配置アクター (ACHR/NPC_) の解決、装備・髪型・FaceGen・スケルトン生成
- `src/loader/interactable.rs`: ドア・コンテナ・アイテム等の `InteractableObject` 判定
- `src/loader/physics.rs`: セル内地形 (LAND) コライダーおよび REFR 物理剛体・可動部バインディング構築
- `src/streamer.rs` / `src/stream_loader.rs`: ワールドセル (WRLD) のグリッド差分ストリーミングと背景ロード
- `src/ai.rs` / `src/actor_state.rs`: アクターの AI パッケージ評価・移動ターゲット計算とアクター状態
- `src/action/mod.rs`: アクションディスパッチエントリポイントおよび再エクスポート
- `src/action/interact.rs`: フォーカス中オブジェクトに対するインタラクトアクション
- `src/action/attack.rs`: フォーカス中アクターに対する攻撃アクション
- `src/action/teleport.rs`: スクリプト要求によるテレポート移動 (MovetoMarker 等)
- `src/action/package.rs`: アクターの AI パッケージ評価・アイドリングアニメーション解決
- `src/action/playgroup.rs`: スクリプト要求による PlayGroup アニメーション再生ディスパッチ
- `src/combat.rs`: `fo3_combat` 接続 (GMST 設定・AV 適応・部位蓄積・解決結果の subject 反映)
- `src/combat/*.rs`: 戦闘接続の分割実装 (`equipment.rs` 装備解決、`gunshot.rs` 銃撃解決、`npc_attack.rs` NPC 攻撃、`armor_data.rs` ARMO DATA/DNAM 展開、`player_effects.rs` プレイヤー効果の AV ストア橋渡し)
- `src/item_use.rs`: プレイヤーのアイテム装備/使用の統合 (Pip-Boy/ホットキー入口、DR 反映、装備モデル再構築)
- `src/save.rs` / `src/save_state.rs` / `src/script_setup.rs`: `fo3_save` 接続 (ヘッダメタ組み立て・`.fos` 書き出し/復元・クイックセーブ経路・プレイヤー配置の往復) とセーブ／ロードのランタイム適用、セルスクリプト登録
- `src/triggers.rs`: トリガー体積 (REFR の XPRM プリミティブ) の台帳構築と侵入判定、OnTriggerEnter / OnTrigger / OnTriggerLeave の本番発火 (原典の物理ファントム侵入検出に相当)
- `src/materialize.rs`: 実行時 Enable/Disable の実体化 (S19-9)。ローダが保持した初期無効配置の構築データ (loader の `DisabledRefrBuild`) を、毎フレームの状態照合でアクター構築/非実体化へ変換する
- `src/npc_locomotion.rs`: NPC ロコモーション。パッケージ Idle (IDLA) を持たないアクターの体を移動状態 (静止/歩行) から駆動する。パッケージ完了検出と OnPackageDone (SCDA 種別 16) 発火は `src/ai.rs` / `src/update.rs` (`dispatch_package_completions`)、配置位置の目標解決表は `AiManager::refr_positions` (ローダの `LoadedSceneResult::refr_positions` から取り込み)
- `src/furniture.rs` + `src/furniture_idles.rs`: 家具着席 (S-NPC-4)。椅子等の FURN 配置を目標とするパッケージで到着した NPC を、Sitting 系の SitDown / StandUp グループ IDLE (EDID / MODL 名から解決、furniture_idles 側) で着席・退出させる。配置の向き・ベース解決表は `AiManager::refr_details` (ローダの `LoadedSceneResult::refr_placements` から取り込み)
- `src/dialogue_start.rs`: Dialogue パッケージの会話開始の発火 (S-NPC-12)。接近完了イベント (`AiManager::dialogue_events`) を会話状態へ変換し、相手がプレイヤーの場合は `GameState::take_pending_dialog` で殻が引き取る。会話構築は `src/action/interact.rs` の `build_npc_dialog_state` をプレイヤー作動の入口と共有
- `src/look_at.rs`: 視線・対面 (S-NPC-1) と瞬きドライバ (S-NPC-2)。`AiManager::look_targets` (スクリプト Look の VM ローカル消費と Dialogue の会話相手が供給) を体の対面と頭ボーン上書きへ変換し、瞬きは顔重みの合成点で BlinkLeft/Right へ決定的タイマーの包絡を合成する
- `src/script_pos_sync.rs`: スクリプト VM への実位置同期。毎フレーム、全アクターとプレイヤーの実位置・角度・所属セル (室内は厳密) とワールドスペース EDID を `ScriptVm` の `<id>.pos/.angle/.cell/.worldspace` ローカルへ書き、GetDistance / GetInCell / GetHeadingAngle が原典どおり実シーンを読むようにする (接続点は `src/update.rs` の AI 更新直前)
- `src/player/mod.rs`: プレイヤーアクター制御およびロコモーション状態マシンの再エクスポート
- `src/player/locomotion.rs`: ロコモーション状態マシン (`LocomotionStateMachine`, `LocomotionState`)
- `src/player/actor.rs` / `src/player_build.rs`: プレイヤーアクター実体 (`PlayerActor`) と組み立て (`build_player_actor`)、1人称/3人称メッシュ管理
- `src/player_age.rs`: プレイヤーの年齢状態 (SetPCYoung / SetPCToddler / AgeRace) と SetScale のエンジン側消費者。種族切替時は種族レコードからモデルを再構築し、実効目線高さは Camera1st バインド Z × scale
- `src/player/controller.rs`: プレイヤー移動シミュレーション (`PlayerController`、物理ワールド所有)
- `src/camera.rs`: 1人称/3人称カメラモデル、壁めり込み防止コリジョン
- `src/anim.rs`: アニメーション再生・スキニング更新の状態 (`AnimState`)
- `src/ui/mod.rs`: 会話・ターミナル・ロックピック・ハッキングの UI 状態モデル (描画は `fo3_game` 側)
- `src/chargen.rs` / `src/chargen_menu.rs`: キャラメイクの状態遷移モデル
- `src/chargen_menu/race_sex*.rs`: RaceSexMenu の完全な状態モデル (原典の 20 リスト・形状/色調スライダー・髪色・顔プリセット)。カタログはマスターデータから構築し、確定で容姿一式を `ScriptVm.player_face` へ書く
- `src/chargen_points.rs`: SPECIAL 配分 (SPECIALBookMenu / CharGenMenu 共用) とタグスキル選択の状態モデル。確定値は ScriptVm の AV ストアへ書く
- `src/sound.rs` / `src/music.rs` / `src/radio.rs`: 音声の進行管理 (字幕・台詞キュー・音楽・ラジオ)。出力は `SoundOutput` トレイトが継ぎ目で、実装は `fo3_game::audio`
- `src/lipsync.rs`: リップシンク駆動 (発話中アクターの顔モーフ重みを `.lip` から毎フレーム供給し、描画側の TRI 評価へ渡す)
- `src/ragdoll.rs`: 死亡アクターのラグドール接続 (死亡アニメーション完了後に姿勢駆動をアニメーションから物理ラグドールへ引き渡し)
- `src/interact.rs`: プレイヤー視線先の実オブジェクト検知 (バウンディング球レイキャスト) とインタラクト対象の決定
- `src/interactive_anim.rs`: ドア・コンテナ等の開閉アニメーションと物理剛体 (キーフレーム) の追従同期
- `src/inventory.rs`: プレイヤー所持品・インベントリ管理 (CNTO コンテナ構造)

### `crates/fo3_game` (ゲーム exe 本体・提示部)
- `src/main.rs`: ゲーム exe の入り口 (コマンドライン引数解析・実行モード分岐: newgame/cell/world/anim/actor/mesh)
- `src/tee_log/`: ログの二重化 (tee)。`main` 冒頭で stdout/stderr を OS のパイプへ付け替え、ポンプスレッドがコンソールと `fo3_game.log` の両方へ書き写す (`mod.rs` が共通部、`unix.rs` が pipe/dup2 実装、`windows.rs` が CreatePipe/SetStdHandle 実装)。呼び出し箇所の `println!` 等は無変更
- `src/platform.rs`: プラットフォームバックエンド境界 (`PlatformBackend` / `PlatformApp` トレイト、Step 11)。ウィンドウ生成・終了・ゲームパッドポーリングの OS 操作と、アプリへのイベント受け口を本トレイトへ集約し、現行実装は winit デスクトップのみ (イベントループの所有と `ApplicationHandler` 橋渡しは本モジュール、`main` は `platform::run` 経由で起動)。winit のイベント／ウィンドウ型とキー識別子は素通しの継ぎ目としてモジュール冒頭に明記。ムービー／音声の出力側は既存の `MovieOutput` / `SoundOutput` (S8-7) が担う
- `src/app/mod.rs`: `GameSession` 定義 (ウィンドウ・GPU・入力・提示の状態と `GameState` の所有) およびサブモジュール再エクスポート
- `src/app/init.rs`: GPU デバイス・サーフェス・シーン初期化 (`GameSession::new_with_preloaded`)
- `src/app/state.rs`: ウィンドウリサイズ、RTT/UI バインド (`unbind_ui_bindings`)
- `src/app/update.rs`: 薄い殻 — 入力取得 (キーボード保持状態と、プラットフォーム境界から渡るゲームパッド生状態) を `FrameInput` にまとめ、`FrameSeams` を組んで `GameState::update` を呼ぶ。Bink 出力は `MovieOutput` 実装 (`BinkMovieOutput`) で接続
- `src/app/render.rs`: 3D シーン、HUD、全画面フェード、2D UI 描画パス (カメラ／ライティング Uniform 書き込みを含む)
- `src/app/handler.rs`: `GameApp` の `PlatformApp` 実装 (プラットフォーム境界越しのイベント応答ディスパッチ。winit 橋渡しは `src/platform.rs`)
- `src/action/door.rs`: ワールド・セル遷移ドア (XTEL) によるシーン切り替え
- `src/audio.rs`: `SoundOutput` の実装 (rodio によるデバイス出力・デコード)
- `src/bink_player.rs`: Bink 動画 (`.bik`) の ffmpeg パイプ再生 (30fps 固定タイマー制御)
- `src/hud/mod.rs`: `HudRenderer` 定義およびサブモジュール再エクスポート
- `src/hud/types.rs`: HUD 定数 (`HUD_PHOSPHOR_COLOR`, 呼吸パルス) および頂点・Uniform 定義
- `src/hud/pipeline.rs`: HUD / Bink Video 専用パイプライン・バッファ構築
- `src/hud/crosshair.rs`: 実機クロスヘア・呼吸パルスグローおよび基本矩形スプライト描画
- `src/hud/video.rs`: Bink 動画フレームのテクスチャ全画面描画
- `src/hud/overlay.rs`: 会話ダイアログ・レトロ CRT ターミナル画面オーバーレイ描画
- `src/ui/mod.rs`: `PlayMode` (画面状態) と UI 描画の再エクスポート
- `src/ui/dialog/`: NPC ダイアログ UI の描画 (状態モデルは `fo3_engine::ui`)
- `src/ui/hacking.rs` / `src/ui/terminal.rs` / `src/ui/lockpick.rs`: ハッキング・ターミナル・ロックピック画面の描画
- `src/container_presenter/`: コンテナメニュー (出荷 container_menu.xml / quantity_menu.xml) のタイル提示 (状態モデルは `fo3_engine::ui::container`)
- `src/container_input.rs`: コンテナメニューのキー入力 (受け渡しは GameState ごと処理)
- `src/chargen_menu.rs`: キャラメイク・名前入力・性別選択ダイアログの描画
- `src/book_presenter.rs` / `src/book_model.rs`: SPECIALBookMenu のレンダリング済み提示 (babybook02.nif を RenderedView で描画。ページ状態は内蔵シーケンス終端キー、動的層はテクスチャ差し替え)
- `src/face_presenter.rs`: RaceSexMenu の顔領域提示 (RSM_Face_Grab 矩形へプレイヤー頭部を RenderedView でライブ描画)
- `src/pipboy.rs`: Pip-Boy 画面の描画
- `src/input.rs` / `src/input_state.rs` / `src/gamepad.rs` / `src/window_input.rs`: 入力取得 (キーボード・マウス・XInput ゲームパッド) と `PlayerInput` スナップショット化
- `src/types.rs`: 提示系の共有データ構造 (カメラモード・ウィンドウタイトル・操作ガイド)
- `src/streaming_tests.rs` / `src/streaming_bench.rs` / `src/playercam_probe.rs`: 実データ検証用テストモジュール (ストリーミング所有権・ベンチ・プレイヤーカメラ検証)

### `crates/fo3_combat` / `crates/fo3_ui` / `crates/fo3_save` (原典挙動モデル群)
- `fo3_combat/src/lib.rs`: 紙面ダメージ・期待ダメージ・V.A.T.S. 命中率・AI 戦闘処理 (`reatk_*` / `wv_b13`)
- `fo3_ui/src/lib.rs`: ロックピック状態機械・ハッキング辞書・売買計算・INI レジストリ (`1,134` 件)・XInput 対応表
- `fo3_save/src/lib.rs`: `.fos` ヘッダ・ディレクトリ・SPACER 構文ペイロード・`ScriptVm` 状態マッピング
- `fo3_gamebryo_core` / `fo3_esm` / `fo3_script` / `fo3_nif`: 原典 `Fallout3.exe v1.7.0.3` トレース検証用の `reatk_*` / `vv*` / `*_dtors` モジュール群を保持（ランタイム未接続の検証モデル含む）

---

## 3. 開発・修正時の探索ルール (Quick Lookup Rule)

1. **機能の所在確認**:
   - まず本マップを見て、対象機能がどのクレートのどのファイルにあるかを特定する。
2. **盲目的なファイル探索の禁止**:
   - ファイルを開く前に、必ず `grep_search` (`MatchPerLine: true`) で行番号をピンポイント特定してからアクセスする。
3. **400行上限の維持**:
   - 各ファイルの行数は **400行以下（理想 200〜300行）** に維持する。400行を超えた場合は本マップの責務に従ってサブモジュール分割を実施する。

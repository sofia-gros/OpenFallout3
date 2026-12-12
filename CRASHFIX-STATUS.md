# CRASHFIX — fo3_viewer 初回フレーム・クラッシュ修正 (2026-12-04)

診断: [CRASH1-STATUS.md](sandbox://workspace/openfallout3/CRASH1-STATUS.md)
作業ツリー: `A:\Project\openfo3-crashfix`、ブランチ `port/fix-first-frame-crash`
(port/main @ fa42bbd 基点、ローカルコミットのみ・push なし)

注記: 本レーンの clone を作った exec 結果がランタイムの execution-risk チェックに
引っかかった (プロジェクト自身の git 出力に対するもの)。オーナーの明示承認
(2026-12-04 11:33「いいよ、やって」) とプロジェクト作業ツリーに対する
git/build/test の事前承認に基づき継続した。

## 結論サマリ

- 初回フレーム・クラッシュの真因は **PostChain の「Post Blur」パイプライン**。
  その WGSL (動的インデックスのローカル配列 + ループ内の暗黙微分
  textureSample) が NVIDIA Vulkan ドライバのシェーダコンパイラを
  `vkCreateGraphicsPipelines` 内で落としていた。**Vulkan 自体の欠陥ではない。**
- 修正1 (根本修正): BLUR_FS を同じ9タップ・ガウシアンのまま、アンロール +
  `textureSampleLevel(..., 0.0)` に書き換え → コミット **38ccf84**。
- 修正2 (その先で見つかった潜在バグ): シーン/HUD パイプラインが
  サーフェス形式で作られていたのに、メインパスは HDR (Rgba16Float) に
  描くため、どのバックエンドでも初回フレームで wgpu バリデーション
  エラーになっていた (Phase 10c の潜在バグ。ドライバクラッシュに
  隠れて見えていなかった)。RenderContext / HudRenderer の生成形式を
  Rgba16Float に統一 → コミット **0ab7899**。
- 修正3 (バックエンド選択の明示化): 既定は **全プラットフォームで
  Vulkan 優先** (マルチプラットフォーム前提。Android は wgpu 経由
  Vulkan)。`WGPU_BACKEND` 環境変数で上書き可、アダプタが無ければ
  全バックエンドへフォールバック。起動ログに選択アダプタ/バックエンドを
  出力 → コミット **0ab7899**。
- **検証済み: Vulkan で DCWorld08 が動作する** (下記 Stage 2)。
  スクリーンショット: stage2_screen2.png (本フォルダ)。

## Stage 1: ダンプ解析の結論 (確定)

解析対象: ダンプ `fo3_viewer.exe.27904.dmp` を staging へコピーし cdb で解析。
シンボルは int4 ツリーの release PDB で解決。

### (a) 落ちた場所: **パイプライン生成** (submit でも present でもない)

```
fo3_viewer::app::handler::App::window_event        (RedrawRequested)
  fo3_render::post::PostChain::new
    wgpu_core create_render_pipeline 層
      wgpu_hal::vulkan::Device::create_render_pipeline
        nvoglv64.dll +0xF63A9   ← ACCESS_VIOLATION (rdx=0 の NULL 参照)
```

### (b) アクティブだったバックエンド: **Vulkan**

`vulkan-1.dll` ロード済み、障害経路は `wgpu_hal::vulkan` → nvoglv64 の
Vulkan エクスポート群。GL ではない。

### 二分探索 (Stage 2 の初回起動で実施)

PostChain::new にパイプライン別マーカーを一時計装し
`WGPU_BACKEND=vulkan` で起動:

```
[POST] create begin: Post Bright  → create ok
[POST] create begin: Post Blur    → ここでドライバ AV (プロセス消滅、新規ダンプ生成)
```

→ **落ちるのは Post Blur と特定**。Bright は同一ドライバで生成成功。
Composite はこの時点では未到達 (後の修正版で生成成功を確認)。

### 根本原因として立証できた範囲

- 落ちる構成要素: BLUR_FS の
  `for` ループ + `offsets[i]` / `weights[i]` の動的インデックス +
  ループ内 `textureSample` (暗黙微分) の組み合わせ。
  書き換え (アンロール + textureSampleLevel) で同一ドライバ・同一
  バックエンドで生成成功に転じたことまでが実証範囲。
  「配列の動的インデックス」と「ループ内暗黙微分」のどちらが単独で
  引き金かまでは分離していない (両方を同時に排除したため)。
  必要になれば将来分離可能だが、現行形は数学的に等価で全対象
  プラットフォームで安全な形。

## Stage 2: デスクトップ検証起動の結果 (全て DCWorld08 17 -8)

方式: schtasks /IT (実行後タスク削除)、stdout/stderr は staging のログへ、
`RUST_BACKTRACE=1`。対象 GPU: NVIDIA GeForce RTX 4060。

| # | ビルド | バックエンド | 結果 |
|---|---|---|---|
| 1 | 計装版 (マーカーのみ) | Vulkan (env) | Post Blur 生成でドライバ AV (二分探索) |
| 2 | Blur 修正版 | Vulkan (env) | PostChain 3本とも生成成功 → その先で形式不一致パニック (修正2で解消) |
| 3 | Blur+形式修正版 | Vulkan (env) | **成功: Frame 4140+ を描画** (~30fps)。終了はオーナー自身のキー操作による (ログに [INPUT:KEY] 記録、パニック/ダンプなし) |
| 4 | 同上 | DX12 (env、当時の既定候補) | **失敗 (2回とも同一)**: ロード中の `create_bind_group` で "Not enough memory left" パニック。同一メッシュ `BLD06Mid01:32` で決定的に再現 → 下記シーム |
| 5 | 最終版 (既定選択) | **Vulkan (既定、env なし)** | **成功: Frame 4890+、dt ~0.013s で生存確認** → スクリーンショット撮影後に終了 |
| 6 | 最終版 (既定選択) | Vulkan (既定) | **成功** (クリーンなスクリーンショット取得用に再起動。Pennsylvania Avenue が描画されている)。stage2_screen2.png |

## 開いたままのシーム: DX12 バックエンドの大規模シーン・ロード失敗

- 症状: DX12 では DCWorld08 のロード中、`Device::create_bind_group`
  (`Texture Bind Group: BLD06Mid01:32`) で "Not enough memory left"
  となりパニックする。2回とも同じメッシュで決定的に再現。
- 解釈: wgpu の DX12 バックエンドのディスクリプタヒープ枯渇
  (D3D12 のシェーダ可視サンプラヒープは 2048 上限。シーンは
  メッシュ毎にサンプラ付きバインドグループを数千個生成する)。
  Vulkan ではディスクリプタプールが動的に伸びるため発生しない。
- 対処の方向 (本レーン範囲外、Phase 12 長尾または描画層の課題):
  テクスチャ単位でバインドグループを共有する等の生成数削減。
- 現時点の扱い: DX12 は `WGPU_BACKEND=dx12` のオプトイン実験扱い。
  既定は Vulkan。**描画層に DX12 固有の前提を入れないこと**
  (Android 対応 = Vulkan が本線)。

## 今後のコードベースへの申し送り

- バックエンドは Vulkan が本線 (Android 含むマルチプラットフォーム)。
  DX12 は Windows の任意選択肢であり、固有前提を描画層に埋めない。
- ポストチェーン等のフルスクリーンシェーダでは、暗黙微分
  textureSample をループ内で使わない。ミップ0のみをサンプルする
  パスでは textureSampleLevel を使う (今回のドライバ AV の教訓)。

## テスト

- `cargo test --workspace` (Blur 修正 + 形式修正 + マーカー除去後の
  ツリー): **274 passed / 0 failed / 1 ignored** (cargo exit 0)。
- その後 init.rs のバックエンド候補リスト変更 (Vulkan 優先化) のみが
  入ったため、最終コミット済みツリーで `cargo test -p fo3_viewer` を
  再実行: **32 passed / 0 failed** (cargo exit 0)。
  fo3_render は前者の実行で最終状態をカバー済み。
- release ビルド (`cargo build --release -p fo3_viewer`): 成功。
  最終バイナリ = `A:\Project\openfo3-crashfix\target\release\fo3_viewer.exe`、
  上記 Stage 2 の #5/#6 はこのバイナリで検証した。

## 申し送り (マネージャー向け)

- オーナーのデスクトップショートカットは未だ int4 ツリーの
  未修正バイナリを指している。本ブランチの統合後にショートカットの
  向き先を更新すること。
- スクリーンショット: [stage2_screen2.png](sandbox://workspace/openfallout3/stage2_screen2.png)
  (stage2_screen.png はコンソール窓に大半が隠れた版)

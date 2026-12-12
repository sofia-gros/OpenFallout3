# CRASH1 — fo3_viewer 初回フレーム・クラッシュ診断 (2026-12-04)

対象: デスクトップショートカットから起動した release 版 fo3_viewer
(`A:\Project\openfo3-int4\target\release\fo3_viewer.exe`, port/main @ fa42bbd,
引数 `world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" DCWorld08 17 -8`)。
本レーンは読み取り専用フォレンジクス。ビューアの再起動・ビルドは行っていない。

## 1. イベントログ判定: **ネイティブクラッシュ (Rust panic ではない)**

Application ログ (Event ID 1000, Application Error) に fo3_viewer.exe の障害記録が
**2 回の起動分、計 4 件**ある (JST):

| 時刻 | PID | 例外コード | 意味 |
|---|---|---|---|
| 11:28:16 | 0x1C40 (7232) | 0xC0000005 | ACCESS_VIOLATION (一次) |
| 11:28:20 | 0x1C40 (7232) | 0xC000041D | STATUS_FATAL_USER_CALLBACK_EXCEPTION (二次) |
| 11:28:34 | 0x8BE8 (35816) | 0xC0000005 | ACCESS_VIOLATION (一次) |
| 11:28:36 | 0x8BE8 (35816) | 0xC000041D | STATUS_FATAL_USER_CALLBACK_EXCEPTION (二次) |

- 障害モジュール: **nvoglv64.dll** (NVIDIA ドライバ, バージョン 32.0.16.2147,
  `C:\Windows\System32\DriverStore\FileRepository\nv_dispi.inf_amd64_...\nvoglv64.dll`)
- 障害オフセット: **0x00000000000F63A9** — 4 件すべて同一。2 回の起動で完全に同じ落ち方
  ＝ 再現性のある決定的クラッシュで、フレークではない。
- Rust panic なら終了コード 101 + stderr にパニック文が出て、Application Error 1000 に
  nvoglv64.dll を障害モジュールとする記録は残らない。本件は SEH のネイティブ例外であり、
  **ドライバ DLL 内で起きたアクセス違反**と確定する。
- 0xC000041D は「ユーザーコールバック (ウィンドウプロシージャ等) の中で例外が発生した」
  際の二次コード。winit の `RedrawRequested` コールバック内で落ちたことと整合する (§3)。
- WER の ReportArchive / ReportQueue に fo3 名義のフォルダは確認時点では無し
  (イベント自体には Report Id が付いている)。ただし下記ダンプがそれより有用。

### クラッシュダンプが既に存在する (再現起動なしで解析可能)

`C:\Users\metal\AppData\Local\CrashDumps\`:

- `fo3_viewer.exe.7232.dmp` (44,752,367 B, 11:28:19) / `fo3_viewer.exe(1).7232.dmp` (11:28:22)
- `fo3_viewer.exe.35816.dmp` (44,780,503 B, 11:28:36) / `fo3_viewer.exe(1).35816.dmp` (11:28:38)

## 2. オーナー目撃証言 (2026-12-04 11:31 追加)

- ゲームウィンドウは表示されたが**真っ白で、一度も何も描画されなかった**。
- Frame 1 ハートビートの直後、ゲームウィンドウとコンソールが**同時に閉じた**。
- エラーテキストは一切見ていない。

→ 「present が一度も完了していない」ことの裏付け。落ちたのは最初の描画経路の中。

## 3. コード経路: ハートビートは初回 present より「前」

- `crates/fo3_viewer/src/app/handler.rs:56-58` — `RedrawRequested` ハンドラは
  `state.update()` → `state.render()` の順に呼ぶ。
- `crates/fo3_viewer/src/app/update.rs:86` — ハートビートは update() の冒頭
  (frame_count 加算直後) で出力される。
- つまり Frame 1 ハートビート = 「update() 1 回目に入った」印でしかなく、
  その後の **render() 1 回目の中で落ちた**と読むのが正しい。
  ロード画面フェーズでは state が None のため描画は一切走らず
  (handler.rs の早期 return)、present の初回試行はこの render() が最初。
- render() の末尾 (`crates/fo3_viewer/src/app/render.rs`, 全 315 行):
  `queue.submit(encoder.finish())` → `output.present()`。
  GPU 仕事の初回実行と初回 present はこの 2 文で初めて起きる。
- ウィンドウが真っ白だったのは、present が一度も完了しなかったため当然の帰結。

### 初回 render() で「初めて」起きること (ロード中には起きていない)

1. `PostChain::new` (`crates/fo3_render/src/post.rs:289`〜) — 初回フレームでのみ生成。
   Rgba16Float の HDR/ブルームテクスチャ + **3 本のレンダーパイプライン
   (bright / blur / composite) をここで初めて生成** → ドライバ側シェーダコンパイルが
   初めて走る。RenderContext 側のパイプラインはロード中に生成済みで無事だった。
2. シャドウパスの**初回実行** (`crates/fo3_render/src/scene/mod.rs:537` render_shadow)。
   2048² 深度テクスチャへの深度専用パス、静的メッシュ 2,415 件規模の draw_indexed。
3. メインパスでの**シャドウ比較サンプリング初回実行** — 10c フィニッシャー (408b249) が
   シャドウテクスチャ/比較サンプラ/ライト VP を group 0 の binding 2/3/4 に畳み込んだ
   ばかりで、この実ウィンドウ経路での実行は今回が初めて
   (ヘッドレスのストリーミングテストは surface も present も無く、シャドウサンプリングを
   伴う実描画はしていない)。
4. PostChain composite の初回実行 (HDR → スワップチェーンへの合成パス)。
5. 初回 present (PresentMode::Fifo, desired_maximum_frame_latency=2;
   `crates/fo3_viewer/src/app/init.rs` の surface 設定)。

### 逆に、容疑から外れるもの

- update() 後半のゲームロジック tick (スクリプト VM / AI / 物理 / ストリーミング判定) は
  純 Rust で、失敗すれば panic (終了 101 + テキスト) になる。ドライバ DLL 内 AV にはならない。
  しかもスポーン直後のストリーミング判定は no-op、bink は false。
- ロード経路そのもの: 同一セッションでデバイス生成・バッファ/テクスチャ投入・
  RenderContext のパイプライン生成まで完了しており、ドライバはそこまで正常だった。
- バインドグループ上限問題 (10c フィニッシャーで修正済み) の再発としての
  wgpu バリデーションエラー: リポジトリ内に `on_uncaptured_error` の設定は無く
  (findstr で 0 件)、バリデーションエラーなら既定ハンドラが panic を起こし
  stderr に文面が出るはずで、イベントログの SEH 記録とも目撃 (エラー文なし) とも合わない。

### バックエンドについて

- `init.rs`: `wgpu::Instance::default()` (全バックエンド有効) +
  `request_adapter(HighPerformance, compatible_surface)`、`Limits::default()`、
  必須機能は TEXTURE_COMPRESSION_BC のみ。アダプタ情報のログ出力はコードに無い。
- Windows + wgpu 24 の列挙順では通常 Vulkan が選ばれる。nvoglv64.dll は NVIDIA の
  Vulkan ICD も同居する DLL のため、障害モジュール名だけでは GL/Vulkan の断定はできない。

## 4. 原因ランキング

1. **初回 submit でのドライバ AV** — シャドウパス初回実行 + メインパスでの
   シャドウ比較サンプリング初回実行 (フィニッシャーの group 0 畳み込み経路) +
   composite を含む、10c の新フレーム全体の初回 GPU 実行が最有力。
   根拠: ロード完了までドライバ正常 / present 未完了 / 固定オフセットで決定的 /
   コールバック内例外 (0xC000041D) が RedrawRequested 内の落ち方と一致。
2. **PostChain::new でのパイプライン初回生成** (ドライバのシェーダコンパイル中 AV)。
   render() の中で submit より前に起きる唯一の大きな初回ドライバ仕事。
3. **初回 present / スワップチェーン自体** (Fifo + frame latency 2 の初回フリップ)。
   ただし通常これは最も枯れた経路で、1・2 より可能性は低い。

1 と 2 の切り分けはダンプのスタックトレースで即断できる (下記)。

## 5. 推奨する次手順 (本レーンでは実行しない)

1. **まず既存ダンプを解析する (再現起動は不要)**:
   `cdb -z "C:\Users\metal\AppData\Local\CrashDumps\fo3_viewer.exe.7232.dmp" -c "!analyze -v; k"`
   (cdb は Windows SDK の Debugging Tools。無ければ WinDbg でも可。)
   障害スレッドのスタックが `create_render_pipeline` 系なら原因 2、
   `queue_submit` / present 系なら原因 1/3 と確定する。
2. ダンプで確定しない場合のみ、再現キャプチャ起動 (デスクトップセッション、窓は出す):
   環境変数 `RUST_BACKTRACE=1` を付け、stdout/stderr を
   `A:\Project\openfo3-re\staging\` のファイルへリダイレクトして起動。
   あわせて `WGPU_BACKEND` を変えた 2 本立て (vulkan / dx12、必要なら gl) で
   バックエンド依存かどうかを切り分ける — 片方だけで落ちればドライバ経路の特定になる。
3. 10c 機能の二分探索: シャドウ / ポストチェーンには実行時トグルが無い
   (F3 フォグ等のキーとは別系統) ため、必要なら一時的な無効化ビルドで
   「シャドウ OFF」「ポスト OFF」を分けて起動確認するのが最短。

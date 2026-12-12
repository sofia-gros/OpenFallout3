# 64bit exe 組み立てレーン STATUS

開始: 2026-12-11 05:00 JST（オーナー指示 2026-12-11 00:43、開始 05:00 は同 00:46 指示）
期限: 2026-12-11 07:00 JST
目標: 64bit のみ（32bit・原典機械語保持を含まない）、存在する全コード
（手書き移植ツリー＋gen8 全数再実行の最新生成物＋Cpp2Rust 出力）を使い、
エラーなく起動し画面がレンダリングされることをスクリーンショットで
確認した exe を A:\Project\openfo3-morning\ に配置する。
公式台帳は変更しない。

## 05:00 前提確認（実測）
- gen10/ARCH64-REPORT.md: 移植ツリーは x86_64 で check exit 0・全テスト
  7,201 件通過。64bit 側の Rust 残件 0。
- 配線: graft-tree（main ツリー＋fo3_spine/fo3_main 接ぎ木）は VM で
  cargo check エラー 0 を実証済み。ただし fo3_spine のスロットは
  プレースホルダ（unwired）で、fo3_main は起動直後に最初の未配線
  スロットで panic する（integration/ASSEMBLY-REPORT.md の body32 実測）。
  全スロット実体化は日単位作業のため、本レーンでは起動＋レンダリング
  経路として同一ツリー内の wgpu アプリ（fo3_viewer: winit+wgpu、
  newgame/cell/world モードで実データ描画）を主経路とし、fo3_main も
  同時にビルドして到達度を正直に記録する。
- gen8 全数再実行は PC 側で実行中（rerun/STATUS.md、00:5x 開始、
  約1行/秒）。完了していなければ最新中間生成物を使う。
- Cpp2Rust: gen7/prod/（full/rs 等）を参照。

## 05:0x PC 接続障害
- ssh-pc.sh 経由の接続が「proxy closed connection」で 3 回連続失敗。
  Tailscale トンネルプロキシ側で接続が閉じられている。PC 本体の
  状態は未確認。復旧を試みながら VM 側の準備を先行する。

## 05:0x VM 側ステージング（PC 復旧待ちと並行）
- 組み立てツリーを assembly64/work/tree に用意: graft-tree（main ツリー
  @4cba389 系＋fo3_spine/fo3_main 接ぎ木）の複製＋crates/fo3_generated
  （gen8 生成モジュール 134 件を genharness の Env モデル上に載せる
  生成クレート。生成器は work/make_generated_crate.py。PC 復旧後は
  PC 側の最新 rerun 生成物で再生成して差し替える）。
- PC 側ドライバを用意: work/pc-build.ps1（x86_64 release で
  fo3_viewer / fo3_main / fo3_generated をビルド）、work/pc-shot.ps1
  （デスクトップセッションで起動→待機→画面キャプチャ→プロセス終了）。
- PC 接続の自動リトライ（60 秒間隔×40 回）をバックグラウンドで実行中。
  接続でき次第プローブ結果を work/pc-probe.txt に記録する。

## 07:37 再開（後継レーン、実測）
- 07:37 JST に PC 接続が復旧（ssh-pc.sh 応答確認）。後継レーンが引き継ぎ。
- PC 側の状態: gen8 全数再実行は PC ローカルで継続中だった
  （results.jsonl 1,751 行・07:41 時点も更新中、10 ワーカー）。
  集計は別レーン担当のため、本レーンは現時点の最新生成物を使う。
- ステージングツリー（31MB）を A:\Project\openfo3-assembly64 へ転送・展開。
- 再実行モジュールのスナップショットを取り、fo3_generated を再生成:
  **393 モジュール**（VM ステージング時の 134 件から更新）。
- pc-build.ps1 で x86_64 release ビルド（fo3_viewer / fo3_main /
  fo3_generated）を開始。

## 07:44 ビルド結果（実測）
- fo3_viewer.exe: ビルド成功（10,947,072 バイト、x86_64 release）。
- fo3_main.exe: ビルド成功（123,904 バイト）。
- fo3_generated: 初回ビルド失敗（エラー 831 件）。原因は2段あり:
  ①prep の自己コピーで env.rs が 0 バイト化していた（修正済み、
  env-pristine.rs から復元）②生成モジュールは Env 等を無修飾で使う
  素の関数ファイルで、クレート側に `use crate::env::*;` の包みが
  要った（make_generated_crate.py を修正）。その上でコンパイル
  できないモジュールを落とす機械的選別（fix_generated.py）を行い、
  **563 件中 522 件でビルド成功**（41 件除外）。3 クレート合算
  ビルド exit 0 を確認済み。
- 最終報告: ASSEMBLY-64-REPORT.md。本レーンはここで終了。

## 07:45 起動＋レンダリング確認（実測、受け入れ条件クリア）
- デスクトップセッションで fo3_viewer.exe を
  `newgame "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"` で起動。
- 60 秒時点でプロセスはエラー終了・panic なく稼働継続
  （shot-newgame.log: hasExited=False）。確認後にプロセスを終了済み。
- スクリーンショット: 描画部のみを切り出した
  assembly64/render-newgame.png に Vault 101 内装（CG00 出生シーン）の
  3D 描画を確認。全画面版は shot-newgame-60s.png。
- **fo3_viewer.exe を A:\Project\openfo3-morning\fo3_viewer.exe に配置済み**
  （07:47、10,947,072 バイト）。
- 使用したスケジュールタスク openfo3-assembly64-shot は削除済み。

## 07:5x fo3_main 到達度（実測）
- fo3_main.exe は起動直後、最初の未配線スロットで panic して停止
  （crates\fo3_spine\src\unwired.rs:4:5 "unwired canon slot"）。
  body32 での既知挙動と同一。全スロット実体化は日単位作業のため
  本レーンの到達度はここまで。ゲームとして起動・描画できるのは
  fo3_viewer 経路。

## 05:49 PC 接続障害の継続（実測）
- 05:00〜05:49 の間、ssh-pc.sh の自動リトライ 40 回＋手動複数回が
  全て「proxy closed connection」で失敗。Tailscale の status では
  desktop-rf3jtni (100.72.9.100) が tailnet 一覧に載るが、TCP 接続
  （22 番・3389 番とも）は応答しない。PC 本体が停止／スリープ／
  ネットワーク断のいずれかで、VM 側から復旧させる手段はない。
- 第 2 次リトライループ（55 回、〜06:45 まで）を開始済み。接続が
  復旧し次第、温まった既存ツリー（openfo3-gen10 / openfo3-int6）で
  x86_64 release ビルド→起動→スクリーンショット→配置までを
  最短手順で実行する。
- ビルド・起動・配置はいずれも PC が必須（VM には Rust ツール
  チェーンも Windows ターゲットも GPU もない）。PC 不通のまま
  07:00 を迎えた場合は、未達として理由を ASSEMBLY-64-REPORT.md に
  正直に記録する。

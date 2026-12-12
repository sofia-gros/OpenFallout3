# S2-VV-31 — 検証ステータス: 完了

- 対象ファイル: src/f3staging/f3blk_00500000_o2_2.cpp (ledger-G012)
- このファイルがゲームですること (1行): ワールドスペースのリセット、VATSカメラ用モデル表示の切替、スクリプト条件 GetCurrentAIProcedure の値計算、参照オブジェクトの全リスト除去を担う。
- キュー行: 4 (未実装3 + 中身が違う1)。現代化層1行 (00518e30 CopyTarget コピー構築) は対象外。
- 下書きの実体: vm-drafts/b014 (commit 8432c5a) の fo3_gamebryo_core
  b014_game_a.rs / b014_game_a2.rs / b014_game_c.rs。
  census の wv-m46 指しは landed.tsv 経由の B014 ステータスへのポインタのみで、
  wv-m46 ツリー内に当該コードは無い (実測で確認)。TREESCAN の not_found は
   mention 照合の限界で、実コードは存在した。
- 検証クローン: ~/workspace/openfallout3/vm-drafts/vv-31
  (git clone --local from b014, branch nextwave-b014-draft, origin は GitHub URL
  https://github.com/sofia-gros/OpenFallout3.git に付け替え、identity 設定済み、push なし)
- 修正コミット: **bf34e72** (ローカルのみ、未 push)

## スコープテスト (実測)
- `cargo test -p fo3_gamebryo_core --lib b014` (flock -w 1800 ~/workspace/.cargo-build.lock、
  CARGO_BUILD_JOBS=2、private CARGO_TARGET_DIR=vv-31-scratch/target、実行後削除済み)
- 結果: **22 passed / 0 failed** (1013 filtered out)。内訳には同一クレート内の
  他 B014 モジュールのテストも含む。本ファイル分は world_reset 2件、
  model_switch 2件、model_scene 1件、condition 3件、remove (b014_game_a 内包) 等。
- ビルド警告 13件は stdcall_noops.rs 等の既存ファイル由来 (末尾出力で確認範囲)。
  FULLTEST はオーナー指示により停止のまま未実行。

## 行ごとの判定 (element-v1: 正典本文 f3_decomp と要素単位で照合)

### (a) 下書きどおり一致 (flip-ready) — 1行
- 00519040 remove_from_all_lists (b014_game_a.rs): 正典 = item 非 null なら
  EnterCriticalSection → 4リスト (bbc, bac, bf0, bc8 の順) から除去 →
  LeaveCriticalSection。下書きはロック→添字0..4順次除去→解放で順序・条件とも一致。

### (b) 本レーンで修正 (flip 不可、独立再監査が別途必要) — 3行
- 00504f60 reset_world_state (b014_game_c.rs): 台帳トレースは
  if(!FUN_004543f0()) の範囲を末尾まで広げて読んでいたが、正典本文は
  `if(!FUN_004543f0())flags4C|=1;` で条件はこの1文のみ。以後の代入
  (value7C=0.f, value40/44=0, value90=1.f, value74/78=0, value94/98=0.f)、
  FUN_005042a0 呼び出し、valueC8=大域 float、value9C/value48=0、valueCC=0.f、
  reference Clear、mapD4/mapE0 Clear は無条件。下書きの入れ子を正典どおりに
  解消し、value7C/valueC8 の型も正典どおり float に直した。代入順は元から一致。
- 00511510 condition_value (b014_game_a2.rs): 種別→値の全対応表 (45ケース+
  default -1.0) と case 42 の else-if 接続 (kind==3 に付く) は下書きが正典どおり。
  修正点: (1) コンソール記録と return true は正典では参照チェックの if の外で
  常時実行されるのに下書きは内側に置き無効入力で false を返していた → 外へ移動し
  常時 true に。(2) 4番目の条件「現在の記録が取得できること」が欠落 → has_record を追加。
  (3) 値表/種別表は正典では float 配列 → 引数を f32 にし f64 へ拡張して代入。
- 00507cd0 (b014_game_c.rs + 新規 b014_game_c2.rs): 下書きは後段 switch のみで
  前段が無く、後段にも差異が4件あった。
  前段を prepare_model_scene としてシーム付きで着地: モデル非空→読込、
  シーン有→カメラ探索、カメラ無→警告→シーン空化→モデル解放、
  シーン残→Bit5 付随呼び出し→更新→アニメ判定 (animated==-1 のみ)→
  位置警告→錐台警告、の順序は正典どおり。アニメ判定内部の制御子チェーンは
  detect_animation シームの内側 (下書き流儀のシーム境界)。
  後段の修正: (i) 種別2・モード3 の早期 return を廃止 (正典は switch 後も続行)。
  (ii) リセット群 (value1974/1978=0、位置2つ=番兵) と状態処理・最終呼び出しを
  全種別で switch 後に実行するよう移動。(iii) 状態イベントの else-if は
  (state 有 && 未通知) 全体に付くため、state が無い場合も第2枝
  (通知済 && モード≠2 → 通知解除+イベント1) が発火する形に修正。
  (iv) 最終呼び出し (secondary_call) は無条件化。(v) switch 前の
  input=arg / active=true の記録が欠落していたので追加。
  400行規則のため前段は b014_game_c2.rs に分割 (c=382行, c2=105行)。

### (c) 保留 — 0行

## 備考
- 台帳 G012 の 00504f60 トレース自体が正典本文と食い違う (条件範囲の誤読)。
  台帳側の訂正候補として親へ報告する。
- (b) の3行は本レーンが実装者になったため、合格 flip には別レーンの独立再監査が必要。

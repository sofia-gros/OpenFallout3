# S2-VV-32 — 検証ステータス

- 対象ファイル: src/bsmenu/tile3d.cpp (ledger-G006)
- このファイルがゲームですること (1行): メニュー画面で 3D モデルを表示するタイル (Tile3D) の初期化・モデル読み込み・アニメーション再生を担う。
- 検証クローン: ~/workspace/openfallout3/vm-drafts/vv-32
  (git clone --local from vm-drafts/integrate @ da77641、origin は GitHub URL に付け替え、push なし)
- コミット: ef410d2 (ローカルのみ)

## 行数の食い違い (報告事項)
- landscape はキュー3行、chunk map (audit/chunks.tsv) は本ファイル4行。
- 実測: ledger-G006.tsv で field3 が完全一致する行は3行 (全て「関数がない未実装」)。
  4行目は field3 が `src/bsmenu/tile3d.cpp (chunk scope)` とサフィックス付きの
  移植側のみ存在行で、完全一致 grep では漏れる。キューは実質4行として検証した。
- FUNCTION-INVENTORY-BY-FILE.tsv も unit_functions=1 / n_missing=3 で、
  正典側は3行 (うち index 本体は InitTile 1件 + containment 2件) と整合。

## element-v1 トレース照合

### 00bfddf0 InitTile — (b) 本レーンが実装 (要・別レーン再監査)
- 下書き: 無し。rows.json/landed.tsv に本ファイルの下書きポインタは無く、
  integrate ツリー全域 grep でも InitTile / trait ID 群の実体なし (実測)。
  既存の Tile3DState (tile_accessors.rs) は定数 904 返却のみで InitTile は無い。
- 正典トレース (f3_decomp/src/bsmenu/tile3d.cpp 本文を全読):
  1. Tile::Init(apParent, apName, apReplacedTile) — 引数そのまま
  2. Set(0xff5, 255.0f, true)
  3. Set(0xfb2, 255.0f, true)
  4. Set(0xfb3, 255.0f, true)
  5. Set(0xfb4, 255.0f, true)
  6. Set(0xfa9, 255.0f, true)
  7. Set(0xfa3, 1.0f, true)
  8. SetTileType(3)
  9. ゲームタイマ Enable()
  10. ゲームタイマ Update(GetTickCount()) — ティック読みは Enable の後
  分岐・ループ・早期 return なし、void。
- 移植側 (新規 crates/fo3_ui/src/tile3d.rs の init_tile_3d):
  上記10ステップを同順・同定数で対応。基底 Init / trait Set / SetTileType /
  タイマは他ファイル所有のため Tile3dInitEffects シーム経由 (VV-31 の
  「シーム付きで着地」前例に倣う)。ティックは FnOnce で Enable 後にのみ
  評価される形にし、評価順序も一致させた。テストで呼び出し列の完全一致と
  「ティック読みは Enable 後・1回のみ」を検証。
- 台帳トレースと正典本文は一致 (台帳の誤読なし)。

### 0078bb60 — (c) 保留: 正典に本文が存在しない
- canon-index 実測: VA 0x0078bb60 は index 本体 0x0078bb50 (Pool コンストラクタ、
  size 197、所属ファイルは src/f3staging/f3blk_00780000_o2.cpp) の内側。
- tile3d.cpp 内では null 初期化された関数ポインタ宣言と、0x0078a9f0 の
  リスト接合ヘルパ内での間接呼び出し先として現れるのみで、本文は正典の
  どこにも無い。本文なしに計算トレースは作れず、推測実装は規則違反のため保留。
- 備考: 呼び出し側ヘルパ (0x0078a9f0) 自体の行は本キューの対象外。

### 009ff690 — (c) 保留: 正典に本文が存在しない
- canon-index 実測: VA 0x009ff690 は index 本体 0x009fccc0 (Havok
  JacobianAtoms、size 16216、所属は src/f3staging/f3blk_009e0000_od_3.cpp) の内側。
- tile3d.cpp 内では宣言のみ。Tile3D デストラクタシェルが flag 0x2000 が
  立っていない場合に呼ぶが、本文は正典のどこにも無い。同上、保留。

### MenuRuntime (移植側にのみ存在) — (c) 保留: 正典対応物なし (全体調整事項)
- 実在確認: fo3_render/src/ui_xml/{runtime.rs,parser.rs,ast.rs} に
  MenuRuntime が台帳 port_trace どおり存在 (set_io_flag / set_io_num /
  set_text / render_to_batch、NodeType = Menu/Rect/Image/Text/HotRect/
  Template、3D 変種なし) を実測で確認。
- 正典のメニュー系は数値トレイト ID の Tile/Tile3D 階層であり、本実装は
  対応物として主張されていない (台帳注記どおり coordinator が全体調整)。
  本レーンでは flip も改変もしない。

## テスト
- スコープ: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、
  private CARGO_TARGET_DIR (target-vv32、実行後削除済み) で
  `cargo test -p fo3_ui tile3d` → 2 passed / 0 failed (exit 0)。
  FULLTEST はオーナー指示により停止中のため未実施。
- 途中経過: 初回実行は flock 待ち中に SIGTERM で終了 (出力なし)。
  オーナー事前承認 (2026-12-07 14:57) に基づき止まらず再実行し、
  2回目で正常完了。cargo の実パスは
  ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin。

## 判定サマリ
- (a) 下書きどおり一致 (flip-ready): 0行
- (b) 本レーンが実装 — 要・独立再監査: 1行 (00bfddf0 InitTile)
- (c) 保留: 3行 (0078bb60 / 009ff690 = 正典本文なし、MenuRuntime = 移植側のみ・全体調整事項)

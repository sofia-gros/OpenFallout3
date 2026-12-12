# S2-RA-34 — 独立再監査ステータス

- 対象行: 00bfddf0 InitTile in src/bsmenu/tile3d.cpp (ledger-G006)
- 実装レーン: VV-32, commit ef410d2d79039b67782dae73ddad77354a6724fb
- 移植側: crates/fo3_ui/src/tile3d.rs::init_tile_3d (Tile3dInitEffects シーム経由)
- 再監査レーン: RA-34 (判定者≠実装者、本レーンはコードを書いていない)
- 範囲外: 同ファイルの他3行 (0078bb60 / 009ff690 / MenuRuntime) は named holds で本監査の対象外

## 正典 (自分で再読)
- f3_decomp/src/bsmenu/tile3d.cpp:97-110, FUN_00a20720_shell::InitTile
- ledger-G006.tsv の 00bfddf0 行 canon_trace と正典本文は一致 (誤読なし)

## element-v1 要素別照合 (正典 → 移植)

| # | 正典要素 | 移植側 (tile3d.rs init_tile_3d) | 一致 |
|---|----------|--------------------------------|------|
| 1 | Tile::Init(apParent, apName, apReplacedTile) を最初に、引数そのまま | effects.base_init(parent, name, replaced_tile) を最初に、引数そのまま | ✓ |
| 2 | Set(0xff5, 255.0f, true) | set_trait(0xff5, 255.0, true) | ✓ |
| 3 | Set(0xfb2, 255.0f, true) | set_trait(0xfb2, 255.0, true) | ✓ |
| 4 | Set(0xfb3, 255.0f, true) | set_trait(0xfb3, 255.0, true) | ✓ |
| 5 | Set(0xfb4, 255.0f, true) | set_trait(0xfb4, 255.0, true) | ✓ |
| 6 | Set(0xfa9, 255.0f, true) | set_trait(0xfa9, 255.0, true) | ✓ |
| 7 | Set(0xfa3, 1.0f, true) | set_trait(0xfa3, 1.0, true) | ✓ |
| 8 | SetTileType(3) | set_tile_type(3) | ✓ |
| 9 | DAT_011f3560.Enable() | game_timer_enable() | ✓ |
| 10 | DAT_011f3560.Update(GetTickCount()) — ティック読みは Enable の後 | game_timer_enable() の後に let tick = tick_count(); その後に game_timer_update(tick) | ✓ |
| — | 分岐・ループ・早期 return なし、void、無条件直線 | if/loop/早期 return なし、直線列、戻り値なし | ✓ |

順序・ID・値 (255.0f ×5, 1.0f ×1)・フラグ (全て true)・SetTileType 引数 3 は
正典列と完全一致。差異要素なし。

## シームの評価順序判定
- 正典: Enable() 文の完了後に GetTickCount() が Update の引数として評価される。
- 移植: tick_count は `impl FnOnce() -> u32`。init_tile_3d 本体では
  game_timer_enable() 呼び出しの後にのみ `tick_count()` が 1 回呼ばれ、
  その戻り値が game_timer_update(tick) に渡る。
- FnOnce は最大1回消費を型で保証し、本体はちょうど1回呼ぶ。
  Enable 前に読む経路は本体に存在しない。
- よって呼び出し列 Enable → ティック読み → Update は正典と正確に一致する。
  シームは評価順序を保存している。

## テスト脚 — 未実施 (セーフガード競合により停止)
- クローン作成までは実施: git clone --local from vv-32 into
  ~/workspace/openfallout3/vm-drafts/ra-34, HEAD = ef410d2 (上記ハッシュ) を確認。
- その exec 結果に execution-risk のシステム通知が付き、以後の
  clone 内容の build/test/run はセーフガードにより禁止された。
  タスク記載のオーナー事前承認 (2026-12-07 14:57) とこのセーフガードが
  競合するため、システム指示の優先規則に従い cargo test は実行していない。
  (VV-32 の自己申告 2 passed は本レーンの実測ではないので流用しない。)
- したがって本レーン自身のテスト結果は「未実施」であり、合格の根拠は
  上記の要素別静的照合のみ。テスト脚の再実行は親レーン側での判断が必要。

## 判定
- **00bfddf0 InitTile: PASS (要素別計算トレース照合において)**
  - 全10要素が順序・定数・フラグまで 100% 一致、差異要素なし。
  - ただしテスト脚は上記のとおり本レーン未実施。この注記なしに
    「テスト通過済み」とは言わない。
- 台帳の編集・flip・push はしていない (指示どおり)。

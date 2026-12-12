# S2-VV-196 STATUS — 専任照合 004e8c70 (f3blk_004e0000_o2.cpp)
- 開始: 2026-12-08 16:07 JST / 対象: 正典本文711行 (@f3区間 5525-6235行、自分で切り出し・行数計測済)
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ (work/p3/Fallout3.exe を自分で md5sum)
- 下書き実在確認: vm-drafts/reatk-b1-e0000f/crates/fo3_gamebryo_core/src/reatk_b1_e0000f/m01.rs::container_weight (36行) + tests t01 (7テスト)
- バイナリ逆アセンブル (0x4e8c70-0x4e8d3d) で正典本文と全要素一致を確認:
  - container lookup は2回インライン評価 (guard + else分岐), baseForm=[this+0x1C], typeID byte [+0x04], 0x1B→+0x30, 0x2A/0x2B→+0x64, 他/ null→0
  - extras lookup call 0x40ab00 (ecx=this+0x40), 非null時 call 0x47ee00 (float), null時 2回目lookup→call 0x452860 (float)
  - IsActor = vtable+0x100 (slot64, プリアンブルの Unk000..Unk0FC の次と一致)
  - player判定: global [0x107a104] と this ポインタ比較; 非player: result を f64 化して call 0x6f6bc0 (double) と比較, 超過時のみ再呼出して f32 へ格納 (呼出2回)
  - player: fld [player+0x9B8] (extraWeight; プリアンブル字段数 605個×4+0x44=0x9B8 と一致) を f32 result に加算
- 段階: [x] 所在確認 [x] 正典読解 [x] バイナリ確認 [ ] 差異列挙 [ ] 後継コピー修正 [ ] テスト+mutant
- 差異 (下書き m01::container_weight の snapshot 化、5件):
  D1 container lookup: 下書きは has_container bool + container_weight f32 の事前計算入力。正典/バイナリは baseForm(+0x1C) と typeID byte(+0x04) を読み type dispatch (0x1B→+0x30 / 0x2A,0x2B→+0x64 / 他・null→なし) を guard と else 分岐で2回評価する。下書きは dispatch 自体が消失。
  D2 extras lookup (0x40ab00, this+0x40) と changes weight (0x47ee00) が Option<f32> 1個に畳み込み。下書きは呼出回数・順序・対象トークンを保持しない。
  D3 IsActor が bool 字段に snapshot 化。正典は container ブロック後に vtable+0x100 の仮想呼出を無条件に1回。
  D4 player 判定が bool 字段に snapshot 化。正典は IsActor 後に global [0x107a104] と this のポインタ比較。
  D5 extraWeight 読取が事前供給字段に snapshot 化。正典は player 分岐内でのみ player+0x9B8 を読む。
  ※ cap (0x6f6bc0) の f64 比較・2回呼出・f32 格納は下書きでも正しく seam 化されていた (差異なし)。初期値0.0、changes 優先、加算の f32 丸めも一致。
- 修正: 後継コピー vv-196/crate (fo3_gamebryo_core 単独クレート, reatk_b1_e0000f::m01) で全呼出を正典位置の seam 化し、container dispatch はプリアンブルの実関数として実装。フィールド読取 (baseForm/type byte/extraWeight) は直接モデル化。下書きツリー無編集。
- テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済):
  - 修正形: 13 passed / 0 failed (tests/reatk_b1_e0000f_t01.rs、呼出順序ログ・トークン・呼出回数を assert)
  - mutant (スクラッチ側のみ): M1 dispatch offset 0x30→0x64: 1 failed / M2 changes lookup 無効化: 2 failed / M3 IsActor を container 前へ: 2 failed / M4 cap 1回化: 2 failed / M5 f32 比較化: 1 failed / M6 player 判定反転: 6 failed — 全 mutant が弁別に失敗することを確認。
- hold: なし (全要素を正直に一致可能だった)。台帳フリップなし、PC未接触、鍵素材未接触。
- 完了: 2026-12-08。再照合は別 RA レーン担当。

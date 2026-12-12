# S2-VV-204-STATUS — 004fc020 (f3blk_004e0000_o2.cpp) 専任照合

- 開始: 2026-12-08 16:07 JST / 完了: 2026-12-08 16:36 JST
- バイナリ md5: cca1519163124089e768cfe336c416a5（playercam-work/Fallout3.exe、指示値と一致）
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行30156〜31578 = 1423行（自ら計数）。切り出し vv-204/canon/canon_004fc020.txt。本体は同ファイル行1215〜1423相当（名前空間内 Ref 本体）、プリアンブル（NiAVObject/BaseForm/Process/ExtraList/RenderState 等の全定義、HasCollisionData、GetScale、RemoveExtra10、Radio::ClearCell 等）も精読。
- バイナリ裏付け (objdump): 入口の TLS キャッシュ経由 Get3D インライン展開・早期 return の呼出 0x4297f0/0x4f5f00、型比較 0x25 (4fc245/4fc31f/4fc813)・0x1c (4fc891)、flags 0x80000 test (4fc733)、detach 分岐 call 0x724400→0x6f23b0 / vtable+0xe8、fade 処理 (vtable+0x10 → +0xcc へ 0 格納 → flags>>0x11)、末尾 radio (call 0x8257f0 否定、0x40aac0×3、0x423840×2、0x4d6de0)。被呼出 0x7650b0 本体も確認（process 有無で level / -1）。
- 下書き: step2-scratch-reatk-b1-e0000f/crate/src/m09.rs `m09::set_3d`（無編集）

## 差異 4件（全て後継コピー vv-204/crate で修正）

- D1 detach 分岐欠落: 正典は述語 FUN_00724400() が真なら Queue::FUN_006f23b0(oldNode)（遅延キュー）、偽なら parent->DetachChild(oldNode)。下書きは無条件 detach_child のみ。→ `queue_detach` 入力追加、真で `queue_detach_child`。
- D2 fade 代入のゲート取り違え: 正典は AsFadeNode() 非null で無条件に fade->AssignReference(0) を実行し、cleaned = fade->IsFlag17() は音声段の入力。下書きは単一 fade17 で代入自体をゲートし音声条件にも流用（fade 存在かつ flag17 偽で代入が落ちる）。→ `fade_node` / `fade_flag17` に分離、cleaned = fade_node && fade_flag17。
- D3 radio セル消去段の欠落: 正典末尾 `if (!Loading FUN_008257f0() && !replacement && extraList.FUN_0040aac0() && ->FUN_00423840()) ClearCell(0)`。下書きはコメントで統合 seam 送りにして未実装。→ `loading` / `radio` / `radio_cell` 入力と `radio_clear_cell` イベントを追加。
- D4 baseForm 存在条件と親ノード条件の欠落: (a) replacement の AssignReference は正典では baseForm 非null が条件（バイナリ 4fc80c で null test 実在）。下書きは型 != 0x25 のみ。(b) replacement の transform/attach は parentNode（旧ノードの親）がある場合のみ。下書きは old_has_parent 単独。→ `has_base` 入力を追加し、早期 return (0x25)・detach ガード・InitFrom3D 段・AssignReference の各 baseForm 存在条件に使用。attach は has_3d && old_has_parent に修正。なお末尾 0x1c チェックは正典・バイナリとも baseForm を無条件 deref するため現行形を維持。

## 差異なしと確認した要素
早期 return（同一ノード時 unregister+f5f00）、親なし unregister、警告段（条件・ClearA/B/C・56180 の順序）、renderState->b=0、prim 消去、f89a0、変形保存と GetScale（0x2b/0x2a 乗算）、modifier bd90/bc90 分岐、scene 登録/特殊、changed 4 / 0x10000000 の保存分岐（非アクター時のみ save 判定）、holder 解放、特殊時 ClearChanged+Clear808/RemoveExtra10、ed800、ClearSlot(0)、衝突→SetRenderFlag(2, collision)+4ef270、アクター後始末（controller/process 5ec/owned delete/other 解放）の順序、音声段（GetNode 引数）、f3de0(true)、セル未接続時 791020+count>0 で 726d90、プレイヤー参照との比較分岐（6e3ce0/aaace0、level<=1 で ClearHigh4f4）、IsRenderFlag4 読取り位置、fac30(0)→needs-reload 分岐（InitFrom3D / unregister）、旧ノードなし時の unregister、f5f00 と fac30(replacement) の位置・回数、obstacle add/remove、0x1c nav。

## テスト実測（flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除）
- 修正形: 全 119 件合格（t01–t10 合計、t09 は 16 件 = 既存10 + 新規6）。ログ vv-204/test.log。
- mutant（scratch コピーのみ、各修正を旧形へ戻す）: M1 (D1) t09 15合格/1失敗 (queue_predicate_defers_detach)、M2 (D2) 15/1 (fade_assign_gated_on_fade_presence_not_flag17)、M3 (D3) 15/1 (radio_cell_clear_tail)、M4 (D4) 14/2 (attach_requires_old_node, assign_ref_requires_base_form)。全 mutant が対応テストでのみ失敗し弁別性を確認。
- hold: なし。台帳フリップなし、PC 未接触、下書きツリー無編集。

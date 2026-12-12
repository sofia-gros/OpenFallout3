# S2-VV-197 状態 (004e8150 / f3blk_004e0000_o2.cpp)

- 担当: VV-197 専任レーン。対象行 004e8150 (正典本文749行、VV-189 で hold・専任レーン推奨)。
- バイナリ md5 実測: cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe) — 指示値と一致。
- 正典所在: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行2927 の @f3 マーカー、次マーカーは行3676 → 区間 2927..3675 = 749行を自ら計数し一致。切り出し: vv-197/canon_004e8150.txt。
- 正典本文の実体: プリアンブルは ProcessAL4e8 (vtable 〜0x808, unk28 はオフセット 0x28) / ExtraListAL4e8 (FUN_0040a990, FUN_0040fd00, FUN_0040b880) / ActorAL4e8 (vs0FC bool, vs04C(int), vs260, FUN_004542d0, m_extra @0x40, m_process は末尾フィールド @0x60) のクラス宣言が大半で、関数本体は区間722〜749行の28行。
- 下書き所在: vm-drafts/reatk-b1-e0000f/crates/fo3_gamebryo_core/src/reatk_b1_e0000f/m02.rs::set_process_flag (実在確認済み)。

## バイナリ実体確認 (objdump, 0x004e8150〜0x004e81eb)
正典本文とバイナリは全要素一致:
- 0x4e8153: vtable+0xFC 呼出, test al (bool gate)
- 0x4e8166: value test → push 0x10000000 してから分岐。非0: call 0x004542d0 (直接呼出)。0: vtable+0x4C 仮想呼出。同一定数 0x10000000。
- 0x4e817f: process ポインタ = this+0x60、null なら extra へ。level = process+0x28。
- 条件評価順: cmp 1 (je で vs260 回避) → test 0 (je 回避) → value test (je 回避) → vtable+0x260 呼出。正典の `level != 1 && level != 0 && value` と同順。
- **0x4e81a2: vs260 呼出の後に process ポインタ (this+0x60) と level (+0x28) を再読**。`cmpl $1, 0x28(%ecx)` + `ja` = 符号なし >1 で適用見送り。再読したポインタで vtable+0x808 に生 value を渡し呼出、戻り値は生 value。
- extra: this+0x40 に対し call 0x0040a990、結果 != value なら、value 非0: call 0x0040fd00(value) して即 return / value 0: call 0x0040b880。常時 return value。
- 注記: バイナリは再読ポインタの null チェック (0x4e81ab) より前に +0x28 を deref する (0x4e81a5)。vs260 が process を null 化した場合は原典でも未定義動作 (deref of null) であり、一致対象外 (オーナーの未定義動作ルール)。モデルでは「適用なし」として扱う。

## 要素単位照合結果
- 差異 D1 (snapshot 化): 下書きは `process_level: Option<i32>` を vs260 イベント前に1回だけ読み、存在と level の両方をその snapshot で決定する。正典/バイナリは vs260 呼出の後に process ポインタと level を再読し、符号なし <=1 判定と適用可否を再読値で決める。vs260 (仮想呼出) が process や level を書き換える場合に計算トレースが分岐する実差異。
- 一致を確認した要素: gate (vs0FC bool)、value 真偽の扱い (生 i32, 非0判定)、set=直接呼出 0x004542d0 / clear=仮想 slot 0x4C の振り分けと定数 0x10000000、vs260 条件と評価順、符号なし <=1 判定 (負 level は適用なし)、vs808 への生 value 渡しと即 return、process 不在/level>1 時の extra への fall-through、extra getter 比較 (!= value)、extra_set の即 return、extra_clear 後の return、全経路で生 value を返すこと。getter (0x0040a990) と gate は本行内では各1回・正典と同位置での読みであり、内部意味論は各関数の行の担当 (モデル seam として field 化されている点は差異としない)。

## 段階
- [x] 所在・md5・正典区間の実在確認
- [x] バイナリ実体確認 (0x004e8150 逆アセンブル)
- [x] 要素単位照合 (差異 D1 のみ)
- [x] 後継コピー修正 + テスト + mutant

## 修正 (後継コピー vv-197/crate/reatk-b1-e0000f、下書きツリーは無編集)
- crates/fo3_gamebryo_core/src/reatk_b1_e0000f/m02.rs:
  - FlagState に `vs260_hook: Option<fn(&mut FlagState)>` を追加 (vs260 seam が process_level を書き換え可能に)。
  - vs260 イベント後に `process_level` を再読し、存在と符号なし <=1 判定を再読値で決めるよう変更 (D1 修正)。doc コメントに再読の根拠 (バイナリ 0x4e81a2) を追記。
- tests/reatk_b1_e0000f_t02.rs: 構築ヘルパに `vs260_hook: None` を追加したのみ (既存8件の期待値は不変)。
- tests/reatk_b1_e0000f_t02b.rs: 新規5件 (再読弁別テスト)。
- 下書き側 m02.rs の md5 は作業前後とも 77bf3d281bf26544be5188a6163bed43 で無編集を確認。

## テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み)
- 修正形: t02 8/8 passed、t02b 5/5 passed。
- mutant (スクラッチコピーで適用判定だけを旧 snapshot 形に戻し hook 呼出は保持): t02 8/8 passed、t02b 3/5 passed・2 failed (vs260_lowers_level_2_to_1_then_process_applies / vs260_lowers_level_3_to_0_then_process_applies が失敗) — D1 に対する弁別性を確認。mutant ツリーは削除済み、成果物ツリーには未適用。

## hold
- なし。ただし注記: vs260 が process を null 化した場合、原典バイナリは再読ポインタの null チェック前に +0x28 を deref するため未定義動作 (クラッシュ) となり一致対象外。モデルでは「適用なし→extra へ fall-through」として扱った (t02b の vs260_drops_process_no_apply_falls_to_extra がこの扱いを固定)。

結論: 差異1件 (D1) を修正し検証完了。再照合は別 RA レーン担当。台帳フリップなし、PC 未接触。

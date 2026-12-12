# S2-VV-230 状態 (対象: f3blk_004e0000_o2.cpp 行 004ee3e0 / move_ref)

- 開始: 2026-12-08 16:46 JST。担当はこの1行のみ。台帳フリップなし、PC不使用、下書きツリー無編集。
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 (一致)。
- VV-189 根拠: vm-drafts/reatk-b1-e0000e/.../m01.rs::move_ref、呼出群の snapshot 化が mismatch 理由。下書き実在を確認 (m01.rs 329行、move_ref は 82–249行付近)。
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、名前空間 n4ee3e0 (57037行〜、関数本体 57286行〜)。切り出し 564 行を vv-230/scratch/canon_004ee3e0.txt に保存。
- バイナリ照合 (objdump 0x4ee3e0–0x4ee89d): 正典と全点一致を確認。Get3D slot 0x1d0 は開始時・attached 節・復元節の3回呼出。FUN_004eb8f0 は経路ごとに再呼出 (dest分岐/ world分岐/ actor節/ 最終節)。FUN_00724400 も各分岐で再呼出。FUN_00433170 は引数 true(=1) で dest/target/kOldCell へ最大3回。GetPos は world 分岐で2回別々に呼ばれ、各々 fld+fistp (現在の丸めモード=最近接偶数) → sar 12。Enable(false) は flags &= 0xfffb、Enable(true) は flags |= 0xc の inline 展開。IsActive は (flags>>2)&1、IsInterior は cellFlags&1、GetLevel は process+0x28 のフィールド読取、Ready は slot 0x288。
- 差異確定: 下記 STATUS 末尾および最終報告参照。主なもの: (1) Get3D/IsPlayer/IsActor/FUN_0040bab0/FUN_004eb8f0/FUN_00724400/FUN_00433170/GetWorld/GetPos/FUN_00764ea0/FUN_00501d20/FUN_00766d80/FUN_0076c8e0/Ready/TestFlag の snapshot 化 (呼出回数・再呼出点・短絡評価の喪失)、(2) 世界セル座標の計算が to_bits 再解釈で、正典の fistp 丸め変換と数値意味論自体が相違し、結果も破棄されていた、(3) coll_active が coll_flags と独立した入力で IsActive の inline 意味論と乖離しうる。
- 後継: vv-230/crate (vv230-successor)。move_ref の全実呼出をログ付き seam 化し、呼出ごとに seq を消費。float_to_int は round_ties_even + 範囲外/NaN→i32::MIN で fistp を再現。IsActive は coll_flags bit2 から導出。say_topic は無変更保持、load_ref は m12 の行のため含めず。
- テスト実測 (test_fixed.log): 修正形 11 passed / 0 failed。
- mutant (scratch コピーのみ、成果物には未適用): M1 Get3D 初回結果固定 → restore_uses_third_get3d FAILED (10 passed)。M2 float_to_int を to_bits 化 → world_branch_pos_and_float_to_int FAILED (10 passed)。M3 is_listed 初回結果固定 → dest_different_full_order と listed_recalled_at_final_check FAILED (9 passed)。いずれも弁別性を確認。
- target は削除済み。台帳フリップなし、PC不使用、下書き無編集。
- hold: なし (全差異を修正形で表現できた)。注記: GetWorld 内部の GetPersistentCell / cell->world 取得は GetWorld seam 内の条件付きサブイベントとして記録する形にした (親セル有無で呼出有無が変わる点まで再現)。
- 段階: [x] 正典切り出し [x] バイナリ照合 [x] 後継作成 [x] テスト [x] mutant [x] 最終報告。再照合は別 RA レーン担当。

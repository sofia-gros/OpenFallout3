# S2-VV-234 STATUS — R7' 修正 004e1370 (VV-209 最終形に対する修正)

- 開始: 2026-12-08 16:47 JST。レーン VV-234。対象行 004e1370 (m05::attach_3d)。差異は RA-213 指摘 R7' の1件のみ。
- 事前承認: プロジェクト自身のコードの編集・ビルド・テストはオーナー 2026-11-26 事前承認済み。
- 台帳フリップなし、PC未接触、鍵素材未接触。vv-209 ツリー無編集、修正は後継コピー vv-234/crate のみ。
- バイナリ md5 自ら確認: cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe) — 一致。
- 裏付け: 正典被呼出本文 (f3blk_004e0000_o2.cpp 57511行〜) で *attached への書込みは 57537行と 57622行の2箇所とも `*attached = true` のみ。他経路 (room無し/inside=false/hasLoc/force&&*attached読取) は書かずに戻る。自ら objdump: 被呼出範囲 0x4e0e30-0x4e1370 の間接バイトストアは 0x4e0f9f と 0x4e12e6 の2箇所とも `movb $0x1`、false ストア無し、共通 false 出口 0x4e1348 はストア無し (証跡 vv-234/callee_disasm_own.txt)。RA-213 指摘は正しいと確認。
- 修正: vv-234/crate をファイル単位で書き起こし。m05.rs の差分は R7' の3箇所のみ (diff 実測): n_results を VecDeque<Option<bool>> 化、try_attach は Some(Some(v)) のときだけ書戻し (None/枯渇時は保持)。tests は n_rewrite_is_unconditional_on_every_try を廃し保持意味論テスト3件に置換、try_setting テストのキュー値を Some(true) に適応。その他 R1〜R6・補足・D1〜D3 は無変更 (diff で確認)。
- テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 target、toolchain は ~/workspace/.cargo-vm/bin + RUSTUP_TOOLCHAIN=1.99.1): 修正形 **29 passed / 0 failed** (実ログ vv-234/test-final.log、ok 行を実計数 29)。内訳: 既存 26 件維持 + 保持意味論の新規 3 件。
- mutant 弁別 (スクラッチ側コピーのみ、try_attach を VV-209 形の無条件書戻し `pop_front().flatten().unwrap_or(false)` へ差替): **26 passed / 3 failed**、失敗は新規保持テスト 3 件のみ (n_retained_across_no_write_try_in_linked_scan / n_retained_when_n_queue_exhausted / n_retained_across_no_write_try_in_map_scan、いずれも n_flag 保持の assert で失敗)。実ログ vv-234/mutant.log。成果物ツリーには mutant 未適用。
- 後始末: vv-234/target と mutant の target は削除済み。vv-209 ツリーは無編集。台帳フリップなし、PC未接触、鍵素材未接触。再照合は別 RA レーン担当。
- 段階: [x] 正典/バイナリ裏付け [x] 修正 [x] テスト実測 [x] mutant 弁別 [x] 最終報告

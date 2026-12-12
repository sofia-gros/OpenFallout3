# S2-VV-226 STATUS — 行 004f0890 (f3blk_004e0000_o2.cpp)

- 開始: 2026-12-08 16:46 JST / 完了: 2026-12-08 17:06 JST
- バイナリ md5 確認済: cca1519163124089e768cfe336c416a5 (~/workspace/openfallout3/work/p3/Fallout3.exe)
- VV-189 判定: mismatch — extra ゲッタ群の呼出が入力に snapshot 化
- 下書き所在: vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m07.rs::remap_copy (実在確認済, 244行)。下書きツリーは無編集
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp namespace f3m_004f0890 = 36950〜37156行 (207行), 本体 37125〜37155
- バイナリ裏付け: 0x004f0890〜0x004f0dd1 (ret $4)。呼出順・ガード・ループ上限 2/4 (signed jl)・pair フォールバック分岐・teleport の宛先フォーム取得 3 回と順序を実命令で確認。正典とバイナリに計算上の食い違いなし
- 差異: D1〜D8 は全て getter snapshot 化 (本文の最終報告に列挙)。他の要素 (ガード、ループ回数、pair の FoundNoCast 無呼出、Remap の空短絡、setter 順、f32 Vec 減算/加算、位置 setter→回転 setter の順) は一致
- 修正: 後継コピー vv-226/crate の m07.rs (301行) で RemapInput を構造入力 (map_present/copy) のみに縮小し、ExtraSeams / TeleportSeams (Rc) を新設。全ゲッタを正典位置で呼ぶ
- テスト実測 (test-fixed.log): 修正形 14 passed / 0 failed
- mutant (スクラッチ側のみ): a=flag 先読み 11 passed/3 failed, b=宛先フォーム取得 1 回化 12 passed/2 failed, c=changed_flag 無条件化 13 passed/1 failed — いずれも弁別成功
- target 削除済。台帳フリップなし。PC 未接触。hold なし (全差異を修正済み)。再照合は RA レーン担当

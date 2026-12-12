# S2-RA-216 STATUS (f3blk_004e0000_o2.cpp mismatch Q3, VV-192 fixed 53 rows independent re-audit)

- 開始: 2026-12-08 16:43 JST / 完了: 2026-12-08 (判定・テスト再実行・mutant 弁別すべて完了)
- 対象: idx146..218 の73行中 VV-192「修正済み」53行 (e0000b 21 / e0000 3 / e0000a 21 / e0000c 8)。hold 20行は対象外。
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe)
- 最終形: ~/workspace/openfallout3/vv-192/crate。正典は f3_decomp の各行セグメントを自分で抽出 (ra-216/canon/)、波括弧で if スコープ確認。バイナリ逆アセンブルで係争点を確認 (004ed2c0 IsLocked 仮想呼出 slot 0x160 / 004ec070 unsigned jae / 004ef030 call 0x47e090 先行 / 004ef3e0 call 0x826590・children 仮想呼出 / 004ef8f0 mov %al 格納 / 004f1750 cell null 時 v00 未呼出)。
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。

## 判定: PASS 47 / MISMATCH 6 (詳細: ra-216/verdicts.md)
- PASS 47: 004ebde0 004ebe50 004ebec0 004ebf30 004ebfc0 004ec040 004ec070 004ec0f0 004ec5a0 004ec600 004ec660 004ec6c0 004ec7c0 004ec9d0 004eca60 004ecab0 004ecb80 004ed080 004ed0d0 004ed160 004ed210 004ed250 004ed320 004ed390 004ed620 004ed6e0 004ed7a0 004edba0 004edbf0 004edd10 004eddb0 004eddf0 004ede70 004edf90 004eea80 004eeae0 004eeb90 004eebd0 004eec50 004eecd0 004eef90 004ef0a0 004ef150 004ef1f0 004ef350 004ef950 004f1810
- MISMATCH 6:
  - 004ed2c0 link_child: IsLocked() 仮想呼出が child_locked bool 入力に snapshot のまま (FUN_004eb8f0 のみ seam 化)
  - 004ef030 count_caps: FUN_0047e090(this) の seam が無く、caps 取得より前の呼出位置と changes の同一性が欠落
  - 004ef3e0 set_controller_values: FUN_00826590(5) と children() 呼出が extra_chain / n_children 入力に snapshot のまま
  - 004ef470 action_for: case 0x2b で IsActor() の再評価が欠落 (0x16/0x2a では正しく2回目あり)
  - 004ef8f0 compute_result: FUN_004ec800 の戻りは bool (al 格納) なのに call_compute -> i32 / 戻り Option<i32>
  - 004f1750 ref_check: case 8/9 で get_sub_obj() が無条件評価 (正典は cell null 時 v00 を呼ばない)

## テスト再実行 (自分で実行、flock + JOBS=2 + 専用 target、削除済)
- reatk-b1-e0000 = 1,044 passed / 0 failed ✓ (VV-192 主張と一致)
- reatk-b1-e0000a = 1,027 / 0 ✓
- reatk-b1-e0000b = 1,104 / 0 ✓
- reatk-b1-e0000c = 1,148 / 0 ✓
- ログ: ra-216/test-reatk-b1-e0000{,a,b,c}.log (複数 test binary の合算)
- 自作 mutant (scratch コピーのみ適用、検証後に scratch 削除): A=advance_counter 符号付きクランプ復元 → counter_advance_trace FAILED (弁別 ✓)。B=push_and_forward 対象取得 3回→2回 (inner 再利用) → ebde0_push FAILED (弁別 ✓)。ログ: ra-216/test-mutant-{a,b}.log

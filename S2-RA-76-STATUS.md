# S2-RA-76 STATUS — re-audit lane RA-76

- Scope: independently re-audit VV-68 commit fbecfcb restoring double-precision form of row 007d02e0 (canon src/f3staging/f3blk_007c0000_o2.cpp; port crates/fo3_combat/src/wv_b13/ae.rs queue_state_advance). Tree: ~/workspace/openfallout3/vv-68/clone @ fbecfcb.
- Started: 2026-12-07 20:09 JST. No ledger flip, no push. No PC work.
- Progress: COMPLETE 2026-12-07 ~20:14 JST. **Verdict: PASS (flip-ready).** No ledger flip, no push.
- Own tests: `flock -w 1800 ~/workspace/.cargo-build.lock cargo test -p fo3_combat wv_b13` (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/ra-76/target, deleted after) → **149 passed / 0 failed**, read from ~/workspace/openfallout3/ra-76/test.log. Confirms VV-68's claim (149/0 in vv-68/test.log).

## Checks done first-hand
- Canon FUN_007d02e0 read in full from f3_decomp/src/f3staging/f3blk_007c0000_o2.cpp (function body ending ~line 47294 area): whole trace compared vs port queue_state_advance — all elements match (cur/manager/global!=0 early return; form cond_a||cond_b||cond_c else global=2; spin while global>queue m38 && advance helper when global==2 && m_18==0; field1c/global==0→1; field1c==0 && field20==field1c branch; field1c==0 || (field20 && (queue null || queue m38==2)) →2; first dist comparison float; !field20 return; second comparison double).
- Canon second comparison: `double r = it->mc->V1dc(&bound2)->m4; const int& n = *DAT_00f5fdc8.FUN_004241e0(); if (d.FUN_00432bd0() < r + n)` — double. Port restored: `bound2: f64`, `(len2d as f64) < bound2 + global_int as f64` ✓.
- Canon first comparison: `float dist = sqrtf(...); if (dist < ...->m4 + DAT_00f5fdcc)` — float. Port untouched: `if dist1 < bound1 + global_const` all f32 ✓.
- Binary spot-check (own objdump of playercam-work/Fallout3.exe, md5 cca1519163124089e768cfe336c416a5 — matches INV-10/RA-75 record): 0x7d052a `fstpl 0xc(%esp)` (64-bit store), 0x7d053e `fildl (%esi)`, 0x7d0540 `faddl 0xc(%esp)`, 0x7d0544 `fcompp` — DOUBLE confirmed. First comparison at 0x7d049c `flds`, 0x7d049f `fiaddl`, 0x7d04a9 `fcompp` — float, no double store. Matches ra-74/dis-7d02e0.txt lines 194-207 / 156-159.
- Restoration claim: `git show fbecfcb` = 1 file (crates/fo3_combat/src/wv_b13/ae.rs), 2 insertions / 2 deletions, exactly the 2 lines (bound2 f32→f64 param; comparison line). `git diff 1a5a0c4 -- crates/fo3_combat/src/wv_b13/ae.rs` in vv-68/clone = EMPTY (0 lines) — ae.rs byte-identical to pre-VV-66 form. 007d6300 / 007de400 untouched: fbecfcb file list contains only ae.rs (007de400 lives in am.rs, changed only by parent 9a6c093 VV-67; 007d6300 not in ae.rs).
- VV-68 test log read: vv-68/test.log tail shows "149 passed; 0 failed" for wv_b13 scope. Verifying with own run.

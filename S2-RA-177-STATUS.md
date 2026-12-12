# S2-RA-177 STATUS (f3blk_00420000_o2.cpp independent re-audit, back half)

- Started 2026-12-08 12:53 JST. Judge only; no code edits, no ledger flips, no PC access.
- Binary: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 — self-verified, matches task value.
- Canon: f3_decomp/src/f3staging/f3blk_00420000_o2.cpp (46,800 lines).
- Scope: VV-163 classification=match rows sorted by VA, items 149-295 (147 rows). Items 1-148 are RA-176.
- Target VAs (149-295): 0042e0a0, 0042e150, 0042e3f0, 0042e4f0, 0042e700, 0042e810, 0042f3c0, 0042f5f0, 0042f6c0, 0042f9f0, 0042fa20, 0042fa50, 0042fa80, 00430090, 00430290, 004302c0, 004307f0, 00430bc0, 00430cd0, 00430f70, 00430ff0, 00431160, 004315a0, 004315d0, 00431ba0, 00432460, 00432b00, 00432b20, 00432b40, 00432c90, 00432cb0, 00432ce0, 00432d10, 00432e10, 00432e30, 00432e50, 00432ea0, 00432f50, 00432f70, 00432fe0, 00433030, 00433050, 004330f0, 004331b0, 004333c0, 004333f0, 00433420, 00433510, 00433540, 00433570, 00433630, 004336a0, 00433790, 00433800, 00433870, 004338d0, 004338f0, 00433910, 00433950, 00433a30, 00433df0, 00433ea0, 00433f70, 00433ff0, 00434080, 004340c0, 004340e0, 00434100, 00434190, 00434350, 004343e0, 00434400, 00434470, 004344f0, 00434590, 004345e0, 00434630, 004346d0, 00434810, 00434880, 00434c20, 00434d40, 00434ff0, 00435140, 00435200, 004353f0, 00435750, 00435780, 00435d00, 00435d30, 00435e70, 00435ea0, 00435fb0, 00436200, 004362b0, 00436420, 00436500, 004365b0, 004368e0, 00436980, 00436aa0, 00436ff0, 004370a0, 00437420, 004375f0, 00437990, 00437b20, 00437b60, 00437c70, 00438420, 004384b0, 004391f0, 00439300, 00439940, 0043b770, 0043b7a0, 0043b7f0, 0043bae0, 0043bb00, 0043bb60, 0043bc60, 0043bcc0, 0043bd10, 0043be40, 0043bf10, 0043c020, 0043c1c0, 0043c1d0, 0043c230, 0043c350, 0043c390, 0043c3c0, 0043c510, 0043c570, 0043c590, 0043c690, 0043cb10, 0043cc40, 0043cc80, 0043ccd0, 0043cd30, 0043cd60, 0043cda0, 0043e450, 0043e980, 0043ea90, 0043eda0
- Method: per-row full read of canon body vs draft body; computation-trace equality (condition order, iteration count/order, call count/order/args, side effects, constants, op type/sign/rounding/store points/intermediate precision). Constants re-decoded from .rdata (file offset + LE). Float precision cross-checked against binary fstp width/position; binary wins on conflict.
- Progress: 147 / 147 judged — COMPLETE. Final: 144 PASS / 3 MISMATCH / 0 HOLD.

## Final summary (2026-12-08, RA-177 complete)

- Judged: 147 / 147 target rows (VV-163 match items 149-295, VA 0042e0a0..0043eda0). Closure: 144 PASS + 3 MISMATCH + 0 HOLD = 147.
- Verdicts: ~/workspace/openfallout3/ra-177/verdicts.tsv (one row per VA, verdict + basis).

### MISMATCH rows (3)
1. 0042fa80 — unconditional call gained a guard: canon calls asset.FUN_00424a00(related->asset) whenever related != null && !asset.value, even when related->asset is null; the draft emits the assign event only when related_asset is Some, dropping the call in the null case.
2. 004346d0 — global re-read snapshot-ized: canon re-reads global DAT_01071564 after the cell scan to decide the second sentinel call; the draft reuses the entry-time sentinel input value.
3. 004353f0 — dropped IncRef: canon spTexture = FUN_0082f530(...) is a NiPointer assignment that IncRefs the new texture; the draft load_texture assign helper only DecRefs the old value (its own doc states DecRef-only), dropping the IncRef.

### MISMATCH type tally
- Guard added to an unconditional call (call dropped in a reachable case): 1 (0042fa80)
- Global re-read replaced by entry-time snapshot: 1 (004346d0)
- Reference-count operation dropped (IncRef): 1 (004353f0)
- Total: 3 (2.0% of the 147 re-audited match claims)

### Special verification: 0043cda0 (canon >700 lines, VV-163 "KNOWN case set mechanically verified")
- Independently re-verified mechanically against the canon text: the canon switch has 87 cases; every case N constructs FormTypeNNN (identity mapping, all 87 checked); the only case with constructor arguments is 89 with (-1, 0).
- Draft KNOWN table: 87 entries, sequence identical to canon including order, no duplicates, no extras, no omissions. Context tag 0x30 and the default branch (type < 0x67 -> name table, else fallback name, log and return none) also match. Verdict: PASS.
- Note: VV-163's basis text says "all 89 cases" — the count figure is wrong (actual: 87), but the case set it enumerated is exactly the canon set, so the match classification itself holds.

### Independent binary checks performed
- Fallout3.exe md5 self-verified: cca1519163124089e768cfe336c416a5.
- 00432ce0/00434400 constant: .rdata file offset 0x9b72e8 LE-decodes to double 6.999040126800537, identical to the draft literal; disassembly of 0x432ce0 confirms fldl/fmul/fstps per component (f64 multiply -> f32 store), matching the draft.
- 004362b0 tag bytes 0x424c4f4b ('BLOK' LE) confirmed; 00436200 log format string byte-equivalent to canon.
- No tests were run (judgment rests on canon text + binary evidence only). No code edited, no ledger flips, no PC access.

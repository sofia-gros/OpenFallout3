# S2-BATCH-40 — S003-NEXT9 PC build/test batch (STEP 2)

- Lane: S2-BATCH-40-S003-NEXT9 (PC build/test, windowless, overnight safety mode)
- Date: 2026-12-05 (JST)
- Worktree: A:\Project\openfo3-s2-w01 @ eefeb12f000f752e002bcdcb2940ed846ec17f53 (branch port/s2-w01, clean — STATUS_LINES=0, verified in run)
- Crate: fo3_esm. cargo = C:\Users\metal\.cargo\bin\cargo.exe, CARGO_TARGET_DIR=A:\tmp\s2t-w01 (A: only), CARGO_BUILD_JOBS=5.
- Script staged at A:\Project\openfo3-re\staging\batch40.ps1 (ASCII-only; scp options inline and quoted). Local copies: step2-scratch-batch40/batch40.ps1, step2-scratch-batch40/batch40-run.log.
- No pushes, no GitHub writes. No flagged-output incident occurred.

## Records on file
- S2-RA-S003-NEXT9-STATUS.md = 22 PASS / 0 MISMATCH / 0 UNPROVEN (all named seams NON-BLOCKING with reasons).
- S2-CK-S003-NEXT9-STATUS.md = CHECK-PASS.

## UNPROVEN-MARKER GATE
Extended-list grep (unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named) over S2-W3-S003-NEXT9-STATUS.md and S2-RA-S003-NEXT9-STATUS.md. Hits and dispositions:
- W3 line 59 "modelled as host traits / supplied values following the NEXT..NEXT8 conventions" — general seam description for collaborators; RA judged every such seam NON-BLOCKING with binary grounding. Does not block.
- W3 lines 78/83/85 and table rows for 00459850 / 004599d0 / 004599f0: "vtable … (not modelled)" — negations: the vtable install is the standing not-modelled convention and the rows' elements (dwords zeroed, byte set) are binary-verified; RA per-row verdict PASS. Does not block.
- W3 line 120 heading "Seams / modelled points (for the verification lane)" + items 1–9 — the seam list itself; each item is a host-trait/supplied-value seam whose row elements are binary-verified in the same record and explicitly judged NON-BLOCKING by RA (items: chunk-file view, called-not-implemented 00458510/00458210/00459100, 004588a0 virtual-slot clear, 00458d80 resolver-as-supplied-lookup, 00458950 shared-empty-string + host increment, allocator frees as drops, produce/race carried values, texture-swap empty-vec state = NEXT8 note-(b) class, positional field descriptions). Does not block.
- RA line 24: 004588a0's virtual-slot clear "Modelled as the trait method clear_through_virtual_slot, declared and called, not implemented — the NEXT8 00457a00 precedent. NON-BLOCKING." Explicitly judged NON-BLOCKING. Does not block.
- RA line 26: "Secondary modelled points (recorded, not blocking)" — resolver-then-cast order of 00458d80 carried as supplied lookup (binary-confirmed order), texture-swap head-node state = NEXT8 note-(b) class, allocator frees as drops with matching end states. Explicitly not blocking. Does not block.
- RA table rows for 00459850 / 004599d0 / 004599f0: "(not modelled, standing convention)" / "(not modelled)" with verdict PASS — same vtable negation as above. Does not block.
- No hit attaches an unproven element to any of the 22 rows. Gate PASSED.

## Telemetry (overnight safety)
- before: mem_used_pct=27.5, gpu=37.84 C, 0 %, 1061 MiB, diskA=101.74 GB free, diskC=32.41 GB free (both >= 30 GB floor)
- mid: mem_used_pct=27.6, gpu=37.87 C, 7 %, 1061 MiB, diskA=101.74, diskC=32.41
- end: mem_used_pct=27.7, gpu=36.90 C, 0 %, 1061 MiB, diskA=101.74, diskC=32.40
- No anomaly (no WHEA/driver reset/temp/load excursion).

## Build / test (PC)
- cargo check -p fo3_esm: CHECK_EXIT=0 (2 pre-existing warnings in unrelated files + manifest warning, same as CK record).
- cargo test -p fo3_esm: TEST_EXIT=0 — suites: 73 + 9 + 1 + 6 + 8 + 5 + 6 + 2 + 0 doc = 110 passed / 0 failed.
- FULL PASS.

## Flip
- Exactly 22 rows flipped to 合格 in audit/chunks/ledger-S003.tsv: 00458300, 004584b0, 00458640, 00458740, 00458800, 004588a0, 00458950, 00458980, 00458ae0, 00458d80, 00458e40, 00459340, 00459450, 00459630, 00459640, 00459850, 00459870, 00459890, 004598c0, 004599d0, 004599e0, 004599f0. Each row's prior verdict verified as 関数がない未実装 before flipping.
- Ledger 合格 count: 218 -> 240 (exactly +22, verified after flip — Improvement #9).
- STEP2-STATUS.md totals chain updated with only this delta: "BATCH-40 S003-NEXT9 +22 → 1,135" (live chain head at flip time was BATCH-39 → 1,113). No other totals text touched.

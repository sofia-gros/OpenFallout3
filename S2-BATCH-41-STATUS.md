# S2-BATCH-41 — S003-NEXT10 PC build/test batch (STEP 2)

- Lane: S2-BATCH-41-S003-NEXT10 (PC build/test, windowless, overnight safety mode)
- Date: 2026-12-05 (JST)
- Worktree: A:\Project\openfo3-s2-w01 @ 5ef4ce356ea216b6829d10d3836e41d028c93b01 (branch port/s2-w01, clean — STATUS_LINES=0, verified in run)
- Crate: fo3_esm. cargo = C:\Users\metal\.cargo\bin\cargo.exe, CARGO_TARGET_DIR=A:\tmp\s2t-w01 (A: only), CARGO_BUILD_JOBS=5.
- Script staged at A:\Project\openfo3-re\staging\batch41.ps1 (ASCII-only; scp options inline and quoted). Local copies: step2-scratch-batch41/batch41.ps1, step2-scratch-batch41/batch41-run.log.
- No pushes, no GitHub writes. No flagged-output incident occurred.

## Records on file
- S2-RA-S003-NEXT10-STATUS.md = 25 PASS / 0 MISMATCH / 0 UNPROVEN (all named seams NON-BLOCKING with reasons).
- S2-CK-S003-NEXT10-STATUS.md = CHECK-PASS.

## UNPROVEN-MARKER GATE
Extended-list grep (unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named) over S2-W3-S003-NEXT10-STATUS.md and S2-RA-S003-NEXT10-STATUS.md. Hits and dispositions:
- W3 line 24: excluded row 0045a4d0 described as having "an unproven stream collaborator" — that row is EXCLUDED from this slice and was NOT flipped. Does not block.
- W3 line 47: excluded row 0045ba50 "falls back to an unproven path-lookup collaborator" — EXCLUDED, NOT flipped. Does not block.
- W3 line 70: grounds text — collaborators "are modelled as host traits / supplied values following the NEXT..NEXT9 conventions" — general seam description; RA judged every such seam NON-BLOCKING with binary grounding. Does not block.
- W3 line 137 heading "Seams / modelled points (for the verification lane)" + items incl. line 142 (0045bbf0's set effect "modelled by FullName::set_from_characters") and line 144 ("bounded copy ... overflow failure state ... is not modelled") — the seam list itself; RA seams 4 and 6 judge exactly these NON-BLOCKING with reasons (binary-verified in-bound behaviour; reaching paths bounded by the same 0x104 buffers in canon). Does not block.
- RA line 23: 0045a8d0's virtual set-text slot "Modelled as the trait method set_text_through_virtual_slot, declared and called, not implemented — the NEXT8/NEXT9 virtual-slot precedent. NON-BLOCKING." Explicitly judged NON-BLOCKING. Does not block.
- RA line 25: 0045bbf0's return carried as host-maintained stored text value, set effect "modelled by FullName::set_from_characters, as in full_name.rs. NON-BLOCKING." Explicitly judged NON-BLOCKING. Does not block.
- RA line 27: "Bounded copy's overflow failure state not modelled ... NON-BLOCKING" with the binary-grounded reason stated in full. Does not block.
- RA line 30: "Secondary modelled points (recorded, not blocking)" — 0045bea0's second argument and 0045bd30's fastcall second argument are never read in the binary and are not carried in the port signatures (a modelling identity, not an element difference); 00459b40/00459b70's key compared as a dword in the binary and carried as u32. Explicitly not blocking. Does not block.
- RA line 69: "**Result: 25 PASS / 0 MISMATCH / 0 UNPROVEN.**" — the only "unproven" hit in the RA record is this 0-UNPROVEN summary.
- No hit attaches an unproven element to any of the 25 flipped rows. Gate PASSED.

## Telemetry (overnight safety)
- before: mem_used_pct=27.6, gpu=37.32 C, 0 %, 1061 MiB, diskA=101.72 GB free, diskC=32.4 GB free (both >= 30 GB floor)
- mid: mem_used_pct=27.7, gpu=37.32 C, 0 %, 1061 MiB, diskA=101.72, diskC=32.4
- end: mem_used_pct=27.7, gpu=37.32 C, 0 %, 1061 MiB, diskA=101.71, diskC=32.4
- No anomaly (no WHEA/driver reset/temp/load excursion).

## Build / test (PC)
- cargo check -p fo3_esm: CHECK_EXIT=0 (2 pre-existing warnings in unrelated files + manifest warning, same as CK record).
- cargo test -p fo3_esm: TEST_EXIT=0 — suites: 73 + 9 + 1 + 6 + 8 + 5 + 6 + 2 + 0 doc = 110 passed / 0 failed.
- FULL PASS.

## Flip
- Exactly 25 rows flipped to 合格 in audit/chunks/ledger-S003.tsv: 00459a10, 00459b40, 00459b70, 00459dc0, 0045a6a0, 0045a6b0, 0045a6d0, 0045a700, 0045a860, 0045a8d0, 0045a910, 0045aa80, 0045b8e0, 0045b950, 0045bbb0, 0045bd50, 0045b840, 0045b850, 0045b890, 0045bbf0, 0045bd30, 0045be80, 0045bea0, 0045bed0, 0045bef0. Each row's prior verdict verified as 関数がない未実装 before flipping.
- Ledger 合格 count: 240 -> 265 (exactly +25, verified after flip — Improvement #9).
- STEP2-STATUS.md totals chain updated with only this delta: "BATCH-41 S003-NEXT10 +25 → 1,160" (live chain head at flip time was BATCH-40 → 1,135). No other totals text touched.

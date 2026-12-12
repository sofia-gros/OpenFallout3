# S2-VV-72 STATUS — verification lane VV-72 (WAVE-C-03 thick wave)

- File: `src/f3staging/f3blk_00540000_o2.cpp` (canon: f3_decomp, 51,339 lines)
- Started: 2026-12-07 21:13 JST. No ledger flip / push / PC work / port-code edits by this lane.

## Ledger count reconciliation (measured by me, 2026-12-07)
- Coordinator brief said 628 rows (pass 44 / modern 72 / divergent 4 / missing 508; target 512).
- That 628 is a **grep-mention count** across G012/H008/H009/S009: any row whose text
  mentions the file name. Verified: grep-mention verdict counts = exactly 44/72/4/508.
- Rows whose `canon_file` column IS this file: **602, all in S009** — pass 43,
  modernisation 50, divergent 3, missing 506. **True target = 509 rows**
  (506 missing + 3 divergent). This agrees with file_landscape.json (target 509, pass1 43).
- The 26 extra grep-mention rows are NOT this file's rows: 22 H008/H009 ghidra-only
  Unwind rows (modernisation; canon_file=ghidra-only, this file named only as callee
  location), and 4 G012 rows whose canon_file is f3blk_00520000_o2_2.cpp /
  f3blk_00540000_o2_2.cpp / f3blk_00540000_o2_3.cpp / f3blk_005a0000_o2_3.cpp.
  Of those 4: 1 pass, 1 divergent (00525d00), 2 missing (005441b0, 005a2490).
  → Ledger-repair referral: coordinator/landscape counts for this file should use
  canon_file equality (602 total / 509 target), not text mentions (628 / 512).

## Stage 1 (inventory) — measured
- Drafted claims found in drafted.tsv files (union, by VA): **507**
  - step2-scratch-wv-b07/drafted.tsv: 427 (clone vm-drafts/wv-b07 @544c487,
    fo3_gamebryo_core::wv_b07 m01–m52)
  - step2-scratch-cparent/drafted.tsv: 42 (crate/src/f54_a.rs, f54_b.rs)
  - step2-scratch-reatk-b1-540000/drafted.tsv: 22 (src/g1a–g1k)
  - step2-scratch-adep2/drafted.tsv: 15 (scratch_crate chunk_loaders/predicate_users)
  - step2-scratch-wv-a/drafted.tsv: 29 claims, but 27 duplicate wv-b07 rows and
    1 duplicates cparent; only 2 are wv-a-only (00545f50, 0054bd10)
  - step2-scratch-wv-d/drafted.tsv: 4, all duplicate wv-b07 rows
- Plus 0054a930: no drafted.tsv entry anywhere, but a real pure draft exists in
  step2-scratch-reatk-a2/scratch_crate/src/explicit_callees.rs (MAPPING.md §0054a930).
- Code-existence mechcheck (VA string actually present in the claimed Rust code):
  wv-b07 427/427, cparent 42/42, adep2 15/15, reatk-b1 22/22, reatk-a2 1/1.
  No `todo!`/`unimplemented!` in any claimed segment.
- Landscape said drafted 506 / partial 2 / unprocessed 1 (=509). My measured union
  is 507 drafted.tsv claims + 1 unlisted code draft (0054a930) = 508 rows with some
  draft, 1 row with none. Discrepancy vs landscape recorded for ledger repair;
  per-row stage-1 classes are in vv-72/classification.tsv.
- Row with NO draft found anywhere (searched all step2-scratch-*/drafted.tsv,
  named_holds, and `rg 005438a0` over all vm-drafts/*/crates Rust sources — no hits;
  only a disassembly scratch and a sync-prep manifest mention exist):
  **005438a0** → stage-1 = not-found.

## Stage 2 (trace comparison) — final
Per-row verdicts in `vv-72/classification.tsv` (509 rows, census-checked:
row set == target VA set exactly). Element-level notes / fix specs per row are
in the classification file and in `vv-72/work/judgments.tsv`.
Matches are NOT passes — a later independent RA lane re-judges them.

- **match: 491**
- **MISMATCH: 10** (fix spec written per row in classification.tsv)
  - 005552e0 (adep2): lookup-arg matrix transposed — canon pred==0 → {unk709==0: 0x0E, ≠0: 0x0F}, pred≠0 → {0x10, 0x11}; port swaps 0x0F/0x10. Fix: pred==0 branch `lookup(flag?0x0F:0x0E)`, pred≠0 branch `lookup(flag?0x11:0x10)`.
  - 00547130, 005471f0 (cparent): canon kind/category is `unsigned char`, so +1 is int promotion (255→256, matches no u8 arg); port uses `wrapping_add` on u8 (255→0) and can falsely match arg 0. Fix: compare `(x as u32)+1` vs arg as u32. (Sibling 005471b0 does promotion correctly.)
  - 005414b0 (cparent; also Stage-1 partial): canon is ONE function swapping v04, then 8 u16 fields, then v18/v1c/v20; port's `swap_record_14b0` swaps only the 4 dwords and discards its words argument (`let _ = words;`). Fix: one function, all swaps in canon order.
  - 0055c7d0 (cparent): canon returns 0 only at the sentinel (no next AND no item) or null advance — a null-item node WITH a successor is skipped; port `find_by_ptr` returns None at the first None entry. Fix: skip None entries and continue.
  - 00554dc0 (reatk g1a): canon calls `FUN_00450fa0(Data.unk14,0)` ONLY when v30() is true (class present + v30 false → NO call); port emits "ai:0,0" in that case. Fix: emit nothing when class_present && !ai_flag.
  - 0055dbc0 (reatk g1b): (1) script chunks SCDA/SLSD/SCVR/SCRO/SCHR/SCRV — canon `continue`s (skips NextChunk) only when an item exists, otherwise falls through to NextChunk which can break the loop; port sets `consumed=true` unconditionally. Fix: `consumed = item`. (2) canon itemIndex is `unsigned char` (wraps 255→0); port counter is u32. Fix: u8 wrapping counter.
  - 00550950 (reatk g1f): port shares the NPC `select_template` and emits "fallback:race-class" + "setflag:1024" for the creature fallback, but canon creature fallback is a default creature whose only preset is combatStyle = FUN_004aaeb0() — no race/class, no flag 0x400.
  - 0054b030 (wv-b07 m30): size arithmetic matches, but the canon debug log call (FUN_00c24b70, line 0x226, gated by debug flag + current record) is dropped entirely; port discards debug/has_record inputs. Fix: emit debug log event when debug && has_record.
  - 0055cc00 (wv-b07 m29): size arithmetic matches, but canon debug log (FUN_00c24b70 reporting size − base, line 0xF2A) not modelled; port takes no debug/record inputs. Fix: add inputs + log event.
- **HOLD: 7**
  - 0054ecd0, 0055bc40: nested CNTO/COED inner-tag consumption order still owed (drafting lane's own FIN disclosure, step2-scratch-reatk-b1-540000/PLACEMENT.md ~line 63). All other dispatch cases verified matching; 0055bc40 additionally: SNAM bounds event omits the endian swap canon applies.
  - 00558640: bone-copy inner loop + skin rebind details per child still owed (same FIN disclosure).
  - 0054c5c0: Sound:/Enum: entry construction, group-scan slot table, morph-prefix seam string still owed (same FIN disclosure).
  - 0054f830, 00556810: dialogue-menu construction tail inside the sit/sleep gate still owed (same FIN disclosure).
  - 00545f50: Stage-1 partial (family-generic producer only, wv-a held_dtors.rs DTOR-SCALARDEL-A family); no VA-specific code, so no per-row trace judgment possible.
- **not judged: 1** — 005438a0 (Stage-1 not-found, no draft exists).

Stage-1 final counts: complete 500 / partial 8 (005414b0, 00545f50, and the 6
FIN-disclosure rows above) / not-found 1 (005438a0). Kept separate from the
Stage-2 counts above, per brief.

## Tests
- Not run. All Stage-2 verdicts are source-level trace comparisons against the
  canon bodies; the draft crates' own unit tests would only exercise the
  drafts' internal expectations, not canon agreement, so no cargo run was
  needed for these judgments. No test numbers are claimed.

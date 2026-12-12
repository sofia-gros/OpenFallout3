# S2-VV-13F2 STATUS — src/f3staging/f3blk_00440000_o2.cpp (verification finisher lane)

Started: 2026-12-07 16:13 JST. Succeeds VV-13F (evidence chain resolved: NO draft
code exists for any of the 65 rows; class (a) impossible for all 65).
Proceeding under owner pre-authorization 2026-12-07 14:57 JST + standing rule
2026-11-26 (a flag on the project's own output does not park the pipeline).

Queue: ledger-S003.tsv, 65 rows verdict=関数がない未実装, canon file
src/f3staging/f3blk_00440000_o2.cpp (52,214 lines).
Clone: ~/workspace/openfallout3/vm-drafts/vv-13f @ b8e073f (local clone of
vm-drafts/wv-m46, origin re-pointed, identity set) — verified clean 16:1x JST.

## JOB 1 — Full per-row disposition table (65 rows)

Disposition codes: (b) = implementable NOW by this lane (exclusion reason is
only size / missing substrate / dependency on another row — verification phase
implements a file's holds together with their prerequisite substrate);
(c) = named hold with concrete blocker.
Exclusion reasons quoted verbatim from S2-NEXT32-SCOUT-STATUS.md table (a).

### (c) Owner-decided UB — never implement
| VA | Reason |
|---|---|
| 00449210 | "EXC — **owner-decided UB (c), never touch** (NEXT13: standing, owner arbitration; MEMORY/RULES: TESFile open_file infinite-recursion UB excluded from match scope)" — undefined behaviour, out of target per RULES.md. |

### (c) Diagnostics sink-body family — blocked on pending owner-level sink decision (do NOT implement, do NOT decide)
| VA | Reason |
|---|---|
| 00441720 | "SURV — §5: diagnostics reporting BODY (sink class), excluded NEXT13 + NEXT31" — scout §5: reporting is the body's purpose (7 sink call sites); blocked by the same pending sink decision. |
| 00457e80 | "EXC — **diagnostics-sink BODY** (NEXT8) — pending sink decision" |
| 00458000 | "EXC — dependent of sink body 00457e80 (NEXT8)" |
| 004580b0 | "EXC — dependent of sink body 00457e80 (NEXT8)" |
| 00458ea0 | "EXC — **diagnostics-sink BODY** (NEXT8/NEXT9 lists)" |
| 00459180 | "EXC — **diagnostics-sink BODY**" |
| 00459780 | "EXC — **diagnostics-sink BODY**" |
| 00459900 | "EXC — **diagnostics-sink BODY**" |
| 0045a740 | "EXC — **diagnostics-sink BODY**" |

### (b) Implementable now — exclusion is only size / missing substrate / dependency
| VA | Verbatim exclusion reason | Substrate / dependency to build with it |
|---|---|---|
| 00448b50 | "EXC — TESFile stream body; NEXT13: stream seek/read collaborator chain, deferred; NEXT23: stream body with OS error formatting — seam only" | TESFile stream model (seek/read + OS error formatting) |
| 00448da0 | "EXC — NEXT13: depends on 00448b50; NEXT22/23: thin but only collaborator is stopped 00448b50" | depends on 00448b50 (implemented in this lane) |
| 00448f60 | "EXC — TESFile stream body (NEXT13: stream chain; standing in NEXT23–30 briefs)" | TESFile stream model |
| 004490f0 | "EXC — TESFile stream body (NEXT13: form lookup chain; standing in NEXT23–30 briefs)" | TESFile stream model + form lookup |
| 0044a2d0 | "EXC — NEXT30 not-picked: bare singleton-address getter, no computation trace beyond returning a global; left for a globals-themed slice" | global singleton cell |
| 0044f4b0 | "EXC — NEXT30 not-picked: bare singleton-address getter (same class as 0044a2d0); NEXT31 uses it only as caller-bound seam pair in 0044fd40, row itself not implemented" | global singleton cell |
| 00453590 | "EXC — global scratch owner/text family 00453590–00453960 (NEXT20: needs an owner/text model, not a collaborator seam; standing in NEXT23–30 briefs)" | global scratch owner/text model |
| 00453630 | "EXC — global scratch family (as above)" | global scratch owner/text model |
| 00453760 | "EXC — global scratch family" | global scratch owner/text model |
| 004537a0 | "EXC — global scratch family" | global scratch owner/text model |
| 004537b0 | "EXC — global scratch family" | global scratch owner/text model |
| 00453800 | "EXC — global scratch family" | global scratch owner/text model |
| 00453960 | "EXC — global scratch family" | global scratch owner/text model |
| 0045aa10 | "EXC — spell-list family 0045aa10–0045b6e0 (standing NEXT18–30)" | spell-list model |
| 0045aab0 | "EXC — spell-list family / 0045aab0–0045b4b0 cluster" | spell-list model |
| 0045ab80 | "EXC — spell-list family / cluster" | spell-list model |
| 0045ad10 | "EXC — spell-list family / cluster" | spell-list model |
| 0045add0 | "EXC — spell-list family / cluster" | spell-list model |
| 0045ae40 | "EXC — spell-list family / cluster" | spell-list model |
| 0045ae90 | "EXC — spell-list family / cluster" | spell-list model |
| 0045af20 | "EXC — spell-list family / cluster" | spell-list model |
| 0045afe0 | "EXC — spell-list family / cluster" | spell-list model |
| 0045b310 | "EXC — spell-list family / cluster" | spell-list model |
| 0045b430 | "EXC — spell-list family / cluster" | spell-list model |
| 0045b4b0 | "EXC — spell-list family / cluster" | spell-list model |
| 0045b6e0 | "EXC — spell-list family (range end 0045aa10–0045b6e0)" | spell-list model |
| 0045e890 | "SURV — §6" — scout §6: "no unimplemented S003 callee"; blockers are size + unmodelled global save-stream singleton + out-of-S003 callees as seams | save-stream singleton model |
| 0045edf0 | "SURV — §6" — scout §6: "no unimplemented S003 callee"; body is calls into out-of-chunk stream object + field order/mask/index bookkeeping | stream object model |

### (c) Holds — concrete blocker beyond size/substrate/dependency (collaborator contract unproven / host chain is the body itself / element risk unresolved)
| VA | Verbatim exclusion reason | Concrete blocker |
|---|---|---|
| 00441f30 | "EXC — NEXT13: global file-list singleton + path split + file construction + movie registry chain; reaffirmed NEXT30 not-picked (path-split/string-copy machinery, not self-contained)" | Movie-registry chain + file construction collaborator contracts unproven; not self-contained. |
| 00442250 | "EXC — NEXT13: form-ID virtual calls with owner context + diagnostics sink chain; collaborator contract not proven (reaffirmed NEXT28/30)" | Collaborator contract not proven + diagnostics sink chain dependency. |
| 00442b60 | "EXC — NEXT23 STOP: large multi-call body (reaffirmed NEXT29/30)" | STOP verdict (not mere size): multi-call body whose collaborators were stopped in NEXT23; no element-clean seam closure recorded. |
| 00442ed0 | "EXC — NEXT13: destructor teardown of global singletons; NEXT29/30: binary body continues far past trace (~30 subobject destructors)" | Canon trace incomplete vs binary body (~30 subobject destructors past trace end) — element trace cannot be closed from the ledger trace alone without full binary re-derivation. |
| 004432c0 | "EXC — NEXT13: large cleanup over global registries; NEXT30: large handler body" | Global-registry cleanup over unmodelled global registries (registry set itself not modelled in the port). |
| 00444630 | "EXC — NEXT13: large form-data handler body; NEXT30 same" | Form-data handler over unmodelled form-data registry substrate; handler chain collaborators unlanded. |
| 00445190 | "EXC — NEXT13: very large file-load body (largest trace in the ledger); NEXT30 same" | File-load chain (native file load collaborators) unmodelled; largest trace in ledger (12,802 chars). |
| 00445f50 | "EXC — NEXT13: native file load chain; NEXT30: large handler body" | Native file load chain unmodelled. |
| 00446220 | "EXC — NEXT13: large data-handler body; NEXT30 same" | Data-handler chain over unmodelled registries. |
| 00447650 | "EXC — NEXT13: destructor, large teardown (zlib decompression + diagnostics report calls + reader chain, NEXT28)" | zlib decompression chain + diagnostics report calls (sink-adjacent) + reader chain; teardown over unmodelled reader substrate. |
| 00448200 | "EXC — standing "00448200 as a body" in NEXT28–NEXT30 briefs (group-writer chain; only caller-side seams of it were ever landed)" | Group-writer chain exists only as caller-side seams; writer body substrate unmodelled. |
| 004483d0 | "EXC — NEXT13: record-finalization chain on excluded writer + global registry; NEXT26 STOP: global tracker map iteration" | Depends on excluded writer 00448200 + global tracker map (unmodelled). |
| 00448970 | "EXC — NEXT13: destructor teardown; NEXT28 STOP: calls stopped 004483d0 mid-teardown" | Depends on stopped 004483d0. |
| 00449ae0 | "EXC — NEXT13: clone construction; NEXT28 STOP: cache construction with SEH frame + allocator chain" | SEH frame semantics + allocator chain — no port model for the SEH behaviour. |
| 00449c50 | "EXC — NEXT13: node allocation chain (standing in NEXT24–30 briefs: global thread chain)" | Global thread chain unmodelled. |
| 00449cb0 | "EXC — NEXT13: global recursion guard + editor-name virtual chain (standing: global one-shot flag; appears only as a call seam in landed rows)" | Editor-name virtual chain collaborator contract unproven. |
| 00449f30 | "EXC — NEXT13: form registration chain; NEXT28 STOP: RTTI cast + condition-list walk + report calls" | RTTI cast semantics + report calls (sink-adjacent) in the body. |
| 0044b980 | "EXC — NEXT30 not-picked: deep extra-list / 3D machinery; NEXT31 scope note repeats it" | Deep extra-list / 3D machinery unmodelled. |
| 0044c3e0 | "EXC — NEXT30 not-picked: large (world-ref body)" | World-ref body over unmodelled world/reference machinery (6,369-char trace). |
| 0044dc70 | "EXC — NEXT15 STOP: door/animation host chains on global managers + sequence maps; NEXT30 not-picked: large animation-sequence body" | Door/animation host chains on global managers + sequence maps unmodelled (STOP verdict). |
| 00453e00 | "EXC — NEXT28 STOP: zlib chain, sibling of excluded 00447650 (standing in NEXT24 brief: global scratch owner/text family list)" | zlib chain (same blocker family as 00447650). |
| 00455ef0 | "EXC — global factory (standing from NEXT6/NEXT8 lists onward)" | Global factory over unmodelled global singleton construction chain. |
| 00456040 | "EXC — destructor chaining 現代化層 00455920 + global allocator (standing)" | Destructor chaining into a modernization-layer row + global allocator internals (allocator = modernization layer boundary). |
| 00458c50 | "EXC — NEXT28 STOP: recursive scene-graph walk with geometry/texture machinery, not self-contained" | Scene-graph geometry/texture machinery unmodelled; not self-contained (STOP). |
| 00459c50 | "EXC — NEXT28 STOP: large stream save body with diagnostics report calls, not self-contained" | Diagnostics report calls inside the body (sink-adjacent) + not self-contained (STOP). |
| 0045ba90 | "EXC — NEXT25/26 STOP: callee is a general string routine; its exact net effect on the field (release vs clear) not determined by this row alone" | Element ambiguity unresolved: callee's net effect (release vs clear) not determinable from this row's trace — guessing forbidden by VERIFICATION.md §5.2. |
| 0045f400 | "SURV — §6" — scout §6: "The body *is* the host chain: actor/process/sequence machinery … no seam-closure pattern in the chain covers a 200-line body whose substance is the collaborators themselves." | Body's substance is the unmodelled actor/process host chain itself; no in-row computation separable from collaborators. |

Disposition totals: (c) UB 1 + (c) sink family 9 + (c) other holds 27 = 37 holds;
(b) implementable-now 28 rows. Class (a): 0 (no drafts exist — VV-13F Phase 0).
Total 65 ✓.

## JOB 2 — Implementation: 28 of 28 implementable rows implemented from canon

All in crate fo3_esm of the vv-13f clone, following the tree's w01 module
conventions (canon structs with documented offsets; collaborators as traits /
closures; diagnostics reports as argument-carrying seams — report bodies NOT
implemented, they belong to the undecided sink family). No decompiler
identifiers in code or comments. Class (b) for every row below — implemented
by this lane, NOT flip-ready (separate independent re-audit required).

| VA | Port location |
|---|---|
| 00448b50 | chunk_scan.rs `ChunkScanFile::advance_chunk` |
| 00448da0 | chunk_scan.rs `GroupSkipState::skip_group` |
| 00448f60 | chunk_scan.rs `FullFileSeek::seek_to` |
| 004490f0 | chunk_scan.rs `find_form_in_chunks` |
| 0044a2d0 | singletons.rs `random_source` |
| 0044f4b0 | singletons.rs `manager_singleton` |
| 00453590 | scratch_text.rs `write_description` |
| 00453630 | scratch_text.rs `description_differs` |
| 00453760 | scratch_text.rs `clear_scratch` |
| 004537a0 | scratch_text.rs `write_own_description` (the one-call delegation into the 00453590 row with the DESC tag) |
| 004537b0 | scratch_text.rs `load_text_from` |
| 00453800 | scratch_text.rs `fetch_description` |
| 00453960 | scratch_text.rs `get_description` |
| 0045aa10 | spell_list.rs `SpellLists::report_unflagged` |
| 0045aab0 | spell_list.rs `SpellLists::saved_size` |
| 0045ab80 | spell_list.rs `SpellLists::save` |
| 0045ad10 | spell_list.rs `SpellLists::write_lists` |
| 0045add0 | spell_list.rs `SpellListOwner::add_spell` |
| 0045ae40 | spell_list.rs `add_leveled_to` / `SpellListOwner::add_leveled` |
| 0045ae90 | spell_list.rs `SpellListOwner::add_form` |
| 0045af20 | spell_list.rs `SpellLists::differs_from` |
| 0045afe0 | spell_list.rs `SpellLists::load` |
| 0045b310 | spell_list.rs `SpellLists::load_from_stream` |
| 0045b430 | spell_list.rs `drain_list` / `DrainPair::clear_both` |
| 0045b4b0 | spell_list.rs `SpellResolveOwner::resolve_spells` |
| 0045b6e0 | spell_list.rs `SpellLists::copy_from` |
| 0045e890 | slot_save.rs `SlotSaveState::save_block` |
| 0045edf0 | slot_save.rs `SlotSaveState::save_bookmark` |

Note on 004537a0: canon body is the single call `FUN_00453590(this, 0x43534544)`;
the port's `write_own_description` is exactly that delegation into the
implemented 00453590 row. The row's trace has no other element.
Note on 0045e890: the unconditional `actor->process80` dereference after
`actor` may be null is handled by the tree's existing precedent (the landed
save-size row): the port expects the actor at that point (panic on absence),
it does not invent a guard the canon does not have.
Note on 00448f60's report string: the ledger trace renders it
"MASTERFILE:() in SetFilePointer failed with error:\n%s" while the canon
decomp body in f3blk_00440000_o2.cpp reads "MASTERFILE: SetFilePointer() in
SetOffset failed with error:\n%s" — the report is a seam carrying the OS
message, so no string was baked into the port; the discrepancy is recorded
here for the re-audit.

Final class counts: (a) 0 / (b) 28 / (c) 37 (1 UB + 9 sink-family + 27 other
named holds). Total 65 ✓.

## JOB 3 — Scoped tests (DONE)
Command: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=target-vv13f2 (deleted after the run),
`cargo test -p fo3_esm --lib -- chunk_scan:: slot_save:: spell_list::
scratch_text:: singletons::`
Result (final run, after the 004537a0 delegation was added):
**25 passed; 0 failed** (358 filtered out). One earlier run failed
1 test — a wrong byte-count expectation in this lane's own new test
(block_writer_null_object_reports_and_marks_fe forgot the mask + flag bytes);
the test expectation was corrected against the canon trace and the re-run is
fully green. FULLTEST not run (stopped by owner order).

## JOB 4 — Commit (DONE, local only, never pushed)
Clone: ~/workspace/openfallout3/vm-drafts/vv-13f
Commit: **9daa48a** "VV-13F2: f3blk_00440000_o2 rows implemented from canon
(S003)" on top of b8e073f; 6 files changed, 3092 insertions; working tree
clean after commit.

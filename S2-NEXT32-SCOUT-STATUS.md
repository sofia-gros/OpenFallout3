# S2-NEXT32-SCOUT — STATUS / DELIVERABLE

Lane: S2-NEXT32-SCOUT (VM-side, read-only analysis; no commits, no ledger edits, no PC build work)
Chain: S003 / crate fo3_esm / PC worktree w01 / head **57a9ca7afdc9d2f256d75063a8cfef36ab37f1c6** (NEXT31-FIX)
Date: 2026-12-05 13:43 JST start.
Scratch: ~/workspace/openfallout3/step2-scratch-next32-scout/ (candidates.json, all_hits.json, decomp_00441720.txt, decomp_0045e890.txt, decomp_0045edf0.txt, decomp_0045f400.txt)

## Method / sources actually used
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S003.tsv read CURRENT (687 lines incl. header; verdict counts recounted by script: **590 合格 / 28 現代化層 / 68 関数がない未実装**; there are NO 中身が違う rows). Field 5 ∉ {合格, 現代化層} ⇒ exactly the 68 rows in the table below.
- Exclusions: grepped every candidate VA across all S2-*-STATUS.md (165 S003/NEXT files for the first pass; full set for the second), citations below are to the specific file that first/standingly excludes the row — not memory.
- Tree grep (task step 4): **PC worktree via ssh-pc.sh, read-only**. Verified first: `git rev-parse HEAD` = 57a9ca7afdc9d2f256d75063a8cfef36ab37f1c6, `git status --porcelain` empty. Then `git grep` at HEAD over crates/fo3_esm/src. (No local copy used.)
- Decomp: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00440000_o2.cpp (bodies extracted verbatim to scratch).

## (a) Full candidate table — all 68 non-合格 / non-現代化層 rows

Verdict for every row = 関数がない未実装. "Trace" = canon_trace character count in the ledger (complexity signal). Disposition codes: **EXC** = standing exclusion (citation given), **LANDED** = already implemented at chain head, ledger flip pending, **SURV** = survivor analysed in §§5–6.

| VA | Ledger line | Trace chars | Disposition |
|---|---|---|---|
| 00441720 | L2 | 4737 | SURV — §5: diagnostics reporting BODY (sink class), excluded NEXT13 + NEXT31 |
| 00441f30 | L3 | 894 | EXC — NEXT13: global file-list singleton + path split + file construction + movie registry chain; reaffirmed NEXT30 not-picked (path-split/string-copy machinery, not self-contained) |
| 00442250 | L5 | 720 | EXC — NEXT13: form-ID virtual calls with owner context + diagnostics sink chain; collaborator contract not proven (reaffirmed NEXT28/30) |
| 00442b60 | L9 | 2351 | EXC — NEXT23 STOP: large multi-call body (reaffirmed NEXT29/30) |
| 00442ed0 | L10 | 509 | EXC — NEXT13: destructor teardown of global singletons; NEXT29/30: binary body continues far past trace (~30 subobject destructors) |
| 004432c0 | L11 | 4401 | EXC — NEXT13: large cleanup over global registries; NEXT30: large handler body |
| 00444630 | L12 | 7311 | EXC — NEXT13: large form-data handler body; NEXT30 same |
| 00445190 | L14 | 12802 | EXC — NEXT13: very large file-load body (largest trace in the ledger); NEXT30 same |
| 00445f50 | L15 | 2497 | EXC — NEXT13: native file load chain; NEXT30: large handler body |
| 00446220 | L16 | 6535 | EXC — NEXT13: large data-handler body; NEXT30 same |
| 00447650 | L43 | 1736 | EXC — NEXT13: destructor, large teardown (zlib decompression + diagnostics report calls + reader chain, NEXT28) |
| 00448200 | L55 | 1001 | EXC — standing "00448200 as a body" in NEXT28–NEXT30 briefs (group-writer chain; only caller-side seams of it were ever landed) |
| 004483d0 | L57 | 598 | EXC — NEXT13: record-finalization chain on excluded writer + global registry; NEXT26 STOP: global tracker map iteration |
| 00448970 | L64 | 491 | EXC — NEXT13: destructor teardown; NEXT28 STOP: calls stopped 004483d0 mid-teardown |
| 00448b50 | L66 | 836 | EXC — TESFile stream body; NEXT13: stream seek/read collaborator chain, deferred; NEXT23: stream body with OS error formatting — seam only |
| 00448da0 | L69 | 184 | EXC — NEXT13: depends on 00448b50; NEXT22/23: thin but only collaborator is stopped 00448b50 |
| 00448f60 | L72 | 768 | EXC — TESFile stream body (NEXT13: stream chain; standing in NEXT23–30 briefs) |
| 004490f0 | L74 | 770 | EXC — TESFile stream body (NEXT13: form lookup chain; standing in NEXT23–30 briefs) |
| 00449210 | L75 | 1610 | EXC — **owner-decided UB (c), never touch** (NEXT13: standing, owner arbitration; MEMORY/RULES: TESFile open_file infinite-recursion UB excluded from match scope) |
| 00449ae0 | L79 | 950 | EXC — NEXT13: clone construction; NEXT28 STOP: cache construction with SEH frame + allocator chain |
| 00449c50 | L80 | 283 | EXC — NEXT13: node allocation chain (standing in NEXT24–30 briefs: global thread chain) |
| 00449cb0 | L81 | 221 | EXC — NEXT13: global recursion guard + editor-name virtual chain (standing: global one-shot flag; appears only as a call seam in landed rows) |
| 00449f30 | L92 | 953 | EXC — NEXT13: form registration chain; NEXT28 STOP: RTTI cast + condition-list walk + report calls |
| 0044a2d0 | L102 | 64 | EXC — NEXT30 not-picked: bare singleton-address getter, no computation trace beyond returning a global; left for a globals-themed slice |
| 0044b540 | L126 | 901 | **LANDED** — NEXT30: `scale_references`, tree grep at 57a9ca7: crates/fo3_esm/src/tagged_holders.rs:2127 (+ test :5150). Ledger flip pending (landed-but-unflipped, Improvement #25) — NOT a NEXT32 candidate |
| 0044b980 | L132 | 1212 | EXC — NEXT30 not-picked: deep extra-list / 3D machinery; NEXT31 scope note repeats it |
| 0044bc90 | L134 | 500 | **LANDED** — NEXT30: `AttachOwner::ensure_object`, tree grep at 57a9ca7: tagged_holders.rs:2204 (+ test :5193). Ledger flip pending — NOT a NEXT32 candidate |
| 0044c3e0 | L142 | 6369 | EXC — NEXT30 not-picked: large (world-ref body) |
| 0044dc70 | L173 | 2082 | EXC — NEXT15 STOP: door/animation host chains on global managers + sequence maps; NEXT30 not-picked: large animation-sequence body |
| 0044f4b0 | L214 | 66 | EXC — NEXT30 not-picked: bare singleton-address getter (same class as 0044a2d0); NEXT31 uses it only as caller-bound seam pair in 0044fd40, row itself not implemented |
| 00453590 | L357 | 248 | EXC — global scratch owner/text family 00453590–00453960 (NEXT20: needs an owner/text model, not a collaborator seam; standing in NEXT23–30 briefs) |
| 00453630 | L358 | 474 | EXC — global scratch family (as above) |
| 00453760 | L359 | 256 | EXC — global scratch family |
| 004537a0 | L360 | 104 | EXC — global scratch family |
| 004537b0 | L361 | 249 | EXC — global scratch family |
| 00453800 | L362 | 717 | EXC — global scratch family |
| 00453960 | L363 | 291 | EXC — global scratch family |
| 00453e00 | L371 | 1547 | EXC — NEXT28 STOP: zlib chain, sibling of excluded 00447650 (standing in NEXT24 brief: global scratch owner/text family list) |
| 00455a70 | L436 | 478 | EXC — global destructor (standing from NEXT6/NEXT8 lists onward) |
| 00455ef0 | L441 | 419 | EXC — global factory (standing, same lists) |
| 00456040 | L443 | 188 | EXC — destructor chaining 現代化層 00455920 + global allocator (standing) |
| 00457e80 | L497 | 1115 | EXC — **diagnostics-sink BODY** (NEXT8) — pending sink decision |
| 00458000 | L498 | 382 | EXC — dependent of sink body 00457e80 (NEXT8) |
| 004580b0 | L500 | 132 | EXC — dependent of sink body 00457e80 (NEXT8) |
| 00458c50 | L521 | 953 | EXC — NEXT28 STOP: recursive scene-graph walk with geometry/texture machinery, not self-contained |
| 00458ea0 | L525 | 853 | EXC — **diagnostics-sink BODY** (NEXT8/NEXT9 lists) |
| 00459180 | L529 | 955 | EXC — **diagnostics-sink BODY** |
| 00459780 | L538 | 820 | EXC — **diagnostics-sink BODY** |
| 00459900 | L543 | 708 | EXC — **diagnostics-sink BODY** |
| 00459c50 | L552 | 1367 | EXC — NEXT28 STOP: large stream save body with diagnostics report calls, not self-contained |
| 0045a740 | L569 | 527 | EXC — **diagnostics-sink BODY** |
| 0045aa10 | L575 | 434 | EXC — spell-list family 0045aa10–0045b6e0 (standing NEXT18–30) |
| 0045aab0 | L577 | 901 | EXC — spell-list family / 0045aab0–0045b4b0 cluster |
| 0045ab80 | L578 | 1685 | EXC — spell-list family / cluster |
| 0045ad10 | L579 | 628 | EXC — spell-list family / cluster |
| 0045add0 | L580 | 416 | EXC — spell-list family / cluster |
| 0045ae40 | L581 | 376 | EXC — spell-list family / cluster |
| 0045ae90 | L582 | 393 | EXC — spell-list family / cluster |
| 0045af20 | L583 | 989 | EXC — spell-list family / cluster |
| 0045afe0 | L584 | 1978 | EXC — spell-list family / cluster |
| 0045b310 | L585 | 924 | EXC — spell-list family / cluster |
| 0045b430 | L586 | 591 | EXC — spell-list family / cluster |
| 0045b4b0 | L587 | 1712 | EXC — spell-list family / cluster |
| 0045b6e0 | L588 | 507 | EXC — spell-list family (range end 0045aa10–0045b6e0) |
| 0045ba90 | L597 | 59 | EXC — NEXT25/26 STOP: callee is a general string routine; its exact net effect on the field (release vs clear) not determined by this row alone |
| 0045e890 | L675 | 3784 | SURV — §6 |
| 0045edf0 | L678 | 3088 | SURV — §6 |
| 0045f400 | L683 | 6156 | SURV — §6 |

Count check: 68 = 62 EXC + 2 LANDED + 4 SURV. This matches the coordinator's "only unexcluded remaining" list (the 4 SURV rows) once the 2 landed-but-unflipped rows (0044b540/0044bc90, landed in NEXT30 at 95fe586, still 未実装 in the ledger because flips lag) are separated out — a distinction the coordinator's summary did not state, flagged here per Improvement #25.

## Tree grep for the 4 survivors (w01 @ 57a9ca7, via ssh-pc.sh git grep, crates/fo3_esm/src)
- 00441720: **absent** as a body. No hits for ModelTester / TestModels / test_models / "Collision Info" anywhere in fo3_esm. (Its biped-model callees 00452150/004521a0 exist as landed rows in biped_model.rs neighbourhood per ledger 合格, but the tester body itself does not.)
- 0045e890: **absent** as a body. Only appearance: caller-side seam parameter `save_state: &mut dyn FnMut(&SlotState, &DispatchForm)` in the landed 0045ed80 (save_form) at animation_dispatch.rs:777, called :789 — exactly the NEXT22 arrangement ("0045e890 remains stopped, used only as 0045ed80's save-state seam").
- 0045edf0: **absent**. No load_state / restore hits; no SlotState1569-named item; the SlotState type used by the save_state seam is the port's own slot-state model, not this row.
- 0045f400: **absent** as a body. `blend` hits in animation_dispatch.rs are trait seam methods of the landed callers 0045fba0 (:811/:901) and 0045fcc0 (:917/:955) — the blend callee is a seam there, per NEXT22 ("0045f400 itself — seam only"). No BlendAnimation body exists.

## §5 — 00441720 classification: diagnostics sink-BODY row (BLOCKED), not a caller-side row

Evidence (ledger trace L2 + decomp body, 179 lines / 9,003 chars, extracted to scratch):
1. The diagnostics sink is FUN_00887da0, `void __cdecl FUN_00887da0(const char* format, ...)` (decomp declaration, f3blk_00440000_o2.cpp). The RA precedents define the classes: RA-NEXT24 on 00447550 — caller-side NON-BLOCKING iff "the body does not format or write any diagnostics content itself; it pushes one fixed file-image constant … and calls 0x887da0" on one error tail, while its own computation (the counted write) is the row's substance. Same shape: 0045e6c0 (RA-NEXT22, one report seam inside a size computation), 00449d80 (RA-NEXT27, three reports = one seam with a three-variant payload inside an id-remap/lookup row).
2. 00441720 fails that test on every axis:
   - **Reporting is the body's purpose, not a tail.** It is `ModelTester::FUN_00441720(bool force)` — a tester whose entire output is diagnostics: **7 distinct FUN_00887da0 call sites** in the decomp body (31 call sites total), including the spreadsheet header write `FUN_00887da0("TestModels - Collision Info.xls", "Model\tModel Bound\t…")`, per-model collision data rows to the same .xls, "MODELS: %sModel \"%s\" not found…", "Warnings were encountered loading…", "MODELS: No model selected…", "MODELS: Object \"%s\" invalid type." The row itself formats and writes the diagnostics content (computed ratios convex/size, triangles/size, etc. are computed *for* the report rows).
   - **Global state chain throughout**: gates DAT_0106cf10 / DAT_0106ce44 / DAT_0106cf04 / DAT_0106ce5c / DAT_0106ced8, singletons DAT_0107a0d4 / DAT_0107a0d8 / DAT_0116d138 / DAT_0106ca70, member flag unk5ab set/cleared around the walk.
   - The non-report work (73-type classification walk, biped 4-pass loop, path construction, reference construction FUN_00728c60/00729a70/004f9970, collision measurement FUN_00570610) exists only to feed the reports; there is no self-contained computation separable from the reporting, unlike all three precedents.
3. Standing record agrees: NEXT13 excluded it verbatim — "00441720 未実装 EXCLUDED (spreadsheet-writing tester + global state chain)"; NEXT31 (W3) classified it "ModelTester — diagnostics-sink reporting body, huge" and listed it in STOPPED/FLAGGED.
⇒ **Class: sink-BODY / reporting body. Blocked by the same pending sink decision as 00457e80 et al. The caller-side precedents (0045e6c0 / 00447550 / 00449d80) do NOT unblock it.** A NEXT32 slice must not take it without an explicit coordinator/owner decision on the sink bodies.

## §6 — The three large survivors: size + blocking dependencies

All three were excluded at NEXT12 and re-stopped at NEXT22 ("held unless binary proof stays element-clean"); NEXT31 re-flagged all three as "(large)". Sizes from f3_decomp bodies (this lane's extraction):

| VA | Decomp size | Ledger trace | Record labels | In-S003 callees (current ledger) | Real blockers |
|---|---|---|---|---|---|
| 0045e890 | 100 lines / 4,483 chars, ~30 call sites, 2 sink calls | 3,784 chars | NEXT12: save-stream writer chain; NEXT22: large save-stream body | 00455190 合格, 0045c6e0 合格, 0045dfc0 合格 (landed NEXT31) — **no unimplemented S003 callee** | Body-wide dependence on the global save-stream singleton DAT_01079ca4 (header/BLOK mode FUN_006daa00, chunk writer FUN_006db460 — out-of-chunk host stream, no port model as a body), per-sequence save FUN_0049cbb0 (out of S003), a debug-log call FUN_00c24b70 with a hard-coded canon source path/line (0x15cf, "…\Animation.cpp"), 2 sink reports, and an unconditional `actor->process80` dereference after `actor` may be 0 (element risk). Size + stream-singleton model, not a missing S003 callee, is the block. |
| 0045edf0 | 78 lines / 3,234 chars, ~31 call sites, 0 sink calls | 3,088 chars | NEXT12: "save-stream reader chain, large"; NEXT22: "load mirror of 0045e890" — **labels conflict with the decomp**, which shows a *writing* body (stream write FUN_006e1830 with bookmark/position backpatch FUN_006e16c0/FUN_006e16e0); treat the decomp as canon | 0045c6e0 合格 — no unimplemented S003 callee | Entire body is calls into the out-of-chunk stream object (FUN_006e16c0/16e0/17e0/1830) + per-object save FUN_0049cd00 (out of S003) + owner/package globals (ActivePackage, owner->state60). Smallest of the three, but it has no in-row computation beyond field order/mask/index bookkeeping — a port would be ~100% seam surface over an unmodelled stream, the exact shape NEXT22 held. |
| 0045f400 | 200 lines / 7,779 chars, ~47 call sites, 3 sink calls, 27 distinct callees | 6,156 chars | NEXT12: very large blend body over actor/process host chain; NEXT22: seam only | 0045c0f0 合格, 0045db50 合格, 0044db50/0044db80 合格 — no unimplemented S003 callee | The body *is* the host chain: actor/process/sequence machinery across FUN_0054b780/0054b820/0054bd60/0054bed0/0054bef0/0054bf00, FUN_0076cce0, FUN_008a8610/008a87d0/008a9a60/008aac40/008ac830/008dccb0, global table DAT_00f5aca8, player-singleton comparison DAT_0107a104, 3 sink calls. Largest and deepest of the three; no seam-closure pattern in the chain covers a 200-line body whose substance is the collaborators themselves. |

None of the three is blocked by an unimplemented *S003* row any more (their S003 callees flipped 合格, 0045dfc0 as late as NEXT31) — they are blocked by their standing NEXT12/NEXT22 "large body" exclusions and by out-of-chunk host/stream machinery that exists in the port only as seams.

## (b) VERDICT

**S003 chain is at its exclusion boundary.** Every one of the 68 remaining non-合格 rows is accounted for: 62 under a named standing exclusion (cited per row above), 2 already landed at chain head 57a9ca7 and awaiting ledger flip (0044b540, 0044bc90 — not new work), and the 4 survivors each blocked:
- 00441720 — diagnostics reporting (sink) BODY + global state chain; needs the pending sink decision (§5).
- 0045e890 / 0045edf0 — large save-stream bodies held since NEXT12/NEXT22; no S003-callee block, but a port today would rest on an unmodelled global stream singleton (e890) / be ~100% seam surface (edf0).
- 0045f400 — 200-line blend body whose substance is the unmodelled actor/process host chain; seam-only by standing decision.

**No NEXT32 slice of the usual ~10-row shape exists in S003.** There is no viable "rows X, Y implementable now" set under the chain's standing rules.

## (c) Recommended next move (instead of a NEXT32 implementation slice)
1. **Flip/verify the 2 landed rows** (0044b540, 0044bc90) through the normal RA+CK+batch path — that is the only S003 ledger progress available without a new decision.
2. If the coordinator wants one more S003 slice, it requires an explicit decision relaxing a standing exclusion, in increasing order of risk: (i) 0045edf0 as a dedicated single-row slice with full binary proof (smallest body, zero sink calls, but ~all-seam — accept or reject the seam-surface shape explicitly); (ii) 0045e890 as a dedicated single-row slice (needs a save-stream singleton model decision + the actor-deref element arbitrated from the binary first); (iii) the sink-body family incl. 00441720 (needs the pending sink decision — owner-level); (iv) 0045f400 last (deepest host chain). None of these should be briefed as a routine NEXT32.
3. Otherwise the S003 chain should be declared exhausted at 57a9ca7 and effort moved to the next chunk, with the residue carried as documented: 62 rows under standing exclusions + the 4 survivors (which also carry NEXT12/NEXT13 exclusion records, but were analysed separately above as the least-blocked candidates).

— S2-NEXT32-SCOUT, read-only; no commits, no ledger edits, PC touched only for read-only git grep at the verified head.

# S2-GEN-FAM4-PREP STATUS — DONE (read-only prep, VM)
Lane: S2-GEN-FAM4-PREP, 2026-12-05. Family: GEN-FAMILIES-3 #4 "Destructors, real bodies".
Scratch: ~/workspace/openfallout3/step2-scratch-gen-fam4-prep/ (sweep_fam4.py, sweep_fam4.json, fam4_rows.json, fam4_core.json, fam4_row_table.tsv — full per-row table: ledger, line, VA, verdict, sym, insn count, vtbl-reset imm, RTTI owner, SEH/scaldel flags).

## 0. Method — SWEEP FIRST (binding Window-52 rule, stated explicitly)
This census OPENED with a full binary sweep, ledger trace-grep used ONLY as cross-check:
- Exe: playercam-work/Fallout3.exe, MD5 re-verified = cca1519163124089e768cfe336c416a5 ✓.
- Binary sweep: EVERY current work row (23,878 rows, field5 ∈ {関数がない未実装, 関数あるが中身が違う}) disassembled fresh with my own capstone script (first RET, cap 300 insn/1024 B), classifying dtor hallmarks per body: vtable-reset store `mov [this+0], <rdata imm>`, SEH prologue, scalar-deleting flag-test (`test byte [esp+..],1` + free call), call targets, length. Owner identity derived FROM THE BINARY: vtbl-reset imm −4 → Complete Object Locator → +12 → TypeDescriptor name.
- Trace-grep cross-check (second, not first): symbol/trace predicate `??1` ∪ `::~`.
- Counts: **binary sweep set = 303 rows** (see §1 for predicate reconciliation); **broad trace-grep = 355 rows** (71 of them mention `::~` only inside the body — they CALL a dtor, they are not dtors; 20 have non-.text VAs). The BESPOKE-6 failure mode (grep undercount via aliases) does NOT bite here in the undercount direction — grep OVERcounts by 52 — but the sweep caught 4 deleting-dtor wrappers the `??1` predicate misses entirely (§3).

## 1. Exact row set (deliverable 1)
Predicate (reproducible): canon_symbol contains `??1`, OR canon_symbol contains `::~`, OR the trace SIG names the row's own method `Class::~Class`.
- **303 rows, 302 distinct VAs** (one VA '-' collision pair, §4), **ALL 303 read as field5 = 関数がない未実装** (0 at 中身が違う, 0 already 合格 — read per-row from current ledgers, not assumed).
- Census headline was 302 at its 24,253-work-row snapshot; current work set is 23,878. The ±1 vs census is snapshot drift + predicate nuance; I could not reproduce 302 exactly and report my measured 303 instead of forcing it.
- Full per-row table: scratch fam4_row_table.tsv (303 rows).
- Canon files: staging twin files dominate (f3blk_00be0000 18, f3blk_00660000 16, f3blk_00620000 16, f3blk_00aa0000 16, f3blk_007e0000 15…) — TWIN-risk applies (§5).

## 2. Owner/body identification FROM THE BINARY (deliverable 2)
- Vtable-reset store present: **274/303**. RTTI owner identified via COL/TypeDescriptor: **221/303** (e.g. BSSimpleArray instantiations excluded — see overlap; owners are the per-row TypeDescriptor strings in fam4_row_table.tsv).
- SEH prologue: 244/303 (the standard MSVC dtor frame — shape element, not a deviation; distinct from family #3's D-SEH wrapper, §5).
- Form split: plain dtor bodies = the 303 minus deleting forms. **Scalar/vector deleting forms (`??_G`/`??_E` shape)**: ZERO rows carry `??_G`/`??_E` in their symbol (GEN-2's ~6 scaldel shells are not in this work set, consistent with census). Inside the set, 20 rows contain a flag-test but 14 of them are long bodies where it is a member-teardown element, not a deleting wrapper. The true deleting wrappers live OUTSIDE the ??1 set — §3.
- Inline vs out-of-line: all 289 .text rows are out-of-line bodies at their own VA (ledger rows exist per body). No row in the set is a header-inline-only dtor. 13 rows hit the 300-insn cap with no RET in cap (long/multi-block bodies — in the Long bucket, §6).
- **Keying-wrong rows (for the repair pass)**: the 14 HELD rows of §4 (VA column points into .rdata data, or is '-') — their VA does not address any function body; plus G041:18 (§5, not in this set).

## 3. Binary-only catch: deleting-dtor wrappers (adjunct slice)
Flag-test + short body + first call target = a core-set dtor VA + second call = manager free 0x0086ba60. Binary-verified paired: **4 rows** —
- G016:209 (0x00674500, SleepWaitMenu scalar-deleting, calls core dtor 0x00bfd0f0)
- G022:80 (0x007e8f40, calls 0x007dfab0)
- G061:26 (0x005b4800, NiControllerSequence, calls 0x005b3a10)
- S004:622 (0x004bfd50, RegisteredEntry, calls 0x00455a70)
10 further flag-test rows were NOT proven paired (first call is a free/indirect, not a core dtor) — excluded, not claimed.

## 4. HELD / excluded rows (deliverable 4, each with binary evidence)
HELD — VA column is not a function (14 rows): G063:209 (00e98fa0, NiPick::~NiPick), G145:128 (00e23c70), G208:10 (00e49f40), G274:14 (00e3b9a0, hkpPoweredChainData), G302:49 (VA literally '-'), G310:16 (00dd5d90), G326:19 (00e3a3d0), G326:21 (00e3ad80), G339:10 (00e466e0), G339:40 (00e45040), G341:23 (00e38bf0), G341:30 (00e39400), G342:17 (00e36b80), G351:1292 (00e46900). Evidence: VA resolves to .rdata; bytes at the VA are string/float data (e.g. G145:128 dwords decode as ASCII "dA\x61…NiTask…"), or vtable-like pointer arrays NONE of whose slots points at any core-set dtor. These need the identification/repair pass (trace-embedded FUN_ address or vtable-slot search), NOT generation. (G302:49's '-' VA also collides with S005:423 DestroyInterpK's '-' in VA-keyed tooling.)
EXCLUDED — D-SEH overlap (2 rows): G014:5 (0x005e0120) and G014:234 (0x005f38c0) are ??1-named rows for two of the 9 D-SEH functions (43-insn SEH-wrapped BSSimpleArray core, binary-confirmed length 43). They belong to the D-SEH follow-on family, NOT family #4 slices.
EXCLUDED — grep false positives (71 rows): `::~` only as a body call target; own SIG is a plain method. Not dtors.
**Implementable family #4 set = 303 − 14 held − 2 D-SEH = 287 rows, + 4 deleting wrappers (§3) as an adjunct slice = 291.**

## 5. Overlap check + DTORCORE residue accounting (deliverable 5)
- Already flipped: the 13 ??1 rows of the DTORCORE family table (G008:2, G014:141, G021:37, G022:58, S020:16/20/22/156/158/240/243/248, S024:380) are all now 合格 — verified per-row — and are NOT in this set. Family #4 ∩ DTORCORE family_table = **0 rows**. No core row is 合格 or assigned to DTORCORE/BESPOKE programmes; no duplicate VA inside the set except the '-' pair above (both held).
- **G041:18 (keying defect)**: symbol FUN_005b9530, NOT a ??1/::~ row → **NOT family #4 scope**. It remains the DTORCORE ledger-repair item: row keyed at 0x005b9530, true body 0x005b9550 already implemented/flipped via twin S012:426; batch-2 coordinator ruling excluded it from flips. Repair pass only.
- **G041:245 (UNIDENTIFIED)**: symbol FUN_00b09c90, BSSimpleArray variant-B body, VTBL 0x00e967a8 has no COL (word at VTBL−4 = 0x00726564 string bytes, re-confirmed by both DTORCORE RA lanes) → **NOT family #4 scope**; remains family #3's held row pending identification evidence.
- **9 D-SEH rows**: a named separate follow-on family (same BSSimpleArray core + SEH frame semantics, own prep) → **remain separate**, with the §4 caveat that 2 of their functions ALSO have ??1-named ledger rows inside the 303 (G014:5, G014:234) — those 2 rows route to the D-SEH family, so no function is double-claimed.

## 6. Generatable fraction — MEASURED (deliverable 3)
- Distinct skeletons in the 303 (census sweep skeletons): **270** — there is NO bulk template. Template-exact share ≈ 0 (largest true shared skeleton = 3 rows).
- The GEN-DTORCORE pattern (one mechanical shape) does NOT repeat here: these are real per-class teardown sequences (vtable reset + per-member dtor/release calls in trace order).
- Honest split of the 287 implementable rows:
  - **Transcription-generatable** (per-row field/member-list transcription from trace, binary-verified element-by-element — the CopyMemberData/DTORCORE-RA model, NOT a shared template): 274 rows carry the vtable-reset hallmark and a checkable trace; of these 221 already have a binary RTTI owner, 53 need the #28 identification pass first (FUN_ stand-in syms: 236/303 of the set — identification is the dominant prep cost).
  - **Bespoke/long**: 39 rows >150 insns (13 with no RET in the 300-insn cap, e.g. S006:399 ??1TESObjectREFR at cap) — hand work, excluded from transcription slices until individually prepped.
  - Short+identified core ready for first slices: 128 rows (≤60 insn AND RTTI owner known).

## 7. Slice plan (deliverable 4)
RA approach for every slice: script-assisted element comparison — independent re-extraction from the exe (own capstone script, not the generator's), per row: vtable-reset imm & position, member-call sequence (targets + order) vs trace, zero/reset stores, epilogue/ret-imm; owner re-derived via COL→TypeDescriptor. TWIN discipline: every S-ledger/staging row's skeleton re-verified against its trace before generation (census trap T1); never pair by embedded FUN_ address.
- **Slice F4-0 (adjunct, 4 rows)**: §3 deleting wrappers — one mechanical shape (call core dtor; test flags bit0; conditional manager-free; ret 4), generate only after their core dtors land.
- **Slices F4-1…F4-3 (~43 each, 128 rows)**: short (≤60 insn) + RTTI-identified rows, grouped by ledger-adjacency; per-row transcription, uniform RA element table.
- **Slices F4-4…F4-5 (~27 each, 53 rows)**: short rows WITHOUT RTTI owner — gated on the in-prep identification pass (#28) per row; unidentified rows stay held, never generated under a stand-in name.
- **Slices F4-6…F4-7 (~44 each, 88 rows)**: mid bodies 61–150 insns, transcription with full call-sequence RA.
- **Held, no slice**: 39 long rows (bespoke queue, individual prep), 14 keying-defect rows (repair pass), 2 D-SEH rows (D-SEH family).
- Suggested order: F4-1 → F4-2 → F4-3 → F4-6/F4-7 → F4-4/F4-5 (as identification lands) → F4-0 last (depends on core dtors).

## 8. Caveats
- Twin-space: staging-file rows' VA↔trace match is sample-proven, not a mapping proof — per-row re-verification is in every slice's RA.
- 13 cap-300 rows may extend past one basic block chain; their lengths are lower bounds.
- This lane was read-only: no code, ledger, or PC changes.

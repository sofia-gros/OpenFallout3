# S2-IDENT-WAVE2 — STATUS: COMPLETE (identified 0 / drafted 0 / held 147, all with recorded identification work)

Lane: VM only. Owner pre-authorization: project worktree git/build/test pre-approved (2026-11-26 standing rule, 2026-12-04 23:33, 2026-12-06 11:48 VM draft go-ahead). No execution-risk stop occurred. No PC work.

## Final result — honest headline
**No target row met the wave-1 binary-proof standard for a unique defining owner, so nothing was drafted and no draft clone/commit exists.** This is not a skipped pass: every one of the 147 rows received the new wave-2 checks below, on top of the prior lanes' M1–M4 / pass-1 / pass-2 work. Upgrading any of these rows would require guessing an owner, which the brief and the project rules forbid. Per-row outcomes with reasons: `step2-scratch-ident-wave2/results.tsv` (147 rows).

## Scope (reconstructed and verified)
- hold-index.tsv `identification-gated`: 100 rows; wave-1's 80-row set intersects 11 of them → **89 remaining** in scope.
- CLASSID-ACC: **PROBABLE 29** + **UNIDENTIFIED 37** = 66 rows.
- Overlap (same ledger:line in both sets): 8 rows. **Unique targets: 147** (master list: `step2-scratch-ident-wave2/master.json`, `targets.json`).
- Exe: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 re-verified this lane.

## Wave-2 identification work performed (new evidence avenues, beyond prior lanes)
1. **Cross-lane VA cross-reference**: every target VA checked against CLASSID's 204 IDENTIFIED accessor rows and both IDENT tables — 0 hits (no free upgrades).
2. **Presence/slot/CHD analysis for all PROBABLE rows** (`analyze_probable.py` → `probable_analysis.json`): presences, slot indices, slot neighbours, CHD common bases. Result: **no row has a common base whose own vtable contains the VA**, and no presence class is an ancestor of all other presence classes.
3. **Candidate-base own-vtable slot reads (raw bytes)** for the strongest candidates:
   - hkpShapeCollection (G025:192, return-22): its two vtables in the scan have only 7–8 slots; slot 9 not present — base ownership not provable.
   - BSMultiBoundShape (G011:140, return-24): base's own vtable slots 42 and 43 both hold the purecall stub 0xc001e0 → the base only *declares* two pure virtuals; the two siblings define their own folded bodies. Not unique.
   - bhkShapePhantom (G041:130): base's own vtable slot 42 = 0x8f7f40 ≠ target 0x8e8b00. Not the defining owner at that slot.
   - NiGeometryData / NiPSysData (G345:285): both bases' own vtable slot 36 = 0x887da0 ≠ target 0x85e200.
   - hkStreamReader (G261:4 / G105:5 / G063:182 reader trio): no vtable in the binary scan at all; the two concrete reader classes define the folded bodies separately.
   - QueuedFileEntry / IOTask (S016:14, return-3): base vtables too short to contain slot 11 — no base definition in the binary.
4. **Full dword-xref scan** of all 146 target VAs over .data/.rdata (`dword_xrefs.json`): the only non-vtable occurrences are the two already known from pass 2 — 0x7f8824's stride-8 pair array at 0xf71430+ (table proven, owning class unnamed in the binary) and 0x8d40b0's single float-array occurrence at 0xf79488. Mega-fold rows (0x8257f0: 2,380 presences; 0x887da0: 8,673; 0x882710: 483) additionally appear throughout the no-RTTI vtable-run region 0xe8fxxx–0xea3xxx, confirming family-level-only status. No named table (ScriptFunction-style) names any remaining row.
5. **G068:186 registration-table sub-problem** (VA 0x00854220, the registration function itself — already named in the B004 record; the hold is its callees): wave-2 scan found the body ends ~0x85475e with 97 direct call sites / **21 unique direct targets** (enumerated in `g068_186_callees.json`); none resolves via a stored-vtable head scan, and the remaining callees are table/indirect-driven. This row needs a dedicated registration-table IDENT pass (decomp trace + table structure), not the vtable methods of this lane.

## Why the rows stay held (categories, per-row detail in results.tsv)
- ICF folds / sibling definitions: presences span unrelated classes, or two siblings define identical bodies the base only declares (purecall). The binary contains no fact that picks one owner.
- Common-base candidates only (Havok shape/reader families, BSTask family, NiPSysData family): CHD common base exists, but the base has no own vtable containing the VA (abstract/interface or truncated secondary vtables) — exactly the pattern both prior lanes graded PROBABLE, deliberately below the IDENTIFIED bar.
- No anchor at all (most UNIDENTIFIED rows): no vtable entry, no table entry, callers absent/ownerless/conflicting.
- Mega-folds: trivial bodies (return-const / single load) shared by hundreds of classes.

## Recommendation for the coordinator
These 147 rows are at the evidence ceiling of this binary: further progress needs evidence *outside* the exe (e.g. a symbol map) or a deliberate owner decision to accept a lower evidence grade (canon-file/caller-consistent candidate) for drafting — that is a rule change, not an identification. The one self-contained exception is G068:186, which is a different kind of job (registration-table callee identification) and should be briefed as its own lane with the decomp trace as input. No draft branch was created: `vm-drafts/ident-wave2` does not exist, there are no commits and no tests to report, because there was nothing binary-proven to draft.

## Progress log
- 2026-12-06 13:20 JST — lane start; scope reconstructed (89 + 29 + 37, 8 overlap, 147 unique); exe MD5 ✓.
- 2026-12-06 ~13:30 JST — master target table built; VA cross-reference: 0 hits.
- 2026-12-06 ~13:40 JST — presence/slot/CHD analysis over all PROBABLE rows: 0 base-own-vtable upgrades.
- 2026-12-06 ~13:50 JST — raw-byte base-vtable slot checks (purecall/different-function findings above); dword-xref scan over all VAs: no new named tables.
- 2026-12-06 ~14:00 JST — G068:186 callee scan (21 unique direct targets, none resolved); results.tsv (147 rows) written; lane complete with 0 identified / 0 drafted / 147 held-with-record.

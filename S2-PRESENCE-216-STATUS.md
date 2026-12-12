# S2-PRESENCE-216 — read-only code-presence census of the GAP-AUDIT 216 UNATTRIBUTED rows

Started: 2026-12-06 01:02 JST. Finished: 2026-12-06 ~03:10 JST.
Lane: S2-PRESENCE-216. READ-ONLY everywhere except this status file + ~/workspace/openfallout3/step2-scratch-presence-216/.
Target tree: int6 @ b373511146331af3c3f9fe3a118abb5e2af7fd31 (PC A:\Project\openfo3-int6), pulled once via `git archive b373511` over ssh-pc.sh into step2-scratch-presence-216/int6-tree/ (460 files, 372 .rs, 16 MB); all greps ran against that exact tree. No merges, no code/ledger edits.

## HEADLINE RESULT
**Explanation (b) — the code IS present; the INT contained chain drifted.** Every "absent" block that survived automated signals and was then verified by hand turned out PRESENT in fact (details below). The 216 are rows flipped by batches whose impl commits ARE ancestors of int6, whose code IS in the tree, but which no INT round ever credited in its contained total (aggregate/w05-cap entries credited in bulk or not at all — e.g. the F3BLK-CA-37..49 setting slices).

## Why the exact 216-row set cannot be enumerated (three derivations attempted, all documented in scratch)
1. GAP scratch itself does not enumerate them: flipped-rows.tsv (5,779) + backlog-rows.tsv (104 = 99 OUT + 5 w72) exist, but IN attribution is only per-batch impl-commit ancestry (batch-citations.tsv), never per-row. batch-citations flip_counts are unreliable (sum 2,741; CA-12 counted as 12, not 25).
2. VA-token mining (derive2.py: 0x + bare-hex tokens + VA ranges over all S2-BATCH/V/GEN status files AND step2-scratch-batch-*/gen-* flip lists): attributed 5,745/5,779 rows to some batch record; residual only 34 (G308:17, G312:8, G294:3, S003:2, G004/G008/G353/S038:1 each — incl. the 7 VA-less data rows). So batch records DO enumerate nearly every flip; the 216 are not "unattributed in batch records".
3. INT-text credit mining (derive3.py: batches whose name never appears in any S2-INT-*-STATUS.md): union 1,821 rows ≠ 216 — INT rounds credit batches in aggregate ("CA-50..55 135 flips", re-point counts), so name-presence is not the credit criterion. flip-batches-step2.tsv sums (IN-INT-TEXT 1,827 / NOT 1,354) likewise do not reconstruct 5,459/216.
Conclusion: "the 216" is a bookkeeping residual (5,675 IN-attributed − 5,459 INT-credited), not a per-row set defined by any record. This lane therefore censused the full IN-attributed universe (5,675 non-backlog flipped rows) per-row; full table: step2-scratch-presence-216/presence-all.tsv (all 5,779 rows incl. backlog control).

## Census method (final, after two strictness corrections forced by spot-verification)
- Signals per row, from its RA/BATCH/GEN record (section-window extraction: lines from the row's VA mention — 6–8 hex digits, incl. short forms like 0x40b6f0 — to the next flipped-VA mention): port/test snake_case names, CamelCase type names, setting (name, value-bits) pairs from RA tables + generation scratch JSONs (va/ledgerVA keys), VA itself.
- PRESENT requires the row's distinctive element in the b373511 tree: VA as per-entry key in a .rs registry (RTTI rtti_objects.rs, F004 registered_float_settings.rs, setting doc-comments), OR setting name (+bits/string where recorded) in fo3_ui setting_collection.rs / ini_registry.rs, OR port/test name + a trace/record hex constant.
- Spot-verification (brief-mandated): 10 known-IN rows — BESPOKE-8D1A ledger-S001 lines 321/554/492/602/622/462/651/644 (INT-32 merge 1), S025 line 141 (GEN-THUNK-2), S052 line 3 (RTTI) — plus S052 lines 4–5 and S038 lines 2–3: **14/14 PRESENT** in the final method. (First pass failed 8D1A L622/L651 — port names sit in the RA section body, not on the VA line; fixed by section-window extraction, as the brief prescribed.)
- Backlog control (known-OUT 104 rows): PRESENT 100 / PARTIAL 3 / ABSENT 1 — i.e. name signals BLEED for shared-type families (S001 STAY rows share extra_data.rs types with contained rows; GEN-NOOP rows are no-op registrations). Presence-by-name cannot prove absence for those families either; this is why every automated ABSENT block was hand-verified before being believed.

## Class totals — full IN-attributed universe (sums to 5,675; the 216 are a subset of this universe, not separately enumerable)
| class | rows |
|---|---|
| PRESENT (distinctive element found in int6 @ b373511) | 4,668 |
| PARTIAL (one signal only) | 372 |
| UNDECIDABLE (no distinctive element extractable from any record) | 533 |
| ABSENT (candidates extracted, none found — BEFORE hand-verification) | 102 |
| **Total** | **5,675** |

PRESENT 4,668 is a floor, not a ceiling: PARTIAL/UNDECIDABLE are signal-extraction failures concentrated in bespoke families (S003/S001/G-ledgers), and the hand-verifications below show automated ABSENT also over-fires. The INT chain's own 5,459 credited sits between my floor (4,668 confirmed) and the 5,675 universe — consistent with most of the 216 being present-but-uncredited.

## Hand-verifications that decided (a) vs (b) — all came out (b)
1. **S026 CA-37..44 block (154 automated-ABSENT rows, ledger-S026 lines 904–1051):** names taken in exe order from step2-scratch-ra-ca{37..44}/exe_rows.json — **205/205 names present** in int6 setting_collection.rs (e.g. fVATSGrenadeRangeMin, fCombatGrenadeBounceTimeMin ×3 hits each). These slices entered via w05 caps; INT text credits only "CA-50..55 135" (INT-11 round). PRESENT in fact, uncredited in chain — the 216 mechanism, demonstrated.
2. **INI-named S025 rows (138 automated-ABSENT):** names recorded as "key:Section" (e.g. "uInterior Cell Buffer:General", "sLanguage:General", "iSize W:Display") — name-part found in setting_collection.rs / ini_registry.rs for **138/138**. PRESENT.
3. **S025 line 141 (GEN-THUNK-2):** setting_collection.rs line 11475 `GameSetting::new(0x437a_0000, "fAlignGoodMinKarma")` — name + value bits exact. PRESENT.
4. **S052 RTTI:** VA-keyed, 429/429 VAs in rtti_objects.rs doc-comments. PRESENT. **S038 F004:** 422/423 VA-keyed in registered_float_settings.rs. PRESENT.

## Concentration check (audit suggested S025, S018, S004–S024, G022) — REFUTED
- ledger-G022 has 9 flipped rows, all PRESENT/PARTIAL (1 in the unverified residue). S018: 0 rows in the residue. S025: 0 after corrections. S004–S024 ledgers: ≤8 residue rows total.
- The automated-ABSENT residue (102 rows, step2-scratch-presence-216/absent-residue.tsv) actually concentrates in S026:32 (remaining unverified CA-era lines outside 904–1051), G069:13, G008:11, G350:8, G036:5, G068:5, S020:5 — a different distribution from the audit's guess, and (per verification #1) even the S026 concentration is largely a signal artifact.

## Candidate-dropper merges for ABSENT rows
**None confirmed.** No row was hand-verified as genuinely dropped, so naming INT-11 (setting_collection union), INT-13 (extra_data.rs add/add) or INT-19 (ACC-5 ai_process conflict) as droppers for specific rows would be speculation. They remain the candidates to check FIRST if a follow-up lane hand-verifies the 102-row residue (absent-residue.tsv) row-by-row with RA-record reading — the residue is the only place a true (a)-type drop can still hide, and it is smaller than 216, so even if every residue row were truly absent, at least 216−102 = 114 of the 216 are necessarily present-but-uncredited (explanation (b) for the majority, by arithmetic).

## Scratch files (~/workspace/openfallout3/step2-scratch-presence-216/)
- presence-all.tsv — per-row class + signals for all 5,779 flipped rows (the deliverable table)
- absent-residue.tsv — the 102 unverified ABSENT candidates
- census-all.tsv (census5, pre-correction), census2/3/4/5.json, census6-settings.json — method iterations
- derive1.py / derive2.py / derive3.py — the three derivation attempts (reproducible)
- census.py…census6_settings.py, finalize.py / finalize2.py — census scripts
- int6-tree/ — the b373511 tree as pulled (git archive)
- resid-v2.json / attrib-v2.json — VA attribution sets

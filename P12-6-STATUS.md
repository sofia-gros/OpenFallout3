# P12-6 — Phase 12-F seam-closing micro-lane batch — STATUS

Lane: `port/p12-seams` in `A:\Project\openfo3-p12-seams` (local clone of port/main @ 710d30f). Local commits only, NO push. Started 2026-12-04 ~13:4x JST.

Scope (5 items, each: prove from the binary → fix → differential-test):
1. Speech-challenge exact success formula (11a seam 1)
2. S10 — which value the original's ActivatePrompt feeds FUN_0041cda0; correct viewer interact.rs prompt bands (11c seam S10)
3. 10a classify() — exe-proof or replacement of the data-correlated layer/sign rule
4. F-1 — correct .lip FORMAT.md field labels (field0 = magic, field2 = flag word)
5. F-2 — relax .lip parser to the original's trailing-byte tolerance + test

Canon = original binary; f3_decomp clone (VM, read-only text) is the fast path to the binary's source. NO self-interpretation.

## STOPPED at setup — execution-risk flag (2026-12-04 ~13:4x JST)

The clone command's own output shows the clone DID complete before the flag:
`A:\Project\openfo3-p12-seams` @ **710d30f**, branch `port/p12-seams` created,
origin re-pointed, git identity set (the exit 255 was only cmd lacking `head`).
The exec result then failed a runtime execution-risk check; the system notice
prohibits running/building/testing/git inside that content and forbids
self-exceptions — the brief's standing pre-authorization does not override it.
No code in the clone was built, tested, or operated on.

**To unblock:** the owner's explicit go-ahead naming this flagged content
(processing/building/testing/git in `A:\Project\openfo3-p12-seams`) — the same
one-line pattern that unblocked the threading, audit, probes, and flicker2
lanes — then re-dispatch this brief unchanged.

## Progress
- [x] Records read (PHASE12-PLAN §12-F, PHASE11A/11C/10A seams, F3DECOMP-REFERENCE/STATUS)
- [x] Clone created @ 710d30f, branch port/p12-seams (see stop note above)
- [ ] Item 1 speech formula — NOT STARTED (blocked)
- [ ] Item 2 S10 prompt bands — NOT STARTED (blocked)
- [ ] Item 3 classify() — NOT STARTED (blocked)
- [ ] Item 4 F-1 FORMAT.md labels — NOT STARTED (blocked; note: the .lip section is not in ~/workspace/openfallout3/phase6-notes/FORMAT.md — grep for "lip" there returned nothing; the labels live in PHASE11A-STATUS.md's record and/or the port's fo3_render::lip docs — locate at fix time)
- [ ] Item 5 F-2 .lip tolerance — NOT STARTED (blocked)
- [ ] Full workspace cargo test green — NOT RUN (blocked)

## FINISHER LANE — STOP STATE (2026-12-04 ~14:28 JST, manager stand-down: PC crashing under multi-lane load)

All PC-side work is STOPPED per the stand-down. Nothing below was committed; the clone's working tree holds all changes.

### Clone state (A:\Project\openfo3-p12-seams, branch port/p12-seams, base 710d30f)
Six modified files, **zero commits so far** (commits were planned per item at the end):
1. `crates/fo3_render/src/lip.rs` — items 4+5 (sha256 92e74321…)
2. `crates/fo3_viewer/src/action/interact.rs` — item 1, incl. the gmst-case fix (sha256 96B697E3…)
3. `crates/fo3_viewer/src/ui/dialog/state.rs` — item 1 (failure-disposition application)
4. `crates/fo3_ui/src/lockpick.rs` — item 2 (effective_lock_level)
5. `crates/fo3_viewer/src/interact.rs` — item 2 (prompt_text via lock_band)
6. `crates/fo3_viewer/src/app/update.rs` — item 2 (prompt_text call site)

### Per-item state
- **Items 4+5 (.lip F-1/F-2): DONE.** Code pushed + hash-verified; fo3_render suite green (42 passed, 1 ignored). PHASE11A-STATUS.md has the dated F-1/F-2 correction note appended.
- **Item 1 (speech formula): code DONE, one test assertion still red.** Proven byte-exact (FUN_00585330 + call sites FUN_006c8990/FUN_0063e3f0 + FUN_00565d50 difficulty + FUN_005853d0 failure disposition; constants measured from the exe). Last full fo3_viewer run: 39 passed / 1 failed. The failure was root-caused in two steps: (a) gmst_map keys are UPPERCASE-normalized (fo3_esm reader::read_gmst_map) — fixed in gmst_f32, after which the difficulty assertions (10/40/55/70/80) PASS; (b) the remaining red assertion is the test's own wrong assumption that fSpeechChallengeSpeechBase / fSpeechChallengeMultiplier have NO ESM records — the real gmst_map DOES contain FSPEECHCHALLENGESPEECHBASE. Its VALUE is still unmeasured: a probe version of the test (PROBE printlns) is prepared in `~/workspace/openfallout3/p12-6-scratch/interact.rs` but was **never pushed** (its scp failed during the ~14:0x–14:2x proxy outage; the PC copy is still the clean gmst-fixed version above).
- **Item 2 (S10 prompt bands): code DONE, suites partially verified.** Chain proven (ActivatePrompt → FUN_004e7630 → FUN_0041ccc0; fLeveledLockMult = 1.5 from the exe @ 0x00F47CC4; bands 0/25/50/75/100). fo3_ui suites green (34+1+2 passed). The viewer's new prompt-band tests compiled and the suite ran, but the final all-green confirmation for fo3_viewer is still owed (it was blocked behind item 1's red test in the same binary run).
- **Item 3 (classify): arbitration COMPLETE, code touch NOT applied.** Verdict: the 10a rule stands and is now exe-proven for every flag combo that occurs in real data — ActorValueOwner vtable slot5/slot6 = Temporary/Damage channels (named header + FUN_006f6120's methods[5] use); FUN_006b6f50 + FUN_0076d7a0 prove MGEF bit 0x2 (Recover) is the temporary-modifier-pool membership marker (player modifiers[73] kept only while such an effect is active); Detrimental = sign flip inside the pool; damage channel written by FUN_006fac20 / FUN_006f6120; update loop FUN_006b8190 → FUN_006a27e0. Not isolated (stated plainly): the archetype-0 ActiveEffect subclass's own Start/Update body. Prepared but NOT applied to the clone: the classify() doc-comment update (`~/workspace/openfallout3/p12-6-scratch/effects_vm_copy.rs`, edited against the VM p10a copy — must diff against the clone's effects.rs before applying) and the full-population census test (`~/workspace/openfallout3/p12-6-scratch/item3/census_test.rs.snippet`, for crates/fo3_esm/tests/real_effects_test.rs). The census has NOT run; if it finds combos 3/4/5/7 present, those branches need arbitration before the doc wording is finalized. PHASE10A-STATUS.md correction note still owed (after the census).

### Remaining steps, in order (resume from here when the stand-down lifts)
1. Push the probe interact.rs from VM scratch → run `cargo test -p fo3_viewer --bin fo3_viewer real_data_gmst_resolution -- --nocapture` → read the two PROBE values (fSpeechChallengeSpeechBase / fSpeechChallengeMultiplier in the real gmst_map) → rewrite the test's final assertions to the measured truth (drop the absence claims; assert resolved values) → push final interact.rs → re-run the speech tests (expect all green) and the full fo3_viewer suite.
2. Fetch the clone's `crates/fo3_esm/src/effects.rs` and `crates/fo3_esm/tests/real_effects_test.rs`; diff against the VM p10a copies; apply the doc edit + append the census test; run the fo3_esm real-data tests; arbitrate any unexpected census combos if they appear.
3. Full workspace `cargo test` on the PC — must be green.
4. Local commits on port/p12-seams, one per item (lip / speech / prompt bands / classify docs+census). NO push.
5. Append the PHASE10A-STATUS.md correction note; fold this stop-state record into the final per-item report.

### Named residual seams (unchanged)
Headerless .lip path unimplemented (no real file uses it); FUN_004ebfc0's exact referent for the lock context level (player-level fallback used; port context level = 1, matching the VM GetLevel stub); NPC disposition computation (factions/karma) unmodelled — speech uses the script layer's per-speaker disposition store, default 50.0; speech win XP (FUN_005a3a70) unimplemented (no player progression in the port); the archetype-0 ActiveEffect subclass body (item 3, above).

Full finisher working record: `~/workspace/openfallout3/p12-6-scratch/P12-6-FINISHER-STATUS-DRAFT.md`.

## LIGHT-MODE RESUME (2026-12-04 ~14:4x–15:0x JST, owner gaming: coding + differential investigation only, NO builds/tests run)

Owner's conditions: coding and differential investigation OK; no heavy tests/builds; PC must not be loaded; nothing on screen. All work below is VM-side analysis + file transfers + git reads. **No cargo/Ghidra was run. No commits made.**

### Item 1 — GMST values MEASURED from raw data; test + docs fixed in the clone
Structural parse of the raw bytes of all 6 ESMs (copied to VM scratch `p12-6-scratch/esm/`, parser `p12-6-scratch/measure_gmst.py`):
- **FSPEECHCHALLENGESPEECHBASE: ABSENT from all 6 ESMs.** Fallout3.esm carries 530 GMST records, BrokenSteel 31, the other four DLCs none; merged total 561 keys — exactly the port reader's gmst_map size (cross-validated against the PLAYERCAM lane's GMSTALL dump, which also shows the key absent and agrees on every speech value).
- **FSPEECHCHALLENGEMULTIPLIER: PRESENT in Fallout3.esm, DATA = f32 2.0**, no DLC override.
- All other speech GMSTs re-measured and unchanged: DispBase 30, DispMult 1, FailureBase 5, FailureMult 20, AutoThreshold 0.9, difficulties 10/40/55/70/80.

Consequences:
- The one red assertion was `s.speech_mult == 1.0` — the resolved value is **2.0**. (`speech_base == 50.0` passes: no record → exe default.)
- **Corrections to the stop-state record above:** (a) "the real gmst_map DOES contain FSPEECHCHALLENGESPEECHBASE" was wrong — it contains FSPEECHCHALLENGEMULTIPLIER; (b) the probe interact.rs WAS the clone's content after all (fetched copy is byte-identical to the VM scratch probe version, PROBE lines included; the recorded sha 96B697E3 does not match the fetched file). PHASE11A-STATUS.md line 52 was likewise wrong about the Multiplier — a dated correction note is appended there, and to the finisher draft.
- Fix applied to the clone's `crates/fo3_viewer/src/action/interact.rs` (now sha256 bac596d2…): PROBE printlns removed; real-data test asserts SpeechBase absent + speech_base 50.0 + **speech_mult 2.0**; `esm_settings()` speech_mult 1.0 → 2.0 and the two dependent formula-listing expectations recomputed (**85 → 48**, **7 → 0**; the 54 and 100 cases are multiplier-independent and unchanged); the SpeechSettings doc comment corrected. **Unverified — no build has run.**

### Item 3 — doc edit + census test APPLIED to the clone
- Fetched the clone's `crates/fo3_esm/src/effects.rs` and `crates/fo3_esm/tests/real_effects_test.rs`; diff vs the prepared VM copies showed exactly one substantive difference (the classify() doc block) plus CRLF/LF. Applied preserving CRLF:
  - `effects.rs`: +13 doc lines on classify() (sha256 42c72916…). Result is identical to the finisher's prepared copy modulo line endings.
  - `real_effects_test.rs`: census test `classify_flag_combination_census` appended (+49 lines, sha256 9fc4b4d1…). Its API use was checked against the tree (LoadOrder::discover, EsmMasterContext::load_from_load_order, magic_effect_map, MGEF data.flags/archetype all exist).
- **The census has NOT run** (needs a build). If it finds flag combos 3/4/5/7 present, those branches need arbitration before the classify doc wording is final — the doc comment currently asserts the 0/1/2/6-only population, so a census failure means the doc edit must be revisited, not just the test.

### Clone state now
8 modified files, **zero commits**: the stop state's six + `crates/fo3_esm/src/effects.rs` + `crates/fo3_esm/tests/real_effects_test.rs`.

### Commands owed (run in this order when the build window opens; NO push anywhere)
1. `cargo test -p fo3_esm --test real_effects_test` — census + all real-data effects tests. On a census failure (combos 3/4/5/7 present): stop, arbitrate those branches from the binary, revisit the classify() doc wording before proceeding.
2. `cargo test -p fo3_viewer --bin fo3_viewer speech_formula_tests` and the full `cargo test -p fo3_viewer` suite — expect all green now (speech fix + item 2's owed all-green confirmation ride on this).
3. `cargo test --workspace` — must be green.
4. Local commits on port/p12-seams, one per item: lip (4+5) / speech (1) / prompt bands (2) / classify docs+census (3). NO push.
5. Append the PHASE10A-STATUS.md correction note (classify arbitration) — after the census result is known.
- RETIRED: the old resume step 1 (push probe interact.rs → run → read PROBE values) is no longer needed; the values were measured from the raw ESM bytes VM-side and the probe lines are already removed from the clone.

## HEAVY-MODE VERIFICATION FINISHER (2026-12-04 ~18:4x JST —)

Build window open (cap 2 lanes project-wide; P12-5 verification is the other lane). CARGO_BUILD_JOBS=6, windowless, sequential.

- Pre-flight: clone verified on PC — branch `port/p12-seams` @ 710d30f, exactly the 8 recorded modified files, zero commits. Matches the light-mode record.
- Note: first launch attempt failed instantly on a cmd `set CARGO_BUILD_JOBS=6 ` trailing-space parse error (no build ran); relaunched with quoted `set "CARGO_BUILD_JOBS=6"`.
- [x] Step 1: `cargo test -p fo3_esm --test real_effects_test` — **CENSUS GATE FAILED → LANE STOPPED** (see below)
- [ ] Step 2: `cargo test -p fo3_viewer` — NOT RUN (stopped at the step-1 gate, per brief)
- [ ] Step 3: `cargo test --workspace` — NOT RUN
- [ ] Step 4: per-item local commits + PHASE10A-STATUS.md correction note — NOT DONE

### ⛔ STOP — census contradicts the classify() doc's population claim (2026-12-04 ~18:5x JST)

`cargo test -p fo3_esm --test real_effects_test`: **8 passed / 1 failed**. All failures are the one test `classify_flag_combination_census` (real_effects_test.rs:455):

```
unproven MGEF flag combos present: H/R/D combos [10, 0, 51, 0, 0, 21, 40, 1] over 123 archetype-0 MGEFs
```

Index = `flags & 0x7` (bit0 Hostile 0x1 / bit1 Recover 0x2 / bit2 Detrimental 0x4), merged load order, archetype-0 MGEFs only, total 123:

| combo | meaning | count | status |
|---|---|---|---|
| 0 | none | 10 | proven form |
| 1 | Hostile | **0** | proven form claimed, but does not occur |
| 2 | Recover | 51 | proven form |
| 3 | Hostile+Recover | 0 | absent, as asserted |
| 4 | Detrimental | 0 | absent, as asserted |
| 5 | Hostile+Detrimental | **21** | **PRESENT — unproven** |
| 6 | Recover+Detrimental | 40 | proven form |
| 7 | Hostile+Recover+Detrimental | **1** | **PRESENT — unproven** |

The classify() doc comment applied in the light-mode resume asserts the population is only the 4 proven forms (0/1/2/6) — real data contradicts it: combos **5 (21 MGEFs)** and **7 (1 MGEF)** exist. Per the brief's gate rule the lane stopped here: no doc tweak, no further steps, no commits. The clone is untouched (still the same 8 modified files, zero commits; run log moved to `A:\Project\openfo3-re\staging\p12-6-test1.log`).

What arbitration must decide: the original's channel/sign treatment for Hostile+Detrimental (combo 5) and Hostile+Recover+Detrimental (combo 7). Current port code (effects.rs classify(), ~line 123): HOSTILE is tested first, so both 5 and 7 take the Hostile branch — whether the original does the same for these combos is exactly what is unproven (the FUN_006b6f50/FUN_0076d7a0 Recover-pool proof and the FUN_006fac20/FUN_006f6120 damage-channel proof did not cover a Hostile+Detrimental combination). Secondary observation: combo 1 (pure Hostile) does not occur at all in the archetype-0 population, so the census test's second assert (`combos[1] > 0`) would also fail once the first is addressed — the "proven forms" list itself needs revisiting against the measured population after arbitration.

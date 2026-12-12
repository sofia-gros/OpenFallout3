# S2-REHOME-GDE-GFG-FIX — STATUS — COMPLETE

**COMMIT: 688c04f (on port/s2-w35, stacked on 57c1c11 GH-IMPL cap; local only, no push)**
Full: 688c04f — "STEP2 REHOME-GDE-GFG-FIX: line 277 type-104 payload_dword_mut arm words[3] to words[0] (canon 0x40aa10 returns entry+0xC = TimedValue.value); covering test plant/readback made entry-relative" — 1 file, +20/−10.
**VERIFY: cargo check clean (pre-existing warnings only); cargo test -p fo3_gamebryo_core = 82 passed / 0 failed (baseline 82 = 69 @49fef2a + GH-IMPL's 13), incl. every_field_ref_points_at_payload_dword_zero ok.**

Lane: S2-REHOME-GDE-GFG-FIX (PC-side via ssh-pc.sh, windowless)
Started: 2026-12-05 16:41 JST
Task: fix ONE element error from RA-REHOME-GDE-GFG — ledger-S001 line 277 (type 104, ExtraTimedValue): payload_dword_mut arm indexes words[3] (entry+0x18) instead of words[0] (entry+0xC). Also check sibling payload_dword_at type-104 arm. Fix covering test to be ENTRY-relative (fails under words[3]).

## Stages
- [x] Stage 0: early status written; RA S5/G-D FAIL section read in full
- [x] Stage 1: w35 CLEAN, HEAD = 57c1c11 (GH-IMPL's G-H commit already landed on 49fef2a — no wait needed; fix stacks on 57c1c11; baseline = 82 tests expected)
- [x] Stage 2: read extra_data.rs type-104 arms (mut + read-back) + covering test
- [x] Stage 3: fix applied to local byte-verified copy (LF-normalized hash == PC HEAD blob fc9b731d after CR strip; working tree is CRLF)
- [x] Stage 4: telemetry + process check, cargo check + cargo test -p fo3_gamebryo_core — DONE (see below)
- [x] Stage 5: commit 688c04f recorded immediately; tree clean after commit

## Sibling read-back arm finding (task item 3)
`payload_dword_at` has NO ExtraTimedValue arm at all (full match read: type 104 falls to `_ => None`) — so there is no words[3] read-back arm in the projection to fix. The only type-104 readback of the getter's word in the batch is inside the covering test, which used `TimedValueData::field_at_0c()`. Verified against the RA record: `field_at_0c()` = words[3] is payload-relative BY DEFINITION (payload offset 0xC = entry+0x18 = TimedValue.unk0C) and is correct as an accessor for that word — RA explicitly does not fault it. The conflation existed only in (a) the payload_dword_mut arm and (b) the test's use of field_at_0c as the readback for an entry-relative accessor. Fix corrects both; field_at_0c itself untouched. No other production reader uses words[3]/field_at_0c (grep: only the def + the test).

## Fix diff (local, pre-push — 6 hunks, one file)
1. payload_dword_mut ExtraTimedValue arm: `&mut v.timed.words[3]` → `&mut v.timed.words[0]`.
2. TimedValueData struct doc: rewritten to state the entry-relative basis (getter's entry+0xC = payload words[0]; payload-relative 0xC = words[3] = entry+0x18, a different word).
3. planted_entry doc: same entry-relative correction for the type-104 clause.
4. Test plant for type 104: words [d1,d1,d1,d0] → [d0,d1,d1,d1] (d0 now at words[0] = entry+0xC).
5. Test readback for type 104: field_at_0c() → words[0], with an entry-relative comment. Under the old words[3] arm the test now FAILS at the first assert (*slot would read d1=0x3333_4444 ≠ planted d0=0x1111_2222).
6. Neighbour-untouched asserts for type 104: words[0..2] → words[1..3] == d1 (words[0] is now the written word, covered by the readback assert).

## Log
- 16:41 JST: lane started. RA verdict: 31/32 PASS, line 277 FAIL — arm returns &mut timed.words[3]; canon 0x40aa10 returns entry+0xC = TimedValue.value = words[0].
- w35 state at start: clean, HEAD 57c1c11 (GH-IMPL landed), branch port/s2-w35.
- Pre-write process check: a `cargo check -p fo3_gamebryo_core` is in flight under a snapshot script (A:\Project\openfo3-re\staging\s2snap-w35-batch-rehome-gde-gfg.ps1) + a `cargo build --release -p fo3_viewer` elsewhere. WAITED for all cargo/rustc to finish before overwriting extra_data.rs, so its result is not tainted by a mid-run source change. Tree re-verified clean @57c1c11 immediately before the write and immediately before the commit; no cargo/rustc running at either point.
- Telemetry before verify run: RAM free 20.6 / 31.9 GB; A: free 97.5 GB; C: free 30.9 GB (above the 30 GB floor; nothing build-related written to C: — target dir A:\tmp\s2t-w35); GPU temp ~37.
- Verify run (CARGO_TARGET_DIR=A:\tmp\s2t-w35, CARGO_BUILD_JOBS=2, quoted set): cargo check -p fo3_gamebryo_core Finished (warnings all pre-existing: fo3_esm unused import/mut, geometry.rs unused assignment, slotmap unused dep — none in extra_data.rs). cargo test -p fo3_gamebryo_core: **82 passed; 0 failed** (+0 doc-tests). Baseline applied: **82** (GH-IMPL's 57c1c11 cap), not 69. Log evidence: A:\tmp\s2fix-check.log, A:\tmp\s2fix-test.log on the PC.
- COMMITTED: 688c04f on port/s2-w35 (see header). No ledger edits, no flips — line 277's re-point awaits the scoped RA re-audit of this fix, per the brief.

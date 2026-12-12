# S2-BATCH-REHOME-BESPOKE-5-XD — STATUS (PC snapshot build/test + basis re-point record, NO ledger edits, NO code changes)

Lane: S2-BATCH-REHOME-BESPOKE-5-XD (PC re-point batch lane, OpenFallout3 STEP 2)
Scope: verify REHOME-BESPOKE-5-XD slice on a snapshot and record the basis move for ONE row. NO ledger edits, NO code changes in this lane.

## Row
- ledger-S001 line 590, VA 0x00412360 — already 合格 (flipped on the w27 basis); this batch re-points its basis to the int6 lineage.

## Evidence on record
- Slice commit 2dd77e6a070cf041de74f89da0e50ab5210eedd3 on branch port/s2-w54 (worktree A:\Project\openfo3-s2-w54; base int6 @ 2b5a302 lineage).
- RA-REHOME-BESPOKE-5-XD: PASS (L590 0x00412360 re-home element-identical; S2-RA-REHOME-BESPOKE-5-XD-STATUS.md).
- CK-REHOME-BESPOKE-5-XD: PASS.
- New test named in RA record: `field_for_type_113_defaults_to_zero` (in pre-existing `rehome_bespoke_xd_tests` module).

## TRIPWIRE
Snapshot cargo test -p fo3_gamebryo_core must report EXACTLY 279 passed / 0 failed, and the test-name list must include `field_for_type_113_defaults_to_zero`. Any other count or missing name = stale binary — STOP, do not re-point.

## UNPROVEN-MARKER GATE — PASS
Grep of RA record (S2-RA-REHOME-BESPOKE-5-XD-STATUS.md) for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named — 0 hits (grep exit 1).
- RA contains "Modelling note (non-blocking, pre-landed)" re canon +0xC dword as u32 handle, and "inherited seam disclosure (RA-B5 (a): callee 0x40a4c0 itself) remains NON-BLOCKING, re-judged against int6's get_by_type body" — neither matches a gate marker term, and both are explicitly judged NON-BLOCKING with reasons in the RA record. Gate-marker summary in RA: "Disclosures: lookup-seam (a) NON-BLOCKING as re-judged in §3; no new disclosures."
- No blocking marker attaches to L590. Gate passes.

## LEDGER VERIFICATION (VM-side, read-only awk) — PASS
- ledger file: ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv
- Line 590: field 1 = 0x00412360, field 5 = 合格 ✓ (8 fields total).

## SNAPSHOT BUILD/TEST (PC, Improvement #20 protocol)
- Script staged in A:\Project\openfo3-re\staging\s2-rhb5xd-run.ps1 (SHA256 45337624fa62a553f793c51854da98956983b3500f83cf77df64ef10f269f685, verified PC==local), windowless via ssh-pc.sh.
- Pre-run: w54 HEAD == 2dd77e6a070cf041de74f89da0e50ab5210eedd3, clean tree (porcelain 0 lines); lane lock A:\tmp\s2snap-w54.lock-rhb5xd created for the run and removed on completion.
- Telemetry pre: RAM free 22,640 MB, A: 76.2 GB free, C: 32.5 GB free (both >= 30 GB floors), GPU 44 C / 6% util / 1105 MiB.
- Snapshot: `git -c core.autocrlf=false archive -o A:\tmp\s2snap-w54.tar` FILE-form of 2dd77e6 (15,247,360 bytes) -> extracted to A:\tmp\s2snap-w54 (456 files), target A:\tmp\s2t-snap-w54; ALL extracted file mtimes reset to now after extraction (stale-binary tripwire).
- Telemetry mid (after extraction, before cargo): RAM free 22,374 MB, A: 76.1 GB free, C: 32.5 GB free, GPU 44 C / 7% util / 1105 MiB.
- cargo test -p fo3_gamebryo_core (CARGO_BUILD_JOBS=2, cargo C:\Users\metal\.cargo\bin\cargo.exe): exit 0.
- Telemetry post: RAM free 22,888 MB, A: 75.5 GB free, C: 32.5 GB free, GPU 44 C / 6% util / 1105 MiB. HEAD after == 2dd77e6, lock removed.

## TRIPWIRE — PASS
- **279 passed / 0 failed** exactly (log A:\tmp\s2t-snap-w54-test.log on PC; local run output saved in step2-scratch-batch-rhb5xd/run-output.txt).
- New test present and ok in the test-name list: `extra_data::rehome_bespoke_xd_tests::field_for_type_113_defaults_to_zero ... ok` — the slice's new test named in the RA record (§5). Not a stale binary.

## BASIS MOVE RECORD (re-point)
- Row: ledger-S001 line 590, VA 0x00412360.
- Basis moves: **w27 lineage -> int6 lineage @ 2dd77e6a070cf041de74f89da0e50ab5210eedd3** (branch port/s2-w54, base int6 @ 2b5a302 lineage).
- Evidence chain: S2-RA-REHOME-BESPOKE-5-XD-STATUS.md (RA PASS, element-identical, route A) + CK-REHOME-BESPOKE-5-XD PASS (per brief) + this batch status (PC snapshot build/test PASS, tripwire 279/0 with new test name present).
- NO ledger edits were made by this lane. Coordinator updates the re-pointed total (426 -> 427) from this report.

## Stage log
- [x] Stage 0: status file written FIRST; RA record read; unproven-marker gate PASS; ledger L590 field5=合格 verified.
- [x] Stage 1: PC snapshot build/test PASS (279/0, tripwire satisfied); HEAD stability re-verified; lock removed.
- [x] Stage 2: basis-move record written above. DONE — PASS.
- Flags: none. No tool result was flagged. (One ssh call's `head` cmd builtin error was a shell-syntax miss on my part, re-run via PowerShell; no project output was flagged.)

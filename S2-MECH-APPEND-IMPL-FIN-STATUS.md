# S2-MECH-APPEND-IMPL-FIN — STATUS: PC-DOWN-BLOCKED (PARKED)

Updated 2026-12-06 08:35 JST per coordinator update. Owner's PC crashed a
second time and is unreachable; new owner rule (2026-12-06): while the owner
is gaming, ALL PC builds/tests are banned, light ones included. All PC/SSH
attempts by this lane are STOPPED, no retries. The w121 landing is PARKED
and will be done in a later PC-window sync batch.

**PC-side steps are NOT verified.** PC-side actions were attempted before
the second crash (worktree check, file transfer, test runs were in flight),
but per coordinator instruction NONE of them count as verified — the
finisher must redo/re-verify every PC step from the checklist below,
including re-checking whether any transferred files actually landed intact
in the worktree (hash-compare against the VM files below; re-transfer if
they differ or are absent). No commit is known to exist; assume none.

## VM-verified draft state (complete, ready to land)

- Binary re-verification (prior lane, VM-side): **59/59 APPEND rows PASS,
  zero rejects**; +2 substrate rows (copy 0x847b50 ledger-G070, ctor
  0x7bb010 ledger-G068). Details: S2-MECH-APPEND-IMPL-STATUS.md,
  step2-scratch-mech-append-impl/verify.py + verified_rows.json.
- Binding spec: step2-scratch-mech-append-prep/SPEC.md (substrate slice A;
  slices B 27 / C 29 / D 3; ~202 tests).
- Original draft (LF): ~/workspace/openfallout3/step2-scratch-mech-append-impl/viewer_string_appends.rs
  — 3,672 lines, 202 #[test], sha256 44cf0780ab7605677ed5fdd47fe77756a209fa3e73b61d8c7026a02940254fa6
- **Finisher-ready install files** (VM, in
  ~/workspace/openfallout3/step2-scratch-mech-append-impl-fin/):
  - `viewer_string_appends.rs` — CRLF-converted to repo convention, WITH
    one documented test correction (below). 3,672 lines, 202 #[test],
    sha256 1b2bcf425307961e7a25725dad3701aefe09b27b6ad84fe5deb78fe7790980aa
  - `lib.rs` — base lib.rs (sha256 of base a52204f70b2c0d9185390b47fadd07ff05e5c5416195800fee2401caca8f2afa)
    plus one appended line `pub mod viewer_string_appends;` (CRLF).
    sha256 0ebfc785b00d30165b3d86747c4148e1cc0a6c7a9d7628f9513ac90140fd2df7
- Placement (authoritative, from the draft + prior lane checklist — NOT
  fo3_viewer): single module in **fo3_gamebryo_core**:
  `crates/fo3_gamebryo_core/src/viewer_string_appends.rs`, registered in
  that crate's lib.rs. The draft imports `crate::rtti_objects::*`, which
  only exists in fo3_gamebryo_core.

## Documented test correction in the finisher-ready file (VM-side analysis)

Draft test `set_size_shrink_counts_only_non_null_removed` asserted
non_null_count==2 after set_size(2) removed a NON-null element. That
contradicts the binary SetSize 0x555790 semantics (VM-verified from
step2-scratch-mech-append-impl/helper_setsize_555790.txt: the loop nulls
elements [new, size) and adds -1 to the +0xc count per non-null element).
The implementation in the draft already matches the binary; only the test
was wrong. Correction applied in the finisher-ready file only: shrink to 1
(removing one null + one non-null), expecting count 2→1, size 1,
texts [Some("A")] — preserving the test's stated intent. No implementation
behaviour change. The finisher's scoped test run must confirm this test
passes; if it does not, stop and report rather than editing further.

## Remaining checklist for the finisher (in order, PC window only)

1. Re-verify worktree A:\Project\openfo3-s2-w121: HEAD ==
   61d20f1ddb983c29947de0c97a40e3cc354901a4, branch port/s2-w121, git
   identity sofia-gros <sofiagros4@gmail.com>, origin
   https://github.com/sofia-gros/OpenFallout3.git, tree clean apart from
   target-w121/ and any partially-transferred files from the crashed
   attempt. If the state is wrong, recreate via `git clone --local` from
   an on-disk sibling at 61d20f1 (never a network clone).
2. Redo the baseline: `cargo test -p fo3_gamebryo_core` with a private
   CARGO_TARGET_DIR=target-w121; record exact counts (expected baseline
   1013 passed / 0 failed — treat as UNVERIFIED until re-measured).
3. Install the two finisher-ready files from
   step2-scratch-mech-append-impl-fin/ (explicit scp paths only, options
   inline and quoted, never in a shell variable; never touch key
   material). SHA-256 verify both sides against the hashes above.
4. Scoped tests: `cargo test -p fo3_gamebryo_core` (expect baseline + 202
   new = 1215 passed / 0 failed if baseline re-measures at 1013) and
   `cargo test -p fo3_viewer`. Zero NEW warnings in the touched files
   (baseline warning counts for the crate were recorded pre-crash as
   lib 1 / lib-test 13 / manifest 1 — UNVERIFIED, re-measure).
5. Commit on port/s2-w121 (do NOT push). Record commit hash, file list,
   measured counts, warning count in this status file.
6. Do NOT edit ledgers or STEP2-STATUS.md.

## Rejects / commits
- Rejects: none (59/59 + 2 substrate VM-verified).
- Commits: none known. Landing PARKED — PC-DOWN-BLOCKED.

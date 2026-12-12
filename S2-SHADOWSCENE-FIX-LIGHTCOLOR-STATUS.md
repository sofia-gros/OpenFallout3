# S2-SHADOWSCENE-FIX-LIGHTCOLOR status — PC implementation lane (ONE proven element fix)

- Lane: S2-SHADOWSCENE-FIX-LIGHTCOLOR (PC, implementation; commit only — no ledger edits, no flips)
- Scope: exactly ONE element, proven MISMATCH by S2-RA-SHADOWSCENE-PEND:
  the port constant `DEFAULT_LIGHT_COLOR` in crates/fo3_render/src/shadow_scene.rs
  is `[1.0, 1.0, 1.0]`; the canon global it models is a zero-filled BSS
  NiColor read as (0.0, 0.0, 0.0) at every read site (exhaustive proof in
  S2-RA-SHADOWSCENE-PEND-STATUS.md). Fix: `[0.0, 0.0, 0.0]` + correct the
  constant's doc comment (drop the disproven "set by static
  initialisation" claim; state the global is BSS and reads as zero).
- Rows affected (flip later by RA+CK+batch chain, NOT this lane):
  ledger-G008 line 81 (ctor) and line 44 (sun assignment).
- Worktree: A:\Project\openfo3-s2-w25, branch port/s2-w25.
- Audited HEAD: 51dd050. Pre-edit verification of HEAD + clean tree +
  constant/use-site shape required before editing; STOP if shape differs.

## Result — DONE (fix commit only; rows flip later via RA+CK+batch)

- Worktree: A:\Project\openfo3-s2-w25, branch port/s2-w25.
- Pre-edit verification: HEAD = 51dd050cfc1da50dfbfec704657913e098949a75
  (exactly the audited HEAD), tree clean. Constant + both use sites in
  the audited shape: `DEFAULT_LIGHT_COLOR` defined at shadow_scene.rs:20
  as `[1.0, 1.0, 1.0]`, used at ctor lines 1823-1824 (ambient+diffuse)
  and sun-assignment lines 1908-1909 (ambient+diffuse). Doc comment
  carried the disproven "runtime value is set by static initialisation
  outside this unit" claim, as the RA record stated.
- Telemetry: pre-run RAM free 22.6/31.9 GB, A: 75.4 GB free, C: 32.5 GB
  free (both ≥ 30 GB floors), GPU 1105/8188 MiB, 6%. Mid-run RAM free
  21.7 GB, A: 73.7 GB, C: 32.5 GB.
- Baseline (stated expectation BEFORE running: 42/0/1, matching the
  on-record BATCH-25 count; post-fix expected identical unless a test
  pinned the wrong value): fo3_render `cargo test` at 51dd050 =
  **42 passed / 0 failed / 1 ignored** (41 unit + 1 integration +
  1 ignored doc-test).
- Stale-golden check: `git grep DEFAULT_LIGHT_COLOR` over all crates =
  5 hits, all in shadow_scene.rs (definition + 4 use sites); NO test
  references the constant, and no test failed post-fix — no
  stale-golden test existed, nothing was re-derived from port output.
- The fix (git diff, 1 file): constant `[1.0, 1.0, 1.0]` →
  `[0.0, 0.0, 0.0]`; doc comment now states the shared global lives in
  uninitialised storage and is never written, so it reads as zero on
  every use. No other change. Naming grep on the new text: no
  decompiler identifiers, no canon addresses.
- Post-fix: fo3_render `cargo test` = **42 passed / 0 failed /
  1 ignored** — identical to baseline and to the stated expectation.
- **Commit: a7794a5** on port/s2-w25 —
  "STEP2 S2-SHADOWSCENE-FIX-LIGHTCOLOR: default light colour to canon
  zero (00ae50f0, 00ae1460)", 1 file changed, 4 insertions(+),
  3 deletions(-). Tree clean after commit. Local commit only, no push.
- Rows carried by this commit (flip pending the scoped RA + CK +
  batch build/test chain, NOT this lane): ledger-G008 line 81
  (00ae50f0, ctor) and line 44 (00ae1460, sun assignment). No ledger
  TSV edited by this lane.

## Progress log
- Status file created first (EARLY-STATUS RULE). PC telemetry +
  HEAD/clean-tree verification passed; baseline run; edit applied
  (first pass changed the value, doc-comment pass needed an LF-tolerant
  match — file uses LF endings; final git diff verified as exactly the
  intended two-part change before testing); post-fix run; committed
  a7794a5 and recorded here immediately.

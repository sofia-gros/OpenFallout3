# S2-CK-N4C — compile check of slice N4-C commit ee9a7dc

- Started: 2026-12-06 05:52 JST — Finished: 2026-12-06 JST
- Target commit: ee9a7dc642d7a5924f81fe4e5ecd6fba3424d7b7
- Branch: port/s2-w101, parent b16892b ("Port N3-C Ni smart-pointer/interpolator destructors (5 rows)")
- Commit subject: "S2-F4-N4C: port BSScrapArray destructor bodies (5 rows)"
- PC worktree: A:\Project\openfo3-s2-w101
- Changed files: crates/fo3_gamebryo_core/src/bs_scrap_array_dtors.rs (new), crates/fo3_gamebryo_core/src/lib.rs (+1 line)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-n4c/ (logs: check-normal.log, check-tests.log)
- Note: git/build/test on this project's worktrees are pre-authorized (owner 2026-11-26 / 2026-12-04). No flagged-output stop occurred.

## VERDICT: PASS

## 1. PC worktree verification
- `git rev-parse HEAD` on PC = ee9a7dc642d7a5924f81fe4e5ecd6fba3424d7b7 ✓
- `git status --porcelain`: tracked tree clean; only untracked entry is `target-w101/` (build output dir, not part of the commit; the archive is built from the commit object so it is unaffected).

## 2. Archive + SHA-256
- Archive: `git archive --format=zip` of ee9a7dc → A:\tmp\ck-n4c-ee9a7dc.zip, transferred via scp (options inline/quoted) to VM scratch, transfer waited to full completion.
- PC SHA-256 (certutil):  5d8589725dde3987c88e053aff552aa2770d73d7b4acfad6719142856c216248
- VM SHA-256 (sha256sum): 5d8589725dde3987c88e053aff552aa2770d73d7b4acfad6719142856c216248
- MATCH ✓

## 3. Blob check
Commit git objects on PC (`git rev-parse ee9a7dc:<path>`):
- bs_scrap_array_dtors.rs: d06288710a16e00fe9bba92aaec7b7d5ff67e707
- lib.rs: 521e5b19f0ecb21a4e6d7c20d834fc5bb89ff442

Extracted snapshot files carry CRLF line endings (PC git archive eol conversion; raw `git hash-object` gives 48ab4c29… / e0667468…). LF-normalized `git hash-object --stdin`:
- bs_scrap_array_dtors.rs: d06288710a16e00fe9bba92aaec7b7d5ff67e707 ✓
- lib.rs: 521e5b19f0ecb21a4e6d7c20d834fc5bb89ff442 ✓
Both equal the commit's git objects. MATCH ✓

## 4. Build setup
- All extracted files' mtimes reset to NOW before building (stale-binary trap).
- VM: cargo/rustc 1.99.1, `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch.

## 5. cargo check -p fo3_gamebryo_core
- Normal form: exit 0, 0 errors.
- --tests form: exit 0, 0 errors.
- Warnings attributable to bs_scrap_array_dtors.rs or the lib.rs change: 0 in both forms.

Full warning list (all known pre-existing, exactly as expected):
Normal form:
- fo3_esm image_space.rs:32 — unused import `Read`
- fo3_esm dial.rs:471 — variable does not need to be mutable
- fo3_gamebryo_core geometry.rs:1072 — value assigned to `world` is never read
--tests form adds:
- fo3_gamebryo_core bs_simple_array_dtors.rs:1154 — unused variable `header`
- fo3_gamebryo_core bs_simple_array_dtors.rs:1158 — unused variable `header`
- fo3_gamebryo_core reserved_noops.rs:41 — function pointer comparisons do not produce meaningful results

No other warnings. PASS criterion met: 0 errors, 0 warnings attributable to the slice's files.

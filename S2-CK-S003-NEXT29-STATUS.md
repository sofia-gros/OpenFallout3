# S2-CK-S003-NEXT29 — VM cargo check for S003 slice NEXT29

- Lane: S2-CK-S003-NEXT29 (VM cargo-check, OpenFallout3 STEP 2)
- Started: 2026-12-05 11:43 JST
- Task: VM `cargo check -p fo3_esm` for S003 slice NEXT29
- Commit under test: a2d8eedfa9662c727c6265d645e0fa3ada3ed6ee (PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01)
- Implementation record: ~/workspace/openfallout3/S2-W3-S003-NEXT29-STATUS.md
- Scratch dir: ~/workspace/openfallout3/step2-scratch-ck-next29/
- Route: PC git archive named commit → single tar → scp one file → SHA-256 verify → extract → flock cargo check
- Status: DONE.
- Verdict: **PASS** — `cargo check -p fo3_esm` exit 0 for commit a2d8eedfa9662c727c6265d645e0fa3ada3ed6ee.

## Evidence chain
- PC: `git rev-parse a2d8eed…` on A:\Project\openfo3-s2-w01 confirmed the named commit ("S003 NEXT29: registry, entry-table, scaled-value and handler-state rows", parent = NEXT28 3fd6cc9).
- PC: `git archive --format=tar` of the NAMED commit a2d8eed (not HEAD) → A:\tmp\ck-next29.tar; PC SHA-256 = 45943ed7540cdade822c564d80b90a6166927c947d535fe595366f2fd72c8cde.
- scp of that ONE file (options inline+quoted) to scratch; VM SHA-256 = 45943ed7540cdade822c564d80b90a6166927c947d535fe595366f2fd72c8cde — match.
- Extraction: Python tarfile next()+extractfile() with per-member length checks — 407 files extracted, zero length mismatches.
- Cross-check: extracted crates/fo3_esm/src/tagged_holders.rs SHA-256 = d0b6794397a44009ac8471e6cd2c416df30fa6e4a3f223fb6719a6c2c8df566b — identical to the implementation lane's recorded transferred-file hash.
- Check run: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm`, VM toolchain cargo/rustc 1.99.1 (rustup toolchain bin on PATH). Finished dev profile in 25.23s, EXIT=0. Full log: step2-scratch-ck-next29/cargo-check.log.
- Warnings: only the 2 pre-existing ones (records/image_space.rs unused import `Read`; records/dial.rs unused `mut`) — the same two the implementation lane recorded; none from tagged_holders.rs.
- No flagged-output stops occurred. No ledgers or code edited by this lane.

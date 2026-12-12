# S2-CK-GEN-S001-BESPOKE-4-FIX — STATUS

- Lane: S2-CK-GEN-S001-BESPOKE-4-FIX (VM-side cargo-check)
- Date: 2026-12-05 19:33 JST
- **Verdict: PASS**

## Commit verified (PC, read-only via ssh-pc.sh, windowless)
- Full commit hash: a5219ef99f0f6ea9c94132e9f1c375b188b41188
- Parent: cbe269d475aa19905892b3a8413d149a7209702e (matches expected cbe269d)
- Branch: port/s2-w27
- PC worktree: A:\Project\openfo3-s2-w27
- Clean tree: yes (`git status --porcelain` empty)
- `git show --stat`: exactly 1 file — crates/fo3_gamebryo_core/src/flag_predicates.rs, 225 insertions / 6 deletions (231 lines changed)
- Commit subject: "Fix floats_approximately_equal to x87 extended-precision difference (BESPOKE-4 L205)"

## Archive transfer + blob verification
- Archive created on PC: `git -c core.autocrlf=false archive -o A:\tmp\s2ck-bespoke4fix.tar a5219ef99f0f6ea9c94132e9f1c375b188b41188` (FILE form, no pipeline)
- PC SHA-256 (certutil): 28a1e491196b333e55bcd62d78d6383d1fe8041fce701e4c8607e5e698168985
- VM SHA-256 after scp (single file, inline+quoted options, transfer waited to completion): 28a1e491196b333e55bcd62d78d6383d1fe8041fce701e4c8607e5e698168985 — MATCH
- Extraction: Python tarfile per-member route (next()/extractfile(), per-member length checks), 383 files extracted, no length mismatches
- Blob verification: flag_predicates.rs (139,644 bytes)
  - PC `git ls-tree` blob: b8e406fa783138baa7eeab49433bdea9c9f23bfa
  - VM computed git blob SHA-1: b8e406fa783138baa7eeab49433bdea9c9f23bfa — MATCH

## Cargo check (VM, flock rule)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain dir on PATH)
- **Exit code: 0**
- Duration: Finished dev profile in 17.75s
- Warnings: none at all in the log; zero warnings in the changed file (flag_predicates.rs not mentioned in any warning)
- Log: ~/workspace/openfallout3/step2-scratch-ck-bespoke4-fix/cargo-check.log

## Naming grep (changed file only)
- Decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2): none found
- Canon addresses in code/comments/tests: none found. Hex literals present are data/test values only (e.g. sentinel 0x80000000 in a doc comment at line 43, byte-swap test vectors 0x01020304 / 0xFFFFFFFF / 0xA0B0C0D0 at lines 3757–3768) — not canon addresses.

## Scratch
- ~/workspace/openfallout3/step2-scratch-ck-bespoke4-fix/ (tar, src/, target/, cargo-check.log)

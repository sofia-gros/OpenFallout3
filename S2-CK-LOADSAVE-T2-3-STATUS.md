# S2-CK-LOADSAVE-T2-3 — status

Lane: S2-CK-LOADSAVE-T2-3 (VM cargo check, independent reproduction)
Scope: commit afdd65c9ef14ae5535dee71e635083c8e32b882f on PC worktree A:\Project\openfo3-s2-w13 (fo3_nif, Load/SaveBinary Tier-2 slice 3)
Date: 2026-12-05 JST

## Verdict: CHECK-PASS

## Commit verified
- PC worktree HEAD (git rev-parse / git log -1): afdd65c9ef14ae5535dee71e635083c8e32b882f — matches the named commit exactly.
- Route: PC `git archive --format=tar` of the named commit → single tar A:\tmp\ck-loadsave-t2-3.tar → scp that one file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-loadsave-t2-3/ck-loadsave-t2-3.tar. Transfer completion waited for before extraction.
- PC SHA-256: DEEAA21BD2C89C69203A6B19FF331546343ECE4E84819273BF54487C31B0A131
- VM SHA-256: deeaa21bd2c89c69203a6b19ff331546343ece4e84819273bf54487c31b0a131 — MATCH (also matches the T2-3 lane's stated hash)
- Size: PC 10209280 bytes, VM 10209280 bytes — MATCH
- Extraction: Python tarfile.next()+extractfile() with per-member length checks — 441 members, all lengths verified, no failures.

## VM cargo run (flock rule)
- Toolchain: cargo 1.99.1 / rustc 1.99.1 from /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-loadsave-t2-3/target cargo check -p fo3_nif` then `cargo test -p fo3_nif` (same flock invocation, private target dir)
- cargo check -p fo3_nif: PASS (exit 0, Finished dev profile in 23.91s)
- cargo test -p fo3_nif: **50 passed / 0 failed** (exit 0); doc-tests 0 passed / 0 failed
- Log: ~/workspace/openfallout3/step2-scratch-ck-loadsave-t2-3/cargo.log

## Count comparison
- Parent baseline (b893cd4, T2-2): 47 passed / 0 failed
- T2-3 lane's stated VM result (S2-W-LOADSAVE-T2-3-STATUS.md): 50 passed / 0 failed; doc-tests 0/0
- This independent run: 50 passed / 0 failed; doc-tests 0/0 — **EXACT MATCH, no mismatch**
- Not a stale-binary signature: count is 50, not the parent baseline 47. The 3 new tests are present and passing in the output: boolean_key_load_reads_time_then_value_byte, psys_collider_load_reads_fields_then_three_epilogues, psys_sphere_emitter_load_reads_bound_radius_after_volume_chain; spec-table test spec_table_covers_forty_nine_rows_with_unique_entries also passes.

## Notes
- No ledger edits, no code edits, no PC builds performed by this lane (PC used only for git archive + hash/size).
- No flagged tool results encountered.

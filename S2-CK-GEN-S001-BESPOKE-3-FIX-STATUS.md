# S2-CK-GEN-S001-BESPOKE-3-FIX — STATUS

Lane: S2-CK-GEN-S001-BESPOKE-3-FIX (VM-side cargo-check, read-only; NO code changes, NO ledger edits)
Target: BESPOKE-3-FIX commit cd751222272107a6ba0991eb54b8e52f7a3a563f on branch port/s2-w27
  (PC worktree A:\Project\openfo3-s2-w27; parent da5c94a)
Claimed change only: crates/fo3_gamebryo_core/src/extra_data.rs, +9/−3
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-bespoke-3-fix/

PASS requires: cargo check -p fo3_gamebryo_core exit 0, 0 warnings in the changed file,
and the changed file's git blob SHA-1 (PC `git ls-tree cd75122`) matching the extracted copy checked.

## Stages
- [x] PC HEAD / ls-tree / diff stat verification: HEAD=cd751222272107a6ba0991eb54b8e52f7a3a563f, branch port/s2-w27, clean tree; `git show --stat` = 1 file, +9/−3 extra_data.rs only. ls-tree blob = adf4ab8044446c496eb216c6666499741e6e505d
- [x] git archive (FILE form `git archive -o A:/tmp/ck-bespoke3fix-cd75122.tar cd75122`) -> scp (options inline+quoted, exit 0, waited to completion, 10,752,000 bytes) -> SHA-256 PC==VM = 795ed0be73de6a4a4fddd07d5c015dc4d658f1fea1ef305d313a615507595325 MATCH
- [x] Extraction: tarfile.next()+extractfile(), per-member length checks, 64 KiB chunks; 383 files OK. extra_data.rs LF-normalized blob SHA-1 = adf4ab8044446c496eb216c6666499741e6e505d MATCH (raw CRLF hash eb2356512cd58f78a68f8da44632aee393ad06a0, LF length 313582)
- [x] VM cargo check: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core` — exit 0, Finished dev profile in 15.86 s, fo3_gamebryo_core checked. Warnings: 0 total (grep -ci warning = 0), 0 in changed file (extra_data.rs not mentioned in log). Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-bespoke-3-fix/cargo-check.log

## Verdict: PASS
- cargo check -p fo3_gamebryo_core exit 0
- 0 warnings total, 0 warnings in changed file extra_data.rs
- Blob SHA-1 match: extracted extra_data.rs LF-normalized adf4ab8044446c496eb216c6666499741e6e505d == PC `git ls-tree cd75122` adf4ab8044446c496eb216c6666499741e6e505d
- Archive SHA-256 PC==VM: 795ed0be73de6a4a4fddd07d5c015dc4d658f1fea1ef305d313a615507595325
- No code changes, no ledger edits by this lane. Read-only verification only.

# S2-CK-REHOME-GBGC — VM cargo-check pre-check

- Lane: S2-CK-REHOME-GBGC
- Commit: 788657548576c70451d1758ffe02f5c80d503638
- Branch: port/s2-w34
- Crate: fo3_gamebryo_core
- PC repo: A:\Project\openfo3-s2-w34
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-gbgc/
- Date: 2026-12-05 (JST)
- **RESULT: PASS** — cargo check exit 0. No warnings in the changed file extra_data.rs; the only in-crate warning is in the UNCHANGED file geometry.rs (pre-existing, same as the preceding GA CK run); see Warnings.

## Identity proof
- PC `git log -1` for the named commit: `788657548576c70451d1758ffe02f5c80d503638 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51 STEP2 REHOME-GBGC: G-B lookups/removals + G-C ctors on int6 ExtraData model` — parent 2a18c2c matches the impl lane's stated base.
- PC `git show --stat`: `crates/fo3_gamebryo_core/src/extra_data.rs | 926`, 1 file changed, 926 insertions(+) — matches impl lane's +926/−0.
- PC `git archive --format=tar` of the NAMED commit 788657548576c70451d1758ffe02f5c80d503638 (not HEAD) → A:\tmp\ck-rehome-gbgc-7886575.tar
  - PC SHA-256: 1aa8f3b933eba20261299ce7c930981409ac10c82907866da4dfc5bb2d6649b4
  - PC size: 14,929,920 bytes
- scp of that ONE file to VM scratch (options inline+quoted, single transfer waited to full completion): 
  - VM SHA-256: 1aa8f3b933eba20261299ce7c930981409ac10c82907866da4dfc5bb2d6649b4 — **== PC, MATCH**
  - VM size: 14,929,920 bytes — MATCH
- Extraction: Python tarfile member iteration (`next()` + `extractfile()` with per-member length checks): 506 members, 442 files, 14,548,248 file bytes, every member length verified.
- Cross-proof vs `git ls-tree 7886575…`:
  - ls-tree blob for crates/fo3_gamebryo_core/src/extra_data.rs: `c5bd7458c3345f83e058dd29fd4cdb1c26dee593`
  - Extracted file (240,968 bytes, contains CRLF as archived from Windows): LF-normalized git blob SHA-1 = `c5bd7458c3345f83e058dd29fd4cdb1c26dee593` — **EXACT MATCH**

## Check result
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`, run in the extracted tree.
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27), rustc 1.99.1 (58cf8f9c3 2026-10-13), invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin.
- **Exit code: 0 (PASS)**
- cargo's own reported build time 35.83 s (fresh lockfile resolution; the archive carries no Cargo.lock).
- Full log: ~/workspace/openfallout3/step2-scratch-ck-rehome-gbgc/cargo-check.log

## Warnings
- Dependency crate fo3_esm (checked as a dependency of fo3_gamebryo_core) — 2 warnings, both pre-existing in untouched files:
  1. `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32:29 (`use std::io::{self, Cursor, Read};`)
  2. `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471:13 (`let mut finish_response = …`)
- **In-crate (fo3_gamebryo_core) — 1 warning**, in geometry.rs, a file NOT changed by this commit (identical to the preceding S2-CK-REHOME-GA run), so pre-existing / not introduced by the changed file:
```
warning: value assigned to `world` is never read
   --> crates/fo3_gamebryo_core/src/geometry.rs:907:29
    |
907 |             let mut world = self.world_bound.unwrap();
    |                             ^^^^^^^^^^^^^^^^^^^^^^^^^ this value is reassigned later and never used
908 |             world = data_bound.transform(&world_transform);
    |             ---------------------------------------------- `world` is overwritten here before the previous value is read
    |
    = note: `#[warn(unused_assignments)]` (part of `#[warn(unused)]`) on by default

warning: `fo3_gamebryo_core` (lib) generated 1 warning
```
- **No warnings in crates/fo3_gamebryo_core/src/extra_data.rs (the changed file)** — the string `extra_data` does not appear anywhere in the check log.

## Scope notes
- VM-side only; no code changes, no ledger edits, no PC builds/tests (PC used only for git log/show/ls-tree/archive + file hash via the SSH helper, per owner pre-authorization). PC scoped tests at this commit were the impl lane's (extra_data filter 21/0); not re-run here.

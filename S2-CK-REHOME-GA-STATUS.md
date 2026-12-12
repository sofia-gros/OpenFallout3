# S2-CK-REHOME-GA — VM cargo-check pre-check

- Lane: S2-CK-REHOME-GA
- Commit: 36d8dce4bbf2477850ef6c9d2fa513740e1f10db
- Branch: port/s2-w33
- Crate: fo3_gamebryo_core
- PC repo: A:\Project\openfo3-s2-w33
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-ga/
- Date: 2026-12-05 (JST)
- **RESULT: PASS** — cargo check exit 0. One in-crate warning exists, in the UNCHANGED file geometry.rs (not in the changed extra_data.rs); see Warnings.

## Identity proof
- PC `git log -1`: `36d8dce4bbf2477850ef6c9d2fa513740e1f10db 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed Re-home the by-type field accessors onto the typed extra-data list` — parent 12498f1 matches expected.
- PC `git show --stat`: `crates/fo3_gamebryo_core/src/extra_data.rs | 796`, 1 file changed, 792 insertions(+), 4 deletions(-) — matches expected +792/−4.
- PC `git archive --format=tar` of the NAMED commit (not HEAD) → A:\tmp\ck-rehome-ga-36d8dce.tar
  - PC SHA-256: 638732d47eb80150dde52b53ad0821c1d33ee33fc618e6bf5d49c76649c94d0f
  - PC size: 14,837,760 bytes
  - A second PC-side archive (…-v2.tar) reproduced the identical hash/size, so the archive is deterministic.
- scp of that ONE file to VM scratch (options inline+quoted): completed first attempt, no truncation.
  - VM SHA-256: 638732d47eb80150dde52b53ad0821c1d33ee33fc618e6bf5d49c76649c94d0f — **== PC, MATCH**
  - VM size: 14,837,760 bytes — MATCH
- Extraction: Python tarfile member iteration (`next()` + `extractfile()` with per-member length checks): 503 members, 439 files, 14,459,126 file bytes, every member length verified.
  - Note: a single all-at-once `f.read()` raised `ReadError('unexpected end of data')` at crates/fo3_render/src/mesh.rs despite the verified hash; a raw 512-block tar parse of the same file is clean (504 headers, clean zero-block EOF) and chunked (64 KiB) reads via the same next()+extractfile() route extracted all 503 members with exact lengths. Recorded here; archive integrity is independently proven by the hash match + raw parse + blob proof below.
- Cross-proof vs `git ls-tree 36d8dce`:
  - ls-tree blob for crates/fo3_gamebryo_core/src/extra_data.rs: `56eb0039a483f922c869649ea708fe98fcb5e2b3`
  - Extracted file (197,744 bytes, contains CRLF as archived from Windows): LF-normalized git blob SHA-1 = `56eb0039a483f922c869649ea708fe98fcb5e2b3` — **EXACT MATCH**

## Check result
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`, run in the extracted tree.
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27), rustc 1.99.1 (58cf8f9c3 2026-10-13), invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin.
- **Exit code: 0 (PASS)**
- Duration: 127 s wall (includes crates.io index update + fresh lockfile resolution of 338 packages; the archive carries no Cargo.lock); cargo's own reported build time 34.62 s.
- Full log: ~/workspace/openfallout3/step2-scratch-ck-rehome-ga/cargo-check.log

## Warnings
- No manifest warnings in this run.
- Dependency crate fo3_esm (checked as a dependency of fo3_gamebryo_core) — 2 warnings:
  1. `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32:29 (`use std::io::{self, Cursor, Read};`)
  2. `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471:13 (`let mut finish_response = …`)
- **In-crate (fo3_gamebryo_core) — 1 warning, reported verbatim.** It is in geometry.rs, a file NOT changed by this commit (the commit touches only extra_data.rs, which produced no warnings), so it is not introduced by the changed file; it does differ from the "zero in-crate warnings" seen in prior CK runs of this lineage, so it is flagged here rather than silently passed:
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
- No warnings in crates/fo3_gamebryo_core/src/extra_data.rs (the changed file).

## Scope notes
- VM-side only; no code changes, no ledger edits, no PC builds (PC used only for git log/show/ls-tree/archive + file hash via the SSH helper, per owner pre-authorization).

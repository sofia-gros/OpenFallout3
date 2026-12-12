# S2-CK-REHOME-SL12 — VM cargo-check

- Lane: S2-CK-REHOME-SL12
- Scope: VM cargo-check ONLY for SL-1+SL-2 re-home implementation. No code changes, no flips, no ledger edits.
- Commit: eea9c8ece49f2f9cf33a3bfbca880c88b6435d36
- Branch: port/s2-w38 (stacked on 23d1ba9)
- Changed file (1): crates/fo3_gamebryo_core/src/extra_data.rs
- Crate: fo3_gamebryo_core
- PC repo: A:\Project\openfo3-s2-w38
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl12/
- Date: 2026-12-05 (JST)
- **RESULT: PASS** — cargo check exit 0. 0 warnings in the changed file extra_data.rs; 3 warnings total elsewhere (see Warnings).

## Stage log
- Early status written (scope + stage lines).
- PC git log/show/ls-tree verified; git archive -o of named commit; SHA-256 both sides matched; transfer waited to completion before extraction.
- Extraction via per-member tarfile route; blob-identity proof matched.
- flock cargo check run in extracted tree; exit 0.

## Identity proof
- PC `git log -1` for named commit: `eea9c8ece49f2f9cf33a3bfbca880c88b6435d36 23d1ba9abe8be21a817aeba10851441fa323796c STEP2 REHOME-SL12: SL-1 + SL-2 slices on int6 ExtraData model (39 rows)` — parent 23d1ba9 matches expected base.
- PC `git show --stat`: `crates/fo3_gamebryo_core/src/extra_data.rs | 1261`, 1 file changed, 1261 insertions(+) — matches impl record (+1261/-0).
- PC `git archive --format=tar -o A:\tmp\ck-rehome-sl12-eea9c8e.tar eea9c8ece49f2f9cf33a3bfbca880c88b6435d36` (file form via `git archive -o`, NOT a PowerShell pipeline):
  - PC SHA-256: 479f7b8053c8d2ef8f45bf44f2faef6e285ededde809c453c61786cbdd348c48
  - PC size: 15,165,440 bytes
- scp of that ONE file to VM scratch (options inline+quoted, never in a shell variable): completed, waited for full completion before extracting.
  - VM SHA-256: 479f7b8053c8d2ef8f45bf44f2faef6e285ededde809c453c61786cbdd348c48 — **== PC, MATCH**
  - VM size: 15,165,440 bytes — MATCH
- Extraction: Python tarfile member iteration (`next()` + `extractfile()` with per-member length checks, chunked 64 KiB reads): 516 members, 452 files, 14,780,168 file bytes, every member length verified.
- Blob-identity proof vs `git ls-tree eea9c8e`:
  - ls-tree blob for crates/fo3_gamebryo_core/src/extra_data.rs: `361efa518f92aff429c50a691e60022e14778bad`
  - Extracted file: 360,922 bytes raw (contains CRLF as archived from Windows); LF-normalized (CRLF->LF) git blob SHA-1 = `361efa518f92aff429c50a691e60022e14778bad` (352,907 bytes normalized) — **EXACT MATCH**

## Check result
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`, run in the extracted tree.
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27), rustc 1.99.1 (58cf8f9c3 2026-10-13), invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin.
- **Exit code: 0 (PASS)**
- Cargo reported: `Finished dev profile [unoptimized + debuginfo] target(s) in 26.36s`
- Full log: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl12/cargo-check.log
- Note: one initial invocation from the wrong working directory failed with `could not find Cargo.toml` (exit 101, not a code failure); re-run from the extracted tree passed as above. That first log was overwritten by the passing run.

## Warnings
- **Total distinct warnings: 3** (grep `^warning:` = 5 lines including the 2 per-crate summary lines).
- **Warnings in changed file crates/fo3_gamebryo_core/src/extra_data.rs: 0** — extra_data.rs does not appear anywhere in the log. Expected 0 — confirmed.
- Dependency crate fo3_esm — 2 warnings:
  1. `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32:29 (`use std::io::{self, Cursor, Read};`)
  2. `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471:13 (`let mut finish_response = ...`)
- In-crate fo3_gamebryo_core — 1 warning, in the UNCHANGED file geometry.rs (same warning as in the sibling S2-CK-REHOME-GA run):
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

## Scope notes
- VM-side only; no code changes, no ledger edits, no flips, no pushes. PC used only for git log/show/ls-tree/archive + file hash via the SSH helper, per owner pre-authorization.

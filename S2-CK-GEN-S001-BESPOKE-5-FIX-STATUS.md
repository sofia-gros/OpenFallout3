# S2-CK-GEN-S001-BESPOKE-5-FIX — STATUS

Lane: S2-CK-GEN-S001-BESPOKE-5-FIX (VM-side independent cargo check)
Target commit: b1db4de01d0f32bd1f0661691d4450fcc64604e0 on port/s2-w27 (PC A:\Project\openfo3-s2-w27)
Baseline: f63768e3739ee691222f06687017e0d4b77add51
Changed files: crates/fo3_gamebryo_core/src/extra_data.rs, crates/fo3_gamebryo_core/src/flag_predicates.rs
Check: cargo check -p fo3_gamebryo_core (flock, CARGO_BUILD_JOBS=2, private target)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-bespoke5-fix/

## Stage log
- Started 2026-12-05 20:01 JST. Early status written.
- PC verified: HEAD b1db4de01d0f32bd1f0661691d4450fcc64604e0, tree clean.
- PC archive: git archive -o A:\tmp\ck-b5fix\b1db4de.tar b1db4de... ; size 10,833,920; PC SHA-256 a9659389a2ba3248d560e667ed9d6bb41bc1f4b60220e759ec768bb0275be2bb
- PC blob SHAs: extra_data.rs 7b1fb33fcd499e1f33e22b50ac920eb8ffdc64c9; flag_predicates.rs a7522a62bda1dccd03c3a08a4961cc7ffeec80a4
- scp transfer complete: VM SHA-256 a9659389a2ba3248d560e667ed9d6bb41bc1f4b60220e759ec768bb0275be2bb MATCHES PC, size 10,833,920.
- First extraction (383 files, per-member tarfile route, length checks OK): blob SHA-1 mismatched due to CRLF (PC autocrlf archive; CRLF count = LF count in both files). LF-normalized blob SHA-1 MATCHED both expected blobs — CRLF artefact proven.
- Re-archived on PC with `git -c core.autocrlf=false archive` -> b1db4de-lf.tar, size 10,711,040, PC SHA-256 a357042d95b31e84f927fdafcb4d4342fccbb3a298b38cdc6bda516915b184c0; VM scp SHA-256 MATCHES.
- LF extraction (383 files, length checks OK): blob identity DIRECT MATCH (no normalization) — extra_data.rs 7b1fb33fcd499e1f33e22b50ac920eb8ffdc64c9 (332,079 bytes, 0 CRLF), flag_predicates.rs a7522a62bda1dccd03c3a08a4961cc7ffeec80a4 (165,728 bytes, 0 CRLF).
- Toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin.
- Running cargo check on LF tree now.

## RESULT — PASS
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core` (PATH = rustup 1.99.1 toolchain bin), run in src-lf (LF archive tree).
- **Exit code: 0**
- **Warning count: 0** (grep "^warning" on full log = 0; log at step2-scratch-ck-bespoke5-fix/cargo-check.log)
- **Warnings referencing the two changed files (extra_data.rs / flag_predicates.rs): NONE** — neither filename appears anywhere in the check log.
- Blob identity: verified by git blob SHA-1 (sha1 of "blob <len>\\0"+content) computed on extracted files vs `git ls-tree` of commit b1db4de on PC — DIRECT MATCH on the LF tree for both files (see stage log). First (autocrlf) archive proved CRLF-only difference via LF-normalized MATCH, then re-archived with core.autocrlf=false.
- Tar SHA-256 verified VM vs PC for both archives.
- No commits by this lane. Independent VM check of the committed tree: PASS, consistent with the live-worktree 274/0 test result recorded by the fix lane (tests not re-run here; this lane was cargo check only).

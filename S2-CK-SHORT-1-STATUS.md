# S2-CK-SHORT-1 — Clean-check of SHORT-1-FIX snapshot (ae13a8e) — PASS (measured in full before PC outage; lane parked per coordinator 2026-12-06 08:35 JST)

Lane: independent clean-check (no code changes). Date: 2026-12-06.
Subject: chain tip ae13a8e on port/s2-w114 (chain 02cb2eb + 089f6b8 + ae13a8e), touched file crates/fo3_gamebryo_core/src/short_rows_1.rs.
Reference audits: RA-SHORT-1 (230 PASS + findings) and RA-SHORT-1-2 (PASS — full slice 242/242) in S2-RA-SHORT-1-STATUS.md / S2-RA-SHORT-1-2-STATUS.md. Fix lane PC counts to reproduce: gamebryo_core 1076/0, physics 53/0, zero warnings in touched file.

## COORDINATOR PARK NOTE (2026-12-06 08:35 JST)
Coordinator reported the PC crashed a second time, is unreachable, and (new owner rule) all PC builds/tests are banned while the owner is gaming; this lane was parked and instructed to stop all PC/SSH attempts with no retries. **Compliance: no PC/SSH attempt has been made after that notice, and none will be made by this lane.** Timing note for the finisher: every verification item below was already completed and measured BEFORE the park notice arrived (the PC archive step succeeded while the PC was still up), so the remaining checklist is empty — see "Remaining checklist" at the bottom. Nothing below is claimed without a measurement recorded in this file or in the scratch logs.

## Method
git archive ae13a8e from PC worktree A:\Project\openfo3-s2-w114 using `git -c core.autocrlf=false archive --format=tar`, transfer to VM, SHA-256 recorded, fresh extraction, file-count vs git ls-tree -r, byte-identity of short_rows_1.rs vs committed blob and vs RA-audited scratch copy, mtime reset to NOW, VM build under flock -w 1800 ~/workspace/.cargo-build.lock with CARGO_BUILD_JOBS=2 and a private CARGO_TARGET_DIR, rustup 1.99.1 toolchain on PATH.

## Measured results
- [x] Early status created.
- [x] PC HEAD verified before archive: ae13a8ebea981709383c5e076a32055d4961a642 (log: ae13a8e on top of 089f6b8 on top of 02cb2eb on top of 6a0fa42).
- [x] Archive produced on PC + SHA-256 recorded — form: `git -c core.autocrlf=false archive --format=tar ae13a8e -o A:\tmp\ck-short-1-ae13a8e.tar`; archive SHA-256 **5283cedb2dcbca78d153011027b3a9281226f107737c3163cd6259e8082c5aad**, 17,274,880 bytes (PC Get-FileHash). VM copy after scp transfer: SHA-256 identical, size identical.
- [x] Extraction + file count verified — extracted files **477** == `git ls-tree -r ae13a8e` count **477** (measured on PC); 0 symlinks in extraction.
- [x] Byte-identity verified — extracted core short_rows_1.rs git blob hash **59c68165508569bfdd38561154e61ed9f214aca5** == committed blob at ae13a8e; extracted physics short_rows_1.rs blob **57eaf019d0e4457503057c3e4ad6c868cc689a9b** == committed blob. `cmp` byte-identical to the RA-SHORT-1-2 audited fix-lane scratch copies: core md5 eed877aeee41d5094e7f5cfb3421c685 / sha256 6ea9f6ee25df6c3d3ef0e94349528b7f564450360bcbb0c17d109657153acbd4; physics md5 718383ce6fb5ed6c3a74f99755511957 (matches the md5 RA-SHORT-1-2 recorded for the physics file).
- [x] mtimes reset — all 477 extracted files touched to NOW (2026-12-05T23:33:09Z VM clock; verified 477 files newer than 1 hour at build time).
- [x] cargo test -p fo3_gamebryo_core (VM, flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-short-1/target): exit 0 — **1076 passed / 0 failed** (plus 0/0 in the empty second suite line). Log: step2-scratch-ck-short-1/test-core.log.
- [x] cargo test -p fo3_physics (same conditions): exit 0 — **53 passed / 0 failed** total (50 lib + 1 + 2 integration; plus 0/0 empty suite). Log: step2-scratch-ck-short-1/test-physics.log.
- [x] Zero warnings in the touched file confirmed — `grep -c "short_rows_1\.rs"` = **0** in both test logs; every warning location in the core log is in another file (reserved_noops.rs, stdcall_noops.rs, geometry.rs, bs_simple_array_dtors.rs, fo3_esm files), consistent with the fix lane's note that the sole fo3_gamebryo_core lib warning ("value assigned to `world` is never read", geometry.rs) is pre-existing and unrelated.

## VERDICT: PASS
Byte-identity + exact counts (1076/0 and 53/0) + zero touched-file warnings — all three PASS criteria measured on the VM from a fresh git-archive extraction with reset mtimes. This independently reproduces the fix lane's PC counts and confirms the snapshot RA-SHORT-1-2 audited (242/242) is the snapshot that builds green.

## Remaining checklist (finisher-ready)
- [ ] NONE for verification — all items above are done and measured.
- [ ] Parent/finisher only: read this verdict; no PC access is needed to close this lane. (If a future re-check is ever wanted after the PC recovers, the exact recipe is the Method section above; the archive tar is retained at step2-scratch-ck-short-1/ck-short-1-ae13a8e.tar with the SHA-256 recorded above, so even that would not need the PC.)

Scratch: ~/workspace/openfallout3/step2-scratch-ck-short-1/ (archive tar, extracted tree/, target/, test-core.log, test-physics.log).
No implementation, ledger, or STEP2-STATUS.md files were edited. No key material touched (scp used inline quoted options with an explicit single project-file source only).

# S2-CK-LOADSAVE-T2-2 lane status (VM cargo check)

- Lane: S2-CK-LOADSAVE-T2-2, VM cargo-check, crate fo3_nif (Load/Save Tier-2 slice 2), PC tree A:\Project\openfo3-s2-w13. VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes. (No tool result flagged.)

## Commit verification
- Full hash supplied: b893cd4c025568a4791dc7001d549c131fe9fd92
- Resolved on PC via `git rev-parse`: b893cd4c025568a4791dc7001d549c131fe9fd92 ("fo3_nif: Load/SaveBinary Tier-2 slice 2 (8 rows: NiBSplineColorInterpolator Load, NiBlendBoolInterpolator Save, NiBSplineInterpolator Load/Save, NiCamera Save, BSPackedAdditionalGeometryData Save, BSResizableTriShape Load/Save)"). Archived the NAMED commit explicitly regardless of HEAD.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ls-t2-2-b893cd4.tar b893cd4c025568a4791dc7001d549c131fe9fd92` — size 10,209,280, PC SHA-256 F6165817A01855765D496DF14031A3AF33066FFC4CB04A92229EB069E38CB2FA.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ls-t2-2/ck-ls-t2-2.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: f6165817a01855765d496df14031a3af33066ffc4cb04a92229eb069e38cb2fa — MATCHES PC. Size 10,209,280 matches.
- Extracted to step2-scratch-ck-ls-t2-2/src: tar listed 441 entries (63 dirs + 378 files); extracted file count 378 — complete, no Python-tarfile completion needed.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ls-t2-2/target; log step2-scratch-ck-ls-t2-2/run.log; rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_nif`: **PASS** (CHECK_EXIT=0, Finished in 30.37s). 0 errors.
- `cargo test -p fo3_nif`: **PASS** (TEST_EXIT=0) — lib **47 passed / 0 failed**; doc-tests 0. Total **47 passed / 0 failed**.
- Expected: check PASS; 47 passed / 0 failed (39 at T2-1 + 8 new) — **EXACT MATCH observed.**

## Result
- **CHECK-PASS** for named commit b893cd4c025568a4791dc7001d549c131fe9fd92, crate fo3_nif, Load/Save Tier-2 slice 2.
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).

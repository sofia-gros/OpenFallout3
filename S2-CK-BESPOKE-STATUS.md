# S2-CK-BESPOKE STATUS
Scope: VM-side cargo-check pre-check, read-only verdict lane. No code changes, no ledger edits, no PC builds.
Subject: commit 113755463af401684e5b00866352d5d887522e52 on branch port/s2-w30 (PC worktree A:\Project\openfo3-s2-w30)
Crate: fo3_ui
Expected baseline: check exit 0, fo3_ui 82/0 (lib 79 + integration 3) from impl lane PC run; this lane runs VM cargo CHECK only.
Stages:
- [in progress] setup / status file created 2026-12-05
- [ ] git archive named commit on PC -> tar
- [ ] scp tar to VM scratch, wait complete, SHA-256 both sides
- [ ] extract via tarfile member-iteration route with per-member length checks
- [ ] cross-proof crates/fo3_ui/src/setting_collection.rs (LF-normalized hash + git blob SHA-1 vs commit)
- [ ] cargo check -p fo3_ui under flock, CARGO_BUILD_JOBS=2, private target dir
- [ ] verdict recorded
- Stage: PC git archive done. tar A:\tmp\ck-bespoke-11375546.tar size=10516480 SHA256=D4D9DC96108F6A47E24E093D2AE656C1A2F82149ADFCC1695F9CA9FAA8BC28AD blob(setting_collection.rs)=0ae064b0399848e0dc050663b212e710c7e623c3
- Stage: scp complete, VM SHA256=d4d9dc96108f6a47e24e093d2ae656c1a2f82149adfcc1695f9ca9faa8bc28ad matches PC, size 10516480
- Stage: extract done via tarfile.next()/extractfile() per-member length checks: members=441 file_bytes=10184245 bad=[]
- Stage: identity proof PASS: setting_collection.rs LF-normalized git blob SHA-1 = 0ae064b0399848e0dc050663b212e710c7e623c3 == commit blob on PC; LF sha256=0e4a724f315b957f7682e0ace1d763fb0e58891b0b7ebc2e0bba851a6f4aa954 lf_len=314116
- Stage: cargo check starting
- Stage: cargo check DONE exit 0 (22.46s, flock + CARGO_BUILD_JOBS=2, private target dir step2-scratch-ck-bespoke/target, rustc/cargo 1.99.1 toolchain dir on PATH)
- Warnings: only pre-existing in dependency crate fo3_esm (2): unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32; unused mut in crates/fo3_esm/src/records/dial.rs:471. No errors, no warnings in fo3_ui itself.
- Check log: ~/workspace/openfallout3/step2-scratch-ck-bespoke/cargo-check.log
VERDICT: PASS

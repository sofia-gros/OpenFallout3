# S2-CK-N3B STATUS (compile check) — DONE
- Lane: S2-CK-N3B, VM-side check of PC commit
- Target commit: 4a168615f208e638684d7141c035e9c54dbff711 (branch port/s2-w95, PC worktree A:\Project\openfo3-s2-w95; parent 36905dfb1f9c90d0d4381869347e4d5f590c6bce — verified on PC)
- Changed file: crates/fo3_nif/src/bhk_runtime_dtors.rs only
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-n3b/
- Started: 2026-12-06 05:25 JST

## Hashes
- PC HEAD verified = 4a168615f208e638684d7141c035e9c54dbff711, parent = 36905dfb1f9c90d0d4381869347e4d5f590c6bce
- PC archive: A:\tmp\s2-ck-n3b.tar, 16558080 bytes
- Archive SHA256 PC: 110B83D1516A6A1F0A24DB616A1D39BBACD3BA94E5151A853C6A1FC8F6962727
- Archive SHA256 VM: 110b83d1516a6a1f0a24db616a1d39bbacd3ba94e5151a853c6a1fc8f6962727 — MATCH, scp exit 0 (transfer completed before extraction)
- PC git blob bhk_runtime_dtors.rs: 093b01c98235b390be8da121f6876ee875601b3e
- VM LF-normalized blob (archive file carries CRLF; raw hash-object of extracted file = 322851b22ba92a0fb46a9ca268c950d9390bac2b, after CR stripping): 093b01c98235b390be8da121f6876ee875601b3e — MATCH
- Extracted to step2-scratch-ck-n3b/tree/, all mtimes reset to now before building

## Checks
Toolchain: cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch (removed after)
- cargo check -p fo3_nif: EXIT 0, 0 errors, 3 actual warning diagnostics: fo3_esm x2 (image_space.rs:32 unused import Read; dial.rs:471 unused mut) + geometry.rs:1072 x1 unused_assignments world — all known pre-existing. bhk_runtime_dtors.rs warnings: 0, file not mentioned in log. Log: step2-scratch-ck-n3b/check1.log (cargo 27.16s)
- cargo check -p fo3_nif --tests: EXIT 0, 0 errors, 3 actual warning diagnostics (same set as normal form). bhk_runtime_dtors.rs warnings: 0, file not mentioned. Note: the brief-listed --tests-only warnings (bs_simple_array_dtors.rs:1154/1158 x2, reserved_noops.rs:41 x1) did NOT appear in this run — no other warnings appeared either. Log: step2-scratch-ck-n3b/check2.log (cargo 3.26s)

## VERDICT: PASS
Archive + blob hashes match, both check forms exit 0, 0 errors, 0 warnings attributable to bhk_runtime_dtors.rs.

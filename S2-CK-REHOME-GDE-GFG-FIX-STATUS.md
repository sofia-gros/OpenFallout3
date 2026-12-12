# S2-CK-REHOME-GDE-GFG-FIX — Status

Lane: VM cargo-check pre-check for commit 688c04f (branch port/s2-w35, stacked on 57c1c11)
Target crate: fo3_gamebryo_core
Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-gde-gfg-fix/

## Stages
- [x] 2026-12-05 ~16:46 JST — Lane started, scratch dir created, status file created EARLY.
- [x] PC git archive of 688c04f — tar 15,093,760 bytes, PC SHA-256 3FDF041BFDF552ABECC7D1AF76B16FBD157E5680984B411C506881E89805F7F1; blob 688c04f:extra_data.rs = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3, parent 57c1c11 = fc9b731d31038caf4a46ad695432a8270783df9f (matches brief)
- [x] scp tar to VM + SHA-256 verify — VM SHA-256 3fdf041bfdf552abecc7d1af76b16fbd157e5680984b411c506881e89805f7f1 matches PC (case-insensitive), size 15,093,760 matches; transfer fully completed before extracting
- [x] Extract — tar extracted cleanly to tree/ (no truncation fallback needed)
- [x] Blob identity verify — extra_data.rs raw blob 3a6b34d8f3af34a3f0d6c04e1327cd4586eed6f1; CRLF-normalized (6754 CRLF) blob = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 == git blob of 688c04f for that path (PC git rev-parse). Parent 57c1c11 blob fc9b731d… confirmed. Fix present at line 2196: `ExtraTimedValue(v) if byte_offset == 0xC => Some(&mut v.timed.words[0])`
- [x] cargo check under flock — done, log: step2-scratch-ck-rehome-gde-gfg-fix/cargo-check.log

## Results
- cargo check exit code: 0 (Finished dev profile in 23.38s)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Warning count: fo3_gamebryo_core = 1 warning total, 0 warnings in the changed file (extra_data.rs) as expected. The 1 warning is pre-existing in crates/fo3_gamebryo_core/src/geometry.rs:907 (`value assigned to world is never read`, unused_assignments). Dependency fo3_esm generated 2 unrelated warnings (image_space.rs:32 unused import Read; dial.rs:471 unused mut).
- Blob identity: PROVEN — extracted extra_data.rs CRLF-normalized git blob SHA-1 = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 == PC `git rev-parse 688c04f:crates/fo3_gamebryo_core/src/extra_data.rs`. Tar SHA-256 matched PC↔VM.
- Verdict: PASS

## Notes
- Owner pre-authorization noted: git/build/test on project worktrees pre-authorized; local only, no pushes.

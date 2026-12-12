# S2-CK-BESPOKE-6 STATUS
Subject: BESPOKE-6 commit 353a66461264cf7e3634619f8d4dcc5e6326edd9, branch port/s2-w63, base int6 @ acfd3e1
Crate: fo3_gamebryo_core, file: crates/fo3_gamebryo_core/src/extra_data.rs (+562/-7)
Started: 2026-12-05 22:44 JST
Stage: DONE - VERDICT PASS
- Archive SHA-256 PC == VM: edbe922b5c7565ca583939bb65660332f89abd7a59d23eaab8bb41be2911ca06
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile)
- Blob identity: extra_data.rs raw git-blob SHA-1 = 5339ba54e0c14c6a13a277d4bb9291df909aef1c == PC ls-tree value at 353a664; no CRLF normalization needed (0 CRLF)
- Check: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke-6/target cargo check -p fo3_gamebryo_core (toolchain 1.99.1 via ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH inside flock env; first attempt with wrong 'stable' toolchain dir name failed env 127 before any compile, corrected)
- Result: EXIT=0, Finished in 30.76s. Genuine compile confirmed: "Checking fo3_gamebryo_core v0.1.0 (/home/hatch/workspace/openfallout3/step2-scratch-ck-bespoke-6/tree/crates/fo3_gamebryo_core)" plus full dependency compile/check sequence.
- Warnings: fo3_esm 2 (unused import Read in image_space.rs:32, unused mut in dial.rs:471) and fo3_gamebryo_core 1 (unused assignment in geometry.rs:1072) — all pre-existing kinds, NONE from extra_data.rs, no new warning from the changed file.
- Log: ~/workspace/openfallout3/step2-scratch-ck-bespoke-6/cargo-check.log

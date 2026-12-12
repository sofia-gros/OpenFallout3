# S2-CK-SHADOWSCENE-FIX-LIGHTCOLOR — Status

- Lane: VM-side cargo-check for commit a7794a5 (branch port/s2-w25, worktree A:\Project\openfo3-s2-w25 on PC)
- Started: 2026-12-05 20:24 JST
- Full hash: a7794a54b8f4768afad1865d768cce6db819344b (HEAD matches a7794a5, branch port/s2-w25)
- Changed file: crates/fo3_render/src/shadow_scene.rs (1 file, +4/-3)
- Canonical tree blob SHA-1: a33a66e98e594d55648c1fdfaf5c868842c6f5a8 (git ls-tree)
- PC tar SHA-256: 4e1b59aed54f629ac1975036d915fc440b5ec41da9cc889f138516b68fa561f8
- VM tar SHA-256: 4e1b59aed54f629ac1975036d915fc440b5ec41da9cc889f138516b68fa561f8 (matches PC)
- Extracted: 377 files via Python tarfile per-member chunked reads
- Extracted shadow_scene.rs git hash-object: a33a66e98e594d55648c1fdfaf5c868842c6f5a8 — MATCHES canonical tree blob; no CRLF
- Stage: DONE
- Machine assignment: check runs on VM (cargo check -p fo3_render, flock + CARGO_BUILD_JOBS=2); PC used only for git archive + scp source
- Result: **PASS** — cargo check -p fo3_render exit code 0 (toolchain 1.99.1, flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch)
- Warnings: fo3_render lib 10 warnings total; 2 in shadow_scene.rs (unused_assignments `factor` line 380, unused variable `link` line 1325). Dependency fo3_esm: 2 warnings. No errors.
- Blob identity: MATCH (see above)
- Log: ~/workspace/openfallout3/step2-scratch-ck-shadowfix/cargo-check.log

# S2-CK-REHOME-GH — VM cargo-check pre-check for G-H re-home commit

- Lane: S2-CK-REHOME-GH
- Commit: 57c1c11a409f5b479e5a1ce8c33134cc697bbd6f (branch port/s2-w35)
- Package: fo3_gamebryo_core
- Started: 2026-12-05 16:41 JST
- Status: STARTED — creating scratch, contacting PC for git archive + blob hash
- Machine: VM (cargo check under flock, CARGO_BUILD_JOBS=2)
- Code changes: none (check only, no flips)

## Stages
- [ ] PC git archive + blob SHA-1 for crates/fo3_gamebryo_core/src/extra_data.rs
- [ ] scp tar to VM scratch, SHA-256 verify, wait for completion
- [ ] Extract, blob-identity proof (CRLF-normalized)
- [ ] cargo check -p fo3_gamebryo_core under flock
- [ ] Verdict PASS/FAIL

## Log
- 16:41 JST: lane started, status file created.
- 16:42 JST: PC HEAD = 57c1c11 confirmed. Blob (git ls-tree) for extra_data.rs = fc9b731d31038caf4a46ad695432a8270783df9f.
- 16:42 JST: git archive tar on PC: 15,083,520 bytes, SHA-256 77e5c8c54a17a5e71cdd2a4d274d20ecad16b520e50997a4c645744b6706a980.
- 16:43 JST: scp completed (exit 0), VM copy size 15,083,520, SHA-256 identical. Extracting.
- 16:43 JST: Extract OK. Blob proof: extracted extra_data.rs 303,006 bytes CRLF; LF-normalized git-blob SHA-1 = fc9b731d31038caf4a46ad695432a8270783df9f — MATCHES git ls-tree @57c1c11.
- 16:44 JST: cargo check starting under flock.

## Result — PASS
- cargo check -p fo3_gamebryo_core: exit code 0 (25.25s under flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch).
- Warnings in target crate fo3_gamebryo_core: 1 total — geometry.rs:907 unused assignment (`world` never read), pre-existing and unrelated. 0 warnings in the changed file extra_data.rs (no extra_data mentions in log) — as expected.
- Dependency fo3_esm: 2 pre-existing warnings (image_space.rs:32 unused import `Read`; dial.rs:471 unused `mut`). Not part of this commit.
- Commit scope (PC git diff --stat 49fef2a..57c1c11): only crates/fo3_gamebryo_core/src/extra_data.rs, +446 lines.
- Blob-identity proof: PC git ls-tree @57c1c11 extra_data.rs = fc9b731d31038caf4a46ad695432a8270783df9f; extracted file (303,006 bytes, CRLF) LF-normalized git-blob SHA-1 = fc9b731d31038caf4a46ad695432a8270783df9f — MATCH.
- Transfer integrity: tar 15,083,520 bytes, SHA-256 77e5c8c54a17a5e71cdd2a4d274d20ecad16b520e50997a4c645744b6706a980 identical PC/VM; scp exit 0 before extraction.
- Log: ~/workspace/openfallout3/step2-scratch-ck-rehome-gh/cargo-check.log
- No code changes, no flips, no pushes.
- Verdict: PASS

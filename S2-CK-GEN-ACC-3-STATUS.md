# S2-CK-GEN-ACC-3 — VM-side cargo-check pre-check

Lane: S2-CK-GEN-ACC-3 (read-only verdict lane; no code changes, no ledger edits, no PC builds)
Subject: commit 40a3662fe6a1a71361ff9024470654c3e059d7b4 on branch port/s2-w32
PC worktree: A:\Project\openfo3-s2-w32 (via ~/workspace/horizon-pc-setup/ssh-pc.sh)
Crate: fo3_combat
Changed files: crates/fo3_combat/src/ai_process.rs (new) + crates/fo3_combat/src/lib.rs (1 line)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-acc-3/

## Stages
- [ ] S1 status file created (2026-12-05 15:14 JST)
- [x] S1 status file created (2026-12-05 15:14 JST)
- [x] S2 PC: git archive named commit 40a3662 -> A:\tmp\ck-gen-acc-3-40a3662.tar (14,827,520 bytes); PC SHA-256 = 907a0a6264fb952d0dc703aed55f818b2cf67bb399141275058e60b4342ec132; commit tree = 93499c7991d4ff38bc00e6c39ce6eb16d683fc06
- [x] S3 scp tar to VM scratch (options inline/quoted); transfer completed; VM SHA-256 = 907a0a6264fb952d0dc703aed55f818b2cf67bb399141275058e60b4342ec132 (MATCH), size 14,827,520 (MATCH)
- [x] S4 extract via tarfile member-iteration route with per-member length checks: 440 files extracted, 0 bad members
- [x] S5 cross-proof changed files (tar members carry CRLF from Windows git archive; LF-normalized git blob SHA-1 matches commit exactly):
  - ai_process.rs: size 24190 (CRLF); LF-normalized blob SHA-1 = 1ad0095c1abfb99680d8f0cbad05b10bce3e1c18 == commit blob (MATCH); LF-normalized SHA-256 = 1f97491e50b6d1ece498c779d3f8db99f97b2e57bc8a50fd8606e40567793b2e
  - lib.rs: size 3875 (CRLF); LF-normalized blob SHA-1 = 3b1d54c151705fdfaf42f495d70e5557cb51b937 == commit blob (MATCH); LF-normalized SHA-256 = 681988930d2d6fcd995df92ede8aa2563039809080fcdda64b5cb5a8c616b716
- [x] S6 cargo check -p fo3_combat under flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR (toolchain = ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin, cargo/rustc 1.99.1): **EXIT 0**, finished in 27.20s. Log: ~/workspace/openfallout3/step2-scratch-ck-gen-acc-3/cargo-check.log (49 lines)
- [x] S7 verdict recorded

## Verdict: PASS

- Identity proof: tar SHA-256 identical on PC and VM (907a0a6264fb952d0dc703aed55f818b2cf67bb399141275058e60b4342ec132, 14,827,520 bytes); extraction via tarfile member-iteration with per-member length checks: 440 files, 0 bad members; both changed files' LF-normalized git blob SHA-1 match commit 40a3662 blobs exactly (ai_process.rs 1ad0095c1abfb99680d8f0cbad05b10bce3e1c18, lib.rs 3b1d54c151705fdfaf42f495d70e5557cb51b937).
- cargo check -p fo3_combat: exit 0. fo3_combat itself: 0 errors, 0 warnings.
- Noted (not failures): 2 pre-existing warnings in dependency crate fo3_esm — unused import `Read` at crates/fo3_esm/src/records/image_space.rs:32 and unused `mut` at crates/fo3_esm/src/records/dial.rs:471. Neither is in fo3_combat or in the changed files.

## Notes
- Owner pre-authorization: git/build/test on this project's own trees and reading its own output is pre-authorized; flagged project output is noted here and work continues.

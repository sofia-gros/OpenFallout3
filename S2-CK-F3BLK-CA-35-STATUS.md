# S2-CK-F3BLK-CA-35 STATUS

Lane: S2-CK-F3BLK-CA-35 (VM cargo-check pre-check, F3BLK-CA slice 35)
Evidence commit: 4cf346b1180f76325cfe716c87839822608888b7
PC worktree: A:\Project\openfo3-s2-w05, branch port/s2-w05
Package: fo3_ui
Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca35/
Started: 2026-12-05 11:49 JST

## Stages
- [x] 0. Status file created
- [x] 1. PC rev-parse named commit — returned 4cf346b1180f76325cfe716c87839822608888b7 exactly
- [x] 2. PC git archive tar + SHA-256/size — SHA-256 7FA8B3D4900D150791242D64919082FC1F2D44B507E0A533B144D74CBF870168, size 10567680 bytes
- [x] 3. scp tar to VM, SHA-256 verify — VM SHA-256 7fa8b3d4900d150791242d64919082fc1f2d44b507e0a533b144d74cbf870168 == PC value, size 10567680 == PC size. MATCH.
- [x] 4. Python tarfile extract + content checks — 440 members, 10241030 file bytes, all per-member length checks passed. (First extract attempt raced the still-running scp and hit a truncated read; re-run on the hash-verified complete tar passed cleanly.) THIRTY_FIFTH_BLOCK_SETTINGS present (7 refs in setting_collection.rs, exported in lib.rs); aggregate `let initializers: [fn(); 875]` counted at exactly 875 entries, last = initialize_setting_combat_dismembered_limb_velocity.
- [x] 5. VM cargo check -p fo3_ui — EXIT 0 (PASS), 19.35s, cargo/rustc 1.99.1. Log: step2-scratch-ck-ca35/cargo-check.log.
- [x] Final report

## Result: PASS
- Evidence commit: 4cf346b1180f76325cfe716c87839822608888b7 (PC rev-parse confirmed the named commit, not HEAD)
- Tar SHA-256 PC: 7FA8B3D4900D150791242D64919082FC1F2D44B507E0A533B144D74CBF870168; VM: 7fa8b3d4900d150791242d64919082fc1f2d44b507e0a533b144d74cbf870168 — MATCH; size 10567680 bytes both sides.
- Tar members: 440 (10241030 file bytes), all per-member length checks passed.
- Content: THIRTY_FIFTH_BLOCK_SETTINGS present; aggregate initializer array counted at exactly 875 entries.
- cargo check exit code: 0. Warnings: only the 2 known pre-existing fo3_esm warnings (unused import `Read` in records/image_space.rs:32; unused `mut` in records/dial.rs:471). fo3_ui itself: zero warnings. No warnings beyond the known 2.

## Log
- 11:49 status file created.
- 11:50 PC rev-parse + archive + hash done; scp done, hash match.
- 11:52 extract + content checks done (see stage 4 note re: first-attempt race with in-flight scp).
- 11:53 cargo check PASS, exit 0.

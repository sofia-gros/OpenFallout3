# S2-BATCH-LOADSAVE-FIXDUP — status (COMPLETE — PASS)

Lane: PC verification-only batch for the Load/SaveBinary duplicate-removal
fix @ **e8c437ef406c7db857d871eb68504c711322979a** on port/s2-w13.
Protocol: Improvement #20 snapshot. **No ledger flips in this batch** —
this run re-verifies the crate after the removal; the G060 008cf0d0 flip
already stands on slice 1's intact entry.

## Snapshot verification (matches commit e8c437e)
- `git archive e8c437ef406c7db857d871eb68504c711322979a` in
  A:\Project\openfo3-s2-w13 → A:\tmp\s2snap-w13.tar → extracted into
  A:\tmp\s2snap-w13 (cleared first).
- Tar SHA-256 = CDC62C6B64D3B41041F3B66C3AB9F4B35B1DCCA22F4E2654DCFA259822A71099
  — **identical to the hash recorded by S2-FIX-LOADSAVE-DUP for the same
  commit's archive** (cdc62c6b…a71099), so the snapshot is byte-identical
  to the verified commit tree.
- Extracted crates/fo3_nif/src/stream_load_save.rs is the post-removal
  shape: `canon_va` hits = 0, `load_blend_color_interpolator` hits = 0,
  `load_blend_quaternion_interpolator` present (2 hits, slice 1 intact).
  Line count 1225 = line count of the file at e8c437e via `git show`.

## Build/test (IN SNAPSHOT DIR, target A:\tmp\s2t-snap-w13, CARGO_BUILD_JOBS=3)
- cargo check -p fo3_nif: exit 0. One warning: pre-existing manifest lint
  `unused dependency fo3_gamebryo_core` (crates/fo3_nif/Cargo.toml:7) —
  Cargo.toml is untouched by e8c437e; observation only, not a finding
  against this fix. (VM evidence recorded 0 warnings; the difference is
  this manifest lint surfacing on the PC toolchain run.)
- cargo test -p fo3_nif (full crate): **31 passed / 0 failed** — exactly
  the expected count. Doc-tests 0/0. TEST_EXIT=0.

## Telemetry (no anomalies)
- Before: RAM used 28.2%, GPU 36.90 °C, C: free 32.4 GB, A: free 111.9 GB.
- Mid-run: RAM used 28.5%, GPU 36.93 °C, C: free 32.4 GB, A: free 111.7 GB.

## HEAD-moved observation (#20 judgement input)
- Live A:\Project\openfo3-s2-w13 HEAD was e8c437e (clean tree) at batch
  start and still e8c437e at the mid-run check — the live tree did NOT
  advance during this run, so snapshot and live tree coincided throughout;
  the snapshot evidence is unaffected either way by design.

## Verdict
PC evidence for e8c437e: fo3_nif check clean (1 pre-existing unrelated
manifest warning), tests 31/0 — matches the VM evidence on record.
No ledger edits made.

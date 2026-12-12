# S2-VV-39 — verification lane for niparticleinfo.cpp (ledger G072, 3 rows)

Started 2026-12-07 18:14 JST. File: src/gamebryo2.2/corelibs/niparticle/niparticleinfo.cpp
Role in the game: per-particle record for GameBryo particle systems — each live particle's velocity vector plus its age, lifespan, birth-offset and two generation/flag counters, with equality and NIF stream loading.

## Canon read (f3_decomp, read directly)
- niparticleinfo.cpp: Equals body, ctor body, LoadBinary body all present and match ledger traces element-for-element.
- Layout header nipsysdata_types_NiParticleInfo.h: size 28, offsets value 0 / x 12 / y 16 / z 20 / first 24 / second 26.

## Draft search
- Pilot B012 (step2-scratch-claude-pilot3-b012) drafted all 3 rows on a PC-side branch (commit 60ac577, module b012_particle_info.rs) — NOT present in any VM clone / integrated tree.
- Pilot's own records admit stand-ins: ctor takes the global's value as a parameter; LoadBinary uses closures for the point loads and a trait for the stream. Under VV rules those are not matches.

## Per-row audit
- G072:421 VA 00ad16b0 ctor — (c) HOLD. All assignments verified except the source value: the global default point (canon address 0x0108ec68) has NO initializer/value anywhere in canon (searched all f3_decomp src/include; only extern declarations and uses as a fallback point). Assuming (0,0,0) is the exact forbidden assumption. Pilot parameterized it — also not canon.
- G072:422 VA 00ad16f0 Equals — (b) IMPLEMENTED in clone. 8 comparisons in canon order (value.x/y/z, x, y, z floats, first, second), any-differ -> false, else true. No constants, no callees. Element-exact.
- G072:423 VA 00ad1770 LoadBinary — (c) HOLD. In-function elements verified: value-point load first; version gate file_version < 0x0a030005 -> rotation-axis point load (local, discarded); then x, y, z f32 loads and first, second u16 loads in that order via the stream element loader. BUT the point-load callee body exists nowhere in canon (declaration only in this file and in nimain/nipoint3_stream.h; nimain/nipoint3.cpp contains only the analogous color load). Implementing the point reads would assume 3x f32 x/y/z reads — unproven. Precise hold reason recorded.

## Ledger defects
- None in the 3 traces: all three match canon bodies exactly. (Ledger verdicts said "no port counterpart", which was true for the integrated tree; the pilot draft was PC-branch only.)

## Work — DONE 2026-12-07
- Clone: ~/workspace/openfallout3/vv-39/clone (local clone of vm-drafts/wv-b39, branch vv-39-particle-info, origin re-pointed to GitHub, git identity set).
- Commit d3f1ff2 (local, no push): new module crates/fo3_gamebryo_core/src/particle_info.rs (record struct in canon layout + equals) registered in lib.rs. Doc comments in Japanese per repo AGENTS.md.
- Scoped test (flock, CARGO_BUILD_JOBS=2, private target, deleted after): `cargo test -p fo3_gamebryo_core particle_info` — 3 passed / 0 failed (identical-equal, each-of-8-single-member-difference, zero-records-equal); 1013 other tests filtered out. Green tests are supporting only; the element audit above is primary.
- Counts: (a) drafted-match 0 — (b) fixed/implemented 1 (G072:422) — (c) holds 2 (G072:421, G072:423).

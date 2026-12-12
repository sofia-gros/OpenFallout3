# S2-VV-34F STATUS — finisher for src/bsshader/bsdistanttreeshader.cpp (ledger G007, 3 rows)

Started: 2026-12-07 18:16 JST. Role: finisher lane (apply VV-34's audited fixes in clone; never flip ledger).
Owner pre-authorization noted: 2026-12-07 14:57 「進めてよい」; git/build/test on this project's own worktrees is pre-authorized (2026-11-26 rule + 2026-12-04 order). Execution-risk notices on this project's own output: record and continue.

## Plan (from VV-34 audit, S2-VV-34-STATUS.md)
- 00b382c0: fix distant_tree_select_program — return Replace semantics (bound slot at +0x28 replaced with m_80 value, that value returned); add m_80/bound-slot input; fix test asserting Some(11)/Some(22).
- 00b38710: structural fixes — inout state (no fabricated fog/default values when fog/light absent); canon normalise shape (length, conditional reciprocal multiply above threshold, else zero). Threshold constant and default colour: named seam inputs ONLY, values unproven — row's constant part = named HOLD.
- 00b38ba0: fix record size to 0x20 bytes (full record incl. 4 trailing int fields) and GetMaxParticles caching (shared cache, first call wins).

## Progress
- [x] Read VV-34 status/audit.
- [x] Clone verified: ~/workspace/openfallout3/vv-34/clone clean @46c071a, origin = github.com/sofia-gros/OpenFallout3. Used as-is.
- [x] Fixes applied to b010_shader_a.rs:
  - 00b382c0: distant_tree_select_program gains `program` + `bound_program: &mut i32`; both codes set current=slot_a/slot_b, replace bound slot with program, return Some(program). Default case still None (canon default is undefined-return UB — out of scope, recorded only).
  - 00b38710: distant_tree_lighting now takes `out: &mut LightingConstants` (no fabricated defaults; fog absent → fog fields untouched; light absent → ambient/direction untouched) + `normalise_threshold: f32` seam input; normalise = length, if len > threshold multiply by reciprocal else zero vector. Default colour stays a seam input. HOLD: threshold value and default colour value unproven — seam only, never assumed.
  - 00b38ba0: new ParticleRecord struct (y, x, scalar, z: f32 + extra: [i32;4] = 0x20 bytes); copy moves whole records; fill writes only the 4 float fields (y=0, x=0, scalar=-100000, z=0), extra untouched; max via `max_particles_cache: &mut u32` — set from renderer level (≥2 → 114 else 40) only when cache is 0, first call wins.
- [x] Tests updated/added in b010_shader_b.rs: program codes (Replace return), particle fill (full-record copy incl. extra fields), cache first-call-wins, lighting untouched-when-absent, fog+light paths, normalise below-threshold zeroing, mode-15.
- [x] Scoped tests: `cargo test -p fo3_gamebryo_core b010_shader` under flock (CARGO_BUILD_JOBS=2, private target ~/workspace/openfallout3/vv-34f-target) — 10 passed, 0 failed (all b010_shader_b tests incl. the 3 fixed rows' tests + pre-existing alpha/pass-list/blood tests). Target dir deleted after the run.
- [x] Committed locally (no push): ead1bfa on branch nextwave-b010-draft, atop 46c071a. Working tree clean.

## Final state
- 00b382c0: FIXED (Replace semantics + test corrected).
- 00b38710: structural fixes applied; row remains HOLD on constants — normalise threshold value and default colour value are proven nowhere; both are named seam inputs only. Conditional pass is not pass; re-audit lane to judge.
- 00b38ba0: FIXED (0x20-byte record + cached max, first call wins).
- No ledger flips by this lane (finisher only).

# S2-RA-50 STATUS — independent re-audit of src/bsshader/bsdistanttreeshader.cpp (ledger G007, 2 rows)

Started: 2026-12-07 18:20 JST. Role: independent re-audit lane (judge cold; did NOT write this code; flip nothing).
Target commit: ead1bfa (branch nextwave-b010-draft) in clone ~/workspace/openfallout3/ra-50/clone, cloned --local from ~/workspace/openfallout3/vv-34/clone, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity set (sofia-gros / sofiagros4@gmail.com).
Prior records read: S2-VV-34-STATUS.md (audit), S2-VV-34F-STATUS.md (finisher, commit ead1bfa).
Row 00b38710 of the same file is NOT judged here (separate binary investigation, per brief).

## ⚠ TEST LEG STOPPED — execution-risk flag (recorded per owner protocol, not parked silently)
- The exec call that created the clone and printed the port source was returned with an execution-risk / system security flag on this project's own git/file output. Under that notice I did NOT run any further git/build/test commands inside the clone content, and did NOT run the scoped test leg.
- Element judgment (below) was completed by plain file viewing only (muse.read of the canon, the ledger, and the port sources/tests in the clone), which runs nothing.
- **My own test leg: NOT RUN.** `cargo test -p fo3_gamebryo_core b010_shader` was not executed by RA-50.
- For reference only (NOT my result, not independently verified by me): VV-34F reported "10 passed, 0 failed" for the same scoped command at ead1bfa.
- **Coordinator: please dispatch a test finisher lane to run `cargo test -p fo3_gamebryo_core b010_shader` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under its own scratch, delete target after) on lineage ead1bfa and record the real result. The verdicts below are element judgments only and do not depend on that leg, but the brief's own-test requirement is unfulfilled for the reason stated above.**
- Clone target dir: none created by RA-50 (no cargo run), so nothing to delete on that account.

## Canon read (by RA-50, f3_decomp, read-only)
- Unit: src/bsshader/bsdistanttreeshader.cpp (build/units.json entry for that source).
- 00b382c0 — FUN_00bb62b0 (canon lines 24–37): struct Unknown_00bb62b0 { char _0[0x6c]; int m_6c; int m_70; char _1[0xc]; NiGPUProgram* m_80; }; body: `switch(a){ case 0x236: DAT_0126f74c = m_6c; return ((NiPointerDispatch*)((char*)this + 0x28))->Replace(m_80); case 0x237: DAT_0126f74c = m_70; return ((NiPointerDispatch*)((char*)this + 0x28))->Replace(m_80); }` — falls off the end on any other value (undefined return).
  Decl header bsdistanttreeshader_decls.h:32: `NiPointer_NiGPUProgram_& Replace(NiGPUProgram*);` — Replace stores the given program into the bound pointer slot and returns a reference to that slot (i.e. the returned value is m_80, not m_6c/m_70).
- 00b38ba0 — BB6B90ParticleShader::CopyParticlesFromSource (canon lines ~243–371):
  - `struct BB6B90Particle { float m_fVectorY; float m_fVectorX; float m_fScalarPart; float m_fVectorZ; int unk10; int unk14; int unk18; int unk1C; };` = 4×f32 + 4×i32 = 0x20 bytes.
  - `GetMaxParticles()`: `if (!DAT_012007b8) DAT_012007b8 = fnv_particle_shader_renderer_level >= 2 ? 114 : 40; return DAT_012007b8;` — same global DAT_012007b8 is also used by DistantTreeInstance::GetMaxCount (shared cache).
  - Body: `data = source->m_pUserData; active = data->m_uiActive; memmove(m_pkParticles, data->m_pkParticles, active * sizeof(BB6B90Particle)); i = active; max = GetMaxParticles(); if (i < max) { while (max > i) { m_pkParticles[i].m_fVectorY = 0.0f; m_pkParticles[i].m_fVectorX = 0.0f; m_pkParticles[i].m_fScalarPart = -100000.0f; m_pkParticles[i].m_fVectorZ = 0.0f; ++i; } }`
- Ledger traces (audit/chunks/ledger-G007.tsv rows 00b382c0, 00b38ba0) match the canon bodies above verbatim in signature, order and constants. No ledger defect on either row.

## Port read (by RA-50, at ead1bfa, crates/fo3_gamebryo_core/src/b010_shader_a.rs + tests in b010_shader_b.rs)
- `distant_tree_select_program(code: u32, slot_a: i32, slot_b: i32, program: i32, bound_program: &mut i32, current: &mut i32) -> Option<i32>`: 0x236 → `*current = slot_a; *bound_program = program; Some(program)`; 0x237 → `*current = slot_b; *bound_program = program; Some(program)`; `_ => None` (no writes).
- `ParticleRecord { y: f32, x: f32, scalar: f32, z: f32, extra: [i32; 4] }` and `copy_particles_from_source(dest: &mut [ParticleRecord], source: &[ParticleRecord], renderer_level: u32, max_particles_cache: &mut u32)`: `active = source.len().min(dest.len()); dest[..active].copy_from_slice(&source[..active]); if *cache == 0 { *cache = if renderer_level >= 2 { 114 } else { 40 } } max = *cache as usize; i = active; while i < max && i < dest.len() { dest[i].y = 0.0; dest[i].x = 0.0; dest[i].scalar = -100000.0; dest[i].z = 0.0; i += 1; }`

---

## Row 1 — 00b382c0 (program selection): **PASS**

Element-by-element:
- Signature/seam: canon `(int a) -> NiPointer_NiGPUProgram_&` on a this with m_6c (+0x6c), m_70 (+0x70), m_80 (+0x80), bound slot at this+0x28, global DAT_0126f74c. Port seam maps them 1:1: `code`=a, `slot_a`=m_6c, `slot_b`=m_70, `program`=m_80, `bound_program`=the +0x28 slot, `current`=DAT_0126f74c. Claim's mapping is exactly the code's mapping.
- Case constants: 0x236 / 0x237 verbatim in both.
- Assignment order: canon assigns DAT_0126f74c first, then calls Replace(m_80). Port assigns `*current` first, then `*bound_program = program`. Same order, same values per case (slot_a for 0x236, slot_b for 0x237).
- Return / Replace semantics: canon returns Replace(m_80) — the bound slot after replacement, whose value is m_80. Port sets the bound slot to `program` and returns `Some(program)`. Returned value and resulting bound-slot state both equal canon. (NiPointer refcount release/increment inside a real Replace is pointer-substrate plumbing, not part of this row's value trace; the seam models the slot as a plain value, consistent with the claim as stated.)
- Default case: canon falls off the end (undefined return — UB, out of scope per owner rule, recorded only). Port returns None and writes nothing. Not a mismatch.
- Test (read, not run by me): `distant_tree_program_codes` in b010_shader_b.rs asserts Some(77)/Some(88) returns, current=11 then 22, bound replaced each time, and the 0x100 case returning None with bound unchanged — consistent with canon.

## Row 2 — 00b38ba0 (CopyParticlesFromSource): **PASS**

Element-by-element:
- Record size/layout: canon BB6B90Particle = f32 Y, f32 X, f32 Scalar, f32 Z, then i32 unk10/unk14/unk18/unk1C = 0x20 bytes. Port ParticleRecord = y, x, scalar, z (f32) + extra: [i32; 4] = 16 + 16 = 0x20 bytes, same field order. ✔
- Copy: canon `memmove(dest, src, active * 0x20)` copies whole records including the 4 int fields. Port `copy_from_slice` on whole ParticleRecords copies floats + extra. ✔ Test `particle_fill_literals` (read) asserts dest[0] equals the source record including extra [5,6,7,8].
- Active count: canon `active = data->m_uiActive`; in the seam the source slice length stands for m_uiActive. Port's extra `.min(dest.len())` is a dest-capacity safety clamp: it changes nothing whenever active ≤ dest capacity (the only defined-behaviour case; canon writing past the dest buffer would be UB, out of scope).
- Max / caching: canon GetMaxParticles reads the shared global DAT_012007b8, sets it only when it is 0, to (renderer level ≥ 2 → 114, else 40), and returns it — first call wins, and the same global backs GetMaxCount. Port takes the cache as a shared `&mut u32` seam: sets it only when `*cache == 0`, with the identical ≥2 → 114 / else 40 rule, then uses `*cache` as max. Identical condition, constants, and first-call-wins behaviour. Call order also matches: canon calls GetMaxParticles after the memmove; port evaluates the cache after the copy. Test `particle_max_cache_first_call_wins` (read) asserts a level-1 first call caches 40 and a later level-2 call still fills only to 40.
- Fill loop: canon `i = active; if (i < max) while (max > i) { Y=0; X=0; Scalar=-100000; Z=0; ++i; }`. Port `i = active; while i < max && i < dest.len() { y=0.0; x=0.0; scalar=-100000.0; z=0.0; i+=1; }`. Field assignment order (Y, X, Scalar, Z), all four constants (0, 0, -100000, 0), and increment position match verbatim. The added `i < dest.len()` guard is the same dest-capacity clamp as above (inert in all defined cases). Only the float fields are written — the int/extra fields of filled slots are left untouched, exactly as canon (canon assigns only the 4 float members). Test asserts filled slots keep extra=[9;4] and slot 40 (level-1 max) stays untouched.

## Verdict summary
- 00b382c0: **PASS** (element judgment; Replace semantics, both cases, order and constants exact; canon default is UB, out of scope).
- 00b38ba0: **PASS** (element judgment; 0x20-byte whole-record copy, float-only fill in canon order with canon constants, shared-cache first-call-wins max 114/40 exact).
- No conditional passes. No ledger flips by this lane.
- Outstanding: RA-50's own scoped test leg was stopped by the execution-risk flag described above — a test finisher lane is needed to run `cargo test -p fo3_gamebryo_core b010_shader` at ead1bfa and record the real result.

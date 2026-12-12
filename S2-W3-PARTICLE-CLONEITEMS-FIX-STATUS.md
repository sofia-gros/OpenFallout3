# S2-W3-PARTICLE-CLONEITEMS-FIX — status

Lane: fix 00abf400 CloneItems only. Worktree PC A:\Project\openfo3-s2-w27 branch port/s2-w27 base 15b6c8f.
Started 2026-12-05 05:42 JST.

## Result: COMPLETE — commit a0b3c97 (local only, on 15b6c8f, branch port/s2-w27)

## Progress
- [x] Read RA NOT-PASS record (4 divergences) + ARB settlement.
- [x] Re-disassemble 0xabf400 + helpers (0xbea7b0 lookup, 0xabf2a0 SetSkinGeom, 0xac5ed0 base) from real exe.
- [x] Implement fixes (scoped/additive), naming grep clean, diff reviewed on PC before commit.
- [x] Commit a0b3c97; committed blob IDs match the VM originals exactly.
- [x] VM cargo check of the commit: exit 0, warnings only pre-existing outside the particle files.

## Per-divergence closure
1. **Base call position/conditionality — CLOSED.** Canon: `call 0xac5ed0`
   at 0xabf40b, first and unconditional. Port: `clone_items` now records
   the base call as its FIRST statement via the new CloneProcess counter
   `base_clone_items_calls` — the process is the call's argument and
   exists on every run, so the record is unconditional, including runs
   where the emitter clone is absent. The old late/conditional
   `output.base_clone_calls += 1` (the same single base call, misplaced)
   is removed; no other row used that line.
2. **Output-emitter use — CLOSED.** Canon: the this-lookup's out slot is
   zero-initialised (0xabf41b), the lookup 0xbea7b0 writes it only on a
   hit (0xbea7f9) and its success byte is never tested, so on a miss the
   output is NULL and SetSkinGeom is still called with it as `this`;
   SetSkinGeom dereferences `this` (`lea ecx,[ebp+0x54]; call 0xabee90`,
   0xabf2c4) — i.e. canon dereferences the null output at the first
   present item, and never dereferences it when no present item exists.
   Port: the lookup is performed before the loop with its success
   deliberately untested (new `CloneProcess::lookup_emitter_clone`), and
   at each registration the output is obtained with `expect(...)` — the
   panic fires exactly where canon would dereference the absent output,
   and never when no present item is registered. No early return remains.
3. **Loop bound — CLOSED.** Canon: bound = u16 at [this+0x60], re-read
   at the head (0xabf424) and tail (0xabf462), array reloaded per
   iteration (0xabf435). Port: new `MeshEmitter::geometry_count: u16`
   field — the count stored beside the array, its own representation,
   so count and array length can differ. The loop condition re-reads
   the field every iteration and the array element is fetched per
   iteration. The field is maintained where canon's container count
   moves: set_skin_geom (+1 per registration), clone_emitter (copied),
   destroy (reset to 0).
4. **Null-item skip — CLOSED.** Canon: `test ebx,ebx; je` at 0xabf43b
   skips null entries with no lookup/registration. Port: clone_items'
   parallel item entries are now `&[Option<u32>]`; a None entry is a
   null array entry and is skipped in the loop body with no geometry
   lookup and no registration — real behaviour, not an assertion. The
   old "structural" doc note is deleted.

## Blast radius
- Diff = 2 files only (particle_mesh_emitter.rs, particle_system.rs),
  hunks enumerated in the commit; every change is additive except the
  clone_items body/signature itself and the removal of the misplaced
  base-counter line.
- The other 6 BATCH-44 RTTI rows' code (class-name chains, the pinned
  emitter class id, the static-init forward) is untouched.
- set_skin_geom / destroy / clone_emitter gained only the geometry_count
  bookkeeping alongside their existing, proven operations (slot append,
  wrapper build, flag setting, array clears, member copies unchanged);
  is_equal, link_object, the emit paths and viewer strings are
  untouched and still key off the slot array as before.
- clone_items has no callers anywhere in the crate (git grep verified),
  so its signature change (`&[u32]` -> `&[Option<u32>]`) is contained.
  MeshEmitter's one struct-literal construction (particles.rs) uses
  `..Default::default()`, so the new field breaks nothing.
- No ledger rows flipped. No PC builds/tests run.

## Verification
- Commit: a0b3c97 on PC A:\Project\openfo3-s2-w27, parent 15b6c8f, local only.
- Blob IDs: particle_mesh_emitter.rs ff8cc91e7d74af244d263c868b30f8636594389d,
  particle_system.rs cde540bf98d269a341ab1cff80f4fbcb3c2b4293 — both equal
  `git hash-object` of the VM originals.
- Naming grep over both edited files (and the reviewed diff):
  FUN_/DAT_/Cls_/GlobalObjectO2 = 0 matches.
- VM cargo check: PC `git archive a0b3c97` tar SHA-256
  62c12c4673e9a066443a691abf5997fdf024389d19bad7c2d719a964d6511ae4 verified
  after scp; `flock -w 1800 ~/workspace/.cargo-build.lock env
  CARGO_BUILD_JOBS=2 cargo check -p fo3_render` (toolchain 1.99.1) =
  exit 0 in 57.8 s; 8 warnings, all pre-existing in scene/actor.rs,
  post.rs, ui/pipeline.rs, animation.rs / fo3_esm — zero in the particle
  files.

## Binary evidence (own objdump of the real exe, 2026-12-05)
- 0xabf400 CloneItems: `push ebp(process); esi=this; call 0xac5ed0` FIRST and
  unconditional (0xabf408-0xabf40b), before any lookup.
- This-lookup: out slot at [esp+0x14] is ZERO-INITIALISED before the call
  (`xor edi,edi; mov [esp+0x1c],edi`, 0xabf418/0xabf41b), then
  `call 0xbea7b0` (map=[process+0], key=this) at 0xabf41f; the returned
  success byte is NEVER tested. Loop head loads the out slot
  (`mov ecx,[esp+0x14]`, 0xabf42a) and each SetSkinGeom call reloads it as
  `this` (0xabf459).
- Lookup 0xbea7b0 writes the out slot ONLY on success (0xbea7f9
  `mov [ecx],eax` on the hit path); on a miss it returns al=0 and leaves the
  out slot untouched. So on a this-lookup miss the output value is the
  pre-zeroed NULL, and canon passes that null as SetSkinGeom's `this`.
- SetSkinGeom 0xabf2a0 dereferences its `this`: `lea ecx,[ebp+0x54]; call
  0xabee90` (0xabf2c4) plus the container accesses that follow — with a null
  `this` it accesses address 0x54 onward, i.e. canon dereferences the null
  output the first time a present item is registered. If the count is 0 or
  every entry is null, SetSkinGeom is never called and nothing is
  dereferenced. => Port model: keep the lookup result as an Option, and
  unwrap it AT THE POINT OF USE inside the loop (crash-equivalent exactly
  where canon dereferences), never as an up-front guard.
- Loop: bound `movzwl [esi+0x60]` re-read at the head (0xabf424) and at the
  tail (0xabf462); array pointer [esi+0x58] reloaded per iteration
  (0xabf435); item = [array + i*4]; `test ebx,ebx; je` skip at 0xabf43b.
- Per item: lookup tested (0xabf44d) — hit pushes the mapped out object
  (0xabf451), miss pushes the original item (0xabf458); `call 0xabf2a0`
  with ecx = this-lookup out value. `ret 4`.
- Base 0xac5ed0 (for context): calls its own base, does its own untested
  this-lookup, and stores into [output+0x10] — its internal behaviour is a
  separate row; for THIS row the base element is the call itself, first and
  unconditional.

## Fix design
1. Base first/unconditional: new CloneProcess counter
   `base_clone_items_calls`, incremented as clone_items' first statement
   (the process is the call's argument and exists on every run, so the
   record is as unconditional as canon's call). The old late, conditional
   `output.base_clone_calls += 1` (the same single base call, misplaced)
   is removed.
2. Output use: pre-loop lookup performed and its success deliberately not
   tested (mirrors canon); per present item the output is obtained with
   `expect(...)` at the registration point — panics only where canon
   would dereference the null out value.
3. Loop bound: new MeshEmitter field `geometry_count: u16` — the count
   stored beside the geometry array, independent of the array. The loop
   condition re-reads the field every iteration and the array element is
   fetched per iteration. Maintained by set_skin_geom (+1 per
   registration), clone_emitter (copied), destroy (reset to 0).
4. Null skip: clone_items' parallel item-id entries become
   `&[Option<u32>]`; a None entry is a null array entry and is skipped
   with no lookup and no registration. clone_items has no callers in the
   crate (verified by git grep), so the signature change is contained.
- [ ] Read current port clone_items + CloneProcess + emitter model.
- [ ] Implement fixes (scoped/additive).
- [ ] Naming grep, diff review, PC commit (local only).
- [ ] VM cargo check of commit.

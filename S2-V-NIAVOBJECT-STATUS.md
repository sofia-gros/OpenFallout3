# S2-V-NIAVOBJECT verification status

- Lane: S2-V-NIAVOBJECT (verification, Step C protocol), target commit
  c41ddb3 on A:\Project\openfo3-s2-w16 (branch port/s2-w16), tree clean,
  HEAD verified via git log. Lane status: S2-W2-NIAVOBJECT-STATUS.md.
- Canon scope (per lane status + ledgers): niavobject.cpp (ledger-G067:
  divergent 2 / missing 35 / +1 modernization out of scope), ninode.cpp
  (ledger-G068: divergent 2 / missing 31 / +2 modernization out of scope).
  Files: crates/fo3_gamebryo_core/src/scene_graph.rs (new),
  crates/fo3_gamebryo_core/src/lib.rs (NiBound::set/merge),
  crates/fo3_nif/src/blocks/node.rs (read_streamed / write_binary).
- **Verdict: NOT flipped.** Re-audit found 3 named element mismatches
  (one affecting 2 rows) and the scoped build/test FAILS (1 compile
  error in fo3_nif; 1 failing test in fo3_gamebryo_core).

## Independent re-audit

### Divergent rows

- **00826d00 niavobject LoadBinary — PASS, element-exact.**
  NiAVObject::read_streamed reproduces every canon element in order:
  format < 28 → u16 flags else u32; version < 0x0401000b remap
  (flags & ~7) << 1 | (low & 7); version < 0x0401000c remap — port's
  `flags &= !0xff` verified equivalent to canon's `flagsByte = 0`
  (flagsByte is the low byte of the flags union, decomp niavobject.cpp
  struct LoadObject + body @fnv 0x00a5a510), then &= ~0x80, |= low & 15,
  |= 0x70; version < 0x05000001 remap (flags & ~255) << 1 | (u8)low;
  translation / rotation / scale reads; version < 0x05000013 legacy
  branch (mode = (flags >> 1) & 7, flags = (flags >> 3) & 0xfffe |
  (low & 1), old-translation read, property-list read, enabled read
  u32 if version < 0x04010000 else u8, NiCollisionSwitch + !((flags>>3)
  & 1) → mode = 4, request created iff enabled || old_translation != 0
  || mode != 2); else property list + collision link reads;
  version < 0x0a000102 legacy flags saved + flags &= 0x3f;
  version < 0x0a000106 convert flag on the legacy request;
  version < 0x14000004 flags &= ~0x40; final
  flags = (flags & ~0x10) | 0x8000e. The legacy-collision object
  creation itself is the lane's disclosed modelling (returns a
  LegacyCollisionRequest), not claimed proven.
- **00827480 niavobject-file LoadedNode ReadFromStream — PASS on its
  elements.** NiNode::read_streamed reads child count + child links and,
  for version >= 0x05000013, the controller link; the < 0x04010008
  add-path distinction is child-container mechanics (both arms append
  the loaded child), not counted per the ledger's own note on
  refcount mechanics.
- **0082db60 ninode LoadBinary + 0082e780 ReadChildListFromStream —
  MISMATCH in the port's canon path (NiNode::read_streamed):**
  1. The canon final element `flags &= ~0x00200000` (0082db60) is
     missing from read_streamed; the clear exists only in the one-pass
     NiNode::read. For modern versions the AV final normalization
     (flags & ~0x10) | 0x8000e does not clear bit 0x200000, so a set
     bit survives read_streamed where canon clears it.
  2. Canon 0082e780 reads the effects count and that many link entries
     and discards them (both version arms). read_streamed does not
     consume the effects count or entries at all (returns
     effects: Vec::new()), so the stream position after the call
     diverges from canon. The lane status's claim that the discard is
     "reproduced (effects not read there)" mischaracterizes this:
     canon's discard consumes the stream.
  3. read_streamed retains the port-only `num_children > 65536` error
     guard; canon has no such guard (same class as the NIOBJECTNET
     4096-guard mismatch).
  (NiNode::read keeps the guards and stores effects for existing
  consumers — disclosed by the lane — but read is not the canon path
  the lane added for these rows.)

### Missing rows — spot-checks (10, all PASS unless noted)

- 008264f0 Update: slot-42 downward dispatch + collision-object
  (+0x18) slot-63 call modelled as collision_update_calls counter
  (disclosed shell modelling). PASS.
- 00826720 ProcessClone: base registration, property-list clone when
  non-empty, collision ProcessClone. PASS.
- **00826c40 selective-flag derivation — values PASS, one interface
  element differs:** canon computes bRigid = !HasTransformController
  && !GetBit(0x80, 7); local transforms = !bRigid when input false;
  bSelectiveUpdate = property-controller || transforms ||
  controller-chain; SetBit writes masks 2 / 4 / 8 / 0x10 (SetBit is
  mask-based, decomp niavobject.cpp:2185). Port code computes the same
  values and writes the same masks via set_flag_bit. BUT canon passes
  bSelectiveUpdateTransforms BY VALUE (caller's variable unchanged);
  the port takes `&mut bool` and writes the recomputed value back to
  the caller.
- **00826830 UpdateDownwardPassIfSelective — MISMATCH (gate bits):**
  canon gates on GetSelectiveUpdateTransforms() and
  GetSelectiveUpdate(), i.e. masks 0x4 (bit 2) and 0x2 (bit 1) per the
  SetBit masks of 00826c40. The port's accessors read
  selective_update_transforms() = bit 3 and selective_update() =
  bit 2 — shifted one bit, and inconsistent with the port's own
  derive_selective_update_flags writes (bits 1/2). The save/restore
  of the enabled flag, the controller call, and the
  selective && !render → downward pass + world bound sequence
  otherwise match the trace.
- 0082d750 ApplyTransformToChildren: kM1 = R^T * (kMat * R) via the
  transposed multiply (nimatrix3 @fnv 0x00a588a0), kT1 =
  (R^T * (kMat * t + kTrn − t)) / scale when on-left, else the raw
  matrix/translation; every child applied with on-left = true. PASS.
- 0082daa0 NiNode CopyMemberData: base copy first, then per-child
  MakeClone installed at the same index (set_child_at). PASS.
- 0082db90 NiNode UpdateDownwardPass: controllers gate, world data,
  flags |= 1 from flag byte bit 0, two-phase bound Set (first nonzero
  child, EnsureWorldBound + GetBound Set, index advance + break) /
  Merge gated !Bound13 && Bound19 — bound_phase_one/two reproduce
  this exactly (port's extra ensure-before-merge is idempotent when
  the bound exists). PASS.
- 0082dcf0 UpdateSelectedDownwardPass: controller flag saved /
  replaced by (flags >> 3) & 1 / restored; world data gated on
  TransformFlag && !forceUpdate; selected-only dispatch with rigid
  branch; phase-1 Set gated on updateBounds; phase-2 Merge gated
  !13 && 19. PASS.
- 0082dee0 UpdateTransformAndBounds + 0082e110
  UpdateWorldBoundFromChildren: same two-phase bound logic, transform
  gate on world data. PASS.
- 0082e3b0 GetObjectByName: self first, then children depth-first,
  first match. PASS.
- Version ladder (in-scope behaviour): all gates of 00826d00 checked
  above; NiNode controller gate >= 0x05000013 checked; flag helpers
  verified against ninode_packet_decls.h (Selected bit 1, Transform
  bit 2, Rigid bit 4, Bound13, Bound19; set_bound_object toggles
  0x80000 = bit 19); DEFAULT_OBJECT_FLAGS 0x0008000e consistent with
  the canon final normalization + bound bit.

### Constants / binary-read values

- Flag masks and the 0x8000e final normalization verified against the
  decomp bodies and decls header directly (above). No other
  binary-read constants were claimed by the lane for these rows.

### Modelled / unproven items (disclosed by the lane, NOT proven)

1. Viewer-string literal names: runtime-initialized globals (zero in
   the file image, PE-dump verified by the lane); entry order,
   conditions, values and the two confirmed literals ("NiNode",
   "m_bVisual") are exact, remaining names descriptive. Recorded as
   modelled.
2. NiBound::Merge and NiAVObject::ApplyTransform bodies belong to
   other canon files; implemented with standard sphere-merge /
   transform-compose semantics. Modelled.
3. NiStream two-phase load vs the port's one-pass parse (see the
   0082db60/0082e780 mismatches above).
4. Shell-attributed rows (0083bf50 +0x18 byte setter, slot-63 call in
   Update 008264f0, InsertChild wrapper 0082d700) implemented from
   ledger-trace observable operations. Modelled.

### Naming

- Clean: verifier grep for FUN_ / DAT_ / Cls_ / param_ / unk_ over
  all 3 changed files (scene_graph.rs, lib.rs, node.rs) = 0 matches.

## Scoped build + test (PC, windowless)

- Disk before build: A: 108.52 GB / C: 32.65 GB free (floor 30 GB OK).
- CARGO_TARGET_DIR=A:\tmp\s2t-w16 (private), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- `cargo check -p fo3_gamebryo_core` — PASS (exit 0).
- `cargo check -p fo3_nif` — FAIL (exit 101): 1 error, unexpected
  closing delimiter `}` at crates/fo3_nif/src/blocks/node.rs:255
  (extra closing brace after impl NiAVObject). 0 fo3_nif tests ran.
- `cargo test -p fo3_gamebryo_core` — FAIL: **19 passed / 1 failed /
  0 ignored**. Failing: scene_graph::tests::selective_flag_derivation
  (panicked at scene_graph.rs:2425, `assertion failed: transforms`).
  The lane's test contradicts canon 00826c40: with no controllers
  canon yields rigid = true, transforms = false, selective = false
  and only mask 0x10 set on the object; the test expects transforms
  and selective raised with masks 2 and 4 set. (The port code's
  computed values match canon; the test's expectations do not.)

## Fix list for a follow-up lane

1. node.rs: remove the extra `}` at line 255 (fo3_nif compile error).
2. NiNode::read_streamed: add the `flags &= !0x0020_0000` clear
   (0082db60); consume the effects count + entries and discard them
   (0082e780); drop the port-only num_children > 65536 guard from
   the canon path.
3. scene_graph.rs selective accessors: selective_update() must read
   bit 1 (mask 0x2) and selective_update_transforms() bit 2
   (mask 0x4) to match canon's SetBit masks (00826c40/00826830);
   audit other readers of these accessors for the same shift.
4. derive_selective_update_flags: match canon's by-value semantics
   for the transforms parameter (do not write the recomputed value
   back to the caller), or record the deviation explicitly.
5. Fix the selective_flag_derivation test to canon's expected values
   (no controllers → rigid true, transforms false, selective false,
   flags: only 0x10 set among masks 2/4/8/0x10).
Then S2-V-NIAVOBJECT re-run.

S2-V-NIAVOBJECT done; slot released.

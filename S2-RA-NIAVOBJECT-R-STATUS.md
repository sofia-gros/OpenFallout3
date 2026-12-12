# S2-RA-NIAVOBJECT-R scoped re-audit status

- Lane: S2-RA-NIAVOBJECT-R (VM re-audit only, NEW PROTOCOL — no
  builds/tests run in this lane). Target: fix commit f6a3315 on
  A:\Project\openfo3-s2-w16 (branch port/s2-w16), stacked on c41ddb3;
  HEAD and clean tree verified via read-only PC git. Diff audited in
  full (2 files, 34 insertions / 29 deletions — matches the FIX1
  lane's recorded diffstat).
- Scope: ONLY the elements changed by NIAVOBJECT-FIX1, against the
  original audit S2-V-NIAVOBJECT-STATUS.md. The rest of the original
  re-audit stands untouched.
- **Verdict: PASS** — all 5 scoped items element-exact vs canon.
  Row flip rests on this element PASS plus the coordinator's batch
  build (the brace fix and the corrected test are not build-verified
  in this lane, by protocol).

## Per-item re-audit

1. **read_streamed (0082db60 / 0082e780) — PASS.**
   - Canon (f3_decomp ninode.cpp, read directly): 0082db60
     (@fnv 0x00a5dd40) = NiAVObject::LoadBinary, two
     ReadUnsignedInteger calls, then flags field (+0x30) &=
     ~0x00200000. 0082e780 (@fnv 0x00a5e9d0,
     ReadChildListFromStream) = child count + child entries, then
     effects count + that many entries read and discarded; both
     version arms (< 0x4010008 and >=) are the identical discard
     loop, so the port's single unconditional loop is
     element-equivalent.
   - Port (node.rs read_streamed @ f6a3315): children count +
     i32 entries; effects count (u32) + that many i32 entries read
     and discarded (returned effects stays Vec::new()); then
     `av.flags &= !0x0020_0000` — exact mask on the AV flags field.
     Stream position after the call now matches canon's total
     consumption. Placement note (not a mismatch): canon's clear
     sits in LoadBinary right after the two count reads, the port
     clears after the effects entries and before the controller
     link read; no intervening operation reads or writes flags and
     the controller read does not touch flags, so the final flags
     value and stream position are identical — within the original
     audit's disclosed two-phase → one-pass modelling.
   - The port-only `num_children > 65536` error guard is removed
     from read_streamed (diff-verified; no replacement guard).
     The guards in the one-pass NiNode::read are unchanged and out
     of scope, as in the original audit.
2. **Selective gates (00826830) — PASS.** Canon derive writes are
   mask-based SetBit calls (niavobject.cpp @fnv 0x00a5a450:
   SetBit(selective, 2), SetBit(transforms, 4), SetBit(property,
   8), SetBit(true, 0x10); SetBit is mask-based, decomp line 2185).
   Port accessors now read exactly those masks:
   selective_update() = (flags >> 1) & 1 (mask 0x2, bit 1),
   selective_update_transforms() = (flags >> 2) & 1 (mask 0x4,
   bit 2) — consistent with the port's own derive writes
   (set_flag_bit(selective, 2) / (transforms, 4) / (property, 8) /
   (true, 0x10)) and with node_set_selective_update_flags' writes
   (same masks). Reader audit on the fixed tree: the only readers
   of the two accessors are in update_downward_pass_if_selective
   itself (enabled-flag save/replace/restore + selective &&
   !render gate) — no other reader carries the old shift. Doc bit
   numbers updated to match (2 and 1).
3. **00826c40 by-value parameter — PASS.** Canon signature
   (@fnv 0x00a5a450): (bool& selective, bool transforms BY VALUE,
   bool& rigid); the local raise `transforms = !rigid` never
   propagates to the caller. Port derive_selective_update_flags
   now takes `selective_update_transforms: bool`, copies it to a
   local `transforms`, raises the local when false, and feeds the
   selective result and the mask-4 write from the local — no
   write-back anywhere. Caller change preserves canon's flow:
   set_selective_update_flags itself now takes the transforms
   input by value (matching canon NiNode::SetSelectiveUpdateFlags
   at ninode.cpp:2053, also (bool&, bool, bool&)), keeps its own
   local, passes &mut local only to the separate node branch
   (node_set_selective_update_flags — the distinct node bottom-up
   row, unchanged, not 00826c40) and the local by value to the
   derive branch. Derivation values themselves unchanged from the
   original audit's PASS (rigid = !HasTransformController &&
   !GetBit(0x80, 7); selective = property || transforms || chain).
4. **Brace removal — PASS (syntax only).** The node.rs hunk removes
   exactly the one extra closing `}` after impl NiAVObject (the
   fo3_nif compile error at old line 255); no other token changes
   in the hunk. Build confirmation is the coordinator batch's, per
   protocol.
5. **Corrected test (TEST-DATA check) — PASS.** Canon values for
   the no-controller case (per 00826c40 trace + the original
   verifier's record): rigid true, transforms raised only to
   !rigid = false, selective false, masks 2 / 4 / 8 clear, only
   0x10 set. The fixed selective_flag_derivation test now asserts
   exactly that: assert!(rigid), assert!(!selective),
   flags & 2 == 0, flags & 4 == 0, flags & 8 == 0,
   flags & 0x10 != 0; the call site passes the transforms input
   by value per item 3 (the test's own `transforms` binding is now
   immutable false and is no longer asserted raised). No code was
   changed to fit the test — the derive code's computed values
   already matched canon in the original audit.

## Naming

- Clean: grep for FUN_ / DAT_ / Cls_ / param_ / unk_ /
  GlobalObject over all added lines of the f6a3315 diff = 0
  matches.

S2-RA-NIAVOBJECT-R done.

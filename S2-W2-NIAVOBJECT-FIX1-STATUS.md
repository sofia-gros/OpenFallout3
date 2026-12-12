# S2-W2-NIAVOBJECT-FIX1 lane status

- Lane: S2-W2-NIAVOBJECT-FIX1, worktree A:\Project\openfo3-s2-w16
  (branch port/s2-w16), stacked on c41ddb3 (verified via git log,
  tree clean before edits).
- **COMPLETE 2026-12-05 — local commit f6a3315, tree clean, no push.**
  No builds/tests in this lane (verification follows the pipeline:
  VM re-audit of changed elements → VM cargo check → PC batch).
- Canon verified FIRST against f3_decomp (units.json + bodies):
  - 0082db60 ninode.cpp @fnv 0x00a5dd40: NiAVObject::LoadBinary, two
    ReadUnsignedInteger calls, then flags field &= ~0x00200000.
  - 0082e780 ninode.cpp @fnv 0x00a5e9d0 (ReadChildListFromStream):
    child count + child entries, then effects count + that many
    entries read and discarded (both version arms identical).
  - 00826c40 niavobject.cpp @fnv 0x00a5a450: signature
    (bool& selective, bool transforms BY VALUE, bool& rigid);
    rigid = !HasTransformController && !GetBit(0x80, 7); false
    transforms input raised to !rigid; selective = property
    controllers || transforms || controller chain; SetBit masks
    2 / 4 / 8 / 0x10.
  - 00826830 niavobject.cpp @fnv 0x00a59fd0: gates on the selective
    transforms / selective accessors (masks 0x4 / 0x2 per the
    00826c40 SetBit writes).

## Per-item disposition (all 5 verifier items FIXED)

1. **0082db60/0082e780 NiNode::read_streamed** (fo3_nif
   blocks/node.rs): added `av.flags &= !0x0020_0000` after the child
   and effects reads; the effects count + that many i32 entries are
   now read and discarded (stream position matches canon); the
   port-only `num_children > 65536` guard removed from the canon
   path. Doc comment updated to match. (One-pass NiNode::read
   unchanged — it already had the clear and stores effects.)
2. **00826830 selective gates** (scene_graph.rs):
   `selective_update()` now reads bit 1 (mask 0x2) and
   `selective_update_transforms()` bit 2 (mask 0x4), consistent
   with the derive writes. Audit: the only readers of these
   accessors are in `update_downward_pass_if_selective` itself;
   its doc bit numbers updated (3→2, 2→1). No other readers.
3. **00826c40 by-value transforms** (scene_graph.rs):
   `derive_selective_update_flags` now takes
   `selective_update_transforms: bool` by value; the recomputed
   value feeds the selective result and the mask-4 flag write but
   is no longer written back to the caller. Caller
   `set_selective_update_flags` passes its local by value on the
   derivation branch (the node branch keeps its own &mut local,
   unchanged — that is the separate node bottom-up row, not
   00826c40).
4. **node.rs extra brace**: removed the extra closing `}` after
   impl NiAVObject (was line 255/256 area; fo3_nif check failure).
5. **Defective test `selective_flag_derivation`** (TEST-DATA fix
   only, no code change to fit it): expectations corrected to the
   canon values the verifier recorded — no controllers → rigid
   true, selective false, flags: masks 2 / 4 / 8 clear, only mask
   0x10 set. The call site now passes the transforms input by
   value per fix 3.

Nothing else changed: git diff = 2 files, 34 insertions /
29 deletions (incl. doc lines). SHA-256 of both files verified
identical on the PC after scp (node.rs 882451a7…, scene_graph.rs
23c499cc…). Naming: no decompiler identifiers in added lines.
Ready for S2-V-NIAVOBJECT re-run.

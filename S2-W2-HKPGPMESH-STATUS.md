# S2-W2-HKPGPMESH lane status — FINAL

Worktree: A:\Project\openfo3-s2-w24 (branch port/s2-w24) @ 2413b32 base.
Commit: **bce9e9b** (local only, no push). NO builds/tests in this lane
(coordinator verification queue). Static review only (no rustc on VM);
one Rust precedence bug class (`x & mask == 0`) caught and fixed in
review before commit. SHA-256 of both transferred files verified on PC.

Canon file: src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp
Ledger: audit/chunks/ledger-G145.tsv — 159 rows: 4 modernization (audit),
155 missing. Decomp source (primary draft source):
f3_decomp/.../geometryprocessing/mesh/hkgpmesh.cpp (19,185 lines,
160 functions); ledger traces used as check — matched the decomp bodies
verbatim for every implemented row.

## Implemented: 17 rows — new crates/fo3_physics/src/geometry_mesh.rs
(+ `pub mod geometry_mesh;` in lib.rs)
Triangle validation family (drafted from decomp bodies; the two
diagnostic reporter calls in canon only set the checker's degenerate
flag, which the port models as that flag):
- 00e11710 TriangleChecker check + plane construction
- 00e118e0 three-block wrapper for the same check
- 00e11910 hit-normal computation (position field at word offset 4)
- 00e19cf0 hull-triangle creation (marker -1, zeroed links, plane via
  the checker with reporting on; pool allocation replaced by an owned
  return value — allocation is substrate, computation is verbatim)
Packed-link edge topology family (link word = edge index in low 2 bits
+ triangle identity in the rest; port encodes triangle as slot+1 in
those bits, preserving the null test):
- 00e13910 FlipEdge
- 00e12e10 UnbindEdgePair (incl. the shared bind-pair helper semantics)
- 00e15ab0 RemoveEdge (notify kept as a callback seam: canon calls the
  mesh's per-triangle recompute, whose body is not a separate row)
- 00e13f10 hull RemoveTriangle (incl. the unlink helper)
Pure query / utility rows:
- 00e12160 TriangleHasVertexAtPoint (exact xyz equality, 3 vertices)
- 00e122d0 FindEdge (face scan, prev-starting-at-2 edge walk)
- 00e12640 vertex-position gather (returns strided count; canon's
  uninitialized tail slots are zero-filled in Rust)
- 00e12920 all-edge-flags-marked test (flag & 0xfffffffc == 0 -> false)
- 00e12140 guarded list copy of secondary value over primary value
- 00e11b00 hull vertex scaling (component-wise mul4 over all vertices;
  the following face-update and statistics-update calls are kept as
  callback seams — their bodies are not rows of this file)
- 00e21d40 larger-dot vector select (ties return the second vector)
- 00e21ed0 dominant-vertex select (output w bits = 0x3f000000 | index)
- 00e221e0 closest-point collector update (the closest-point-on-
  triangle routine it calls belongs to another canon file; kept as an
  injected function seam, call order and record-on-improve verbatim)

## Substrate judgements — SUBMITTED FOR COORDINATOR ARBITRATION
(rule 5: not silently skipped, not force-implemented. The audit ruled
all 155 in scope; on re-read of the decomp bodies these rows contain no
geometry computation at all — they are the Havok container/allocator/
diagnostic layer, i.e. the same category as the 4 rows the audit
itself classified modernization. Evidence = the decomp body of each.)
- Allocator/pool/array bodies: 00e22970 (array grow + memcpy of
  0x30-byte items), 00e229f0 (same for ints), 00e234e0 FreeAllItems
  (free loop), 00e23860 hkArrayPtr::FreeAllBlocks, 00e23a60
  hkArrayPtr::Assign, 00e23af0 ClearAndFree, 00e23cf0
  ClearAndFreeItems, 00e24760 ClearAndFreeBuffer, 00e24140 pool
  PushFront, 00e241a0 pool node allocation (used by the implemented
  00e19cf0, where the port returns an owned value instead).
- Destructors / lifetime forwarders: 00e22450, 00e22500, 00e22db0,
  00e23c70 (dtor + conditional deallocate), 00e238e0 and 00e24a80
  (two-call forwarders into free/process routines), 00e22470
  (one-line virtual Forward forwarder).
- Plain field-copy assignments: 00e22ec0 (copies 14 int fields),
  00e23080 (state-block field copy).
- Diagnostic-only: 00e22520 (formats an error message and reports it;
  no computation), 00e21ce0 ReportNotImplemented, 00e14b30 CheckError
  (queries an external error flag and reports via the error object).

## Remainder: 116 rows NOT implemented in this lane (itemized)
(17 implemented + 22 substrate candidates + 116 remainder = 155)
Large intertwined hull/mesh construction, repair, cutting, merging,
triangulation and broadphase families whose bodies (up to ~700 lines
each) operate on the full Havok object model with cross-file calls;
they remain missing and need dedicated follow-up lanes:
00e11a60, 00e11a90, 00e11e10, 00e120e0, 00e121c0, 00e12260, 00e12360,
00e124d0, 00e126c0, 00e12890, 00e12960, 00e12bc0, 00e13210, 00e13660,
00e136c0, 00e13750, 00e13870, 00e13b00, 00e13fa0, 00e14160, 00e142d0,
00e144d0, 00e14620, 00e14a90, 00e14bd0, 00e14d10, 00e14fa0, 00e14fe0,
00e15020, 00e150e0, 00e15220, 00e153f0, 00e155b0, 00e157f0, 00e15830,
00e15e50, 00e160f0, 00e16e50, 00e17010, 00e175b0, 00e17b00, 00e17f40,
00e18a50, 00e18ed0, 00e191a0, 00e1a7a0, 00e1aec0, 00e1b750, 00e1b820,
00e1bd30, 00e1ce10, 00e1d900, 00e1d960, 00e1de00, 00e1f360, 00e1f4e0,
00e21100, 00e21dd0, 00e21e00, 00e21e30, 00e21e60, 00e21fc0, 00e22050,
00e22270, 00e22320, 00e22480, 00e224d0, 00e22580, 00e22640, 00e226b0,
00e227f0, 00e22a50, 00e22c80, 00e22ca0, 00e22d80, 00e22de0, 00e22f20,
00e22f90, 00e23530, 00e235d0, 00e23670, 00e23710, 00e237b0, 00e23800,
00e23900, 00e239c0, 00e23a10, 00e23b50, 00e23bb0, 00e23d70, 00e23df0,
00e24200, 00e24650, 00e247a0, 00e247c0, 00e24850, 00e248b0, 00e24aa0,
00e24b70, 00e24de0, 00e24f70, 00e24fa0, 00e25570, 00e25ba0, 00e25cd0,
00e25f00, 00e25fb0, 00e26010, 00e27400, 00e27450, 00e275d0, 00e27850,
00e27ae0, 00e27b50, 00e27c90, 00e27df0.
Notes on specific remainder rows: 00e11a60 / 00e157f0 / 00e191a0 depend
on an unidentified global vector constant (never invent — needs binary
arbitration); 00e22320 RayCastBody depends on an unidentified plane
constant and an external point-in-triangle routine; 00e224d0 is a
one-line threshold wrapper over an external Evaluate routine.

# S2-RA-60 STATUS — single-row re-audit of row 00e1de00 (build_caps), canon src/havok/hkgpmesh.cpp (G145)

Lane: RA-60 (judge only; no port code modified, no ledger flips)
Target: commit f7a1830 in ~/workspace/openfallout3/vv-49/clone (VV-49 fix on top of be9aa30)
Owner pre-authorization on record (2026-11-26 standing; reaffirmed 2026-12-07 14:57 + 18:35 + 18:39). No execution-risk flag hit this lane.
Coordinator notice 2026-12-07 18:57 (NiSprintf abort() modelling replaced by the "bug-fixed" special classification) noted; it does not touch this row — no format-overflow element exists in build_caps, and no verdict language below relies on the replaced ruling.
Method: canon body read in full by this lane from f3_decomp hkgpmesh.cpp @fnv 0x00e1de00 (line 14337 to body end), plus the supporting type definitions at lines 14083–14305 (Inner, PooledRec/RecPayload, BoundaryEdge, TriNode, MeshPoolView); port fix diff be9aa30..f7a1830 read in full; b082_mesh_build.rs (fixed form) and b082_mesh_build_check.rs read in full.

## VERDICT: 00e1de00 build_caps — PASS
Both RA-57 differing elements are fixed, and the full trace re-confirms. The file hkgpmesh.cpp therefore stands at **58/58** and enters the merge queue.

## Element evidence

### Fixed element 1 — entry call order (FIXED)
Canon: `bool ptr = FUN_00e12920();` (ready query) is computed FIRST, then `BuildStatus pStatus = FUN_00e1bd30(apNormal, 1);` (prepare). Fixed port: `let ready = ops.ready();` now precedes `let mut status = ops.prepare(normal, 1);` — order matches. The captured `ready` value (not a re-query) gates the side loop and the final re-check, exactly as canon's `ptr` does; the final re-check calls the ready query again only when status is still 0 and the original query was true (canon `if (ptr) { j = FUN_00e12920(); if (!j) *res = 9; }`; port `if status == 0 && ready && !ops.ready() { status = 9 }`) ✓.

### Fixed element 2 — solver-face link write-back encoding + status-7 check (FIXED)
Canon mechanics (verified from the type definitions, not assumed):
- A link is the packed edge sum (face pointer + edge index); decoding splits index = packed & 3, face = packed & ~3, validity = face != 0 (BoundaryEdge at canon line 14275).
- On a solver-face hit, canon writes the target's packed edge into the created record's link slot (`obj->p.m_14[mn] = (int)p + sum`) and writes the created record's packed edge (record pointer + mn, via the byte-incremented `rawy`) into the target's link slot (`((TriNode*)p)->m_aiIndexedValues[3 + sum] = (TriNode*)rawy`), then removes the edge-record entry. On a miss it inserts an edge record keyed by (solver face + mn) whose value is the created record's packed edge, and zeroes the created record's link slot.
- Created records are layout-identical to the face nodes (PooledRec payload: vertices at the vertex offsets, the 3 links at the link offsets) and are chained into the same list the final check walks (the pool tail sits at the same offset as the face-list head member). Canon's final check therefore ranges over input faces AND created records as both sources and targets.

Fixed port, element by element:
- Unified link space: input face f = (f+1)*16+side; created record r = (face_count + r + 1)*16 + side (`build_created_link_encode` in the new module). This is an injective stand-in for canon's pointer+index sums over the real domain (same modelling RA-57 accepted for the record-identity sums).
- Hit on an input face: created record's link = input face's encoding; the input face's slot at the target index receives the created record's encoding (`back`) ✓ — previously the write-back was `record_id * 64 + mn`, which decoded into the wrong space.
- Hit on an earlier created record (the symmetric-pair case): created record's link = that record's encoding in the unified space, and that record's own link slot receives `back` ✓ — canon writes back into the record the edge record points at; the pre-fix port indexed an unrelated input face here.
- Miss: edge record inserted keyed (solver-face index * 64 + mn) with the created record as its target; created link zeroed ✓.
- Final status-7 check (`link_integrity_failed` in the new module): iterates input faces + created records as sources, decodes every link >= 16 in the unified space (ef = link/16 − 1, ei = link % 16, bounds ef < total && ei < 3), and compares with canon's arithmetic verbatim — target vertex index `s = (0x12 >> (ei * 2)) & 3`, own vertex index `rec = (0x12 >> (mn << 1)) & 3`, equality → status 7 ✓. Record 0's write-back is 48 in the unified space (>= 16), so it is now followed and compared against created record 0's vertices — the exact case the old encoding silently skipped.

### Full-trace re-confirmation (everything else in the row)
Unchanged from the code RA-57 traced, and re-verified against the canon body by this lane: status 3 on no face list / no rings (and the check-skipping missing-boundary path); ring prune (length-3 all-same-face drop, length-2 bind + drop); boundary collection (link & ~3 == 0, both endpoint weights 0, partner via (9 >> (basis<<1)) & 3, dedup by (node, index) sum identity); axis-selection arithmetic verbatim (zz / recA / iAxis dance with extent updates); side-1 basis negation, side-0 normal negation; extent check → 4; two transform builds in canon order ((-1,-1,0,0)/(c,c,0,0) then (lo,hi)); duplicate grid point → remove-edge then full side restart including ring disposal; vertex-merge loop; locate code outside 0..=1 → 5; segment constraint failure → 6; component-count call before edge-record construction; edge-record keys as pair sums; flag-0x10 solver-face creation with map lookups for vertices, template tail copied from the face_template parameter; finish seam always called. Seam constants as RA-57 judged (extent threshold, transform constant 1.0f, runtime zero-vector initial value — all parameterized, nothing assumed) ✓.

## Module-split purity (other 57 rows)
The split is a pure relocation:
- `build_link_encode` moved into b082_mesh_build_check.rs with a byte-identical body ((face + 1) * 16 + side) and is re-exported from b082_mesh_build, so the public API is unchanged.
- The new module's only other contents are the new created-record encoding, the EdgeTarget type, and the extracted final check — all used solely by build_caps (this row).
- The be9aa30..f7a1830 diff touches only b082_mesh_build.rs, the new check module, the build tests, and one lib.rs module-registration line. Every other b082 file (the code of the other 57 rows) is untouched, and within b082_mesh_build.rs the only behavioural changes are this row's two fixes. The other 57 rows' RA-57 PASS verdicts stand unaffected.

## TEST LEG (independent, real results)
Discipline: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/ra-60/target (DELETED after the run; vv-49 clone working tree clean).
- `cargo test -p fo3_physics --lib b082` → **52 passed; 0 failed** (40 filtered out). Confirms VV-49's record.
- The four pinning tests are present and green: `entry_call_order_is_ready_then_prepare`, `status_7_follows_record_zero_writeback`, `status_7_follows_later_record_writeback`, `writeback_followed_but_vertex_differs_gives_status_0` (plus the updated `no_faces_gives_status_3` call-log assertion ["ready","prepare","finish"]). Green tests did not decide the verdict; the trace above did.

## Merge-readiness
**58/58 for hkgpmesh.cpp (G145).** Row 00e1de00 PASS at f7a1830; the file enters the merge queue. Ledger flip is the coordinator's, not this lane's.

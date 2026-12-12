# S2-W3-HKPGPMESH-IMPL4 lane status — FINAL

## Result
- Commit (local only, no push): **ae878d02e6396c9317b5dfafbec4865c399b81f6** on port/s2-w24 (+825/−0 in crates/fo3_physics/src/geometry_mesh.rs; pure append, flipped-row safety by construction). Tree clean after commit.
- Final file: 6,596 lines (5,771 + 825). Naming grep over the new code: 0 hits for the decompiler identifier patterns.
- Hash chain: VM scratch file (LF) SHA-256 8a9cab8c40dba022c0f6d9347b7a87ac06bf9f74da39bb27bacc5be4e06c77d5; the CRLF staging copy SHA-256 bbd937bf1fe8c0f6519b639d59cc3078069657223e2a82e9967336ce5bd19ad1 matched on both sides before the copy into the worktree; the committed blob (git rev-parse HEAD:path) equals git hash-object of the working file (2a774174159967ba48a958b0419fe48f1887dc3e both); the archive-extracted file, CR-stripped, hashes to the same 8a9cab8c… as the scratch file.
- VM cargo check at final HEAD ae878d0: **CHECK-PASS** (exit 0, 0 errors, 0 warnings; flock rule, CARGO_BUILD_JOBS=2, private target dir, repo obtained by git archive of the commit — tar SHA-256 d455c47baa6d416502ad5a75e0caed082bdcac0c49e109e9445a86082ef67ba4 matched on both sides; toolchain cargo/rustc 1.99.1 from the rustup toolchain dir). No PC build/test (per brief).
- No ledger rows flipped.
- Remaining pending G145 rows after this lane: 39 − 4 = 35, including the named exclusions carried below and the new exclusions found by this lane.
- Per-row port items: ButterflyMesh::split_butterfly_vertices (00e1a7a0), SplitHullMesh::split_overlapping_faces (00e1aec0), WeldMesh::build_from_geometry (00e1ce10), LayerMesh::assign_region_layers (00e24b70).
- Slice size note: 4 of the 9 candidates survived the full decomp-internal evidence pass; the other 5 fell to the new exclusions below. No row was implemented on partial evidence.

## Base / worktree
- Worktree: A:\Project\openfo3-s2-w24, branch port/s2-w24, HEAD verified on PC before any work: a37a7b1333e2148b93132b2c7bd1e93ebea52e07, clean tree.
- Evidence basis (Improvement #8): G145 twin-space — decomp-internal proof only (f3_decomp hkgpmesh.cpp bodies + literal constant definitions inside f3_decomp), cross-checked against ledger-G145 traces.
- Port home: crates/fo3_physics/src/geometry_mesh.rs (append-only; no existing item modified).

## Improvement #10 — candidate verdicts read from ledger-G145.tsv BEFORE choosing the slice
All 9 candidates below currently read 関数がない未実装 in audit/chunks/ledger-G145.tsv (verified this lane; ledger totals: 93 合格 / 62 関数がない未実装 / 4 現代化層 — the 62 includes the substrate rows already counted flipped by the coordinator, leaving the 39 pending of the brief):
- 00e1a7a0 関数がない未実装 — candidate
- 00e1aec0 関数がない未実装 — candidate
- 00e1b820 関数がない未実装 — candidate
- 00e1ce10 関数がない未実装 — candidate
- 00e1de00 関数がない未実装 — candidate
- 00e1f4e0 関数がない未実装 — candidate
- 00e21100 関数がない未実装 — candidate
- 00e24b70 関数がない未実装 — other pending non-excluded row, candidate
- 00e27df0 関数がない未実装 — other pending non-excluded row, candidate

## Slice choice (recorded BEFORE writing code) — 4 rows
Grounds (full decomp-internal evidence pass over each candidate body in f3_decomp hkgpmesh.cpp):
- 00e1a7a0 (split butterfly vertices): body and every helper (Edge start/next/prev/link, VertexList::append/allocate) literally defined in its own extract (hkgpmesh.cpp:13069–13316). Only seam: the diagnostic report through the global error object (message(0, -1, "Butterflies found: " + count, ".\GeometryProcessing\Mesh\hkgpMesh.cpp", 0xb0d)) — text and line are body literals; the report channel is a callback, as in prior slices.
- 00e1aec0 (split overlapping faces by plane): body (hkgpmesh.cpp:16511–16595) plus all math helpers literally defined in the same extract (splitPlaneDot, splitSum3/splitLength, splitArea, splitAbs). Constants proven: tolerance DAT_010141cc = 0.0001f (literal at hkgpmesh.cpp:9516, slices 1–3); area floor DAT_01032980 = double(1e-4f) (literal at hkgpconvexhull variant:8248); ones vector DAT_010ec7f0 = (1,1,1,1) (literal at hkpconstraintutils variant:248). Seams: tree build (00e15e50, implemented on another owner), pair enumeration (FUN_00d1d5a0, declared-only in this extract; the pair-id map lookup is absorbed — pair ids are face indices in the port model), triangle-overlap test (FUN_00deab10, declared-only), split-edge (00e191a0, implemented on another owner), and the diagnostic report for the impossible mask (its prefix string and file string are address-only in f3_decomp, so the seam carries the mask and line 3334 only).
- 00e1ce10 (build mesh from geometry with vertex welding): body (hkgpmesh.cpp:13754–13846) plus EdgeHash find/insert, Edge hashOf constants 45564901 / 95564881 / 5564887, Link bind/unbind — all literally defined in the same extract. Bucket count 0x2000 is a body literal; the zero secondary vector is DAT_01267e30 (proven zero, slices 1–3). Seams: transform apply (FUN_00c7f640, declared-only), broadphase closest-vertex query + insert (FUN_00d1d570 / FUN_00d9d110, declared-only; only the closest result is consumed), triangle plane compute (00e11710, implemented on another owner), triangle validation (00e118e0, implemented on another owner) + vector-is-ok (FUN_00c7f520, tolerance 1e-4f is a body literal), the two edge reports (00e11520 bad orientation / 00e11510 non-manifold, declared members), the invalid-triangle report (body literals: "Removing " + count + " invalid triangles", file string, line 0x695), and the final cleanup members (00e14a90 / ReleaseSubobject, declared members).
- 00e24b70 (flood-fill region layers): body and LayerEdge helpers (next/link/start/valid/constrained via canonical marks) literally defined in its extract (hkgpmesh.cpp:10950–11086). Constants 4095 / -1 are body literals. Only seam: the mesh's own LocatePoint member (a different owner from the implemented 00e24200) — only its result edge is consumed, as in the 00e26010 precedent.

Rows (4): 00e1a7a0, 00e1aec0, 00e1ce10, 00e24b70.

## Excluded (still pending, with the missing evidence named)
Named in the brief, carried forward: 00e24850 (payload ctor declared-only), 00e14160/00e142d0 (0x0104a494/0x0106c2e0 undefined), 00e15020 (LocalVec::set unproven), 00e150e0 (0x01012054 undefined), 00e22050 (0x01017cf8 undefined), 00e21e00/00e22d80/00e24de0 (deleting-dtor substrate), 00e247a0 (array-header init), 00e23a10/00e23d70 (allocator release loops), 00e14620 (0x010c71d0 undefined), 00e13fa0 (0x01012054 + 0x0102295c undefined), 00e175b0 (Edge::isMaster/isBound semantics absent), 00e1d900/00e22de0 (0x01268370-family globals unproven), 00e21e30 (empty-dtor substrate), 00e18a50 (vtable/allocator cleanup substrate), 00e160f0 (clip epsilon 0x010718c0 has no literal definition), 00e275d0/00e27850/00e27b50 (scale double 0x01029790 undefined), 00e24f70/00e25f00/00e23b50/00e23800 (deleting-dtor substrate), 00e1b750 (ctor vtable substrate), 00e1f360/00e27c90 (0x01268370-family globals), 00e1d960 (calls excluded 00e1d900 + diagnostic global).
Found during this lane's evidence pass (join the exclusion list):
- 00e1b820: the simplify tolerance pair reads s_faderClearedAlpha and g_011c5aa8_arg1 — extern floats with no literal definition anywhere in f3_decomp src; the PartsMap hash internals (EnsureCapacity/LookupHashEntry/FUN_00cb1870/ProcessArgument/FUN_00a29680) and the map erase (FUN_00cb1fb0) are declared-only in the extract; and each new part mesh is placement-constructed by the excluded 00e1b750 ctor.
- 00e1de00: the triangulation build calls the excluded 00e27b50 twice for basis setup (its scale double 0x01029790 has no literal definition) and the declared-only FUN_00e27ea0 insert routine; its result cannot be proven while those callees are unproven.
- 00e1f4e0: the grid generation divides by DAT_01015a40, which has no literal definition in f3_decomp (IMPL3 also flagged 0x010c4c10 in this row); the per-hole solver is constructed by the excluded 00e27c90 (0x01268370 global family) and the plane solver ObjA methods (FUN_00d77200/FUN_00d74e10/FUN_00d76d90) are declared-only.
- 00e21100: the grid Triangulation methods initialize/project/find/insert/constrain/componentCount/triangulate are declared-only in its extract, and triangulate is the excluded 00e1de00 — the rebuild's core step is unproven; removeGroup is likewise declared-only.
- 00e27df0: scalar deleting destructor — vtable-word stores from DAT_010eb0e0/DAT_010eb088/DAT_0102e388 (none literally defined as values in f3_decomp), calls the excluded 00e275d0 and the excluded allocator-release members 00e23a10/00e23d70 — substrate, same category as the brief's named dtor exclusions.

## Seams named (per row, also in code docs)
00e1a7a0: the diagnostic report channel (message text, file and line 2829 are body literals; only the channel is a callback). Pool allocation absorbed into the owned vertex vector. 00e1aec0: tree build (00e15e50, implemented on another owner), pair enumeration (FUN_00d1d5a0, declared-only; the id-to-face map is absorbed — pair ids are face indices in the port model), triangle overlap (FUN_00deab10, declared-only), split edge (00e191a0, implemented on another owner), and the impossible-mask diagnostic (mask only; its prefix/file strings are address-only in f3_decomp). 00e1ce10: transform apply (FUN_00c7f640, declared-only), broadphase closest query + register (FUN_00d1d570/FUN_00d9d110, declared-only; only the closest result is consumed), plane compute (00e11710, implemented on another owner), triangle validation (00e118e0, implemented on another owner) + vector-is-ok (FUN_00c7f520; its 1e-4 tolerance is a body literal), the bad-orientation / non-manifold member reports (00e11520/00e11510, declared members), the invalid-triangle report (body literals incl. line 1685), and the final cleanup members (00e14a90 / ReleaseSubobject, declared members). 00e24b70: the mesh's own LocatePoint member (a different owner from the implemented 00e24200; only its result edge is consumed).

## Verification
See Result above: staged-blob hash equality at the commit, archive SHA-256 matched both sides, VM cargo check CHECK-PASS (exit 0, 0 warnings) at final HEAD ae878d0 under the flock rule. PC build/test not run (batch lane's job, after independent re-audit). No rows flipped. No flagged tool results were encountered during this lane.

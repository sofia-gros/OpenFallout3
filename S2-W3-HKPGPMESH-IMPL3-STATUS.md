# S2-W3-HKPGPMESH-IMPL3 lane status — FINAL

## Result
- Commit (local only, no push): **a37a7b1333e2148b93132b2c7bd1e93ebea52e07** on port/s2-w24 (+956/−0 in crates/fo3_physics/src/geometry_mesh.rs; pure append, flipped-row safety by construction). Tree clean after commit.
- Final file: 5,771 lines (4,815 + 956). Naming grep over the new code: 0 hits for the decompiler identifier patterns.
- Hash chain: VM scratch file SHA-256 f36a6cc17cdc29e4a81989d297bfb35cda0affc963d49782d70511b2ba77c22e matched the PC staging copy; the staged blob (git rev-parse HEAD:path) equalled git hash-object of the working file (a92a252672b2141e25957297bc224d6b247c0a5c both); the archive-extracted file, CR-stripped, hashes to the same f36a6cc1… as the scratch file.
- VM cargo check at final HEAD a37a7b1: **CHECK-PASS** (exit 0, 0 errors, 0 warnings; flock rule, CARGO_BUILD_JOBS=2, private target dir, repo obtained by git archive of the commit — tar SHA-256 9155140b8c3aaebb012b26ade415b231508da5be5d12ba38896b7682e87df9a7 matched on both sides; toolchain cargo/rustc 1.99.1 from the rustup toolchain dir). No PC build/test (per brief).
- No ledger rows flipped.
- Remaining pending G145 rows after this lane: 44 − 5 = 39, including the named exclusions carried above and the new exclusions found by this lane.
- Per-row port items: create_edge_data_table (00e25ba0), ConstraintMesh::attach_edge_data (00e25cd0), release_edge_filter_map (00e27400), OffsetMesh::emit_offset_points (00e17010), ConstraintMesh::insert_constraint_segment (00e26010).
- Slice size note: the brief asked for ~20–30 rows; only 5 of the 25 non-excluded pending rows survived the full decomp-internal evidence pass in this lane (the rest fell to the new exclusions listed below or remain the larger intertwined bodies). No row was implemented on partial evidence.

## Base / worktree
- Worktree: A:\Project\openfo3-s2-w24, branch port/s2-w24.
- Base HEAD verified on PC before any work: 5252ae3387f2f5e1a844363767f648b5e609260f, clean tree.
- Slice 1+2 state: 59 G145 rows flipped (29 + 33 slice-1b − overlap recount per coordinator: 59 implemented) + 27 slice-2 rows implemented (26 PASS + 00e24850 UNPROVEN on re-audit); 44 rows pending at base.
- Evidence basis (Improvement #8): G145 is a twin-space scope; the binary cannot arbitrate these rows. All proof is decomp-internal (f3_decomp hkgpmesh.cpp bodies + literal constant definitions inside f3_decomp), cross-checked against ledger-G145 traces.
- Port home: crates/fo3_physics/src/geometry_mesh.rs (append-only; no existing item modified).

## Slice choice (recorded BEFORE writing code) — 5 rows

Grounds: dependency order within the constraint-edge family, foundations first, every element provable from the decomp body plus the constants evidence below. (a) The edge-data hash table creation (00e25ba0) comes first because 00e25cd0 calls it when the table is absent. (b) 00e25cd0 (attach edge data) follows: its ledger trace (CALL FUN_00e25ba0; ASN 4/IF 2/FOR 0/WHILE 0) matches the S00e25cd0 owner body in the extract (find/insert on the table, allocate a data list, append-or-replace), whose Box/Table/Pool helper definitions are all present in the same extract (hkgpmesh.cpp:11095–11440). (c) 00e26010 (insert constraint segment) builds on both: it calls 00e25cd0 for the optional data payload and the implemented 00e24650/00e25570 rows as seams; every helper it uses (orientRaw/orient/orientInput/allowed, ConstraintEdge canFlip/flip/flipBase/takeConstraint/constrained/setConstraint, ConstraintResult assign/assignSpecial/assignFailure, cache, optimize) is defined literally in its own extract (hkgpmesh.cpp:16595–17123). (d) 00e27400 (release the edge-filter map object) is the cleanup counterpart of the implemented 00e27450, which already calls it as a seam. (e) 00e17010 (emit offset points) is a self-contained leaf whose only in-scope callee is the implemented 00e16e50 (kept as a seam, as slice 2 did for the same callee) and whose three constants are all literally defined in f3_decomp (below).

Rows (5): 00e25ba0, 00e25cd0, 00e27400, 00e17010, 00e26010.

## Constants evidence (canon, not guessed)
- 0x407 buckets / 12-byte bucket headers / 0x3054 total header bytes (00e25ba0): literals in the decomp body itself.
- Hash multipliers 3424933 = 0x3442a5 and 1661161 = 0x1958e9 (00e25cd0 Box hash): literals in the decomp body itself (makeHash definition, hkgpmesh.cpp:11147).
- 0.0001f (00e17010 vector-is-ok tolerance, DAT_010141cc): defined literally in hkgpmesh.cpp itself (slice 1/2 proven).
- 1.1920928955078125e-7f (00e17010 determinant floor, DAT_0104da4c): literal definitions in f3_decomp hkmatrix3.cpp:1215 (`1.1920929e-7f`) and hkaragdollinstance variant (`1.1920928955078125e-7f`) — FLT_EPSILON.
- (1.0f, 1.0f, 1.0f, 1.0f) (00e17010 interpolation ones vector, DAT_010ec7f0): literal definition in f3_decomp hkpconstraintutils variant:248.
- Dot/sum order in 00e17010: EVec::dot and sum3 are defined in the extract itself — both sum z + (y + x); the port reproduces that order, not the file's dot3 helper order.

## Excluded (still pending, with the missing evidence named)
Named in the brief, carried forward: 00e24850 (payload ctor declared-only in f3_decomp; searched hkgpmesh.cpp — 8 mentions, no definition — not re-attempted), 00e14160/00e142d0 (0x0104a494/0x0106c2e0 undefined), 00e15020 (LocalVec::set unproven), 00e150e0 (0x01012054 undefined per brief), 00e22050 (0x01017cf8 undefined), 00e21e00/00e22d80/00e24de0 (deleting-dtor substrate), 00e247a0 (array-header init), 00e23a10/00e23d70 (allocator release loops), 00e14620 (0x010c71d0 undefined), 00e13fa0 (0x01012054 + 0x0102295c undefined), 00e175b0 (Edge::isMaster/isBound semantics absent), 00e1d900/00e22de0 (0x01268370-family globals unproven), 00e21e30 (empty-dtor substrate), 00e18a50 (vtable/allocator cleanup substrate).
Found during this lane's evidence pass (join the exclusion list):
- 00e160f0: the clip epsilon is the global at 0x010718c0, which has no literal definition in f3_decomp; its only assignment is a runtime call result (FUN_00c97c70 in f3twins/fdc_2.cpp stores FUN_008a1fa0()'s return into it).
- 00e275d0 / 00e27850 / 00e27b50: all three scale by the double at 0x01029790; that address has uses across f3_decomp (as a rand divisor) but no literal definition anywhere in it.
- 00e24f70: body is the excluded 00e18a50 cleanup plus a conditional allocator free — deleting-destructor substrate, same category as the brief's named dtor exclusions.
- 00e25f00: scalar deleting destructor (array clear-and-deallocate plus conditional ReleaseBlock) — substrate, same category.
- 00e23b50: scalar deleting destructor (vtable-word resets, FreeAllItems/FreeAllBlocks on two sub-pools, conditional allocator free) — substrate, same category.
- 00e23800: deleting destructor of an array header (conditional buffer free, vtable-word reset, conditional Deallocate) — substrate, same category.
- 00e1b750: object constructor — vtable-word stores (0x01021928/0x010290b0/0x0109cc78/0x010d51c4/0x010eb000/0x011bdee0, none literally defined as values in f3_decomp) plus a sub-object reset call; construction substrate, not geometry.
- 00e1f360: passes the globals at 0x01268370..0x012683a0 as the frame arguments — same unproven family as the named 00e22de0 exclusion.
- 00e27c90: builds its transform from a copy of the global at 0x01268370 — same unproven family.
- 00e1d960: calls the excluded 00e1d900 and reports through the diagnostic global at 0x01268360 whose contents are runtime-assigned (hkbasesystem.cpp sets it at startup; no literal definition).
All other pending rows (00e1a7a0, 00e1aec0, 00e1b820, 00e1ce10, 00e1de00, 00e1f4e0, 00e21100): larger intertwined bodies left for later slices; not attempted here. (00e1f4e0 additionally uses 0x01015a40/0x010c4c10, for which no literal definition was found in this lane's pass.)

## Seams named (per row, also in code docs)
00e25ba0: heap allocation/growth absorbed into the port's owned bucket vector (substrate, as slices 1–2). 00e25cd0: data-list allocation absorbed into the port's owned arena (the pool allocate of the extract, whose block builder is the implemented 00e235d0). 00e27400: the map object's deleting destructor (00e25f00, substrate — see exclusions) and the holder interface's virtual release slot 2. 00e17010: the owner's closest-distance query (implemented 00e16e50, different owner type), vector-is-ok (FUN_00c7f520), the 3x3 matrix determinant apply (FUN_00cd51c0). 00e26010: point location (the mesh's own LocatePoint member, a different owner from the implemented 00e24200), the flip-stack processing (implemented 00e25570, different owner type), the edge find used by the 00e24650 walk (implemented 00e24650 on WalkMesh, threaded as a callback as slice 1b did).

## Verification
See Result above: staged-blob hash equality at the commit, archive SHA-256 matched both sides, VM cargo check CHECK-PASS (exit 0, 0 warnings) at final HEAD a37a7b1 under the flock rule. PC build/test not run (batch lane's job, after independent re-audit). No rows flipped.

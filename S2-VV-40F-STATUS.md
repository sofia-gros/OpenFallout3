# S2-VV-40F STATUS — finisher for VV-40: 8 hold rows of hkgpmesh.cpp (ledger-G145)

Lane: VV-40F (finisher, succeeding VV-40 which stopped on an execution-risk notice).
Owner pre-authorization: 2026-12-07 14:57 「進めてよい」 + standing rule 2026-11-26 / order 2026-12-04 23:33 — git/build/test on this project's own worktrees is pre-authorized. The notice that stopped VV-40 concerned this project's own git output; recorded here per the brief, lane proceeded.
Clone: ~/workspace/openfallout3/vm-drafts/vv-40 @ f06b440 base. No re-clone.
Commit: **be9aa30** "VV-40F: hkgpmesh.cpp hold rows dispositioned (G145, 8 rows)" — local only, NOT pushed. Nothing flipped (re-audit is a separate lane's job).

## Key finding
The ledger's line counts (~180–760) are spans between @fnv markers and include decompiler
scaffolding declarations. The actual canon bodies are far shorter (00e275d0 = 25 lines,
00e27c90 = 23, 00e1b820 = 87, 00e160f0 = 141, 00e1f4e0 = 334, 00e1de00 = 531) and all six
were read in full from f3_decomp canon (extracts: ~/workspace/openfallout3/vv-40f/scratch/).
This is a ledger inaccuracy worth noting for other chunks: marker-span ≠ body size.

## Tests (real results)
Discipline: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
PATH/RUSTUP_HOME/CARGO_HOME per brief, private CARGO_TARGET_DIR=~/workspace/openfallout3/vv-40f/target (DELETED after testing).
- `cargo test -p fo3_physics --lib b082` → **48 passed; 0 failed** (baseline 32 at f06b440; +16 new tests: clip 4, part 3, root 3, fill 2, build 2, destructors 2).
- `cargo test -p fo3_physics --lib` (full crate) → **88 passed; 0 failed**.
- First run had 2 failures, both in this lane's own new fill test expectations (omitted "header" report entry); fixed and re-run green. No production-code failures.

## Per-row disposition — all 8 implemented (none flipped by this lane)
- **00e160f0 implemented** — `b082_mesh_clip::clip_mesh_against_world`. Full body incl. the canon-local helpers read from canon lines 16165–16208 (plane dot with ((z+w)+(y+x)) addition order, distance sqrt((z²+(y²+x²))), intersection t = da/(da−db) with the one-vector constant as seam). Seams: vertex transform, points-bounds, world query, overlap test; seam parameters: epsilon, replacement constant (the same global serves as bounds expansion and distance replacement in canon), one-vector. Reserve/append buffer growth is allocation-only and modelled by Vec.
- **00e1b820 implemented** — `b082_mesh_part::partition_into_parts`. Parts/maps/destinations/edge-map construction in canon order, incl. edge-map insert/lookup/remove key discipline and mutual link write-back. Seams: part count, simplify (tolerance pair as parameters — canon reads them from two globals), build hull. Deviation documented in code: canon dereferences destinations[i] unconditionally in the simplify/convex pass (null dereference = undefined behaviour if a part has no triangles); the port calls the seams only for existing destinations, per the owner's UB-exclusion rule.
- **00e1de00 implemented** — `b082_mesh_build::build_caps` (+ tests in b082_mesh_build_tests.rs). Full control flow incl. goto-b side restart on duplicate grid points, status codes 3/4/5/6/7/9 in canon positions, ring prune (len-3 same-face drop, len-2 bind+drop), axis-selection arithmetic verbatim ((9 >> (basis<<1)) & 3 etc.), side-1 basis negation and side-0 normal negation, solver face creation with edge-record link-back. Seams: ready/prepare/collect-boundary/bind/project/remove-edge/merge/normalize/finish + HoleGridSolver; seam parameters: extent threshold, transform constant, initial vector, face tail template. Modelling notes: rec identity test (canon pointer+index sum equality) is represented as (node, index) equality — equivalent because canon face records are allocations larger than the index range; the pool record's copied tail fields enter as the `face_template` parameter (canon copies them from prior pool contents, which are not determined by this function).
- **00e1f4e0 implemented** — `b082_mesh_fill::fill_holes` (solver seam shared in b082_mesh_solver). 8×8 grid setup with the divisor as an f64 seam parameter, boundary/hull/solver attempt loop (grid.len()+1 attempts), pair construction (verbatim (9>>..)&3 and (0x12>>..)&3 triples), constraint calls, component-count < 2 failure, flip scan seam, link check, rebuild from flag-0x10 solver faces, unlinked-pair mutual linking (the 00e124d0 procedure), rollback on leftover unlinked edges, close-boundaries seam, report flag cleared, three report seams (lines 0xc62/0xc63/0xc64). Two documented canon artifacts: (1) the do-while(counterC4) loop can only execute once (breaks when true, condition false otherwise) — ported as a single pass; (2) on a failed attempt 0, canon reloads the plane from grid[-1] (out-of-bounds read = UB, excluded); the port keeps the plane for that retry and uses grid[attempt−1] from attempt 1 on.
- **00e275d0 implemented** — `b082_mesh_root::root_build_teardown`. Canon order: sub-object Do, 256-entry grid zeroing, conditional extra release (call with 0, free size 0x10, null), per-item free size 0x388, count reset, optional root build with the four corners (0 / 0x7fff), faces (v0,v2,v3) and (v0,v3,v1), links zeroed, edge (t1,2)↔(t2,0) bound (link encoding shared with the rebuild module).
- **00e27c90 implemented** — `b082_mesh_root::compose_and_dispatch`. Axis (0,0,1,0) setr, quaternion-from-angle seam, 4-column table copied verbatim as a seam parameter (global table values unproven), compose seam, convert seam, dispatch seam in canon argument order (a, result, b, c).
- **00e21e30 implemented** — `b082_mesh_destructors::SingleFieldMeshHelper` with an explicitly empty `destroy`. Canon emptiness re-verified in the canon file (lines 7856–7858: "Empty virtual destructor" + `virtual ~…() {}`).
- **00e22db0 implemented** — `b082_mesh_destructors::SixtyByteMeshHelper` (23 i32 fields = the canon 0x60-byte class minus vptr) with an explicitly empty `destroy`. Canon emptiness re-verified (lines 7925–7927).

## Discipline notes
- All new files ≤ 400 lines (build 397 + tests 94 in a submodule file, fill 391, clip 286, part 228, root 191, solver 88, destructors 59). No decompiler identifiers in code/comments (grep-verified, 0 hits).
- Private target dir deleted after testing; clone working tree clean after commit be9aa30.
- Constants never assumed: every unproven global enters as a named seam parameter, consistent with the bundle's established pattern.
- Ledger defect (minor, for the ledger maintainers): the G145 hold descriptions' body sizes (~180–760 lines) count marker-to-marker spans including scaffolding declarations, overstating body sizes by up to ~30× (00e275d0: stated ~458, actual 25). Canon bodies themselves match the ledger traces in all portions checked; no trace defects found.

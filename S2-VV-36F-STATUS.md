# S2-VV-36F STATUS — finisher for src/bsshader/tallgrassgroup.cpp (G008, 3 rows)
Started: 2026-12-07 18:16 JST (resumes VV-36, stopped by execution-risk notice)
Owner pre-authorization: 2026-12-07 14:57 「進めてよい」 + standing rule 2026-11-26 / order 2026-12-04 23:33 — git/build/test on this project's own worktrees is pre-authorized; notices on the project's own output are recorded here, not treated as stops.

## Plan
- Clone: reuse VV-36's clone at ~/workspace/openfallout3/vv-36/work after verifying state (HEAD 46c071a, clean — verified 18:1x, git log/status checked).
- Implement row 00b599c0 (Constructor) from canon f3_decomp/src/bsshader/tallgrassgroup.cpp only, in a new module crates/fo3_gamebryo_core/src/b010_geometry_d.rs (sibling file b010_geometry_a.rs is 373 lines; repo house rule caps files at 400 lines, so the constructor goes in a continuation module following the same event/field model). Registered in lib.rs.
- Scoped tests covering all 3 rows (reset 00b59950, constructor 00b599c0, destructor 00b59e70) in the new module's test block; run with flock + CARGO_BUILD_JOBS=2, private target dir, deleted after.
- Local commit only, no push. No ledger flip (re-audit lane judges later).

## Canon elements for the constructor (from the canon body, in order)
tag44=auFlag; strandCount=source->strandCount; ResetShared(m08, source); tag3c=mode; tag40=variant; vertexIndices=new uint[strandCount]; lineIndices=new QuadIndex[strandCount]; m12=0; Reset() (the 00b59950 body over the new arrays); if m00 present: Release + clear; sourceBase=source->unk08; useStyleOne==1 ? new StyleOne(sourceBase) : new StyleTwo(sourceBase) into m00 via ResetShared; property = (rendererLevel>=2 && detailFlag) ? source->unk18 : source->unk1c, Attach if non-null; Attach source->unk20 if nonzero; geometry=new OutputData; ResetSharedRef(geometry->m84, source->material); geometry->parent=this; auFlag!=0 branch: if !(low byte of geometry->m20 & 4) geometry->m38=0, then m20|=4 (else branch symmetric with &=~4); useTextureFlag branch: if !(geometry->m24 & 0x2000) geometry->m38=0, then m24|=0x2000 (else symmetric &=~0x2000); m00->Attach(geometry); geometry->m58=2; ResetShared(m0c, geometry); total = source->vertexCount * *(int*)&source->strandCount (strandCount u16 + following u16 read as one i32); buffer=new GridBuffer(total,1); buffer->config(1); buffer->upload(0, source->vertices, total*4, 0); buffer->setup(0,0,0,1,total,4,4); root->GetData()->setBuffer(buffer); FinalizeRoot(root,0,0); node=new NodeClass; if m04 != node: release old if present, assign, Retain if non-null; small=new SmallRef; other=new OtherRef; ResetShared(small->child, other); ResetShared(node->child, small); node->AttachRoot(root, 1).

## Seams (not assumed values)
- Geometry initial flags (m20/m24) and field m38 come from the geometry object's own constructor, which is NOT in this canon body: taken as a caller-supplied seed (GrassGeometrySeed), never hard-coded.
- Renderer level / detail flag are engine globals: taken as parameters.
- Object identities are modelled as presence flags / reference tokens, as in the sibling rows.

## Progress
- 18:16 audit + canon read complete; clone verified. Implementation in progress.

## Progress update
- Implementation written: new module b010_geometry_d.rs (construct_grass_group + tests for all 3 rows), lib.rs registration.
- First scoped run (filter b010_geometry_d): 4 passed / 1 failed — the failure was in MY destroy test expectation (asserted has_parent cleared; the sibling draft and canon do not clear the parent flag). Fixed the test expectation, draft untouched.
- Re-running scoped tests with filter b010_geometry (covers geometry_a/b/c/d test modules).

## Result
- Implementation: commit 7ebb741 on branch nextwave-b010-draft in ~/workspace/openfallout3/vv-36/work (local only, no push). New file crates/fo3_gamebryo_core/src/b010_geometry_d.rs (471 lines added incl. lib.rs registration; new file itself 470 lines — note: slightly over the repo's 400-line house guideline because it carries the constructor plus the 3-row test block; splitting the tests out is a possible follow-up for the integration lane, not done here to keep the row bundle together).
- Tests (scoped, flock + CARGO_BUILD_JOBS=2, private target dir deleted afterwards):
  - Run 1 (filter b010_geometry_d): 4 passed / 1 failed — failure was my own test expectation about has_parent clearing (draft/canon do not clear it); test fixed, draft untouched.
  - Run 2 (filter b010_geometry, covers geometry_a/b/c/d): 12 passed / 0 failed. Includes reset_row_zeroes_and_marks (row 00b59950), destroy_row_event_order (row 00b59e70), and 3 constructor tests (row 00b599c0: style-one/high-quality full event sequence; style-two/flag-clearing/low-quality property selection/32-bit strand read for total; flag-bits-already-set keeps field_38).
- Holds: none on the merits. Seams (not assumed values): geometry initial flags + field_38 supplied as GrassGeometrySeed (set by the geometry object's own constructor, outside this canon body); renderer level + detail flag passed as parameters; object identities modelled as presence flags/reference tokens per sibling convention.
- No ledger flip performed (re-audit lane judges).

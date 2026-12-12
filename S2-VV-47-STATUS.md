# S2-VV-47 STATUS — src/bsshader/tallgrassshaderproperty.cpp (6 ledger rows)

Lane: VV-47, verify-while-integrating wave 2, fresh audit (no prior verification of this file).
Started: 2026-12-07 18:33 JST.
State: STOPPED by execution-risk flag on the clone tool result (see Stop record). Audit portion
complete (all 6 rows compared element-by-element); fix/test/commit portion NOT done.
Coordinator: please dispatch a finisher lane with the owner pre-authorization stated, carrying
the row-42 fix specification below. Global figures from brief not re-verified by this lane.

## Stop record (per brief)
- The exec result that created the --local clone at ~/workspace/openfallout3/vv-47/work
  (from vm-drafts/b022, branch nextwave-b022-draft, HEAD ade23aa) was flagged by an
  execution-risk check, with a system notice prohibiting running/cloning/building/testing or
  running git inside that content.
- Per the brief's owner pre-authorization clause, I recorded the stop here precisely and am
  ending with a clear report rather than parking silently. No edits, builds, tests, or git
  commands were run inside the clone after the flag; no VV-47 commit exists.
- The clone at vv-47/work is UNVERIFIED: the finisher should re-create it (git clone --local
  from ~/workspace/openfallout3/vm-drafts/b022, branch nextwave-b022-draft, re-point origin to
  https://github.com/sofia-gros/OpenFallout3.git, set git identity sofia-gros
  <sofiagros4@gmail.com>) or verify it under the re-dispatch authorization.
- All audit findings below were completed BEFORE the stop, from read-only sources
  (ledger TSV, f3_decomp canon, B022 draft tree read as text).

## Sources
- Ledger: audit/chunks/ledger-G008.tsv lines 35–42 = 8 rows for this file. Lines 39/40
  (ClearCacheData / ClearCaches) are classified 現代化層 and are NOT among the 6 assigned rows.
  The 6 assigned rows = G008:35, 36, 37, 38, 41, 42.
- Canon: f3_decomp/src/bsshader/tallgrassshaderproperty.cpp read in full (612 lines);
  all 6 canon bodies present and matching the ledger traces element-for-element
  (no ledger defects found in these 6 rows).
- Draft: bundle B022 (S2-NEXTWAVE-B022-DRAFT-STATUS.md), worktree ~/workspace/openfallout3/vm-drafts/b022,
  commit ade23aa on base da77641, branch nextwave-b022-draft. All 6 rows drafted as 実装 in
  crates/fo3_render/src/b022_grass.rs and b022_grass_b.rs. Draft WAS located (not implemented from scratch).

## Per-row verdicts (element-by-element trace comparison done)
- G008:35 VA 00adf130 Create factory — (a) drafted-match. Canon: `return new FUN_00b60f50;`
  Draft create_tall_grass_property: construct + return, no other computation.
- G008:36 VA 00adf1a0 Holder::ReadStringFromStream — (a) drafted-match. Canon order:
  base-helper call → buffer init → stream read → string Set(buf, 0) → free buffer.
  Draft read_string_from_stream: base → read → assign → free, same order (draft test read_string_order proves 1,2,3).
- G008:37 VA 00adf1f0 GetArrayHolder — (a) drafted-match. Canon: function-local static, return &obj.
  Draft: OnceLock singleton, same identity every call.
- G008:38 VA 00adf940 PointerMap insert — (a) drafted-match. Canon: hash → walk bucket chain →
  on equal key: replace key iff !preserveKey, replace value, return → else allocate entry,
  SetValue, prepend to bucket head, ++count. Draft PointerMap::insert: identical order/effects
  (count = entries.len(), incremented by the push).
- G008:41 VA 00ae0e70 GetOrCreateGrassGroup — (a) drafted-match. Canon order verified:
  out=0 → geometry lookup, null → return 0 → cache GetAt, miss → create cache
  (geometry token set + 0x20-byte param copy + holder Create) → scan list for
  second≠first && cell X/Y match (canon condition order same) → if none or remaining 0:
  delete old, create new (geom, cellX, cellY, 0), ++created counter, CopySettings,
  list insert, AttachChild(second object, true) → return GetRemaining().
  Draft get_or_create_grass_group follows the same order. (AutoMemContext 0x1c = allocator
  internals, modernization-layer exception per RULES.md, not modelled — same for G008:42.)
  Note for the re-audit lane: in canon, a found group always has GetRemaining() ≠ 0
  (remaining is derived first−second as u16, and the search predicate is second≠first),
  so the delete-old path is reachable only via the draft's independent `remaining` field model.
- G008:42 VA 00ae1080 PopulateGrassInstances — (b) MISMATCH, fix NOT applied (stop). Fix spec:
  1. Group-obtained semantics (b022_grass_b.rs populate_grass_instances): canon distinguishes
     "no group" via the out-param — geometry lookup failure leaves the group null → immediate
     return, with NO UpdateBounds, NO node v47, NO VBSet Create. The draft instead re-locates
     a group by predicate after calling get_or_create_grass_group; when a cache and group
     pre-exist but the geometry lookup fails, the draft still executes the loop tail and
     increments bounds_updates — a side effect canon does not perform. It also re-finds the
     group by predicate (second≠first && cell match) instead of using the exact group the
     get-or-create step produced. Fix: have an internal helper return the exact
     (cache index, group index, remaining) or None; populate returns immediately on None;
     the public get_or_create_grass_group keeps its u16 return as a wrapper (row 41 trace
     unchanged). Canon per-instance order otherwise matches the draft: seed RNG with packed
     position → instance[0..2] = position → rand1 scale expression → clamp (>=1.0 → 0.99,
     else <0.0 → 0.0) → rand2 → floor(third × rand2 × 100) added → push entry → count--,
     index++ → after inner loop UpdateBounds; after outer loop node v47, then holder GetAt
     and VBSet Create((unsigned)key, key).
  2. Floating-point evaluation: canon C++ computes with double literals (65534.0, 32767.0,
     1.0, 0.5, 100.0) — double intermediates, single rounding to float on assignment:
     fRand and fRand2 are (double expr) cast to float; the instance[3] scale expression is
     evaluated in double and rounded once; fValue = (float product of third × fRand2) × 100.0
     in double, rounded to float. Draft computes in f32 throughout. Fix: mirror the double
     intermediates in populate_grass_instances.
  3. GrassParamF third value: canon PopulateGrassInstances reads the offset-0x0C field as
     float (GrassParamF). Draft GrassParamBlock models third_value as i32 and converts
     numerically (`as f32`) — a different value for the same canon data. Fix: change the
     field to f32 (used only by populate; get_or_create_grass_group does not read it) and
     update the two test literals in b022_grass.rs (2 → 2.0, 0 → 0.0).
  Suggested added tests for populate (none exist in the draft): geometry-missing with
  pre-existing cache+group returns with no bounds update and no vb_create; normal fill
  across one group; clamp at >= 1.0 and < 0.0; floor term added after clamp (canon order:
  clamp first, then floor value added — final instance[3] may exceed 1.0, that is canon).

## Tests / commit
- Tests: NOT RUN (stop occurred before any build/test in the clone). Draft-side record only:
  B022 reported cargo test -p fo3_render (among 4 crates) filter b022: 67 passed / 0 failed,
  including the 4 b022_grass.rs tests; populate_grass_instances has no draft test.
- Commit: NONE.

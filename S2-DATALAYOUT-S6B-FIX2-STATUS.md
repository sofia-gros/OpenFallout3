# S2-DATALAYOUT-S6B-FIX2 — STATUS (both remainders closed)

Lane: S2-DATALAYOUT-S6B-FIX2 (VM only; owner's PC untouched — gaming
ban respected). Target: the two bounded remainders from confirmation
re-audit RA-DATALAYOUT-S6B-2 against DL-S6b fix commit `6cea0f4`.
Fix commit: **`b25ef3d`** on branch `datalayout-s6b-draft` (on top of
6cea0f4, local only, no push). Worktree:
~/workspace/openfallout3/step2-scratch-datalayout-s6b-draft/work.
Scratch (pattern scan, own census + pre/post outputs, pre-fix
snapshots, test log, private target dir):
~/workspace/openfallout3/s2-s6b-fix2-scratch/.

## FIX 1 — G312:22 `Scratch` anonymous-union member declarators landed

### Canon derivation (verified by me in the canon file)

Canon: hkpmoppdefaultsplitter.cpp:765 —

```
struct Scratch
{
    union { SplitLess first; SplitRange range; } b;
    union { PositionEntry* plane; SplitLess less; } a;
};
```

In-file type sizes (all landed, file=22): SplitLess = 0 (empty struct,
hkpmoppdefaultsplitter.cpp:742), SplitRange = 8 (two floats, :658),
PositionEntry* = 4 (pointer; PositionEntry itself = 32, :664). Union
size = max member size at the union's alignment:

- `b` = max(0, 8) = **8 @ offset 0**, align 4
- `a` = max(4, 0) = **4 @ offset 8**, align 4
- **Scratch = 12, align 4** (was landed as size 0 / align 1 / 0 fields)

The ledger trace independently states "STRUCT Scratch (2 fields)",
matching the two declarators. Landed now: `b` @0 size 8 type
`union{SplitLess first; SplitRange range}`, `a` @8 size 4 type
`union{PositionEntry* plane; SplitLess less}`.

### Extractor change (tools-datalayout-s6b/extract_filescope.py only)

`parse_fields` now handles an inline-type statement — a
struct/class/union body followed by declarators after its closing
brace — before the existing `{`-skip: trailing declarators are fields
of the enclosing block. A named inline type (`struct Range { ... }
ranges[3];`) resolves by its name (its block is collected
separately); an anonymous type is recorded as an
`("inline", kind, inner fields, is-pointer)` tuple and a new
`field_size_align` wrapper computes its layout from its own member
list as a pseudo-block (pointer-to-inline = 4). An inline definition
with no trailing declarator stays skipped (nested type definition /
memberless anonymous block), exactly as before. FIELD lines render an
anonymous type from its member list via `type_display`. Nothing else
in the grammar, selection, layout engine or generator changed.

Element diff of extract_out.txt, 6cea0f4 → b25ef3d: **only** the
Scratch STRUCT line, its 2 new FIELD lines, and the TOTAL line
(643 structs / 6,425 → **6,427 fields** / 6,395 → 6,397 known-offset /
204 globals / 0 enums; holds unchanged at 30 fields / 8 structs).
**No other struct changes value, and selection is unchanged.**
Regeneration byte-identical across consecutive runs: extract_out.txt
md5 `8e642c64ba3eef5d67d2ca57184995e8`,
havok_filescope_g302_data.rs md5 `743a154fe584cc874d5d811c5fb6d313`
(manifest diff likewise touches Scratch only: size 0→12, align 1→4,
+2 FieldLayout lines).

### Own text-level census (scratch/census2.py)

Fresh statement-level census over the slice's selected blocks
(greedy in-order block matching from extract_out, per-struct field
**name lists** compared, not just counts). Its counting extends both
prior censuses' shared blind spot: a statement defining an inline
type counts each trailing declarator (`} name;`) as a declaration of
the enclosing block.

- **Before the fix:** found 6,417 (639 finder-matched structs) /
  landed 6,425 — per-struct mismatch at exactly one struct:
  G312:22 Scratch census 2 vs manifest 0, missing `['b', 'a']`.
- **Hand census of the 4 finder-unmatched template blocks** (same 4
  as both prior audits): S_00cb5d00_Array in G302:43 = 3/3 and in
  G302:45 = 3/3 (m_data, m_iElementCount, m_iCapacityState),
  S00daac40_RayArgument in G306:4 = 1/1 (value), MergeArray in
  G309:3 = 3/3 (data, size, capacity) — no inline-type declarator
  pattern in any of them. Pre-fix total with hand census:
  **found 6,427 / landed 6,425 / dropped 2** (exactly Scratch's b, a —
  independently reproducing RA's 6,427/6,425/2 by a counting lineage
  that includes the pattern).
- **After the fix:** found 6,417 + 10 hand-censused =
  **6,427 = landed 6,427, dropped 0**; per-row diff 0 for all 23
  rows (the four negative per-row diffs in the raw script output are
  precisely the hand-censused blocks' landed fields, which the
  finder cannot match); **no per-struct name mismatches anywhere**.
- Scope sweep supporting this: my scan of all 23 canon files for
  `} declarator;` and anonymous openings found the other in-text
  instances are function-local variables (G302:14 timer/timing/state,
  G307:4 v/tail, G312:22 h, …) or inside blocks that are **not
  selected** (hkpSimulationIsland / S00cb5100_* in G302:43/45,
  S_00e07da0_Bounds' `ranges[3]` in G308:41/43) — Scratch is the only
  selected-block instance of the declarator pattern, confirming RA's
  sweep.

### One pattern-B observation for the parent / re-audit (not landed, out of this lane's scope)

My census separately enumerates **memberless anonymous blocks**
(`union/struct { ... };` with NO trailing declarator) inside
selected blocks: exactly one instance — **G304:3 `Vec4`**
(hkpcontinuousgsk.cpp:193): `__m128 v;` plus an anonymous struct
`{ float x, y, z, w; };`. Landed Vec4 has 1 field (v), size 16 —
its size/align are unaffected (union). There is no declarator name
to land for the anonymous block, and the ledger trace itself states
"STRUCT Vec4 (2 fields)" — i.e. the trace counts the anonymous block
as one member slot, not as 4 injected fields. Both prior censuses
also did not count injected members as enclosing declarations. I
therefore did **not** land x/y/z/w and did not count them in
`found`; the "dropped = 0" above is exact for every declaration
that carries a declarator name. If the parent wants the memberless
slot represented (e.g. as a single unnamed-slot record), that is a
separate adjudication — flagged here rather than silently folded
into either total.

## FIX 2 — draft-STATUS row-totals withdrawal reversed

Appended a **FURTHER CORRECTION** section to
~/workspace/openfallout3/S2-DATALAYOUT-S6B-DRAFT-STATUS.md (all prior
text, including the first CORRECTION section, preserved unchanged).
It reverses the withdrawal of the seven row totals: I re-verified
independently that each appears **exactly once** in rows286.tsv, in
the final column of its own row, as "(N struct/union types)" —
151 on ledger-G302.tsv:14, 254 on G302:43, 196 on G302:45, 81 on
G303:3, 147 on G308:41, 118 on G308:43, 77 on G312:22
(`grep -c "(N struct/union types)" rows286.tsv` = 1 for each N, on
the stated row). The appended text records that the first audit's
"do not appear" claim was mistaken and the S6B-FIX lane repeated it,
that the draft's original truncation wording was therefore
supported, and that the G302:14 24-unique correction stands.

## Tests (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under the lane scratch)

- `cargo test -p fo3_physics` → **exit 0; 46 passed, 0 failed**
  (43 lib + 1 + 2), including the regenerated manifest test
  `manifest_matches_extractor_output` and both literal pins
  (hkpConstraintInstance 52/13, BufferRequirements 32/8).
- Warnings in touched files: **0** (the build log's 18 warnings are
  all pre-existing in untouched files — mopp/splitter.rs,
  mopp/assembler.rs, stdcall_noops.rs, fo3_esm, fo3_gamebryo_core;
  none in havok_filescope_g302_data.rs or lib.rs).
- Decompiler identifiers in the generated module: 0 hits outside the
  test's existing `concat!` obfuscation (unchanged).

## Bottom line for the parent

Both RA-DATALAYOUT-S6B-2 remainders are closed: Scratch lands at
canon size 12 with fields b @0/8 and a @8/4, the slice census is
found = landed = 6,427 with dropped = 0 under a census that counts
the anonymous-union declarator pattern, no other struct changed, and
the draft-STATUS withdrawal of the seven row totals is reversed by
an appended further correction. Commit `b25ef3d` (local only).
One item is flagged for adjudication, not actioned: the single
memberless anonymous block inside a selected block (G304:3 Vec4's
anonymous struct; no declarator exists to land, trace counts Vec4
as 2 fields, landed size already correct at 16).

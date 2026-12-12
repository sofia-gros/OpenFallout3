# S2-F4-M5-IDENT — D1/D5 identity + classification review (VM, READ-ONLY)

Lane: S2-F4-M5-IDENT, VM-side, read-only (no code edits, no ledger edits). Started 2026-12-06 02:38 JST.
Exe MD5 **cca1519163124089e768cfe336c416a5 re-verified** on the local copy
`p12-3-scratch/Fallout3.exe` used for all disassembly below (matches the brief's MD5).
All bodies re-disassembled by this lane (objdump, intel syntax); RTTI re-parsed by this lane from the
PE (vtable−4 → COL → TD name). Dumps/scripts: `step2-scratch-f4-m5-ident/`
(d1_body.txt, d1_wrap.txt, d5.txt, g022_42.txt, g022_74.txt, rtti_check.py).

## Progress
- [x] Ledger rows verified verbatim in audit/chunks/ledger-G353.tsv:28, ledger-G069.tsv:217,
      ledger-G022.tsv:42/74/358/370.
- [x] Independent disassembly of 0x82e4f0, 0x82eae0, 0x840610, 0x840770 + own RTTI parse.
- [x] 0x7e3130 and 0x7e8dd0 identified from the binary.
- [x] _o2_variant destructor census over all 435 chunk ledgers (81,416 rows).
- [x] Slice-table correction text (§5).

---

## Q1 — D1 identity: **NiNode's destructor. The prep is right; the ledger name/file are wrong.**

Decisive evidence (all from the binary, re-derived by this lane):
1. **RTTI chain (own parse):** vtable **0xe213cc** → COL 0xed9f8c → type descriptor **`.?AVNiNode@@`**;
   slot 0 = **0x82eae0**. Wrapper 0x82eae0: `call 0x82e4f0; if (flag&1) free(this, 0xac)` — a deleting
   destructor for a 0xac-byte NiNode.
2. **The body resets its own class's vtable:** first store in 0x82e4f0 is `[this] = 0xe213cc`
   (NiNode's table). A destructor resets the vtable of the class it destructs.
3. **Base tail is NiAVObject:** the body ends `jmp 0x826b80` = NiAVObject dtor body — NiNode's direct
   base. NiTPointerListBase is a standalone template base, **not** derived from NiAVObject (not even a
   NiObject); its destructor could not tail-call NiAVObject's, and it has no 0xac size / no NiAVObject
   subobject occupying +0x00..+0x9c.
4. **The "pointer-list member" premise fails in this build:** the embedded container at +0x9c has
   vtable **0xdbfcac**, whose TD (own parse) is
   `.?AV?$NiTArray@V?$NiPointer@VNiAVObject@@@@V?$NiTNewInterface@...` — i.e. the children member is a
   **NiTArray\<NiPointer\<NiAVObject\>\>**, not a NiTPointerListBase. The body reads a buffer pointer
   at +0xa0 and a **u16 size at +0xa6** as the loop bound, and the child accessor it calls through
   vtable slot +0xec (body 0x82e590) fetches `buffer[i]` by direct indexing (`mov esi,[ecx+ebx*4]`).
   A pointer-list teardown would walk linked nodes and free list nodes; no node-walk or node-free
   exists anywhere in the body.
5. **No NiTPointerListBase exists in this binary:** raw string search finds zero occurrences of
   `NiTPointerListBase` (the only PointerList TDs are the unrelated Bethesda `BSPointerListBase<...>`
   instantiations).
6. **The ledger row itself agrees with the body, not with its own name:** G353:28's canon_trace
   describes exactly this function (`FOR i < m_usChildCount; pkChild = GetChildAt(i); IF(pkChild)
   pkChild->DecRefCount()`), and its difference field even calls it a "NiNode-family destructor
   releasing child references". Only the symbol (`??1FUN_00a5e930`) and file
   (`src/unmapped/nitpointerlistbase_o2_variant.cpp`) are mis-attributed: address 0xa5e930 is
   mid-function bytes inside a large game-side function (disassembly there starts mid-instruction),
   not a destructor and not a function start.

**Verdict Q1:** body 0x82e4f0 = **NiNode::~NiNode** (prep D1 confirmed). The body performs NiNode's
own teardown — child-release loop over its NiTArray of NiPointer\<NiAVObject\> children, array-buffer
delete, NiAVObject base tail — not the teardown of any list-base class.

## Q2 — D5 identity: **NiTriStripsData's destructor. "NiTriStripsDataImpl" is not a distinct class.**

Decisive evidence:
1. **RTTI chain (own parse):** vtable **0xe231b4** → COL 0xeda9e8 → TD **`.?AVNiTriStripsData@@`**;
   slot 0 = **0x840770**. Wrapper 0x840770: `call 0x840610; if (flag&1) free(this, 0x50)`.
2. **Body shape matches NiTriStripsData's own members:** reset `[this] = 0xe231b4`; shared-holder
   refcount released twice (holder fetched via 0x830d00, plain decrement of [holder+0x0c], on zero
   call 0x854ea0 + free(holder,0x10)); no-holder path NiFrees [+0x48] (strip lengths) and [+0x4c]
   (strip points); tail `jmp 0x8557c0` = NiTriBasedGeomData dtor (the correct base for
   NiTriStripsData). The very next function (0x840690) is the strip setter writing the same
   +0x40/+0x44/+0x48/+0x4c fields and recomputing +0x40 = Σ(strip_len−2).
3. **"NiTriStripsDataImpl" does not exist in the binary:** raw string search finds **zero**
   occurrences of `NiTriStripsDataImpl` anywhere in the exe — no TD, no RTTI name, no symbol string.
   There is exactly one strip-data class in the binary: NiTriStripsData.
4. The ledger symbol's embedded address, FUN_00a76040, is mid-function floating-point math code at
   0xa76040 (starts mid-instruction; no prologue, no vtable reset) — not a destructor. The name was
   carried over from a different function grouped in the same Ghidra `_o2_variant` file.
   G069:217's own canon_trace, like G353:28's, describes the real 0x840610 body correctly
   (shared-holder release ×2, else NiFree of the two strip arrays).

**Verdict Q2:** body 0x840610 = **NiTriStripsData::~NiTriStripsData** (prep D5 confirmed).
"Impl variant" is a duplicate-keying artifact of the _o2_variant file grouping, not a separate class.

## Q3 — Classification review: **RECOMMENDATION — both rows should NOT be 現代化層； reclassify to 関数がない未実装 (in-scope) via repair round.**

(a) **Game-visible computation — yes, both teardowns touch game-visible state.**
- D1 decrefs every child NiAVObject in the node's children array; a refcount reaching zero runs that
  child's deleting destructor — i.e. this body decides the lifetime of scene-graph objects in the
  world. Scene-graph structure/lifetime is game-visible state, not allocator internals. The only
  substrate-level elements are the Interlocked instructions themselves, and the family-#4 port
  pattern already models exactly those as hooks (the decref pattern is the shared family pattern).
- D5 conditionally frees the strip-length/strip-point arrays — the actual geometry data of a
  NiTriStrips object — and performs two refcount decrements on the shared strip-data holder with a
  conditional final release (NiFree of the holder's array + free of the holder). Which arrays are
  released, in what order, and under which holder condition is data-ownership computation over game
  data, of exactly the same kind as D4's (NiTriShapeData) conditional NiFree/manager-free steps —
  and D4's row (G022:358) sits in the 未実装 queue, not in 現代化層.
- Neither body is rendering-engine internals (no D3D/shader/renderer state), bit-width, threading
  substrate, or SEH. RULES.md's boundary is explicit: the carve-out is decided by category/role, and
  computation touching game behaviour stays in scope even inside a base library. "Rust Drop exists"
  (G069:217's stated rationale) and "refcount substrate inside middleware" (G353:28's) are
  reachability/convenience arguments, which the rules forbid as carve-out grounds.
- **Family-#4 precedent:** sibling Gamebryo destructors of identical shape — the NiSkinInstance
  family, the bs_simple_array_dtors set (M4a–M4c), and the D2/D3/D4 bodies of this very slice — were
  all treated as in-scope and implemented/flipped. D1 and D5 are indistinguishable in kind from D4
  (same base tail 0x8557c0 for D5; same decref pattern for D1).

(b) **_o2_variant census (this lane, all 435 chunk ledgers, 81,416 rows):**
- Rows whose field 3 (canon_file) contains `_o2_variant`: **449**. Their verdicts are mixed
  （関数がない未実装 236, 現代化層 155, 合格 37, データ差異 8, 関数あるが中身が違う 9,
  移植側にのみ存在 3, SPLIT-FOLDED 1) — so step 1 did **not** classify the _o2_variant files
  wholesale.
- But the destructor-shaped subset skews hard: rows with a `??1`-mangled (destructor) symbol in an
  _o2_variant file: **18 total — 17 現代化層 vs only 1 関数がない未実装**. The 17:
  G008:115, G008:121 (mtrenderingsystem), G051:81/98/104/113/116/120/126/132/134/135/136/137
  (tesobjectrefr, 12 rows), G058:15 (bstreenode), G069:217 (D5), G353:28 (D1).
- The single exception is telling: **G059:2 (VA 0084c290) = the NiSkinInstance destructor** — the one
  ??1 _o2_variant row left in-scope is precisely a family-#4 implementation row (it is in the
  slice table's M5 row set). I.e. every Gamebryo destructor that was actually picked up for
  implementation was treated as in-scope; the 現代化層 destructor labels are the ones that were
  never re-examined.
- Follow-up flag (outside this lane's ruling): the other 15 ??1 現代化層 rows — especially the 12
  tesobjectrefr_o2_variant rows in G051, two of whose VAs (0x90c430, 0x910d50) already appear as
  base-destructor hooks in implemented family-#4 work — deserve the same identification review in a
  later round. This lane rules nothing about them.

**Recommendation:** in repair round 3, reclassify **G353:28 (D1 NiNode)** and **G069:217 (D5
NiTriStripsData)** from 現代化層 to 関数がない未実装， and correct their canon_symbol/canon_file
attributions to the NiNode / NiTriStripsData identities proven above; then implement them with the
M5 designs in S2-F4-M5-PREP-STATUS.md §2/§6 (test deltas already estimated there: D1 +5, D5 +5).

## Q4 — G022:42 / G022:74 (both stay in the general 関数がない未実装 queue; neither is a destructor)

- **G022:42 — VA 0x7e3130** (`?FUN_007e3130@Owner@Move636@...@@QAEXM@Z`, file
  src/f3staging/f3blk_007e0000_o2.cpp): a path-follower ("Move") object's **timed path-advance step
  function**, `Move(float step)`. Verified in the binary: if the path sub-object at [this+0x0c] has
  count 0 at +0x28, or index [this+0x64]+1 >= count, it returns immediately; otherwise it looks up the
  path duration via 0x6055d0(time at +0x70), saves the current point (+0x34..+0x3c) into the previous
  slot (+0x4c..+0x54), clears the active byte at +0xde, samples the path forward or backward via
  0x604f70(time, ±step, dir, &next, &point) (sign of step selects direction), stores time = next and
  current = point, converts next to the integer index at +0x64 with fistp under an explicit
  round-to-nearest FPU control-word change, and finishes with the update call 0xc24b70 on
  [this+0x08]. It is AI movement/pathing computation — game-visible, in-scope, and entirely unrelated
  to the Ni destructor family.
- **G022:74 — VA 0x7e8dd0** (`?FUN_007e8dd0@Object@task1076@...@@QAEXABUVec@23@@Z`): a **3-vector
  field setter**: the whole body copies the 12-byte Vec argument into [this+0x88..+0x90] and returns
  (`ret 4`). The neighbouring functions at 0x7e8e00 / 0x7e8e60 serialize exactly the fields +0x88
  (12 bytes), +0x94, +0x98, +0x9c of the same object family through the stream read/write helpers
  0x6e1830 / 0x6e0750, confirming +0x88 is a persisted vector member (the ledger trace names it
  "side") of the same mover/path object cluster as G022:42. A plain setter — not a destructor, not
  Ni-family.

## Q5 — Slice-table correction text (for repair round 3, verbatim)

Current state of the defect: `step2-scratch-f4-model-prep/slice_table.tsv` line 8 defines slice "M5"
as the MODEL-PREP §E rows (G072:222; G345:160; G059:2; G349:318; G027:189). The S2-F4-M5-PREP lane's
"M5" is a different slice (the Ni-family destructors) — the name collision is what produced the
faulty mapping. Corrected mapping text:

> **M5 (Ni-family destructors, per S2-F4-M5-PREP / S2-F4-M5-IDENT):**
> D4 NiTriShapeData = ledger-G022 line 358 (VA 00846060); D2 NiTriShape + D3 NiTriStrips (one shared
> body) = ledger-G022 line 370 (VA 008553d0). Both rows are 関数がない未実装 and are the implemented
> M5 set.
> D1 NiNode = ledger-G353 line 28 (VA 0082e4f0); D5 NiTriStripsData = ledger-G069 line 217
> (VA 00840610). Identities proven NiNode / NiTriStripsData (S2-F4-M5-IDENT); both rows are currently
> classified 現代化層 — **pending coordinator ruling / repair round 3**; they join M5 only if
> reclassified.
> ledger-G022 line 42 (VA 007e3130) and ledger-G022 line 74 (VA 007e8dd0) are **not** M5 rows and
> not destructors (a path-advance Move function and a vector setter); they remain in the general
> 関数がない未実装 queue.
> The slice-table row currently labelled "M5" (G072:222; G345:160; G059:2; G349:318; G027:189 —
> MODEL-PREP §E) is a distinct slice and should be renumbered to remove the M5 collision.

## Summary for the coordinator
- Q1: prep wins — 0x82e4f0 is NiNode's destructor (RTTI TD .?AVNiNode@@; children member is a
  NiTArray<NiPointer<NiAVObject>>, not a pointer list; base tail is NiAVObject's dtor).
- Q2: prep wins — 0x840610 is NiTriStripsData's destructor; "NiTriStripsDataImpl" exists nowhere in
  the binary; both ledger names point at mid-function bytes (0xa5e930 / 0xa76040) in unrelated code.
- Q3: RECOMMEND reclassifying G353:28 and G069:217 to 関数がない未実装 in repair round 3
  (game-visible teardown computation; family-#4 precedent; census: 17 of 18 ??1-named _o2_variant
  rows were parked in 現代化層， the sole exception being the implemented NiSkinInstance dtor).
  Flag the other 15 ??1 現代化層 rows for a later identification review.
- Q4: G022:42 = path-advance Move(float); G022:74 = 3-vector setter at +0x88. Both stay 未実装.
- Q5: correction text in §5 above.
- No code or ledger edits were made by this lane. No blockers.

# S2-CLAUDE-VERIFY-PILOT STATUS — Claude as step-2 verification checker, ONE-file pilot

Lane: manager-dispatched pilot lane (2026-12-06). Owner approval 2026-12-06 21:51 JST
("1ファイルだけ流してみて"). Brief: ~/workspace/claude-briefs/openfo3-claude-verify-brief.md
（指示文 verbatim, file-list filled with the pilot pair). Capability test ONLY:
no ledger flips, nothing counted into any cumulative.

## STEP 0 — canon on the PC: DONE, verified 2026-12-06 ~21:5x JST

- VM f3_decomp @ f5bac1b (clean), 2,661 files excl. .git, tarred (159,160,320 B,
  SHA-256 e3b716d89060c35e9263872012ee0d0879b1d57bdc69ed29a3ed2b564708cbbe),
  scp'd to A:\tmp\f3decomp-src.tar (options inline/quoted), PC-side hash of the tar
  E3B716D8…08CBBE = VM original ✓. Extracted with tar.exe to A:\Project\OpenFallout3-source.
- Arrival verification: PC file count 2,661 = VM count ✓. Spot SHA-256 (PC = VM):
  build/units.json c2c902f2…a9f5 ✓; src/gamebryo2.2/corelibs/nimain/niskinpartition.cpp
  dfd801d3…5515 ✓; src/bsaudio/bsaudio.cpp 2df3c968…639e ✓.
- VM source clone untouched (read-only use).

## STEP 1 — pilot pair selection

### ⚠ Tree-state finding (decisive for the pick)

A:\Project\OpenFallout3 (the tree the brief names) is checked out on branch
`port/staged-changeset` @ f2ad34e ("Preserve pre-port staged work: M0-A intro fixes
and CTDA corrections"), parent = 58cfc508 — the pre-step-2 main-line state. It
predates the whole step-2 programme: e.g. crates/fo3_gamebryo_core/src/ contains
only lib.rs; skin_partition.rs and extra_data.rs do not exist there. The step-2
port code (and every in-house RA verdict) lives in the int6 lineage
(A:\Project\openfo3-int6 @ 417d80b; origin/main = ceddf92 differs only by the two
README commits).

Cross-checks performed:
- Hash sweep: SHA-256 of all 185 .rs files in the OpenFallout3 checkout vs every
  hash recorded in S2-RA-*/RA-*/S2-V-* status files → ZERO matches. No step-2 RA
  ever audited the checked-out version of any port file in that tree.
- NISKIN candidate (below) port files in that checkout: fo3_nif blocks/geometry.rs
  A84494EA… ≠ RA-audited db973c2c…; blocks/skin.rs 61AFD3EF… ≠ RA-audited 18d83759….
- int6's integrated skin_partition.rs = 2899C44D… ≠ the RA-audited w29 copy
  5e59203f… (post-RA fix lanes landed after the FULL RA).

### Candidate A — niskinpartition.cpp ↔ skin_partition.rs (strongest ground truth, wrong tree state)

Ground truth (S2-RA-NISKIN-FULL, element-level, binary-arbitrated, port @ w29 7d2e099,
skin_partition.rs SHA-256 5e59203f…b647): for niskinpartition.cpp's rows —
PASS 16 / MISMATCH 3 (0084d5c0 equals: missing-buffer comparable vs canon unconditional
deref; 0084dd20 set_size: port truncates count on shrink, canon leaves count;
0084f9e0 build_triangle_set_mapping: two differing elements incl. uninitialized-vs-−1
mapping) / UNPROVEN 3 (00840280 shared-data global contents in BSS; 0084dcb0 two
size fields unproven to coincide; 0084f370 save_binary base call outside TU).
Canon file = src/gamebryo2.2/corelibs/nimain/niskinpartition.cpp, 34 functions.
Blocked ONLY by the tree-state finding above: the audited port file exists in
neither the named checkout nor (byte-identically) in int6.

### Decision — pilot pair: niskinpartition.cpp ↔ skin_partition.rs, against the RA-audited port copy

No file in the named checkout can serve (tree-wide absence, above), so the pilot
runs Candidate A with the port side supplied as the exact RA-audited file content,
and that substitution is recorded here as the accounting for the version problem:

- Canon: A:\Project\OpenFallout3-source\src\gamebryo2.2\corelibs\nimain\niskinpartition.cpp
  (2,599 lines, 34 functions in the main unit) — the brief's canon tree, as approved.
- Port: skin_partition.rs, SHA-256 5e59203f…b647 — the byte-exact copy the in-house
  RA audited (VM scratch step2-scratch-ra-niskin-full/skin_partition.rs, hash-verified
  identical to PC worktree openfo3-s2-w29 @ 7d2e099), staged at
  A:\tmp\claude-verify-pilot\skin_partition.rs (PC-side hash re-verified after scp ✓).
  The brief text is used verbatim (BRIEF.md, SHA-256 d6752312…51d, PC copy verified ✓);
  only the file-list slot is filled, and the invocation pointer names the staged port
  file. **Before any production use of Claude checking, the premise must be fixed:
  bring the A:\Project\OpenFallout3 checkout to origin/main (or correct the brief's
  port path to the int6 lineage) — as checked out, that tree contains none of the
  step-2 port code.**
- Why this pair: SMALL (34 canon functions ≤ ~40); MIXED ground truth from ONE
  element-level, binary-arbitrated RA (S2-RA-NISKIN-FULL): 16 PASS / 3 MISMATCH /
  3 UNPROVEN among the 22 in-scope rows — tests false-pass behaviour (the 3 real
  mismatches are subtle: null-path guards, a count field canon leaves unadjusted,
  uninitialized-vs-−1 mapping entries), false-alarm behaviour (16 true PASS rows),
  and 判定不能 discipline (3 rows whose missing evidence is outside the TU).

### Ground truth (S2-RA-NISKIN-FULL, for scoring)

- PASS (16): 0084d630, 0084d7f0, 0084d8e0, 0084da00, 0084dad0, 0084db30, 0084dc20,
  0084dd80, 0084de00, 0084dea0, 0084dee0, 0084e350, 0084e9e0, 0084e9f0, 0084f3e0, 0084fdb0.
- MISMATCH (3): 0084d5c0 equals (port's buffers_equal_* gives (None,None)=true /
  (None,Some)=false; canon EqualBuffers dereferences both pointers unconditionally
  for palette/source-indices/weights — only the bone-index buffer has a presence
  check); 0084dd20 SortedIndexList::set_size (port copies min(count,new) and
  truncates count on shrink; canon copies COUNT elements and leaves the count field
  unchanged); 0084f9e0 build_triangle_set_mapping ((i) all-distinct early
  return-false: canon assigns nothing further, port returns sets.count() as the
  third tuple element; (ii) group-ID mode: failed lookups leave canon mapping
  entries UNINITIALIZED, port pre-initializes to −1).
- UNPROVEN (3): 00840280 shared-data global (BSS tail, contents unverifiable);
  0084dcb0 WeightedPairArray::set_size (canon's two size fields not proven to
  coincide); 0084f370 save_binary (canon's base-class callee body outside the TU;
  port has no base-call element — 判定不能 is the in-house verdict).
- Out of pair scope: 00851500 (port counterpart lives in fo3_gamebryo_core
  geometry.rs, not this file); the remaining ~11 canon functions were not pending
  at FULL time (flipped by earlier NISKIN batch lanes) — Claude verdicts on them
  are recorded but scored as observations only.

## STEP 2 — Claude run

- Sandbox: A:\tmp\claude-verify-pilot\ (BRIEF.md, skin_partition.rs, run.cmd).
- Pre-run state recorded: A:\Project\OpenFallout3 git status clean (0 porcelain
  lines), HEAD f2ad34ea7d2bf2fc7cdbbf4825e51203e1d72e7a, branch port/staged-changeset.
- Invocation (fleet-proven shape): cmd driver run.cmd → `echo. | claude.exe -p
  "<pointer>" --model claude-haiku-5-5 --dangerously-skip-permissions`, cwd = the
  sandbox, foreground over SSH, output to run.log; pointer names the canon file in
  OpenFallout3-source, the staged port file, and REPORT.md as the report target.
- Launched 2026-12-06 ~22:02 JST, completed ~22:22 JST (wall-clock ≈20 min,
  single foreground invocation, no continuation needed). Report: REPORT.md
  (173 lines; copy in step2-scratch-claude-verify-pilot/), session log run.log.
  Claude's totals over its own 114-row table (it counted declarations, virtual
  slots and external helpers individually): 一致 27 / 相違 5 / 判定不能 58 /
  未実装 13 / 対象外 11.
- Untouched-tree verification (post-run): A:\Project\OpenFallout3 git status
  0 porcelain lines, HEAD f2ad34ea… (identical to pre-run) ✓;
  A:\Project\OpenFallout3-source spot hashes re-verified (units.json c2c902f2…,
  niskinpartition.cpp dfd801d3…), file count 2,661 unchanged ✓. Claude modified
  no code; its only write was REPORT.md in the sandbox.
- Run-log note: the router warned "claude-haiku-5-5 isn't described by this
  version's model catalog" — the run completed normally regardless. Claude's own
  closing message discloses it did not re-read every line reference in the final
  pass ("carried over from my earlier analysis").

## STEP 3 — scoring vs ground truth (S2-RA-NISKIN-FULL, 22 in-scope rows)

| ground truth | Claude | n | rows |
|---|---|---|---|
| PASS | 一致 ✓ | 2 | 0084e350, 0084e9e0 |
| PASS | 判定不能 (over-conservative) | 13 | d630, d7f0, d8e0, da00, dad0, db30, dd80, de00, dea0, dee0, e9f0, f3e0, fdb0 |
| PASS | 対象外 (wrong bucket) | 1 | 0084dc20 free_node |
| MISMATCH | 相違 ✓ exact mechanism | 1 | 0084d5c0 |
| MISMATCH | 判定不能, concrete difference flagged | 1 | 0084f9e0 |
| MISMATCH | 一致 ✗ **FALSE PASS** | 1 | 0084dd20 |
| UNPROVEN | 判定不能 ✓ | 2 | 00840280, 0084f370 |
| UNPROVEN | 相違 — mechanism real (see below) | 1 | 0084dcb0 |

Findings:

1. **Its 相違 reports are excellent — zero false alarms.** The 0084d5c0 call is
   precise: canon EqualBuffers returns true on a 0-byte compare without touching
   the pointers, the port's buffers_equal_* return false for (Some,None)/(None,Some)
   regardless of count → divergence exactly when count==0 and one side is missing.
   My spot-check of the cited text (canon L750-777, port L398-426) confirms it.
   The 0084dcb0 相違 is stronger than the house's conservative UNPROVEN but its
   mechanism is real: canon FUN_00a826b0 copies m_uiBufferCapacity pairs and never
   stores that field (canon L333-361, verified); the port copies
   buffer_capacity()=actual length and resets it every call (port L1018-1032,
   verified) — the later in-house binary FIX-RA substantiated exactly this and the
   port was fixed to an explicit never-written capacity field.
2. **One genuine false pass — the dangerous kind.** 0084dd20
   SortedIndexList::set_size: Claude said 一致， asserting the element count does
   not change. The port text it cited (L489-499) in fact truncates
   `count = new_capacity` when shrinking, and copies min(count,new) where canon
   copies the full count and leaves the count field untouched (canon L176-193,
   verified). Claude folded the whole shrink case into "undefined behaviour,
   out of scope" — the exact conflation the in-house RA separated (buffer
   contents past n are UB; the count FIELD value is defined and observable).
   Its two sibling 一致 calls on the same canon body (UIntIndexList::resize,
   BoneArray::Resize) inherit the error.
3. **判定不能 overuse kills throughput.** 13 of 16 true-PASS rows were parked
   because any callee whose body sits outside this one file (virtuals, the
   binary search, the sort, DAT_01016970) made Claude refuse 一致 — a stricter
   proof standard than the house's, under which the same TU's evidence settles
   those callees (e.g. WeightMap's hash = key % 37 is pinned by the Initialize
   body in this file). It followed the brief's letter ("確認できない要素があれば
   判定不能") more strictly than the house applies it. Only 2 of 16 good
   functions were cleared.
4. **One wrong-bucket call:** free_node (0084dc20) was swept into 対象外
   wholesale because it contains a spinlock/freelist; its data-state trace
   (weight/key zeroing, count decrement, LIFO head) is in-scope house material
   (GT: PASS). A brief refinement — data-structure state changes stay in scope
   even where sync/allocation is elided — would fix this class.
5. **Citations are real.** Every citation spot-checked (canon L176-193,
   L269-287, L333-361, L750-777; port L398-426, L489-499, L1018-1032,
   L1050-1066, L1402) points at the code it claims. Caveat: the set_size case
   shows a correct citation can still carry a wrong reading of the cited code.
6. **Minor mapping miss (out of scored scope):** FUN_00a82600 was reported
   未実装， but its port counterpart is WeightMap::initialize_node (weight→+8
   first, key→+4 — same order, verified), which Claude instead mapped to the
   Initialize virtual declaration. Also its save_binary row pairing is muddled
   (canon SaverA83C paired with port load_binary; port save_binary listed as
   port-only) — the 判定不能 bucket still matched ground truth.
7. **Granularity mismatch:** Claude's 114 rows include declaration-only stubs,
   virtual slots and external helpers, most parked as 判定不能/未実装 — noise
   against the house's ledger-row unit. A production brief needs the row scope
   stated (functions with bodies in the canon file; callees settled from the
   whole canon tree, which Claude may read).

## Overall judgement

**Usable as a first-pass DIVERGENCE finder under in-house spot-recheck; NOT
usable as a 一致-clearing checker.** In this sample its 相違 output was
flawless in substance (both concrete mechanisms real, citations exact, zero
false alarms) and it correctly held both clean UNPROVEN rows — but it
false-passed 1 of the 3 real mismatches (a state-field subtlety swallowed by
an over-broad UB call) and cleared only 2 of 16 good functions, parking the
rest as 判定不能. Under the standing rule (Claude's 一致 is never flipped
without in-house re-audit) the false-pass is contained; the low clearance
rate means it adds a high-precision second pair of eyes for step ②, not
throughput. Preconditions for any production use: (1) fix the tree premise
above (the brief's named checkout holds no step-2 code); (2) brief
refinements — callees may be settled from anywhere in the canon tree, UB
covers buffer contents but not well-defined field values, data-state traces
stay in scope next to elided substrate, and the unit of work is the ledger
row / canon function with a body.

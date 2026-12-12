# S2-V-HKPGPMESH verification — FINAL: **PASS (flipped)**

Verifier lane S2-V-HKPGPMESH, 2026-12-05. Target: worktree
A:\Project\openfo3-s2-w24 (branch port/s2-w24), stacked HEAD bb72c17 on
fe48607 on bce9e9b (base 2413b32; `git log`/`status` verified on PC,
tree clean). Canon file: hkgpmesh.cpp (ledger-G145). Port file:
crates/fo3_physics/src/geometry_mesh.rs (+ `pub mod geometry_mesh;`),
1,689 lines, diff = those 2 files only. I verified; I did not fix code.

## 1. Independent element re-audit of the 29 implemented rows — PASS

Every body re-read against the f3_decomp canon bodies
(step2-scratch-hkgpmesh/bodies/*.cpp, cross-checked vs ledger-G145
traces), element-for-element (variables, conditions, order, constants):

First lane (17): 00e11710 (edge checks ab/ac/cb in order, `<=`
tolerance, cross plane, w=len then normalized, w=-dot3(n,a); the canon
diagnostic reporter calls are modelled as the degenerate flag, as the
lane disclosed), 00e118e0 (blocks unwrapped third/second/first, check
called first/second/third), 00e11910 (check with report=1, plane stored
only on success), 00e19cf0 (marker -1, three link slots zeroed, vertex
positions stored, plane via checker report=1; pool allocation = owned
return, substrate), 00e13910 FlipEdge (link/apex swap and the five
binds in canon order, returns prev; port reads edge apex after setting
edge start — apex is the previous edge's start, so the value is the
canon one), 00e12e10 UnbindEdgePair (3 steps, triangle-inequality guard
vs b.link(), swap-on-valid bind-pair helper, b then a bound to null,
a=next / b=prev, both triangles removed, returns true), 00e15ab0
RemoveEdge (fan re-point at the next-edge-start anchor with the
prev-link walk and the fallback link().next() walk, notify = hit-normal
recompute callback in canon position, opposite-side rebind + unlink +
face removal, then own-side rebind + face removal), 00e13f10 (unlink
×3 then face-list removal), 00e12160 (exact xyz equality ×3),
00e122d0 (face scan, prev-starting-at-2 walk), 00e12640 (expand by
strided count, positions in list order, returns strided count;
uninitialized tail zero-filled in Rust, disclosed), 00e12920
(`flag & 0xfffffffc == 0` → false), 00e12140 (both guards, secondary
copied over primary per node), 00e11b00 (mul4 over all vertices, then
face update, then statistics update — callback seams in canon order),
00e21d40 (larger dot wins, ties → second), 00e21ed0 (branch structure
identical, w bits = 0x3f000000 | index), 00e221e0 (record-on-improve
only, returns stored best).

Second lane (12): 00e13750 BuildHull (release first; count>3 only;
options false/true; status != 3 discards builder and returns false),
00e12960 flood fill (tags reset to -1, stack seeded with edges 0/1/2,
pop-then-follow-link, (9>>2k)&3 / (18>>2k)&3 maps, tag = counter-1),
00e12bc0 (collect with duplicates on from→to replacement and on
already-to, naked reverse-edge pair binding, vertex removal last),
00e126c0 (no-triangles early return, base index = existing geometry
size, map value = map size + base, -1 for missing, material copied,
winding flip swaps indices 1/2), 00e18ed0 edge split (naked and linked
cases: corners, start rewrites and bind order verbatim; plane recompute
callback order t1[,t2],source[,linked] — see the one noted modelling
difference below), 00e155b0 (descriptor face collection incl. the
vertex-fan do-while, membership test, returns 1/0), 00e11a60 (zero
vector assigned, then hit-normal recompute per node — on failure the
node keeps the zero vector, matching canon), 00e157f0 (release, zero
vector, two lists freed, two flags cleared, in canon order),
00e191a0 (pool push with -1/-1 markers, zero vector + position
assigned, split callback), 00e22320 (see §3), 00e17f40 (repeat-until-
stable passes; min-dot / fabs area-error gates; fan-closed test;
mark 0/+1/+2, common==2 over fan A; next-face correction via
edge.next().link(); RemoveEdge without notify; finish / release /
tag(-1) callbacks in canon order at the end), 00e1bd30 plane cut
(classification: distance = y+x then z products plus plane w, zeroed
when square <= tolerance, code 1/2/3; master test = lexicographic
compare <= 0 or naked; product threshold §3; fraction a/(a-b), new
vertex distance = zero vector; **cloned triangles inserted at the HEAD
of the face list, matching the canon pool allocation, so a pass never
revisits a clone**; same edge index re-examined after a split; removal
phase sums distances in order, sum==0 faces unlinked all-then-removed,
side = sum>=0 ? 0 : 1; repair then release only when something was
removed; split-sides separation + link resolution last; returns 1 with
all sides 0 when the plane does not straddle, else 0).

Noted modelling difference (accepted, not a divergence of the row's
own computation): in 00e18ed0 the port's cloned triangles are appended
at the face-list tail, whereas the canon pool allocator
(00e241a0 — itself one of the arbitrated substrate rows) inserts at
the head. The split body itself performs no face-list traversal after
cloning, and its corners/bind/plane order is verbatim; the lane
disclosed this in S2-W2-HKPGPMESH-2-STATUS.md. All other seams
(callbacks for cross-file bodies) are disclosed in the lane statuses
and keep canon call order.

## 2. Arbitration spot-check of the 22 substrate rows — HOLDS

Three rows re-read from their canon bodies:
- 00e241a0 (pool node allocation): free-list/block acquisition,
  copy-construct of the node value, list linking, count increment.
  Allocator plumbing only.
- 00e22ec0 (field-copy assignment): copies exactly 14 int fields from
  source to self, returns self. No computation.
- 00e22520 (diagnostic): formats a fixed error string into a stack
  buffer and reports it through the error object (conditional
  debug-break). Diagnostic only.
None of the three has any game-visible behaviour beyond
allocator/diagnostic/lifetime plumbing. The coordinator arbitration
stands for all 22 rows (modernization-confirmed), under its standing
caveat.

## 3. Constants spot-check — PASS (2 checked in depth, 1 corroborated)

- Zero vector (00e11a60 / 00e157f0 / 00e191a0, also the 00e1bd30 new-
  vertex distance): my own scan of the workspace Fallout3.exe
  (v1.7.0.3) finds **zero code references** to VA 0x01267e30 in the raw
  image; f3_decomp corroborates independently —
  hkaabbtreequeryutils.cpp:688 annotates it "zero vector (bss)" and
  hkaragdollinstance.cpp:868 binds it to a variable named `zero`.
  Port value (0,0,0,0) correct.
- Edge-split product threshold (00e1bd30, double at VA 0x01012060):
  my own read of the exe .data raw bytes at that VA = 00×8 = **0.0**.
  Port condition `a*b < 0.0` correct.
- (Corroborated) 00e22320: VA 0x010c7160 lies in .data's BSS tail
  (beyond raw end, within virtual size — verified from the exe section
  table) = zero negation base; hkgpmesh.cpp's own decomp annotations
  (lines 4014–4015) name 0x010c7160 "constant vector (zero)" and
  0x010c8440 the point-in-triangle tolerance -FLT_EPSILON; the body's
  d*d threshold is the FLT_EPSILON literal 1.192092896e-07, which the
  port writes as f32::EPSILON. All match.

## 4. Remainder honesty — PASS

The port file contains no VA references at all; none of the 104
remainder VAs (first lane's 116 minus this lane's 12, set-verified)
appears anywhere in the diff. Diff scope = geometry_mesh.rs + lib.rs
only. The 104 rows stay 関数がない未実装.

## 5. Naming — PASS

Full diff (2413b32..bb72c17) greps clean: 0 occurrences of FUN_ /
DAT_ / Cls_ / decompiler-style identifiers in code or comments.

## 6. Scoped build+test (PC, windowless) — PASS

Disk first: A: 117.75 GB / C: 32.65 GB free (both ≥ 30 GB floor).
CARGO_TARGET_DIR=A:\tmp\s2t-w24 (private), CARGO_BUILD_JOBS=6,
cargo = C:\Users\metal\.cargo\bin\cargo.exe, worktree
A:\Project\openfo3-s2-w24.
- `cargo check -p fo3_physics` — exit 0.
- `cargo test -p fo3_physics` — exit 0: **4 passed / 0 failed**
  (3 lib unit tests + 1 cell_unload integration test; 0 doc tests).

## Verdict

**PASS.** STEP2-STATUS.md flipped, scope: the 29 implemented G145
rows → verified-PASS; the 22 arbitration rows →
modernization-confirmed (spot-check held); the 104 remainder rows
remain 関数がない未実装. S2-V-HKPGPMESH done; slot released.

# S2-RA-PARTICLE-BLEND — scoped independent element re-audit of rows 008b0e40 + 00abb9d0 (VM, READ-ONLY)

DONE 2026-12-05. Lane: S2-RA-PARTICLE-BLEND (VM, read-only; no code
changes, no builds/tests, no flips). Code under audit: w27 @
**c4a23b36fd78a3d8266e0e55714417f84bb3011b** (branch port/s2-w27,
parent 4c3e105), diff obtained read-only via PC git
(`git diff 4c3e105 c4a23b3`: 1 file,
crates/fo3_render/src/particle_system.rs, +16/−3) and the committed
file cross-read in full on the VM. Canon: ledger-G060 / ledger-G072
traces (check), f3_decomp bodies (primary), Fallout3.exe
(playercam-work copy, objdump by this lane) as arbiter.

## Verdict summary

- **008b0e40 — PASS** (fresh flip verdict; see flip state below)
- **00abb9d0 — PASS** (the BLOCKING blend seam named by
  S2-RA-PARTICLE-IMPL is closed by the callee fix; the row's own
  elements were already exact and are unchanged)

## Current flip state (from STEP2-STATUS.md, determined by this lane)

- **008b0e40: NOT flipped.** It appears in no flip list in
  STEP2-STATUS.md (not in the BATCH-6 20, not in the coordinator's
  37-row PARTICLE bookkeeping list in S2-RA-PARTICLE-FULL — that
  audit's scope was the G072 emitter-controller file, where this
  G060 niblendinterpolator.cpp row does not appear — and not in
  BATCH-15 / BATCH-22). The only prior record mentioning it is the
  implementation record itself. So this lane's duty for it is a
  **fresh flip verdict**, not flipped-row safety.
- **00abb9d0: NOT flipped.** Held pending MISMATCH by
  S2-RA-PARTICLE-IMPL; BATCH-22 flipped only the other 4 rows and
  explicitly left 00abb9d0 pending. Fresh verdict below.

## Canon, re-derived by this lane from the binary

### 008b0e40 (niblendinterpolator.cpp, ledger-G060; real exe VA 0x008b0e40, 111 bytes)

This lane's own objdump of 0x8b0e40–0x8b0eaf:
- `cmpb $0x1, 0xe(%esi)` / `jne` — interp count (byte +0xE) compared
  to 1.
- Equal branch: `mov 0x18(%esi),%ecx` — the single interpolator at
  +0x18 loaded **with NO null test**; vtable slot +0xc4 called with
  the two floats in original (start, end) order; `ret $0x8`. No
  other entry is touched.
- Not-equal branch: loop counter `uc` from 0 while `uc <` byte at
  +0xD (array size); item address = array at +0x14 + uc·0x18
  (`lea (%eax,%eax,2)` then `lea (%ecx,%eax,8)` = 24-byte stride);
  item's interpolator at item+0 tested non-null (`test %ecx,%ecx` /
  `je` skip); each present one called through vtable +0xc4 with
  (start, end).
- **No store to any field of the blend itself anywhere in the
  body** — the only self reads are +0xD / +0xE / +0x14 / +0x18.

f3_decomp niblendinterpolator.cpp @fnv 0x00a36e10 (lines 637–652)
is element-identical to the binary, including the layout struct
(array size, interp count, array +0x14, single interpolator +0x18).

**Ledger-trace note (my own reading, as tasked):** ledger-G060's
canon_trace for 008b0e40 is abbreviated — "FOR: every item with
m_spControllerInterpolator != 0; CALL: item interpolator
SetActiveTimeRange(fStart, fEnd)" — and **omits the count==1
branch entirely**. The binary governs: the count==1
single-interpolator shortcut is a real, first element of the body,
and any verdict taken from the abbreviated trace alone would
wrongly pass the old unconditional all-entries port. The
implementation record's flag on this point is correct.

### 00abb9d0 (nipsysemitterctlr.cpp, ledger-G072; exe VA 0x00abb9d0, 65 bytes)

This lane's objdump of 0xabb9d0–0xabba11 plus the base helper at
0x8b2620:
- First the two floats are re-stacked in original order and the
  base helper at **0x8b2620** is called. That helper (verified at
  0x8b2620–0x8b2643): loads the interpolator at **+0x34**, null-
  tests it, and if present calls its vtable +0xc4 with
  (start, end).
- Then 00abb9d0 loads the interpolator at **+0x40**, null-tests
  it, and if present calls its vtable +0xc4 with (start, end).
- Nothing else. f3_decomp @fnv 0x00c1bbc0 and the nisingleinterp-
  controller helper @fnv 0x00a38e90 agree element-for-element.

## Per-row element verdicts

### 008b0e40 — PASS

Port `BlendInterpolator::set_time_range` at c4a23b3
(particle_system.rs:549–561), element by element against the
binary body above:
- count==1 → canon forwards ONLY to the single interpolator
  (+0x18) and returns. Port: `if self.single_channel { forward to
  single_interpolator if present; return; }` — no entry is
  touched. ✓ The representation mapping canon byte +0xE == 1 ↔
  port `single_channel` is the same mapping already-flipped row
  00abbd40 passed on (canon unk0E == 1 && key == unk0F ↔ port
  `single_channel && key == single_index`, S2-RA-PARTICLE-FULL
  PASS), and the new `single_interpolator` field is the port's
  representation of canon +0x18, kept apart from the channel array
  exactly as canon keeps it apart from +0x14.
- count!=1 → canon loops the array in index order, forwarding to
  each present item interpolator. Port: iterates `entries` in
  order, forwarding to each `Some` entry interpolator. ✓
- Canon stores nothing on the blend. Port: the old
  `lo_key_time = lo; hi_key_time = hi;` self-store is **removed**
  by this diff; the function writes no self field. ✓ (The
  distinguisher S2-RA-PARTICLE-IMPL constructed — count-1 blend
  whose single differs from an entry, plus the blend's own range
  recording the call — is closed on both halves.)
- Arguments forwarded in (lo, hi) = (start, end) order at every
  call, matching the binary's re-stacking. ✓
- Seam, judged **NON-BLOCKING**: canon dereferences the single
  interpolator in the count==1 branch without a null test; the
  port forwards only when `single_interpolator` is `Some`. This
  is the None-guard modelling standard already accepted for
  flipped rows in this same file (e.g. 00abba20, whose canon
  dereferences interpolators the port None-guards), and a
  count==1 blend with a null single is not reachable through
  canon's own Add/Remove mutators, which always set it. Named in
  the implementation record; the judgement stands.

### 00abb9d0 — PASS

Port `EmitterController::set_active_time_range`
(particle_system.rs:1840–1847, unchanged by this diff):
- Element 1: base step forwards (start, end) to the controller
  interpolator (+0x34) when present. Port: `controller_interpolator`
  forwarded first, gated on `Some`. ✓ (Binary-verified base helper
  0x8b2620 by this lane, above.)
- Element 2: the visibility interpolator (+0x40) receives the
  same call when present, after the base step. Port:
  `visibility_interpolator` forwarded second, gated on `Some`. ✓
- Argument order (start, end) preserved at both forwards. ✓
- The row's only defect was its blend callee: when either slot
  holds a blend, the call now lands in the canon-shaped
  `BlendInterpolator::set_time_range` proven PASS above. The
  BLOCKING seam is closed.
- Observation (not a blocker, charged elsewhere by standing
  practice): the downstream effect inside a non-blend callee
  interpolator is that callee class's own row, not this row's —
  the same charging principle S2-RA-PARTICLE-FULL applied to
  00abc230 †. This row's elements are the two gated forwards,
  and both are exact.

## Flipped-row safety (independently re-verified by this lane)

Caller enumeration, re-run by this lane via PC `git grep` over
the whole tree at c4a23b3 plus a full read of the touched file:
- `BlendInterpolator::set_time_range` ← only
  `Interpolator::set_time_range` (Blend arm, :602).
- `Interpolator::set_time_range` ← only
  `Interpolator::set_active_time_range` (:609) and the blend
  forwarding itself (:552/:558, which are this row's own body).
- `Interpolator::set_active_time_range` ← only
  `EmitterController::set_active_time_range` (:1842/:1845) —
  row 00abb9d0 itself, not flipped.
- `EmitterController::set_active_time_range` ← **no callers
  anywhere in the tree** (grep: only its definition at :1840).
So no flipped row's code path calls the changed function at all.
The implementation record's enumeration is exact.

Struct-sharing flipped rows, each re-checked against the diff
(3 hunks only: field +460, `new` default +492, `set_time_range`
rewrite 541–561):
- **008b0920** FindHighestWeightIndex (`find_highest_weight_index`,
  :518–538): reads fixed/fixed_index and entry weights only;
  byte-untouched by the diff. Preserved.
- **00abbd40** GetValue (`BlendController::get_value`, :1507):
  reads single_channel/single_index/single_value/entries — all
  unchanged in meaning and defaults; byte-untouched. Preserved.
  (The 00abb9a0-family `get_value_for_index`, :541-adjacent above
  the rewrite, is likewise byte-untouched.)
- **00abb930** blend factory (`create_blend_interpolator`,
  :1566): constructs only via `BlendInterpolator::new`; `new`
  gains exactly one defaulted field (`single_interpolator: None`)
  and every pre-existing field keeps its exact initial value
  (verified in the diff hunk and the full `new` body), so
  constructed blends are observably identical for every
  pre-existing reader. Preserved.
- **00abba20** BlendController UpdateKeyTimeRange
  (`BlendController::update_key_time_range`, :1485): reads ranges
  through `Interpolator::time_range()` →
  `BlendInterpolator::time_range()` (:563–565), which returns
  `(lo_key_time, hi_key_time)`. **Named seam re-verified:**
  `lo_key_time` / `hi_key_time` and `time_range()` are
  byte-untouched by this diff, and since the only in-tree path
  that ever wrote them was the removed self-store inside
  `set_time_range` — a function with no flipped-row caller (see
  enumeration) — blends now keep their `new` defaults
  (NEG_TIME / NEG_TIME) in those fields permanently. No state
  00abba20 can observe changes: it reads ranges of the
  controller's first/second interpolators, whose own range
  behaviour is untouched, and canon agrees (canon's blend
  SetActiveTimeRange stores no range either, so a canon blend's
  range query cannot observe that call). Preserved.
- **00abc2f0** emitter-controller update (flipped via FIX2 /
  BATCH-15): uses `as_blend_mut` / `update_normalized_weights` /
  `get_value_for_index` — all byte-untouched. Preserved.
- fo3_nif blend parsing is a separate type (BlendCore) in another
  crate; the diff touches only fo3_render. Untouched.

The implementation record's flipped-row safety claim stands in
full, including the time_range()/lo-hi seam.

## Naming grep

ZERO. Grep of all added lines in the c4a23b3 diff for
FUN_ / DAT_ / Cls_ / GlobalObjectO2: **0 hits** (this lane's own
grep over the diff's `+` lines; the added doc comments use only
descriptive wording).

## Bottom line

**PASS: 008b0e40, 00abb9d0** — both rows are element-exact at
w27 @ c4a23b3 and flip-eligible on the coordinator's PC batch
build/test at that HEAD (this lane ran no builds/tests and
flipped nothing). Neither row was previously flipped. One
coordinator note, carried from the implementation record and
confirmed by this lane: ledger-G060's canon_trace for 008b0e40
omits the count==1 branch — the binary carries it, the fix
follows the binary, and the trace may be worth re-recording.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle-blend/
(diff.txt, grep.txt, ps.rs = the committed particle_system.rs at
c4a23b3).

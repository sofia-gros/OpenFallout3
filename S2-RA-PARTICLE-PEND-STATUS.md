# S2-RA-PARTICLE-PEND — independent element re-audit, PARTICLE pending rows (VM, read-only)

DONE 2026-12-05. Lane: S2-RA-PARTICLE-PEND (VM, read-only; no code
changes, no builds/tests, no flips, no ledger edits).
Binary: playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5
(verified this lane); all binary facts below re-derived by this lane
with capstone (scratch: step2-scratch-ra-particle-pend/disasm.py).
Port under audit: w27 @ a0b3c97 lineage, read in the on-VM extract
step2-scratch-ck-cloneitems/src (git-archive of a0b3c97), file
crates/fo3_render/src/particle_system.rs (cited as PS below).

## Scope — exact set identified BEFORE auditing

| # | Ledger | Line | VA | Canon item | Prior state |
|---|--------|------|----|-----------|-------------|
| 1 | ledger-G072 | 54 | 008cd640 | static-data address accessor, RET &static (nipsysemitterctlr.cpp) | UNPROVEN |
| 2 | ledger-G072 | 59 | 008d0810 | reference-object Initialize (nipsysemitterctlr.cpp) | UNPROVEN |
| 3 | ledger-G072 | 108 | 00abbcc0 | blend child / bool key-data setup (nipsysemitterctlr.cpp) | UNPROVEN |
| 4 | ledger-G069 | 165 | 00837940 | ScaledTimeController ComputeScaledTime (nitimecontroller.cpp); its port counterpart is `compute_scaled_time` in the PARTICLE port file, flagged "simplified model / unaudited" by S2-RA-PARTICLE-FIX2 | UNAUDITED |

Out of scope per brief: 00c1c2f0 (step-1 ledger defect — not audited);
00ab820/00abf020 (already 合格, coordinator adjudication).

## Verdict summary

- **PASS: 0**
- **UNPROVEN / PENDING: 3** — 008cd640, 008d0810, 00abbcc0
- **MISMATCH: 1** — 00837940 (compute_scaled_time)

No row is flip-eligible from this lane.

## Per-row element verdicts

### 1. 008cd640 — UNPROVEN (name-list model of a pointer-identity accessor)

Binary (this lane): the function at 0x8cd640 is `mov eax, 0x1092894;
ret` — it returns the ADDRESS of one specific static object. That
object is constructed by the static initializer at 0xd01c00
(`mov ecx, 0x1092894; push 0xe2cb40; push 0x108ed88; call 0x7bb010`),
and the name string at 0xe2cb40 reads "NiBoolData" (bytes read by
this lane). The object's class vtable at 0xe30bfc has this very
accessor at slot +8 (0x8cd640), confirming the returned object is the
class object itself.
Port: `bool_data_class_names() -> &["NiBoolData"]` (PS:1150). The
VALUE is correct, but canon's element is pointer identity to a
runtime-constructed object; the port returns a name list. Exactly the
shape S2-RA-PARTICLE-FULL held UNPROVEN for the four sibling
accessors, and the port's other RTTI accessors return name CHAINS —
here there is not even a chain, because the canon return is the
object, not a list. No wrong element; no element-provable
representation exists in the port model. UNPROVEN stands.

### 2. 008d0810 — UNPROVEN (one named element: the +0 class-table word store)

Binary (this lane), body at 0x8d0810 in full: base-init call
0x825800; `[this+8] = 0`; **`[this+0] = 0x00E31234`** (immediate =
address of the class vtable in .rdata; its slots read by this lane:
0x8d0970, 0x987c70, 0x8d0830, 0x887da0, …); `[this+0xC] = 0`;
`[this+0x10] = 0`; return this.
Port `RefObject::initialize` (PS:1139): base hook first
(base_init_calls += 1), field_08 = 0, field_0c = 0, field_10 = 0,
returns &mut Self — every element matches EXCEPT the +0 store: the
port carries no class-table word, and its own doc comment records
the assignment as "represented by the base hook", i.e. modelled, not
element-proven. The stored word is part of this row's canon body
(the word every virtual dispatch reads; cf. row 00abd330, where the
vtable-reset element had to be implemented to flip). UNPROVEN
stands; flips only if a class-table-word representation is added.

### 3. 00abbcc0 — PENDING (one named element: the mapped type byte; no static proof exists)

Binary (this lane), body at 0xabbcc0 in full: gate = third argument
(key type) unsigned > 0 (`cmp [esp+0x10], 0; jbe`); if the child
pointer at +0x10 is empty, allocate 0x18 bytes and construct inline
(base call 0x825800, vtable word 0xe30bfc, +8/+0xC/+0x10 = 0,
byte +0x14 = 0), then smart-pointer assign (call 0x8e9650); call the
child key setup M (0x8cd710) with (keys, count, type); then clear
the flag byte at this+0x14. Else branch (type == 0, at 0xabbd2b): if
the child exists, M(0, 0, 0) — and the +0x14 flag is NOT cleared on
this path. M itself (0x8cd710): if the previous array (+0xC) is
non-null, release it through the per-type cleanup table
`[prev_type*4 + 0x1092160](prev_array)`; then if keys ≠ 0 AND
count ≠ 0, store count → +8, keys → +0xC, type → +0x10, and the
mapped byte `byte[type + 0x1091fbe]` → +0x14; otherwise zero
+8/+0xC/+0x10/+0x14 (tail at 0x8cd75a).
Port `BoolInterpolator::setup_key_data` + `BoolKeyData::set_keys`
(PS:373 / PS:332): gate, lazy creation, M call, flag clear only on
the type > 0 path, else-branch set_keys(empty, 0) — all match
element-for-element (the port's `!keys.is_empty() && key_type != 0`
store condition is equivalent to canon's keys∧count condition
through this row's entry points; previous-array release is Vec-drop,
the standing allocation-model standard).
**The single unproven element is the mapped type byte.** Canon
stores `table[type]`; the port stores `key_type as u8` (identity).
Evidence that no static proof exists in this binary (this lane):
the table base 0x1091fbe lies inside .data's virtual range
(0xF46000–0x116B79C) but beyond its file-backed raw end (raw size
0x126800 → file-backed only up to VA 0x106C800), so the exe file
contains NO bytes for the table — it is runtime-initialised memory.
A whole-file scan for the imm32 0x01091FBE found exactly 5
references, all in .text, and every aligned occurrence is a READ of
the form `mov dl, byte ptr [eax + 0x1091fbe]` (M itself at 0x8cd742
and the sibling key-setup bodies, e.g. 0xacc08f); no instruction in
the exe stores to the table. Its contents are established only at
runtime. Per the brief's standing note, the row is returned as
**PENDING** with this evidence statement — identity of the mapping
may hold for valid key types but is not proven, and a wrong byte
would be stored on every nonzero-type call. Settleable only by a
runtime dump of the table at 0x1091fbe after static init.

### 4. 00837940 (compute_scaled_time) — MISMATCH (simplified model; named elements)

Canon (ledger-G069 line 165 trace, corroborated by this lane's
disassembly of the body at 0x837940 — prologue, sentinel checks and
the thread-local cache block read directly): ComputeScaledTime is a
STATEFUL accumulator —
(1) if start time (+0x1C) == −FLT_MAX, start time := time;
(2) if last time (+0x20) == −FLT_MAX, weight-adjusted time (+0x24)
:= 0 and elapsed := (flags & 1) ? 0 : time; else elapsed :=
time − last time;
(3) weight-adjusted += frequency (+0xC) × elapsed; scaled :=
weight-adjusted + phase (+0x10); last time := time;
(4) thread-local cache: if cached hi/lo/input/cycle-type all match,
return the cached scaled value; the cache fields are stored on the
compute path;
(5) cycle transform only when hi ≠ −FLT_MAX and lo ≠ +FLT_MAX:
case 0 wraps via Remainder(scaled − lo, span) + lo (span == 0 →
lo); case 1 ping-pongs on Remainder(scaled, 2·span) — applied to
the scaled value itself, NOT scaled − lo — then + lo; other cycle
types get NO transform;
(6) unconditional clamp of the result into [lo, hi] for ALL cycle
types;
(7) reverse bit (flags >> 4) & 1: scaled := hi − (scaled − lo);
(8) cache store of the result; return it.
Port `EmitterController::compute_scaled_time` (PS:1866) is a PURE
function of (phase, frequency, time, start, stop, cycle): raw :=
phase + frequency × time, then wrap / ping-pong / clamp into
[start, stop] gated on stop > start. Named divergences:
- elements (1), (2), (3) absent: no sentinel init, no
  weight-adjusted accumulation, no last-time store (the port takes
  &self and mutates nothing). Values coincide only for a constant
  frequency over an uninterrupted call sequence; a frequency change
  or any history dependence distinguishes them.
- element (4)/(8) absent: no thread-local cache read or store.
- element (5) differs: the port gates ALL cycle handling on
  stop > start (canon gates on the hi/lo sentinel pair), and its
  ping-pong folds (raw − start), where canon folds the accumulated
  scaled value itself before adding lo — different results when
  lo ≠ 0.
- element (6) differs: the port clamps only in its catch-all cycle
  branch and only when stop > start; canon clamps unconditionally
  after the switch for every cycle type.
- element (7) absent: no reverse-bit reflection at all.
This is the "simplified model" S2-RA-PARTICLE-FIX2 disclosed; on a
fresh full audit it is a MISMATCH, not merely unproven — the canon
elements are fully provable from the binary and the port does not
implement them. The row needs a stateful implementation (sentinel
init, accumulation, cache, reverse) in its own fix lane; note the
canon body belongs to the NiTimeController base, so the fix
touches the shared controller state used by row 00abc2f0's gate.

## Bottom line

PASS 0 / UNPROVEN-PENDING 3 (008cd640, 008d0810, 00abbcc0) /
MISMATCH 1 (00837940). Nothing flips on this record. 00abbcc0's
holding element is settleable only by a runtime dump of the byte
table at 0x1091fbe; 008d0810's by adding a class-table-word
representation (canon value 0x00E31234); 008cd640's by a
pointer-identity representation for the static class object at
0x1092894 (name "NiBoolData" value-verified); 00837940 needs the
stateful ComputeScaledTime implementation.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle-pend/

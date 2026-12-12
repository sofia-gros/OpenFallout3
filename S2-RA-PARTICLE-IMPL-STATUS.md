# S2-RA-PARTICLE-IMPL — scoped independent element re-audit of the 8 NOT-IMPLEMENTED PARTICLE rows (VM, READ-ONLY)

DONE 2026-12-05. Lane: S2-RA-PARTICLE-IMPL (VM, read-only; no code
changes, no builds/tests, no flips). Code under audit: w27 @
**4c3e105125ecf4b092ac419ba7fe30ac35d188a9** (parent 6efbd16), diff
obtained read-only via PC git (`git diff 6efbd16 4c3e105`, +156/−3:
fo3_render/src/particle_system.rs +142/−0, fo3_nif/src/blocks/
particles.rs +14/−3) and cross-read in the impl lane's VM extract.
Canon: ledger-G072 traces (check), f3_decomp bodies (primary),
Fallout3.exe (playercam-work, objdump + direct section reads) as
arbiter. Scope: exactly the 8 rows S2-RA-PARTICLE-FULL found
NOT-IMPLEMENTED.

## Verdict summary

- **PASS: 4** — 00abb1b0, 00abb2b0, 00c1c280, 00c1c300
- **MISMATCH: 1** — 00abb9d0 (blend seam judged BLOCKING, see below)
- **UNPROVEN: 3** — 008cd640, 008d0810, 00abbcc0

**Exact PASS list (the coordinator's future flip scope, pending the
PC batch at 4c3e105 + VM check): 00abb1b0, 00abb2b0, 00c1c280,
00c1c300.**

## Per-row element verdicts

### 00abb1b0 (niparticlesystem.cpp, stream load sub-step) — PASS
Canon (decomp @fnv 0x00c1b3a0; ledger trace agrees): base load call;
stream read of 1 byte into the flag through the stream object with
its cursor advanced by the amount read (count argument 1);
`m_c4 = (flag != 0)`; reset-stream-state call on the stream.
Port: the new private `NiParticleSystem::load_binary` (fo3_nif
particles.rs) does NiGeometry::read (the base load, unchanged from
the monolithic read's first step), then `read_bool` (exactly 1 byte,
`read_u8() != 0`, cursor advances by that byte), stores it as
world_space, then calls the file's existing `reset_stream_state()`
(the same no-op stream-state step the already-flipped emitter-
controller load uses). `read` then reads the u32 count + modifier
refs exactly as before — byte consumption and observable results of
`read` are unchanged. Every element in order.

### 00abb2b0 (niparticlesystem.cpp, intrusive-list anchor insertion) — PASS
Canon (decomp @fnv 0x00c1b520, verified against the ledger trace):
node allocated from the pool; node element = ref; node prev =
anchor; node next = anchor's next; if anchor had a next, that node's
prev = node, else the list tail = node; anchor's next = node;
count++; return node. Port `RefList::insert_after_anchor(anchor,
item) -> usize` inserts at anchor+1 in the Vec model: the new
element sits directly after the anchor, the following element's
predecessor relationship and the tail consequence are exactly the
Vec insert semantics, len grows by one, and the new index is
returned. Observable list semantics identical — the same standard
the flipped add-head row 00af0680 passed on. (Allocation is
Vec-modelled, as everywhere in this list.)

### 008cd640 (nipsysemitterctlr.cpp, static-data address accessor) — UNPROVEN
Canon: `RET &g_011f4054`. Binary-verified by this lane: the function
at 0x8cd640 is `mov eax, 0x1092894; ret`, and its static initializer
at 0xd01c00 constructs that static with the name string at 0xe2cb40
= "NiBoolData" (read from the exe's .rdata by this lane) — so the
VALUE the impl lane chose is correct. But the port's
`bool_data_class_names() -> &["NiBoolData"]` is a name-list model of
a pointer-identity accessor: exactly the shape S2-RA-PARTICLE-FULL
held UNPROVEN for the four sibling accessors (008b4ff0, 00c1c2f0,
008b6c30, 008b7570 — "name-list model only; pointer/array identity
is not element-provable in the model"). Consistency with that
standing precedent: modelled-only, UNPROVEN. No wrong element; the
row simply has no element-provable representation in the port model.

### 008d0810 (nipsysemitterctlr.cpp, reference-object Initialize) — UNPROVEN (seam judged NOT non-blocking)
Canon (decomp @fnv 0x00a56be0; binary at 0x8d0810 agrees): base init
call (0x825800-family hook); unk08 = 0; **unk00 = &DAT_0109a864 (the
class-table / vtable word)**; unk0c = 0; unk10 = 0; return this.
Port `RefObject::initialize`: base hook (counter), field_08 = 0,
field_0c = 0, field_10 = 0, returns &mut Self — every element except
the vtable-word assignment, which the impl lane named as a seam.
**Seam judgement: BLOCKING for a PASS, so the row is UNPROVEN.** The
canon assignment stores a specific, readable value at offset +0 —
the word every virtual dispatch on the object reads. The port
stores nothing there and its own comment records the assignment as
"represented by the base hook", i.e. modelled, not element-proven.
That no current port code dispatches through this new type is a
statement about today's callers, not an element proof: the stored
word itself is part of this row's canon body and has no port
counterpart (contrast row 00abd330 in FIX2, where the vtable-reset
element had to be implemented to flip). All other elements match;
the row flips only if a vtable-word representation is added or the
coordinator accepts the FULL-audit modelled-only standard changing.

### 00abb9d0 (nipsysemitterctlr.cpp, SetActiveTimeRange propagation) — MISMATCH (seam judged BLOCKING)
Canon: base helper FUN_00a38e90 (nisingleinterpcontroller.cpp @fnv
0x00a38e90) forwards the range to the controller interpolator
(+0x34) if present, via its virtual SetActiveTimeRange; then the
visibility interpolator (+0x40) receives the same call if present.
Port `EmitterController::set_active_time_range` reproduces that
two-slot, presence-gated forwarding exactly, delegating to
`Interpolator::set_active_time_range` → the pre-existing
`set_time_range`. **Seam judgement: BLOCKING — a constructible input
distinguishes port from canon.** When either slot holds a BLEND
interpolator, canon's blend body (niblendinterpolator.cpp @fnv
0x00a36e10, read by this lane) is: if the blend's interpolator
count is 1, forward ONLY to its single interpolator and return;
otherwise forward to each present entry interpolator — and it
stores no range on the blend itself. The port's
`BlendInterpolator::set_time_range` instead stores lo/hi on the
blend (observable via its `time_range()`) and forwards to ALL
entries unconditionally, ignoring its single-channel state.
Concrete distinguisher: a blend with count 1 whose single
interpolator differs from an entry interpolator — canon forwards to
the single only and leaves the blend's own range untouched; the
port forwards to the entry and records the range on the blend. The
impl lane correctly left the other-file callee unchanged; the
consequence is this row cannot pass until the blend callee gains
the canon shape (single-interpolator shortcut, no self-store) in
its own lane. The two-slot forwarding elements themselves are exact.

### 00abbcc0 (nipsysemitterctlr.cpp, blend child setup — bool interpolator key-data setup) — UNPROVEN
Canon (decomp @fnv 0x00c1bf10, fully re-derived from the binary by
this lane): gate = third argument (key type) > 0 (`cmp` at
0xabbcc3); if the child smart pointer is empty, allocate a 0x18-byte
child (ctor at 0x8cd650: base call, fields +8/+0xC/+0x10 zeroed,
byte +0x14 zeroed, vtable 0xe30bfc); call the child's key setup
M at 0x8cd710 with (keys, count, type); clear the flag at +0x14.
Else branch: if the child exists, M(0, 0, 0). M itself (binary):
release the previous array first through the per-type cleanup table
(indexed by the previous type at +0x10, called with the previous
array at +0xC); then, if keys pointer ≠ 0 AND count ≠ 0, store
count → +8, keys → +0xC, type → +0x10, and the mapped type byte
`table[type]` (byte table at 0x1091fbe) → +0x14; otherwise zero
+8/+0xC/+0x10/+0x14. The sole caller (0xabbf40, inside the emitter-
controller data link step) passes (fields[7] keys, fields[8] count,
fields[6] type) — the impl lane's account of the argument order is
binary-correct.
Port `BoolInterpolator::setup_key_data` + `BoolKeyData::set_keys`:
gate, lazy creation, flag clear, and the else-branch M(0,0,0) all
match; previous-array release is Vec-drop (allocation-modelled, the
usual standard); count is the Vec length, which is the port's
representation of the (array, count) pair. **One element is
UNPROVEN: the mapped type byte.** Canon stores `table[type]` where
the table at 0x1091fbe lies above the .data section's file-backed
range (between .data end 0x106c800 and .tls 0x117c000 — runtime-
initialized memory, not readable from the exe file), so this lane
could not read a single table entry. The port stores `key_type as
u8` (identity truncation). Identity may well hold for the valid key
types, but it is not proven, and a wrong byte is stored on every
nonzero-type call — under the doubt rule the row is UNPROVEN, not
PASS and not MISMATCH. (The port set_keys' extra `key_type != 0`
store condition differs from M's keys∧count condition in isolation,
but through this row's entry it is unreachable: setup_key_data only
ever calls it with type > 0 or with (empty, 0). It does not affect
this verdict; it is noted for any future direct caller.)

### 00c1c280 (nipsysemitterctlr.cpp, modifier ctor forwarding the name) — PASS
Canon (decomp @fnv 0x00c1c280): the constructor's only element is
forwarding pcName to the base-class constructor, which stores it;
empty body. Port `RuntimeModifier::new(name)`: name stored into the
modifier's name field, every other field at its Default (the struct
derives Default with name: String default). Element-for-element.

### 00c1c300 (nipsysemitterctlr.cpp, emitter-controller destructor body) — PASS
Canon (decomp @fnv 0x00c1c300; ledger trace agrees): free the
pointer at +0x50 (birth-rate key array); decref the interpolator at
+0x40 if present; base destructor call last. Port
`EmitterController::destroy`: birth_rate_keys replaced with
`FloatArray::new()` (empty, zero capacity — the port's free of the
array storage), visibility_interpolator set to None when present
(the port's NiPointer-release representation, as in flipped rows),
then base_destroy_calls += 1 last. Same three elements, same order.

## Flipped-row safety check (impl lane's additive claim — VERIFIED)

The diff's touch points were checked against every flipped PARTICLE
row's code paths:
- fo3_nif `NiParticleSystem::read`: the refactor only splits the
  existing sequence — NiGeometry::read, world-space bool, u32 count,
  modifier refs, in the same order with the same byte consumption.
  `load_binary` is private with `read` as its only caller. No
  flipped row's behaviour changes.
- `BoolInterpolator::new` gains two defaulted fields (key_data:
  None, key_data_changed: false); all pre-existing fields and
  methods are untouched, and the only constructions in the tree go
  through `new` (particle_system.rs:1546, 2296), so flipped
  BoolInterpolator rows observe identical state.
- `EmitterController` gains one defaulted counter field
  (base_destroy_calls: 0, set in the explicit Default impl); no
  existing field, method or default value changes.
- Everything else is purely additive — new methods/types
  (insert_after_anchor, RefObject, bool_data_class_names,
  setup_key_data/set_keys, set_active_time_range ×2, destroy,
  RuntimeModifier::new) with NO callers anywhere else in the tree
  (grep over the extract: the only matches outside the defining
  files are none). No flipped row's behaviour changed. The claim
  stands.

## Naming grep

ZERO. Grep of all added lines in the 4c3e105 diff for
FUN_ / DAT_ / Cls_ / GlobalObjectO2 (and param_ / unk_): 0 hits.

## Bottom line

PASS (flip scope for the coordinator's PC batch at 4c3e105 + VM
check): **00abb1b0, 00abb2b0, 00c1c280, 00c1c300** — exactly these 4.
Held: 00abb9d0 MISMATCH (blend SetActiveTimeRange callee needs its
canon single-interpolator/no-store shape, in the blend file's own
lane); 008cd640 / 008d0810 / 00abbcc0 UNPROVEN (name-list model of a
pointer accessor per standing precedent; unrepresented vtable-word
assignment; runtime-initialized type-byte table not readable from
the exe — a runtime dump of the table at 0x1091fbe after static
init, or its initializing function, would settle 00abbcc0).

Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle-impl/
(diff.txt).

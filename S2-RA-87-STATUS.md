# S2-RA-87 STATUS — COMPLETE

Lane RA-87: independent re-verification (judge ≠ implementer VV-79) of 2 rows of
canon file src/f3staging/f3blk_00540000_o2.cpp. All evidence first-hand: ledger, canon
bodies, units.json and implementations read directly by this lane; tests re-run by
this lane. Scratch was NOT modified (mutations ran on a disposable copy, since deleted).
PC: not touched. Logs: ~/workspace/openfallout3/ra-87/. Target dirs deleted after runs.

## Verdict summary: PASS 2 / MISMATCH 0 / HOLD 0 (behaviour)
(One non-behavioural hold carried: the proper class name of 00545f50 — see row 2.)

## Row 1: 005438a0 — PASS
Canon (f3blk_00540000_o2.cpp lines 20074-20080), owner {int unk00 @0; float value @4}:
- E1 cast = FUN_00c0050a(other, 0, &DAT_00f5a8b8, &DAT_00f5a944, 0) [__RTDynamicCast]
  -> impl one_value_differs: cast = cast_to_one_value(other) seam; the seam receives
  exactly `other` (test asserts pointer identity); the constant args (0, descriptors, 0)
  are folded into the seam, the crate's established style for cast rows; descriptors
  independently resolved below.
- E2 if (!cast) return true -> impl: cast.is_null() -> true. Order: cast is the first
  and only preceding computation. Match.
- E3 if (value != cast->value) return true -> impl: data.value != cast.value, f32 !=.
  Match, including NaN semantics (NaN != NaN -> true; test covers it).
- E4 return false -> impl false. Match.
- Canon reads nothing else (unk00/table word is never read); impl likewise never reads
  `table`. No extra or missing elements.
Descriptor identification (VV-79's claim re-derived independently):
- 0x00f5a8b8: DIRECTLY attested in units.json unit 179 as ??_R0?AVBGSEntryPointFunctionData@@@8
  -> source type BGSEntryPointFunctionData. CONFIRMED.
- 0x00f5a944: no RTTI name in units.json (placeholder DAT only), so inference is required.
  Own check: MSVC TypeDescriptor = 8-byte header + decorated name + NUL, 4-aligned; the
  descriptor chain is gapless — 0xf5a8b8 base (name 25 chars, desc 40 B) -> 0xf5a8e0
  TwoValue (33, 48 B) -> 0xf5a910 LeveledList (36, 52 B) -> 0xf5a944, whose slot is
  exactly 48 B up to the next attested symbol 0xf5a974 => a 33-char class name.
  Family census: TwoValue (33) is already placed at 0xf5a8e0; ActivateChoice (38) cannot
  fit; OneValue (33) fits exactly, is attested as a real class in f3_decomp layout
  headers, and matches the owner layout (single f32 @4; sibling TwoValue body 005439a0
  compares two floats, this body compares one). IDENTIFICATION UPHELD.

## Row 2: 00545f50 — PASS (behaviour); class proper name remains HOLD (non-behavioural)
Canon (lines 51320-51339), SIG void* (unsigned int flags):
- E1 this->~Target() first -> impl held_scalar_deleting_destroy_22: body_destructor(object)
  first. Match (order proven by counter weights +1 body before +2 free).
- E2 if (flags & 1) MemoryHeap(g_heap).Free(this) — unsized, single pointer argument ->
  impl: if flags & 1 != 0 { manager_delete(object) } with ManagerDeleteFn (unsized),
  NOT a sized-delete form. Match; bit-0 only (flags=2 -> no free; flags=3 -> free).
- E3 return this -> impl returns object in every case. Match.
- Class-name premise verified first-hand: this VA occurs in no other f3_decomp source
  (grep over src/), units.json carries no class symbol for it, and the staging text names
  only the placeholder "Target". The behaviour trace contains no class-name-dependent
  element: the only class-bound operations are the body destructor and the heap Free,
  both carried as seams. The PASS therefore does not depend on the unresolved name;
  the name itself stays HOLD exactly as VV-79 recorded (settleable only from the binary).

## Tests (own runs, logs read directly)
- Targeted: cargo test --lib -- one_value_differs_cast_and_value
  held_scalar_deleting_destroy_22_order_and_flag -> 2 passed, 0 failed
  (ra-87/cargo-test-targeted.log).
- Full lib suite: 227 passed, 0 failed (ra-87/cargo-test-full.log) — agrees with
  VV-79's count, independently obtained.
- Discrimination (on a disposable copy in ra-87/, deleted after): mutating
  one_value_differs (!= -> ==) fails its test at the equal-value case; mutating _22
  (flags & 1 -> flags != 0) fails its test at the flags=2 case. Both tests have
  discriminating power (ra-87/cargo-test-mutant.log: 0 passed, 2 failed, exit 101).
- Run conditions: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  CARGO_TARGET_DIR under ra-87/ (deleted afterwards).

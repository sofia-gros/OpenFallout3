# S2-REHOME-GA-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-GA-ANALYSIS (READ-ONLY analysis; no code changes, no ledger edits, no builds)
Completed: 2026-12-05 JST
Sources read in full: S2-INT-13-STATUS.md; S2-GEN-S001-GA-IMPL-STATUS.md;
S2-RA-GEN-S001-GA-STATUS.md; S2-BATCH-GEN-S001-GA-STATUS.md;
S2-W2-BSEXTRADATA-STATUS.md; S2-V-BSEXTRADATA-STATUS.md;
S2-RA-BSEXTRADATA-R-STATUS.md; both extra_data.rs versions as preserved in
~/workspace/openfallout3/step2-scratch-int-13/ (extra_ours.rs = int6, 3,748 lines;
extra_theirs.rs = w27 @333da37, 562 lines); f3_decomp/include/BaseExtraList.h;
ledger-S001.tsv rows/traces. Scratch: step2-scratch-rehome-ga/ (this lane's
type-coverage computation was run over the two preserved files).

## RECOMMENDATION: (A) RE-HOME — with the bounded change set in §5 and a fresh RA of the re-homed shape.
One-line justification: int6's lookup already implements the RA-proven contract element-for-element (gate → presence → first-match, its cache provably dead), and Vec order equals canon chain order under int6's own canon-traced add; the only missing piece is a raw-dword payload projection plus variants for 10 types — bounded new work, whereas coexist forks the canon list in two and replace destroys the typed system 296 fns stand on.

---

## Q1 — int6's model, element by element

Canon layout (RA-GEN-S001-GA, callee 0x0040a4c0 disassembly + f3_decomp
`BaseExtraList.h:11-21`): list object 0x20 bytes — vtable +0x0, head +0x4,
`iFlags[21]` +0x8 (+3 pad); entry — vtable +0x0, type byte +0x4, next +0x8,
payload from +0xC.

| Canon element | int6 (extra_ours.rs) | w27/GA (extra_theirs.rs) |
|---|---|---|
| head +0x4 / chain via next +0x8 | `entries: Vec<ExtraData>` (extra_ours.rs:163-164); order = head-first, doc "All entries in list order (head first)" (:186-189) | `head: Option<Box<BsExtraData>>` (:77-82); `BsExtraData{data_type:+0x4, next:+0x8, payload_dwords:+0xC}` (:46-56) — layout-literal |
| entry type +0x4 | no stored byte; `ExtraData::type_id()` match over enum variants (:1664+) | stored `data_type: u8` |
| entry payload +0xC | per-variant typed Rust structs (enum :1560+); no raw dword view exists anywhere in the file | `payload_dwords: Vec<u32>` + `payload_dword(off)` (:66-72) |
| flags +0x8, 21 bytes | `presence: [u8; 0x12]` = 18 bytes (:164), doc comment (:158-159) calls 18 bytes "the canon presence bitset" — that phrasing is wrong vs `iFlags[21]`; see Q4 for why it is nonetheless unobservable in audited canon | `present_flags: [u8; 21]` (:82) — layout-exact |
| lookup cache | `cache: [Option<usize>; 0x8D]` (:165) — per-list, index-valued | not modelled (TLS global in canon) |

**Lookup contract comparison.** Canon callee (RA §Audit 3): gate 1
`type>>3 >= 0x12 → 0`; gate 2 presence bit; TLS cache (epoch/list flushed);
lock; head walk, first match wins.
- w27 `get_extra_data` (extra_theirs.rs:124-140): gate 1, gate 2, walk — identical order.
- int6 `get_by_type` (extra_ours.rs:251-263): `has_type` (:210-216) fuses
  gate 1 (`index >= 0x12 → false`) and gate 2 (bit test) in the same order;
  then cache probe (:255-261); then `entries.iter().find(...)` = first match
  in Vec order (:262). **Same observable contract, same check order.**
- int6's `get_by_type_mut` (:265-271) and `find_previous_index` (:276-287)
  apply the same `has_type` gate — consistent.

**The int6 cache is dead, hence trivially equivalent — by a stronger argument
than the GA RA needed.** `get_by_type` takes `&self`; the only writes to
`cache` in the whole file are `invalidate_cache()` setting all-None
(:193-195, called by every mutator: :221, 231, 242, 296, 304, 318) and the
Default construction (:173). Nothing ever stores `Some(idx)` — grep over the
file shows no other `cache` write. So the probe at :255 always misses and the
scan always decides: observable result ≡ walk result for every state, with no
epoch argument needed. Canon's cache (RA §Audit 3 points 4-5) is equivalent
only via the epoch/list-flush proof; int6's is equivalent vacuously.
Divergences to record (non-observable for lookup, but real):
- The doc comment at :249-250 claims the scan "fills the cache" — false; the
  cache is write-only-None dead storage (141 × Option<usize> per list).
- Canon's cache is a per-thread global keyed by list pointer; int6's is
  per-list. If any future row audits the cache bodies themselves
  (0x40a150/0x40a1a0/0x40a1f0 — currently classified modernization-layer /
  unimplemented in both models), int6's shape cannot express them; that is
  outside the 54 rows and outside the W2 line's claims.

**Add / order / duplicates.** Canon add 0x0040a320 (ledger-S001 line 264
trace; W2 status): prepend types {0x0C,0x0D,0x0E,0x15,0x2B}, append all
others, set presence bit guarded `index < 0x12`; no duplicate check.
int6 `add` (extra_ours.rs:230-238) reproduces exactly this (insert(0) for the
same 5 types, push otherwise, `mark_type` with the same <0x12 guard :197-207).
Therefore Vec order ≡ canon chain order for every state built through the
canon add path, and first-match semantics coincide, duplicates included
(neither canon nor int6 dedups on add; int6 `remove_by_type` :240-247 even
reproduces canon's clear-the-bit-even-if-a-duplicate-remains quirk).
w27's `add_entry` (extra_theirs.rs:106-114) always prepends — NOT canon add;
the GA RA accepted it only as a construction helper, explicitly not one of
the 54 rows. Re-homing therefore *improves* on w27 here: tests that plant
entries through int6's `add` exercise canon's real insertion order.

## Q2 — Which rows stand on int6's model?

**None.** The W2-BSEXTRADATA line was never batch-flipped:
- S2-V-BSEXTRADATA-STATUS.md verdict: "**NOT flipped**" — re-audit found 6
  element mismatches and the scoped build failed (E0433 form_runtime
  dependency + E0277 on the cache field itself, extra_data.rs:165).
- S2-RA-BSEXTRADATA-R-STATUS.md: PASS, but explicitly *scoped to the
  FIX2-changed elements only* (save-size 0x2A arm, Lock/Script comparator
  arms, remove_all_copyable bits, XHLT, XESP, E0277 Default) — not a
  whole-file or whole-system audit.
- Ledger-S001 today still records the core list bodies the type stands on
  as 関数がない未実装: clear 0x0040a250 (line 262), add 0x0040a320 (line 264),
  get-by-type 0x0040a4c0 (line 266). Ledger-S001 合格 total is 56 = 2
  (GEN-ACC-1) + 54 (GA) — no W2 row is among them (recount from the TSV).
- The class payloads were only spot-checked (V: classes 6/6 spot-check,
  comparators 4/4 spot-check, setters 5/5 spot-check) — explicitly
  spot-checks, not a census.

So int6's `ExtraDataList` arrived as *infrastructure* for the W2 system
(17 core bodies + 78+21 classes + TESFile load arms, per
S2-W2-BSEXTRADATA-STATUS.md / -2-STATUS.md), was integrated by INT-1
(S2-INT-1-STATUS.md:43, w15 3bd286e merged clean; w17's rival file renamed
to extra_data_net.rs), and carries **no flipped ledger row and no
whole-definition element audit**. Its get-by-type body was, however,
element-matched against the traces in the V lane's PASS parts ("get-by-type
(presence gate + cache + scan)" — S2-V-BSEXTRADATA-STATUS.md), which is
trace-level evidence for the lookup contract, short of the GA RA's
binary-level proof.

## Q3 — Re-home feasibility for the 54 accessors

The accessor computation is: `get_by_type(T)` → if Some, raw dword at
disp ∈ {0xC, 0x10, 0x14}; else 0 (RA §Audit 1: 8-instruction bodies,
disp census 0xC ×50, 0x10 ×3, 0x14 ×1). The lookup half ports verbatim
(Q1). The payload half is where work and risk sit, because int6 entries
are typed enum variants, not raw dword arrays. My computation over both
preserved files (GA (type,disp) pairs × int6 `type_id()` arms):

- **44 of 54 rows**: the type has an int6 variant. A projection
  `ExtraData::payload_dword_at(byte_offset) -> u32` must be written per
  variant from that class's canon payload layout. For most it is the
  first field (u32/i32/FormRef — bit-identical; i32 needs `as u32`
  reinterpretation, which matches canon's raw dword load). Non-trivial
  cases needing layout confirmation in the re-home RA:
  - type 25 / 0x19 ExtraPackage, disps 0xC/0x10/0x14 (rows 363/364/365):
    struct order is `package_data: u32, package_data_serialized_len: u16,
    field_10: i32, field_14: i32` — the dword at 0x10 is not a clean field
    under that order (it straddles the u16 + padding, or field_10 if the
    u16 lives elsewhere). Expressible once the canon layout is pinned,
    but NOT a field read as the struct stands.
  - type 65 / 0x41 ExtraLastFinishedSequence, disp 0xC (row 468): payload
    is `sequence: String` — no u32 field exists; the canon dword at +0xC
    (first payload word of the canon object) has no counterpart in this
    Rust representation. Expressible only by changing the class's storage
    (e.g. keeping the raw first word) or by a layout audit showing what
    canon's +0xC word is and where int6 keeps it.
  - type 42 / 0x2A ExtraLock, disp 0xC (row 276): `data: LockData{key,
    field_04, field_08, field_0c, field_10}` — disp 0xC = `key` only if
    Rust field order = canon payload order; the V lane's XLOC spot-check
    (Swap swaps "the m_iKey word at +4") makes the first payload word's
    identity worth one explicit check in the RA.
  - Clean multi-dword cases: type 13 / 0x0D ExtraScript disp 0x10 =
    `script_data` (row 295); type 46 / 0x2E ExtraPair2E disp 0x10 =
    `second` (row 440).
- **10 of 54 rows — the type has NO int6 variant at all** (all disp 0xC):
  types 0x05 (row 444), 0x0B (442), 0x10 (273), 0x29 (274), 0x40 (275),
  0x35 (373), 0x49 (343), 0x61 (588), 0x6C (403), 0x78 (582). On int6's
  model as it stands these accessors would be *vacuously* 0 — an entry of
  the type cannot even be constructed — which is NOT the canon behaviour
  (canon lists can hold these types; the accessor then returns the
  payload dword). These 10 are the only rows that cannot be expressed
  on the unmodified int6 model. Each needs one new enum variant; since
  the row only reads dword@0xC, a single-dword payload variant is
  observably sufficient *for these rows* (their full class payloads are
  separate, still-unimplemented rows elsewhere — the variant must be
  documented as partial, exactly as w27's add_entry was documented as
  construction-only).

No accessor is inexpressible in principle: gate order, presence semantics
and first-match are already int6's; payload extraction is a finite
per-variant projection. But re-homing is **not** a textual port — it is
the bounded implementation in §5 plus a fresh RA, because the projection
and the 10 variants are new code whose layouts the GA RA never audited
(it audited a generic-dword model where projection was free).

One behavioural note: w27's `payload_dword` panics on short payloads
(RA non-blocking observation); int6's typed projection cannot panic —
it returns a real field. On canon-reachable states the results coincide;
the panic case is a w27 construction artifact, so re-homing removes a
modeling artifact rather than adding a divergence.

## Q4 — Presence width: 18 vs 21 bytes

Canon object layout is 21 bytes (`iFlags[21]`, BaseExtraList.h:11), so
int6's `[u8; 0x12]` is layout-divergent as a *structure*. The question is
whether bytes 18–20 (types 144–167) are observable anywhere:
- Lookup: no — gate 1 rejects type ≥ 144 before the flag read (RA §Audit 3).
- Add: no — canon add guards the flag write with `index < 0x12`
  (ledger line 264 trace), and int6's `mark_type` copies that guard.
- Clear: no — canon clear zeroes exactly 0x12 bytes
  (`memset(&unk08, 0, 0x12)`, ledger line 262 trace). Canon itself treats
  the array as 18 bytes here; bytes 18–20 are never written by any
  audited body, hence are always 0 in canon-reachable states (and the
  w27 model's setting them in `add_entry` was flagged by the GA RA as
  unobservable for the same reason).
- Count / iteration / compare / save-size: all walk the entry chain, not
  the flags (W2 status core-body list; int6 implementations iterate
  `entries`).
- Save/load: the save body 0x00414660 in f3_decomp iterates the entry
  chain and writes per-entry data; flags are derived state, rebuilt by
  add on load — no flags-array serialization appears in the decomp body
  or the S001 traces. Caveat: the five save/load bodies are unimplemented
  in BOTH models and were never element-audited for this question; if a
  future save/load RA finds a raw 0x15-byte flags copy, int6's array
  becomes a divergence for *those* rows. For the 54 GA rows and every
  currently-audited reader, bytes 18–20 are unobservable.
**Rows touched: none of the 54** (all GA types ≤ 137 < 144). The width
difference is a latent layout debt on int6's model, to be recorded
against the future save/load rows — not a blocker for re-homing, and not
a reason to prefer w27's model (whose 21 bytes are layout-exact but
whose extra 3 bytes are equally inert for these rows).

## Q5 — Recommendation (A) RE-HOME, bounded change set

Why not the others:
- (B) COEXIST: two types would both claim to be canon's one list. Every
  future row (add/remove/save/load, TESFile load arms already in int6's
  file) must pick a model, and state cannot cross between them (a list
  built by int6's TESFile loader could not be read by GA accessors).
  Collisions if attempted anyway: type name `ExtraDataList` + `new()`
  (INT-13), the `extra_data` module name in lib.rs, and semantic
  collision on `get_by_type` vs `get_extra_data` naming one canon body.
  It defers the collision to every consumer instead of resolving it.
- (C) REPLACE: int6's model is NOT the divergent one on the lookup
  contract (Q1) — it matches canon where the 54 rows look. Replacing it
  with the generic-dword model would orphan the typed system the W2
  line built (per-type classes, comparators, save-size walk, TESFile
  43 chunk arms) and force re-verification of that entire surface
  against a model that cannot express typed payloads at all. The one
  place int6 *is* layout-divergent (flags width, Q4) is unobservable
  and fixable by widening one array if a future RA ever needs it.
- (D) BLOCKED: not warranted — every question above was answerable from
  preserved files, traces and the two RAs; the open items (Package /
  Lock / LastFinishedSequence payload layouts) are ordinary RA work
  inside the re-home, not missing evidence about feasibility.

### Bounded change set for the re-home lane (implementation, not this lane)
1. In int6 `extra_data.rs`: add `ExtraData::payload_dword_at(byte_offset)
   -> Option<u32>` (or u32 with the accessor supplying 0) — one match arm
   per variant that a GA row needs (41 variants cover the 44 present-type
   rows), each arm citing the class's canon payload layout.
2. Add 10 single-dword variants for types 0x05, 0x0B, 0x10, 0x29, 0x35,
   0x40, 0x49, 0x61, 0x6C, 0x78, documented as partial (dword@0xC only),
   with `type_id()` arms; check `is_not_equal` / save-size `_` arms
   still compile and default sensibly for them.
3. Add the 54 accessor methods on int6's `ExtraDataList` with w27's
   names (`field_for_type_<T>_at_dword_<n>`), implemented as
   `get_by_type(T).map_or(0, |e| e.payload_dword_at(disp))`; keep int6's
   existing `get_by_type` untouched (do NOT rename to `get_extra_data` —
   no canon reason, and 296 fns of callers use the current name).
4. Port w27's 6 tests, re-planting entries via int6's `add` (canon
   insertion order) and typed constructors instead of `BsExtraData`;
   the presence-gate test needs a way to link an entry without its flag
   — int6 has no such constructor path, so the test must clear the bit
   via `remove_by_type`-style state or a #[cfg(test)] helper; the
   type-144 test cannot be planted at all on int6's model (no variant,
   no flag storage) — replace it with a direct `has_type(144) == false`
   assertion plus the gate-1 analogue on a present type.
5. Do NOT widen `presence` to 21 in this lane (unobservable, Q4); record
   the debt in the file's doc comment instead, correcting the "canon
   presence bitset (18 bytes)" phrasing at extra_ours.rs:158-159, and
   fix the false "fills the cache" comment at :249-250 while there.

### Fresh RA scope (required for the 54 flips to stay honest on the new shape)
- Re-derive the 54 (type, disp) pairs from the exe (the GA RA's
  sweep-results.json in step2-scratch-ra-gen-s001-ga/ is reusable as the
  expected table, but the RA must re-check, not inherit).
- Element-audit the new `payload_dword_at` arms for the 41 used variants
  against canon payload layouts — with mandatory binary/decomp layout
  proof for the three flagged cases (Package 0x10/0x14, Lock 0xC word
  identity, LastFinishedSequence +0xC word) and ctor-trace proof for
  the 10 new variants' type bytes.
- Re-run the seam argument on int6's `get_by_type` (gate order, dead
  cache, Vec-order = chain order under `add`) — expected short, since
  Q1 above already establishes it from the preserved sources.
- Scoped PC build/test of fo3_gamebryo_core, then a batch lane flips
  the same 54 ledger-S001 lines (273…588 per S2-BATCH-GEN-S001-GA-STATUS.md)
  against the re-homed commit; the current flips rest on w27's 333da37
  and must be re-pointed, not carried over silently.

## Verdict summary
- Q1: int6 lookup ≡ canon contract; cache dead-equivalent; add/order/duplicates canon-exact; payload representation is the real difference.
- Q2: zero rows stand on int6's model; it is unflipped infrastructure, spot-checked only.
- Q3: 44/54 rows port with a new per-variant projection (3 flagged layout cases); 10/54 need new variants; none inexpressible in principle.
- Q4: 21-byte extent unobservable in every audited canon reader; touches none of the 54 rows; latent debt for future save/load rows only.
- Q5: **(A) RE-HOME** per the change set and RA scope above.

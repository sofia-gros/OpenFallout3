# S2-L312-DISPOSITION — Status / Deliverable

Lane: S2-L312-DISPOSITION (read-only disposition, VM-side analysis; NO code or ledger changes)
Subject: Ledger-S001 line 312, VA 0x0040b160, type-37 (0x25) float setter with create-on-absent branch
Current standing: 合格 on the w27-lineage BESPOKE-5-FIX evidence (fix commit b1db4de + RA-FIX PASS + batch snapshot 274/0; ledger-S001 486 → 488). L312 was explicitly NOT re-pointed by the BESPOKE-5 re-home programme (S2-REHOME-BESPOKE-5-ANALYSIS-STATUS.md §7 flip statement).

## DISPOSITION: RE-POINT-READY (YES — with a +1 adapted-test slice; zero body code needed)

int6 @ e4ba0ba ALREADY implements the L312 body element-for-element as
`ExtraDataList::set_health_percentage` (extra_data.rs:4449). No fix on either lineage is
required for the body. The re-point follows the standard chain (scoped RA confirmation →
CK → re-point batch with the fo3_gamebryo_core tripwire at int6 HEAD), plus ONE small
impl slice that adds the adapted both-branches test, because no existing int6 test
exercises this setter (see §4).

## §1 Evidence base (all verified this lane, read-only)

- int6 HEAD verified on PC: `e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b`, branch
  port/int-20261205, tree clean (porcelain 0).
- int6 extra_data.rs @ HEAD: git blob `e3b1008551694604a74c2f63d53e2fd75bd1e881`
  (PC `git rev-parse` + locally computed SHA-1 over byte-exact `git show` fetch BOTH
  match). This blob is exactly the INT-27 merge-2 combined blob — the file has not
  changed since INT-27; INT-28/INT-28B did not touch it.
- w27 fix commit verified on PC: `b1db4de01d0f32bd1f0661691d4450fcc64604e0`
  "Fix BESPOKE-5 RA failures: type-37 set-or-create and effect-chain gate order" on
  port/s2-w27, parent f63768e3739ee691222f06687017e0d4b77add51; w27 HEAD is now
  55852b7 with b1db4de in ancestry (55852b7 → 9cc1541 → b1db4de → f63768e).
  extra_data.rs blob @ b1db4de = `7b1fb33fcd499e1f33e22b50ac920eb8ffdc64c9`, locally
  reproduced from the fetched bytes — matches S2-RA-GEN-S001-BESPOKE-5-FIX-STATUS.md.
- Ledger read (read-only awk): ledger-S001 line 312 = 0x0040b160, field 5 = 合格;
  line 88 = 0x00403360, field 5 = 合格.
- Canon trace of record: S2-RA-GEN-S001-BESPOKE-5-FIX-STATUS.md (RA-FIX, binary
  re-verified instruction by instruction; PASS). Scratch (byte-exact fetches):
  ~/workspace/openfallout3/step2-scratch-l312-disposition/{int6.bin, w27.bin,
  e941952.bin, 3bd286e.bin} + .norm copies.

## §2 The int6 carrier (identified by content, not name)

`ExtraDataList::set_health_percentage(&mut self, value: f32)` — extra_data.rs:4448-4456 @ e4ba0ba:

```rust
/// Health-percentage setter: writes the entry, creating it if absent.
pub fn set_health_percentage(&mut self, value: f32) {
    if let Some(h) = self.get_extra_health_percentage_mut() {
        h.health = value;
        return;
    }
    self.add(ExtraData::ExtraHealthPercentage(ExtraHealthPercentage { health: value }));
}
```

Supporting seams, all in the same file @ e4ba0ba:
- `ExtraHealthPercentage` struct @749: single field `pub health: f32`; doc: "Per-type
  extra data class for type byte 0x25. float setter creates the entry when absent".
- `type_id` arm @2056: `ExtraHealthPercentage(_) => 0x25`.
- `payload_float_at` arm @2280: `ExtraHealthPercentage(v) if byte_offset == 0xC => Some(v.health)`
  — `health` IS the +0xC payload dword 0.
- Typed accessors @3705/3708: `get_extra_health_percentage_mut` =
  `match self.get_by_type_mut(0x25) { Some(ExtraData::ExtraHealthPercentage(v)) => Some(v), _ => None }`.
- `get_by_type_mut` @276: presence-bit gate first (`has_type`), then first-match
  position scan — the canon 0x40a4c0 lookup shape (presence-gated; the never-populated
  cache exists only in the immutable `get_by_type`, and the _mut form consults no cache;
  no observable difference — RA re-judges, §5 note (i)).
- `add` @239: prepend set {0x0C, 0x0D, 0x0E, 0x15, 0x2B} at head, ALL other types
  appended at tail, then `mark_type(type_id, true)` sets the presence bit. The prepend
  set is EXACTLY the canon add-0x40a320 selector-0 set RA-FIX re-verified from the exe
  bytes (selector 0 at indices {0,1,2,9,31} → types {0x0C,0x0D,0x0E,0x15,0x2B}); type
  0x25 is not in it → tail append + presence bit, exactly canon's append path 0x40a3a4.
- Ctor equivalent @3301: `ExtraData::new_for_type_37(value) = ExtraHealthPercentage::new(value)`
  exists too; the setter constructs the struct literal directly — same stores.

### Provenance (which INT round brought the body in)
- Authored in `e941952cac887ea309d9687050224d7626e55869` (S2-W2-BSEXTRADATA lane, w15)
  "BSExtraData system (canon f3blk_00400000_o2.cpp, S001): ExtraDataList runtime + 76
  per-type classes + accessor family + save-size walk" — `git log -S "pub fn set_health_percentage"`
  on int6 returns this commit only.
- Carried unchanged through the w15 fix chain to tip `3bd286ee77fbc5de8ff08e4ddd846ef673bd9350`
  (BSEXTRADATA-FIX2).
- Merged into int6 by **INT-1**: merge commit `e005e9461b4709d528e43033502d139907fc1384`
  (S2-INT-1-STATUS.md line 43: "w15 3bd286ee… -> merge commit e005e946… (clean;
  extra_data.rs is w15's)").
- Body byte-identical at e941952, at 3bd286e, and at HEAD e4ba0ba (extracted and
  compared this lane — all three texts identical, §1 scratch).

## §3 Element-for-element comparison vs the RA-FIX proven trace

Canon (RA-FIX, binary): lookup 0x40a4c0(0x25) → present: `fstp [entry+0xC]` only.
Absent (allocator-success): alloc 0x10 → ctor 0x41d330 (vtable [not computation],
byte +4 = 0x25, +8 = 0 [next], +0xC = float arg) → add 0x40a320 (type 0x25 → append
path, presence bit set). Allocator-failure → null into add → UB-class, excluded by the
owner's 2026-12-05 ruling; not judged on either tree.

| # | Element | w27 fixed body @ b1db4de (RA-FIX PASS) | int6 `set_health_percentage` @ e4ba0ba | Verdict |
|---|---|---|---|---|
| 1 | Lookup seam + gate order | `get_extra_data_mut(37)`: presence-flag gate, then scan | `get_extra_health_percentage_mut()` → `get_by_type_mut(0x25)`: presence-bit gate, then first-match scan | MATCH (form differs: typed accessor; gate order + first-match identical) |
| 2 | Present path | `*entry.payload_dword_mut(0xC) = value.to_bits()` — dword 0 only, no other write, no create | `h.health = value` — `health` is the variant's ONLY field and is the +0xC payload (arm @2280); no other field exists to touch; no create | MATCH |
| 3 | Absent: construction | `BsExtraData::new_for_type_37(value)` = `Self::new(37, vec![value.to_bits()])` (type byte 37, float bits at payload dword 0) | `ExtraHealthPercentage { health: value }` (variant type byte 0x25 via type_id arm @2056, float at +0xC) | MATCH (canon ctor stores: 0x25 / float arg; vtable + next-link are not computation in either model) |
| 4 | Absent: insertion | `add_entry_at_tail(...)` — tail append + presence flag set | `self.add(...)` — canon selector dispatch reproduced in full; 0x25 ∉ prepend set → `entries.push` (tail) + `mark_type(0x25, true)` | MATCH — int6's `add` is the canon 0x40a320 body itself, resolving to append for this type |
| 5 | Allocator-failure path | Not modelled (UB-class, owner ruling) | Not modelled (infallible Vec push in the model) | MATCH (out of universe on both) |
| 6 | Return / other effects | `()`; no other state touched | `()`; `add` also invalidates the never-populated lookup cache (unobservable, same convention as w27's model notes) | MATCH |

No divergent element found in the body. Two representational notes for the RA (NOT divergences):
(i) Lookup-seam form (the BESPOKE-5 analysis §6.1 disclosure-(a) analogue): the RA must
re-judge L312 against int6's `get_by_type_mut` body, not inherit RA-FIX's judgement of
w27's `get_extra_data_mut`. Both are presence-gated first-match scans; int6's _mut form
does not consult the (never-populated) cache. No observable difference expected.
(ii) The w27 test's payload-preservation sub-case (pre-seeded payload dword 1 = 0x77
survives the present-path store) is UNREPRESENTABLE on int6: the typed
`ExtraHealthPercentage` holds exactly one dword, and canon's type-37 entry payload is
exactly one dword (+0xC of a 0x10-byte entry), so no defined canon state is lost. Same
class as L843's unrepresentable null-array state in the BESPOKE-5 re-home (analysis §6.7).

## §4 The one gap: no int6 test pins this setter

Grep of int6 extra_data.rs @ e4ba0ba: `set_health_percentage` occurs only at its
definition @4449 and at one production caller @5316 (the TESFile XHLT load arm, which
feeds it an int converted to float — a different row's body). NO test calls it. Every
other re-homed row carries its adapted test on the int6 lineage, and the re-point batch
tripwire keys on the test count + the row's test name. A zero-code re-point (tripwire
315/0) would leave the row standing on int6 with no test exercising its body — below
the programme standard. Hence the +1-test slice in §5 (test-only; the body is untouched).

Adapted test specification (mirrors the w27 test `set_float_for_type_37_stores_or_creates_when_absent`,
re-expressed on int6 seams; name suggestion: `set_health_percentage_stores_or_creates_when_absent`):
- Absent: empty list → `set_health_percentage(2.5)` → entry created:
  `get_extra_health_percentage()` = Some(health 2.5), `has_type(0x25)` true,
  `float_for_type_37_at_dword_0()` = 2.5.
- Tail position: pre-add a different-type entry, then create-on-absent → the type-37
  entry is LAST (discriminates a prepend-carry error; canon selector for 0x25 = append).
- Present: second call `set_health_percentage(-0.25)` → still exactly one type-37
  entry, health = -0.25 (store only, no recreate — entry count unchanged).
- The 0x77 payload-preservation sub-case is dropped as unrepresentable (note (ii)).

## §5 Exact re-point basis + next-step specification (NOT run by this lane)

Basis statement (for the re-point batch to record, on completion of the chain):
"Ledger-S001 line 312 (0x0040b160) now stands on the int6 lineage: body
`ExtraDataList::set_health_percentage` in extra_data.rs, authored e941952cac887ea309d9687050224d7626e55869
(w15 BSEXTRADATA), merged into int6 by INT-1 (merge e005e9461b4709d528e43033502d139907fc1384,
source w15 tip 3bd286ee77fbc5de8ff08e4ddd846ef673bd9350), body byte-identical at int6 HEAD
e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b (extra_data.rs blob e3b1008551694604a74c2f63d53e2fd75bd1e881),
plus the adapted-test slice commit <TEST-SLICE>, with evidence chain
S2-L312-DISPOSITION-STATUS.md + <RA status> (scoped re-audit vs int6 code) + <CK status> +
<batch status> (PC snapshot build/test PASS at the tripwire), superseding commit
b1db4de01d0f32bd1f0661691d4450fcc64604e0 (BESPOKE-5-FIX) on port/s2-w27 as the evidence
basis for this row. Ledger-S001 合格 total unchanged (basis re-point only)."

Chain, in order:
1. **Scoped RA confirmation lane** (VM-side, read-only): re-audit int6's
   `set_health_percentage` + seams (`get_extra_health_percentage_mut`, `get_by_type_mut`,
   `add`, `ExtraHealthPercentage` type_id/payload arms) against canon 0x0040b160 /
   0x41d330 / 0x40a320 / 0x40a4c0 from the exe, re-judging notes (i) and (ii) of §3
   explicitly; allocator-failure path UB-class excluded per owner ruling.
2. **Test slice** (PC impl lane): fresh LOCAL clone of A:\Project\openfo3-int6 @
   e4ba0ba (never a network clone; git identity set immediately), new branch
   port/s2-wNN (coordinator assigns); add ONLY the §4 adapted test to extra_data.rs
   (no body changes — any body diff = STOP). Expected: baseline 315/0 → 316/0.
3. **CK lane** on the test-slice commit (blob/scope check: test-only diff).
4. **Re-point batch** (PC snapshot): git-archive snapshot of the test-slice commit;
   TRIPWIRE = `cargo test -p fo3_gamebryo_core` **316 passed / 0 failed** exactly, with
   the new test name present and ok (baseline at int6 HEAD e4ba0ba is 315/0 per
   INT-28's final smoke @ c8c0b6d — INT-28B and the render-test-fix touched fo3_render
   only; the batch lane re-verifies HEAD and the 315 baseline before proceeding; any
   other total = the re-point does not proceed). Record-only basis move; NO ledger
   edits (L312 already 合格; S001 total unchanged).

## §6 Record-chain completeness (brief Q4) + one discrepancy flagged

- w27 BESPOKE-5-FIX chain for L312: GEN fix (S2-GEN-S001-BESPOKE-5-FIX-STATUS.md) →
  commit **b1db4de01d0f32bd1f0661691d4450fcc64604e0** on port/s2-w27 (parent f63768e;
  live-verified this lane, §1) → RA-FIX PASS 2/2 (S2-RA-GEN-S001-BESPOKE-5-FIX-STATUS.md)
  → CK-FIX PASS (per batch record) → BATCH-GEN-S001-BESPOKE-5-FIX snapshot @ b1db4de
  274/0, flips L312 + L88, ledger-S001 486 → 488. Chain complete; L312's current
  合格 rests on b1db4de until the §5 re-point lands.
- DISCREPANCY (flagged for the coordinator; does not affect L312's disposition): the
  brief states L88 was re-homed onto int6 via REHOME-BESPOKE-5-XD (INT-27). The
  records in the workspace say otherwise: S2-REHOME-BESPOKE-5-FP-STATUS.md Stage 3 and
  S2-RA-REHOME-BESPOKE-5-FP-STATUS.md both state "EffectChain / L88 test NOT carried"
  (the FP slice carried only the L59/L64 owners `EffectItemFields`/`EffectHolder` that
  L88's future re-home rides on, per analysis §5.4), RHB5-XD carried L590 only, and
  INT-27's name-list-verified 13 additions contain no effect-chain test. No status
  file records an L88 re-point. L88's 合格 therefore appears to still rest on the w27
  basis b1db4de, like L312's — the coordinator may want a sibling disposition for L88
  (its int6 carry is NOT already present: `EffectChain::total_for` does not exist on
  int6, so L88 would need a real impl slice on the landed EffectItemFields owner,
  unlike L312 whose body already exists).

## Stage log
- [x] Stage 0: status file written FIRST; analysis (§5.4/§7), GEN-FIX, RA-FIX, RHB5-XD records read.
- [x] Stage 1: int6 HEAD + blob verified on PC; carrier identified by content (`set_health_percentage` @4449); seams read in full (add @239, get_by_type_mut @276, typed accessors @3705-3709, struct @749, type_id arm @2056, payload arm @2280).
- [x] Stage 2: element comparison §3 — MATCH on all 6 elements; 2 representational notes (not divergences).
- [x] Stage 3: provenance — pickaxe → e941952 (w15 BSEXTRADATA) → w15 tip 3bd286e → INT-1 merge e005e946; body byte-identical at all three revs + HEAD.
- [x] Stage 4: w27 fix commit identity verified live (b1db4de, parent f63768e, blob 7b1fb33f reproduced locally); ledger L312/L88 field 5 = 合格 read.
- [x] Stage 5: test-coverage census — no int6 test exercises the setter → +1 adapted-test slice specified (§4/§5); tripwire 316/0 on the 315/0 HEAD baseline.
- Flags: none. No tool result was flagged. PC access read-only throughout (git show/rev-parse/log via ssh-pc.sh, windowless; scp of explicit project files only, options inline+quoted); no code or ledger edits; no pushes.

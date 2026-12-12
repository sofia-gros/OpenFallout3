# S2-RA-BESPOKE-6-FIX-2 — Re-audit of fix commit e7f2dc5 (branch port/s2-w65)

Lane: S2-RA-BESPOKE-6-FIX-2 (VM, READ-ONLY audit; no code edits, no ledger edits)
Subject: commit e7f2dc58bafd290d21c0ee2d9032d8d9e3cd1fbd, base 353a664, one file
crates/fo3_gamebryo_core/src/extra_data.rs. Diff recounted this lane from the PC:
34 insertions / 18 deletions, 6 hunks — matches the stated +34/-18.
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5
(re-verified this lane). All canon bodies below were re-disassembled by this lane with
capstone (scratch: ~/workspace/openfallout3/step2-scratch-ra-bespoke-6-fix2/,
canon_381.txt, canon_447.txt, dis2.py). Allocator-failure branches are the owner's UB
class and are excluded, per the standing ruling.

## Port provenance
- PC ls-tree at e7f2dc5: blob 0c853e16ded23cf473a7b0164fa343ab1c40659c for extra_data.rs.
- File fetched via `git show` over ssh-pc.sh; `git hash-object` of the received bytes =
  0c853e16ded23cf473a7b0164fa343ab1c40659c — MATCH. All port text below is from that file.

## Diff scope / hygiene (both rows)
Diff vs 353a664 is confined to exactly the intended regions: (1) the save_size 0x1B arm
(one line), (2) the ExtraRunOncePacks struct field + `new` signature + doc lines,
(3) `add_run_once_pack` body + doc, (4) `set_north_rotation` gate + doc,
(5) test `run_once_packs_creates_entry_and_adds_pack_once`,
(6) test `north_rotation_sets_or_creates_and_zero_removes`. No other hunk exists.
Added lines contain no decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2 — zero hits)
and no canon addresses (grep for 5+-hex-digit literals in added lines — zero hits).

---

## L381 — Ledger-S001, canon 0x40c300, port `add_run_once_pack` — **PASS**

### Canon record (re-disassembled this lane)
- 0x40c300: lookup type 0x1B via 0x40a4c0. Absent → alloc 0x10, ctor 0x41f120
  (skeleton type 0x1B, [obj]=vtable 0xdb71ec, next=0, plus an 8-byte zeroed container
  allocated and stored at +0xC), add via 0x40a320. BOTH paths then call
  0x4201f0(entry, a=[entry-arg1], b=[entry-arg2]) (pushes at 0x40c367–0x40c373; ret 8).
- Post function 0x4201f0(entry, a, b): ebx = a. Walk the container chain from
  [entry+0xC]: cell key compared against a (`cmp [ecx], ebx` at 0x420206).
  - Match (0x420240): `mov al, byte ptr [esp+0x10]` — that slot is entry [esp+8] = b,
    so al = LOW BYTE of b; `[ecx] = ebx` (key rewritten with itself), `byte [ecx+4] = al`.
    The element keeps its position; only its byte is rewritten in place.
  - No match (0x420211): alloc 8-byte cell; helper 0x49fac0(container, &cellptr)
    PREPENDS — at 0x49fae3–0x49fafc the old head element is copied into a fresh rest
    cell linked at head+4 and the head cell is vacated for the new element, so canon
    order is most-recent-first, earlier elements keeping their relative order.
    Then `[esi] = ebx` (key = a) and `byte [esi+4] = dl`, where
    `mov dl, byte ptr [esp+0x14]` at 0x420231 resolves (after the helper's ret 4) to
    entry [esp+8] = b — again the LOW BYTE of b (stack slots verified byte-by-byte
    from the raw instruction bytes this lane; the match path's [esp+0x10] is the
    same entry [esp+8] slot).
  So on every call canon stores (u8)b with the element: on create at the head, on
  duplicate in place.

### Port record (blob-verified file, lines 4686–4697)
```rust
pub fn add_run_once_pack(&mut self, pack: FormRef, byte_value: i32) {
    let byte = byte_value as u8;
    if self.get_extra_run_once_packs().is_none() {
        self.add(ExtraData::ExtraRunOncePacks(ExtraRunOncePacks::new(vec![])));
    }
    let packs = &mut self.get_extra_run_once_packs_mut().unwrap().packs;
    if let Some(element) = packs.iter_mut().find(|element| element.0 == pack) {
        element.1 = byte;
    } else {
        packs.insert(0, (pack, byte));
    }
}
```
Storage: `ExtraRunOncePacks { packs: Vec<(FormRef, u8)> }` (FormRef = u32).

### Element-by-element judgement
- Entry ensure: lookup-0x1B / create-empty-on-absent / post-call on both paths —
  port get-or-create then record on both paths. MATCH.
- (a) Prepend order: canon helper makes the newest element the head, older elements
  keep relative order behind it. Port `packs.insert(0, …)` on the no-match branch
  only. MATCH — order for any sequence of distinct packs is most-recent-first on both.
- (b) Per-element byte + duplicate rewrite: canon stores the byte in the element cell
  (+4) at create and rewrites that same cell's byte on a duplicate key, position
  unchanged. Port stores the byte as the pair's second component and, on
  `find(element.0 == pack)`, assigns `element.1 = byte` in place (Vec position
  unchanged; keys are unique because insertion happens only on no-match, so the
  first find is the only match — same element canon's walk finds). MATCH.
- (c) Low-byte truncation: canon loads a single byte from the b argument slot on
  both paths. Port computes `byte_value as u8` once (i32→u8 `as` keeps the low
  8 bits) and uses it on both paths. MATCH on every input class (incl. negative /
  >0xFF arguments).
- (d) save_size spot-check: the 0x1B arm changed from
  `p.packs.iter().filter(|f| **f != 0).count()` to
  `p.packs.iter().filter(|f| f.0 != 0).count()`, with the size formula
  `size += 2 + count + count * 4` untouched. The counted predicate is over the same
  component (the pack key) before and after; the storage change only attaches the
  byte alongside it. For every input class (empty list, all-zero keys, mixed,
  duplicates impossible) the count — and therefore the size — is identical to the
  pre-fix shape. MATCH (and the formula itself, 2 + count·(4+1), is consistent with
  canon's per-element 4-byte key + 1-byte layout).
- (e) Derived PartialEq: `ExtraRunOncePacks` derives PartialEq over
  `Vec<(FormRef, u8)>`, so entry equality (also surfaced via the entry-differs arm
  at file line 2541, `a != b`) now distinguishes entries whose per-element bytes
  differ. Judged independently: the byte IS part of canon's element state (stored
  in the cell, rewritten on duplicates, and counted in the save size at 1 byte per
  element), so two canon elements with equal keys and different bytes are different
  states — the finer equality matches canon element state. No proven behaviour
  changes: `add_run_once_pack`'s own trace never consults PartialEq, and the
  pre-fix shape could not represent the byte at all, so no previously-proven
  equality outcome is overturned — equality only becomes exact where it was
  previously blind. ACCEPTED as canon-matching.

### Test judgement
`run_once_packs_creates_entry_and_adds_pack_once` now pins: create (100, 1) →
[(100, 1)]; duplicate (100, 0) → [(100, 0)] (byte rewritten, still one element);
new pack (200, 0x1AB) → [(200, 0xAB), (100, 0)] (prepend + truncation 0x1AB→0xAB);
one 0x1B entry throughout. Every expectation is the canon behaviour extracted
above, not the port's former append/no-byte behaviour. Canon-derived. ✓

**L381 verdict: PASS** — all five required judgements (a)–(e) match canon.

---

## L447 — Ledger-S001, canon 0x40d5d0, port `set_north_rotation` — **PASS**

### Canon record (re-disassembled this lane)
- 0x40d5d0: `push 0x43` (0x40d5f6), `fldz; fcomp dword ptr [esp+0x20]` (the value
  argument), `fnstsw ax; test ah, 0x44; jnp 0x40d693`.
  x87 status after fcomp 0.0 vs value, masked by 0x44 (C3=0x40, C2=0x04 in ah):
  - equal (value = +0.0 or −0.0): C3 set alone → masked 0x40 → odd parity → PF=0 →
    jnp TAKEN → 0x40d693: `call 0x40a3f0` = remove_by_type(0x43) (remove body
    re-disassembled this lane: unlinks/destroys first type-matching entry, clears
    the presence bit).
  - greater (C0=C2=C3=0) or less (C0 only, outside the mask): masked 0x00 → even
    parity → PF=1 → jnp NOT taken → set-or-create.
  - unordered (value = NaN: C0=C2=C3 set): masked 0x44 → two bits → even parity →
    PF=1 → jnp NOT taken → set-or-create.
- Set-or-create fall-through: lookup 0x43 via 0x40a4c0; present → `fld value;
  fstp [entry+0xC]` (0x40d610–0x40d614, direct store). Absent (0x40d62a) → alloc
  0x10, ctor 0x409530 (zeroes +0xC, type byte 0x43, next 0, vtable 0xdb57d8),
  then `fld value; fstp [entry+0xC]` (0x40d64d–0x40d652, store AFTER ctor),
  add via 0x40a320. So a NaN is stored verbatim on BOTH paths.

### Port record (blob-verified file, lines 4780–4791)
```rust
pub fn set_north_rotation(&mut self, value: f32) {
    if value == 0.0 {
        self.remove_by_type(0x43);
        return;
    }
    if let Some(v) = self.get_extra_float_value43_mut() {
        v.value = value;
        return;
    }
    self.add(ExtraData::ExtraFloatValue43(ExtraFloatValue43 { value }));
}
```
The pre-fix `|| value.is_nan()` term is gone (diff hunk verified).

### Element-by-element judgement
- (a) Removal exactly on value == 0.0: Rust `value == 0.0` is true for +0.0 and
  −0.0 and for nothing else — precisely the x87 fcomp equal case that is the only
  parity outcome reaching the remove call. MATCH on every input class
  (+0.0 remove, −0.0 remove, any non-zero no-remove, ±∞ no-remove).
- (b) NaN: Rust `NaN == 0.0` is false, so NaN falls to set-or-create — present
  path stores NaN into the existing entry, absent path creates the entry holding
  NaN. This is exactly canon's unordered outcome (jnp not taken; fstp of the NaN
  on both paths). MATCH on both paths.
- Non-zero finite values: lookup/store-or-create with the value stored verbatim
  on both paths — identical to canon's fall-through. MATCH.
- (c) Test: `north_rotation_sets_or_creates_and_zero_removes` now pins, in order:
  0.75 create → −0.25 update (one entry) → NaN update-on-present (still one
  entry, stored value is NaN) → 0.0 removes → NaN create-on-absent (entry exists,
  stored value is NaN) → −0.0 removes. These are the canon outcomes extracted
  above (NaN create, NaN update-on-present, ±0.0 removal) — the expectations come
  from the x87 gate semantics, not from the implementation (the pre-fix port
  would fail the two NaN assertions). Canon-derived. ✓

**L447 verdict: PASS** — all three required judgements (a)–(c) match canon.

---

## Totals

PASS 2 / FAIL 0 — both previously-FAIL rows (L381, L447) are fixed to a full
element-level match with canon. No diverging element or input class remains in
either row. Scope confined to the intended regions; no decompiler identifiers
or canon addresses in added lines; both updated tests pin canon behaviour.

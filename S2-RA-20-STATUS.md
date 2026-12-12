# S2-RA-20 STATUS — independent re-audit lane RA-20 (judge ≠ implementer)

File: src/f3staging/f3blk_00aa0000_o2_2.cpp — ledger-G032
Scope: the 5 rows fixed by VV-24F, final form = commit **07c72de**
(07c72de3e29b970fd9256e68a5e851019281a41b) in clone
~/workspace/openfallout3/vm-drafts/vv-24, branch nextwave-b051-draft.
Port files judged: crates/fo3_gamebryo_core/src/b051_staging_misc.rs and
b051_staging_misc2.rs at that commit (read in full from the vv-24 tree and
re-checked in a fresh local clone, see Test record).
Canon read directly: f3_decomp/src/f3staging/f3blk_00aa0000_o2_2.cpp
(bodies at lines 170–197, 301–347, 590–605, 954–1017, 1372–1398) and the
color-unpack callee in
f3_decomp/src/havok/animation/animation/animation/waveletcompressed/hkawaveletcompressedanimation.cpp
lines 458–472. Ledger traces: audit/chunks/ledger-G032.tsv rows for the
5 VAs (read in full).
Started: 2026-12-07 16:43 JST. Owner pre-authorization 2026-12-07 14:57 JST
covers git/build/test in this project's clones. No execution-risk stop
occurred in this lane (one runtime restart interrupted the first test
attempt while it was still queued on the flock; the run was re-issued
detached with output to a file and completed — see Test record).

## Verdict summary

| Row | Function (port name) | Verdict |
|---|---|---|
| 00aa7510 | write_profile_setting / format_setting_value / unpack_color | **PASS** (pointer-read limitation judged below: no defined game-visible trace change) |
| 00aab350 | find_or_create | **PASS** |
| 00ab46c0 | register_unique | **PASS** |
| 00ab48d0 | add_if_absent | **PASS** |
| 00c3e690 | request_try_set | **PASS** |

All 5 PASS + the green scoped test below = the file's 16 rows are
merge-ready (the other 11 were already flip-ready per VV-24/VV-24F).
RA-20 does NOT flip the ledger and does NOT push.

---

## 1. 00aa7510 — write_profile_setting (+ unpack_color, format_setting_value)

### Canon trace (element-v1)
1. result = false.
2. Gate: `if (setting->type)` — everything below is inside this gate;
   type null → return false, no Open/Close.
3. opened = (handle == 0).
4. If opened: Open(true).
5. If handle (re-read AFTER the possible Open — an Open that fails to
   produce a handle suppresses the write but not the Close):
   a. type = FUN_00a9d930(setting->type)  [normalize]
   b. FUN_00aa73e0(setting, section)      [section extract]
   c. FUN_00aa7420(setting, key)          [key extract]
   d. switch(type):
      - 6: result = WriteStr(section, key, setting->value.text, filename) != 0
      - 1, 3: sprintf(buffer, "%d", value.integer); result = WriteStr(...) != 0
      - 5: sprintf(buffer, "%.4f", value.real); result = WriteStr(...) != 0
      - 7: FUN_0061dbe0(value.unsignedValue, &r,&g,&b,&a);
           sprintf(buffer, "%u,%u,%u", r, g, b); result = WriteStr(...) != 0
      - 8: same unpack; sprintf "%u,%u,%u,%u", r, g, b, a; result = ... != 0
      - default: sprintf "%u", value.unsignedValue; result = ... != 0
6. If opened: Close() — unconditional on handle/write outcome.
7. Return result.
Unpack callee: r = value>>24; g = (value>>16)&0xff; b = (value>>8)&0xff;
a = value&0xff.

### Port trace (final form)
- result=false; gate `raw_type != 0` (the model's encoding of the
  non-null type pointer; 0 = absent).
- handle = handle_open; opened = !handle; if opened { handle = open(); }
  — the open seam returns the POST-OPEN handle state.
- if handle { normalized = normalize(raw_type); section = section_of();
  key = key_of(); text = format_setting_value(normalized, value);
  result = write(section, key, text) } — call order
  normalize → section → key → format → write, exactly canon a→b→c→d.
- if opened { close() } — runs even when open() returned false.
- unpack_color: (value>>24, (value>>16)&0xff, (value>>8)&0xff, value&0xff)
  — identical to the callee, bound (r,g,b,a).
- format_setting_value arms vs canon switch, member by member:
  (6,Text)→clone of the string = case 6 passing value.text through;
  (1|3,Integer)→"%d"; (5,Real)→"{:.4}" = "%.4f"; (7,Unsigned)→r,g,b via
  unpack_color; (8,Unsigned)→r,g,b,a; (default,Unsigned)→"%u".
  All matching-member arms identical, including formats and constants.

### Union-read (mismatched member) arms — element comparison
Canon reads the union member NAMED BY THE CASE regardless of which member
was stored. Port now bit-reinterprets for every numeric↔numeric mismatch:
- case 1/3, stored Unsigned v → `v as i32` = canon integer read. ✓
- case 1/3, stored Real v → `v.to_bits() as i32`. ✓
- case 5, stored Integer v → `f32::from_bits(v as u32)`; stored Unsigned v
  → `f32::from_bits(v)`. ✓
- case 7/8, stored Integer v → unpack_color(v as u32); stored Real v →
  unpack_color(v.to_bits()). ✓
- default, stored Integer v → formatted as `v as u32` ("%u"); stored
  Real v → formatted as `v.to_bits()` ("%u"). ✓

### Pointer-read limitation — explicit judgment (required by the brief)
Two combo classes remain unrepresentable in the port's enum model, and
the port falls back to other arms for them:
(i) case 6 with a non-Text stored value: canon passes
`setting->value.text` — i.e. it dereferences the stored numeric BIT
PATTERN as a `const char*` address and hands that string to the writer.
(ii) a numeric/default case with a stored Text value: canon reads the
union's numeric member, i.e. the low 32 bits of the text POINTER (its
heap address) formatted as %d/%u, or bit-cast to float for case 5.
Judgment: **this limitation changes no defined, game-visible computation
trace**, for three reasons:
- Both classes require an incoherent Setting56 whose type string names a
  different union member than the one actually stored. In canon's own
  construction the type and the active union member are set together;
  the port's SettingValue variant IS the active member, so these combos
  are not producible from a coherently built setting.
- Class (i) has no defined result in canon at all: dereferencing an
  arbitrary bit pattern as an address is undefined behaviour (in
  practice a fault or a read of unrelated memory). Undefined behaviour
  is outside the 100% target per RULES.md / VERIFICATION.md §2.
- Class (ii)'s "value" is a heap address — an allocator/memory-layer
  quantity (modernisation-layer exempt) that is not a deterministic
  game computation and cannot be reproduced or relied on as game
  behaviour; the string the port writes instead is confined to this
  unreachable-from-coherent-input case.
For every reachable, defined combination (matching member, plus all
numeric↔numeric reinterpretations above) the port trace is bit-exact.
**Verdict: PASS.**

## 2. 00aab350 — find_or_create

### Canon trace
1. If !obj || !name → return 0 (no other calls).
2. ext = obj->GetExtra(&DAT_01091f04) [fixed RTTI datum].
3. fs = FixedString(name) (interning construction; transient refcount
   side effect only).
4. If (ext): r = ext->finder->Find(fs); if (r) return r.
5. If (create): return obj->Create(fs).  — NOT gated on ext.
6. Return 0.

### Port trace
- if !has_obj || !has_name → None.
- if has_extra { if let Some(found) = find() { return Some(found) } }
  — find seam called only under has_extra, hit returns immediately.
- if create_flag { return Some(create()) } — runs with or without extra.
- None.
Element correspondence: early-out gate = canon step 1; find gated on
extra only = step 4; create gated on the flag only = step 5; return
order and short-circuit order identical. The GetExtra call and the
FixedString construction are inputs/seam-internal in the model (the
ext fetch's only trace role is the boolean that gates Find, which is
preserved; the FixedString's refcount is transient and nets to zero).
**Verdict: PASS.**

## 3. 00ab46c0 — register_unique

### Canon trace
1. If !p → return.
2. EnterCriticalSection.
3. pos = list50.GetHeadPos(); while (pos) { cur = GetNext(pos) — GetNext
   ADVANCES pos to the next node BEFORE the comparison result is acted
   on; if (cur == p) break; }
4. If !pos:  — true when (a) list empty, (b) p absent (scan exhausted),
   or (c) p found at the LAST element (GetNext advanced pos past the
   tail to null before the break):
   - list50 append-helper(p) [append at tail];
   - pos = list5c.GetHeadPos(); while (pos) { saved2 = pos;
     cur = GetNext(pos); if (cur == p) remove-at(saved2); } — every
     occurrence in list5c is removed, scan continues after a removal.
5. If pos non-null (p found at any non-last position): nothing is
   appended and list5c is untouched.
6. LeaveCriticalSection.

### Port trace
- target == 0 → return.
- absent = match first.iter().position(== target) { None → true,
  Some(i) → i == first.len() - 1 }.
- if absent { first.push(target); second.retain(!= target) }.
Case check: empty first → None → append+purge (canon a ✓); absent →
None → append+purge (b ✓); only occurrence at last index → Some(len-1)
→ append (duplicate) + purge (c ✓); first occurrence at i < len-1 →
Some(i), i ≠ len-1 → no-op (canon step 5 ✓ — position() returns the
FIRST match, and canon also breaks at the first match, so a duplicate
sitting at the tail behind an earlier match does not trigger the quirk
in either version ✓). Purge: retain removes all occurrences, order of
survivors preserved = canon's remove-each-as-encountered net state ✓.
The critical section is thread-execution substrate (modernisation
layer); it has no effect on the single-threaded list trace.
**Verdict: PASS.**

## 4. 00ab48d0 — add_if_absent

### Canon trace
1. If pkObj == 0 → return.
2. bFound = false; for i in 0..m_usSize: spEntry = m_kArray[i]
   (smart-pointer copy; transient inc/dec); if (spEntry && spEntry ==
   pkObj) bFound = true. (No early break — full scan.)
3. If !bFound: insert-helper FUN_0082e8d0(spNew):
   - value null → return -1 (unreachable here, pkObj ≠ 0);
   - for index in 0..m_usSize: if slot[index] is null { slot[index] =
     value; ++m_usESize; return index; } — FIRST EMPTY SLOT filled,
     m_usSize unchanged;
   - else append at index = m_usSize: grow if index >= m_usMaxSize,
     then set-at(index, value): m_usSize = index+1, ++m_usESize.

### Port trace
- target == 0 → return.
- if !list.contains(target): if let Some(i) =
  list.iter().position(== 0) { list[i] = target } else
  { list.push(target) }.
Element correspondence: presence scan decides identically (canon's
no-break full scan vs contains()' possible early exit differ only in
transient smart-pointer copies, which net to zero and change no list
state); first-empty-slot fill leaves the length unchanged, matching
canon filling within m_usSize (the used-count m_usESize has no separate
field in the Vec model — it is the count of non-zero entries, derivable
from the modelled state); append extends length by 1 = canon
m_usSize = index+1. Resulting list contents identical in all cases.
**Verdict: PASS.**

## 5. 00c3e690 — request_try_set (canon FUN_00aa2860; the row VA is the
v18 notify-callback slot of that state machine)

### Canon trace
1. v = p->m_0c (single read).
2. If v == 0: p->value = value; return true. (No prepare, no notify.)
3. Else if v < 3: ok = CAS(&m_0c, 2, v) == v; if (ok) {
   prepare-call FUN_00424b70(p); p->value = value;
   ok2 = CAS(&m_0c, 0, 2) == 2; if (ok2) v18(p) [notify];
   return true; }  — return true REGARDLESS of ok2.
4. Else (v >= 3, or first CAS failed): return false; value untouched on
   the CAS-failure and v>=3 paths.

### Port trace (single-thread model)
- v = *state; if v == 0 { *value = new_value; return true }
- if v < 3 { *state = 2; prepare(); *value = new_value;
  if *state == 2 { *state = 0; notify() } return true }
- false.
Element correspondence: branch conditions (==0, <3 — including v = 1, 2
and negative v, which enter the middle branch in both), call order
(prepare before the value assignment), assignment order, and the
return-true-regardless-of-second-transition are all identical. The two
CAS operations are modelled as the model documents: in the
single-threaded model the first CAS (expected = the just-read v, state
unmodified since) always succeeds, and the second CAS is the explicit
`*state == 2` check AFTER prepare+assign — so a prepare seam that
mutates the state (e.g. to 7) yields exactly canon's failed-second-CAS
trace: no notify, mutated state preserved, value assigned, return true.
Atomicity/concurrency substrate itself is the modernisation layer
(thread execution), as recorded in the draft's model note. The v>=3
path returns false with no assignment in both.
**Verdict: PASS.**

---

## Test record (run by RA-20, 2026-12-07)

Fresh local clone: `git clone --local --branch nextwave-b051-draft
~/workspace/openfallout3/vm-drafts/vv-24
~/workspace/openfallout3/vm-drafts/ra-20`, checkout 07c72de
(HEAD verified 07c72de3e29b970fd9256e68a5e851019281a41b).

Command (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=<ra-20 clone>/target-ra20, toolchain
/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin):

    cargo test -p fo3_gamebryo_core b051_staging_misc

Result: **21 passed; 0 failed; 0 ignored; 1022 filtered out** (exit 0) —
15 tests in b051_staging_misc + 6 in b051_staging_misc2, including the
VV-24F-added cases: write_setting_open_failure_skips_write_but_closes,
write_setting_open_success_uses_seams,
write_setting_already_open_no_open_close, write_setting_type_zero_noop,
format_union_reinterpret, find_or_create_gates,
register_unique_tail_found, register_unique_found_early,
add_if_absent_fills_empty_slot,
request_prepare_mutates_state_still_true_no_notify,
request_transition_notifies, request_state_three_false.
This independently reproduces VV-24F's 21/21. Private target dir deleted
after the run. (First attempt was interrupted by a runtime restart while
queued on the flock; the completed run above is the detached re-issue
with output captured to a file — no result was carried over from the
interrupted attempt.)

## Conclusion

5/5 rows PASS on RA-20's own element-level traces. Together with the
11 already flip-ready rows (VV-24 audit) and this green scoped test,
the 16-row file src/f3staging/f3blk_00aa0000_o2_2.cpp (ledger-G032) is
merge-ready. No ledger edits, no flips, no push by this lane.

# S2-RA-BESPOKE-8D1B-2 — VM scoped re-audit (READ-ONLY, L603 only)

Status: COMPLETE
Scope: L603 only, fix commit e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08 on port/s2-w71 (parent 55e44ba, confirmed by PC `git log --oneline -3 e93e54c`: e93e54c → 55e44ba → 3dd74a3)

## Verdict: PASS — L603 (whole row)

RA-1's sole FAIL element (add-path current-set condition diverging for NaN) is fixed element-exactly; all other L603 elements passed in RA-1 and are untouched by this diff (confirmed by confinement, §d).

## Verification provenance (this lane, independent)

- Exe MD5: `cca1519163124089e768cfe336c416a5` — verified on ~/workspace/openfallout3/playercam-work/Fallout3.exe ✓ matches brief.
- L603 map helper 0x41faa0 disassembled THIS lane (capstone; scratch ~/workspace/openfallout3/step2-scratch-ra-8d1b-2/, disall2.py + L603_helper.txt).
- Constants read from exe bytes THIS lane (PE section mapping, .rdata VA 0x99b000 / raw 0x999a00):
  - VA 0xdb7260 (file 0x9b5c60): f32 bits 0xff7fffff = -3.4028234663852886e+38 = -FLT_MAX = Rust `f32::MIN`.
  - VA 0xdb7268 (file 0x9b5c68): f64 -3.4028234663852886e+38 (same value).
- Fix diff fetched via ssh-pc.sh from A:\Project\openfo3-s2-w71 (`git show e93e54c`, saved to scratch fix.diff): 1 file, 35 insertions / 1 deletion.
- extra_data.rs blob at e93e54c verified three ways, all identical: PC `git ls-tree e93e54c` = `9882eba2b3e75a22dba4a95f2a9d2b84f4b065d7`; PC `git hash-object` on `git show e93e54c:...` output = same; local git-blob SHA-1 over the scp'd file (636,597 bytes) = same.

## Canon add path (own disassembly, 0x41faa0)

Add branch (flag byte at [esp+0x10] != 0, taken at 0x41faad je→remove):
- 0x41fabe call 0xbea7b0 (lookup), 0x41fac8 call 0x880f70 with value 1 (insert-or-assign count:=1).
- 0x41facd `fld dword [esi+0x18]`; 0x41fad0 `fcomp qword [0xdb7268]` (-FLT_MAX); 0x41fad6 `fnstsw ax`; 0x41fad8 `test ah,0x41`; 0x41fadb `jne 0x41fb81` (skip/return).
- Fall-through only: 0x41fae2 `mov [ebx+0x1c], esi` (current := key).

x87 fcomp status in AH: test 0x41 = C3 (0x40) | C0 (0x01). Greater → C0=C3=0 → test zero → store. Less → C0=1 → skip. Equal → C3=1 → skip. Unordered (NaN) → C0=C2=C3=1 → test non-zero → skip. Canon: current set iff value strictly > -FLT_MAX.

## Judgements

### (a) Fixed condition element-exact for ALL input classes — PASS
Port (extra_data.rs line 5746 at e93e54c): `if key_value > f32::MIN { v.current = key; }`
Rust `>` is IEEE-754 ordered comparison:
- greater than f32::MIN → true → set — canon store ✓
- less → false → skip — canon skip ✓
- equal (value == f32::MIN) → false → skip — canon skip (C3) ✓
- NaN (unordered) → `NaN > x` is false → skip — canon skip (C0=C2=C3) ✓
(+inf → set, -inf → skip, also matching canon.) The pre-fix `!(key_value <= f32::MIN)` differed exactly on NaN (≤ is false for NaN, negation set current); the new form has no diverging input class.

### (b) Diff confinement — PASS
Diff (index e95ac1f..9882eba) has exactly two hunks in the single file crates/fo3_gamebryo_core/src/extra_data.rs:
1. Production hunk @@ -5743: one line only — `if !(key_value <= f32::MIN)` → `if key_value > f32::MIN`. No other production change.
2. Test hunk @@ -14225 in `mod bespoke8d1b_tests`: one new test only (`water_zone_map_add_nan_reading_never_becomes_current`, +34 lines).
Stat 35 ins / 1 del accounts fully for these two hunks. Nothing else crept in.

### (c) New test pins canon behaviour — PASS
`water_zone_map_add_nan_reading_never_becomes_current` asserts, with canon-derived expectations:
- Fresh map, NaN add (key 0xD4, NaN, dword 0xFEED): return 0; entries == [(0xD4, 1)] (count 1 recorded); current == 0 (never became current — matches canon count:=1 + unordered skip, then L603 body returning 0 when current==0).
- Normal key 0xA1 (2.0) add: becomes current, return == 0xD00D (that item's dword).
- Further NaN add (key 0xE5, NaN, dword 0x1234): entries == [(0xD4,1),(0xA1,1),(0xE5,1)]; current stays 0xA1; return == 0xD00D — i.e. the standing current's dword, not the NaN key's.
This is exactly the brief's pinned behaviour (NaN add records count 1, current unchanged, return = standing current's dword). The test would fail on the pre-fix code (old condition would set current=0xD4 and return 0xFEED in the first phase), so it genuinely guards the fix. (Test execution itself was the FIX lane's run — 413 passed / 0 failed per its record; this lane is VM read-only and did not re-run it.)

### (d) Rest of L603 untouched — PASS (by confinement)
Per (b), the only production line changed in the whole commit is the add-path condition. Every other L603 element (count:=1 on add, decrement-only when stored>1, erase + strict-max rescan, empty-map entry removal + return 0, current==0 → 0, return of current item's dword) was PASS in RA-1 and is byte-unchanged by this diff.

## Note — doc comment NaN wording (not a defect)
The doc comment above `update_water_zone_map` (lines ~5713–5716) says the key becomes current "unless its float field is at or below the smallest finite float value". AGREE with the FIX lane's disclosure that this is wording-only imprecision: for NaN the field is not "at or below" anything — it is unordered, and the comparison simply does not hold. The code is canon-exact; only the prose omits the NaN/unordered case. No behavioural consequence; not judged a defect.

## Status: COMPLETE — PASS (L603, whole row)

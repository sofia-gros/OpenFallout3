# S2-RA-REHOME-BESPOKE-XD — STATUS (independent re-audit, read-only) — FINAL

Lane: S2-RA-REHOME-BESPOKE-XD | Target: A:\Project\openfo3-s2-w46 commit 27d8d6f04108bef0e47255bbbdf7ed5276b253ec (parent int6 b88070e), 1 file extra_data.rs +320/−1, 13 rows.
Exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓
Method: full commit diff + parent (b88070e) extra_data.rs fetched via PC git (read-only); own capstone disassembly of 0x40ac80, 0x40aed0, 0x40a3f0, 0x40a130, 0x40bf80, 0x40cc00, 0x40b970; int6 helper/arm bodies read from parent source; w27 element proofs = RA-BESPOKE-1/2 records. No code/ledger edits. Evidence: step2-scratch-ra-rehome-bespoke-xd/{diff.txt,parent.rs,disasm.py,added.txt}.

## VERDICT: 13 PASS / 0 FAIL

## Diff scope (check 6) — CONFIRMED
`git show --stat`: exactly 1 file, +320/−1. Full diff read line by line: the ONLY deletion is the L258 `fn base_differs` line (replaced by `pub fn`). Everything else is additions: 3 arms, 9 wrappers in/near existing impl blocks (L393/L385/L335 placed beside their sibling helpers), 1 new impl block (8 wrappers), 13 tests in new mod `rehome_bespoke_xd_tests`. No existing variant, arm, body or test modified.

## Per-row verdicts
| row | VA | verdict | evidence |
|---|---|---|---|
| L258 | 0x40a130 | PASS | My disasm: null→`mov al,1`; else byte[+4] setne (RA-B1). Diff: only `fn`→`pub fn` @2696; body (None→true, `type_id()!=`) unchanged in parent and commit. Check 5 ✓ |
| L507 | 0x40e720 | PASS | RA-B1: push 0x80, lookup, setne. Wrapper = `get_by_type(128).is_some()`; ctor `new_for_type_128` pre-exists. |
| L335 | 0x40b940 | PASS | RA-B1: found→`mov dword[eax+0x10],0`. Wrapper = pre-existing `set_field_for_type_13_at_dword_1(0)`; test pins dword0 (0xC) untouched + absent no-op. |
| L291 | 0x40ac80 | PASS | Deviation CONFIRMED — see below. |
| L344 | 0x40bad0 | PASS | RA-B1: byte[eax+0xC] as u32, absent→1. Wrapper `byte_field_or(14,0xC,1) as u32` over pre-existing ExtraIntValue0E byte arm; test pins low-byte extraction (0x…78→0x78, 0x…00→0). |
| L385 | 0x40c510 | PASS | RA-B1: byte[eax+0x10]&1, absent 0. Wrapper = pre-existing helper `byte_bit_or_zero(55,0x10,0)`, beside bit_1/bit_2 siblings; test pins 0xFE→0, 0x03→1. |
| L337 | 0x40b970 | PASS | Pin honoured — see below. |
| L386 | 0x40c530 | PASS | RA-B2: lookup 55; arg? `or byte[eax+0x10],1` : `and …,0xFE`. Wrapper RMW via `payload_byte_at(0x10)` + pre-existing `set_byte_for_type_55_at_byte_4`; test pins 0xFE→0xFF→0xFE, dword at 0xC untouched, absent no-op. |
| L482 | 0x40e260 | PASS | RA-B2: byte[eax+0xC], absent→0xFF. Wrapper `byte_field_or(74,0xC,0xFF)` over pre-existing ExtraByteValue4A arm; test pins present-0x00 ≠ default. |
| L372 (B) | 0x40bf80 | PASS | My disasm: push 0x1A; `cmp dword[eax+0xC],arg; jne skip; mov dword[eax+0xC],0`. Wrapper: `get_by_type_mut(26)`, `payload_dword_at(0xC)==Some(value)` gate, then set via NEW arm. New arm `ExtraValue @0xC => v.value = value as i32` is the exact inverse of the pre-existing read arm `Some(v.value as u32)` @parent:2187; ExtraValue.value is i32. Purely additive. Test pins match/mismatch/absent. |
| L411 (B) | 0x40cc00 | PASS | My disasm: push 0x54; `fld arg; fstp dword[eax+0x14]`; returns entry/null (RA-B1). Wrapper `get_by_type_mut(84)` + NEW arm `ExtraFloatValue54 @0x14 => v.value = value` (read arm `payload_float_at @0x14` pre-exists @parent:2289), returns `Some(entry)`. Purely additive. Test pins store at dword2 + entry returned + absent None. |
| L393 (B) | 0x40c6b0 | PASS | RA-B2: lookup 58 → eax+0xC, absent→0. Wrapper = pre-existing helper `field_ref_shared_or_none(58,0xC)` + NEW arm `ExtraDataValue3A @0xC => &v.value` (dword read arm pre-exists @parent:2262, value: u32). Purely additive. Test pins Some(&0xCAFE)/None. |
| L304 (D) | 0x40aed0 | PASS | Dedupe CONFIRMED — see below. Zero code added; test only. |

## L291 deviation — CONFIRMED CORRECT (lane right, analysis arm note wrong)
My disassembly of 0x40ac80: `push 0x24; call 0x40a4c0; test eax,eax; je 0x40ac90; mov ax, word ptr [eax+0xc]; ret` — absent path 0x40ac90: `mov ax,1; ret`. So: type byte **0x24 = 36**, read = **signed word at +0xC**, absent default **1**.
Parent source: type_id map `ExtraPackage(_) => 0x19`, `ExtraCount(_) => 0x24`; `ExtraCount { count: i16 }` is the class's ONLY field; `payload_dword_at` has NO ExtraCount arm anywhere (grep over parent: the only ExtraCount hit in the projection range is the is_not_equal comparator). The analysis's "ExtraPackage arm" route would therefore read the wrong variant / fall through to default for every present entry — observably wrong, exactly as the lane states.
Wrapper: `get_extra_count()` = `get_by_type(0x24)` → `ExtraCount.count` (i16), None→1. That is the binary trace element-for-element: same lookup type, same word, same signedness, same default. The w27 test's upper-word case has no int6 counterpart because the class holds the word itself — not a lost element (the binary never reads the upper word). **Deviation upheld; row PASS on the lane's form.**

## L337 pin — HONOURED
My disassembly: 0x40b970 branches arg≠0→type 0x17, else 0x16, tail-jmps 0x40a3f0. 0x40a3f0 walks the entry chain directly (no presence-bit gate: head at [esi+4], type byte at +4, next at +8), unlinks on match, then at 0x40a478 — reached BOTH on match and on not-found fall-through (jmp from 0x40a41e) — clears the presence bit unconditionally (`and byte[eax+esi+8], ~mask`). Ungated in both dimensions.
Wrapper calls `remove_by_type` (parent @251: scans entries regardless of presence bit, removes first match, `mark_type(false)` unconditionally) — NOT `remove_by_type_if_present` (@6541, gated, untouched). Test `remove_type_23_if_enabled_else_type_22_picks_by_flag` pins BOTH discriminating cases: entry-present-but-bit-clear is still unlinked (`mark_type(22,false)` then remove → list empty), and flag-set-but-absent is cleared (`mark_type(23,true)`, no entry → after call `!has_type(23)`). ✓

## L304 dedupe — CONFIRMED
My disassembly of 0x40aed0: `mov al, byte[ecx+0xA]` read DIRECTLY (no lookup/scan); left: `shr al,7; setne`; else path 0x40aee3: bit6 first (`shr cl,6; and cl,1; jne true`), then bit7 (`shr al,7; jne true`), else 0.
Parent: `is_worn` @348 = left→`has_type(0x17)`; else `has_type(0x16) || has_type(0x17)` — bit6-then-bit7 order identical. `has_type` @220 reads the presence bitmap directly: index `type>>3` (=2 for 22/23), bit `type%8` (22→6, 23→7) — the byte at list+0xA (presence base +8 + index 2). Element-identical; commit adds NO is_worn/has_type code, only the test, which additionally pins direct-bitmap semantics (bit-clear entry doesn't count; bit-set-without-entry counts; neighbours 21/24 set neither bit). ✓

## §6 re-judgement notes — per item
1. **Lookup seam re-pointed to int6 `get_by_type`/`get_by_type_mut`** — NON-BLOCKING. I read both bodies in parent: presence-bit gate first, then never-populated cache, then head-to-tail scan (mut: gate + position scan). This is the RA-REHOME-GA-proven contract per the brief; every lookup row here uses only the entry-or-none contract + binary-verified offsets on the found entry. Tests plant via `add()` (bit set) except deliberate `mark_type` plants (L337/L304) that pin bitmap behaviour explicitly. The seam's own row (L266) remains owed by its own slice, as in all prior slices.
2. **L304 disclosure inverts** — NON-BLOCKING (agree with analysis): direct bitmap read is int6's own standing convention (`has_type`/`is_worn`); index math and order re-verified from bytes above.
3. **L258 publication replay** — NON-BLOCKING: verified one-line visibility change, body identical to binary; existing private users call the same body.
4. **L393 Option<&u32> / L411 Option<&mut ExtraData> return forms** — NON-BLOCKING: int6-native seam forms (field_ref_shared_or_none already backs flipped type-24/126 rows; &mut-entry form = BESPOKE-1 precedent). Found/not-found distinction and identity preserved; binary's raw pointer/null has no other observable element in these rows.
5. **L337 ungated-remove pin** — NON-BLOCKING *because honoured*: wrapper uses ungated `remove_by_type`, test carries both discriminating plants (see above). Had it used the gated helper this would be BLOCKING; it did not.
6. **Flag layout-only owners** — does not apply to this XD slice (no flag_predicates rows). No judgement needed.
7. **BESPOKE-2 binary-over-trace rulings** — the only one touching these rows is ruling 2 (L304 direct presence byte), re-derived from bytes above and CONFIRMED. Others belong to the FP slice.
Additional lane disclosures judged: **L291 deviation** — NON-BLOCKING, upheld as correct (above). **L372 `value as i32` spelling** — NON-BLOCKING: exact bit-inverse of the read arm's `as u32`; canon stores the raw dword, and i32 storage preserves all 32 bits.

## Tests / naming / marker gate
- 13 new tests, all in the diff, names match the impl record exactly. They discriminate with canon pins, not port output: defaults 1 (L291/L344) vs 0xFF (L482) vs 0 (absent bit reads), signed word −2, low-byte extraction, match-only clear both ways, float landing at dword2 with entry identity, both L337 ungated plants, L304 bitmap-direct plants incl. neighbours 21/24. Lane-reported PC run 226/0 = baseline 213 + 13 (batch lane owns the snapshot build; not re-run by this read-only lane).
- Naming grep on all added lines: clean (no FUN_/DAT_/Cls_/GlobalObjectO2, no canon VAs).
- UNPROVEN-MARKER GATE: grep of evidence set (diff + impl status) — added code lines: 0 hits. Impl status: 1 hit, "no new modelled item beyond analysis" — a disclosure sentence stating the wrappers sit on int6's existing model; that seam is judged NON-BLOCKING in §6.1 above with reasons. No unjudged marker remains.

## Overall
**13/13 PASS. No blocking findings.** The L291 deviation is upheld against the analysis note (binary + int6 type map arbitrate for the lane), the L337 ungated pin and L304 zero-code dedupe are both honoured exactly, class-B arms are purely additive, and the commit's −1 is solely the L258 publication line. No flips made by this lane.

# S2-RA-GEN-S001-BESPOKE-1 — STATUS (independent re-audit, read-only)

Lane: S2-RA-GEN-S001-BESPOKE-1 | Target: GEN-S001-BESPOKE-1 @ **1cf82d9** on 0b315eb (w27, port/s2-w27)
Method: own capstone disassembly of VM exe copy (MD5 cca1519163124089e768cfe336c416a5 — verified), per-file `git show` of 1cf82d9 and 0b315eb from the PC worktree, local diff. No code changes, no flips.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-s001-bespoke-1/ (disasm.py/.txt, both file versions, both diffs)

## Diff confirmation
`git show --stat 1cf82d9`: exactly 2 files, +650/−1 — extra_data.rs (+192) and flag_predicates.rs (+459), parent 0b315eb. My per-file diffs reproduce this exactly: extra_data = one visibility change (`fn base_differs` → `pub fn`) + one new impl block + 9 tests; flag_predicates = new owners/impls + 14 tests, no other changes. **Diff is exactly as claimed.**

## Binary-over-trace rulings — all CONFIRMED from bytes
- **0x40a130 type BYTE at +4**: `mov cl, byte ptr [ecx+4]; cmp cl, byte ptr [eax+4]; setne al` (null-other path returns 1 first). Byte compare, not dword. CONFIRMED.
- **0x4049d0 = bit26 + bit25·2**: `shr eax,0x1a; and eax,1` (bit26) + `shr ecx,0x19; and ecx,1; lea eax,[eax+ecx*2]` (bit25×2). CONFIRMED exactly.
- **0x4018e0 fallback = empty string**: fallback VA 0xdb3438, byte at that address in the exe = 0x00 (NUL). CONFIRMED.

## Per-row verdicts (25) — all PASS

### extra_data.rs (9)
| VA | Verdict | Evidence (binary → port) |
|---|---|---|
| 0x40a130 | PASS | null→1; else byte[+4] vs byte[+4] setne → `pub base_differs`: None→true, `data_type` (u8 field) `!=`. See publication note below. |
| 0x40e720 | PASS | push 0x80; call 0x40a4c0; setne → `has_entry_for_type_128` = lookup(128).is_some() |
| 0x40b940 | PASS | type 13; if found `mov dword [eax+0x10],0` → clear payload dword at 0x10 only |
| 0x40ac80 | PASS | type 36 (0x24); `mov ax, word [eax+0xc]`; absent path at 0x40ac90 `mov ax,1` → i16 word at 0xc, default 1 |
| 0x40bad0 | PASS | type 14; `movzx eax, byte [eax+0xc]`; absent path `mov eax,1` → byte as u32, default 1 |
| 0x40bc00 | PASS | type 80 (0x50); absent `xor al,al`; found `mov al, byte [eax+0xc]` → byte, default 0 (port returns clean u8; binary's upper bits are return-register residue, not observable contract) |
| 0x40c510 | PASS | type 55 (0x37); `mov al, byte [eax+0x10]; and al,1`; absent 0 → pre-existing helper `byte_bit_or_zero(55,0x10,0)` verified in source |
| 0x40bf80 | PASS | type 26 (0x1a); `cmp dword [eax+0xc], arg; jne skip; mov dword [eax+0xc],0` → clear-at-0xc only on match, ret 4 arg consumed as value |
| 0x40cc00 | PASS | type 84 (0x54); `fld [esp+4]; fstp dword [eax+0x14]`; returns entry pointer / 0 → stores f32 bits at 0x14, returns Option<&mut entry> (disclosed seam form) |

### flag_predicates.rs (16)
| VA | Verdict | Evidence |
|---|---|---|
| 0x4017f0 | PASS | `mov al, byte [ecx+0xa]; and al,1` → FlagByteAtA::bit_0 |
| 0x40ac70 | PASS | byte[+0xD] `shr al,7` → FlagByteAtD::bit_7 |
| 0x40d2c0 | PASS | byte[+0xD] `shr al,6; and al,1` → FlagByteAtD::bit_6 (same owner as 0x40ac70 — binary confirms both read +0xD) |
| 0x40aec0 | PASS | byte[+0xB] `shr al,7` (+setne on shr flags ≡ bit value) → FlagByteAtB::bit_7 |
| 0x40af00 | PASS | byte[+0xF] `shr al,6; and al,1` → FlagByteAtF::bit_6 |
| 0x402260 | PASS | `cmp dword [ecx+0x108],0; setne` → FarFieldPresence::is_present |
| 0x41eb40 | PASS | dword[+0xC] vs dword[arg+0xC] setne → DwordAtC::differs_from |
| 0x405d00 | PASS | `mov eax,[ecx+0x9c]; bswap; mov [ecx+0x9c],eax` → in-place swap_bytes at 0x9C |
| 0x409fa0 | PASS | loop eax=0..3: bswap dword[ecx+eax*4] in place → FourWordDigest::swap_all_bytes (offsets +0..+0xC) |
| 0x4049d0 | PASS | bit26 + bit25·2 (see ruling above) → FlagDwordAt58::bits_25_and_26, formula identical |
| 0x41cb90 | PASS | `movzx eax, word [ecx+0xc]; edx=1; shl edx,cl; test; setne` → WordFlagsAtC::bit: (word as u32) & (1 << (index&31)); index&31 ≡ cl-mod-32 for all inputs, indices ≥16 always false on zero-extended word. Exact. |
| 0x4054a0 | PASS | stores +0x3C=−1, +0x38=−1, byte+0x40=0, +0x34=2 → reset_with_leading_two (2,−1,−1,0) |
| 0x408b20 | PASS | stores +0x34=0, +0x38=−1, +0x3C=0, byte+0x40=0 → reset_with_single_pending (0,−1,0,0) |
| 0x408e30 | PASS | `fld1; fstp dword [+8]; dword[+0]=0; dword[+4]=0` → UnitScaleTriple::new_unit_scale (0,0,1.0f32) |
| 0x4018e0 | PASS | `mov eax,[ecx+4]; test; jne ret; mov eax,0xdb3438` (NUL byte = "") → TextHolder::text_or_empty, None→"" |
| 0x41cd30 | PASS | arg≠0: `or byte [ecx+8],1`; arg==0: `and byte [ecx+8],0xfe; mov dword [ecx+0xc],0` → PendingFlag::set_enabled exactly (other bits preserved; pending cleared only on false) |

## 0x40a130 publication — PASS
The only extra_data change outside the new block is `fn base_differs` → `pub fn base_differs` (1 line, the claimed −1/+1). Body unchanged: None→true, else u8 `data_type !=`. That body is element-identical to the binary (null→1, byte-at-+4 setne). Publishing changes visibility only; existing private users (compare family) call the same body, so their behaviour is unchanged.

## Shared-owner pair (0x4054a0 + 0x408b20) — PASS
Both bodies write exactly the same four slots — dword +0x34, dword +0x38, dword +0x3C, byte +0x40 — differing only in stored values ((2,−1,−1,0) vs (0,−1,0,0)). One owner `TimedRecordFields` with two resets is a faithful model of the binary layout.

## Disclosure judgements
1. **Get-by-type lookup seam (callee 0x40a4c0, ledger line 266, still 未実装)** — NON-BLOCKING. This is the established landed precedent from the earlier S001 slices: every extra_data row's only dependence on 0x40a4c0 is its observable contract (type byte → entry-or-none), modelled as `get_extra_data`/`get_extra_data_mut`. All 8 BESPOKE-1 lookup rows use only that contract (presence, or the found entry's fields at binary-verified offsets); none depends on 0x40a4c0's internal list walk, presence-bitmap arithmetic, or ordering. Each row stays inside the precedent. The seam's own row remains owed by its own slice, as before.
2. **0x40a130 publication** — NON-BLOCKING (verified above; no new computation, no behaviour change).
3. **0x4018e0 text holder (Option<String>, fallback "")** — NON-BLOCKING. Binary returns either the stored pointer at +4 or the shared empty-string pointer (NUL verified). The model preserves the only observable distinction (absent → "", present → the string). C-string ownership/lifetime is not part of this row's trace.
4. **0x41cb90 shift semantics** — NON-BLOCKING; modelled exactly (see row note), including wrap and ≥16 cases, and the test pins index 33→bit 1 and 32→false.
5. **0x40cc00 entry-pointer return** — NON-BLOCKING. Binary returns the entry pointer itself (or null); the model's Option<&mut BsExtraData> preserves the store, the found/not-found distinction, and identity within the modelled list — the seam's established return form.
6. **Layout-only flag_predicates owners** — NON-BLOCKING. Follows the module's landed convention; each owner holds exactly the field at the binary-verified offset, and no class identity is claimed. Every offset was re-verified from bytes in this audit.

## Exclusions — dependencies confirmed real (with one naming correction)
- **0x402190 → 0x405090**: CONFIRMED. Body loads [ecx+0x14], `call 0x405090`, compares the field against its return (sete). 0x405090 (`mov eax,[0x106c770]; ret`) is not a ledger-S001 row and has no port model for that global — dependency real, exclusion justified.
- **0x401110 → 0x403990**: CONFIRMED. Body directly calls 0x403990 on [esi+0x3C]; 0x403990 is ledger 未実装 (owned-list teardown with further callees). Dependency real.
- **0x4029a0**: exclusion JUSTIFIED but the lane's stated callee is inaccurate for this VA. Its body only sets the vtable dword [ecx]=0xdb39c0 and tail-jumps to 0x402490 — a large SEH ctor (push −1 / SEH frame / cookie), not to 0x403990. The dependency is real (the row is a thin vtable-set + delegation to an unimplemented ctor chain), so excluding it is correct; only the record's attribution ("bodies call 0x403990") is wrong for 0x4029a0. Non-blocking record inaccuracy; does not affect any implemented row.
- **0x40ce80 → external object**: CONFIRMED. Body looks up type 0x7b, then `mov edx,[eax+0xc]` (a pointer stored in the entry) and stores the flag byte through it at [edx+0x10] — a write into a live external pointee with no model counterpart. Exclusion justified.

## Naming grep — PASS
Added lines of both diffs: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon VAs (no 0x00xxxxxx addresses at all in added lines). Whole new files also clean of those tokens.

## Tests — PASS
23 new tests confirmed by count (extra_data #[test] 131→140 = +9; flag_predicates 21→35 = +14) and by name, matching the lane's list exactly. They discriminate: they pin canon constants and branch outcomes from the binary — defaults 1 vs 0 for types 36/14/80, the (2,−1,−1,0)/(0,−1,0,0) reset tuples, bit25/26 → 0/1/2/3 with neighbouring-bit isolation, wrapped shift indices (33 true, 32 false, ≥16 false), byteswap vectors (0x01234567→0x67452301), the type-26 clear-only-on-match both ways, the type-84 store landing in dword 2 with the entry returned, and base_differs ignoring payload while comparing the type byte. None merely mirrors a port-computed value. (Lane-reported PC run: 198 passed / 0 failed, baseline 175 + 23 — consistent with the counts verified here; not re-run by this read-only lane.)

## Overall
**25/25 PASS. No blocking findings.** One non-blocking record correction: the 0x4029a0 exclusion's callee attribution (real dependency is the 0x402490 ctor delegation, not a direct 0x403990 call). All disclosures NON-BLOCKING with reasons above. No flips made by this lane.

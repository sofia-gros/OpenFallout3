# S2-RA-S003-NEXT29 lane status (independent re-audit, VM)

- Lane started 2026-12-05 11:43 JST. Re-audit of S003 slice NEXT29 (10 rows) at commit a2d8eedfa9662c727c6265d645e0fa3ada3ed6ee on PC worktree A:\Project\openfo3-s2-w01 (branch port/s2-w01, parent 3fd6cc9ab494436c2697da66162992d470870479).
- Implementation record read first: ~/workspace/openfallout3/S2-W3-S003-NEXT29-STATUS.md (lane W3). Start from it; binary arbitrates disagreements.
- Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 verified this lane: cca1519163124089e768cfe336c416a5 ✓.
- Scope: element-level audit of rows 0044b690, 0044b950, 0044bbd0, 0044be40, 0044bf00, 0044c060, 0044d910, 0044e380, 0044f2e0, 00444db0 (ledger-S003.tsv) vs committed crates/fo3_esm/src/tagged_holders.rs (+728). No edits to ledgers or code.
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp inline+quoted.

## Stages
- [x] Status file created; implementation record read; exe MD5 verified
- [x] Fetch committed code via git show (PC) + ledger rows — PC HEAD = a2d8eed ✓ (parent 3fd6cc9 ✓); diff = 728 added lines, 1 file (tagged_holders.rs); ledger rows read from ~/workspace/openfallout3/audit/chunks/ledger-S003.tsv
- [x] Own disassembly of all 10 rows (objdump of VM exe copy; dis1/dis_bbd0/dis_be40/dis_bf00/dis_c060/dis_e380/dis_f2e0/dis_4db0.txt in ~/workspace/openfallout3/step2-scratch-ra-next29/) + .rdata reads (strings, divisor)
- [x] Element-by-element comparison incl. all flagged points (below)
- [x] Per-row PASS/FAIL verdicts recorded below

## Verdicts — 10/10 PASS

| row | verdict | key elements verified against the binary |
|---|---|---|
| 0044b690 | PASS | cdecl; value arg pushed through to the remove callee (call 0x899cf0) with the fixed global object 0xf49bb8 as this; plain ret. Port carries the global registry as the remove seam, value passed through unchanged — seam shape matches the row exactly. |
| 0044b950 | PASS | Second arg tested first: zero → remove callee 0x899cf0 (same as sibling row) with first arg on the same global; non-zero → paired callee 0x880f70 with stack args (first, second) in that order. Port: second==0 → remove(first), else register(first, second). Seam shapes correct. |
| 0044bbd0 | PASS | Count = byte at +4; entries at +8; per non-null entry: attached at +0x14 non-null → vtable slot +0x10 with arg 1, then entry freed via memory manager; array at +8 freed unconditionally after the loop. FLAGGED POINT CONFIRMED: the ledger trace ends at the array free, but the binary continues — member at +0x10, when non-null, goes through the import check call on member+8, and only a zero return runs the member's vtable slot +0 with arg 1. The port includes this tail step (tail_check/tail_release seams) AFTER the entry releases, in binary order. |
| 0044be40 | PASS | FLAGGED POINT CONFIRMED: held at +4 non-zero → fixed release callee (class table +8), then stores +4=0, +0xc=0, +0x8=0 IN THAT ORDER (port: held, second_word, first_word); the je skips ALL three stores when held is zero (port test pins the skip). Flags bit 0 → memory-manager free on this; identity returned either way; ret 4. |
| 0044bf00 | PASS | Cast via __RTDynamicCast (0xf46040/0xf46254), null → return. FLAGGED POINTS CONFIRMED: (a) absent-source branch runs the FULL entry-table destroy callee 0x44bbd0 on own table + free + slot zeroed; (b) create-or-clear: own absent → 20-byte zeroed allocation (failed alloc is crash-equivalent later — seam returning the table is correct); own present → inline clear loop (attached vtable +0x10 arg 1, entry free, array free, slot +8 zeroed) with NO tail-member step — the port's inline clear matches, distinct from the destroy; (c) copy order flag byte (+5) → first dword (+0) → count byte (+4), exactly as ported. Count non-zero → item-array alloc callee with the count; per-pair item-copy callee (own in ecx, source pushed) in index order. |
| 0044c060 | PASS | Child at +4 non-null → destroy callee 0x44bbd0 then memory-manager free; slot +4 zeroed after (unconditionally). Port take/destroy/release matches final state and call order (slot visibility during destroy is not observable through the seams). |
| 0044d910 | PASS | Record stack arg advanced by 4 (part sub-object), stored back, tail-jmp to callee 0x45bab0 with context untouched. Port: callee(part, context) as the only action. |
| 0044e380 | PASS | Either arg null → false. Name at event+8 compared with repz cmpsb: 5 bytes vs "Open\0" at 0xdb379c and 6 bytes vs "Close\0" at 0xdbb710 (both read from .rdata this audit) — terminator-INCLUSIVE equality; port's exact &str equality is trace-equal under C-string modelling (no .get(idx) byte loop needed since the name arrives as a string value; a longer name with extra bytes after the terminator is the same string). Global byte 0x106da68 as explicit bool `manager_suppressed`; non-zero or false result → nothing more. Node via vtable +0x1d0; sound query true → manager play with node; false → process at +0x3c (read only on this path) → animation-get → animation vtable +0xd0 with (node,1,1,0,0) — port's play_animation(animation, node) seam carries the two variable args, the rest are call-site constants. Result returned either way. |
| 0044f2e0 | PASS | Flag = bit 7 of dword +4 (shr 7, test bit 0). Divisor read from .rdata at 0xdb8c48 = double 1000.0 ✓. Scale: fild value → fdiv double → fstps = ONE f32 rounding; port's f64 intermediate proven equal for ALL 65,536 inputs (exhaustive check this audit: exact-rational→f32 vs f64→f32, 0 differences). Global chain global→+0x1c→+0x30, null at either step keeps own value. FLAGGED FISTP POINT JUDGED: the conversion is fistpl with the control word forced to truncation (fnstcw / or $0xc00 / fldcw), storing a 32-bit int whose low 16 bits are taken. Port's `(product) as i32 as u16` truncates identically in range. Out-of-range/NaN (where fistp would store 0x80000000 but Rust saturates) is UNREACHABLE here: both factors are u16-bounded and non-negative, scale ≤ 65.535, product ≤ ~4,294,836 << i32::MAX — unlike NEXT28's cvttsd2si case, no input can leave the i32 range, so the port is trace-equal on the entire reachable domain. Unsigned clamps: minimum word +0x0e first, then maximum +0x10, each disabled by zero — port order and unsignedness match. |
| 00444db0 | PASS | Zeroed field range; buffer capacity word +0x194 = 0x800 ✓; used/extra words zero; memset 0x3fc = 1020 bytes over the data block at +0x1a8 ✓; flags +0x5a4..5a9 = false ×6, +0x5aa = true, +0x5ad/5ae = false ✓; FLAGGED ORDER CONFIRMED: create calls First (16 B, ctor arg 1) → stored +0; Second (16 B, ctor arg 1) → +0x164; group word +0x5b4 zeroed; shared capacity word +0x176 = 100 (overwriting the embedded member's initial 1, no observing call between) BEFORE Aux (8 B, no ctor arg) → +0x5b0; GlobalFirst (40 B) → global 0x10721b8; GlobalSecond (40 B) → global 0x107195c; late flag +0x5ab = false stored LAST. Every creation failure stores zero with the constructor skipped (cmp/je → xor eax,eax) — port's create seam returning u32 with failure-as-zero matches; globals carried as the two explicit &mut parameters in binary order. |

## Naming grep
728 added lines extracted from the commit diff: zero matches for decompiler identifiers (FUN_/DAT_/param_/EntryTableBB/SsArr/f3m_/_cls/__fastcall etc.) and zero canon addresses (no 0x literals of 5+ hex digits; the only hex literal is the value 0x800). CLEAN.

## Notes
- No FAILs; no element-level divergence found in any row. The implementation record's six binding notes were each independently re-derived from the binary and all hold.
- Audit scratch: ~/workspace/openfallout3/step2-scratch-ra-next29/ (diff.txt, added.txt, dis*.txt, dis.py).
- No ledgers or code edited by this lane.

## Flagged-tool-result notes
(none yet)

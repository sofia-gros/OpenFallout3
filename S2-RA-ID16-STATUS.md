# S2-RA-ID16 — STATUS (COMPLETE)

Independent adversarial re-audit of S2-MECH-ID16-DRAFT, VM-local commit **578f7f8** (branch `id16-draft`, base da77641). VM-only; owner's PC not touched. Draft clone's committed code not modified (mutations ran in a throwaway copy under step2-scratch-ra-id16/mutant/).
Binary re-verified: Fallout3.exe MD5 **cca1519163124089e768cfe336c416a5**. All disassembly below is my own (capstone, image base 0x400000; script + full output: `step2-scratch-ra-id16/audit.py`, `disasm.txt`). Three-way comparison (binary ↔ ledger trace ↔ draft code) for every row.

## Overall verdict: **PASS — 16/16 PASS**

## Grounding claims re-verified (task §2)
- **(a) 006e4030 DebugBreak — VERIFIED by my own import-directory walk.** IAT slot **0xd9b10c = KERNEL32.dll!DebugBreak** (import idx 50). The slot's static file content 0x00b447da is the ILT hint/name RVA, not a function address. Draft claim correct.
- **(b) 00acd640 immediate — VERIFIED; LEDGER ≠ BINARY, binary governs.** Binary: `mov eax, 0x116ee70; ret`. Ledger G072:348 says `RET &g_01202778` (0x1202778) — a twin-symbol value that does **not** match the body. Draft follows the binary (0x116ee70). **This row is the named ledger/binary disagreement.**
- **(c) Call-forward seams — VERIFIED.** Script 00518a70: `push ecx; call 0x5187a0; ret` — self passed as both this (ecx) and stack arg, called once, no return; draft exact. MagicCaster 006b0130: `push 0; call 0x6aff40; ret` — this in ecx, stack arg literal 0, callee's bool (al/eax) returned untouched; draft passes 0 and passes the bool through, test discriminates true/false. MiddleHighProcess 00754dc0: `mov ecx,[esp+4]; call 0x706310; ret 4` — the *argument object* becomes the callee's this, own this never used; draft takes only the argument and calls once. SpectatorPackage 007f1410: `call 0x5a6960; add ax,8; ret` — draft's `wrapping_add(8)` on u16 is exact (tests: 0xfff9→1, 0xffff→7). Note (non-blocking): the binary/ledger show a __cdecl free function with no this-setup; the draft hook additionally carries an identity object — seam scaffolding only, no computed element differs.
- **(d) Extents — VERIFIED / honest.** MiddleHighProcess indexed row: binary `[ecx+eax*4+0x1dc]`, and the pre-existing `MiddleHighProcessState` in ai_process.rs has an independently proven field at **0x218** (offset_of-tested), so 0x1dc..0x218 = 15 dwords is grounded, not invented; draft struct pins both offsets by offset_of tests. DebugText: binary `[ecx+eax*4+0x2284]`; extent genuinely not provable from the row — draft takes a slice and pins the base as named constant `DEBUG_TEXT_INDEXED_ARRAY_OFFSET = 0x2284` (asserted in test). Judged honest: no extent is claimed. Caveat: the constant is not itself applied inside `debug_text_indexed_value` (the caller supplies the slice starting at that base) — the index×4 load element is implemented and tested, the base is pinned as a constant only.
- **Globals zero-init — VERIFIED myself.** 0x107ba65, 0x108f280, 0x1091728 all sit in .data at offsets beyond the section's raw size (vsz 0x23579c vs rawsz 0x126800) → BSS, zero-initialised. Draft statics correct.
- **Second ledger twin-name (element trace still matches):** 008404f0's ledger row (G345:177) names FUN_00a75f20, but its element trace `RET *(p+0x40)` as u16 matches the binary at 008404f0 exactly (`mov ax,[ecx+0x40]; ret`). No element divergence.

## Per-row verdicts (binary evidence → draft)
| VA | Binary (mine) | Draft | Verdict |
|---|---|---|---|
| 00518a70 Script | push ecx; call 0x5187a0; ret | hook(self) once, no return | **PASS** |
| 006b0130 MagicCaster | push 0; call 0x6aff40; ret | hook(self, 0) -> bool passthrough | **PASS** |
| 006e4030 NiCullingProcess | call [0xd9b10c] (=KERNEL32.DebugBreak IAT); ret 4 | import hook once, arg unused, return passthrough (ledger's own RET form; DebugBreak itself returns void, eax-after-call unobservable) | **PASS** |
| 00754dc0 MiddleHighProcess | mov ecx,[esp+4]; call 0x706310; ret 4 | hook(argument) once | **PASS** |
| 007561e0 MiddleHighProcess | mov eax,[esp+4]; mov eax,[ecx+eax*4+0x1dc]; ret 4 | [i32;15] at 0x1dc, next field 0x218 pinned | **PASS** |
| 0076cec0 PlayerCharacter | mov al,[0x107ba65]; ret | BSS global byte getter | **PASS** |
| 007f1410 SpectatorPackage | call 0x5a6960; add ax,8; ret | hook() wrapping_add(8) on u16 | **PASS** (seam note in §c) |
| 00830d10 NiGeometryData | mov eax,[esp+4]; mov [0x108f280],eax; ret 4 | BSS global dword store | **PASS** |
| 008404f0 NiTriBasedGeomData | mov ax,[ecx+0x40]; ret | u16 field at +0x40, offset_of-pinned | **PASS** |
| 00871c90 NiDX9Renderer | mov eax,[0x1091728]; ret | BSS global dword getter | **PASS** |
| 00aa2eb0 LockFreeMap | mov eax,[esp+4]; mov edx,[esp+8]; ret 8 | i64 identity (both halves discriminated in test) | **PASS** |
| 00aa73d0 INISettingCollection | mov [ecx+0x108],ecx; mov al,1; ret 4 | self-pointer at +0x108, returns true, arg unused | **PASS** |
| 00acd640 NiPSysColorModifier | mov eax,0x116ee70; ret | returns literal 0x116ee70 (binary over ledger twin) | **PASS** |
| 00bd7cb0 BSGameSound | or dword [ecx+0x10],0x800; mov al,1; ret | flags \|= 0x800 at +0x10, returns true; test preserves other bits (0x1234→0x1a34) | **PASS** |
| 00bf9d30 DebugText | mov eax,[esp+4]; mov eax,[ecx+eax*4+0x2284]; ret 4 | slice index load + pinned 0x2284 constant, no extent claimed | **PASS** (caveat in §d) |
| 00c224c0 NiGPUProgramCache | lea eax,[ecx+0x28]; ret | &member at +0x28, pointer-diff tested = 0x28 | **PASS** |

Stack cleanup matches everywhere (ret / ret 4 / ret 8 exactly as in the binary column; seam hooks preserve the caller-visible effects).

## Tests (task §3) — reproduced by me
- My own run in a throwaway copy (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in my scratch): `cargo test --lib identified` → **17 passed / 0 failed** (script 2, combat 5, gamebryo_core 6, render 1, ui 3) — matches the lane's claim. Log: `step2-scratch-ra-id16/testrun.log`.
- Expected values are independent literals (offsets via offset_of/pointer-diff, 0x800, 0x116ee70, wrap cases), not derived from the implementation. No vacuous tests found.
- **Mutations bite (2/2):** (1) NiPSys constant 0x116ee70→0x116ee71 (code only) → `color_modifier_returns_binary_literal_address` FAILED. (2) BSGameSound bit 0x800→0x400 (code only) → `game_sound_sets_only_bit_0x800_and_returns_true` FAILED. Logs: `step2-scratch-ra-id16/mutation.log` + ui rerun.

## Warnings & blast radius (task §4)
- Warnings referencing the 5 touched files in the full build log: **0** (all warnings in the log are pre-existing, in untouched files/crates).
- Diff da77641..578f7f8 = exactly the 5 new modules + 5 one-line lib.rs registrations, 694 insertions / 0 deletions. Nothing else.

## Shared-helper rule (task §5)
No helper function is shared by ≥2 rows: each row has its own function and its own statics; the only repeated pattern is per-row distinct seam-hook parameters. Rule satisfied vacuously — nothing to cross-verify.

## Remaining-work checklist
- [x] Independent disassembly + import walk, 16/16 three-way compared
- [x] Test reproduction 17/17, 2 mutations both fail as required
- [x] Warning count 0 in touched files; blast radius confirmed
- [ ] Finisher: wire seam hooks to real callees when 0x5187a0 / 0x6aff40 / 0x706310 / 0x5a6960 rows land (draft's own follow-up, not a defect of these 16 rows)

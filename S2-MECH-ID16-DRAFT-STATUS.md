# S2-MECH-ID16-DRAFT — STATUS (COMPLETE)
VM-local only; no PC (owner gaming, PC ban in effect), no pushes, no ledger edits.
Exe: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 verified in-script.
Workdir: ~/workspace/openfallout3/step2-scratch-mech-id16-draft/work (git clone --local of vm-drafts/BASE, branch id16-draft, identity sofia-gros <sofiagros4@gmail.com>).
Execution-risk flag on one read-only grep exec result: noted; continued per governing authorization (brief + owner standing rule 2026-11-26). That grep was killed; nothing from it was used.

## Result
- Input reconciliation: ident_table.tsv IDENTIFIED 73 − hk*/bhk* 57 (HAVOKGET, done) = **16 rows exactly** (recounted in-script).
- Independent re-derivation: capstone disassembly of all 16 VAs (image base 0x400000 corrected after a first mis-based pass was caught and discarded); every body matched the ident skeleton exactly.
- **Implemented 16 / Held 0.**
- Draft commit (VM-local, branch id16-draft): **578f7f8** on top of BASE da77641.
- Files (new modules only + one-line lib.rs registrations):
  - crates/fo3_script/src/identified_forwards.rs — Script
  - crates/fo3_combat/src/identified_id16.rs — MagicCaster, MiddleHighProcess ×2, PlayerCharacter, SpectatorPackage
  - crates/fo3_gamebryo_core/src/identified_id16.rs — NiCullingProcess, NiGeometryData, NiTriBasedGeomData, LockFreeMap, NiPSysColorModifier, NiGPUProgramCache
  - crates/fo3_render/src/identified_id16.rs — NiDX9Renderer
  - crates/fo3_ui/src/identified_id16.rs — INISettingCollection, BSGameSound, DebugText
- Tests: in-crate `cargo test --lib identified` under flock (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch): **17 passed / 0 failed** (script 2, combat 5, gamebryo_core 6, render 1, ui 3). Standalone rustc --test -D warnings on all 5 new files: **17 passed / 0 failed, zero warnings**. Warnings in touched files: **0** (pre-existing warnings in other files untouched). Expected values are independent literals from the binary (offsets 0x40/0x108/0x10/0x28/0x1dc/0x218/0x2284, bit 0x800, address 0x116ee70, add-8 u16 wrap cases).

## Callee / seam notes (finisher-relevant)
- Call-forward rows (Script→0x5187a0, MagicCaster→0x6aff40 arg 0 + bool return, MiddleHighProcess→0x706310 on the argument object, SpectatorPackage→0x5a6960 then +8): callees are separate unimplemented ledger rows, so the call is a seam hook (`&mut dyn FnMut`) in the draft; the row's own elements (argument passing, constant 0, +8 wrap) are implemented and pinned. Wiring the real callees is follow-up work when those rows land.
- NiCullingProcess 006e4030: `call [0xd9b10c]` grounded by an import-directory walk as the **KERNEL32.DebugBreak IAT slot** (the slot's static file content 0xb447da is the ILT hint, not a function — consistent with the prior lane's observation). Modelled as a hook call (tests must not actually breakpoint); argument unused, return passes through.
- NiPSysColorModifier 00acd640: binary immediate **0x116ee70** is canon; the ledger canon symbol's &g_01202778 is a twin-symbol value and does not match the body.
- MiddleHighProcess indexed row: array extent grounded by the next proven field (0x1dc..0x218 = 15 dwords, matches MiddleHighProcessState layout in ai_process.rs). DebugText indexed row: extent not provable from the row, so the array is taken as a slice with the 0x2284 base offset as a named constant.
- Globals (PlayerCharacter byte 0x107ba65, NiGeometryData dword 0x108f280, NiDX9Renderer dword 0x1091728) modelled as zero-initialised statics (all three lie in the uninitialised part of .data) with a store seam for the writer-side rows / tests.

## Per-row table
| VA | owner | ledger:line | model |
|---|---|---|---|
| 00518a70 | Script | ledger-G041.tsv:14 | forward self to callee hook, once |
| 006b0130 | MagicCaster | ledger-S015.tsv:227 | callee hook with arg 0, bool passthrough |
| 006e4030 | NiCullingProcess | ledger-S017.tsv:107 | DebugBreak IAT hook, arg unused, return passthrough |
| 00754dc0 | MiddleHighProcess | ledger-G019.tsv:201 | forward argument object to callee hook |
| 007561e0 | MiddleHighProcess | ledger-G019.tsv:227 | indexed load [0x1dc + i*4], region struct |
| 0076cec0 | PlayerCharacter | ledger-G040.tsv:320 | global byte getter (static, zero-init) |
| 007f1410 | SpectatorPackage | ledger-G022.tsv:222 | callee u16 + 8 (wrapping) |
| 00830d10 | NiGeometryData | ledger-G041.tsv:62 | global dword store (static, zero-init) |
| 008404f0 | NiTriBasedGeomData | ledger-G345.tsv:177 | u16 field at +0x40 |
| 00871c90 | NiDX9Renderer | ledger-G040.tsv:115 | global dword getter (static, zero-init) |
| 00aa2eb0 | LockFreeMap<i64, NiPointer<BSTask>> | ledger-S021.tsv:51 | i64 identity |
| 00aa73d0 | INISettingCollection | ledger-S021.tsv:147 | store self pointer at +0x108, return true, arg unused |
| 00acd640 | NiPSysColorModifier | ledger-G072.tsv:348 | return constant 0x116ee70 |
| 00bd7cb0 | BSGameSound | ledger-S023.tsv:497 | flags at +0x10 \|= 0x800, return true |
| 00bf9d30 | DebugText | ledger-S024.tsv:377 | indexed load from array at +0x2284 (slice) |
| 00c224c0 | NiGPUProgramCache | ledger-G349.tsv:401 | member ref at +0x28 |

## Remaining-work checklist
- [x] 5 new modules + lib.rs registrations
- [x] Scoped tests under flock (17/17)
- [x] Warnings = 0 in touched files (in-crate check + standalone -D warnings)
- [x] Local commit 578f7f8 on branch id16-draft (no push)
- [ ] PC-window sync: copy the 10 changed files to the PC tree and re-verify there (file-level, per VM-draft protocol)
- [ ] Follow-up (separate rows): implement callees 0x5187a0 / 0x6aff40 / 0x706310 / 0x5a6960 and wire the seam hooks to them

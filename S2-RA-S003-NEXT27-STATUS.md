# S2-RA-S003-NEXT27 lane status (independent re-audit)

- Lane started 2026-12-05 11:18 JST. RA (re-audit) of S003 slice NEXT27, 10 rows.
- Scope: rows 00449ac0, 00449d80, 00450980, 00450b40, 00450b70, 00450ba0, 00450d00, 00450d70, 00450de0, 00450e10 (ledger-S003.tsv).
- Baseline: commit 6b0d64a334861782648036fd7aa4102465e2b92f on PC worktree A:\Project\openfo3-s2-w01 (branch port/s2-w01, parent 125d77d). One file changed: crates/fo3_esm/src/tagged_holders.rs (+699/−0).
- Implementation record read first: ~/workspace/openfallout3/S2-W3-S003-NEXT27-STATUS.md (Improvement #21 — start from it, do not re-derive).
- Binary arbiter: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — VERIFIED locally 2026-12-05.
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp inline+quoted. RA lane does NOT edit ledgers or code.
- Scratch: ~/workspace/openfallout3/ra-s003-next27-scratch/ (persistent disk, never /tmp).

## Stages
- [x] Fetch committed code via PC `git show` (binary-safe) + ledger rows — PC HEAD = 6b0d64a verified; diff = 699 added lines, tagged_holders.rs only; ledger rows extracted to scratch
- [x] Own objdump disassembly of all 10 rows from VM exe copy (scratch dis_*.txt)
- [x] Element-by-element comparison per row (binary arbitrated)
- [x] Flagged points judged explicitly (below)
- [x] Naming grep on added lines — ZERO matches (no FUN_/DAT_/unk_/param_, no canon addresses)
- [x] Per-row PASS/FAIL verdicts recorded below; report to parent

## Flagged-point judgements
- **00449ac0 eax return — CONFIRMED.** Binary: pushes second, first, lea(this+0x20), lea(this+0x124), call 0x449210, then `ret $0x8` with eax untouched. Port returns the seam's result untouched; seam args (directory@+0x124, filename@+0x20, first, second) in exact order. Ledger's void signature is wrong; binary wins, port follows binary.
- **00449d80 report seam — PRECEDENT APPLIES, non-blocking.** All three reports call the same diagnostics callee 0x887da0 (formats 0xdbb084/0xdbb044/0xdbb008); one caller-side seam with a three-variant payload invents no sink body. Kind gate: type byte at found+4, 0x29/0x55 kept, any other kind or a lookup miss clears the field, then exactly one report. Report id = post-remap id in all shapes (binary uses the local id slot). WithName name comes via the reference's vtable +0x130 name call (modelled as the name field); WithField uses dword at reference+0xc; Bare when reference absent.
- **00449d80 UB claim — VERIFIED TRUE, out of scope.** With the field set, the binary loads the reference argument and calls its file-context getter (0x455470, argument −1) with NO null check; the reference null test exists only in the report tail (0x449dd8). Field set + no reference = method call on a null this = binary UB. Out of match scope per the owner's 2026-12-05 UB ruling (c); the port passing context 0 there is acceptable and documented in the code.
- **00450980 — CONFIRMED.** Flag byte 0x106dbb4 compared before all field stores; stores in binary order +4=0, +5=4, +6=0, +7=0, +8=0, dword+0xc=0, +0x10..+0x13=0, dword+0x14=0 (+9..+0xb untouched). One-time init: flds value0, flag=1 stored, fstps slot0, then values 1..4 stored in order — flag sits between loading and storing value 0, exactly as the port places it. Constants re-read from the exe image by this lane: 0xf4a6a0=1000.0, 0xf4a694=2.0, 0xf4a688=1.0, 0xf4a67c=0.5, 0xf4a670=0.0; landed KARMA_SCALE_TABLE = [1000.0, 2.0, 1.0, 0.5, 0.0] matches.
- **00450b70/00450ba0 raw-base model — CONFIRMED.** Binary reads only: argument null test, dword at +0x1c null test, +0x90 wrap-to-zero test (add then je), receiver = base+0x90+0x18 as callee this. Port's raw-base model (0 = absent) + wrapping_add checks + receiver computation match element-for-element. b70 passes the object itself and returns the callee's eax; ba0 passes (owner, key, first float, second float) — the binary pushes the two floats in reverse so argument order is preserved, matching the port. Callees are distinct in the binary (0x5ac410 vs 0x5ac810); port keeps distinct seams.
- **00450d00/00450d70 — CONFIRMED.** Both test only bit 8 of the flags argument (d70's ledger signature (int flags, int unused) explains its ret 8; the port's i32 & 8 matches). Five calls in order at offsets +4..+8, count 1 each, on the global stream object. Distinct callees verified: int = 0x6db460, short = 0x6db490; the port keeps distinct seam closures. Short-field expected bytes independently recomputed from the trace: five overlapping [0xab,0xcd] writes at offsets 4..8 leave bytes[4..10] = [0xab,0xab,0xab,0xab,0xab,0xcd] — the implementation was not fitted; the trace reading is correct.
- **00450de0/00450e10 — CONFIRMED.** Flag = bit 3 of the dword at context+0x17 ((dword >> 3) & 1), computed identically in both rows; port carries it as an explicit bool per the landed actor_flags context-block precedent. Save: callee 0x6e1830 (context as this) with (this+4, 20, 0) — the write seam carries the block and the extra argument 0, length 20 fixed by the row. Load: callee 0x6e0750 with (this+4, 20). Distinct callees, port distinct seams.

## Verdicts
| row | verdict | notes |
|---|---|---|
| 00449ac0 | PASS | eax passthrough + seam arg order verified from binary |
| 00449d80 | PASS | report-seam precedent applies; UB case verified and out of scope per ruling (c) |
| 00450980 | PASS | byte+5=4, store order, flag placement, image constants all re-verified |
| 00450b40 | PASS | global flag gate; clear → tail call to member (this+0x18) with argument unchanged |
| 00450b70 | PASS | three gates + receiver + result passthrough match |
| 00450ba0 | PASS | three gates + (owner, key, float, float) order match |
| 00450d00 | PASS | flags & 8; five int reads, offsets +4..+8, count 1, callee 0x6db460 |
| 00450d70 | PASS | flags & 8; five short reads, callee 0x6db490 (distinct); expected bytes recomputed |
| 00450de0 | PASS | bool flag; write seam (block, 20 fixed, extra 0), callee 0x6e1830 |
| 00450e10 | PASS | bool flag; read seam (block, 20 fixed), callee 0x6e0750 |

**Result: 10/10 PASS, no FAIL elements.** No ledgers or code edited by this lane.

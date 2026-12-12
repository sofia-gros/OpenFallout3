# S2-RA-F3BLK-CA-45 status — independent re-audit of CA-45 (25 Setting initializers)

- Lane: S2-RA-F3BLK-CA-45, read-only audit, NO ledger/code edits, NO flips. Done 2026-12-05.
- Target commit VERIFIED on PC A:\Project\openfo3-s2-w05: HEAD = 382927e32ff9886e49e8fab94f97b3bfabd496f8, parent 60fc822 (CA-44), tree clean, diff = 2 files (lib.rs, setting_collection.rs), 300 insertions / 5 deletions. Removed lines = only the header-count lines, [fn(); 1100], registered_count 1100, and the lib.rs export line (replaced by FORTY_FIFTH-including version).
- Exe: VM copy playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED.
- Scratch: step2-scratch-ra-ca45/ (audit.py/audit_out.txt, verify_code.py, pc/ fetched commit files).

## VERDICT: PASS — 25/25 rows

Per-row (ledger line, true VA, chain VA = +0x20, object [push before call edx], thunk [push before call 0xc00d1f = atexit], name byte-exact from exe .rdata via object name-pointer, bits from object +4; ALL rows: vtable 0x00db3a94, thunk disasm = `mov ecx, <obj>` / `jmp 0x00403170` thunk_ok=True, 28-insn initializer, ONE distinct normalized signature across all 25, calls = [0x00403080, edx (collection vtable+4), 0x00c00d1f], instruction at chain VA = `mov dword ptr [esp+0xc], 0` on all 25):

| line | true VA | object | thunk | name | bits | verdict |
|---|---|---|---|---|---|---|
| 1103 | 0x00cb9eb0 | 0x00f617fc | 0x00d8f020 | fPersuasionMinDispostion | 0x40a00000 | PASS |
| 1104 | 0x00cb9f10 | 0x00f61808 | 0x00d8f030 | fPersuasionMaxDisposition | 0x42480000 | PASS |
| 1105 | 0x00cb9f70 | 0x00f61814 | 0x00d8f040 | fPersuasionBaseValueShape | 0x41680000 | PASS |
| 1106 | 0x00cb9fd0 | 0x00f61820 | 0x00d8f050 | fPersuasionBaseValueMinDispostion | 0x3ecccccd | PASS |
| 1107 | 0x00cba030 | 0x00f6182c | 0x00d8f060 | fPersuasionBaseValueMaxDisposition | 0x40a00000 | PASS |
| 1108 | 0x00cba090 | 0x00f61838 | 0x00d8f070 | fPersuasionAccuracyMinDispostion | 0x3d4ccccd | PASS |
| 1109 | 0x00cba0f0 | 0x00f61844 | 0x00d8f080 | fPersuasionAccuracyMaxDisposition | 0x3f800000 | PASS |
| 1110 | 0x00cba150 | 0x00f61850 | 0x00d8f090 | fPersuasionAccuracyMinSelect | 0x00000000 | PASS |
| 1111 | 0x00cba1b0 | 0x00f6185c | 0x00d8f0a0 | fPersuasionAccuracyMaxSelect | 0x42c80000 | PASS |
| 1112 | 0x00cba210 | 0x00f61868 | 0x00d8f0b0 | fPersuasionBaseValueMinSelect | 0x00000000 | PASS |
| 1113 | 0x00cba270 | 0x00f61874 | 0x00d8f0c0 | fPersuasionBaseValueMaxSelect | 0x42c80000 | PASS |
| 1114 | 0x00cba2d0 | 0x00f61880 | 0x00d8f0d0 | fPersuasionMinSelect | 0x00000000 | PASS |
| 1115 | 0x00cba330 | 0x00f6188c | 0x00d8f0e0 | fPersuasionMaxSelect | 0x42c80000 | PASS |
| 1116 | 0x00cba390 | 0x00f61898 | 0x00d8f0f0 | iPersuasionBribeScale | 0x00000005 | PASS |
| 1117 | 0x00cba3f0 | 0x00f618a4 | 0x00d8f100 | iPersuasionBribeRefuse | 0x0000003c | PASS |
| 1118 | 0x00cba450 | 0x00f618b0 | 0x00d8f110 | iPersuasionBribeCrime | 0x0000005a | PASS |
| 1119 | 0x00cba4b0 | 0x00f618bc | 0x00d8f120 | iPersuasionDemandScale | 0x00000005 | PASS |
| 1120 | 0x00cba510 | 0x00f618c8 | 0x00d8f130 | iPersuasionDemandRefuse | 0x0000004b | PASS |
| 1121 | 0x00cba570 | 0x00f618d4 | 0x00d8f140 | fPersuasionMaxInput | 0x42c80000 | PASS |
| 1122 | 0x00cba5d0 | 0x00f618e0 | 0x00d8f150 | fPersuasionMinInput | 0x00000000 | PASS |
| 1123 | 0x00cba630 | 0x00f618ec | 0x00d8f160 | fPersuasionMinPercentCircle | 0x41c80000 | PASS |
| 1124 | 0x00cba690 | 0x00f618f8 | 0x00d8f170 | fRepairMin | 0x3f000000 | PASS |
| 1125 | 0x00cba6f0 | 0x00f61904 | 0x00d8f180 | fRepairMax | 0x40000000 | PASS |
| 1126 | 0x00cba750 | 0x00f61910 | 0x00d8f190 | fRepairScavengeMult | 0x3d4ccccd | PASS |
| 1127 | 0x00cba7b0 | 0x00f6191c | 0x00d8f1a0 | fRepairSkillBase | 0x40800000 | PASS |

- Type split COUNTED FROM EXE independently: 20 f32 (first byte 'f'=0x66) / 5 i32 ('i'=0x69) / 0 string-pointer — matches lane claim exactly.
- Misspellings: exe .rdata literally contains "Dispostion" on rows 1103, 1106, 1108; port code keeps it byte-exact (statics PERSUASION_MIN_DISPOSTION etc.). All 25 port (name, bits) == exe, in exe VA order.
- Aggregate: static GameSetting decl scan of committed files — CA-44 file = 1,100 entries; CA-45 file = 1,125; first 1,100 are an EXACT prefix; 1,125 distinct names; tail 25 == exe rows above. Counts in code: header 1,125 / 45 blocks, [fn(); 1125] with exactly 1,125 entries, registered_count()==1125, block-45 test expected table 25/25 == exe. PC-committed file content == lane VM tree modulo CRLF→LF conversion by ssh transport (SHA-256 equal after CR-strip: 512ff9d9…).
- fRepairSkillBase distinction CONFIRMED: settings.rs:75 `("fRepairSkillBase", 4.0)` sits in `const STATIC_FLOAT_DEFAULTS: &[(&str, f32)]` (settings.rs:24, a UiSettings value-default table, untouched by this commit) — NOT a Setting initializer. The row's initializer implementation is the new one in setting_collection.rs: static REPAIR_SKILL_BASE = GameSetting::new(0x4080_0000, "fRepairSkillBase") + initialize_setting_repair_skill_base() + FORTY_FIFTH_BLOCK_SETTINGS[24]. Correct one implemented.
- Shared seams re-verified (equivalence-judged NON-BLOCKING per chain precedent): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0], +4 = Register 0x00402ef0 (the edx call target in every initializer via manager [0x010701a8] vtable+4).
- 0x53-gate RE-VERIFIED for this slice: destructor 0x00403170 sets vtable 0x00db3a94, calls 0x00403080, unregister via vtable+8, resets vtable 0x00db389c, loads name ptr from object +8, and at 0x004031ce executes `cmp byte ptr [esi], 0x53` ('S') gating the string-free call 0x0086ba60. This slice's name first bytes are only {'f','i'} — NO name starts with 0x53, so the cleanup branch is never taken for these 25 objects; gate claim holds.
- Naming grep on the 300 added diff lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns (0x00…… / 0x0………) — clean.
- Frontier for CA-46 CONFIRMED in exe: line 1128 true VA 0x00cba810, fRepairSkillMax, object 0x00f61928, bits 0x41100000, thunk 0x00d8f1b0 — matches lane's recorded frontier; not implemented in this commit.
- No discrepancies found anywhere; lane's candidate table, counts, and test expectation all reproduce independently. (Tests themselves were the implementation lane's run — 131/0 — not re-run by this read-only audit; all static/exe evidence behind them verified.)

# S2-TYPEFAMILY-GEN — STATUS (DONE 2026-12-06)

VM-only generation lane. No PC work. Generator + confirmation scripts in
~/workspace/openfallout3/step2-scratch-typefamily-gen/ (extract.py, gen_lib.py,
gen1..gen5.py, assemble.py, confirm.py — all re-runnable, deterministic;
pipeline order gen1→gen5→assemble→confirm).
Draft tree: ~/workspace/openfallout3/vm-drafts/typefamily-gen (branch
typefamily-gen, base da77641, local commits only).

## Row set
- GEN-CLEAR in typefamily.tsv: 166 rows.
- Excluded-for-overlap (6 rows — the brief said 7 but its own per-bundle
  counts B005:1+B007:1+B008:1+B009:1+B011:2 sum to 6, and the TSV contains
  exactly these 6):
  - ledger-G266.tsv:3 (B005, SET-2STORE)
  - ledger-G041.tsv:427 (B007, FWD-CALL1)
  - ledger-G072.tsv:308 (B008, SET-FLOAD)
  - ledger-G269.tsv:3 (B009, SET-CONDSTORE)
  - ledger-G041.tsv:370 (B011, INIT-CALLSTORE)
  - ledger-G041.tsv:371 (B011, INIT-CALLSTORE)
- Generation set = 160 rows.

## Method
- Generator derives each row's semantics from the ledger canon_trace plus
  concrete operands (offsets/immediates/call targets) disassembled from the
  canon binary (objdump of Fallout3.exe v1.7.0.3, VM copy md5-verified
  against the RA reference copy).
- Confirmation (confirm.py) is an independent re-derivation: fresh objdump
  per row + its own trace parsing, diffed against the landed Rust sources.
  Result: **146/146 generated rows PASS confirmation** (see below for the
  14 rows held before landing — they are NOT in the tree).

## Held rows (14) — trace↔binary disagreement or unparseable plumbing
All held for the same class of reason: the ledger trace's stated callee
does not equal the binary's actual call target (binary is canon; a forced
fit is forbidden), except S013:612 (same class in SET-SUBSTORE):
- ledger-S013.tsv:612 — trace callee 0xb97ed0 != binary target 0xb0db20
- ledger-G267.tsv:3, ledger-G272.tsv:2, ledger-G275.tsv:2, ledger-G284.tsv:2
  — trace callee 0xd21a60 != binary target 0x9a1770 (all four P2-shape rows
  of the 0x9a1770 register family; their G027/G030 siblings whose traces
  name 0x9a1770 generated fine)
- ledger-G297.tsv:3 — trace callee 0xcfdbe0 != binary 0x9985d0
- ledger-G345.tsv:10 — trace callee 0xaa10f0 != binary 0x89e890
- ledger-G345.tsv:317 — trace callee (method named in trace) != binary 0x6cde00
- ledger-G351.tsv:360 — trace callee 0xe29620 != binary 0xa987c0
- ledger-G061.tsv:435, ledger-G062.tsv:69, ledger-G068.tsv:176,
  ledger-G072.tsv:357, ledger-G073.tsv:72 — WRAP W2 rows whose trace
  call-1 callee VA != binary call target (0x838320 / 0xac75b0 / 0x853d50 /
  0xac6040 / 0xac1f90 respectively)

## Per-family generated / confirmed / held
| family | generated+confirmed | held |
|---|---:|---:|
| FWD-CALL1 | 32 | 8 |
| WRAP-2CALL | 25 | 5 |
| INIT-CALLSTORE | 12 | 0 |
| VTJUMP-DISPATCH | 13 | 0 |
| INIT-STORE | 11 | 0 |
| DTOR-SCALARDEL-A | 11 | 0 |
| WRAP-CMPVCALL | 7 | 0 |
| SET-2STORE | 6 | 0 |
| SET-CONDSTORE | 6 | 0 |
| SET-MULTICOPY | 6 | 0 |
| SET-CLAMPSUB | 5 | 0 |
| PRED-EQRET | 5 | 0 |
| SET-FLOAD | 4 | 0 |
| SET-SUBSTORE | 3 | 1 |
| **TOTAL** | **146** | **14** |

146 + 14 held + 6 excluded-overlap = 166 GEN-CLEAR accounted for.

## Landed rows (exact ledger:line list)
### DTOR-SCALARDEL-A (11)
ledger-G022.tsv:311, ledger-G022.tsv:80, ledger-S003.tsv:443, ledger-S004.tsv:622, ledger-S005.tsv:8, ledger-S009.tsv:447, ledger-S015.tsv:69, ledger-S023.tsv:293, ledger-S023.tsv:404, ledger-S023.tsv:503, ledger-S024.tsv:247

### FWD-CALL1 (32)
ledger-G014.tsv:49, ledger-G014.tsv:50, ledger-G027.tsv:346, ledger-G030.tsv:18, ledger-G033.tsv:318, ledger-G041.tsv:230, ledger-G041.tsv:246, ledger-G041.tsv:26, ledger-G041.tsv:320, ledger-G041.tsv:422, ledger-G041.tsv:424, ledger-G041.tsv:434, ledger-G041.tsv:435, ledger-G041.tsv:436, ledger-G041.tsv:51, ledger-G041.tsv:52, ledger-G041.tsv:59, ledger-G041.tsv:60, ledger-G041.tsv:95, ledger-G041.tsv:96, ledger-G041.tsv:98, ledger-G069.tsv:16, ledger-G345.tsv:252, ledger-S002.tsv:291, ledger-S005.tsv:342, ledger-S013.tsv:533, ledger-S016.tsv:218, ledger-S017.tsv:216, ledger-S017.tsv:217, ledger-S017.tsv:219, ledger-S019.tsv:103, ledger-S020.tsv:185

### INIT-CALLSTORE (12)
ledger-G041.tsv:174, ledger-G041.tsv:175, ledger-G041.tsv:176, ledger-G041.tsv:177, ledger-G041.tsv:179, ledger-G041.tsv:183, ledger-G041.tsv:184, ledger-G041.tsv:372, ledger-G041.tsv:373, ledger-G041.tsv:374, ledger-G041.tsv:375, ledger-G041.tsv:376

### INIT-STORE (11)
ledger-G011.tsv:242, ledger-G022.tsv:270, ledger-G022.tsv:285, ledger-G031.tsv:51, ledger-G069.tsv:228, ledger-G350.tsv:193, ledger-G350.tsv:39, ledger-S010.tsv:109, ledger-S010.tsv:176, ledger-S012.tsv:173, ledger-S012.tsv:187

### PRED-EQRET (5)
ledger-G018.tsv:122, ledger-G021.tsv:321, ledger-G022.tsv:17, ledger-G042.tsv:141, ledger-S013.tsv:40

### SET-2STORE (6)
ledger-G262.tsv:4, ledger-G263.tsv:12, ledger-G265.tsv:3, ledger-G272.tsv:3, ledger-G275.tsv:3, ledger-G278.tsv:4

### SET-CLAMPSUB (5)
ledger-G007.tsv:149, ledger-G062.tsv:206, ledger-G345.tsv:367, ledger-G346.tsv:115, ledger-G346.tsv:42

### SET-CONDSTORE (6)
ledger-G261.tsv:5, ledger-G264.tsv:3, ledger-G267.tsv:2, ledger-G267.tsv:4, ledger-G268.tsv:4, ledger-G284.tsv:5

### SET-FLOAD (4)
ledger-G072.tsv:273, ledger-G072.tsv:276, ledger-G072.tsv:280, ledger-G072.tsv:311

### SET-MULTICOPY (6)
ledger-G041.tsv:360, ledger-G041.tsv:362, ledger-G041.tsv:363, ledger-G041.tsv:364, ledger-G041.tsv:365, ledger-G041.tsv:369

### SET-SUBSTORE (3)
ledger-S013.tsv:611, ledger-S013.tsv:614, ledger-S013.tsv:617

### VTJUMP-DISPATCH (13)
ledger-G020.tsv:49, ledger-G020.tsv:81, ledger-G021.tsv:315, ledger-G021.tsv:316, ledger-G027.tsv:6, ledger-G027.tsv:7, ledger-S017.tsv:355, ledger-S017.tsv:376, ledger-S017.tsv:385, ledger-S017.tsv:451, ledger-S017.tsv:498, ledger-S017.tsv:539, ledger-S017.tsv:585

### WRAP-2CALL (25)
ledger-G015.tsv:153, ledger-G016.tsv:360, ledger-G016.tsv:37, ledger-G016.tsv:371, ledger-G016.tsv:41, ledger-G016.tsv:45, ledger-G016.tsv:57, ledger-G032.tsv:395, ledger-G041.tsv:213, ledger-G041.tsv:224, ledger-G061.tsv:429, ledger-G067.tsv:207, ledger-G067.tsv:212, ledger-G068.tsv:222, ledger-G072.tsv:230, ledger-G349.tsv:174, ledger-S014.tsv:185, ledger-S014.tsv:187, ledger-S014.tsv:189, ledger-S014.tsv:191, ledger-S014.tsv:193, ledger-S014.tsv:233, ledger-S014.tsv:305, ledger-S014.tsv:378, ledger-S021.tsv:204

### WRAP-CMPVCALL (7)
ledger-G041.tsv:426, ledger-G041.tsv:429, ledger-G041.tsv:430, ledger-G041.tsv:431, ledger-G041.tsv:432, ledger-G041.tsv:433, ledger-G345.tsv:97

## Modules landed
- fo3_gamebryo_core: clamp_setters.rs, equality_predicates.rs,
  indirect_float_setters.rs, init_store_ctors.rs, init_store_ctors_more.rs,
  global_triple_copy.rs, global_subtract_notify.rs,
  registration_init_stores.rs, guarded_dispatch.rs, guarded_dispatch_more.rs,
  scalar_deleting_dtors.rs, heap_block_guards.rs, forwarding_calls.rs,
  forwarding_calls_more.rs, two_call_wrappers.rs (all ≤400 lines,
  Japanese doc comments, no decompiler identifiers — grep-verified)
- fo3_physics: constraint_pair_init.rs

## Commits (branch typefamily-gen, base da77641, local only)
1dbd5c8 SET-CLAMPSUB / 9c2dc29 PRED-EQRET / d662289 SET-FLOAD /
4f6b0ef INIT-STORE / fa10902 SET-2STORE+SET-CONDSTORE / d914754 SET-MULTICOPY /
efec875 SET-SUBSTORE / ad4f5a7 INIT-CALLSTORE / ab4bad4 VTJUMP-DISPATCH /
67db004 DTOR-SCALARDEL-A / dcf8133 WRAP-CMPVCALL / b0e25ff FWD-CALL1 /
618760c WRAP-2CALL / 9c1bc98 module registration.

## Tests (VM, flock, CARGO_BUILD_JOBS=2, private target dir)
- cargo test -p fo3_gamebryo_core -p fo3_physics --lib:
  fo3_gamebryo_core 1142 passed / 0 failed; fo3_physics 52 passed / 0 failed.
- Warnings on touched files: 0 (remaining warnings in the run belong to
  pre-existing base files: fo3_esm, geometry.rs, stdcall_noops.rs, mopp/).
- Confirmation: confirm.py 146/146 PASS (independent re-derivation from
  fresh objdump + ledger trace vs landed sources).
- Note: during the run the sandbox hit transient "Disk quota exceeded"
  (os error 122) write failures on the build target dir twice and an
  lld bus error once; both cleared on retry with a fresh target dir name
  (step2-scratch-typefamily-gen/cargo-target). No code impact.
- These are DRAFTS: every landed row still needs independent RA + PC CK
  before any ledger flip, per the standing rule.

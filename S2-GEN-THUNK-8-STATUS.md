# S2-GEN-THUNK-8 STATUS — GEN family #3, slice 8 (FINAL: G-B rows 101–139 + G-B′)

Lane: S2-GEN-THUNK-8 (generation + implementation, PC, fo3_ui, ledger-S025,
canon f3blk_00c80000)
Scope: 40 rows — the final 39 G-B value-ctor rows (ledger lines 712–750,
ALL ctor 0x005752c0 = ValueSettingFamily::C per GEN-THUNK-7's mapping)
plus the single G-B′ row (ledger line 300, VA 0x00c8b9b0, ctor 0x00aa5c40).
After this slice: G-B + G-B′ = 140/140 rows implemented in-tree.
Baseline: worktree A:\Project\openfo3-s2-w30, branch port/s2-w30,
HEAD verified = fa190db26fe9f41c711e78d1cefc80842aab15a8 (GEN-THUNK-7),
git status clean (verified this lane via ssh-pc). Baseline tests:
fo3_ui 70 passed / 0 failed (GEN-THUNK-7 record at fa190db).
Exe: playercam-work/Fallout3.exe, MD5 re-verified this lane =
cca1519163124089e768cfe336c416a5 (matches required value).
RA-GEN-THUNK-7 status file checked: still at STARTED stage, no judgements
recorded yet — proceeding on GEN-THUNK-7's established mapping
(0x005752c0 = family C) and seams SEAM-GB1/2/3.
Method: generation from exe bytes only (capstone sweep of each body +
ctor bodies), never from ledger traces (defects D1/D2 honoured; all
strings byte-exact from .rdata).

## Stage
Stage: CANDIDATE TABLE DONE — extraction next.

## Candidate table (all 40 rows; verdict = ledger field 5, canonical
## ledger-S025.tsv; existing-impl = tree grep of the name in the current
## setting_collection.rs at fa190db + ledger port_location)
| # | ledger line | row VA | verdict (field 5) | name / value | existing implementation |
|---|---|---|---|---|---|
| 1 | 712 | 0x00c9d510 | 関数あるが中身が違う | sLUpperArm:HIT = '0.2, 0.5' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 2 | 713 | 0x00c9d530 | 関数あるが中身が違う | sSpine2:HIT = '0.5, 0.7' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 3 | 714 | 0x00c9d550 | 関数あるが中身が違う | sSpine1:HIT = '0.6, 0.8' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 4 | 715 | 0x00c9d570 | 関数あるが中身が違う | sBody:HIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 5 | 716 | 0x00c9d590 | 関数あるが中身が違う | sHead:HIT = '0.4, 0.6' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 6 | 717 | 0x00c9d5b0 | 関数あるが中身が違う | sHitSpot:QUADHIT = 'Bip01 Head' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 7 | 718 | 0x00c9d5d0 | 関数あるが中身が違う | sHitStart:QUADHIT = 'Bip01 Head' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 8 | 719 | 0x00c9d5f0 | 関数あるが中身が違う | sRCalf:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 9 | 720 | 0x00c9d610 | 関数あるが中身が違う | sRThigh:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 10 | 721 | 0x00c9d630 | 関数あるが中身が違う | sRForeArm:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 11 | 722 | 0x00c9d650 | 関数あるが中身が違う | sRUpperArm:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 12 | 723 | 0x00c9d670 | 関数あるが中身が違う | sLCalf:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 13 | 724 | 0x00c9d690 | 関数あるが中身が違う | sLThigh:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 14 | 725 | 0x00c9d6b0 | 関数あるが中身が違う | sLForeArm:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 15 | 726 | 0x00c9d6d0 | 関数あるが中身が違う | sLUpperArm:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 16 | 727 | 0x00c9d6f0 | 関数あるが中身が違う | sSpine2:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 17 | 728 | 0x00c9d710 | 関数あるが中身が違う | sSpine1:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 18 | 729 | 0x00c9d730 | 関数あるが中身が違う | sBody:QUADHIT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 19 | 730 | 0x00c9d750 | 関数あるが中身が違う | sHead:QUADHIT = '0.3, 0.9' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 20 | 731 | 0x00c9d770 | 関数あるが中身が違う | sHead:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 21 | 732 | 0x00c9d790 | 関数あるが中身が違う | sBody:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 22 | 733 | 0x00c9d7b0 | 関数あるが中身が違う | sSpine1:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 23 | 734 | 0x00c9d7d0 | 関数あるが中身が違う | sSpine2:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 24 | 735 | 0x00c9d7f0 | 関数あるが中身が違う | sLUpperArm:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 25 | 736 | 0x00c9d810 | 関数あるが中身が違う | sLForeArm:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 26 | 737 | 0x00c9d830 | 関数あるが中身が違う | sLHand:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 27 | 738 | 0x00c9d850 | 関数あるが中身が違う | sLThigh:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 28 | 739 | 0x00c9d870 | 関数あるが中身が違う | sLCalf:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 29 | 740 | 0x00c9d890 | 関数あるが中身が違う | sLFoot:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 30 | 741 | 0x00c9d8b0 | 関数あるが中身が違う | sRUpperArm:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 31 | 742 | 0x00c9d8d0 | 関数あるが中身が違う | sRForeArm:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 32 | 743 | 0x00c9d8f0 | 関数あるが中身が違う | sRHand:DEFAULT = '1.0f, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 33 | 744 | 0x00c9d910 | 関数あるが中身が違う | sRThigh:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 34 | 745 | 0x00c9d930 | 関数あるが中身が違う | sRCalf:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 35 | 746 | 0x00c9d950 | 関数あるが中身が違う | sRFoot:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 36 | 747 | 0x00c9d970 | 関数あるが中身が違う | sTail:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 37 | 748 | 0x00c9d990 | 関数あるが中身が違う | sShield:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 38 | 749 | 0x00c9d9b0 | 関数あるが中身が違う | sQuiver:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 39 | 750 | 0x00c9d9d0 | 関数あるが中身が違う | sPonyTail:DEFAULT = '1.0, 1.0' | absent in setting_collection.rs; ini_registry.rs tables (per ledger port_location) |
| 40 | 300 | 0x00c8b9b0 | 関数がない未実装 | (no name — MessageHandler object, flag byte 1) = '1' | absent (port_location -) |

No row is 合格 — no exclusions. The 39 differing rows' ini_registry.rs
static-table entries are INI file data (a separate concern, GEN-THUNK-7
precedent) and are NOT deleted; the generated runtime construction +
registration replaces the differing implementation. The G-B′ row is
fresh (未実装, port_location '-'). Fresh vs replaced: 1 fresh / 39 replaced.

## G-B′ ctor semantics (from exe bytes, this lane)
Body 0x00c8b9b0 (7 insns, matches prep §2 exactly): push 1; mov ecx,
0x0106e594; call 0x00aa5c40; push 0x00d87d20; call 0x00c00d1f; pop ecx; ret.
Constant arg verified = 1.
Ctor 0x00aa5c40 (thiscall, ret 4): call base ctor 0x0086c3e0 (writes base
vtable 0x00e27ebc at [this+0]); mov byte [this+4] = arg (1); mov [this+0]
= 0x00e89930 (derived vtable); mov [0x0116d6c4], this (global current-
object pointer — direct store, NOT a collection Register); return this.
RTTI at the derived vtable: type name '.?AVMessageHandler@@', base
'.?AVBSCoreMessage@@' (from the complete-object locators). So the object
is a message-handler singleton: no name, no value word, no Setting
collection — it does NOT fit the GameSetting machinery.
Atexit thunk 0x00d87d20: mov ecx, 0x0106e594; jmp dtor 0x00aa5c70. Dtor:
reset [this] to derived vtable; query a global table at 0x0116d5a0 via
0x005932b0 (out pair compared against (0x46, 0); on match call 0x00bcd140
on the table — a dispatcher-table removal); if [0x0116d6c4] == this,
clear it to 0; call base dtor 0x0086c3f0 (writes base vtable).
Port shape: closest established shape in this module — a dedicated
static object + initializer + exit-cleanup registration, mirroring the
value-setting initializer pattern but with its own tiny type.
NEW SEAM (named for the RA):
- SEAM-GBPRIME1: the message-handler object is modelled as its own
  static (flag byte at +4 = 1) with a module-global current-object
  pointer set by its initializer and cleared by its exit cleanup
  (canon ctor/dtor observable behaviour). The dtor's dispatcher-table
  query/removal against the global table (key pair (0x46, 0)) has no
  port counterpart table and is not modelled; vtable resets are not
  modelled (same class as SEAM-GB2).


## Stage
Stage: EXTRACTION + GENERATION DONE — build/test next.
Independent re-extraction (extract8.py, exe bytes only): 39 G-B rows
identical to GEN-THUNK-7's gb_all_rows[100:]; G-B' body/ctor/thunk
verified from bytes (arg = 1 confirmed).
Disjointness (mechanical, in generate8.py): the 39 names are disjoint
from the 622 names already in setting_collection.rs (522 G-A + 100 G-B)
and identifiers collide with nothing in the file; none of the 39 names
occurs anywhere in ledger-S026.tsv (w05's S026 set) — raw scan clean.
Generated file: insertions only apart from the 2 header count lines
(diff deletions = those 2 lines only). Naming grep
(FUN_/DAT_/Cls_/GlobalObjectO2): clean.
Independent verify (verify_sample8.py, separate code path) on 5 sampled
rows + the G-B' constant: 6/6 MATCH.
Generator self-check: re-run reproduces the final file byte-for-byte
(SHA-256 f39f42bf4fbbaf9da08736ecc5a80791f2d748f4463f5090705da03b04e233c5).

## Expected test count (stated BEFORE running)
Baseline fo3_ui = 70 passed / 0 failed at fa190db.
New slice-8 tests = 5 (round-trip, duplicate-diagnostic, byte-exact
string defaults incl. the "1.0f, 1.0" reading, family census completing
139 with per-family counts 82/11/46, G-B' message-handler lifecycle).
EXPECTED post-change: cargo test -p fo3_ui = 75 passed / 0 failed.

## COMMIT (local only, no push, no ledger flips)
e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d on branch port/s2-w30, parent =
fa190db26fe9f41c711e78d1cefc80842aab15a8 (GEN-THUNK-7, as required).
1 file changed, 550 insertions, 2 deletions (the 2 header count lines)
(crates/fo3_ui/src/setting_collection.rs only). Tree clean after commit.

## Build / test (PC, w30, CARGO_TARGET_DIR=A:\tmp\s2t-w30, CARGO_BUILD_JOBS=3)
Telemetry before: RAM 49.4% in use, GPU temp ~44 C, A: free 108 GB,
C: free 30.9 GB (both >= 30 GB floor, OK). No cargo/rustc running
against this worktree before the run or before committing.
File transferred by scp, SHA-256 verified identical both sides
(f39f42bf4fbbaf9da08736ecc5a80791f2d748f4463f5090705da03b04e233c5).
cargo check -p fo3_ui: exit 0. cargo test -p fo3_ui: lib 72 + 1 + 2 + 0
= 75 passed / 0 failed total = baseline 70 + 5 new slice-8 tests,
exactly the pre-stated expectation.

## Generation self-check
Generator re-run reproduces the final file byte-for-byte (cmp identical,
SHA-256 f39f42bf4fbbaf9da08736ecc5a80791f2d748f4463f5090705da03b04e233c5).
Independent verify (verify_sample8.py, separate code path) on 5 sampled
rows + the G-B' constant: 6/6 MATCH. Naming grep
(FUN_/DAT_/Cls_/GlobalObjectO2): clean.
Fresh vs replaced: 1 fresh (G-B', unimplemented), 39 replaced-differing
(their ini_registry.rs static-table entries remain as INI file data;
the generated runtime construction+registration is the replacement).

## Family closure
G-B (139) + G-B' (1) = 140/140 rows implemented in-tree after this
commit (VALUE_SETTINGS_SLICE7 100 + VALUE_SETTINGS_SLICE8 39 + the
message-handler row). Per-family totals: A 82 / B 11 / C 46.

## Full slice-8 row table (40 rows)
| # | ledger line | row VA | name | ctor | value |
|---|---|---|---|---|---|
| 1 | 712 | 0x00c9d510 | sLUpperArm:HIT | 0x005752c0 (C) | '0.2, 0.5' |
| 2 | 713 | 0x00c9d530 | sSpine2:HIT | 0x005752c0 (C) | '0.5, 0.7' |
| 3 | 714 | 0x00c9d550 | sSpine1:HIT | 0x005752c0 (C) | '0.6, 0.8' |
| 4 | 715 | 0x00c9d570 | sBody:HIT | 0x005752c0 (C) | '1.0, 1.0' |
| 5 | 716 | 0x00c9d590 | sHead:HIT | 0x005752c0 (C) | '0.4, 0.6' |
| 6 | 717 | 0x00c9d5b0 | sHitSpot:QUADHIT | 0x005752c0 (C) | 'Bip01 Head' |
| 7 | 718 | 0x00c9d5d0 | sHitStart:QUADHIT | 0x005752c0 (C) | 'Bip01 Head' |
| 8 | 719 | 0x00c9d5f0 | sRCalf:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 9 | 720 | 0x00c9d610 | sRThigh:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 10 | 721 | 0x00c9d630 | sRForeArm:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 11 | 722 | 0x00c9d650 | sRUpperArm:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 12 | 723 | 0x00c9d670 | sLCalf:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 13 | 724 | 0x00c9d690 | sLThigh:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 14 | 725 | 0x00c9d6b0 | sLForeArm:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 15 | 726 | 0x00c9d6d0 | sLUpperArm:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 16 | 727 | 0x00c9d6f0 | sSpine2:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 17 | 728 | 0x00c9d710 | sSpine1:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 18 | 729 | 0x00c9d730 | sBody:QUADHIT | 0x005752c0 (C) | '1.0, 1.0' |
| 19 | 730 | 0x00c9d750 | sHead:QUADHIT | 0x005752c0 (C) | '0.3, 0.9' |
| 20 | 731 | 0x00c9d770 | sHead:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 21 | 732 | 0x00c9d790 | sBody:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 22 | 733 | 0x00c9d7b0 | sSpine1:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 23 | 734 | 0x00c9d7d0 | sSpine2:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 24 | 735 | 0x00c9d7f0 | sLUpperArm:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 25 | 736 | 0x00c9d810 | sLForeArm:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 26 | 737 | 0x00c9d830 | sLHand:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 27 | 738 | 0x00c9d850 | sLThigh:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 28 | 739 | 0x00c9d870 | sLCalf:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 29 | 740 | 0x00c9d890 | sLFoot:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 30 | 741 | 0x00c9d8b0 | sRUpperArm:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 31 | 742 | 0x00c9d8d0 | sRForeArm:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 32 | 743 | 0x00c9d8f0 | sRHand:DEFAULT | 0x005752c0 (C) | '1.0f, 1.0' |
| 33 | 744 | 0x00c9d910 | sRThigh:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 34 | 745 | 0x00c9d930 | sRCalf:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 35 | 746 | 0x00c9d950 | sRFoot:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 36 | 747 | 0x00c9d970 | sTail:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 37 | 748 | 0x00c9d990 | sShield:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 38 | 749 | 0x00c9d9b0 | sQuiver:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 39 | 750 | 0x00c9d9d0 | sPonyTail:DEFAULT | 0x005752c0 (C) | '1.0, 1.0' |
| 40 | 300 | 0x00c8b9b0 | (message-handler object, no name) | 0x00aa5c40 (G-B') | flag byte 1 |

## Stage
Stage: COMPLETE (committed locally, no push, no ledger flips).

# S2-W3-F3BLK-CA-38 status — f3blk frontier, thirty-eighth slice (ledger-S026)

- Lane start: 2026-12-05 11:59 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-37 commit b990c1dcdd669f57a750fd88da660be5f5894580 (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier 0x00cb5ce0 fVATSGrenadeRangeMin, target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_EIGHTH_BLOCK_SETTINGS), header counts 925→950, blocks 37→38, +2 tests. Expected ledger-S026 lines 928–952.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane). Scripts/output: step2-scratch-ca38/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 117 passed / 0 failed (CA-37 baseline 115/0 + 2 new tests). A count of 115 = stale-binary signature, never accept.
- Base VERIFIED: PC HEAD == b990c1dcdd669f57a750fd88da660be5f5894580, branch port/s2-w05, tree clean (verified via ssh-pc.sh at lane start). Exe MD5 verified this lane.
- LEDGER-VA OFFSET OBSERVATION (this span): the CA chain's VA convention is the true function entry + 0x20 (the chain VAs point at the `mov dword ptr [esp+0xc], 0` instruction inside each initializer; the true entry is the SEH prologue `push -1` 0x20 bytes earlier, preceded by int3 padding — verified by full disassembly of row 1). The ledger FUN VAs equal the TRUE entries. Therefore on lines 928–952 the ledger-vs-chain offset is uniformly +0x20 (chain = ledger + 0x20), exactly as on CA-37's span — the offset HOLDS uniformly, including line 933. What breaks at line 933 is not the VA offset but the strides: two small non-Setting helper functions (true entries 0x00cb5ea0 / 0x00cb5ec0, fld/call 0xbff9a0, writing globals 0x1073250 / 0x107324c, no Setting ctor / Register / atexit) are interleaved between rows 5 and 6, so the initializer VA stride jumps 0xb0 there and the object stride jumps 0x54 (0x00f60fb0 → 0x00f61004). Row identity was pinned by object VA + atexit thunk in order (all 25 ledger objects/thunks match the exe rows in order), never by stride.
- FRONTIER VERIFIED in exe: chain VA 0x00cb5ce0 (true entry 0x00cb5cc0) fVATSGrenadeRangeMin, object 0x00f60f80, bits 0x43000000 (f32 128.0), thunk 0x00d8e530 — matches brief exactly.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [ ] PC transfer + commit — BLOCKED: PC TUNNEL DOWN. ssh-pc.sh succeeded once at 11:59 JST (base verify) and has failed with "proxy closed connection / Connection closed by UNKNOWN port 65535" on every attempt since ~12:05 JST (20+ retries over ~25 min, incl. after a runtime restart). Transfer + local commit could NOT be executed. READY-TO-COMMIT artifacts are staged on the VM: step2-scratch-ca38/tree_new/crates/fo3_ui/src/setting_collection.rs SHA-256 ec5fa311ead2c3f8127b254b5075333adae300bdb52c367c41b53ceb794e7f76, lib.rs SHA-256 e80d277b56ff819187ec0a34c99594aff7372562c12c9178f9d069c9c9b2e3cd. To finish when the tunnel recovers: (1) check PC process list for cargo/rustc against w05, (2) transfer both files with SHA-256 verification both sides, (3) commit locally on port/s2-w05 (no push), (4) record the hash here immediately.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir step2-scratch-ca38/target: FULL fo3_ui suite PASS — **117 passed, 0 failed** (114 unit incl. 2 new thirty-eighth-block tests and 950-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-37 was 115/0, +2 as expected — expectation stated BEFORE running).
- AGGREGATE VERIFICATION (before testing): first 925 entries of the new 950-entry aggregate are an EXACT prefix of the CA-37 base array, 950 distinct entries, tail = the 25 new block-38 initializer fns in exe VA order; 950 static definitions, all distinct, first 925 an exact prefix; added-lines grep (300 lines across both files) for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits (only hex literals are value-bit patterns).
- Base tree for generation: step2-scratch-ca37/tree_new (CA-37's generated tree), whose two target files' SHA-256 (setting_collection.rs acf5c4a48374…, lib.rs b08e44c1a721…) match EXACTLY the hashes CA-37 recorded as transferred to the PC and committed in b990c1d — so the generation base is byte-identical to w05 HEAD for both files.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature (from true entry); all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching BOTH the initializer push and the thunk mov ecx — 26/26 incl. frontier; all objects vtable 0x00db3a94. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). No modernization-layer / forwarding-thunk row in this span. No string-pointer rows. No row stopped.
- Type per row from exe: 23 f32 rows + TWO i32 rows (#7 iActorLuckSkillBase=-20, #10 iArmorBaseSkill=50).
- 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — none equals 0x53 ('S'), gate branch never taken for all 25 rows.
- Next frontier row: chain VA 0x00cb6690 (true entry 0x00cb6670, = ledger line 953 VA) fMoveSwimWalkAthleticsMult, object 0x00f610f4, bits 0x3ca3d70a (f32 0.02), thunk 0x00d8e6c0 — exe-verified this lane AND cross-checked against ledger line 953 (VA/object/thunk all match), NOT implemented.
- Ledger rows flipped: NONE (per brief).

## Pre-code candidate table (ledger-S026 lines 928–952, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; VA = chain convention = true entry + 0x20)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 928 | 0x00cb5ce0 | 0x00f60f80 | fVATSGrenadeRangeMin | 0x43000000 (f32 128.0) | 0x00d8e530 | 関数がない未実装 | absent |
| 2 | 929 | 0x00cb5d40 | 0x00f60f8c | fVATSGrenadeSkillFactor | 0x3ecccccd (f32 0.4) | 0x00d8e540 | 関数がない未実装 | absent |
| 3 | 930 | 0x00cb5da0 | 0x00f60f98 | fVATSRangeSpreadUncertainty | 0x3e4ccccd (f32 0.2) | 0x00d8e550 | 関数がない未実装 | absent |
| 4 | 931 | 0x00cb5e00 | 0x00f60fa4 | fCombatGrenadeBounceTimeMin | 0x3f000000 (f32 0.5) | 0x00d8e560 | 関数がない未実装 | absent |
| 5 | 932 | 0x00cb5e60 | 0x00f60fb0 | fCombatGrenadeBounceTimeMax | 0x40a00000 (f32 5.0) | 0x00d8e570 | 関数がない未実装 | absent |
| 6 | 933 | 0x00cb5f10 | 0x00f61004 | fBSUnitsPerFoot | 0x41b00000 (f32 22.0) | 0x00d8e580 | 関数がない未実装 | absent |
| 7 | 934 | 0x00cb5f70 | 0x00f61010 | iActorLuckSkillBase | 0xffffffec (i32 -20) | 0x00d8e590 | 関数がない未実装 | absent |
| 8 | 935 | 0x00cb5fd0 | 0x00f6101c | fActorLuckSkillMult | 0x3ecccccd (f32 0.4) | 0x00d8e5a0 | 関数がない未実装 | absent |
| 9 | 936 | 0x00cb6030 | 0x00f61028 | fArmorWeightLightMaxMod | 0x3f19999a (f32 0.6) | 0x00d8e5b0 | 関数がない未実装 | absent |
| 10 | 937 | 0x00cb6090 | 0x00f61034 | iArmorBaseSkill | 0x00000032 (i32 50) | 0x00d8e5c0 | 関数がない未実装 | absent |
| 11 | 938 | 0x00cb60f0 | 0x00f61040 | fActorWeaponDesirabilityDamageMult | 0x3f000000 (f32 0.5) | 0x00d8e5d0 | 関数がない未実装 | absent |
| 12 | 939 | 0x00cb6150 | 0x00f6104c | fActorWeaponDesirabilitySkillMult | 0x41200000 (f32 10.0) | 0x00d8e5e0 | 関数がない未実装 | absent |
| 13 | 940 | 0x00cb61b0 | 0x00f61058 | fActorArmorDesirabilityDamageMult | 0x3f000000 (f32 0.5) | 0x00d8e5f0 | 関数がない未実装 | absent |
| 14 | 941 | 0x00cb6210 | 0x00f61064 | fActorArmorDesirabilitySkillMult | 0x41200000 (f32 10.0) | 0x00d8e600 | 関数がない未実装 | absent |
| 15 | 942 | 0x00cb6270 | 0x00f61070 | fValueofItemForNoOwnership | 0x42340000 (f32 45.0) | 0x00d8e610 | 関数がない未実装 | absent |
| 16 | 943 | 0x00cb62d0 | 0x00f6107c | fMoveEncumEffect | 0x3ecccccd (f32 0.4) | 0x00d8e620 | 関数がない未実装 | absent |
| 17 | 944 | 0x00cb6330 | 0x00f61088 | fMoveEncumEffectNoWea | 0x3e99999a (f32 0.3) | 0x00d8e630 | 関数がない未実装 | absent |
| 18 | 945 | 0x00cb6390 | 0x00f61094 | fMoveRunMult | 0x40800000 (f32 4.0) | 0x00d8e640 | 関数がない未実装 | absent |
| 19 | 946 | 0x00cb63f0 | 0x00f610a0 | fMoveWeightMin | 0x00000000 (f32 0.0) | 0x00d8e650 | 関数がない未実装 | absent |
| 20 | 947 | 0x00cb6450 | 0x00f610ac | fMoveWeightMax | 0x43160000 (f32 150.0) | 0x00d8e660 | 関数がない未実装 | absent |
| 21 | 948 | 0x00cb64b0 | 0x00f610b8 | fMoveNoWeaponMult | 0x3f8ccccd (f32 1.1) | 0x00d8e670 | 関数がない未実装 | absent |
| 22 | 949 | 0x00cb6510 | 0x00f610c4 | fMoveSneakMult | 0x3f19999a (f32 0.6) | 0x00d8e680 | 関数がない未実装 | absent |
| 23 | 950 | 0x00cb6570 | 0x00f610d0 | fMoveBaseSpeed | 0x42aa0000 (f32 85.0) | 0x00d8e690 | 関数がない未実装 | absent |
| 24 | 951 | 0x00cb65d0 | 0x00f610dc | fMoveLegConditionMult | 0x3f666666 (f32 0.9) | 0x00d8e6a0 | 関数がない未実装 | absent |
| 25 | 952 | 0x00cb6630 | 0x00f610e8 | fMoveSwimWalkBase | 0x3f000000 (f32 0.5) | 0x00d8e6b0 | 関数がない未実装 | absent |

- "tree grep = absent" means absent from the target implementation file crates/fo3_ui/src/setting_collection.rs (verified per name this lane against the CA-37 committed tree, byte-identical to w05 HEAD for this file).
- Byte-exact names preserved as in the exe, including "fValueofItemForNoOwnership" (lowercase "of") and "fMoveEncumEffectNoWea" (truncated "NoWea") — never "corrected".

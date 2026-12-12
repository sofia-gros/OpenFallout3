# S2-GEN-THUNK-11-BESPOKE — Status

Lane: PC implementation, worktree A:\Project\openfo3-s2-w30, branch port/s2-w30.
Baseline HEAD: 30ef9dbb392dbc22d1f4d594197045ff9020c756 (GEN-THUNK-10) — VERIFIED via git log (30ef9db), tree clean. fo3_ui baseline 77/0 (per brief).
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 — VERIFIED.

## Scope (ledger-S025.tsv, canon src/f3staging/f3blk_00c80000_o2.cpp)
- Line 105: 0x00c85c80 — 関数あるが中身が違う — computed-default value-ctor registration.
- Line 578: 0x00c955d0 — 関数がない未実装 — call-and-store-AL flag init.
- Line 643: 0x00c99510 — 関数がない未実装 — 37-entry ActionDescriptor .parameters store chain. (Related DATA row line 816, データ差異, describes the table; not a work row.)

## Candidate check (tree grep on PC worktree, candidate11.ps1)
- Row 1: "uGridsToLoad" / "uExterior Cell Buffer" occur ONLY in fo3_ui/src/ini_registry.rs (INI static tables, lines 568/1085/1097) — no GameSetting, no registration. NOT implemented → proceed.
- Row 2: no model of the callee or the flag byte anywhere (callee's own row is ledger-S004 line 376, still 未実装). Absent → proceed.
- Row 3: "ActionDescriptor" / "ParameterList" / "Perk Owner" / "Calculate Weapon Damage" = 0 hits in all crates (fo3_esm PerkEntry is the ESM PERK record parser, unrelated). Absent → proceed.

## Exe analysis (all re-derived from the exe this lane)

### Row 1 — 0x00c85c80
Body (11 insns, .text): mov eax,[0x0106e9cc]; lea ecx,[eax+2]; imul ecx,eax; add ecx,1; push ecx; push 0x00db901c; mov ecx,0x0106cb6c; call 0x0043b7f0; push 0x00d86c50; call 0x00c00d1f; pop ecx; ret.
- Name string at 0x00db901c (.rdata), byte-exact: "uExterior Cell Buffer:General".
- Receiver object 0x0106cb6c (BSS, raw 12 bytes zero), ctor 0x0043b7f0 = ValueSettingFamily::A (established), thunk 0x00d86c50.
- Computation: signed 32-bit wrapping: result = (v + 2) * v + 1, v = dword at 0x0106e9cc, read live at body start; result pushed as the ctor value argument.
- Global identity: 0x0106e9cc = value slot (+0x04) of the setting object at 0x0106e9c8, whose own registration body at 0x00c8be50 is: push 5; push 0x00dc0b80; mov ecx,0x0106e9c8; call 0x0043b7f0; push 0x00d87d70; call 0x00c00d1f — name at 0x00dc0b80 = "uGridsToLoad:General", value 5. So the global is the uGridsToLoad setting's live value cell.
- Value at this init point — PROOF it is 0: (a) 0x0106e9cc lies in .data virtual range but beyond .data raw end VA 0x0106c800 → BSS, zero at load; (b) its only static-init writer is the ctor call inside 0x00c8be50 (xref scan for 0x0106e9c8: 0x00c8be58 in that body, 0x00d87d71 = its exit-cleanup thunk, plus two runtime functions 0x00439bea / 0x005212ab); (c) CRT initializer table (.rdata, contiguous pointer array): this row's pointer sits at VA 0x00d9ba28, the uGridsToLoad registration's pointer at VA 0x00d9c510 — this row runs 688 slots EARLIER. Hence at execution v = 0 and the registered default is (0+2)*0+1 = 1. (The ledger difference note's "= 36 at uGridsToLoad 5" describes the value the formula WOULD give after the other registration; it is not what canon computes at this point in the sequence.)
- SEAM (named for RA): SEAM-BESPOKE1-INIT-ORDER — the result depends on initializer ordering: the port must read its modelled live cell at the corresponding point (before the uGridsToLoad registration writes 5). The port models the cell (initial 0) and the computation, not a baked constant; the uGridsToLoad registration itself is another unit's row (not in S025, not yet in the tree) — when it lands it must write the cell through the modelled write path and preserve this ordering.

### Row 2 — 0x00c955d0
Body (3 insns): call 0x004b0c30; mov byte [0x010706ed], al; ret. No registration, no cleanup.
- Callee 0x004b0c30 (bool return; its own row = ledger-S004 line 376, 未実装): computes a capability bitmask byte at 0x010706ec (0; =1 if [0x0107079c]==1; |=2 if [0x01070738]==1; |=4 if [0x01070768]==1; if still 0 then =4), clamps dword [0x01070790] to 1 when not in {0,1,2}, clamps dword [0x010707b8] to 2 when not in {0,1,2}, sets float [0x010706fc] to 1.0f when it compares equal to 0.0f, sets float [0x010707a8] to 1.0f on the same compare — then BOTH exit paths execute mov al, cl with cl=1: the return value is unconditionally true (ledger trace tail: RET true — matches).
- Flag byte 0x010706ed: xref scan over the whole .text finds exactly ONE reference — this thunk's store. It sits immediately after the callee's bitmask byte 0x010706ec in the same BSS globals block owned by the callee's unit (f3blk_004a0000). It therefore belongs to another unit's state; per brief it is modelled in this module as a dedicated static + initializer (same treatment as the G-B' message-handler global).
- SEAM-BESPOKE2-CALLEE: the callee's side effects (bitmask byte, two clamps, two float fixes) belong to the callee's own S004 row and are NOT reproduced here; this row reproduces only the call's return value (unconditionally true → stored byte 1) and the store. When the S004 row lands, the initializer should call the real function and this seam closes.

### Row 3 — 0x00c99510
Body: push ebx/ebp/esi/edi; 74 dword stores; pop edi/esi/ebp/ebx; ret. No calls. The compiler loads each shared list's two dwords (count @+0, names pointer @+4) into registers and stores pairs into descriptor +0x04 / +0x08. Descriptor table at 0x00f5a5d0 (.data), 37 entries × 16 bytes: +0x00 name ptr, +0x04 parameter count, +0x08 parameter names ptr, +0x0c unknown word. Raw .data: every entry's parameters are (0, 0) before this init; unknown words are 0 except entry 21 = 1 and entry 27 = 2.
- 9 shared lists (0x00f5a57c + 8k), contents resolved byte-exact:
  L0 @0xf5a57c: ["Perk Owner"]
  L1 @0xf5a584: ["Perk Owner", "Weapon"]
  L2 @0xf5a58c: ["Perk Owner", "Weapon", "Target"]
  L3 @0xf5a594: ["Perk Owner", "Target"]
  L4 @0xf5a59c: ["Perk Owner", "Attacker"]
  L5 @0xf5a5a4: ["Perk Owner", "Attacker", "Attacker Weapon"]
  L6 @0xf5a5ac: ["Perk Owner", "Attacker", "Attackee"]
  L7 @0xf5a5b4: ["Perk Owner", "Item"]
  L8 @0xf5a5bc: ["Perk Owner", "Item"] (distinct list object, shares L7's names array pointer 0x00f5a56c)
- Wiring (entry → list), cross-checked store-by-store against the ledger trace (37/37 agree): 0:L2 1:L2 2:L2 3:L1 4:L8 5:L1 6:L5 7:L1 8:L2 9:L0 10:L0 11:L0 12:L0 13:L0 14:L3 15:L4 16:L6 17:L7 18:L0 19:L0 20:L0 21:L3 22:L0 23:L0 24:L0 25:L0 26:L0 27:L3 28:L0 29:L0 30:L0 31:L0 32:L0 33:L0 34:L1 35:L2 36:L2.
- Descriptor names (byte-exact, entry order): Calculate Weapon Damage / Calculate My Critical Hit Chance / Calculate My Critical Hit Damage / Calculate Weapon Attack AP Cost / Calculate Mine Explode Chance / Adjust Range Penalty / Adjust Limb Damage / Calculate Weapon Range / Calculate To Hit Chance / Adjust Experience Points / Adjust Gained Skill Points / Adjust Book Skill Points / Modify Recovered Health / Calculate Inventory AP Cost / Get Disposition / Get Should Attack / Get Should Assist / Calculate Buy Price / Get Bad Karma / Get Good Karma / Ignore Locked Terminal / Add Leveled List On Death / Get Max Carry Weight / Modify Addiction Chance / Modify Addiction Duration / Modify Positive Chem Duration / Adjust Drinking Radiation / Activate / Mysterious Stranger / Has Paralyzing Palm / Hacking Science Bonus / Ignore Running During Detection / Ignore Broken Lock / Has Concentrated Fire / Calculate Gun Spread / Player Kill AP Reward / Modify Enemy Critical Hit Chance. (These are the perk entry-point descriptors.)

## Implementation plan (setting_collection.rs, established shape)
- Row 1: modelled live cell for the uGridsToLoad value slot (Mutex<i32>, initial 0) + read/write accessors; pure computation fn (wrapping i32); initializer that computes from the live cell, builds the setting at runtime (Box::leak to &'static, since the value is not a compile-time constant), registers into family A and registers exit cleanup via the existing initialize_value_setting path.
- Row 2: dedicated flag static (Mutex<u8>, initial 0) + getter; modelled callee fn returning bool (unconditionally true, seam documented); initializer stores its byte.
- Row 3: parameter-list type + 9 statics; descriptor type + 37-entry static table (Mutex, names + unknown words as canon data, parameters initially None); wiring const in canon order; initializer assigns all 37; snapshot accessor.
- Tests: +5 (see status updates). Expected fo3_ui: 77 + 5 = 82 passing, 0 failing.

## Implementation (committed)
- Commit: 113755463af401684e5b00866352d5d887522e52 on port/s2-w30 (local only, no push). 1 file changed, 452 insertions: crates/fo3_ui/src/setting_collection.rs.
- Row 1 (0x00c85c80) IMPLEMENTED: GRIDS_TO_LOAD_VALUE live cell (Mutex<i32>, init 0) + grids_to_load_value()/write_grids_to_load_value(); exterior_cell_buffer_default() wrapping computation; initialize_value_setting_exterior_cell_buffer_general() reads the live cell, builds the setting at runtime (Box::leak), registers into ValueSettingFamily::A + exit cleanup. Seam SEAM-BESPOKE1-INIT-ORDER documented in code (canon proof: cell is 0 at this init point → registered default 1; formula yields 36 only if the cell already held 5).
- Row 2 (0x00c955d0) IMPLEMENTED: STARTUP_CAPABILITY_FLAG dedicated static (Mutex<u8>, init 0) + startup_capability_flag(); modelled callee run_startup_capability_query() -> bool (unconditionally true per exe); initialize_startup_capability_flag() stores its byte (=1). Seam SEAM-BESPOKE2-CALLEE documented (callee side effects belong to its S004 row).
- Row 3 (0x00c99510) IMPLEMENTED: PerkEntryPointParameterList + 9 shared-list statics (the two "Perk Owner"/"Item" lists are distinct statics with equal content, as in canon); PerkEntryPointDescriptor + 37-entry static table (names byte-exact, unknown words 1@21 / 2@27, parameters None until init); PERK_ENTRY_POINT_PARAMETER_WIRING const in canon order; initialize_perk_entry_point_descriptors(); perk_entry_point_descriptors() snapshot accessor.
- Tests: expected 77 + 5 = 82 total. Actual: cargo check -p fo3_ui exit 0; cargo test -p fo3_ui = lib 79 passed / 0 failed (baseline lib 74 + 5 new: bespoke1_computed_default_formula, bespoke1_registration_reads_live_cell, bespoke2_flag_store_from_query, bespoke3_descriptor_static_data, bespoke3_parameter_wiring_after_init — all ok, name-verified in a filtered run) + golden_formulas 1/0 + golden_real_data 2/0 = 82/0 total. MATCHES expectation.
- Telemetry before build: RAM 49.5% used, A: 107.9 GB free, C: 30.9 GB free (≥30 GB floor), GPU 44 C; no cargo/rustc processes running before commit.
- No ledger flips (per brief).

## S025 end-state statement
After this commit (1137554) together with BATCH-GEN-THUNK-10 (30ef9db), the only unflipped S025 scope rows are the 44 deferred G-D rows + the 103 adjudicated G-C rows + the DATA / port-only rows; all other scope rows (G-A 522, G-B 139, G-B' 1, G-E 2, bespoke 3) now have implementations in the tree.

## Stage
- DONE.

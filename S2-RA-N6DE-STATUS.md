# S2-RA-N6DE — Independent re-audit: N6-D (Magic, 7) + N6-E (Combat/package, 6) = 13 rows — COMPLETE

Independent checker — every body disassembled by this lane from the canon binary; impl records not trusted.
Canon: Fallout3.exe v1.7.0.3, md5 **cca1519163124089e768cfe336c416a5 VERIFIED** (local p12-3-scratch copy).
Own dumps: step2-scratch-ra-n6de/dis_<VA>.txt (objdump, Intel syntax, exact SPEC sizes).

## VERDICT: 13/13 PASS

| Row | VA | Owner | Verdict | Key binary evidence (this lane's dumps) |
|---|---|---|---|---|
| D-1 S015:345 | 006a0600 | AbsorbEffect | **PASS** | vt 0xe09bfc; pair call 0xb43510 args ([0x4c],[0x58]); checked release 0x58 + clear in-branch; 0x4c detach via parent [m+0x18]→tbl+0xe8, reload, release, clear; re-releases 0x58,0x54,0x50,0x4c no clears; tail call 0x6a2740 base. Port order identical. |
| D-2 S015:349 | 006a2740 | ActiveEffect | **PASS** | vt 0xe09cdc; walk: stop iff next==0 && value==0, else [value+0x24]=1, [value+0x18]=0, advance; destroy 0x6c8220 #1 if head≠0; reload: destroy #2 + manager free 0x86ba60 (mgr 0x1090a78) of head; tile 0xbd0390 query → 0xbd0140 → tail jmp 0xbd03b0. Port identical, incl. double destroy. |
| D-3 S015:418 | 006b3fa0 | MagicProjectile | **PASS** | vt 0xe0b52c / +0x18 0xe0b524; order: detach (comp [0x60]≠0 → 0x78bd00, mgr 0x107c0a0, handle [comp+0x28]) → name ([0x98]+0x18 string, len word +8, 0xffff→strlen of buffer +4; len>0 → resolve tbl+0x14 args (0,1) → remove 0x429640 with [0x106ca70]) → gated update ([0x106cdcc]+0x5a9==0 → 0x7665f0 arg 0) → teardown 0x764da0. Port identical; SPEC order wrong, impl right. |
| D-4 S015:424 | 006a9000 | MagicBallProjectile | **PASS** | vt 0xe0a88c / +0x18 0xe0a880; owner query tbl+0x2c on [0x8c] (null→0); cmp vs [0x107a104]; mismatch → x87: amount = rate [0xf62958] kept iff rate>0 / ==0 / unordered (fcom 0, test ah,0x5, jp), else 0; [0x1078750] −= amount. Port clamp `rate>0 \|\| is_nan` is value-identical in all cases incl. −0.0 and NaN-kept. Tile at +0xac: query→release→query→detach; payload [0xb8]: 0x6b21b0 + mgr free, slot cleared UNCONDITIONALLY; base 0x6b3fa0 last. Port identical. |
| D-5 S015:434 | 006b2a90 | MagicModelHitEffect | **PASS** | vt 0xe0b41c; model +0x30 detach+release+clear-in-branch; controller +0x34 release+clear; name +0x2c: ≠0 && [0]≠0 → 0x429640 (mgr [0x106ca70], args name,0,1), then owns byte [0x28]≠0 → **manager free 0x86ba60** (impl claim confirmed; ledger's different free entry refuted); +0x2c=0 unconditional; extra +0x38 mgr-freed UNCONDITIONALLY (even null) + cleared; re-releases +0x34 then +0x30; tail 0x6b1ea0. Port identical. |
| D-6 S015:483 | 006b8b20 | NonActorMagicCaster | **PASS** | vt 0xe0bf30, member tbl at +0x0c = 0xe0bedc; gate [0x106cdcc]+0x5a9==0 → resource [0x20]≠0 → 0x4f3150, then own 0x6b8990; unconditional member-base 0x6ad940 on this+0x0c; final store [0]=0xdb5760. Port identical. |
| D-7 G021:56 | 007c4610 | MissileProjectile | **PASS** | SEH + TLS-cookie prelude (fs:0, [0x106ab70]); vt 0xe1c4bc / +0x18 0xe1c4b4; flags [base+0x60] read with NO null check, (flags>>8)&1 gates; TLS resolve (fs:0x2c × [0x1179af4] block, +0x24c current / +0x248 paired, else [link 0x5c]+0x14 or 0) run TWICE; find via store tbl+0x9c with key [0x106e898]; found → release via [item+0x18] tbl+0xe8; tail = member hook 0x7cbe80 ONLY. **No call to 0x6b3fa0 anywhere in the body — SPEC's tail-base claim REFUTED, impl correct.** Port identical. |
| E-1 S019:309 | 00799bd0 | CombatPlanner | **PASS** | vt 0xe1a008; 0x7a9c90(this); 0x7a9e50(this+0x20c8); critsec 0x86caa0(this+0x20b8); base word 0xe19ff8 stored mid-body; critsec 0x86caa0(this+0x04). No conditionals. Port identical (4-byte stores). |
| E-2 S019:356 | 0079d110 | CombatGoal | **PASS** | vt 0xe1a538; embedded-list walks on heads +0x04 then +0x0c; final 0x6c8220 on +0x0c then +0x04. Port identical. |
| E-3 S019:186 | 007961d0 | CombatAction | **PASS** | vt 0xe19ccc; walks +0x14, +0x04, +0x0c, +0x1c; finals 0x6c8220 in order +0x1c, +0x14, +0x0c, +0x04 (register-verified: edi=+0x1c, ebp=+0x0c, saved slots = +0x14/+0x04). Port identical. |
| E-4 S019:348 | 0079c890 | CombatCoverMap | **PASS** | vt 0xe1a280; scan buckets [0x08] under size [0x04] (unsigned), first non-null = iterator state (fall-through null); drain = do-while on state word, value slot zeroed per call, iterator 0x89a5d0, non-null yield → element 0x79c520 + mgr free; **then** base 0x6bd950; ref member +0x10: inner call ([m+0x18] tbl+0xe8) then reload + checked decref at +4, release on zero, **slot never cleared**; tail 0x79c260. Port identical — SPEC's unordered call set superseded by binary order, impl correct. |
| E-5 S020:303 | 007b5e70 | CombatTargetMap | **PASS** | vt 0xe1b018; same scan/drain (iterator 0x89a5d0, element 0x7b5c50, mgr free); base 0x6bd950; tail 0x7b5b80; no ref member. Port identical. |
| E-6 G022:247 | 007f2b00 | SpectatorPackage | **PASS** | vt 0xe1f924; member +0xb0 pass 1: inner call via [m+0x18] tbl+0xe8 when non-null, reload, checked decref at +4 + release on zero, **slot cleared only inside the reload-non-null branch** (binary je at 7f2b64 skips the clear when the reload is null — port reproduces this exactly); pass 2: reload, decref + release, NO clear; member hook 0x7f2900 on this+0xa0; **TESPackage base 0x5a84f0 last, ecx=esi (offset 0, this unchanged)** at 7f2bb5. Port identical; double-decref claim CONFIRMED. |

## Provenance
- N6-D: `git diff 6a0fa42..34af909` = exactly lib.rs +1 (`pub mod magic_dtors;`) + new magic_dtors.rs 2435 lines (+2436). Blobs: lib.rs 726e9bb, magic_dtors.rs 3123b11. VM scratch copy content-identical to the committed file (byte-diff empty; hash delta is line-ending only).
- N6-E: `git diff 4ea0db8..fed70c0` = exactly lib.rs +2 (blank + `pub mod combat_package_dtors;`) + new combat_package_dtors.rs 1579 lines (+1581). Blobs: combat_package_dtors.rs d429523 (VM copy hash-identical), lib.rs 2123ea6. Snapshot also contains N6-B's tes_small_form_dtors.rs (RA-N6BC-passed) — not re-audited except the Spectator→TESPackage site below.
- Decompiler-identifier grep (FUN_/DAT_/param_/LAB_/unaff_) over both added modules: **0 hits**.

## Blast radius (per-site, from this lane's dumps)
- ActiveEffect base (0x6a2740): sole in-slice derived site AbsorbEffect calls it last (6a072f) on the same object — body audited once, matches both roles. PASS.
- MagicProjectile base (0x6b3fa0): derived site MagicBallProjectile calls it last (6a90e2) after its unconditional payload-slot clear — matches. MissileProjectile has NO base site (see D-7). PASS.
- Embedded-list walk: instruction-identical at all 6 sites (Goal 79d152/79d1a0; Action 796218/796270/7962c0/796310): free head value (mgr) → splice node value/next into head (next stored before value) → zero node next → 0x6c8220(node) → free node; else zero head value; loop on head value non-null. Port helper reproduces it once, used at all 6. PASS.
- Map scan/drain: instruction-identical at CoverMap and TargetMap modulo the element-dtor address (79c520 vs 7b5c50) and SEH state. PASS.
- TESPackage base from SpectatorPackage: ecx=esi, offset 0, this unchanged, last call; port calls the real destroy_tes_package on the offset-0 base sub-object with the caller's globals/hooks. PASS.

## Claims arbitration summary
All impl-lane claims CONFIRMED from my own disassembly: Missile no-base-call + TLS prelude; Ball global write with x87 clamp incl. NaN kept (SPEC "no global writes" refuted); MagicProjectile call order + 0xffff-sentinel strlen; ActiveEffect double list destroy + head mgr-free; HitEffect mgr-entry free + trailing re-releases + final teardown; Spectator double decref (pass-1 clear / pass-2 no clear) + base at offset 0 last; CoverMap order drain → 0x6bd950 → ref steps (no clear) → tail hook; map do-while drain with per-call value zeroing and first-non-null-bucket initial state; embedded-list walk identical at 6 sites.

## UB dispositions — both judged VALID
- Missile base member [0x1c] dereferenced (7c4645) with no null check in canon: a null base member has no defined result → outside the match universe; port documents the caller guarantee and does not exercise it. I concur — no test pin can exist for a state canon leaves undefined.
- ActiveEffect walk: when a node's next≠0 but value==0, canon writes [0+0x24] unconditionally (6a275e–6a2763) → undefined result; same disposition. I concur.

## Test-pin gate + independent re-runs
- Test counts in code: magic_dtors.rs 29 #[test], combat_package_dtors.rs 24 #[test] — match impl claims.
- Every conditional is exercised in an observable non-no-op state (walk mark/stop/single/multi, both destroys + head free, tile query true/false and ball double-query combinations, checked releases in null/nonzero/zero branches for every slot, gate set/clear, sentinel vs stored length incl. zero, ball owner null/equal/mismatch × positive/negative/NaN rate, payload present/absent, missile flag clear/set × paired/link-null/find-null/found, map scan null-bucket skip / zero size / null yield / state termination, list value-null-with-next no-op pins, spectator slot-cleared + second-pass-observes-null pin, cover slot-never-cleared by construction). Only the two UB states above are unexercised, validly.
- Independent re-runs by this lane (PC, git archive to file → extract → mtimes reset → private CARGO_TARGET_DIR, stale-binary guard applied): **N6-D snapshot core 872 passed / 0 failed**; **N6-E snapshot core 902 passed / 0 failed**. Both match impl-reported numbers exactly.

## Ledger state
All 13 rows re-checked at their stated ledger lines (audit/chunks/ledger-*.tsv, VA-anchored): field 5 == 関数がない未実装 for all 13. Nothing flipped by this lane.

## Notes
- No port code, ledger, or STEP2-STATUS.md edited. PC scratch snapshots left under A:\tmp\ra-n6de-d / ra-n6de-e (outside project trees).
- No FAIL items; no follow-up needed for these 13 rows.

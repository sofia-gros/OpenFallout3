# S2-RA-F3BLK-CA-52 status — READ-ONLY re-audit of F3BLK-CA slice 52

- Lane: S2-RA-F3BLK-CA-52, VM-side read-only re-audit. Start 2026-12-05 14:06 JST. READ-ONLY: no code/ledger edits, no commits. Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca-52/.

## Commit / fetch proof
- PC HEAD == 58b3cb8aff2fcee599ae16dab0c4d018162d625b; `git log -1 --format=%P` == 9b3c3e31ce92c201c4f18338661746d2a1b59046 (CA-51, parent CONFIRMED); tree clean (empty porcelain).
- `git diff --stat parent..commit` = exactly 2 files (crates/fo3_ui/src/lib.rs, crates/fo3_ui/src/setting_collection.rs), 300 insertions / 5 deletions — matches lane claim.
- Fetched via per-file `git show` over ssh-pc.sh, CRLF-normalized SHA-256: setting_collection.rs (52) 0d58ecf23ebea5bfde5601088f80b8fd4b81f99bb2341a98db4a3cf19f506cd4 and lib.rs (52) e3c9b626a3f5a24fc6dd9d33231d995594302f76ca78a9b38a2b6b46bb10fc81 — both equal the lane's recorded PC-side hashes. Parent files match the CA-51 RA record (setting_collection.rs 3bff8e206cccc79825e9653d73983caece9d41bc0be0b9491c4d0a784d364e07, lib.rs 8cacc935c11bc26d8bf5c96a0dd8fce76cbd29c27a503b154a645b4489aabf9f).
- lib.rs diff = ONLY the export-list line gaining `FIFTY_SECOND_BLOCK_SETTINGS` (verified by direct lib51↔lib52 diff; the line is long, the sole change is that token). setting_collection.rs removed lines (5) = only count lines (header doc 1,275/51 blocks, export-list re-wrap, `[fn(); 1275]`, `registered_count(), 1275`) — insertions otherwise pure.

## Exe audit (independent; exe arbitrates)
- VM exe MD5 re-verified: cca1519163124089e768cfe336c416a5.
- All 25 initializers (ledger true entries 0x00cbe050…0x00cbe950): ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; chain instruction at entry+0x20 present (chain_ok all True).
- Per row: object VA from initializer push == thunk `mov ecx` (thunk_ok all True; thunk jmp target 0x00403170); 12-byte record vtable word == 0x00db3a94 for all 25; name string read from .rdata via record @+8, byte-exact vs committed entry for all 25; value bits @+4 byte-exact for all 25. No stride-computed VAs used.
- No string-pointer row this slice: no row's bits are an .rdata pointer (all bits are plain f32/i32 values; first bytes are only {f, i}).
- Excluded forwarding thunk 0x00ca74f0: NOT among the 25 thunks (thunks run 0x00d8fb10…0x00d8fc90), and zero hits in added code lines.
- Skeleton seams (RA-settled, spot re-verified only): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register), 0x00402ba0]; destructor 0x00403170 gate instruction at 0x004031ce = `cmp byte ptr [esi], 0x53` present.
- Frontier spot-check (not implemented, for CA-53): ledger line 1303 true entry 0x00cbe9b0, fZKeyMaxForceScaleHigh, object 0x00f6215c, bits 0x3f800000, thunk 0x00d8fca0, vtable 0x00db3a94 — matches lane's frontier note.

## RA type split (counted from exe evidence, independently)
- **19 f32 + 6 i32 + 0 string-pointer** — IDENTICAL to the lane's claimed split. No prose-split error this slice.
  - i32 (6): iXPRewardKillOpponent (0x14=20), iXPRewardPickLock (0xa=10), iXPRewardHackComputer (0xa=10), iXPRewardDiscoverMapMarker (0xa=10), iXPRewardDiscoverSecretArea (0xa=10), iDialogueDispositionFriendValue (0x32=50).
  - f32 (19): the remaining f-prefixed rows.
  - string-pointer (0): none.

## Prefix / totals / gate
- CA-51 prefix: the 1,275 statics of the parent commit are byte-identical (parsed static list equality) to the first 1,275 of the CA-52 file; distinct names in CA-52 file = 1,300 (no duplicates).
- Totals: statics = 1,300; `initializers: [fn(); 1300]` with 1,300 entries; `registered_count(), 1300` expectation present; header counts 1,300 / 52 blocks. Matches lane claim.
- 0x53 gate judgement: tail first bytes are only {f, i} — NO row name starts with 'S' (0x53) and none starts with lowercase 's' either, so the destructor gate at 0x004031ce does not fire for any of the 25 rows; no gate-related defect. PASS.
- Namesake watch: 2 of the 25 names appear in fo3_ui settings.rs — iXPRewardPickLock and iXPRewardHackComputer, both in STATIC_INT_DEFAULTS with value 10, matching their exe bits (0xa). Per CA-45/46/50 precedent a value-table namesake does NOT make the initializer row a duplicate; both rows are judged by the exe and PASS. No other namesake among the 25.
- Test block: fifty_second_block test's 25 (name, bits) pairs all match exe rows.

## Naming grep over added lines (300)
- FUN_ / DAT_ / Cls_ / GlobalObjectO2: ZERO hits. Canon-address patterns (0x00…… / 0x0………) in added lines: ZERO hits. ca74f0: ZERO hits. Shape matches predecessors' accepted form.

## Per-row verdicts (ledger line — name — verdict)
1278 fGameplayImpulseMultClutter PASS · 1279 fGameplayImpulseMinMass PASS · 1280 fGameplayImpulseMultDebrisLarge PASS · 1281 fExplosionShudderPowerMin PASS · 1282 fExplosionShudderDurationX PASS · 1283 fExplosionShudderDurationY PASS · 1284 fExplosionShudderIntensityX PASS · 1285 fExplosionShudderIntensityY PASS · 1286 fExplosionShudderFrequencyX PASS · 1287 fExplosionShudderFrequencyY PASS · 1288 fRadiationReevaluationRate PASS · 1289 fRadiationAccumulationRate PASS · 1290 fRadiationDecayRate PASS · 1291 fSwimRadiationDamageMult PASS · 1292 fWadeRadiationDamageMult PASS · 1293 iXPRewardKillOpponent PASS · 1294 iXPRewardPickLock PASS (STATIC_INT_DEFAULTS namesake, exe-judged) · 1295 iXPRewardHackComputer PASS (STATIC_INT_DEFAULTS namesake, exe-judged) · 1296 iXPRewardDiscoverMapMarker PASS · 1297 iXPRewardDiscoverSecretArea PASS · 1298 iDialogueDispositionFriendValue PASS · 1299 fZKeySpringDamping PASS · 1300 fZKeySpringElasticity PASS · 1301 fZKeyObjectDamping PASS · 1302 fZKeyMaxForce PASS

## OVERALL VERDICT: PASS — 25/25 rows. RA split 19 f32 + 6 i32 + 0 string-pointer confirms the lane claim exactly. No defects found.

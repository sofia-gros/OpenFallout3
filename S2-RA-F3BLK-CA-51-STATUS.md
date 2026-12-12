# S2-RA-F3BLK-CA-51 status — READ-ONLY re-audit of F3BLK-CA slice 51

- Lane: S2-RA-F3BLK-CA-51, VM-side read-only re-audit. Start 2026-12-05 14:04 JST. READ-ONLY: no code/ledger edits, no commits. Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca-51/.
- Scope: ledger-S026 lines 1253–1277 (25 rows), commit 9b3c3e31ce92c201c4f18338661746d2a1b59046, parent 9a40e5c32628a50cd5568d2bbcd38e4796b081f0 (CA-50), PC A:\Project\openfo3-s2-w05 (port/s2-w05).

## Commit / fetch proof
- PC HEAD == 9b3c3e31ce92c201c4f18338661746d2a1b59046; `git log -1 --format=%P` == 9a40e5c32628a50cd5568d2bbcd38e4796b081f0 (parent CONFIRMED); tree clean.
- `git diff --stat parent..commit` = exactly 2 files (crates/fo3_ui/src/lib.rs, crates/fo3_ui/src/setting_collection.rs), 300 insertions / 5 deletions — matches lane claim.
- Fetched via per-file `git show` over ssh-pc.sh, CRLF-normalized SHA-256: setting_collection.rs (51) 3bff8e206cccc79825e9653d73983caece9d41bc0be0b9491c4d0a784d364e07 and lib.rs (51) 8cacc935c11bc26d8bf5c96a0dd8fce76cbd29c27a503b154a645b4489aabf9f — both equal the lane's recorded PC-side hashes. Parent files match the CA-50 record (setting_collection.rs bc243df1ba864b01afb1c3f43fe14d64df36075ef62a4ea9c30abee852f6b5fa, lib.rs 08c98bf25bf6d61c27fad921e8c57cd5a6a4e420a43270a910788090b6102ba4).
- lib.rs diff = ONLY the export-list line gaining `FIFTY_FIRST_BLOCK_SETTINGS` (verified by direct lib50↔lib51 diff). setting_collection.rs removed lines = only count lines (header doc 1,250/50 blocks, `[fn(); 1250]`, `registered_count(), 1250`) + the export-list line re-wrap inside setting_collection.rs — insertions otherwise pure.

## Exe audit (independent; exe arbitrates)
- VM exe MD5 re-verified: cca1519163124089e768cfe336c416a5.
- All 25 initializers (ledger true entries 0x00cbd6f0…0x00cbdff0): ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; chain instruction at entry+0x20 present (chain_ok all True).
- Per row: object VA from initializer push == thunk `mov ecx` (thunk_ok all True; thunk jmp target 0x00403170); 12-byte record vtable word == 0x00db3a94 for all 25; name string read from .rdata via record @+8, byte-exact vs committed entry for all 25; value bits @+4 byte-exact for all 25. No stride-computed VAs used.
- String row VERIFIED from exe: line 1267 sExplosionSplashParticles, object 0x00f61fac, value bits 0x00df04dc ARE the .rdata pointer; bytes at 0x00df04dc = `Effects\ExplosionSplash.NIF` (27 bytes, NUL-terminated) — byte-exact vs committed entry (code value 0x00df_04dc).
- Excluded forwarding thunk 0x00ca74f0: NOT among the 25 thunks (thunks run 0x00d8f980…0x00d8fb00), and zero hits in added code lines.
- Skeleton seams (RA-settled, spot re-verified only): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register), 0x00402ba0]; destructor 0x00403170 gate instruction at 0x004031ce = `cmp byte ptr [esi], 0x53` present.
- Frontier spot-check (not implemented, for CA-52): ledger line 1278 true entry 0x00cbe050, fGameplayImpulseMultClutter, object 0x00f62030, bits 0x3f800000, thunk 0x00d8fb10, vtable 0x00db3a94 — matches lane's frontier note.

## RA type split (counted from exe evidence, independently)
- **18 f32 + 6 i32 + 1 string-pointer** — IDENTICAL to the lane's claimed split. No prose-split error this slice (contrast CA-42/CA-49).
  - i32 (6): iRemoveExcessDeadTotalActorCount (0x14), iRemoveExcessDeadComplexCount (0x3), iRemoveExcessDeadComplexTotalActorCount (0x14), iMerchantRespawnDay1 (0x0), iMerchantRespawnDay2 (0x3), iNumExplosionDecalCDPoint (0xfa).
  - string-pointer (1): sExplosionSplashParticles (0x00df04dc → `Effects\ExplosionSplash.NIF`).
  - f32 (18): the remaining f-prefixed rows.

## Prefix / totals / gate
- CA-50 prefix: the 1,250 statics of the parent commit are byte-identical (parsed static list equality) to the first 1,250 of the CA-51 file; distinct names in CA-51 file = 1,275 (no duplicates).
- Totals: statics = 1,275; `initializers: [fn(); 1275]` with 1,275 entries; `registered_count(), 1275` expectation present; header counts 1,275 / 51 blocks. Matches lane claim.
- 0x53 gate judgement: tail first bytes are only {f, i, s} — NO row name starts with 'S' (0x53). The single s-row, sExplosionSplashParticles, starts with lowercase 's' = 0x73 ≠ 0x53, so the destructor gate at 0x004031ce does NOT fire for it; no gate-related defect. PASS.
- Namesake watch: none of the 25 names appears in fo3_ui settings.rs STATIC_FLOAT_DEFAULTS; sampled names (incl. the string row) occur ONLY inside setting_collection.rs (static, doc comment, test pair) per `git grep` at the commit. No namesake-duplicate issue; rows judged by the exe regardless.
- Test block: fifty_first_block test's 25 (name, bits) pairs all match exe rows.

## Naming grep over added lines (300)
- FUN_ / DAT_ / Cls_ / GlobalObjectO2: ZERO hits. Canon-address patterns (0x00…… / 0x0………) in added lines: ZERO hits. ca74f0: ZERO hits. Shape matches predecessors' accepted form.

## Per-row verdicts (ledger line — name — verdict)
1253 iRemoveExcessDeadTotalActorCount PASS · 1254 fRemoveExcessComplexDeadTime PASS · 1255 iRemoveExcessDeadComplexCount PASS · 1256 iRemoveExcessDeadComplexTotalActorCount PASS · 1257 fActorAnimZAdjust PASS · 1258 fDeathSoundMaxDistance PASS · 1259 iMerchantRespawnDay1 PASS · 1260 iMerchantRespawnDay2 PASS · 1261 fExplosionForceKnockdownMinimum PASS · 1262 fExplosionForceClutterUpBias PASS · 1263 fExplosionForceMultLinear PASS · 1264 fExplosionForceMultAngular PASS · 1265 fExplosionLOSBuffer PASS · 1266 fExplosionImageSpaceSwapPower PASS · 1267 sExplosionSplashParticles PASS (string-pointer, bits = .rdata ptr 0x00df04dc, target bytes exact) · 1268 fExplosionSplashRadius PASS · 1269 fExplosionMaxImpulse PASS · 1270 fExplosionLOSBufferDistance PASS · 1271 fExplosionWaterRadiusRatio PASS · 1272 fExplosionSourceRefMult PASS · 1273 iNumExplosionDecalCDPoint PASS · 1274 fGameplayImpulseScale PASS · 1275 fGameplayImpulseMultTrap PASS · 1276 fGameplayImpulseMultBiped PASS · 1277 fGameplayImpulseMultProp PASS

## OVERALL VERDICT: PASS — 25/25 rows. RA split 18 f32 + 6 i32 + 1 string-pointer confirms the lane claim exactly. No defects found.

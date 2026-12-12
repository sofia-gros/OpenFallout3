# S2-RA-CMDVEC — STATUS: COMPLETE — OVERALL VERDICT: **FAIL**

- Lane: Independent re-audit of CMDINIT (34, ledger-S028) + VECINIT (21, ledger-G041) draft, commit 009a1a97ec98b073ab037b1d4b20428687068ad8, port/s2-w123, crates/fo3_ui/src/startup_registrations.rs.
- Method: Everything re-derived from the canon binary on the VM (Fallout3.exe MD5 re-verified by my own script: cca1519163124089e768cfe336c416a5 ✓). VA lists taken from the ledgers only (grep for the shared callees), operands only from my own capstone disassembly. Scratch: ~/workspace/openfallout3/step2-scratch-ra-cmdvec/ (ra_extract.py, ra_disasm.json, ra_compare.py, ra_rows.json).
- PC test reproduction is the CK's job, not this lane's. No PC/SSH was attempted by this lane (coordinator update 2026-12-06 08:35 noted; PC-side items are marked PARKED-PC-DOWN below).
- Audited implementation copy: step2-scratch-mech-cmdvec-draft/startup_registrations.rs, SHA-256 6f42bb7d91db4ae2a79b926569702eeaa11e2c8cfb0ce883f69077964abff26e — identical to the hash the draft lane recorded for the committed file. Direct git verification of the commit on the PC worktree: PARKED-PC-DOWN.

## Headline finding (why FAIL)

The draft's "checked virtual release" destructor 0x00424aa0 is mis-modelled. My disassembly:

```
00424aa0 push esi; mov esi,[ecx]; test esi,esi; je ret
00424aa7 lea eax,[esi+4]; push eax; call dword ptr [0x00d9b064]
00424ab1 test eax,eax; jne ret
00424ab5 mov edx,[esi]; mov eax,[edx+4]; mov ecx,esi; pop esi; jmp eax
```

The import at 0x00d9b064 is identified from the binary's own IAT (parsed independently; neighbours are coherent: 0x00d9b060 SetEndOfFile, 0x00d9b068 InterlockedIncrement, 0x00d9b06c InterlockedCompareExchange): **KERNEL32!InterlockedDecrement**. So the canon behaviour is: decrement the dword at **pointee+4**; call the virtual release at vtable+4 **only if the decrement reaches 0**. This is a reference-count release (Gamebryo-style refcount at +4), not a pass/fail "validity check".

The model (PointerReleaseKind::CheckedVirtual) instead releases **every** non-null pointee unconditionally and never decrements anything. Divergences (demonstrated by a Python semantic simulation of canon vs model, step2-scratch-ra-cmdvec session log):
- count at +4 = 2 (or any ≥2): canon decrements to 1, **no release**; model releases. Game-visible: object destroyed early / double-release downstream.
- count = 0: canon decrements to −1, **no release**; model releases.
- count = 1: release event coincides, but canon still writes the decremented 0 back to pointee+4; the model leaves its count field untouched — the decrement is 0x00424aa0's own behaviour in this slice, not the pointee's body, so CV1 does not cover it.

Seam CV2 is **refuted**: it declares the imported check "unidentified in this slice" and assumes modelled pointees pass it. The import is identifiable in-slice from the IAT in minutes, and it is not a check at all — it is a counter decrement with a zero threshold. The seam hides game-visible behaviour for all 15 CheckedVirtual rows.

Test-adequacy consequence: the discriminating state is never pinned. Per-row CV tests inject pointee_reference_count = 1 (release outcome coincides with canon by luck; the field is ignored by the model's CV branch), and the shared global LIFO test injects count = 0 and expects a VirtualRelease — the exact state where canon releases **nothing**. A canon-faithful CV test at count = 2 would fail against this model.

Fix direction (for the draft lane, not done here): model CheckedVirtual like ReferenceCounted but with the counter at pointee+4: decrement, emit a decrement observation, release only at 0; re-pin per-row CV tests at count 1 **and** a shared test at count 2 (no release) and count 0 (no release).

## Claims verified

1. **Row data (all 55)**: instruction order, immediates, target addresses — my binary parse vs implementation tables vs per-row test literals: **0 mismatches** (ra_compare.py). Every CMD row is exactly `push handler; push index; call 0x401db0; add esp,8; mov byte [flag],al; ret`. Every VEC row is exactly `push dtor; push ctor; push count; push 4; push array; call 0x00c01f76; push thunk; call 0x00c00d1f; pop ecx; ret`. All 21 exit thunks independently cross-checked: `push dtor; push count; push 4; push array; call 0x00c00799; ret` — 21/21 match their row; 0x00c00799 itself destroys in reverse order (starts at array+count*size, decrements) ✓. The one extra ledger-G041 hit for 0x00c01f76 (line 250, VA 0x00b0fb30) is a different call shape (this, 0x14, 5, other ctor/dtor) and is correctly excluded.
2. **CMDINIT correction — CONFIRMED.** 0x00401db0: `ecx=[esp+4]<<4 + 0x00f462b4; al=0; if [ecx]==0 { [ecx]=[esp+8]; al=1 }; ret` — 16-byte stride, create pointer at offset 0, returns 1 iff slot was empty, no overwrite ✓. Consumer 0x00401dd0 reads `[obj+0x98]<<4 + 0x00f462b4` dword0 and calls it as a create function ✓ (factory identity grounded, not just inferred). Table at 0x00f462b4 is raw-zero in the image; all 34 flag globals are in the .data BSS zero-fill region (no file bytes → initial 0) ✓. Indices: 34 distinct, exactly 0..=34 with only **26 missing** ✓; handlers and flag globals each 34 distinct ✓. Sampled handlers (0x006a07d0, 0x006a44e0, 0x006a5880, 0x006a5e90) show SEH-frame constructor-wrapper prologues, consistent with create functions (bodies = owner territory, CV3 accepted).
3. **VECINIT correction — split CONFIRMED, CV characterization REFUTED.** Ctor 0x004280b0 = `mov dword [ecx],0; ret` ✓, element size 4 in all 21 rows ✓. Destructor split verified row by row from the binary: **15 rows 0x00424aa0 / 6 rows 0x008865a0** ✓ (rows listed below). RC destructor 0x008865a0 verified: `pointee=[ecx]; if 0 ret; add dword [pointee+0x64],-1; jne ret; jmp 0x00888c10` — refcount at +0x64, delete at zero ✓, and the model matches it in all states (simulation: counts 0/1/2/5 all agree). But the 15-row destructor is the InterlockedDecrement release above, not a "checked virtual release" — see headline.
4. **Placement/identity**: descriptor tables, named per-row initializer functions (VA-named, table-indexed correctly), flag/array addresses all correspond to the binary evidence ✓. All 21 arrays are in .data BSS zero-fill ✓.

## Seams judged

- CV1 (pointee concrete objects by address/refcount): **acceptable** for pointee bodies — e.g. the inside of delete function 0x00888c10 (its +0x61 branch releasing sub-objects at +0x34/+0x44/+0x48/+0x5c via the same decrement-at-+4 pattern) is the pointee's own destructor body, owner territory. It does **not** cover 0x00424aa0's own decrement (headline).
- CV2 (unidentified validity check): **refuted** — see headline. This seam hides game-visible behaviour.
- CV3 (create-function bodies by address): acceptable, consistent with consumer evidence.
- CRT unwind prefix (0x00c01f76 SEH completion-flag path) not modelled: acceptable per the GEN-THUNK-10 G-E precedent — the only ctor here writes 0 to memory and cannot fail, so the prefix-destruction path is unreachable for these 21 rows.
- Minor, non-blocking: (a) the global exit-cleanup registry stores the array address instead of the thunk (exit_cleanup_address) value; no observable getter exists and LIFO effect is identical, descriptor still pinned per row — observation only. (b) RC model decrements an i32 where canon wraps a u32; divergence only at i32::MIN — negligible, noted.

## Test adequacy

- 60 tests counted in the file (34 CMD + 21 VEC + 5 shared) ✓ matches the draft's pre-stated +60.
- Expectations are independent literals: verified programmatically — every per-row test's descriptor literals equal my binary-derived values (0 mismatches), and CMD tests run registration twice (empty→true/flag 1/stored; occupied→false/flag 0/unchanged) ✓. RC rows pin decrement-to-0 + release, and a shared test pins decrement 2→1 with **no** delete ✓.
- Mutation reasoning: a wrong index, a swapped handler, or a wrong destructor kind in a descriptor table each break that row's literal asserts (and my binary-vs-table comparison catches table+test co-mutation). Real Rust mutation runs: **PARKED-PC-DOWN** (no rustc on the VM; PC builds banned while the owner is gaming / PC unreachable). Mutation-by-simulation was run instead for destructor semantics (results above).
- **CV conditional is NOT adequately pinned** (see headline): no test exercises the CV zero-threshold in a discriminating state.

## Warnings claim

Draft claims 0 warnings in touched files. By reading, I find no warning-producing construct (all items public or used; both imports used; no dead private code). Formal confirmation from a build: **PARKED-PC-DOWN** (CK to reproduce with the test run).

## Per-row verdicts

CMDINIT (ledger-S028) — all PASS (descriptor, callee behaviour, flag store, double-registration pinning all match the binary):

| VA | line | idx | handler | flag | verdict |
|---|---|---|---|---|---|
| 0x00cec510 | 234 | 4 | 0x006a07d0 | 0x01077c48 | PASS |
| 0x00cecc60 | 239 | 18 | 0x006a44e0 | 0x01077dfc | PASS |
| 0x00cece30 | 241 | 6 | 0x006a5880 | 0x01077e54 | PASS |
| 0x00ced000 | 243 | 12 | 0x006a5e90 | 0x01077eb0 | PASS |
| 0x00ced1d0 | 245 | 9 | 0x006a5ff0 | 0x01077f14 | PASS |
| 0x00ced550 | 248 | 10 | 0x006a64b0 | 0x01077fe4 | PASS |
| 0x00ced720 | 250 | 33 | 0x006a6740 | 0x0107801d | PASS |
| 0x00ced8f0 | 252 | 3 | 0x006a6900 | 0x0107808c | PASS |
| 0x00ced910 | 253 | 30 | 0x006a6980 | 0x0107808e | PASS |
| 0x00ced930 | 254 | 31 | 0x006a6a10 | 0x010780dc | PASS |
| 0x00ced950 | 255 | 32 | 0x006a6a90 | 0x0107808d | PASS |
| 0x00cedb20 | 257 | 14 | 0x006a6ce0 | 0x01078114 | PASS |
| 0x00cedcf0 | 259 | 7 | 0x006a70a0 | 0x01078184 | PASS |
| 0x00cedec0 | 261 | 20 | 0x006a7520 | 0x010781b1 | PASS |
| 0x00cee090 | 263 | 22 | 0x006a76a0 | 0x0107825c | PASS |
| 0x00cee260 | 265 | 23 | 0x006a7a40 | 0x01078290 | PASS |
| 0x00cee430 | 267 | 2 | 0x006a7b40 | 0x01078318 | PASS |
| 0x00cee600 | 269 | 8 | 0x006a7ee0 | 0x01078344 | PASS |
| 0x00cee7d0 | 271 | 11 | 0x006a8370 | 0x010783ec | PASS |
| 0x00cee9a0 | 273 | 13 | 0x006a8a50 | 0x01078434 | PASS |
| 0x00ceeb70 | 275 | 16 | 0x006a8cc0 | 0x010784b9 | PASS |
| 0x00cefee0 | 288 | 15 | 0x006b86f0 | 0x01078914 | PASS |
| 0x00cf02b0 | 291 | 17 | 0x006b8f80 | 0x01078a05 | PASS |
| 0x00cf0480 | 293 | 24 | 0x006b9120 | 0x01078a48 | PASS |
| 0x00cf0650 | 295 | 25 | 0x006b97f0 | 0x01078aac | PASS |
| 0x00cf06c0 | 296 | 1 | 0x006b9eb0 | 0x01078ae4 | PASS |
| 0x00cf0890 | 298 | 5 | 0x006ba560 | 0x01078b3c | PASS |
| 0x00cf0a60 | 300 | 19 | 0x006bab90 | 0x01078b94 | PASS |
| 0x00cf0c30 | 302 | 28 | 0x006bb0b0 | 0x01078be4 | PASS |
| 0x00cf0e00 | 304 | 21 | 0x006bbd90 | 0x01078c4c | PASS |
| 0x00cf0fd0 | 306 | 27 | 0x006bc3e0 | 0x01078cd1 | PASS |
| 0x00cf11a0 | 308 | 34 | 0x006bc770 | 0x01078cfc | PASS |
| 0x00cf1370 | 310 | 0 | 0x006bca20 | 0x01078d78 | PASS |
| 0x00cf1540 | 312 | 29 | 0x006bd380 | 0x01078dec | PASS |

VECINIT (ledger-G041) — descriptor data (array/count/size 4/ctor 0x004280b0/thunk) PASS for all 21; verdict split by destructor behaviour. CV = 0x00424aa0 rows FAIL on behaviour (descriptor correct, destructor mis-modelled per headline); RC = 0x008865a0 rows PASS in full:

| VA | line | array | count | dtor | verdict |
|---|---|---|---|---|---|
| 0x00c8daa0 | 327 | 0x0106fd18 | 3 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d83c40 | 380 | 0x0116f338 | 35 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d83e80 | 383 | 0x0116fdac | 10 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d84040 | 386 | 0x011737c8 | 208 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d84070 | 387 | 0x01173b08 | 156 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d840a0 | 388 | 0x01173d78 | 759 | 0x008865a0 | PASS |
| 0x00d840d0 | 389 | 0x01174958 | 22 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d84100 | 390 | 0x011749b0 | 22 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d841c0 | 391 | 0x01175220 | 3 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d841f0 | 392 | 0x0117522c | 6 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d84960 | 401 | 0x01176348 | 2 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d84990 | 402 | 0x01176350 | 4 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d849c0 | 403 | 0x01176360 | 1 | 0x008865a0 | PASS |
| 0x00d84cb0 | 405 | 0x011769e8 | 50 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d84ce0 | 406 | 0x01176ab0 | 50 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d84d10 | 407 | 0x01176b78 | 57 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d84d40 | 408 | 0x01176c60 | 112 | 0x008865a0 | PASS |
| 0x00d84da0 | 409 | 0x01176e64 | 10 | 0x00424aa0 | **FAIL** (dtor behaviour) |
| 0x00d851b0 | 416 | 0x01177fd0 | 33 | 0x008865a0 | PASS |
| 0x00d85200 | 417 | 0x01178060 | 26 | 0x008865a0 | PASS |
| 0x00d852b0 | 418 | 0x011780f0 | 30 | 0x008865a0 | PASS |

## Overall

**FAIL** — 40/55 rows pass in full (34 CMD + 6 VEC-RC). The 15 VEC CheckedVirtual rows have correct descriptors but a mis-modelled destructor: canon is InterlockedDecrement of the counter at pointee+4 with virtual release only at zero; the model releases unconditionally and never decrements, and seam CV2 (which claimed the import was unidentifiable) is refuted by the binary's IAT. Parked for PC/CK: PC test reproduction, real Rust mutation runs, warnings confirmation from a build, direct git verification of the commit (audited copy's SHA-256 matches the draft's recorded committed-file hash).

# S2-RA-N5C — Independent Re-Audit Status — COMPLETE

- Target: commit 86f2baa19601a5550f6251a74bbda7c3a8efbfb4 on branch port/s2-w107 (parent e52c7ab), PC worktree A:\Project\openfo3-s2-w107
- Verdict: **8/8 PASS** — slice cleared for ledger flip by coordinator (ledgers NOT flipped by this lane)
- Exe: Fallout3.exe v1.7.0.3, MD5 cca1519163124089e768cfe336c416a5 verified by this lane; all 8 bodies independently objdumped (dumps in step2-scratch-ra-n5c/body_*.txt)

## Provenance / shape
- `git diff e52c7ab..86f2baa`: exactly 2 files, +1252/−0 — lib.rs (+1 line `pub mod small_single_dtors;`) + new small_single_dtors.rs (1251 lines).
- Blob hashes vs `git ls-tree 86f2baa`: small_single_dtors.rs = 264b508e57b8dff8f437ab86dbefe064ac107f8b (exact match); lib.rs CRLF worktree copy LF-normalizes to 3dbfe5d7f00107ba7ccbc42f3d0357d716f1d10b (exact match).
- Decompiler identifiers (FUN_/DAT_/param_/Cls_) in added code: 0 hits.
- Test log PC A:\tmp\w107-test.log: `604 passed; 0 failed`; exactly 25 fam4_n5c_dtor_tests lines ending ok.

## Per-row verdicts (own binary evidence)
- 004b2db0 TESObject PASS — load [esi+0x18], test, store 0xdc879c, gated call 0x4b2790 with push esi (=this, not member), tail-jmp 0x455a70(this). Port identical (test value pre-loaded before store; no observable difference).
- 00ba3b70 std::runtime_error PASS — see §runtime_error below.
- 004c0950 LoadedReferenceMap PASS — store 0xdcb994; call 0x6bd950(this) FIRST; call 0x4c08a0(this). Port identical.
- 00aa4920 IOManager PASS — store 0xe896ec; [esi+0x3c] gated indirect deleting call via member vtable[0], push 1, ecx=member; then call 0xaa4800(this). Port identical.
- 0049ead0 TESRegionDataGrass PASS — store 0xdc371c; [esi+0x08] gated indirect deleting call flag 1; then call 0x49e900(this). Port identical.
- 0049f0f0 TESRegionDataLandscape PASS — store 0xdc3798; edi=[esi+0x08] gate shared by call 0x45bd00(edi) AND plain free 0x86ba60(edi, mgr 0x1090a78); then call 0x49e900(this). Port identical, order destroy→free→base.
- 0056abd0 FOCollisionListener PASS — store 0xde7100; mov [0x10727b8],0; call 0x56ab70(this); call 0x6c8220(this+0x04); store 0xde70e8 last. Port identical.
- 004d2d20 TESLandTexture PASS — store 0xdccde4; call 0x6c8220(this+0x20) twice (edi cached); call 0x455a70(this). Port identical.

## runtime_error model (item 4) — CONFIRMED exactly
Binary: store 0xea7084; `cmp [esi+0x24],0x10; jb` (unsigned ≥0x10 gate) → push [esi+0x10], ecx=0x1090a78, call 0x86ba60 (plain manager free; NO value−8 decrement, NO 'S' gate); then xor eax,eax; [esi+0x24]=0x0f; [esi+0x20]=eax(0); byte [esi+0x10]=al(0) — only lowest byte of data slot; tail-jmp 0xc01af5. Port matches element-for-element and in order.

## SPEC-correction arbitration (binary governs)
- (a) LoadedReferenceMap order: **CONFIRMED** — binary at 4c0986 calls 0x6bd950 before 4c0995 calls 0x4c08a0; SPEC §3 order was reversed.
- (b) Grass / IOManager gated member deleting-calls: **CONFIRMED** — both bodies contain `mov ecx,[esi+off]; test; je skip; mov eax,[ecx]; mov edx,[eax]; push 1; call edx` (Grass off 0x08, IOManager off 0x3c), omitted from SPEC §3 summaries.
- (c) Landscape gate-shared destroy + plain free: **CONFIRMED** — single `test edi,edi; je` at 49f122 guards both 0x45bd00 and 0x86ba60; free arg is edi itself (push edi), not edi−8.

## Shared-helper blast radius
- 0x49e900 (Grass + Landscape): both sites call with ecx=esi=this unchanged — no per-site arithmetic. Port: this at both. ✓
- 0x6c8220 (FOCollisionListener + TESLandTexture): binary lea [esi+0x04] vs lea [esi+0x20]; port add(0x04) / add(0x20) respectively. ✓
- 0x86ba60 (runtime_error + Landscape): both plain frees of the raw pointer, mgr 0x1090a78, no −8 at either site. ✓
- 0x455a70 (TESObject tail-jmp + TESLandTexture call): both arg this. ✓

## Test-pin gate — ALL PINNED, no impossibilities, no FAIL
25 tests counted in source and in PC log. Every conditional pinned in observable non-no-op state: TESObject gate both ways + arg==this + table observed at call; runtime_error cap 0x10 (free) / 0x0f (no free, resets + low-byte 0x…41→0x…00 asserted) / 0x41 (free once) + base observes cap/len already reset; IOManager/Grass gate both ways, deleting arg==helper≠this, flag 1, before base; Landscape gate both ways, destroy→free→base order, free arg==member and explicitly ≠member−8; FOCollisionListener unregister observes global already 0 and own table word, list arg exactly this+4, final word == base word; TESLandTexture list teardown exactly twice at this+0x20 before base, member bytes untouched; LoadedReferenceMap order + both args this + reserved untouched.

## Ledgers
All 8 rows in ~/workspace/openfallout3/audit/chunks/ (anchored VA at SPEC line numbers) still field 5 == 関数がない未実装: S004:412, S022:92, G348:6, S021:80, G012:267, G012:275, S010:171, S005:196. Not flipped (per rules).

## Notes
- No code edited, STEP2-STATUS.md untouched. No execution-risk flags encountered this lane.

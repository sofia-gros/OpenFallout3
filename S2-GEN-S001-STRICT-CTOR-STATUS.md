# S2-GEN-S001-STRICT-CTOR-IMPL — STATUS

Lane: S2-GEN-S001-STRICT-CTOR-IMPL (PC-side via ssh-pc.sh, windowless)
Started: 2026-12-05 16:44 JST
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27
HEAD verified before starting: **5395d449ece9a8423b63f1de646b1526e0acbbff** (GEN-S001-GI-GM cap), `git status --porcelain` empty (clean tree). Target: crates/fo3_gamebryo_core/src/extra_data.rs. Private target dir A:\tmp\s2t-w27.
EXE: VM copy playercam-work/Fallout3.exe, MD5 re-verified this lane: cca1519163124089e768cfe336c416a5 ✓.

## Stage 0 — scope identification (BEFORE coding)

### The GEN-FAMILIES-2 "strict 14" set, reconciled against CURRENT ledger verdicts

GEN-FAMILIES-2 family #5 predicate = trace contains `BSExtraData(0x..)`; its 14 rows were:

| VA | ledger | CURRENT verdict | disposition |
|---|---|---|---|
| 0x0041d130 | S001 | 合格 | already landed (G-C2 1-arg, type 33) — exclude |
| 0x0041d1a0 | S001 | 合格 | already landed (G-C2, type 34) — exclude |
| 0x0041d690 | S001 | 合格 | already landed (G-C1, type 22) — exclude |
| 0x0041d6b0 | S001 | 合格 | already landed (G-C1, type 23) — exclude |
| 0x0041e310 | S001 | 合格 | already landed (G-C2, type 70) — exclude |
| 0x0041e4b0 | S001 | 合格 | already landed (G-C2, type 131 sound-handle payload) — exclude |
| 0x0041e740 | S001 | 合格 | already landed (G-C1, type 85) — exclude |
| 0x0041eaf0 | S001 | 合格 | already landed (G-K1 type-only, type 128) — exclude |
| 0x0041d870 | S001 | 関数がない未実装 | **IMPLEMENT** (pure stores + arg select, no calls) |
| 0x0041d9e0 | S001 | 関数がない未実装 | **IMPLEMENT** (pure stores, no calls) |
| 0x0041e360 | S001 | 関数がない未実装 | exclude — SEH frame + virtual call through the argument's vtable (start-position getter); not a pure field-store sequence |
| 0x0041fa20 | S001 | 関数がない未実装 | exclude — heap allocation call + constructed member pair; not pure stores |
| 0x0041dd00 | G011 | 関数がない未実装 | exclude from this lane — not ledger-S001 (canon file f3blk_00400000_o2_2.cpp); pure shape, noted for a G011 lane |
| 0x00421810 | S002 | 関数がない未実装 | exclude from this lane — not ledger-S001 (f3blk_00420000); SEH frame |

So of the headline 14, only **2** remain implementable in S001 under the strict
shape. Per the brief ("implement exactly the rows you can pin to the strict
shape from the binary and report the difference — never force the count"),
the lane widened the census to **every** currently-未実装 S001 row whose binary
body is a pure BsExtraData field-store sequence (vtable store, type byte,
next=0, payload stores from arguments/immediates/one .rdata float constant;
no calls, no SEH, no allocation). That census (capstone sweep of all 764
unflipped rows cross-checked per row below) yields **27 rows**, all listed
here with per-row tree-grep results BEFORE coding.

### Tree-grep basis (w27 @ 5395d44, extra_data.rs)

Full ctor list in tree (findstr `pub fn new_for_type`): no-arg types
140,3,9,5,11,73,20,116,18,130,59,81,137,60,68,103,99,98,57,66,61,85,31,22,23,62,128,24;
1-arg (u32) types 4,7,129,8,89,16,41,43,44,21,32,33,34,35,77,28,26,12,63,70;
3-arg sound types 79,125,138,131,134,135. **None** of the 27 candidate types
below has a ctor in the tree, except type 24 whose existing ctor is the
type-only one (the multi-argument row for type 24 gets a descriptive name).

### The 27 implementable strict rows (all CURRENT verdict 関数がない未実装, ledger-S001)

Store notation: T=type byte @+0x4, V=vtable @+0x0, N=next @+0x8 (=0 in every row), payload @+0xC…

1. 0x00409530 — T=0x43(67), no args: fldz; fstp [+0xC] (float 0.0). Payload [0].
2. 0x00409e60 — T=0x5A(90), args (u32 @esp+4, u16 @esp+8), ret 8: [+0xC]=arg0 dword, [+0x10]=arg1 word. Payload [arg0, arg1].
3. 0x0041cf10 — T=0x2E(46), no args: [+0xC]=0, [+0x10]=0. Payload [0,0].
4. 0x0041d030 — T=0x0E(14), no args: byte [+0xC]=1, [+0x10]=0. Payload [1,0].
5. 0x0041d280 — T=0x24(36), u16 arg, ret 4: word [+0xC]=arg. Payload [arg].
6. 0x0041d330 — T=0x25(37), f32 arg, ret 4: fstp [+0xC]=arg. Payload [bits(arg)].
7. 0x0041d410 — T=0x26(38), u8 arg, ret 4: byte [+0xC]=arg. Payload [arg].
8. 0x0041d480 — T=0x27(39), f32 arg, ret 4: fstp [+0xC]. Payload [bits(arg)].
9. 0x0041d500 — T=0x28(40), f32 arg, ret 4: fstp [+0xC]. Payload [bits(arg)].
10. 0x0041d580 — T=0x0D(13), u32 arg, ret 4: [+0xC]=arg, [+0x10]=0. Payload [arg,0].
11. 0x0041d5f0 — T=0x30(48), f32 arg (fastcall, register arg unused by body), ret 4: fstp [+0xC]. Payload [bits(arg)].
12. 0x0041d6f0 — T=0x4A(74), u8 arg, ret 4: byte [+0xC]=arg. Payload [arg].
13. 0x0041d800 — T=0x31(49), u8 arg, ret 4: byte [+0xC]=arg. Payload [arg].
14. 0x0041d870 — T=0x18(24), args (cell, world, pos-ptr, f32 angle), ret 0x10: [+0xC]= cell!=0 ? cell : world (test/jne select, no call); [+0x10..0x18]=pos[0..2] dwords; fstp [+0x1C]=angle. Payload [loc, px, py, pz, bits(angle)].
15. 0x0041d9b0 — T=0x19(25), no args: [+0xC]=0, [+0x10]=0xFFFFFFFF, [+0x14]=0, bytes [+0x18..0x1A]=0. Payload [0, 0xFFFFFFFF, 0, 0].
16. 0x0041d9e0 — T=0x19(25), args (ptr, i32, i32, bool, bool, bool), ret 0x18: [+0xC]=arg0, [+0x10]=arg1, [+0x14]=arg2, bytes [+0x18]=arg3, [+0x19]=arg4, [+0x1A]=arg5. Payload [a0, a1, a2, b0|b1<<8|b2<<16].
17. 0x0041dad0 — T=0x2F(47), u32 arg, ret 4: [+0xC]=arg, byte [+0x10]=1. Payload [arg, 1].
18. 0x0041dea0 — T=0x1E(30), no args: [+0xC]=4 (immediate dword). Payload [4].
19. 0x0041dcb0 — T=0x13(19), no args: [+0xC]=0.0f, [+0x10]=0.0f, [+0x14]=float constant read from exe data (bits 0x3F7851EC, ≈0.97). Payload [0, 0, 0x3F7851EC].
20. 0x0041e340 — T=0x48(72), f32 arg, ret 4: fstp [+0xC]. Payload [bits(arg)].
21. 0x0041e400 — T=0x4E(78), u8 arg, ret 4: byte [+0xC]=arg. Payload [arg].
22. 0x0041ea90 — T=0x75(117), no args: [+0xC]=0, [+0x10]=0, byte [+0x14]=0. Payload [0,0,0].
23. 0x0041eab0 — T=0x75(117), u32 arg, ret 4: [+0xC]=arg, [+0x10]=0, byte [+0x14]=0. Payload [arg,0,0].
24. 0x0041eb10 — T=0x88(136), source-ptr arg, ret 4: if source!=0, [+0xC]=[source+0xC]; if source==0 the store is skipped (model: 0). Payload [source_dword_or_0].
25. 0x0041f1a0 — T=0x54(84), no args: [+0xC]=0, [+0x10]=0, fstp [+0x14]=0.0f. Payload [0,0,0].
26. 0x0041f1c0 — T=0x53(83), no args: [+0xC]=0, [+0x10]=0, byte [+0x14]=0. Payload [0,0,0].
27. 0x0041f380 — T=0x57(87), no args: [+0xC]=0, [+0x10]=0. Payload [0,0].

### Exclusions from the wider ctor census (with reasons)

- 0x0041e360, 0x0041fa20 — see table above (call / allocation).
- 0x0041ec50 (type 0x0F) — SEH frame + virtual call (rotation getter via vtable+0x1F4).
- 0x0041f6c0 (type 0x78), 0x0041f740 (type 0x79) — SEH frame + member sub-object whose release path calls through a vtable; not pure stores.
- 0x0041fc20 (type 0x8B) — payload stores sourced from three global dwords (current-value snapshot), not from arguments/immediates; outside the brief's strict definition.
- 0x00409690 — SEH + ref-counted pointer assignment calls; not an entry ctor shape.
- 0x00408e30, 0x00401b00, 0x00403260, 0x0040eda0 — no BsExtraData layout (no type byte @+0x4 / no vtable+type+next triple); plain struct initialisers.
- All other unimplemented ??0 rows (0x00401b40, 0x00401bb0, 0x00401c40, 0x00402270, 0x00402a40, 0x00403100, 0x00404f20, 0x00405930, 0x00405ef0, 0x00409cc0, 0x00416ec0, 0x0041d730, 0x0041dfc0, 0x0041e760, 0x0041ed40, 0x0041f030, 0x0041f120, 0x0041f8f0) — bodies contain direct/indirect calls or heap allocation (verified per row in the disassembly sweep); bespoke, not strict.

**Count reconciliation:** brief headline = 14 (GEN-FAMILIES-2 trace-predicate set).
Current state: 8 of those 14 already 合格 via landed slices, 2 are not S001,
2 are not pure-store bodies, leaving 2. The S001-wide binary census of the
same strict shape finds **27** implementable rows; this lane implements
exactly those 27 and forces no count.

## Stage log
- [16:5x] Stage 0 complete: HEAD/clean verified, candidate list + verdicts + tree-grep recorded (this section). Coding next.
- Implementation: 27 ctors added to extra_data.rs (+354 lines, insertions only), in the established BsExtraData ctor style. Float args take f32 (stored as bits), byte args u8, word args u16 — widths discriminate the canon store widths. Type-24 multi-arg row uses descriptive name `new_package_start_location`; type-25 rows use `new_package_entry` / `new_package_entry_default`; the second type-117 ctor is `new_for_type_117_with_payload`.
- Telemetry before test run: RAM free 20.6 / 31.9 GB, A: free 97.5 GB, C: free 30.9 GB (nothing written to C:), GPU 37 C. PC process check immediately before the test run and before committing: no cargo/rustc processes running.
- Verify: `cargo check -p fo3_gamebryo_core` OK; `cargo test -p fo3_gamebryo_core` (CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2t-w27): **81 passed / 0 failed** (baseline at 5395d44 was 74/0; +7 new tests, all passing):
  strict_float_arg_ctors_store_argument_bits, strict_byte_arg_ctors_store_only_the_byte, strict_word_and_mixed_arg_ctors_route_arguments, strict_noarg_ctors_store_their_immediates, strict_package_ctors_store_their_elements, strict_package_start_location_selects_and_stores, strict_value_or_zero_ctors_follow_their_source. Only pre-existing warnings (unused deps slotmap/thiserror, reserved_noops fn-pointer compare).
- **COMMITTED (immediately recorded, Improvement #19): d4b9d74bc7a62b799da742ecbf34515bf8fdfc62** on port/s2-w27, stacked on 5395d449ece9a8423b63f1de646b1526e0acbbff, local only, no push. Tree clean after commit.
  Implemented rows (27): 0x00409530, 0x00409e60, 0x0041cf10, 0x0041d030, 0x0041d280, 0x0041d330, 0x0041d410, 0x0041d480, 0x0041d500, 0x0041d580, 0x0041d5f0, 0x0041d6f0, 0x0041d800, 0x0041d870, 0x0041d9b0, 0x0041d9e0, 0x0041dad0, 0x0041dea0, 0x0041dcb0, 0x0041e340, 0x0041e400, 0x0041ea90, 0x0041eab0, 0x0041eb10, 0x0041f1a0, 0x0041f1c0, 0x0041f380.
- No ledger edits, no flips (RA + CK + batch follow, per brief).

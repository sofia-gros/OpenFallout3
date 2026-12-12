# S2-GEN-S001-GI-GM-IMPL — STATUS

Lane: S2-GEN-S001-GI-GM-IMPL (OpenFallout3 STEP 2, generation slice of ledger S001)
Scope: prep clusters G-I "GetByType→copy-out" (6) + G-J "set-or-create (Info struct, SEH)" (6) + G-K1 "ExtraData ctor (type-only)" (6) + G-L "cast + field-compare (direct)" (6) + G-M "ExtraData ctor (3-arg)" (6) = 30 rows ONLY.
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD verified **171e008bc59f755d65382f1ac9ce9baee28dbc40** (GEN-S001-GH cap), tree clean before start.
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — re-verified by this lane.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-s001-gi-gm/ (extra_data_base.rs snapshot; derive scripts + listings added per stage).

Cluster membership is from the prep binary-skeleton census (clusters.json, the five 6-row skeletons), matched to the prep labels by skeleton shape:
- G-I skeleton: push type; call lookup; test; copy 3 fields to out-param (else-branch writes defaults) → VAs 0x0040ad40…
- G-J skeleton: SEH frame; lookup; sentinel/remove else copy / alloc+ctor → VAs 0x004103e0…
- G-K1 skeleton: mov eax,ecx; three immediate stores; ret → VAs 0x0041d670…
- G-L skeleton: push×4 descriptors; call runtime cast; test; dword compare at +0xC → VAs 0x0041dd80…
- G-M skeleton: mov dl,[esp+…]; 3-arg stores; ret 0x0c → VAs 0x0041e420…

## Candidate list (BEFORE coding) — 30 rows, current ledger verdict + tree grep

All 30 rows: current ledger-S001 verdict = 関数がない未実装 (verified per row from ledger-S001.tsv). No 合格 / 現代化層 rows in any of the five clusters; none excluded up front.
Tree grep (PC tree at 171e008, crates/fo3_gamebryo_core/src/extra_data.rs, full fn census read by this lane): the module has G-A…G-H field accessors, entry thunks, ctors (no-arg / 1-arg), value setters, set-or-remove, removers and the G-H cast→base→field compares, but **no triple copy-out, no triple set-or-create, no ctor for any of these rows' kinds, and no direct cast-compare for the G-L kinds — absent for every row**.

### G-I (copy-out triple: dword, byte, dword; absent → defaults -1, 0, 0)
| ledger line | VA | lookup type (trace) | verdict | tree grep |
|---|---|---|---|---|
| 297 | 0x0040ad40 | 0x4f (79) | 関数がない未実装 | absent |
| 298 | 0x0040ad80 | 0x7d (125) | 関数がない未実装 | absent |
| 299 | 0x0040adc0 | 0x8a (138) | 関数がない未実装 | absent |
| 300 | 0x0040ae00 | 0x83 (131) | 関数がない未実装 | absent |
| 301 | 0x0040ae40 | 0x86 (134) | 関数がない未実装 | absent |
| 302 | 0x0040ae80 | 0x87 (135) | 関数がない未実装 | absent |

### G-J (set-or-create triple; sentinel first dword == -1 removes; else copy / construct)
| ledger line | VA | lookup type (trace) | verdict | tree grep |
|---|---|---|---|---|
| 534 | 0x004103e0 | 0x7d (125) | 関数がない未実装 | absent |
| 535 | 0x004104d0 | 0x8a (138) | 関数がない未実装 | absent |
| 536 | 0x004105c0 | 0x83 (131) | 関数がない未実装 | absent |
| 537 | 0x004106b0 | 0x86 (134) | 関数がない未実装 | absent |
| 538 | 0x004107a0 | 0x87 (135) | 関数がない未実装 | absent |
| 539 | 0x00410890 | 0x4f (79) | 関数がない未実装 | absent |

### G-K1 (type-only ctor; type byte to be pinned from exe stores)
| ledger line | VA | type byte (trace) | verdict | tree grep |
|---|---|---|---|---|
| 716 | 0x0041d670 | 31 | 関数がない未実装 | absent |
| 717 | 0x0041d690 | 0x16 (22) | 関数がない未実装 | absent |
| 718 | 0x0041d6b0 | 0x17 (23) | 関数がない未実装 | absent |
| 719 | 0x0041d6d0 | 62 | 関数がない未実装 | absent |
| 796 | 0x0041eaf0 | 0x80 (128) | 関数がない未実装 | absent |
| 810 | 0x0041f010 | 0x18 (24, at +0x4 per trace) | 関数がない未実装 | absent |

### G-L (direct cast + dword compare at +0xC, NO base compare; kind via RTTI descriptor)
| ledger line | VA | target descriptor (trace) | verdict | tree grep |
|---|---|---|---|---|
| 746 | 0x0041dd80 | 0x00f48010 | 関数がない未実装 | absent |
| 748 | 0x0041dde0 | 0x00f48038 | 関数がない未実装 | absent |
| 751 | 0x0041de60 | 0x00f48078 | 関数がない未実装 | absent |
| 753 | 0x0041dec0 | 0x00f480a0 | 関数がない未実装 | absent |
| 757 | 0x0041df80 | (poison, dynamic_cast in trace) | 関数がない未実装 | absent |
| 792 | 0x0041e9f0 | 0x00f47658 | 関数がない未実装 | absent |

### G-M (3-arg ctor: dword, byte, dword into payload +0xC/+0x10/+0x14)
| ledger line | VA | type byte (trace) | verdict | tree grep |
|---|---|---|---|---|
| 778 | 0x0041e420 | 0x4f (79) | 関数がない未実装 | absent |
| 779 | 0x0041e450 | 0x7d (125) | 関数がない未実装 | absent |
| 780 | 0x0041e480 | (trace claims a base call — D1 suspect; binary arbitrates) | 関数がない未実装 | absent |
| 781 | 0x0041e4b0 | 0x83 (131) | 関数がない未実装 | absent |
| 782 | 0x0041e4e0 | 0x86 (134) | 関数がない未実装 | absent |
| 783 | 0x0041e510 | 0x87 (135) | 関数がない未実装 | absent |

Note the cross-cluster link the traces suggest (to be confirmed from the binary): G-I reads, G-J writes/creates and G-M constructs the SAME six triple-payload kinds (79, 125, 131, 134, 135, 138) — G-J's create branch reportedly calls the G-M ctors.

## Own exe derivation (this lane, capstone on the VM exe copy; listings in scratch listings.txt, kind resolution in types.py)

**G-I — 6/6 identical:** push type; call lookup; test; if found copy entry +0xC dword → out+0, entry +0x10 **byte** → out+4, entry +0x14 dword → out+8; if absent write out = (-1, 0, 0) (dword -1, byte 0 from the zeroed register, dword 0). Types: 79, 125, 138, 131, 134, 135 (trace immediates confirmed byte-exact).

**G-J — 6/6 identical element sequence** (SEH frame in the binary; the port shape is plain control flow, as in prior slices):
1. Lookup by type (79/125/131/134/135/138 per row).
2. Found: if the argument's first dword == -1 → entry-remove with flag 1 (the remove_found seam) and return; else copy the triple into the entry (+0xC dword, +0x10 byte only, +0x14 dword).
3. Absent: validity = (argument first dword != -1) — a single `cmp`/`setne` in all 6 rows. If valid: allocate 24 bytes, construct with the row's G-M ctor (125→type-125 ctor, 138→138, 131→131, 134→134, 135→135, 79→79 — the create branch calls exactly the G-M constructor of the same kind), list-add. If the allocation returns null the binary passes null to list-add; the port's construction cannot fail, so that path has no modelled counterpart (same convention as the G-E slice).
   Trace divergences (binary followed): rows 0x004105c0/0x004106b0/0x004107a0 render the validity test as a named `IsSet()`/`IsValid()` predicate — the binary is the same single first-dword != -1 test as the other three rows.

**G-K1 — 6/6 identical:** mov eax,ecx; store type byte at +0x4; store 0 at +0x8 (next); store vtable at +0x0; ret. **No payload store at all** (the payload is left untouched — the port represents it as a zero DWORD, the established convention for unwritten payload). No call (D1: no base-ctor call in any row). Kinds resolved from each row's vtable → complete-object locator → type descriptor: type 31 = ghost, 22 = worn, 23 = worn-left, 62 = cannot-wear, 128 = ignored-by-sandbox, 24 = package start location.

**G-L — 6/6 identical, and genuinely different from G-H:** runtime cast of the argument (pushes: argument, 0, base-entry descriptor, kind descriptor, 0); cast null → return true; else return (cast entry's +0xC dword != this entry's +0xC dword) via `setne`. **There is NO base-compare call** — a receiver whose own type byte differs from the kind still returns "equal" when the payload dwords match (the discriminating test in the port suite). Kinds resolved from the pushed descriptors, type bytes read from each kind's own constructor store in the exe: 59 = random teleport marker, 81 = linked reference, 60 = merchant container, 30 = levelled-creature modifier, 63 = poison, 107 = primitive.

**G-M — 6/6 identical:** arguments (dword, byte, dword); stores: next=0 at +0x8, type byte at +0x4, vtable at +0x0, then +0xC is stored **twice** — first the constant -1, then the first argument (net effect: first argument; the intermediate store is unobservable and not modelled), byte argument at +0x10 (byte store only), third argument at +0x14; ret 0xC. Types: 79 = sound, 125 = creature awake sound, 138 = creature movement sound, 131 = weapon idle sound, 134 = weapon attack sound, 135 = activate loop sound (vtable-resolved). Trace divergences (binary followed): 0x0041e480's trace claims a base-ctor call — the binary contains no call (D1 again); 0x0041e4b0's trace types its argument as a sound-handle object — the binary is the same (dword, byte, dword) store sequence as the other five rows.

Cross-cluster identity confirmed from the binary: G-I reads, G-J writes/creates and G-M constructs the same six sound kinds (79, 125, 131, 134, 135, 138), all with the same (dword, byte, dword) payload triple at +0xC/+0x10/+0x14 and a 24-byte allocation size (= 12-byte header + 12-byte payload).

No canon UB instance encountered: every dereference is behind the lookup/cast null test; the G-J sentinel test reads the caller-supplied argument struct, which the traces also treat as always valid.

## Stages
- [x] Inputs read; exe MD5 verified; worktree HEAD/clean verified; candidate list + verdicts + tree grep recorded (above, before coding)
- [x] Own exe derivation (above; 30/30 rows pinned from the binary)
- [x] Implementation in extra_data.rs (new `ExtraDataTriple` model + `BsExtraData::triple`/`set_triple`; 6 type-only ctors, 6 three-arg ctors, 6 direct compares on BsExtraData; 6 triple reads + 6 triple set-or-remove on ExtraDataList reusing the get_by_type / remove_found / add-at-tail seams; 19 new tests)
- [x] Scoped test on PC (private target A:\tmp\s2t-w27, CARGO_BUILD_JOBS=2): telemetry before the run — free RAM 20.3 GB, A: 98 GB free, C: 30.9 GB free, GPU 36 °C. `cargo check -p fo3_gamebryo_core` clean (only the pre-existing manifest warnings); `cargo test -p fo3_gamebryo_core extra_data` — **65 passed, 0 failed** (46 prior G-A…G-H tests + 19 new; 9 filtered out); full crate run — **74 passed, 0 failed** (baseline 55 + 19 new). Pre-test and pre-commit process checks: another lane's cargo test (PID 2136, multi-crate, different worktree/target — the w27 worktree has no target dir and this lane used the private A:\tmp\s2t-w27) was running on the PC; no cargo/rustc was building against w27 or its private target.
- [x] Commit + record (Improvement #19)

## Commit
**5395d449ece9a8423b63f1de646b1526e0acbbff** on branch port/s2-w27 (parent 171e008), local only, tree clean after commit.
Files: `crates/fo3_gamebryo_core/src/extra_data.rs` only (+638 lines).

## Implemented rows (30)
G-I triple reads (ledger line, VA, kind type): 297 (0x0040ad40, sound 79), 298 (0x0040ad80, creature awake sound 125), 299 (0x0040adc0, creature movement sound 138), 300 (0x0040ae00, weapon idle sound 131), 301 (0x0040ae40, weapon attack sound 134), 302 (0x0040ae80, activate loop sound 135) — as `triple_for_type_<N>` over `triple_or_default`.
G-J triple set-or-remove (ledger line, VA, kind type): 534 (0x004103e0, 125), 535 (0x004104d0, 138), 536 (0x004105c0, 131), 537 (0x004106b0, 134), 538 (0x004107a0, 135), 539 (0x00410890, 79) — as `set_or_remove_triple_for_type_<N>` over `set_or_remove_triple`, creating via the same kind's G-M ctor.
G-K1 type-only ctors (ledger line, VA, kind type): 716 (0x0041d670, ghost 31), 717 (0x0041d690, worn 22), 718 (0x0041d6b0, worn-left 23), 719 (0x0041d6d0, cannot-wear 62), 796 (0x0041eaf0, ignored-by-sandbox 128), 810 (0x0041f010, package start location 24) — as `new_for_type_<N>`.
G-L direct cast-compares (ledger line, VA, kind type): 746 (0x0041dd80, random teleport marker 59), 748 (0x0041dde0, linked reference 81), 751 (0x0041de60, merchant container 60), 753 (0x0041dec0, levelled-creature modifier 30), 757 (0x0041df80, poison 63), 792 (0x0041e9f0, primitive 107) — as `differs_from_<kind>` wrappers over `differs_from_kind_dword_direct` (cast only, NO base compare).
G-M three-arg ctors (ledger line, VA, kind type): 778 (0x0041e420, sound 79), 779 (0x0041e450, creature awake sound 125), 780 (0x0041e480, creature movement sound 138), 781 (0x0041e4b0, weapon idle sound 131), 782 (0x0041e4e0, weapon attack sound 134), 783 (0x0041e510, activate loop sound 135) — as `new_for_type_<N>(id, flag, value)`.

## Excluded rows
None. All 30 rows matched their exe-derived skeletons exactly.

## Notes for the re-audit / flip lane
- G-L is NOT G-H: there is no base-compare call in any of the 6 bodies. The port's `every_direct_compare_ignores_receiver_type` test pins this — under the G-H model that test would fail. Do not "unify" the two helpers in a later refactor.
- G-J trace divergences (binary followed): the validity test in rows 0x004105c0/0x004106b0/0x004107a0 is rendered as a named IsSet/IsValid predicate in the traces but is the same single first-dword != -1 cmp/setne as the other rows; 0x0041e480's trace claims a base-ctor call the binary does not contain (D1); 0x0041e4b0's trace types its argument as a sound-handle object but the binary is the plain (dword, byte, dword) store sequence.
- G-M's first payload store writes the constant -1 to +0xC and immediately overwrites it with the first argument; the intermediate store is unobservable (no read intervenes) and is not modelled.
- G-K1 ctors write no payload bytes in the binary; the port represents the unwritten payload as a zero DWORD (the established convention, cf. the type-55 construction note). Any flip-lane differential test should not assert a payload value for these kinds beyond that convention.
- The G-J byte write touches only the byte at +0x10; the port's `set_triple` preserves the upper 3 bytes of payload DWORD 1, and `every_triple_set_updates_present_entry_in_place` pins it (0x12345600 + flag 0xAB → 0x123456AB). The G-I read likewise takes only the low byte of DWORD 1.
- The G-J allocation-failure path (allocator returns null → null passed to list-add) has no modelled counterpart, as in the G-E slice: Rust-side construction cannot fail.
- No ledger edits, no flips by this lane.

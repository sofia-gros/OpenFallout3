# S2-BESPOKE-8D2-PREP — new-variant decision record (5 rows, ledger-S001)

Lane: S2-BESPOKE-8D2-PREP (VM prep, READ-ONLY — no code, ledger, or PC-worktree edits)
Date: 2026-12-05
Status: **COMPLETE**

## 0. Method and sources

- Binary: `~/workspace/openfallout3/playercam-work/Fallout3.exe`, **MD5 cca1519163124089e768cfe336c416a5 — verified this lane** (matches the brief).
- Every row body AND its entry ctor (plus post-create helpers 0x4223a0 / 0x8e9650 / 0x5e5350 / 0x40ecb0) was disassembled this lane with capstone (script + raw output: `~/workspace/openfallout3/step2-scratch-bespoke8d2-prep/`, files `L*_body.txt`, `L*_ctor.txt`, `L430_post.txt`, `assign_8e9650.txt`, `grow_5e5350.txt`, `remove_40ecb0.txt`). Offsets below are entry-relative; the entry header is 0x0C bytes in every row: `[+0]` vtable, `[+4]` type byte, `[+8]` next-entry pointer. Payload starts at **+0x0C**.
- Port census: repo-wide `git grep` over the port tree on the PC at **int6 @ ef78ff4d69ce22d07aa782f6fdbbe59c89181615** (HEAD verified this lane via ssh-pc.sh, clean status). Line numbers below are int6@ef78ff4 `crates/fo3_gamebryo_core/src/extra_data.rs` lines.
- Starting point: S2-BESPOKE-8-PREP-STATUS.md §3 (R3/R5/R6/R7/R9) and S2-BESPOKE-6-PREP.md §4.1. One prep-era naming trap is corrected in §3.4: the existing port struct `ExtraDataValue10` is **type byte 0x10 (16)**, not type 10 — it is not a variant for L560's type 0x0A.
- Ruling of principle applied (coordinator, issued for 8-D1): a new variant may carry exactly the fields the binary proves canon stores — no more, no less.

## 1. Decision table (coordinator one-pass)

| row | VA | type | binary-proven payload layout | exact proposed new variant | census verdict |
|---|---|---|---|---|---|
| L430 | 0x40cf70 | 0x7C (124) | alloc 0x1C; array object @+0xC = {vtable, buffer +0x10, count +0x14, capacity +0x18}; post 0x4223a0 appends one **u32** (the dword at the argument object's +0xC) if absent | `ExtraGuardedRefData { entries: Vec<u32> }` (empty at creation) | safe |
| L548 | 0x410d30 | 0x02 (2) | alloc 0x10; single ref-counted pointer @+0xC, ctor default 0 | `ExtraCell3D { cell_node: u32 }` (0 = none) | safe |
| L549 | 0x410e20 | 0x01 (1) | alloc 0x14; ref-counted pointer @+0xC (ctor arg, increfed), ref-counted pointer @+0x10 (ctor net default 0) | `ExtraHavok { first_ref: u32, second_ref: u32 }` (one decision with L551) | safe |
| L551 | 0x410f60 | 0x01 (1) | same entry/ctor (created with ctor arg 0); body is the setter for the @+0x10 pointer | (same) | safe-with-named-care (absent+null deref, §3.3) |
| L560 | 0x4116c0 | 0x0A (10) | alloc 0x1C; +0xC i32 state (plain store), +0x10 ref-counted texture pointer, +0x14/+0x18 = 8-byte rect region handed out by pointer (ctor zeroes +0x18 only) | `ExtraCellCanopyShadowMask { state: i32, texture: u32, rect: [u32; 2] }` | safe-with-named-care (flipped-basis getter 0x411790 arms, §3.4; rect +0x14 default gap G1) |

No row is blocked. The only unproven element in the whole batch is one ctor default (G1, §5).

## 2. Census method note (applies to every type below)

For each type id the full port surface was checked at int6@ef78ff4: the enum + type-byte match, the generic offset accessors (`payload_dword_at` L2174, `payload_dword_mut` L2305, `set_payload_dword_at` L2323, `payload_byte_at` L2396, `payload_dword_ref` L2484, `set_payload_float_at` L2513), the `differs` comparator (~L2569–2681), typed getters (~L3819–4460), the `new_for_type_*` builders (~L3058–3310), the test planted-entry builders (~L8599 / L8830 / L12213), and repo-wide `get_by_type(<type>)` uses in all crates. **Headline census result: types 0x7C, 0x02, 0x01 and 0x0A have no variant, no type-byte arm, no builder arm, no accessor arm and no `get_by_type` use anywhere in the repo at int6** (each grep returned empty). The generic accessors fall through to `None`/`false` defaults for a variant with no arm, so adding a variant changes no existing behaviour by itself; the impl lane adds exactly the arms each row's proven trace needs.

## 3. Per-row evidence

### 3.1 L430 — type 0x7C (124) ExtraGuardedRefData
Body 0x40cf70 (one pointer argument): lookup 0x40a4c0(0x7C); absent → alloc **0x1C** (0x86b930), ctor 0x4219b0, add (0x40a320). **Both paths** then call 0x4223a0(entry, arg).
Ctor 0x4219b0 stores: `[+0]=0xdb732c` (vtable), `[+4]=0x7C`, `[+8]=0`, `[+0xC]=0xdb72c8` (vtable of an embedded array object), `[+0x10]=0` (buffer), `[+0x14]=0` (count), `[+0x18]=0` (capacity). The matching dtor (0x421a10, immediately after the ctor) confirms the sub-object at +0xC with buffer/count/capacity at +0x10/+0x14/+0x18.
Post 0x4223a0(arg): `value = dword [arg+0xC]`; linear scan of `buffer[0..count]` (elements are dwords, `[buffer + i*4]`); if found, return; else grow via 0x5e5350 (the array object's append-slot helper: count+1, capacity growth) and store `buffer[count] = value`. Payload = a dynamic array of u32, proven element-exact.
**Proposed:** `ExtraGuardedRefData { entries: Vec<u32> }`, created empty; the row is get-or-create + append-if-absent of the argument object's +0xC dword. (The argument is a pointer despite the ledger SIG spelling it `int` — the body dereferences it at +0xC; the impl lane's fn signature follows the port's value-passing convention for the extracted dword.)
**Census:** zero port presence for type 0x7C (§2). The neighbouring type-0x7C getter 0x40d000 is itself unflipped, so no flipped row touches this type. **Safe.**

### 3.2 L548 — type 0x02 (2) ExtraCell3D
Body 0x410d30 (arg = node pointer): lookup 0x40a4c0(2).
- Arg == 0: if no entry, return; if `[entry+0xC] == 0`, remove the entry (0x40ecb0, flag 1) and return; else fall through to the assign tail with arg 0.
- Arg != 0: if no entry, alloc **0x10**, ctor 0x409570 (no argument), add (0x40a320); fall through to the assign tail.
- Assign tail (both arg values, entry present): `old = [entry+0xC]`; if `old == arg`, done; if `old != 0`, release it (interlocked decrement via [0xd9b064] on old+4, and on reaching zero call the object's vtable+4 destructor); store `[entry+0xC] = arg`; if `arg != 0`, incref via [0xd9b068] on arg+4.
Ctor 0x409570 stores only the header plus `[+0xC] = 0`. Payload = exactly one ref-counted pointer at +0xC (4 payload bytes, alloc 0x10), proven.
**Proposed:** `ExtraCell3D { cell_node: u32 }` (0 = none; the refcount inc/dec and destructor call are the smart-pointer seam the port already uses for modelled pointer fields — cf. the doc convention on flipped `set_data_value_10` at L5506, "replacing a held handle releases the old object, modelled as the value replacement itself").
**Implementation shape:** get-or-create only when arg != 0; the arg==0 + stored==0 case removes the entry; otherwise assign-with-release. No element is unproven.
**Census:** zero port presence for type 2 (§2). **Safe.**

### 3.3 L549 + L551 — type 0x01 (1) ExtraHavok (one decision, two rows)
Ctor 0x409690 (one pointer argument, `ret 4`): stores `[+0]=0xdb57fc`, `[+4]=1`, `[+8]=0`, then establishes `[+0xC] = arg` with the full smart-pointer assign (release old — 0 on fresh allocation — store, incref if non-null), and leaves `[+0x10] = 0` as its net effect (the ctor runs the same release-and-zero sequence on +0x10 with a null source). Alloc in both bodies is **0x14** = header + 8 payload bytes: two ref-counted pointers, @+0xC and @+0x10, proven.
- **L549** 0x410e20 (arg = value pointer): arg == 0 → if an entry exists, remove it (0x40ecb0, flag 1); if no entry, return. Arg != 0 → if no entry, create via ctor(arg) + add (0x40a320); if present, smart-assign the value into **+0xC** via 0x8e9650 on entry+0xC (0x8e9650 disassembled this lane: compare, release old on refcount zero with vtable+4 destructor, store, incref — the canonical ref-counted assign).
- **L551** 0x410f60 (arg = value pointer): if arg != 0 and no entry, create via ctor(**0**) + add. Then, on every path that reaches it, smart-assign the value into **+0x10** inline (same release/store/incref sequence on `[entry+0x10]`).
**Proposed:** `ExtraHavok { first_ref: u32, second_ref: u32 }`, both 0 at creation except that L549's create path seeds `first_ref` from its ctor argument. L549 is the +0xC setter (with the null-removes rule), L551 is the +0x10 setter.
**Named care (L551, carried over from prep, owner UB class):** if arg == 0 **and** no entry exists, L551 does not create and does not return early — it falls into the assign tail with `entry == NULL` and dereferences `[NULL+0x10]`. That is canon undefined behaviour on a null entry (the absent+null case); per the owner's standing ruling, UB is outside the 100% target — the port models the defined paths only (arg==0 + absent = no-op) and the impl lane records the UB case, it does not reproduce a crash. This does not affect the variant decision.
**Census:** zero port presence for type 1 (§2). The two neighbouring type-1 getters (0x410f00 reading +0xC, 0x411020 reading +0x10) are both unflipped, so no flipped row's behaviour can change; when they are implemented they read exactly the two fields proposed here. **Safe (L549) / safe-with-named-care (L551, the UB case above only).**

### 3.4 L560 — type 0x0A (10) ExtraCellCanopyShadowMask
Body 0x4116c0 (args: state i32, texture pointer, out-rect pointer; `ret 0xC`): lookup 0x40a4c0(0x0A).
- State == 0: if an entry exists, remove it (0x40ecb0, flag 1); return (the out-rect is **not** written on this path).
- State != 0: if no entry, alloc **0x1C**, ctor 0x4098a0(state, texture), add (0x40a320); if present, store `[entry+0xC] = state` (plain dword store) and smart-assign the texture into **+0x10** via 0x8e9650 on entry+0x10. Both sub-paths then write `*out_rect = entry + 0x14`.
Ctor 0x4098a0(state, texture) (`ret 8`): `[+0]=0xdb5808`, `[+4]=0x0A`, `[+8]=0`, `[+0xC] = state` (plain store, no refcount), `[+0x10] = texture` via the release/store/incref sequence, `[+0x18] = 0`. It does **not** store +0x14 (see G1). Payload = 0x10 bytes: { state i32 @+0xC, texture ref-counted pointer @+0x10, rect region @+0x14..+0x1B (8 bytes, handed out by pointer) }, proven except the +0x14 default.
**Proposed:** `ExtraCellCanopyShadowMask { state: i32, texture: u32, rect: [u32; 2] }` — `rect[0]` is the +0x14 dword, `rect[1]` the +0x18 dword (ctor default 0, proven). The row's out-rect becomes a reference to `rect` in the port's model.
**Census:** zero port presence for type 0x0A (§2) — with one trap avoided: the existing `ExtraDataValue10` (struct L1685, type-byte arm L2145) is **type byte 0x10 = 16 decimal**, a different type; its name is hex-spelled. It must not be reused or renamed for this row, and the new variant must not be named `…10` in a way that collides (the proposed name above carries no number).
**Named care:** the canon getter 0x411790 (ledger line 561) is marked 合格, but its port fn (`linked_outputs_for_type_10` on its original basis) does **not** exist at int6 (grep empty this lane; cf. S2-REHOME-BESPOKE-4-ANALYSIS-STATUS.md §STAY-1, which kept the row off int6 precisely because type 0x0A had no storage for its +0x10 read and +0x14 address-out). This new variant supplies exactly that storage: when 0x411790 is rehomed onto int6, the impl lane adds the `payload_dword_at` arm @+0x10 → `texture`, the `payload_dword_at` arm @+0xC → `state as u32`, and the `payload_dword_ref` arm @+0x14 → `&rect[0]`. No int6 flipped row changes behaviour (none reads type 0x0A today). Subject to that rehome note: safe-with-named-care.

## 4. Interaction census summary

- **Flipped rows touching types 124 / 2 / 1 / 10:** none at int6@ef78ff4 (repo-wide greps for the type ids, variant names, and `get_by_type` uses all empty; §2). The single ledger-合格 neighbour, 0x411790 (type 0x0A), has no port fn at int6 and is dealt with in §3.4.
- **Generic arms:** a new variant with no arms falls through to the existing `None`/`false` defaults in every generic accessor and in `differs` (whole-struct compare once an arm is added by the impl lane). No save_size/serialization path exists per-type for these ids (the only `save_size` in the file, L478, is `ExtraPackage`'s own method).
- **Test struct literals / planted builders:** none exist for these types (builder tables at ~L8599/L8830/L12213 have no arms for 1, 2, 10 or 124), so no test code needs compile-level repair when the variants are added; the impl lane adds arms only where a flipped-or-new row's proven trace requires them.

## 5. Rows/gaps that do NOT prove cleanly (named, not guessed)

- **G1 — L560 rect dword at +0x14 (type 0x0A):** the rect region's existence and size (8 bytes at +0x14, out-pointer + the flipped-basis getter's address-out) and the +0x18 dword's ctor default (0) are proven, but the ctor **never stores +0x14** — its creation default is whatever the allocation held and is **not proven** by this row/ctor pair. The proposed `rect: [u32; 2]` therefore defaults `rect[0]` to 0 as a port modelling choice, explicitly not a binary-proven default; if a later row proves a different +0x14 writer/default, the field's default — not its existence or offset — is what changes.
- Everything else in the 5 rows proved element-exact (alloc size, every ctor store with offset/width/source, every read/write by the row bodies and their post helpers, and the payloads' other readers via the §2 census). L551's absent+null null dereference is canon UB, handled per the owner's standing UB ruling (§3.3), not a layout gap.

## 6. Summary for the coordinator

- 5 rows, **one decision batch, 4 new variants** (type 1's variant serves two rows): `ExtraGuardedRefData { entries: Vec<u32> }`, `ExtraCell3D { cell_node: u32 }`, `ExtraHavok { first_ref: u32, second_ref: u32 }`, `ExtraCellCanopyShadowMask { state: i32, texture: u32, rect: [u32; 2] }` — each carrying exactly the binary-proven fields.
- Verdicts: L430 safe, L548 safe, L549 safe, L551 safe-with-named-care (canon UB on absent+null, outside the 100% target), L560 safe-with-named-care (0x411790 rehome arms; G1's unproven +0x14 default).
- Corrections recorded: prep's "0x10 payload bytes" for L430/L560 are the full payload widths and are now element-exact (L430 = one dynamic u32 array object, not four loose dwords; L560 = state + smart pointer + 8-byte rect); `ExtraDataValue10` in the port is type 0x10 (16), unrelated to L560's type 0x0A.
- Scratch: `~/workspace/openfallout3/step2-scratch-bespoke8d2-prep/` (per-function disassembly `L*.txt`, helper disassembly, census commands in this file §0/§2). READ-ONLY lane: no code, ledger, or PC-worktree changes were made (PC access was `git grep`/`Get-Content` only; the one scratch file written on the PC was `A:\tmp\census8d2*.txt` from grep output).

## Status: COMPLETE — decision record delivered.

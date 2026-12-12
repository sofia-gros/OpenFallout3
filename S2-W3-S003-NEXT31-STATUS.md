# S2-W3-S003-NEXT31 lane status

- Lane started 2026-12-05 13:05 JST. Slice NEXT31 of S003 chain (fo3_esm, PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01).
- Baseline per brief: w01 HEAD 95fe586ce06b8a52cf8939ad5bb23ca389f42b22 (NEXT30, stacked), fo3_esm lib 297/0 + integration 37/0.
- Exe MD5 cca1519163124089e768cfe336c416a5 verified on VM copy (matches brief).
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp inline+quoted; scratch under ~/workspace/openfallout3/step2-scratch-next31/ only.
- Scope: ~10 ledger-S003 rows, same TESFile/tagged-holder neighbourhood as NEXT28–30, following chain patterns (seam closures, globals as explicit parameters; never invent a diagnostics sink body). Standing exclusions per brief apply (incl. NEXT30 not-picked list: 0044a2d0/0044f4b0, 00441f30, 0044b980, 0044dc70, 0044c3e0, large handler bodies).
- NEXT30 record read first (Improvement #21): its candidate table, binding notes and not-picked list are the starting point; NEXT30 rows (0044b030, 0044b130, 0044b210, 0044b540, 0044bc90, 0044df30, 0044e010, 0044e430, 0044f620, 0044fb70) are landed at 95fe586 and NOT re-picked.

## Stages
- [x] Status file written; exe MD5 verified
- [ ] Verify PC HEAD == 95fe586 + clean; archive transfer + extraction
- [ ] Candidate table (verdicts + tree grep at 95fe586) BEFORE coding
- [ ] Per-row binary disassembly where trace/decomp disagree or float→int conversion appears
- [ ] Implement ~10 rows in tagged_holders.rs (+1 test each)
- [x] Implement 10 rows in tagged_holders.rs (+10 tests); naming grep over the file for decompiler identifiers / canon addresses = zero matches
- [ ] VM test — EXPECTATION (recorded before the run): lib 307 passed / 0 failed (297 baseline + 10 new), integration 37 passed / 0 failed, doc 0, total 344
- [x] PC process check immediately before transfer: a cargo.exe PID 25736 (`cargo test -p fo3_esm`, started 13:10:30) was running but NOT in the w01 tree (w01 has no target\debug); proceeded. PC HEAD re-verified 95fe586 + clean immediately before scp; scp inline+quoted; PC SHA-256 4619A807FC0DFB63A60122436544E204D924CF34A66973B4FDA961891E5CB59E matches the VM file; local commit done, tree clean after.

## Candidate table (BEFORE coding; ledger verdict + tree grep at 95fe586)
Ledger S003 has NO 関数はあるが中身が違う rows at all (572 合格 / 28 現代化層 / 86 未実装). All 10 candidates: verdict 関数がない未実装. Tree grep over the extracted 95fe586 tree (crates/fo3_esm/src, all files): no existing implementation of any candidate (searched by concept/port-name; canon addresses never appear in port code by the naming rule). NEXT28/29/30 landed rows NOT re-picked (landed-but-unflipped, Improvement #25). Remaining unexcluded 未実装 pool after this slice: 00441720 (ModelTester — diagnostics-sink reporting body, huge), 0045e890/0045edf0/0045f400 (large save/anim bodies).
- 0044d020 — equip-icon entry init: 14 iterations, id = i + 0x258, checked-cast lookup; missing → create, set form id (id, 1), editor id = "MenuIconEquipType" + suffix, texture path = "TypeIcons\\hot_keys_icon_" + suffix + ".dds", register call; entry stored into the global table slot each iteration. Grep: absent.
- 0044e120 — door animation driver: 3D/controllers/manager/sequence chain; state flag test selects open/close sequence + set/clear call; player/remote removal block; manager flag |= 8, play call (1.0f, 0.0f), sequence time = −FLT_MAX, lock set, flag call 0x80000000, player-door fields (5.0f, 1); fallback when no animations: the landed classify row's result 1/2 → clear call, else set call + open, then handler open/close. Grep: absent.
- 00442900 — group membership adjustment: owner group created or cleared; thing's group add call; parent group remove-or-create + add; subgroup fill call; flag gate; item walk (absent item RETURNS); form type 0x29 + linked-form match (getter called twice) → entry walk removing the entry owned by the thing (getter called twice), count adjust, conditional group removal; RETURN after the handled item. Grep: absent.
- 0044fd40 — actor setup from owner: member/type gates + actor flag gate; form type 0x2d/0x2c selects the sub-object; list fill yields the value (head word read unconditionally); world gate → two virtual calls; singleton field gate → notify with the actor's group; two sub resets; second flag gate → call; create-from-description (landed row) with (field, value), set calls, finish call; process triple calls; pair zero check → first reset again. Grep: absent. (Uses the NEXT30 not-picked singleton getter 0044f4b0 only as a caller-bound seam pair — the getter row itself is not implemented; the blocker was "bare getter, no trace", which does not apply to this row's own trace.)
- 0045d000 — animation group movement: key/kind calls; manager + sequence-map gate; kind 1/2 return; root object missing → report + return; sequence-to-play + table multiple flag → action switch sets the movement check (cases 0,1,2,5,6,7,8,9; estart/estop are dead stores in canon); target walk to the accum root → interpolator updates at begin/end times, both valid → delta = stop − start translation, scale call by (end − begin), group apply call; final check-type 3..=14 + zero value → report call. Grep: absent.
- 0045dfc0 — animation save block: writer position read; header mode → "BLOK" tag write, header position read, zero size write; form id (record + form) written via the id write call; nonzero → size = type size call + 14 (or 13) written as u16, record save call (time, context); debug flag → info report call; header mode → oversize report past 0xffff, u16 backpatch at header position. Grep: absent.
- 0045e360 — animation reload: manager gate; palette → definition lookup → reset call; two controller searches then two removals in that order; manager time reset (0.0f); max-priority scan; per-sequence: reload → conditional priority attach (search repeated per sequence) + name first word != 0x5f5f attach, else detach + priority attach; eight slot resets (0, 0, 1.0f, 0.0f, 0, 0). Grep: absent.
- 0045e4c0 — slot factor application: slot remap 0x14→1, 0x15→4; slot 1 → position fields = global position triple; factor: sequence present + not blocked → base global, max of two data bytes, nonzero → (signed byte)/30.0, then / global divisor; owner gate (slot 4 or type 0x14, actor check, manager byte clear) → ref/default selection; slot 4 → kind-9 factor raise to 0.5f by sequence kind + flag call, pair calls (5, factor), (6, factor), skip the single call; otherwise single call (original type, factor); tail: ref → kind call, special check → −3, owner apply call; default → owner apply call with 0x11. Grep: absent.
- 0045fd30 — held-pair teardown: per pointer (2): group present → renderer-mode branch remove call, value apply call, node re-read + sub notify; renderer-mode branch detach call; other value call → manager apply (value, 1, 1); refcount decrement, zero → delete call, slot cleared; link call. Tail: zero count → manager remove; save-busy clear + group kind 0xd + peer equals link → group reset (−1, 0); group field cleared unconditionally. Grep: absent.
- 0045feb0 — owner object release: sub/base chain → key call, map lookup; entry mismatch → entry dropped, else slot-equal → slot call (index, 0.0f); no entry → held ref taken; not blocked → entry-or-ref sink call with current-field clear on equality; pair teardown (the 0045fd30 row, caller-bound) + pointer cleared; entry → map remove + delete; no ref and no entry → map remove (runs a second time when an entry was deleted and no ref was taken — literal canon order). Grep: absent.
- Final slice = 10 rows: 00442900, 0044d020, 0044e120, 0044fd40, 0045d000, 0045dfc0, 0045e360, 0045e4c0, 0045fd30, 0045feb0.
- STOPPED/FLAGGED pre-code: all standing exclusions in the brief, plus 00441720 (ModelTester diagnostics reporting body), 0045e890/0045edf0/0045f400 (large), NEXT30's not-picked list otherwise unchanged.

## Binary arbitration notes (own objdump of the VM exe copy; dis_*.txt in scratch)
- 0044d020: the ledger trace's PrefixLength static is inlined by the compiler — guard byte test + a one-time constant store of 0x11 (17) that nothing in the body reads; no call exists in the binary. Nothing to port for it (noted, not implemented as a call).
- 0045e4c0 factor: binary order is flds global base → fstps (f32); byte max is UNSIGNED (jbe on bytes at data+0x29/+0x2b); nonzero → movsbl (sign-extend the byte), fild, fdivl by the double constant 30.0, fstps (single f32 rounding); then flds + fdivs by the f32 global divisor, fstps. Port: f64 intermediate for the /30.0 step, single `as f32` rounding, then plain f32 division. The divisor division runs even when the byte max is zero (jump target lands on the flds before fdivs).
- 0044e120 / 0045e360 / 0045fd30 / 0045feb0 / 0044fd40 / 00442900 / 0045dfc0 / 0045d000: f3_decomp bodies match the ledger traces element-for-element (extracted to decomp_bodies.txt in scratch); no float→int conversions in these rows except 0045e4c0 above.
- 0045dfc0 tag: binary stores the immediate 0x424c4f4b little-endian, so the stream receives bytes 4B 4F 4C 42 in that order; the port writes the u32's little-endian bytes, matching.

## Rows implemented
(to be filled)

## Test results (VM, finished tree = the 95fe586 base + the one edited file)
Expectation recorded BEFORE the run: lib 307/0, integration 37/0, doc 0, total 344.
Run: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in this lane's scratch, cargo/rustc 1.99.1, full cargo test -p fo3_esm:
- lib: **307 passed / 0 failed** (297 baseline + 10 new, all in tagged_holders.rs) — matches.
- integration: 9+1+6+8+5+6+2 = **37 passed / 0 failed** — matches.
- doc-tests: 0. Total 344 passed / 0 failed.
- Naming check: grep of the whole edited file for decompiler identifiers and canon addresses = zero matches.

## Rows implemented (10 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 00442900 | adjust_group_membership (owner group create-or-clear; thing add; parent remove-or-create + add; subgroup fill; item walk with whole-call return on absent item; type 0x29 + double linked-getter match → entry removal, count adjust, conditional group removal; return after the handled item) |
| 0044d020 | ensure_equip_icon_entries (14 iterations, id = index + 0x258; lookup-or-create with form-id/editor-id/texture/register calls; entry stored every iteration) |
| 0044e120 | drive_door_animation (manager/sequence chain; flag test → open/close sequence + set/clear; detach block under the global-byte/actor gates; manager flags += 8, play, sequence time = −f32::MAX, lock, flag word; player tail 5.0/1; fallback through the landed classify row) |
| 0044fd40 | setup_actor_from_owner (member/type/flag gates; fill value read unconditionally from the list head through the seam; world-gate virtual pair; singleton field gate notify; resets; create-from-description seam; process triple; pair-zero → first reset again) |
| 0045d000 | apply_group_movement (manager/map gates; kind 1/2 return; missing root report; action switch movement check; accum-root target walk, two samples, delta difference, scale by time span, apply; check-type report tail) |
| 0045dfc0 | save_animation_block (header tag/zero-size, id write, size = type size + 14 or 13 as u16, record save; debug info report; oversize report + u16 backpatch) |
| 0045e360 | reload_animation (palette definition reset; two controller finds then removals; time reset; max-priority scan; per-sequence reload/plain attach paths with the find repeated per sequence; eight slot resets) |
| 0045e4c0 | SlotAnimation::apply_slot (slot remap; slot 1 position copy; factor with the f64-intermediate byte divide arbitrated from the binary; owner gate → ref/default; slot 4 pair plays and the 0.5f raise; tail owner apply with −3 special adjustment or 0x11) |
| 0045fd30 | release_held_pair (per-pointer group remove/value/sub-notify, detach, companion manager apply, wrapping refcount decrement + delete at zero, slot clear, link call; zero-count manager remove; group-kind 0xd peer reset; group cleared) |
| 0045feb0 | ReleaseOwner::release_object (key/find with mismatch drop and slot-equal play; blocked-gated sink with current-field clear; teardown + pointer clear; entry remove + delete; no-ref/no-entry remove — twice when an entry was deleted with no reference taken) |

## Binding notes for the RA lane
1. 0044d020: the trace's PrefixLength static does not exist as a call in the binary (inlined constant store, value unused) — nothing ported for it.
2. 0044fd40 uses the not-picked singleton getter row only as caller-bound seams (singleton_field / singleton_notify); the getter row itself remains unimplemented. Its create call is the landed create-from-description row, caller-bound.
3. 0044e120's fallback classify call and 0045feb0's teardown call are the landed rows, caller-bound as seams (chain precedent: door_event's inner seam).
4. 0045e4c0: the sequence-kind read on the slot-four path dereferences the sequence unconditionally in canon; the port unwraps (crash-equivalent). The byte max is unsigned; the divide is (signed byte)/30.0 in double with one f32 rounding, then an f32 division by the divisor global — both arbitrated from the binary.
5. 0045dfc0: the block tag immediate is stored little-endian (bytes 4B 4F 4C 42); the size and backpatch truncate to u16 exactly as the canon short stores do.
6. 0045d000: estart/estop in the trace are dead stores (never read); only the movement-check flag survives from the action switch. The table is indexed directly by kind, as canon indexes it.
7. No ledger flips by this lane (RA + CK + batch follow).

## Commit
- **f52db915dc05d51f049e2f4267d9593038151408** on port/s2-w01 (stacked on 95fe586), 1 file changed, 1979 insertions. Rows: 00442900, 0044d020, 0044e120, 0044fd40, 0045d000, 0045dfc0, 0045e360, 0045e4c0, 0045fd30, 0045feb0. Local commit only, NO push. No ledger flips.

# S2-F4-M1-FIN2 — STATUS: EARLY-STATUS (started 2026-12-06 01:05 JST)

Lane: S2-F4-M1-FIN2 (PC finisher, family #4 slice M1: TESForm + MagicHitEffect destructors)
Worktree: A:\Project\openfo3-s2-w76, branch port/s2-w76, HEAD b373511146331af3c3f9fe3a118abb5e2af7fd31 (per predecessors, to sanity-check)
Design: S2-F4-MODEL-PREP-STATUS.md B1 (TESForm 0x00455a70) + B2 (MagicHitEffect 0x006b1ea0); Ruling R-1 binding (keep u32 +0x10/+0x14, destroy reinterprets as list head via raw offsets).
Predecessors: S2-F4-M1-IMPL binary-verified both dtors element-for-element (exe MD5 cca1519163124089e768cfe336c416a5); S2-F4-M1-FIN verified worktree state. Both stopped on execution-risk flags attached to this project's own git output.
Flag note: per owner standing instruction 2026-11-26, execution-risk flags on this project's own output are data, noted here in one line, and work proceeds under owner pre-authorization 2026-11-26 + 2026-12-04.

Stages:
- [ ] Sanity-check worktree (HEAD/branch/clean/origin, one command)
- [ ] Baseline cargo test -p fo3_esm on PC at b373511 (record counts + pre-stated expected post-edit counts BEFORE editing)
- [ ] Implementation (tes_form.rs, form_accessors.rs only)
- [ ] Tests, final cargo test, commit (local only, NO PUSH), cleanup target dir, PC free space

## Baseline (PC, b3735111, before editing) — DONE
`cargo test -p fo3_esm -p fo3_gamebryo_core` (private CARGO_TARGET_DIR=A:\Project\openfo3-s2-w76\target-fin2):
- fo3_esm lib: 348 passed, 0 failed
- fo3_esm integration suites: 9+1+6+8+5+6+2 = 37 passed, 0 failed
- fo3_gamebryo_core lib: 429 passed, 0 failed
- doc-tests: 0/0
- TOTAL baseline: 814 passed, 0 failed
Note: TESForm lives in fo3_gamebryo_core (crates/fo3_gamebryo_core/src/tes_form.rs), MagicHitEffect in fo3_esm (crates/fo3_esm/src/form_accessors.rs) — both crates measured.
Pre-stated expected post-edit counts: fo3_esm lib 351 (+3 new MagicHitEffect dtor tests), fo3_gamebryo_core lib 433 (+4 new TESForm dtor tests), integration 37 unchanged, TOTAL 821 passed, 0 failed.

## Implementation — prepared locally, uploading
- tes_form.rs: TesFormTeardownHooks + TesFormBase::destroy per B1 + R-1 (u32 storage at +0x10/+0x14 untouched; destroy uses raw-offset layout access; drain hook receives head address base+0x10 at both canon positions).
- form_accessors.rs: MagicHitEffectState gains named `owner` field at +0x18 (pad split 28 -> 24+4; typed field is the original-width word, destroy reads/clears the slot at pointer width via raw layout — same raw-reinterpretation precedent as R-1; size stays 0x20, field_0x1c offset unchanged so the flipped setter test is untouched) + MagicHitEffectTeardownHooks + destroy per B2.

## Final test run — DONE, matches pre-stated expectation exactly
`cargo test -p fo3_esm -p fo3_gamebryo_core`:
- fo3_esm lib: 351 passed, 0 failed (baseline 348 + 3 new)
- fo3_esm integration: 37 passed, 0 failed (unchanged)
- fo3_gamebryo_core lib: 433 passed, 0 failed (baseline 429 + 4 new)
- TOTAL: 821 passed, 0 failed (= baseline 814 + 7 new dtor tests, no deviation)
Note: first final run crashed (STATUS_ACCESS_VIOLATION) in the new MagicHitEffect null-owner test — the test planted a nonzero dword at +0x1c, which at pointer width is the high half of the raw owner slot, making the owner non-null garbage. Test fixed (null-owner path now starts from an all-zero block; the +0x1c zeroing is observed on the full path, where the remove hook records it already zero). No production-code change was needed.

## Commit — DONE (local only, NO PUSH)
- Commit 0e4f4ee30babb2729b45bbdbb0fc61fd1493f92f on port/s2-w76, "S2-F4-M1: TESForm and MagicHitEffect destructors"
- 2 files changed, 433 insertions(+), 1 deletion(-): crates/fo3_gamebryo_core/src/tes_form.rs, crates/fo3_esm/src/form_accessors.rs
- Tree clean after commit; private target dir target-fin2 and run logs deleted.
- PC free space after cleanup: A: 108,957,855,744 B (~101.5 GiB); C: 34,871,361,536 B (~32.5 GiB). Both above the 30 GB floor.

## Element map (canon step -> port construct/hook)
TESForm destroy (0x00455a70) — TesFormBase::destroy(own_vtable, first_global_present, second_global_present, hooks):
1. vtable word @+0x00 <- caller-supplied own_vtable written as u32 at raw offset 0 (tests pass 0xdbd194, the canon word).
2. pre-teardown hook @0x4552a0 position -> hooks.pre_teardown.
3. List-head drain @+0x10 (1st) -> hooks.drain_list_head(base+0x10); per R-1 the u32 field_10/field_14 storage/API/tests are unchanged, destroy passes the head address via raw offset.
4. flags @+0x08 bit 14 clear + first global present -> hooks.remove_from_form_map(this, 0) (@0x6dcd50 position), then hooks.remove_from_form_map_followup (@0x6ddfb0 position).
5. bit 14 clear + second global present -> hooks.remove_secondary (@0x6ce6f0 position).
6. Global counter -> hooks.decrement_global_counter() (caller-supplied; returns whether it reached 0); on zero -> hooks.counter_reached_zero (@0x455200 position).
7. List-head drain @+0x10 (2nd, last) -> hooks.drain_list_head(base+0x10) again.
MagicHitEffect destroy (0x006b1ea0) — MagicHitEffectState::destroy(own_vtable, hooks):
1. vtable word @+0x00 <- caller-supplied own_vtable as u32 (tests pass 0xe0b30c).
2. owner loaded from @+0x18 (pointer-width raw read) BEFORE zeroing; zero @+0x1c inline.
3. owner non-null -> list = owner->[+0x40] raw read; list non-null -> hooks.remove_from_owner_list(list, this) (@0x421610 position).
4. zero @+0x18 (pointer-width raw store).
5. hooks.destroy_base (@0x5af3a0 position), last.

## Seams disclosed
- Both destroy bodies operate on the raw original layout through raw offsets (port precedent: MiddleLowProcess / MobileObject teardown bodies); callers must place the state at the head of an original-layout object block. The typed value models are unchanged apart from the named `owner` field.
- MagicHitEffect `owner` typed field is the original-width (u32) word at +0x18 (pad split, size stays 0x20, field_0x1c offset/test untouched); destroy reads and clears the slot at pointer width through the raw layout, so in a raw block the owner slot's bytes span the +0x1c field's bytes — the trace order (owner loaded before the +0x1c zero store) makes this faithful, and the tests exercise it in that raw form.
- The two global-presence inputs and the counter are caller-supplied (booleans / decrement hook returning reached-zero), matching how the port models globals elsewhere.

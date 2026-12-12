# S2-REHOME-BESPOKE-3-XD — STATUS

Lane: S2-REHOME-BESPOKE-3-XD-IMPL (PC implementation, extra_data XD slice of BESPOKE-3 re-home)
Worktree: A:\Project\openfo3-s2-w48, branch port/s2-w48, base int6 port/int-20261205 @ 2a273f9ae072ba94471b7d3d4e79415b330a966d (INT-24 head — to verify in clone)
Target: private A:\tmp\s2t-w48, CARGO_BUILD_JOBS=3
Analysis: S2-REHOME-BESPOKE-3-ANALYSIS-STATUS.md — verdict RE-HOME 22/25; this slice = 3 extra_data rows, all class A, zero new arms, expected +3 tests.

## Scope (3 rows, extra_data.rs ONLY)
- L345 0x40baf0 — class A wrapper `mask_matches_type_14_payload_byte`: get_by_type(14) -> payload_byte_at(0xC) (ExtraIntValue0E arm exists). PIN: carry cd75122 FIX body — absent branch returns (mask & 1) != 0, NOT da5c94a's None => false. Both parities pinned in test.
- L591 0x412450 — class A re-expression `key_present_in_type_29_linked_list`: get_extra_follower() -> followers.iter().any(|&f| f == key); absent -> false. Analysis §2 trace argument + §6.4 correspondence (followers = chain node keys in list order; existence predicate, order-independent; empty Vec <-> null head). If int6 model reading contradicts, STOP this row only.
- L480 0x40e170 — class A wrapper `remove_effect_types_for_flag_source`: ungated remove_by_type(66), (61), (65) in order, then remove_by_type(18) only if source_dword sign bit set. PIN: ungated remove_by_type, NOT remove_by_type_if_present (§6.3, L337 precedent).

Baseline: fo3_gamebryo_core @ int6 2a273f9 = 259 passed / 0 failed (expected). Post-edit expectation: exactly 262/0.
Naming: descriptive names only — no decompiler identifiers, no canon addresses in code/comments/tests.
No ledger edits. Local commit only, no push.

## Stage log
- [x] Stage 0: early status written (this file); analysis + GEN/RA/FIX/RA-FIX records read.
- [x] Stage 1: w48 local clone created, HEAD verified = 2a273f9ae072ba94471b7d3d4e79415b330a966d, branch port/s2-w48, git identity set (sofia-gros <sofiagros4@gmail.com>), tree clean at clone.
- FLAG NOTE: the clone command's tool result (this project's own git output) was flagged by an execution-risk check. Per the owner's standing pre-authorization (2026-11-26 / 2026-12-04) recorded in this lane's brief, this is noted here and work CONTINUES.
- [x] Stage 2: baseline cargo test -p fo3_gamebryo_core = **259 passed / 0 failed** exactly. Telemetry before run: RAM free 16137 MB, A: 84.2 GB free, C: 32.8 GB free (both >= 30 GB floor), no cargo/rustc against w48.
- [x] Stage 3: implemented 3 rows + 3 adapted tests in extra_data.rs only (diff +92/-0, additions only, no existing body/arm/struct/test modified). Wrappers appended to the re-homed-rows impl block; tests landed in the existing rehome test module. Naming grep over the diff: no FUN_/DAT_/Cls_, no canon addresses.
  - L345 `mask_matches_type_14_payload_byte`: get_by_type(14) -> payload_byte_at(0xC).unwrap_or(0) (arm always Some for the type-14 variant); absent -> (mask & 1) != 0 (cd75122 FIX body carried). Test pins absent both parities (0xFF true, 1 true, 0xFE false, 0 false) + present path (planted ExtraIntValue0E::new(0x12): 0x02 true, 0xED false, 0 false).
  - L591 `key_present_in_type_29_linked_list`: get_extra_follower() -> followers.iter().any(|&f| f == key); absent -> false. Test: absent false, empty followers false, [3,0,7] finds 3/0/7 and misses 4.
  - L480 `remove_effect_types_for_flag_source`: ungated remove_by_type(66), (61), (65), then (18) iff source sign bit. Test plants 66/61/65/18 + type-20 control (ExtraRagDollData), first call (sign clear) keeps 18 + control, second call (sign set, after first removals — the ungated-seam discriminating case) removes 18, control survives.
- [x] Stage 4: post-edit run = **262 passed / 0 failed** exactly (259 + 3). Telemetry before run: RAM free 16608 MB, A: 83.8 GB, C: 32.8 GB, no cargo/rustc against w48. Filtered re-run confirms the 3 new tests by name, all ok.
- [x] Stage 5: committed (below). Pre-commit check: HEAD still 2a273f9, only extra_data.rs modified, no cargo/rustc against w48. No ledger edits; no push.

## COMMIT (recorded immediately after committing, Improvement #19)
- **Commit: 6a99620b76a7382865284fc3c4afda640bb576e9** on port/s2-w48 (parent 2a273f9ae072ba94471b7d3d4e79415b330a966d, INT-24 head).
- Diff scope: 1 file, +92/-0 — crates/fo3_gamebryo_core/src/extra_data.rs only. Tree clean after commit.
- Rows (3): L345 0x40baf0 (`mask_matches_type_14_payload_byte`, cd75122 FIX basis), L591 0x412450 (`key_present_in_type_29_linked_list`, re-expression onto ExtraFollower.followers), L480 0x40e170 (`remove_effect_types_for_flag_source`, ungated remove_by_type).
- Test evidence: baseline 259/0 -> post-edit 262/0 (fo3_gamebryo_core, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w48).
- DONE. Ready for independent RA (re-judgement surfaces: analysis §6.1 lookup seam on int6 get_by_type, §6.2 L345 FIX basis, §6.3 ungated remove pin, §6.4 L591 followers/chain correspondence).
  - int6 conventions verified from the tree: list.add(ExtraData::Variant(...)), get_by_type(u8 decimal), payload_byte_at(0xC) -> Option<u8> (ExtraIntValue0E arm = value as u8), get_extra_follower() -> Option<&ExtraFollower>, FormRef = u32, remove_by_type ungated @251.
  - L591 correspondence check: int6 ExtraFollower { followers: Vec<FormRef> } ctor comment "ctor allocates the follower list; save-size counts non-null items" and planted-payload helper reads type 29 payload as followers[0] — consistent with the analysis §2/§6.4 correspondence (followers = chain node keys in list order). No contradiction found; row proceeds.
  - CORRECTION to analysis §2 L480 test note: it says the type-20 control is ExtraIntValue15, but on int6 ExtraIntValue15's type byte is 0x15 = 21 (type_id() arm verified), and decimal type 20 = 0x14 = ExtraRagDollData (verified: type_id arm, typed getter get_extra_rag_doll_data @0x14, planted table "20 => ExtraRagDollData"). The w27 test's control is type byte 20, so the adapted test plants ExtraRagDollData::new(0) and asserts get_by_type(20) — the control's role (unrelated type survives) is unchanged.
Flags: one execution-risk flag on this project's own git output (clone result) — noted at Stage 1, work continued per owner pre-authorization. No other flags.

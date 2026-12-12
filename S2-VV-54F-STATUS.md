# S2-VV-54F STATUS — finisher for VV-54 (canon file src/f3staging/f3blk_00480000_o2.cpp, ledger-G012)

Lane start 2026-12-07 19:01 JST. Owner pre-authorization noted in brief (project's own git/build/test pre-authorized) — proceeding with clone/edits/tests/commit.

## Setup (done)
- Clone: `git clone --local` from ~/workspace/openfallout3/vm-drafts/b108 (its checked-out branch is nextwave-b108-draft @ 62276b3 "B108 draft: 217 rows" — the B108 draft commit named in the brief; the branch name vm-drafts/b108 does not exist in that tree, the commit hash matches exactly). Clone at ~/workspace/openfallout3/vv-54f/clone, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git user.name 'sofia-gros' / user.email set.
- Scratch: ~/workspace/openfallout3/vv-54f/

## 00483b00 binary extraction (done, IMPORTANT finding)
- Source binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, SHA-256 03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107 (matches brief).
- PE: image base 0x400000; VA 0x00db38b8 → RVA 0x9b38b8 → .rdata file offset 0x9b22b8.
- Bytes there: `00 00 80 BF 00 00 00 00` followed by an unrelated string at +8 ("GAME EFFECTS: Unknown EffectSetting encountered when loading EffectItem in actor effect '%s'").
- The dword 0xbf800000 is NOT a valid string pointer. Canon source declares this datum as `extern float` (f3blk_00480000_o2.cpp line 25214, directly above the 00483b00 body), and the bytes decode as f32 **-1.0** exactly.
- Conclusion: VV-54's "global string-pointer swap" description is mistaken — the head assignment is `previous = value; value = -1.0f` (float fields in canon). The value is definitively sourced from the binary (not guessed), so the fix is applied with the float constant -1.0 and full provenance, rather than held. Flagged for the re-audit lane / coordinator.

## 0049f740 spec conflict (found while verifying against canon)
- VV-54 fix spec #12 claims canon's empty-length case returns false without setting. Canon source lines 4587-4602 show the length gate wraps ONLY the case-insensitive compare: empty length skips the compare, then Set is called and true is returned. The existing port code already does exactly that. Applying spec #12 as written would CREATE a mismatch. → Spec #12 NOT applied; port left unchanged; flagged for re-audit/coordinator.

## Fixes applied (in clone working tree)
- #1 00491730 rand_unit: f64 product/subtraction, cast to f32 at end. DONE
- #2 00491770 rand_fraction_le: f64 product cast to f32 before compare. DONE
- #3 0048fdf0 gamma_rebuild_ramp: mirror=gamma before dirty=0; x and v f32-truncated (pow in f64); ramp from f64(v)*65535+0.5. SetGammaRamp placement untouched (single apply after loop, as before). DONE
- #4 00483b00 copy_chunks: head swap added (previous=value; value=-1.0f, binary-sourced, see above); new CopyChunksState; read seam no longer receives remaining (canon read takes source + count out-param only); count<=0 break kept only as the non-termination (UB) guard. DONE
- #5 0049faa0 chain_process_all: remodelled as do-while re-reading a single item slot via a read seam; null item → true; Process false → false. Test chain_process_cases rewritten to the re-read model. DONE
- #6 00494150 release_global_once: two seams — cleanup() before recheck, release() inside recheck before clearing. DONE
- #7 00491840 four_copy: leading prepare() seam call before the 4 copies. DONE (canon spot-checked: leading call with the global precedes the copies)
- #8 0049b050 apply_xform: extraction getter called twice (pos from 1st, rot from 2nd); reference passed to apply seam. DONE
- #9 0049b1d0 apply_node_xform: node getter called twice (pos from 1st, rot from 2nd); object passed to apply seam. DONE (canon spot-checked at f3blk line ~11878: two GetNode() calls, object passed onward)
- #10 0049c950 queue_and_notify: push, then virtual-value seam call, then notify(value). The uninitialised second argument in canon is UB — recorded in the code comment, value not modelled. DONE
- #11 0049e250 all_items_ok: owner check is now a closure evaluated in short-circuit order after the list/owner presence checks; items are Option tokens, a None item breaks to true without calling the predicate; predicate is called with the constant true. DONE
- #12 0049f740 rename_if_different: NOT APPLIED — spec contradicts canon (see above); existing port already matches canon. Flagged.
- Data 00f4ca28: LIP_CHANNEL_WEIGHTS [f32;16] added verbatim in nw_b108_stats.rs. DONE
- Data 0106f2f8: MISC_STAT_NAMES [&str;26] added verbatim in nw_b108_stats.rs. DONE

## Tests (done, run once at the end)
- Command (under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, deleted after): `cargo check -p fo3_esm --tests` → OK (only pre-existing warnings in unrelated files, e.g. records/dial.rs); `cargo test -p fo3_esm --test nw_b108_tests` → **15 passed, 0 failed**.
- Private target directory deleted after testing, per rules.

## Commit (done, local only, no push)
- **b041830** on branch nextwave-b108-draft in ~/workspace/openfallout3/vv-54f/clone, on top of B108 draft 62276b3. 8 files changed (7 nw_b108_* sources + nw_b108_tests.rs), 129 insertions / 52 deletions. Commit message names the canon file and rows, and records the 0049f740 non-application reason.
- Ledger NOT flipped by this lane (re-audit lane judges).

Untouched by design: 154 partial-landing stub rows; 2 bug-fixed candidates (0048c440, 0049e290) — no edits to those functions.

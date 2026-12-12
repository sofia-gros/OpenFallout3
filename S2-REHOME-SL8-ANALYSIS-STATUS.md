# S2-REHOME-SL8-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-SL8-ANALYSIS (VM-side, READ-ONLY analysis; no code changes, no ledger edits, no flips, no builds)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl8-analysis/ (census.txt)

## VERDICT: RE-HOME 11 of 11 rows — verbatim extension copy onto the int6-lineage flag_predicates.rs; 0 STAY
- This slice is mechanically simpler than SL-7's: there is no new module and no lib.rs change. The SL-8 extension's base file and the int6-lineage target file are **the same blob** (proof §1), so the re-home is: apply the exact +380-line insertion-only diff (dde9279→5781ee3) onto flag_predicates.rs on the post-INT-22 int6 tree. The expected result is determined in advance: blob `5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08`, 846 lines — the impl lane verifies against that hash, it does not re-derive content.
- No name collision or surface conflict exists for the SL-8 additions anywhere in the int6-lineage tree (all-crate census §2), including the new model types NodeChain/ChainItem that the SL-7 census did not cover. The extension touches only methods on SL-7's own CounterAtAc/CounterAtA8 (already re-homed by REHOME-SL7) plus one new self-contained section in the same module; extra_data.rs and lib.rs are untouched, exactly as on w27.
- INT-22 has NOT landed at analysis time: int6 HEAD measured **ba5800b** (branch port/int-20261205, clean); the SL-7 cap sits on w42 @ **d695f6e** (branch port/s2-w42, parent ba5800b). The slice plan below is therefore stated against "int6 HEAD after INT-22" with the expected file state pinned by blob hash.

## §1 Append-cleanliness proof (extension vs SL-7 content)
- PC git (w27): `git diff --stat dde9279 5781ee3` = **1 file changed, 380 insertions(+), 0 deletions(-)**, flag_predicates.rs only. extra_data.rs / lib.rs untouched (RA-SL8 confirmed independently).
- Local identity-proven copies (RA lane's SHA-verified archives): parent (dde9279) file SHA-256 `f2228d2555261b982dac8e7cea41a249a8adb997293675c78614d929b3cea729` — identical to the RA-SL7-proven dde9279 hash — 466 lines; child (5781ee3) SHA-256 `c57f354342e01495cea1e790f8aeed488b242282dd1bc8f4dd9ea380e7958b46`, 846 lines = 466 + 380 exactly.
- Diff structure: 7 hunks (at parent lines 25, 197, 210, 219, 234, 243, 463), **every hunk insertion-only** — the only `-` line in the whole diff is the `---` file header. Verified mechanically: the parent file is an ordered subsequence of the child file, i.e. **no SL-7 content line is modified, reordered, or deleted**. The insertions are interleaved, not a literal tail append: module doc-comment paragraphs (hunk 1), new methods inside the existing CounterAtAc/CounterAtA8 impl blocks and their shared private helpers (hunks 2–6), and the new NodeChain/ChainItem section + 10 tests at the end (hunk 7). "Extension" is the accurate word; because the base blob is identical (§below), interleaving is no obstacle — the same diff applies cleanly by construction.
- **Base identity (the load-bearing fact):** PC git blob hashes —
  - `dde9279:crates/fo3_gamebryo_core/src/flag_predicates.rs` = `940629c28e99821b1e69c6a070a61cd79021fe31`
  - `d695f6e:crates/fo3_gamebryo_core/src/flag_predicates.rs` (w42, int6 lineage) = `940629c28e99821b1e69c6a070a61cd79021fe31` — **identical**
  - `5781ee3:...` (extension result) = `5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08` — the re-home's expected output blob.

## §2 Collision census (int6 lineage, all crates)
- Tree searched: w42 @ d695f6e (a superset of int6 @ ba5800b: ba5800b + the flag_predicates.rs module only), `git grep` over all of `crates/`.
- Identifiers searched (every new SL-8 public/private/test name): NodeChain, ChainItem, step_away_from_zero, step_toward_zero, store_absolute_value_via_float, has_kind_ (covers has_kind_0/1/2_with_holder_bit_22_clear), scan_for_kind, decay_counter, step_counter_away, step_counter_toward, absolute_value_via_float → **ZERO hits tree-wide** (the names exist nowhere on the int6 lineage, not even in the SL-7 module — expected: they are SL-8-only). Positive control: CounterAtAc → 8 hits in flag_predicates.rs, so the grep was live.
- Method names `value`, `decay`, `new` are too generic for a bare grep to mean anything; they are not free identifiers — they resolve inside `impl CounterAtAc` / `impl CounterAtA8` / `impl NodeChain` blocks in the one module, so cross-crate collision is structurally impossible, and within the module the RA-proven w27 file already compiles with exactly these names (161/161 on w27). No trait impls are added by the extension, so no orphan/trait surface conflict can arise.
- The extension references nothing outside flag_predicates.rs (RA-SL8 diff scope: 1 file). No other crate, struct, or test on int6 is touched or shadowed.

## Per-row classification table (11)
Class for every row: **RE-HOME** — verbatim extension copy (the §1 diff) onto int6-lineage flag_predicates.rs @ blob 940629c2…, producing blob 5ae2f80a…. Evidence basis: RA-SL8 PASS 11/11 on 5781ee3.

| line | VA | grp | target on int6 lineage | disclosure |
|---|---|---|---|---|
| 112 | 0x004044f0 | R31 | CounterAtAc::step_away_from_zero (-> i32) | D-SL8-4 — preserved |
| 118 | 0x004045b0 | R31 | CounterAtA8::step_away_from_zero (()) | D-SL8-4 — preserved |
| 113 | 0x00404510 | R32 | CounterAtAc::step_toward_zero | — |
| 119 | 0x004045d0 | R32 | CounterAtA8::step_toward_zero | — |
| 114 | 0x00404530 | R33 | CounterAtAc::decay | D-SL8-1 — preserved |
| 120 | 0x004045f0 | R33 | CounterAtA8::decay | D-SL8-1 — preserved |
| 115 | 0x00404560 | R34 | CounterAtAc::store_absolute_value_via_float | D-SL8-3 — preserved |
| 121 | 0x00404620 | R34 | CounterAtA8::store_absolute_value_via_float | D-SL8-3 — preserved |
| 91 | 0x00403500 | R16 | NodeChain::has_kind_2_with_holder_bit_22_clear | D-SL8-2 — preserved |
| 92 | 0x00403550 | R16 | NodeChain::has_kind_1_with_holder_bit_22_clear | D-SL8-2 — preserved |
| 93 | 0x004035a0 | R16 | NodeChain::has_kind_0_with_holder_bit_22_clear | D-SL8-2 — preserved |

Count check: RE-HOME = 2 (R31) + 2 (R32) + 2 (R33) + 2 (R34) + 3 (R16) = 11; STAY = 0; total 11 ✓. (R36 L180/L185 and R39 L183/L188 were never implemented or flipped — RA-SL8 confirmed both exclusions from the bytes; they are outside this re-home's 11 and remain excluded on both trees. Nothing here changes their status.)

## §Disclosures — D-SL8-1…4 under the re-home (all PRESERVED, none improved, none changed)
- **D-SL8-1 (R33 warn call omitted; callee 0x00887da0 is the verified no-op stub `33 C0 C3`) — PRESERVED IDENTICALLY.** The re-home copies decay_counter verbatim; the stub is a property of the binary, not of either tree. Does NOT re-open.
- **D-SL8-2 (R16 holder stored as its +0x58 dword on ChainItem; Vec chain instead of raw links/−4 adjustment; null-holder fault not represented; empty Vec has no canon counterpart) — PRESERVED IDENTICALLY.** NodeChain/ChainItem land on int6 exactly as modelled on w27 — int6 has no real node-chain class either (census §2: the types exist nowhere), so there is no int6-side representation the model could instead attach to, and the unrepresented domain remains exactly the canon-faulting / non-invocable inputs RA-SL8 judged NON-BLOCKING. Does NOT re-open.
- **D-SL8-3 (R34 helper modelled as the indefinite-value threshold; both helper paths proven to agree on all reachable inputs) — PRESERVED IDENTICALLY.** absolute_value_via_float is copied verbatim; the proof is a property of the exe helper, tree-independent. Does NOT re-open.
- **D-SL8-4 (R31 return widths: i32 on CounterAtAc, () on CounterAtA8) — PRESERVED IDENTICALLY.** The verbatim copy keeps each owner's declared signature; the owners are SL-7's minimal structs on both trees, so no int6 convention pressures a change. Does NOT re-open.
- RA-SL8's named test weaknesses (A8 spot-checked rather than exhaustive — no A8 step-away MIN-wrap or A8 float-abs MIN case; no R34 test at 2147483520; R16 head-empty gate inseparable from scan semantics) **carry over verbatim with the file** — properties of the copied tests, unchanged on int6. Unlike REHOME-SL7's Q-ADJ-2, this analysis recommends **no optional test additions**: the expected-output blob is pinned (5ae2f80a…), and any addition would break the byte-identity check that makes this re-home's RA a port audit instead of a fresh audit. If the coordinator wants the A8 plants closed, that is a separate later slice on the int6 copy, not part of this re-home.

## §RA scope (fresh RA required before flips re-point)
Confirm the int6 flag_predicates.rs after the re-home is byte-identical to w27 @ 5781ee3 (blob `5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08`, 846 lines); confirm the impl commit's diff vs its post-INT-22 base touches flag_predicates.rs only (+380/−0) and no other file; re-derive the 11 rows' traces from the exe (RA-SL8's table is expected values, not inherited proof); confirm D-SL8-1…4 stand unchanged (§Disclosures); confirm no int6 surface outside flag_predicates.rs claims any of the 11 rows (§2 census re-run at the RA's HEAD).

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 11 rows listed in S2-REHOME-SL8-ANALYSIS-STATUS.md (ledger-S001 lines 91, 92, 93, 112, 113, 114, 115, 118, 119, 120, 121) now stand on commit <REHOME-SL8 commit> (branch <impl branch>, based on int6 post-INT-22 HEAD <measured at dispatch>), with evidence chain S2-REHOME-SL8-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent re-audit) + <CK status> + <batch status> (PC snapshot build/test PASS), superseding commit 5781ee3 on port/s2-w27 as the evidence basis for those rows. No rows are left on the w27 basis by this slice (the SL-7 rows of the same module were re-pointed by REHOME-SL7). No ledger edits were made by the analysis lane."
(Count check: re-pointed lines = 91, 92, 93, 112, 113, 114, 115, 118, 119, 120, 121 = 11 ✓.)

---

## Slice plan (for the re-home implementation lane — no further design decisions needed)
- **Worktree base:** int6 HEAD **after INT-22 lands** — NOT yet landed at analysis time (int6 = ba5800b; w42 cap d695f6e awaiting merge). At dispatch, MEASURE the post-INT-22 HEAD and verify before editing: (a) tree carries flag_predicates.rs with blob `940629c28e99821b1e69c6a070a61cd79021fe31`; (b) lib.rs already registers `pub mod flag_predicates;` (from REHOME-SL7 — this slice adds NO lib.rs line). If (a) fails, stop and report — the base is not what INT-22 was supposed to produce. New worktree as a LOCAL clone of A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator assigns), git identity set immediately.
- **Changes:** ONE file. `crates/fo3_gamebryo_core/src/flag_predicates.rs` — apply the w27 diff dde9279→5781ee3 (+380/−0), fetched via PC `git show 5781ee3:...` / archive from A:\Project\openfo3-s2-w27 with SHA-256 verification before use. Expected result: 846 lines, blob `5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08` (file SHA-256 `c57f354342e01495cea1e790f8aeed488b242282dd1bc8f4dd9ea380e7958b46`) — verify the blob after editing; any deviation means the copy is not verbatim and the RA scope escalates to a fresh audit. No other file, body, struct, or test is modified; no test additions (see §Disclosures).
- **Expected test-count delta:** **+10 tests**, module `flag_predicates` (tests under `flag_predicates::tests::*`; file test count 11 → 21). Crate total = post-INT-22 baseline, MEASURED by the impl lane at the base HEAD before editing, **+ 10, 0 failed**. (This analysis states no baseline number: the post-INT-22 total depends on the INT-22 merge result; measure, don't inherit. For orientation only: on w27 the same delta took the crate 151 → 161.)
- **Build/test:** scoped PC only — `cargo check -p fo3_gamebryo_core` + `cargo test -p fo3_gamebryo_core` (private CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless). Record the baseline crate total at the base HEAD before editing.
- **Commit:** local only, no push, no ledger edits, no flips. Then: fresh RA (scope above) → CK → batch lane re-points per the statement above (11 rows; 0 rows stay on 5781ee3).

## Stage log
- [x] Stage 0: early status written; inputs read (SL-8 impl + RA records; SL-7 re-home precedent).
- [x] Stage 1: append-cleanliness proven — PC git diff stat (+380/−0, 1 file), 7 insertion-only hunks on identity-proven local copies, parent verified as ordered subsequence of child; blob identity dde9279 ≡ d695f6e (940629c2…) established via PC git rev-parse on w27 and w42.
- [x] Stage 2: all-crate collision census @ w42 d695f6e — zero hits for every SL-8 identifier; positive control CounterAtAc = 8 hits. int6 HEAD measured ba5800b (INT-22 not landed).
- [x] Stage 3: classification complete — RE-HOME 11/11, 0 STAY; D-SL8-1…4 all PRESERVED; slice plan + RA scope + re-point statement — deliverable complete.
- Flags: none. No tool result was flagged. PC: 5 SSH calls, all succeeded (one grep pipeline returned exit 1 from findstr no-match; re-run disambiguated — not a PC failure).

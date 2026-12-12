# STEP2 Wave 1 — prepared briefs (ready to dispatch)

Prepared by the step-2 lead coordinator 2026-12-04 ~23:40 JST. Dispatch
after the PC worktree pool exists. Every lane uses
STEP2-BRIEF-TEMPLATE.md (all standing rules embedded there); below are
only the per-lane assignment slots. Implementation lanes: NO builds.
Verification lanes are dispatched separately, max 3 concurrent.

## Step A — PC worktree pool (one setup lane, ~15 min)

On the PC via ~/workspace/horizon-pc-setup/ssh-pc.sh (windowless):
for NN = 01..12: `git clone --local --branch port/main
A:\Project\openfo3-int6 A:\Project\openfo3-s2-wNN`, then in each:
`git remote set-url origin https://github.com/sofia-gros/OpenFallout3.git`,
`git config user.name sofia-gros`, `git config user.email
sofiagros4@gmail.com`, `git checkout -b port/s2-wNN`. Verify one worktree
with `git -C … log --oneline -1` = 2413b32 and a clean status. Check
A:/C: free space after (floor 30 GB each; C: was 32.7 GB — do NOT put
anything on C:). Report pool state into STEP2-STATUS.md.

## Step B — Wave 1 implementation lanes (12, parallel)

- **S2-W1-CAMERA** (w01): INVERT-DIAG-STATUS.md is the spec. Fix mouse yaw
  sign (port bridge ψ = π/2 − θ requires negated delta), spawn/teleport/
  door facing at the 3 sites (raw ESM rz → ψ = π/2 − rz), walking-NPC
  facing (update.rs:660 area). Port: fo3_viewer controller/bridge files —
  locate exact files from the diagnosis record.
- **S2-W1-DOORS** (w02): DOORSLOPE-DIAG-STATUS.md D-A1/D-A2/D-A4. Locked
  doors route activation to canon key-check/lockpick (FUN_004b7ce0 trace in
  the ledgers); NiTransformController NIFs get collider+activation (23
  doors incl. ShackExitDoorReg01); XESP disabled flag honoured. D-A3
  (port-only World("Wasteland") fallback): remove if the lane confirms no
  canon counterpart per the diagnosis record, else flag.
- **S2-W1-SLOPE** (w03): DOORSLOPE-DIAG-STATUS.md slope half. Canon
  hkpCharacterMovementUtil (FUN_00a062a0): full speed along slope, gain
  1.0, surface-normal frame, maxVelocityDelta DAT_00dc2148 = 500.0.
  Replace the Rapier cos θ slide factor; remove/justify port inventions
  (45° climb wall, autostep 20/10, snap 5.0, −10 bias) — canon-proven
  items only; max slope angle + step height are undecided in evidence:
  leave a named TODO in the lane report, not an invented constant.
  Also the gravity inconsistency (fo3_physics (0,0,−700) vs viewer −980):
  set both from the canon gravity default (find the ctor value in the
  ledgers/decomp; cite it).
- **S2-W1-MGEF** (w04): fo3_esm/src/effects.rs classify() per the adopted
  MGEF arbitration (AUDIT-STATUS.md "MGEF arbitration" + S015 adoption):
  routing solely by the Recover bit (FUN_006BD020 chain), no Hostile-first
  branch, Detrimental sign convention as arbitrated (combo-7 output
  (−mag, ModifierPool)). Include the 6 ValueModifierEffect chain rows'
  port-side seam where it exists in effects.rs; the rest of the chain is
  missing-runtime (Wave 2), out of this lane.
- **S2-W1-BARTER** (w05): S011 findings. fo3_combat barter: canon
  sqrt(200.0 − min(skill,100)) × barter-mult GMST (FUN_00585530/5855b0
  traces); remove the port's ftol truncation. Cite ledger rows.
- **S2-W1-DAMAGE** (w06): S011 findings. expected_damage: restore the
  attack-time tail, the perk hook (FUN_00543420), criticalMultiplier;
  gun spread: replace the port's invented model with the canon model from
  the traces; VATS chance: canon tan/pow geometry; grenade area uses the
  GMST constant, not an RNG draw. Files: fo3_combat (damage.rs, hit.rs —
  hit.rs:190-192 placeholder is in scope here).
- **S2-W1-RNG** (w07): G023 ledger. Implement canon RNG (seed ×69069 LCG,
  untempered twist, lazy GetTickCount reseed) in place of xorshift64*;
  fix the false equivalence doc comment in fo3_ui rng.rs (locate the RNG's
  real home crate from the ledger port traces first).
- **S2-W1-INI** (w08): S038/S025 ledgers + audit/rdata-values.md. Correct
  the port INI data to the 422 canon pairs (271 wrong/missing), fix the
  "BbDisableCombatDialogue" typo, source defaults from the exe, remove
  duplicate INI_DEFAULTS keys; implement canon INI token-stream reader +
  CRC32 where the ledgers classify them divergent/missing.
- **S2-W1-BSA** (w09): S023 ledger + audit/rdata-*. BSA hash = canon
  table-index flag encoding incl. .adp extension-flag entry 0x80008000;
  replace the OpenMW-derived hashing in fo3_bsa; verify against the
  extracted canon tables in audit/rdata-rdata-a-tables.txt.
- **S2-W1-SAVE** (w10): fo3_save framing per ledgers (S016 + save rows):
  width-tag 3 consumption, u16 length wrap vs saturate, backpatch/flags
  preservation. Scope = the .fos framing rows only; the live save/load
  orchestration absence is Wave 2.
- **S2-W1-NAMING-A** (w11): audit/naming-sweep.tsv rows for crates
  fo3_combat, fo3_esm, fo3_ui, fo3_viewer: rename every FUN_/DAT_/Cls_
  identifier (code + comments) to descriptive names per the naming rule.
  Mechanical but careful: names must describe the function (use the
  ledger canon traces to know what each body does). No behaviour change.
- **S2-W1-NAMING-B** (w12): same for the remaining crates in
  naming-sweep.tsv (fo3_bsa, fo3_nif, fo3_physics, fo3_render, fo3_save,
  fo3_script, fo3_gamebryo_core, fo3_navigation, fo3_vfs, fo3_testbed).

## Step C — verification lanes (dispatch as Wave 1 lanes commit; max 3)

Per implemented file/group: (1) independent re-audit — read the new code
against the ledger canon trace element-by-element (variables, conditions,
order, constants, both sides); any element mismatch → back to
中身が違う with the differing elements named; (2) scoped build+test on
the lane's worktree (private target dir on A:, CARGO_BUILD_JOBS=6, cargo
via C:\Users\metal\.cargo\bin\cargo.exe): `cargo check -p <crate>` then
the crate's tests + any Phase 0–11 differential harness covering the area
(script/CTDA/save/combat goldens live in the repo's test suites — find
them per area; a synthetic self-consistent test never proves a match).
(3) Flip rows to verified-PASS in STEP2-STATUS.md only when both pass.

# S2-W1-DAMAGE lane status

Worktree: A:\Project\openfo3-s2-w06 (branch port/s2-w06), base 2413b32.
Scope: fo3_combat — expected_damage (canon 0x00583cb0), gun spread
(0x00582c90), VATS chance (0x005830a0), hit.rs:190-192 placeholder.
Spec: ledger-S011.tsv rows + AUDIT-STATUS S011 findings.

## Process update acknowledged (2026-12-04, coordinator, owner-approved)
Drafting from the f3_decomp C++ source as PRIMARY (byte-verified
63,681/63,682), ledger traces as the check, binary as arbiter.
Element-level fidelity and the naming rule unchanged. No builds in
this lane; verification via coordinator queue.

## Progress
- Read STEP2-BRIEF-TEMPLATE.md, RULES.md, wave-1 brief slot, S011
  ledger rows for 0x00582c90 / 0x005830a0 / 0x00583cb0 (full traces
  staged in step2-scratch-damage/ledger-rows.txt).
- Read decomp bodies: spread (f3blk_00580000_o2.cpp @9658), expected
  damage (@30406, body @30879).
- Binary-extracted (.data initial values, Fallout3.exe local copy):
  spread coefficients: conditionTerm = 1.0 - 1.0*condition;
  skillTerm = 1.0 - 0.01*skill; categoryTerm = 1.0 - 1.0*category;
  normalized = 1.0 - 1.0*binarized; angle coeff 0.1 * 57.295776...;
  firstFactor = 1.0 - 0.65*first; secondFactor = 1.0 - 0.4*second;
  thirdFactor = 1.0 + 0.0*third; absoluteFactor = 1.0 + 1.0*useThird;
  override scale = 1.0*spread + 0.5.
  damage plain constants: f5fbb0=1.0, f5fbe0=1.0, f5fbd4=0.0,
  f5fbc8=1.8, f5fbbc=0.2, f60d8c=0.5, f60d74=1.57, f60d80=1.0,
  f60d68 (int)=2, dc2d10 (double)=10.0.
  GMST Setting objects identified by name string in binary:
  f5fbf4=fDamageMeleeWeapCondMult (1.0), f5fbe8=fDamageMeleeWeapCondBase
  (0.0), f5fbac=fDamageWeaponMult (1.0),
  f5f5b8=fAutomaticWeaponBurstCooldownTime (1.0),
  f5f5ac=fAutomaticWeaponBurstFireTime (1.0),
  f60f5c=fVATSDestructibleMult (1.25).
- Next: VATS body + helpers (005837c0, 005836d0, 00582b90, 0047ca30,
  0090d870, 00401e20), perk hook 00543420 body, then read port
  damage.rs/hit.rs from the worktree and draft.

## COMPLETE — commit 65ecef9 (branch port/s2-w06, local only)
Files: crates/fo3_combat/src/damage.rs, hit.rs, settings.rs, lib.rs.
Rows: S011 0x00583cb0 (expected_damage), 0x00582c90 (gun spread),
0x005830a0 (VATS chance), 0x00582b90 (arm usability pre-clamp element).
In-file tests rewritten to canon values. No builds run (lane rule);
entered in STEP2-STATUS.md per-file state as awaiting verification.

### Unproven / flagged for the verification lane
1. Explosion early-out transcribed as written in both the ledger trace
   and the decomp body: weapon has an explosion component AND its
   proximity field != 0.0 -> chance 0, regardless of distance. The
   field's caller-side meaning could not be confirmed from the body
   alone; element is transcribed verbatim, not reinterpreted.
2. Canon owner-null arms (skill factor 1.0 substitute, actor null)
   have no port counterpart: the port input always carries an attacker.
3. The perk hook models the call site (entry point 0, damage by
   reference, gated on apply_perks); the perk-entry application body
   itself is a different canon function and remains missing-runtime
   (Wave 2 scope), so with no hook supplied the call is a no-op.
4. VATS debug-log prints are routed to an optional caller sink with
   the canon format strings; no in-repo sink exists yet.
5. Spread skill term reads the skill AV as an integer (canon's
   integer skill getter) via f32->i32 truncation; the port AV surface
   only exposes f32 values.

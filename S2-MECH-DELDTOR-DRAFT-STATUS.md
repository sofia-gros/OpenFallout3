# S2-MECH-DELDTOR-DRAFT — STATUS

Lane: PREP + draft implementation of the DELDTOR mechanical family (43 rows).
Started 2026-12-06 08:24 JST. Exe verified: md5 cca1519163124089e768cfe336c416a5 ✓.

## RESULT — COMPLETE (VM-local draft per coordinator update 2026-12-06 08:35)

- **SPEC**: [SPEC.md](sandbox://workspace/openfallout3/step2-scratch-mech-deldtor-draft/SPEC.md) — per-row table for all 43 rows (VA, ledger file+line, canon trace, RTTI owner, placement, grounded/held with reason). Scratch data: deldtor_rows.json, disasm.json, traces.txt in the same scratch dir.
- **Draft commit**: `dad0e5e` on branch `deldtor-draft` in the VM-local clone ~/workspace/openfallout3/step2-scratch-mech-deldtor-draft/vm-work/ (cloned --local from vm-drafts/BASE, root da77641 = snapshot tree of 8cd9ea5). 6 files, +1115/−0, pure additions; the 6 target files in BASE were byte-identical to the 61d20f1 tree for these files (diff = only this lane's additions).
- **Grounded & implemented: 9 rows** — scalar deleting destructor wrappers beside each already-modelled core destructor, in the owner's own module:
  - fo3_gamebryo_core/bs_temp_effect_dtors.rs: BSTempEffectGeometryDecal (CRT 0x64), BSTempEffectParticle (CRT 0x74)
  - fo3_gamebryo_core/listbox_dtors.rs: StartMenu OptionListBox (MM free; shell shared by ListBox<Option*> and OptionListBox vtables)
  - fo3_gamebryo_core/magic_dtors.rs: MagicModelHitEffect (CRT 0x3c)
  - fo3_gamebryo_core/ni_runtime_dtors.rs: NiPathController (CRT 0x64), BSParticleSystemManager (CRT 0xb8), BSWin32GameSound (MM free)
  - fo3_gamebryo_core/misc_single_dtors.rs: Archive (CRT 0x1c8)
  - fo3_nif/bhk_runtime_dtors.rs: hkp3AxisSweep (Havok allocator free; size class = halfword at byte offset 4, category 0x21)
- **Held: 34 rows** with per-row reasons in SPEC.md — 5× core itself an unimplemented work row (incl. 00b220e0, whose core is the census-named F4-gated row), the rest core classified modernization-layer with no destructor model for the owner in the port tree; 00b220e0 and 00b2c310 additionally lack an RTTI-grounded owner (vtable hit sits in a non-vtable static table). No stubs written for held rows.
- **Tests (VM, scoped)**: the exact committed bytes were compiled standalone (rustc --test, flock + the VM toolchain) per touched file group: fo3_gamebryo_core's 5 touched files 286 passed / 0 failed (278 pre-existing + 8 new), fo3_nif's touched file 151 passed / 0 failed (150 + 1 new). Zero warnings. New tests use recording hooks with independent literal expectations (sizes 100/116/60/100/184/456, category 33, size class 10795, registry address) and pin flag values 0, 1 and 2 (bit-0-only semantics) plus core-before-free ordering and the returned pointer. A full in-workspace `cargo test -p fo3_nif` was attempted under flock but the run was cut by a service restart; the standalone per-file verification above covers every touched file completely (these modules are self-contained).
- One modelling correction during testing: the axis sweep size class is read from the port state's offset-4 region field (the port's 64-bit state layout), not by raw pointer arithmetic — fixed and re-verified green.

## Deviations / notes for the parent
- The original brief's PC worktree (A:\Project\openfo3-s2-w122, branch port/s2-w122 at 61d20f1) WAS created and a PC baseline cargo test started BEFORE the coordinator update arrived; the PC then crashed (the baseline run died with it, exit 255, no results). After the update: no further PC access. The w122 worktree on the PC contains no lane code (only the untouched base); the draft lives solely in the VM commit above. PC sync + PC scoped tests + PC commit are for a later PC window, per the update.
- No ledger files or STEP2-STATUS.md were edited.

# S2-MECH-INI2-PREP — STATUS (design only, NO implementation)

- Lane: PREP/design over INI2 family, 108 rows (S027 20, S028 76, G041 11, S052 1).
- Started: 2026-12-06 07:45 JST. Exe verified: p12-3-scratch/Fallout3.exe md5 cca1519163124089e768cfe336c416a5 ✓ matches brief.
- Row list reconstruction: EXACT — rows_clustered.json filtered by census INI2 skeleton
  `push IMM ; push IMM ; mov ecx,IMM ; call IMM ; push IMM ; call IMM ; pop ecx ; ret`
  = 108 rows, split S028 76 / S027 20 / G041 11 / S052 1 ✓ matches CENSUS.md §4.
- Scratch: ~/workspace/openfallout3/step2-scratch-mech-ini2-prep/ ; SPEC there on completion.
- State: COMPLETE 2026-12-06. SPEC.md + traces.tsv (108 rows) in scratch.
- Results: ledger drift ZERO (108/108 still 関数がない未実装); disassembly 108/108, 0 anomalies (all: push VALUE; push NAME; mov ecx,OBJ; call CTOR; push THUNK; call 0xc00d1f _atexit; pop ecx; ret). Ctor split: 0x43b7f0 ×103, variants 0x43b8a0/0x491570/0x6ed270/0x6f00a0 ×1 each (same +4/+8 layout, distinct vtables; 43b8a0 = byte store, same vtable), 0x7fbb00 ×1 = NOT a setting ctor. 21 string-pointer defaults + 14 shared empty-string (0xdb3438) defaults.
- Placement: 107/108 grounded in fo3_ui/setting_collection.rs modelled GameSetting statics (named identity from binary). 1 BLOCKED: 0x00cf9440 (S028:459) — name arg NULL, ctor 0x7fbb00 constructs embedded sub-object (vtable 0xe2027c at +0x18), needs class identification; excluded from slices, routed bespoke.
- Boundaries: CMDINIT (34) ∩ INI2 = ∅; SEH-00ce (123) ∩ INI2 = ∅ (VA-set computed).
- Slices: INI2-A S027×20 (~40 tests), INI2-B S028×73 (~146), INI2-C G041×10 (~20), INI2-D variants ×4 (~10) = 107 rows / ~216 tests. Base: latest int6 tip at dispatch (post-INT-39 lineage 6a0fa42 / INT-40 successor).
- No implementation, no ledger edits, no STEP2-STATUS edits. Finisher-ready: SPEC.md + traces.tsv in scratch are the deliverables; remaining work if cut off = run disasm_all.py, then write SPEC sections from its TSV + precedent reading (setting_collection.rs, GEN-THUNK-ADJ SPEC §G-A/G-B/G-E pattern).

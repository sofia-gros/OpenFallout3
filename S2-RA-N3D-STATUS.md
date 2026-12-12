# S2-RA-N3D — Independent re-audit status

DONE 2026-12-06. Target commit a8a920f on port/s2-w96 (parent b16892b). VM-side reading only, no builds.

## Verdict summary
- D-1 00919300 bhkRagdollPenetrationUtil — PASS
- D-2 0092c980 bhkRagdollTemplateData — PASS
- D-3 0092da70 bhkRagdollTemplate — PASS
- D-4 009301d0 bhkLiquidAction — PASS (code) with one test-pin gap (gate word +0x00 nonzero polarity unpinned)
- D-5 0085d030 NiScreenGeometryData — PASS
- ID374 00ad3ea0 DistantLOD LOD-resource record — PASS

## Method evidence
- Ledgers: all 6 rows re-checked, field 5 == 関数がない未実装 (G348:276/319/328/335, G345:312/374).
- Blobs fetched from PC worktree via git show + scp; git hash-object matches commit objects:
  bhk a8a920f = a4263e1b9e7127ff1603cb97335ad057f71756a1, ni a8a920f = 0f14bd69104ec7c46e2a3f9ce854d2a67fbcd5a5,
  parents match b16892b objects. numstat 1147/0 and 669/0; parent files are byte-prefixes of new files → pure appends.
- Decompiler identifier scan of appended code: 0 hits for FUN_/DAT_/param_/Cls_; no standalone LodResource/Resource identifier
  (port names are descriptive compounds; function is destroy_distant_lod_resource_record).
- All 6 bodies + wrapper 0xad4ff0 + creator region of 0xad4230 disassembled independently from
  Fallout3.exe v1.7.0.3 (MD5 cca1519163124089e768cfe336c416a5) with objdump; dumps in
  ~/workspace/openfallout3/step2-scratch-ra-n3d/dis_*.txt.
- ID374 chain independently confirmed from raw bytes: vtable 0xe8feec = [0xad4ff0, 0x987c70] (2 slots;
  NiRefObject table 0xdb7764 = [0x825940, 0x987c70]); 0xad4ff0 occurs as data only at 0xe8feec;
  0xe8feec referenced only at 0xad4d35; creator allocs 0x34 (0xad4cfd/0xad4d0d call 0x89eb90),
  stores 0xdb7764 then 0xe8feec, zeroes +0x08/+0x18/+0x1c/+0x20/+0x24; wrapper frees 0x34 via 0x89ec10.
- SPEC clarification (b) CONFIRMED: zero stores inside non-null branch in D-1/D-2/D-3 (branch jumps skip them).
- Pin limits: D-5 bounds-growth CONFIRMED unreachable single-threaded; D-3 second teardown CONFIRMED always dead;
  D-2 second teardown reload CONFIRMED pinnable (intervening 0x1c-member free call) and pinned.
- Blast radius: shared helper teardown_bhk_array_member (new, D-1×1 + D-2×3 call sites) arithmetic verified per site;
  pre-existing checked_ref_release / ref_object_base_teardown / decrement_bhk_instance_counter unmodified (pure append)
  and verified at their new call sites (ID374 ×5 + base; D-4 counter).
- Tests: 27 (nif +18, core +9) read; conditional elements pinned in observable states, one gap at D-4 (see verdict).

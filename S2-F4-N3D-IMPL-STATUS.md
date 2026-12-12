# S2-F4-N3D-IMPL STATUS
DONE 2026-12-06. Commit a8a920f on port/s2-w96 (PC worktree A:\Project\openfo3-s2-w96, local clone of openfo3-s2-w93 @ b16892b). No push. No ledger flips.

Rows (6), all verified field5 == 関数がない未実装 before implementing (grep -n anchored):
- ledger-G348.tsv:276 00919300 destroy_bhk_ragdoll_penetration_util (fo3_nif/bhk_runtime_dtors.rs)
- ledger-G348.tsv:319 0092c980 destroy_bhk_ragdoll_template_data (fo3_nif)
- ledger-G348.tsv:328 0092da70 destroy_bhk_ragdoll_template (fo3_nif)
- ledger-G348.tsv:335 009301d0 destroy_bhk_liquid_action (fo3_nif)
- ledger-G345.tsv:312 0085d030 destroy_ni_screen_geometry_data (fo3_gamebryo_core/ni_runtime_dtors.rs)
- ledger-G345.tsv:374 00ad3ea0 destroy_distant_lod_resource_record (fo3_gamebryo_core, per coordinator ruling)

Binary re-derivation: all 6 bodies re-read from this lane's own dumps (prep disasm re-checked instruction by instruction); ID374 evidence chain independently verified (wrapper 0xad4ff0 frees 0x34 via 0x89ec10; creator inside load function 0xad4230 allocates 0x34, stores base table 0xdb7764 then record table 0xe8feec, zeroes +0x08/+0x18/+0x1c/+0x20/+0x24; dtor = 5 checked decrefs +0x24,+0x20,+0x1c,+0x18,+0x08, target member+0x04, call vtable+0x04, no zero stores, inlined base store 0xdb7764 + decrement of 0x108ed80).

SPEC clarifications recorded (binary governs):
- For all hkArray-member teardowns in D-1/D-2/D-3, the three field zero stores sit INSIDE the non-null data branch (the branch jump skips them); SPEC §5 shared-shape wording does not state the placement explicitly. Implemented and pinned as inside-branch.
- D-5: SPEC says "no SEH" in the row header and "All SEH-framed" in the slice header; the binary has no SEH frame for 0085d030. No code impact (SEH is not modelled).

Tests (scoped, PC, private CARGO_TARGET_DIR A:\tmp\cargo-w96-target):
- fo3_nif: 180 -> 198 (+18: penetration 3, template_data 6, template 4, liquid 5), 0 failures.
- fo3_gamebryo_core: 555 -> 564 (+9: screen geometry 5, distant LOD record 4), 0 failures.
SPEC estimate was +22 for the 5 rows; actual +23 for those rows (template_data +6 incl. a reload pin for its second teardown, template +4 as estimated) plus +4 for ID374 = +27 total.

In-principle pin limits:
- D-5 bounds step (index >= count -> count = index+1): unreachable in a single-threaded trace — the loop guard re-reads the same count word with no intervening call between the guard and the in-body check, so the growth branch can never be entered; modelled exactly, not pinnable. (The in-bounds live-count decrement and slot zeroing are pinned.)
- D-3 second member teardown: always dead in practice — no hook runs between the first teardown's zero stores and the second pass, so its data pointer is invariably null at that point; modelled exactly, deadness pinned by the single-clear/single-free test. (D-2's second teardown of the first member IS pinnable and pinned, because the second member's free hook runs in between and can reinstall the data pointer.)
- D-2 first member teardown reads its free entry from the member's CURRENT table; the port supplies it as a dedicated hook (member_0x0c_free_current), as with all table-read entries in this file family.

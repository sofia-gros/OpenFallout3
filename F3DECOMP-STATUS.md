# F3DECOMP cross-reference lane — STATUS

Lane started 2026-12-04 ~13:0x JST. **COMPLETE** — deliverable: F3DECOMP-REFERENCE.md.

## Safety constraint (recorded)
The clone's exec result was flagged by a runtime execution-risk check. Per the notice: **read-only text viewing only** of the clone — no git commands inside it, no builds, no running its tools/scripts. All verification was plain text reading of their source + our own records, plus my own Python scripts parsing their JSON metadata as data. Clone commit (captured before the flag): **f5bac1b54fc8fde16294c1d6779f27407d0a117b** (2026-11-20 23:34 UTC, "Credits: Galareian").

## Verdict summary
- 8 samples checked against our independently binary-proven results: **7 MATCH, 1 PARTIAL** (ScriptFunction table — data, not source; exists at the exact VA with the exact 40-byte stride, contents not arbitrable from source text). **Zero mismatches of their claim.**
- 2 findings, both on OUR side (see F3DECOMP-REFERENCE.md §4): .lip header field-role labels in the Phase 11a record are swapped vs the byte-exact source (behaviour on all real data identical); the original .lip parser tolerates trailing bytes while our port enforces exact consumption (inert on shipped data).
- Coverage: 20,198 / 20,466 of the Phase 12-A sweep's uncategorized VAs have byte-exact source in their tree (98.7%). 27,469 in-scope functions in their tree were never created by our Ghidra census at all.

## Progress
- [x] Clone landed at ~/workspace/openfallout3/f3_decomp/ (203 MB, 2,661 files)
- [x] README + build metadata survey (units.json / function_index.json / image_check.json)
- [x] Our-side proven facts extracted (11c lockpick/hacking, 11a .lip, P3 ScriptFunction table, save producer)
- [x] Sample verification: 8 functions/table (FUN_0041cda0, FUN_0065aef0, FUN_005851e0, FUN_00642440, FUN_0048c130, FUN_0048be80, ScriptFunction table @0xF54B78, FUN_0044f3e0)
- [x] Count reconciliation 63,682 vs 49,356 (measured VA intersections)
- [x] F3DECOMP-REFERENCE.md (usage protocol)

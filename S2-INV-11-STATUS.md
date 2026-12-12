# S2-INV-11 STATUS
- Lane: INV-11, OpenFallout3 step 2 investigation
- Question: runtime values of globals at 0x01076b98 / 0x01076bac used as tile-set keys in rows 0065d590, 0065d860, 0065d890 (f3blk_00640000_o2.cpp)
- Binary md5 verified: cca1519163124089e768cfe336c416a5 (matches brief)
- RESULT: (b) DOCUMENTED DEAD-END for exact numeric values — with the full mechanism proven. Evidence: ~/workspace/openfallout3/inv-11/evidence.txt

## Findings (all static, re-derivable from evidence.txt)
- INV-10 lesson applied first: units.json maps both DAT_ names to the SAME addresses (0x01076b98 / 0x01076bac) — unlike INV-10, these ARE real binary addresses. Both live in the .data BSS tail (no file bytes, zero-init).
- Sole writer (canon + binary agree): MapMenu::MapMenu() @0x00666a50, f3blk_00660000_o2.cpp:17572 — DAT_01076b98 = lookup("_selected"), DAT_01076bac = lookup("_Magnification") at binary 0x666b73 / 0x666bac. All other refs are reads; the three rows are pure reads (0x65d592, 0x65d870, 0x65d8a0).
- The lookup FUN_00bea9e0 is READ-ONLY: returns the id stored in the global name→id map at 0x0106a3b4, or sentinel 0x80000000 if the name was never registered.
- Ids are created by FUN_00becd70(name,-1): assigns a global counter DAT_0106a3a8 (initial value 10000, read from .data file bytes) and increments — i.e. ids are 10000, 10001, … in first-encounter order.
- First encounters happen mainly in the menu XML parser (ParsedBuilder::FUN_00beece0 calls FUN_00becd70(text,-1) for '_' names read from menu XML data files) plus 307 code call sites in runtime order. Menu XML is external game data, not in the exe.
- No static registration of either name exists: "_Magnification" has exactly ONE reference in the whole binary (the MapMenu read-only lookup itself); "_selected" is only ever looked up / dynamically registered, never given a literal id. The fixed entity table in FUN_00bebd10 contains neither name.
- Relation between the two values: none provable — assigned independently at unrelated first-encounter times; either could even be the 0x80000000 sentinel at MapMenu-construction time.
- Port implication: no constant can be the correct key; VV-53's hold stands for constants. A faithful port must reproduce the mechanism (name→id map, counter from 10000, register-on-first-encounter, MapMenu-ctor snapshot), not a number.
- Missing evidence that would settle the numbers: a live runtime memory read of 0x01076b98 / 0x01076bac (or of map 0x106a3b4) after the map menu's XML has been parsed and MapMenu constructed.

## Rules compliance
- Read-only analysis only: no port code changes, no ledger flips, no push, no PC work.
- No test/run counts reported (no tests run; all counts stated are scan/grep outputs actually read, with commands in evidence.txt).

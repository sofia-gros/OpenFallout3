# S2-GEN-S001-GH-IMPL — STATUS

Lane: S2-GEN-S001-GH-IMPL (OpenFallout3 STEP 2, generation slice of ledger S001)
Scope: prep clusters G-H1 "cast-compare (int field)" (7 rows) + G-H2 "cast-compare (float/other field)" (7 rows), 14 rows ONLY.
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD verified **231cf08a8049c3616e7cd7b7c3b5f24fb049df6a** (GEN-S001-GFG cap), tree clean before start.
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — re-verified by this lane.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-s001-gh/ (derive.py, derive.json, listings.txt, types.py, types.json).

## Candidate list (BEFORE coding) — 14 rows, current ledger verdict + tree grep

All 14 rows: current ledger-S001 field-5 verdict = 関数がない未実装 (verified per row from ledger-S001.tsv). No 合格 / 現代化層 rows in either cluster; none excluded up front.
Tree grep for an existing implementation (PC tree at 231cf08, crates/fo3_gamebryo_core/src/extra_data.rs, full `fn` census read by this lane): the module has G-A…G-G accessors/ctors/setters/removers and the lookup/remove seams, but **no compare/differs method exists on the entry type for any row — absent for every row**.

Kind identity per row is the exe-derived type byte of the cast target class, resolved by this lane from the binary (RTTI type descriptor pushed in the body → complete-object locator → vtable → constructor store of the type byte; types.json). Cross-checks: Radius 92 and Radiation 93 match independent ledger traces that look those kinds up by type 0x5c / 0x5d; HealthPerc 122 matches a lookup by 0x7a; OriginalReference/Ownership/Global/Rank = 32/33/34/35 match the G-C constructor kinds already in the tree.

### G-H1 (dword field compare)
| ledger line | VA | cast target kind (exe RTTI) | kind type byte (exe) | verdict | tree grep |
|---|---|---|---|---|---|
| 693 | 0x0041d0e0 | original reference | 32 | 関数がない未実装 | absent |
| 695 | 0x0041d150 | ownership | 33 | 関数がない未実装 | absent |
| 697 | 0x0041d1c0 | global | 34 | 関数がない未実装 | absent |
| 699 | 0x0041d230 | rank | 35 | 関数がない未実装 | absent |
| 713 | 0x0041d5a0 | script | 13 | 関数がない未実装 | absent |
| 738 | 0x0041dbd0 | encounter zone | 116 | 関数がない未実装 | absent |
| 791 | 0x0041e9a0 | combat style | 105 | 関数がない未実装 | absent |

### G-H2 (float field compare)
| ledger line | VA | cast target kind (exe RTTI) | kind type byte (exe) | verdict | tree grep |
|---|---|---|---|---|---|
| 704 | 0x0041d350 | health | 37 | 関数がない未実装 | absent |
| 705 | 0x0041d3b0 | health percentage | 122 | 関数がない未実装 | absent |
| 709 | 0x0041d4a0 | time left | 39 | 関数がない未実装 | absent |
| 711 | 0x0041d520 | charge | 40 | 関数がない未実装 | absent |
| 715 | 0x0041d610 | scale | 48 | 関数がない未実装 | absent |
| 787 | 0x0041e7e0 | radius | 92 | 関数がない未実装 | absent |
| 788 | 0x0041e840 | radiation | 93 | 関数がない未実装 | absent |

## Own exe derivation (this lane, capstone on the VM exe copy)

**14/14 rows share one exact element sequence** (only the cast target kind and the compare tail differ):
1. Runtime cast of the `other` argument to this row's kind (cdecl cast callee; pushed arguments are: the argument pointer, 0, the base-entry type descriptor, this kind's type descriptor, 0 — in push order reverse). If the cast returns null → **return true** (differs). A null `other` also yields a null cast, so null is covered here.
2. Base compare (thiscall callee, called with the **original** `other` argument, not the cast result): if `other` is null → true; else return **this entry's type byte != other's type byte** (unsigned byte compare, `setne`). If the base compare reports true → **return true**.
3. Field compare at payload +0xC (dword 0) on both entries:
   - G-H1: full 32-bit compare of this dword vs the cast entry's dword; return `this != other` (`cmp` + `setne`; equality compare, signedness immaterial).
   - G-H2: x87 compare — load this float, load the cast entry's float, unordered-compare-and-pop both, then the status-word mask test returns true unless the values are **ordered-equal**. Net effect: return true when the floats are unequal **or unordered (either is NaN)**; +0.0 vs −0.0 compares equal → false. This is exactly the Rust `f32` `!=` on the bit patterns reinterpreted as floats — **not** a bit-pattern compare (same-bits NaN must return true; ±0.0 must return false).

Note the order matters and is preserved: the cast runs **before** the base compare, and the base compare receives the un-cast argument. On any path where the cast succeeded, the base compare's null branch is unreachable and its type-byte test compares this entry's own type byte against the (kind-typed) argument's — the port implements the sequence literally rather than collapsing it, so a receiver whose type byte differs from the argument's still returns true at step 2 exactly as the binary does.

No canon UB instance encountered: every dereference is behind the cast-null test or the base compare's own null test; the field loads happen only after both gates pass.

## Stages
- [x] Inputs read; exe MD5 verified; worktree HEAD/clean verified; candidate list + verdicts + tree grep recorded (above, before coding)
- [x] Own exe derivation: 14/14 uniform cast → base-compare → field-compare; base-compare callee fully disassembled; kind type bytes RTTI-resolved per row
- [x] Implementation in extra_data.rs (helpers `cast_to_kind` / `base_differs` / `differs_from_kind_dword` / `differs_from_kind_float` + 14 `differs_from_<kind>` wrappers + COMPARE_DWORD_TABLE / COMPARE_FLOAT_TABLE and 8 new tests; staged, scoped test running on PC from ~16:31 JST)
- [x] Scoped test (PC, private target A:\\tmp\\s2gh-target, CARGO_BUILD_JOBS=2): `cargo test -p fo3_gamebryo_core extra_data` — **46 passed, 0 failed** (37 prior G-A…G-G tests + 9 new G-H tests; 9 filtered out)
- [x] Commit + record (Improvement #19). Pre-commit process check: no cargo.exe / rustc.exe running at all — none against w27.

## Commit
**171e008bc59f755d65382f1ac9ce9baee28dbc40** on branch port/s2-w27 (parent 231cf08), local only, tree clean after commit.
Files: `crates/fo3_gamebryo_core/src/extra_data.rs` only (+283 lines).

## Implemented rows (14)
G-H1 dword compares (ledger line, VA, kind type): 693 (0x0041d0e0, original reference 32), 695 (0x0041d150, ownership 33), 697 (0x0041d1c0, global 34), 699 (0x0041d230, rank 35), 713 (0x0041d5a0, script 13), 738 (0x0041dbd0, encounter zone 116), 791 (0x0041e9a0, combat style 105) — as `differs_from_<kind>` wrappers over `differs_from_kind_dword`.
G-H2 float compares (ledger line, VA, kind type): 704 (0x0041d350, health 37), 705 (0x0041d3b0, health percentage 122), 709 (0x0041d4a0, time left 39), 711 (0x0041d520, charge 40), 715 (0x0041d610, scale 48), 787 (0x0041e7e0, radius 92), 788 (0x0041e840, radiation 93) — as `differs_from_<kind>` wrappers over `differs_from_kind_float`.
All 14 take `other: Option<&BsExtraData>` so the null-argument path (cast of null → differs) is modelled exactly.

## Excluded rows
None. All 14 rows matched the exe-derived cast → base-compare → field-compare sequence exactly.

## Notes for the re-audit / flip lane
- The cast is modelled as type-byte identity with the row's kind (the landed model's type identity, as in G-C): the exe cast's target descriptor was RTTI-resolved per row and the kind's type byte was read from that kind's own constructor store in the exe (scratch types.json). A subclass-of-kind argument would pass the exe cast but has no distinct type byte in this model; no such subclass exists among these leaf extra-data kinds.
- The base compare is called with the **original** argument (not the cast result) and compares type bytes only; its null branch is unreachable after a successful cast but the sequence is implemented literally — a receiver whose type byte differs from a kind-typed argument returns differs at the base step even with equal payloads (covered by `every_compare_differs_when_receiver_type_differs`).
- G-H2 is NOT a bit compare: NaN vs identical NaN bits returns differs (unordered), and +0.0 vs −0.0 returns equal. Both cases are covered by dedicated tests built from canon float semantics.
- Ledger trace discrepancies vs the binary (binary followed): the 0x0041e840 trace names its class "Extra1211" and the 0x0041e9a0 trace leaves its class unnamed — the exe RTTI descriptors resolve them to radiation (type 93) and combat style (type 105). The 0x0041d4a0 (time left) trace renders its field compare as an integer inequality; the binary tail is the float compare.
- No ledger edits, no flips by this lane.

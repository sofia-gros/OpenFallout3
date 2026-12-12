# S2-RA-182-STATUS

- Lane: RA-182 (independent re-audit, f3blk_00420000_o2.cpp, VV-165 final forms, 80 rows excl. hold 0042ea50)
- Binary md5 self-verified: cca1519163124089e768cfe336c416a5 (matches brief)
- Verdicts: ~/workspace/openfallout3/ra-182/verdicts.tsv (80 rows, TSV)
- Method: every row read element-by-element against the canon body extracted from f3_decomp/src/f3staging/f3blk_00420000_o2.cpp (brace-matched function bodies; segment text for struct/inline definitions); constants re-decoded from the binary .rdata myself (file offset = 0x999a00 + VA - 0x400000 - 0x99b000). VV-165/VV-163 records treated as claims only.
- Own test run (corroboration only, NOT a verdict basis): cargo test under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, dedicated target (deleted after), VM rustup toolchain 1.99.1: 84 passed / 0 failed. Note the 10 MISMATCH rows pass their tests because the tests encode the implementation's own seams.

## Closure (80 rows)
- PASS: 70
- MISMATCH: 10 — 00421cf0, 00422420, 004224d0, 00422ba0, 00422d70, 00425620, 00427bc0, 0042be50, 0042d4e0, 0042d8b0
- HOLD: 0 (0042ea50 excluded by brief, dedicated lane)

## Focus 1: dynamic_cast line-drawing (00420690 / 00423980) — VV-165's application CORRECT, both rows PASS
- Canon text itself: 00420690 L15593 `dynamic_cast<TESObjectREFR*>(::FUN_00455190(id))`; 00423980 L27153 `dynamic_cast<TESObjectREFR*>(FUN_00455190(resolvedID))`. Both are literal dynamic_cast, NOT FUN_00c0050a — the line-drawing is correctly applied, and the typed-resolve seam representation matches under VV-163's own ruling.
- Excluded part matches canon trace: yes (resolve+cast as one typed seam, no separate call element in either canon body).
- Fixed parts match canon: 00420690 per-iteration `arg->FUN_00455470(-1)` (L15592, inside the while) restored as ctx(-1) every iteration. 00423980 WrongType branch re-evaluation restored in canon order: condition GetBase->GetType (L27158), then log args GetBase->GetType (table), GetBase->GetName, GetBase->GetID (L27159-60) = GetBase x4 / GetType x2 total (VV-163's "GetBase x3" count was itself off; VV-165's x4/x2 is the canon count). Format strings at 0x00db76f0/7698/7648/7600 re-decoded byte-exact by me.

## Focus 2: VV-165's three overrides of VV-163
- 00427da0 scope: VV-165 CORRECT, VV-163 WRONG. Mechanical brace matching on canon L20289-20324: if(unk30) L20292 > if(!(unk3c&8)) L20295 > if(inner) L20297 > if(ctrl) L20299 closes L20317; Has/Register (L20318-19) sit INSIDE if(inner), OUTSIDE if(ctrl). Impl places them exactly there. Row PASS (ctrl->FUN_008264c0(&data) also restored).
- 0042fe30: the impl matches canon L42137-74 directly (A: FUN_00403230(buf,0x400,+DAT_00db85e4,sum,unk04,unk08,cnt), keep in condition, sink->v44(buf, strlen(buf)+1); B: FUN_00403a00(+DAT_00db85c8,...), NO keep, sink->v34(&str,1); formats re-decoded byte-exact by me). Row PASS. Caveat: VV-163's basis in vv-163/verdicts.tsv is NOT truncated — it ends with the sink-length point, which the impl also restores; VV-165's "basis truncated mid-sentence" framing is inaccurate as a description of the TSV, though it does not affect the code's correctness.
- 004279c0: VV-165's added defects are consistent with the canon text (L21956-79): !unk04 return is separate from the current-handle null test; IsKindOf(unk04) is a call, not an input; the decrement is conditional on handle != FUN_00e207a8 (impl constant 0x00e207a8). Impl matches all elements. Row PASS.

## Focus 3: five-argument cast restoration (11 rows) — tokens verified against canon text
All type tokens are the canon DAT_ addresses as constants, verified in the canon bodies (not from VV-163): 004204c0 0x00f46e68/0x00f48428 (L42966); 00420590 0x00f46078/0x00f47aa8 (L34248); 00421bb0 same pair (L42651); 00421cf0 0x00f46e68/0x00f48448 (L35845); 00421e00 0x00f46e68/0x00f479f8 (L41972); 00421ef0 0x00f46e68/0x00f47a1c (L40348); 00422420 0x00f46e68/0x00f479b0 (L42716); 004224d0 0x00f46e68/0x00f479d4 (L42773); 00423d40 0x00f46078/0x00f47aa8 (L13650); 004246b0 cast1 0x00f460fc/0x00f461c4 and cast2 0x00f460fc/0x00f469f4 with 2nd argument = result itself (L11346-65); 0042e8e0 0x00f461c4/0x00f46b08 (L22196). All five argument slots (object, 0, src, dst, 0) present in the impl seams. (00422420/004224d0/00421cf0 are MISMATCH only for the separate alloc-failure byte-copy element below, not for the cast.)

## MISMATCH details (10)
1. 00421cf0 — alloc-failure branch: canon calls FUN_00bffa60(copy, value, 28) BEFORE the if(copy) test (L35845); impl byte-copies only when copy != 0.
2. 00422420 / 3. 004224d0 — same shape: canon CopyBytes(copy, value, 8) is unconditional after new Entry (L42724-26 / L42781-83); impl guards it with copy != 0. (In canon the null test that survives is inside Add, which the impl does reproduce.)
4. 00425620 — same shape: canon strcpy_s(name, length, source) unconditional after FUN_0086b930(length) (segment L36414-20); impl copies only when its alloc seam reports success.
   (Items 1-4: divergence is confined to the allocation-failure branch, where the canon calls the copy with a null destination. VV-165 declared no bug-fixed special handling for these rows.)
5. 00422ba0 — Holder construction absent: canon does new Holder + h->Set(node) after building the node and returns the Holder; make_transform_holder has no holder/Set seam at all and returns only the node.
6. 00422d70 — h->Set(node) absent: canon order is new Outer -> new Holder -> h->Set(node) -> out->FUN_00599910(h); impl is new_outer -> new_holder -> attach(out, h), and the node is never passed to any seam after construction.
7. 00427bc0 — (a) canon stores DAT_0116f2b0 = GetFileName() (the name pointer, L26049); impl stores the constant 1 as a marker. (b) the error call's format string "MODEL ERROR: Could not %s file '%s'." (L26053) is not present in the error_log seam (only the load/find choice and the name are passed).
8. 0042be50 — same format-string drop in the error call (L17554); everything else restored.
9. 0042d8b0 — (a) canon evaluates FUN_0058a820() twice in the && chain (L37224); impl calls cache_available() once and reuses it (VV-163 had recorded the draft's double call as matching, so this is a regression introduced by the rewrite). (b) source->GetName() (virtual, segment declaration) is snapshot into the source_name input; the source object is not even a parameter.
10. 0042d4e0 — owner->GetName() (virtual, segment declaration) snapshot into the owner_name input; the rest (0x104 caps, FUN_0058a820() double call, type==9 two attempts / -1 single, task+v28, FUN_0042a1c0 fallback, "Meshes\" prefix byte-verified at 0x00db84e0: 77 101 115 104 101 115 92 0) is correct.

## Other self-verified constants
- .rdata strings re-decoded by me and byte-exact: 0x00db76f0/7698/7648/7600 (teleport), 0x00db7818 (004245e0), 0x00db7a38 (004256f0), 0x00db7cc4 (00426670), 0x00db7cdc (00426af0), 0x00db7d34 (00426e30), 0x00db7f60 (00429db0, arg order iPost/iRefs/iBackground/iTasks is canon's own), 0x00db85e4/0x00db85c8 (0042fe30), 0x00db84e0 "Meshes\" (0042d8b0/0042d4e0). "BackgroundCloneThread" (0042c320) confirmed present as a byte string in the binary. Caps 260 / 0x104 checked per row in verdicts.tsv.

## Rules observed
- No code edited (judgment only), no ledger flip, no PC access, no key material touched, /tmp not used (scratch canon extracts under ra-182/ were deleted after use; test target deleted).
- Completed: 2026-12-08 (JST).

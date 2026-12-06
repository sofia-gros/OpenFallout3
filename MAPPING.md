# IDENT146 RELEASABLE — MAPPING (ICF placements enumerated from canon recheck)

ICF rows are drafted once; every enumerated placement from the recheck evidence is listed here. Free rows have no vtable placement.

| VA | kind | presences | placement evidence (from recheck blocker text) | drafted module |
|---|---|---|---|---|
| 0x0076b3f0 | ICF | 3 | none — body is ICF-folded across 3 vtables (slots 6, 18); body and every placement are enumerated in canon. No unique defining owner exists in the binary by construction (linker fold), so there is nothing further to identify. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0076d7f0 | FREE | 0 | none — free function in a known file; the global it touches is positionally identified (0x0107a0d4). The global's original name is a label, not computation. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0076de80 | FREE | 0 | none — free function; global positionally identified (0x0107a104). | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0077b320 | ICF | 4 | none — ICF-folded across 4 vtables (slots 2, 98, 305); body and all placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x007f8824 | FREE | 0 | none for the function — it is a free function in a known file and its computation is complete. (The global at 0x00f71430 itself has no canon name; it is positionally identified, which is all a port of this getter needs.) | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0083ec20 | FREE | 0 | none — free function; global positionally identified. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0083ec30 | FREE | 0 | none — free function; global positionally identified. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0090efc0 | ICF | 2 | none — folded body present in 2 vtables at slot 9 (Havok shape classes); body and placements enumerated. | fo3_physics/ident146_rel_havok |
| 0x00840c30 | FREE | 0 | none — free function (f3twins file: body byte-matched from the New Vegas twin set); global positionally identified. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0086a880 | FREE | 0 | none — free function; global positionally identified. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0076cc10 | FREE | 0 | none — free function; global positionally identified. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0089f4f0 | FREE | 0 | none — free function; global positionally identified. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0076ceb0 | FREE | 0 | none — free function; global positionally identified. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x008d40b0 | FREE | 0 | none for the function — free function in a known file; canon gives the parameter struct's complete layout contract (14 bytes, flag word at +0xc) as stand-in S_008d40b0, and the function's address is stored in a .data table (0x00f79488). Only the struct's original name is missing, which does not change the computation. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x008e8b00 | ICF | 3 | none — ICF-folded across 3 vtables at slot 42 (NiObject-family classes); placements enumerated. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x009479b0 | ICF | 14 | none — ICF-folded across 14 vtables (slots 11, 42); placements enumerated. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x007527c0 | FREE | 0 | none for the function — free stdcall forwarder in a known file; all 22 call sites are in HighProcess functions (wave-2 caller analysis), and the callee is VA-identified. The parameter type is a canon stand-in (C_007527c0) whose only relevant contract is the forwarded method. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x0078bd10 | FREE | 0 | none — free function; global positionally identified. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x007f3a90 | FREE | 0 | none — free forwarder; callee VA-identified (itself a stand-in-named canon function, drafted as its own row). | fo3_gamebryo_core/ident146_rel_game_b |
| 0x007e1050 | ICF | 4 | none — folded body in 4 vtables (slots 4, 58); canon file is the named original niboolinterpolator.cpp; body and placements enumerated. | fo3_gamebryo_core/ident146_rel_gamebryo |
| 0x00811490 | ICF | 14 | none — ICF-folded across 14 vtables (slots 48, 125; common bases BaseFormComponent / TESForm); body and placements enumerated. | fo3_gamebryo_core/ident146_rel_gamebryo |
| 0x008257f0 | ICF | 2380 | none — trivial body folded across 2,380 vtable presences; no unique defining owner exists in the binary by construction. | fo3_gamebryo_core/ident146_rel_gamebryo |
| 0x00923040 | ICF | 3 | none — ICF-folded across 3 vtables at slot 11 (hkStreamReader family); placements enumerated. | fo3_gamebryo_core/ident146_rel_gamebryo |
| 0x00802330 | ICF | 17 | none — folded across 17 vtable presences; placements enumerated. Canon file is the named original nicapsulebv.cpp. | fo3_gamebryo_core/ident146_rel_gamebryo |
| 0x00882710 | ICF | 483 | none — trivial body folded across 483 vtable presences; no unique defining owner exists by construction. | fo3_gamebryo_core/ident146_rel_gamebryo |
| 0x007f9230 | ICF | 8 | none — ICF-folded across 8 vtables; placements enumerated. | fo3_gamebryo_core/ident146_rel_gamebryo |
| 0x00860380 | ICF | 2 | none — ICF-folded across 2 vtables (slots 13, 35); placements enumerated. | fo3_gamebryo_core/ident146_rel_gamebryo |
| 0x00923030 | ICF | 3 | none — ICF-folded across 3 vtables (hkStreamReader family); canon file is the named original hkmemorysystem.cpp. | fo3_physics/ident146_rel_havok |
| 0x00896c00 | ICF | 8 | none — ICF-folded across 8 vtables (slots 7, 33, 37, 116) in hkpconvexlistshape.cpp context; body and placements enumerated. | fo3_physics/ident146_rel_havok |
| 0x0090e7b0 | ICF | 18 | none — ICF-folded across 18 vtables at slot 6 (hkpShape family); placements enumerated. | fo3_physics/ident146_rel_havok |
| 0x0090e9a0 | ICF | 2 | none — ICF-folded across 2 vtables (slots 2, 13); placements enumerated. | fo3_physics/ident146_rel_havok |
| 0x00923020 | ICF | 2 | none — ICF-folded across 2 vtables at slot 8 (hkStreamReader family); placements enumerated. | fo3_physics/ident146_rel_havok |
| 0x007efe40 | ICF | 2 | none — ICF-folded across 2 vtables; placements enumerated. | fo3_physics/ident146_rel_havok |
| 0x007ee830 | ICF | 3 | none — ICF-folded across 3 vtables; placements enumerated. | fo3_physics/ident146_rel_havok |
| 0x00921b90 | ICF | 22 | none — ICF-folded across 22 vtables; placements enumerated. | fo3_physics/ident146_rel_havok |
| 0x008491f0 | FREE | 0 | none — free function; the callee BuildSqrtLut is real-named in canon and the global is positionally identified. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x0085e200 | ICF | 6 | none — ICF-folded across 6 vtables at slot 36 (NiGeometryData family); placements enumerated. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x00887da0 | ICF | 8673 | none — trivial body folded across 8,673 vtable presences; no unique defining owner exists by construction. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x00901e10 | FREE | 0 | none — free function; the global is positionally identified. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x0094df00 | ICF | 9 | none — ICF-folded across 9 vtables at slot 42 (bhkRefObject family); placements enumerated. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x009509e0 | ICF | 6 | none — ICF-folded across 6 vtables at slot 42; placements enumerated. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x008e90c0 | ICF | 3 | none — ICF-folded across 3 vtables at slot 42; placements enumerated. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x0093e470 | FREE | 0 | none — free function; global positionally identified (canon even names it g_012685e0). | fo3_gamebryo_core/ident146_rel_game_b |
| 0x007961c0 | ICF | 30 | none — trivial body folded across 30 vtable presences; no unique defining owner exists by construction. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x00405e40 | ICF | 2 | none — ICF-folded across 2 vtables (slots 10, 99; common bases include TESForm / TESModel family); body, offset and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x00424320 | ICF | 3 | none — ICF-folded across 3 vtables (slots 122, 463); body, offset and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0046c650 | ICF | 3 | none — free constant function, also ICF-folded across 3 vtables; body and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x00550740 | ICF | 8 | none — ICF-folded across 8 vtables (slots 22, 83, 90); body, offset and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x006c0eb0 | ICF | 2 | none — ICF-folded across 2 vtables at slot 11 (QueuedFile family); placements enumerated. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x0070c910 | ICF | 5 | none — ICF-folded across 5 vtables (slots 22, 180; common bases ActorValueOwner / TESForm family); body, offset and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0072a410 | FREE | 0 | none — free constant function in a known file; its sole call site is inside a PlayerCharacter method with the receiver a member subobject, so even the usage context is known. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x0073b340 | ICF | 3 | none — ICF-folded across 3 vtables (slots 50, 420); body, offset and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x0073b3a0 | ICF | 3 | none — ICF-folded across 3 vtables (slots 51, 285); body, offset and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x00ab6b20 | ICF | 3 | none — ICF-folded across 3 vtables (slots 4, 36); body, offset and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x00bc8610 | ICF | 2 | none — ICF-folded across 2 vtables (slots 9, 17); body, offset and placements enumerated. | fo3_gamebryo_core/ident146_rel_game_a |
| 0x00423bd0 | FREE | 0 | none — free constant function in a known file. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x0054b780 | FREE | 0 | none — free function in a known file; computation complete (a widening identity, typical of a folded conversion stub). | fo3_gamebryo_core/ident146_rel_game_b |
| 0x00581a50 | FREE | 0 | none — free function in a known file. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x00582630 | FREE | 0 | none — free function in a known file. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x006f50b0 | FREE | 0 | none — free function in a known file. | fo3_gamebryo_core/ident146_rel_game_b |
| 0x00a4c6e0 | FREE | 0 | none — free function in a known file (Havok serialize area of f3blk_00a40000). | fo3_physics/ident146_rel_havok |

# S2-W2-NIAVOBJECT lane status

- Lane: S2-W2-NIAVOBJECT, worktree A:\Project\openfo3-s2-w16 (branch port/s2-w16) @ 2413b32 (verified via git log).
- Canon: niavobject.cpp (divergent 2 / missing 35, +1 modernization out of scope), ninode.cpp (divergent 2 / missing 31, +2 modernization out of scope). Ledgers: audit/chunks/ledger-G067.tsv, ledger-G068.tsv. All decomp bodies read (f3_decomp niavobject.cpp + ninode.cpp + ninode_packet_decls.h flag definitions).
- Plan: new runtime scene-graph module crates/fo3_gamebryo_core/src/scene_graph.rs (arena objects, update passes, property states, cloning, child-array ops) + NiBound::merge in lib.rs + canon load/save fixes in crates/fo3_nif/src/blocks/node.rs.
- Notes: viewer-string literal names and the shared class-name strings are runtime-initialized (zero in the file image; verified by PE dump on the PC) — structure/order/conditions implemented exactly, literal names descriptive. Fallout3.exe PE string dump scripts staged at A:\Project\openfo3-re\staging\dump-strings{,2}-niavobject.ps1.
- State: writing scene_graph.rs.
- Builds/tests: none (coordinator verification queue).

## COMPLETE 2026-12-05 — local commit c41ddb3 (branch port/s2-w16), tree clean, no push. Queued for coordinator verification (no builds/tests in this lane).

Files changed (3):
- crates/fo3_gamebryo_core/src/scene_graph.rs (new, ~2500 lines + tests)
- crates/fo3_gamebryo_core/src/lib.rs (pub mod scene_graph; NiBound::set/merge)
- crates/fo3_nif/src/blocks/node.rs (canon read_streamed for NiAVObject/NiNode, NiNode flag clear, write_binary for both, tests)

Rows implemented: niavobject.cpp divergent 2 (00826d00 LoadBinary, 00827480 NiNode load) + missing 35 (all); ninode.cpp divergent 2 (0082db60 LoadBinary, 0082e780 child-list load) + missing 31 (all). Modernization rows left untouched: niavobject 00827200, ninode 0082eae0 + 00854c00.

Canon citations: f3_decomp niavobject.cpp (@fnv 0x00a59c90–0x00b4e150 bodies), ninode.cpp (@fnv 0x00a5d8a0–0x00a5efa0 bodies), ninode_packet_decls.h (flag helpers Selected bit1 / Transform bit2 / Rigid bit4 / Bound13 / Bound19, NiBound::Set, GetBound default), nimatrix3.cpp @fnv 0x00a588a0 (transposed multiply used in ApplyTransformToChildren), nibound.inl @fnv 0x00a7fdd0 (bound update order T + (R*c)*s).

Unproven / modelled items:
1. Viewer-string literal names: the name strings are runtime-initialized fixed-string globals (zero in the Fallout3.exe file image; verified by PE dump from the PC, scripts in A:\Project\openfo3-re\staging). Entry order, conditions, values and the two confirmed literals ("NiNode" class entry cross-referenced from ninode.cpp, "m_bVisual") are exact; the remaining entry names are descriptive equivalents.
2. NiBound::Merge body and NiAVObject::ApplyTransform body belong to other canon files (nibound.cpp / niavobject PASS rows) not in this assignment; implemented with the standard sphere-merge / transform-compose semantics and called from the assigned functions.
3. NiStream two-phase load (LoadBinary counts + LinkObject resolution) vs the port's one-pass NIF parse: NiNode::read keeps storing effect refs for existing consumers; the canon elements added are the 0x200000 flag clear, the versioned read_streamed paths, and the legacy-collision branch. The link-phase discard of effects is reproduced in NiNode::read_streamed (effects not read there).
4. A few shell-attributed rows are ambiguous in the decomp (the +0x18 byte setter 0083bf50, the slot-63 call in Update 008264f0, InsertChild wrapper 0082d700): implemented by their ledger traces' observable operations and noted in code docs.

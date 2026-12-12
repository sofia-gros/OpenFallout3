# S2-F4-M6A-IMPL STATUS — DONE
- Commit 34fbfae on port/s2-w87 (PC A:\Project\openfo3-s2-w87, cloned --local from w86 tip 658110e).
- File: crates/fo3_combat/src/ai_process.rs, +1297/-1 lines (two destroy bodies + hooks + 14 tests; HighProcessState grown 0x44c→0x45c with trailing pad, existing size assertion updated).
- MiddleLow call target used: caller-supplied destroy_base hook whose production target is MiddleLowProcessState::destroy(&mut self, own_vtable: u32, hooks: &MiddleLowProcessTeardownHooks) (verified present at w86 tip). High's base hook target is the new MiddleHighProcessState::destroy.
- Tests: fo3_combat before 105 lib + 3 + 0 = 108; after 119 lib + 3 + 0 = 122 (+14 new, all green).
- Binary-vs-SPEC disagreements (binary followed): SPEC §2.1 zero stores for +0x138/+0x220/+0x11c are inside the non-null branch, not unconditional (same pattern High +0x34c/+0x350/+0x424/+0x418); High lastSpoke +0x25c and DetectList first list-head drains are unconditional calls (value even when 0), lastSpoke drains after the +0x3c4/+0x2c4 zero stores; High +0x3ac zero store is inside the outer non-null branch.
- Ready for RA: (ledger-G020.tsv, VA 00762d80), (ledger-G019.tsv, VA 00743580). No ledger edits made.

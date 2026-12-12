# S2-RA-M6C — independent re-audit M6c destructors
Status: COMPLETE — both rows PASS (2 minor test-pinning gaps, implementation correct)
Target: commit c4ebfdd6d92c9ecdadc4482ab7cd4bd814a32177 branch port/s2-w89, ai_process.rs (+1424/−1 vs 58cd673, verified via PC git)
Canon: Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 verified locally before disassembly.
Method: own objdump of 0x728140 (152B) and 0x781910 (2001B); own RTTI walk (all 6 Character tables → TD .?AVCharacter@@ 0xf6bab4; all 6 PlayerCharacter tables → .?AVPlayerCharacter@@ 0xf4e4d4); fetched file verified as PC git blob at c4ebfdd (LF-normalised).
Verdicts: (ledger-S018.tsv, 00728140) PASS; (ledger-S019.tsv, 00781910) PASS.
Findings: T-1 D-1 buffer==0 junk-retention at +0x9b0/+0x9b4 untested; T-2 D-2 re-read/recheck untestable with stateless array mock. No code divergences.

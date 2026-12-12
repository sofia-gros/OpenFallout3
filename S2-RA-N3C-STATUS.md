# S2-RA-N3C — independent re-audit (COMPLETE)
Target: b16892b11a7a82663e398776e1f408f6e8d2e88e on port/s2-w93, ni_runtime_dtors.rs, 5 dtors C-1..C-5
Method: own objdump disassembly of Fallout3_ref.exe (md5 cca1519163124089e768cfe336c416a5); file fetched via git archive from PC worktree.
Blob verify: PC rev-parse blob = a10e8dc8e612bf3ccb36844f9f8291916a1b36fe; local tar is CRLF (Windows git-archive export), LF-normalised content hashes to exactly that value. Base blob 16fa02b81d6cc7f16cbaa027243881961ba3ad9f matches 83c95e9. Pure append verified bytewise: new = base + 1965 lines, 0 deletions (PC diff --stat agrees).
Verdicts: C-1 PASS, C-2 PASS, C-3 PASS, C-4 PASS, C-5 PASS (one modelling note, below). Overall slice: PASS.
Note (C-5): binary passes loop index as 2nd stack arg to 0x8c16c0 (push %edi at 8c18b5; callee ret $0x8, index compared vs count at callee 8c16c7). Port's SequenceMapStepFn hook (like SPEC §4 step 2a) omits the index parameter; the value is the deterministic loop counter, reproducible from call order, and no effect of this body itself diverges. Flagged for parent judgement, not counted as a body trace divergence.
No execution-risk flags encountered.

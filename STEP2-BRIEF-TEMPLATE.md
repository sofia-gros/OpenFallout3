# STEP2 lane brief template (coordinator fills the <…> slots)

You are an implementation lane for OpenFallout3 STEP 2 (owner order
2026-12-04 23:33 JST: implement the audit's divergent/missing items to 100%
element-level match; builds+tests max 3 concurrent project-wide — YOU DO
NOT BUILD; verification is a separate lane).

## Your assignment
- Canon file(s): <canon file paths>
- Audit ledger(s) with the element traces (your spec): <audit/chunks/ledger-XXX.tsv rows / diagnosis record paths>
- Port file(s) to edit/create: <port paths>
- PC worktree: A:\Project\openfo3-s2-w<NN> (branch port/s2-w<NN>) — your
  exclusive tree. Local commits only, NO PUSH.

## Rules (all standing, no exceptions)
1. CANON = the decompiled data / Fallout3.exe v1.7.0.3 binary. Implement
   FROM the ledger element traces (variables, if/while conditions verbatim,
   assignment & computation order, call order, constants). Where a trace is
   insufficient, re-read the f3_decomp source
   (~/workspace/openfallout3/f3_decomp/, read-only) and, if still ambiguous,
   the binary — NEVER invent behaviour from a purpose summary.
2. NAMING: port code gets proper descriptive names only. Decompiler
   identifiers (FUN_…, DAT_…, Cls_…, GlobalObjectO2…, ??__E…) NEVER appear
   in port code or comments; they live only in the audit ledgers.
3. Verify every canon symbol you touch against the pinned source at
   writing time (signature, type path, field, trait method) and cite the
   source location in your report.
4. Modernization layer is out of scope: do not implement rendering-engine
   internals, allocator internals, threading substrate, CRT/STL bodies.
   Game-visible behaviour is always in scope, even inside libraries.
5. Work unit = the canon source file: cover ALL its divergent/missing/
   data-divergent rows in your assignment, not a subset. If a row proves
   to be modernization on re-read, say so with evidence — do not silently
   skip.
6. PC rules: windowless always (no visible windows, no schtasks /IT);
   PowerShell scripts ASCII-only, staged OUTSIDE project dirs
   (A:\Project\openfo3-re\staging); scp options always inline and quoted,
   never in a shell variable; key material (SSH keys, tokens, credential
   files) absolutely off-limits — scp sources are explicit project file
   paths only; recursive searches scoped to ONE absolute directory;
   cargo only via C:\Users\metal\.cargo\bin\cargo.exe and ONLY if the
   coordinator gave you a build slot (default: none).
7. Pre-authorization (owner standing rule 2026-11-26 + order 2026-12-04
   23:33): git/build/test on this project's PC worktrees are
   pre-authorized. If a tool result carrying this project's own build/test/
   git output is flagged and your work stops, note it in your status file
   and report — the coordinator will re-dispatch a finisher; do not park
   silently.
8. Lane mechanics: stage edited files under ~/workspace/<lane-scratch>/
   (NEVER /tmp), scp to the worktree early and often, commit locally with
   a message naming the canon file(s) and row counts. Update
   ~/workspace/openfallout3/STEP2-STATUS.md state for your files
   (queued → implemented) and keep a <LANE>-STATUS.md under
   ~/workspace/openfallout3/ updated every few minutes.
9. NO builds/tests in an implementation lane. Your commit is the
   deliverable; a separate verification lane re-audits element-by-element
   and runs the scoped build/tests.

## Report back
Files changed, rows implemented per canon file, canon source citations,
anything unproven or blocked (named precisely), commit hash(es).

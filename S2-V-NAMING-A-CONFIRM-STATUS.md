# S2-V-NAMING-A-CONFIRM — CONFIRMED, rows flipped to verified-PASS (2026-12-05)

Light confirmation lane for the NAMING-A blocker resolution. Target:
worktree A:\Project\openfo3-s2-w11 (branch port/s2-w11) @ commit
b3366677b896ab7192772cceefd046172524a097 (FIX1, see
S2-W1-NAMING-A-FIX1-STATUS.md). PC via ssh-pc.sh, windowless,
read-only. No builds run (comment-only fix; build/test already PASS
per S2-V-NAMING-A: cargo check exit 0; cargo test 116 passed /
0 failed / 1 ignored). No pushes.

## Check 1 — commit diff is exactly the 2 comment lines: PASS

`git rev-parse HEAD` = b3366677b896ab7192772cceefd046172524a097;
worktree clean (`git status --porcelain` empty).
`git show --stat b336667`: 2 files changed, 2 insertions(+),
2 deletions(-) — crates/fo3_esm/src/query.rs, crates/fo3_esm/src/records/dial.rs.

Full diff (`git show b336667`), verbatim:

```
diff --git a/crates/fo3_esm/src/query.rs b/crates/fo3_esm/src/query.rs
@@ -693,7 +693,7 @@ impl<R: Read + Seek> EsmReader<R> {
-        // 参照元: `references/openmw/components/esm4/script.hpp:114` (FUN_GetIsID = 72 = 0x0048)
+        // 参照元: `references/openmw/components/esm4/script.hpp:114` (GetIsID = 72 = 0x0048)
diff --git a/crates/fo3_esm/src/records/dial.rs b/crates/fo3_esm/src/records/dial.rs
@@ -574,7 +574,7 @@ impl InfoRecord {
-                        // 参照元: `references/openmw/components/esm4/script.hpp:114` (FUN_GetIsID = 72 = 0x0048)
+                        // 参照元: `references/openmw/components/esm4/script.hpp:114` (GetIsID = 72 = 0x0048)
```

Exactly the 2 cited comment lines (query.rs:696, records/dial.rs:577),
only the `FUN_` prefix stripped, OpenMW citation otherwise intact,
nothing else in the commit.

## Check 2 — zero decompiler identifiers: PASS

Tree grep (PowerShell, exit code captured reliably):

```
git grep -n -E 'FUN_|DAT_|Cls_|GlobalObjectO2' -- crates/fo3_combat crates/fo3_esm crates/fo3_ui crates/fo3_viewer
TREE_GREP_EXIT=1
TREE_MATCH_COUNT=0
```

(git grep exit 1 = no matches; zero match lines printed. An earlier
cmd run of the same grep also printed no matches; its %ERRORLEVEL%
echo was discarded as unreliable because cmd expands it at parse
time in compound commands — the PowerShell run above is the
authoritative one.)

Commit added-lines grep: the 2 added lines of b336667 extracted via
`git show b336667 --format=` filtered to `+` lines (excluding `+++`),
matched against `FUN_|DAT_|Cls_|GlobalObjectO2`:

```
ADDED_LINES:
+        // 参照元: `references/openmw/components/esm4/script.hpp:114` (GetIsID = 72 = 0x0048)
+                        // 参照元: `references/openmw/components/esm4/script.hpp:114` (GetIsID = 72 = 0x0048)
ADDED_HIT_COUNT=0
```

(Japanese comment text arrives mojibake over SSH; the ASCII pattern
region is intact and hit-free.)

## Flip

Both conditions hold, so the NAMING-A naming-sweep rows are flipped
to **verified-PASS** in ~/workspace/openfallout3/STEP2-STATUS.md
(scope: NAMING-A's crates as present in w11 — 158 address-form
occurrences: fo3_combat 32, fo3_ui 122, fo3_viewer 4, 48 distinct
ids, plus the 2 fo3_esm `FUN_<Name>` label citations; commits
d1651cf + 9e2f66f + dcc7809 + b336667), on the basis of the original
S2-V-NAMING-A verification (re-audit exact + scoped build/test PASS,
116 passed / 0 failed / 1 ignored) plus this grep confirmation.
Queue summary, per-file NAMING-A entry, and the FIX1 entry in
STEP2-STATUS.md updated accordingly. S2-V-NAMING-A-CONFIRM done;
slot released.

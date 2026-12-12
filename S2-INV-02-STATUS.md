# S2-INV-02 — b052_matrix4.rs hash discrepancy reconciliation

Lane: INV-02 (read-only investigation). Date: 2026-12-07 (JST). No code or tree was edited; PC scratch dir `inv02-scratch` was created under `A:\Project\openfo3-integrate` for blob extraction and deleted afterwards (`SCRATCH_CLEANED`).

## Verdict (summary)

**The payload that landed in main is BYTE-IDENTICAL to the verified vv-25 payload — not merely identical modulo line endings.** The discrepancy is a measurement-target difference, not a content difference:

- BL-05's hash `B88B23CD…A025` is the correct SHA-256 of the **PC working-tree file** in `A:\Project\openfo3-integrate`. That file has CRLF line endings because the PC's Git has `core.autocrlf=true` (Git for Windows system config), which converts LF→CRLF at checkout.
- MG-03's claim is **correct**: the committed **blobs** in both `integrate @ 16b50e7` and `main @ 57148fd` hash to `7e29818f…b46d95`, exactly matching the vv-25 verified payload.
- Neither lane fabricated a number; BL-05 measured a different object (checked-out working tree) than MG-03 (committed blob). The merge's payload guarantee is **intact**.

## 1. VM — vv-25 clone (`~/workspace/openfallout3/vm-drafts/vv-25/repo` @ d944c5f)

`git log` HEAD = `d944c5f99a2d085580545dc95e904df96ecf860a` ("VV-25F: hkmatrix4 fixes (G091)").

| File | Source | Bytes | CR | LF | SHA-256 |
|---|---|---|---|---|---|
| b052_matrix4.rs | working tree | 6690 | — | — | `7e29818f8c0ef76b40a7d9f779e2a9c62397c4165321322c89c1e60f27b46d95` |
| b052_matrix4.rs | `git show d944c5f:…` blob | 6690 | 0 | 169 | `7e29818f8c0ef76b40a7d9f779e2a9c62397c4165321322c89c1e60f27b46d95` |
| b052_matrix4.rs | `git show HEAD:…` blob | 6690 | — | — | `7e29818f8c0ef76b40a7d9f779e2a9c62397c4165321322c89c1e60f27b46d95` |
| b052_matrix4_tests.rs | working tree | 1982 | — | — | `f81e967035b40f41238b8702267fadf31e1ba07b9feae0aec6dadd8b8b821a39` |
| b052_matrix4_tests.rs | `git show d944c5f:…` blob | 1982 | 0 | 61 | `f81e967035b40f41238b8702267fadf31e1ba07b9feae0aec6dadd8b8b821a39` |
| b052_matrix4_tests.rs | `git show HEAD:…` blob | 1982 | — | — | `f81e967035b40f41238b8702267fadf31e1ba07b9feae0aec6dadd8b8b821a39` |

Working tree = blob in vv-25 (VM git does not convert). Both blobs are pure LF (0 CR bytes); CR-stripped hashes equal the raw hashes trivially.

## 2. PC — `A:\Project\openfo3-integrate` (via ssh-pc.sh, session 0, windowless)

Repo state confirmed: HEAD = `16b50e7c8832b96562ff1b1cb786f44b9852c03b` on branch `integrate`; `57148fd` resolves to "merge to main: src/havok/common/base/math/matrix/hkmatrix4.cpp (ledger-G091, 16 rows verified)".

### Line-ending configuration

- `git config --get core.autocrlf` → **`true`**
- Origin: `git config --list --show-origin` → `file:D:/Program Files/Git/etc/gitconfig  core.autocrlf=true` — i.e. the **Git for Windows system-level default**, not a repo setting (`--local` and `--global` are both unset).
- `core.eol`: unset.
- `.gitattributes` at repo root: **none**.
- `git check-attr text eol -- crates/fo3_physics/src/b052_matrix4.rs` → `text: unspecified`, `eol: unspecified`.

So with `autocrlf=true` and no attributes: git normalizes CRLF→LF on commit (blobs stay LF) and converts LF→CRLF on checkout (working-tree files become CRLF). Hashing a checked-out file on this PC therefore never matches the blob hash for any LF file.

### Hashes measured on the PC

| File | Source | Bytes | CR | LF | SHA-256 | CR-stripped SHA-256 |
|---|---|---|---|---|---|---|
| b052_matrix4.rs | working tree (branch integrate) | 6859 | 169 | 169 | `b88b23cd4380c27b035152eafe663a42588e2a4b0e7e3b21423546f36de9a025` | `7e29818f8c0ef76b40a7d9f779e2a9c62397c4165321322c89c1e60f27b46d95` |
| b052_matrix4.rs | blob `16b50e7` (integrate) | 6690 | 0 | 169 | `7e29818f8c0ef76b40a7d9f779e2a9c62397c4165321322c89c1e60f27b46d95` | (same) |
| b052_matrix4.rs | blob `57148fd` (main) | 6690 | 0 | 169 | `7e29818f8c0ef76b40a7d9f779e2a9c62397c4165321322c89c1e60f27b46d95` | (same) |
| b052_matrix4_tests.rs | working tree (branch integrate) | 2043 | 61 | 61 | `418650838e1406d512e04cbba32e4f28eb30240a29021f70af8ed382dd404399` | `f81e967035b40f41238b8702267fadf31e1ba07b9feae0aec6dadd8b8b821a39` |
| b052_matrix4_tests.rs | blob `16b50e7` (integrate) | 1982 | 0 | 61 | `f81e967035b40f41238b8702267fadf31e1ba07b9feae0aec6dadd8b8b821a39` | (same) |
| b052_matrix4_tests.rs | blob `57148fd` (main) | 1982 | 0 | 61 | `f81e967035b40f41238b8702267fadf31e1ba07b9feae0aec6dadd8b8b821a39` | (same) |

Blobs were extracted checkout-free with `git show <commit>:<path>` redirected to a temp file under the project scratch and hashed with .NET SHA-256 (byte-exact, no PowerShell text pipeline).

Note: BL-05's reported hash `B88B23CD4380C27B035152EAFE663A42588E2A4B0E7E3B21423546F36DE9A025` matches the PC working-tree measurement exactly (lowercased above).

## 3. Content comparison (diff evidence)

- vv-25 blob vs integrate blob vs main blob: **identical length (6690 / 1982 bytes), identical SHA-256** — a byte-for-byte diff is empty by construction; there is nothing to diff.
- PC working tree vs blob: working-tree length = blob length + exactly the LF count (6690 + 169 = 6859; 1982 + 61 = 2043), CR count = LF count (every line got a CR), and the CR-stripped working-tree hash equals the blob hash. This proves the **only** difference between the PC working-tree file and the verified payload is one inserted CR byte before each LF — pure autocrlf checkout conversion, zero content difference.

## 4. Conclusion

1. **Source of the discrepancy:** BL-05 hashed the PC *working-tree* file, which Git for Windows had converted to CRLF at checkout under system-level `core.autocrlf=true`. MG-03 hashed/verified the *committed blobs* (or pre-conversion copies). Both numbers are accurate for the object each measured; the assumption "working-tree hash on the PC == blob hash" is the false one.
2. **No autocrlf corruption at commit time:** blobs in both `16b50e7` (integrate) and `57148fd` (main) are pure LF and byte-identical to vv-25 @ d944c5f, for both `b052_matrix4.rs` and `b052_matrix4_tests.rs`. The scp→commit path preserved the payload exactly (git's CRLF→LF normalization on add/commit is what kept it so, and would have caught a CRLF-contaminated source by normalizing it back to the same LF blob).
3. **Payload guarantee: INTACT.** The payload in main is content-identical — in fact byte-identical — to the verified vv-25 payload. No merge invalidation.
4. **Standing hazard for future lanes:** on this PC, never verify payload hashes against checked-out working-tree files. Always hash the blob (`git show <commit>:<path>`) or a CR-stripped copy. Any future "hash mismatch" report from a PC working-tree measurement should be presumed to be this autocrlf artifact until a blob hash says otherwise.

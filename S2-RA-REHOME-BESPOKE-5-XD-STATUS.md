# S2-RA-REHOME-BESPOKE-5-XD — STATUS (independent re-audit)

Lane: S2-RA-REHOME-BESPOKE-5-XD (VM-side independent element re-audit, read-only — no commits, no ledger edits)
Target: commit 2dd77e6a070cf041de74f89da0e50ab5210eedd3 on port/s2-w54, parent verified == int6 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (PC `git show --format=%P`, w54 repo; tree clean at audit time).
Scope: ONE row — ledger-S001 L590, VA 0x00412360, extra_data.rs.
Pin: S2-REHOME-BESPOKE-5-ANALYSIS §6.2 route-A check.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rhb5xd/ (disx.py, disasm.txt, disasm2.txt, int6_extra.rs, new_extra.rs, diff.txt)
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — VERIFIED by md5sum.

## VERDICT: PASS — L590 (0x00412360) re-home on int6 is element-identical. Flip permitted for this row.

## (1) Binary body at 0x00412360 — re-verified myself (capstone, disasm.txt)
Complete body, nothing past it but int3 padding:
```
0x412360: push 0x71                  ; type 113
0x412362: call 0x40a4c0              ; lookup by type
0x412367: test eax, eax
0x412369: je   0x41236f
0x41236b: mov  eax, [eax+0xC]        ; present → payload dword at +0xC
0x41236e: ret
0x41236f: xor  eax, eax              ; absent → 0
0x412371: ret
```
Trace: lookup type 113 via 0x40a4c0 → present ? `[entry+0xC]` : 0. Exactly the RA-B5 (w27-basis) reading, independently re-derived here.

## (2) int6 `ExtraOcclusionPlane.plane` IS the +0xC payload dword — PROVEN
Canon side (my own disassembly, disasm.txt/disasm2.txt):
- Canon ctor for type 113 = 0x41f640 (called by the canon setter 0x412380 on the create path): `byte [esi+4] = 0x71` (type byte), `[esi+8] = 0` (next), `[esi] = 0xdb7228` (vtable), **`[esi+0xC] = 0`** — the sole payload dword, zero-initialised.
- Canon setter 0x412380 allocates **0x10 bytes** for the entry (0xC header + exactly 4 payload bytes), and on both paths (present at 0x4123bb, created at 0x4123fa) operates on **`lea ecx, [entry+0xC]`** — +0xC is the entry's only payload slot.
int6 side (landed code @ 2b5a302, whole-file context read):
- Variant: `pub struct ExtraOcclusionPlane { pub plane: u32 }` @1559 — the variant's ONLY field; enum arm @2002; `type_id` arm @2133 `ExtraOcclusionPlane(_) => 0x71` is the UNIQUE arm returning 0x71 (grep: single hit in the file).
- Landed setter `set_occlusion_plane` @5154: non-null → `p.plane = plane` on the existing entry or `add(ExtraOcclusionPlane { plane })`; null → `remove_by_type(0x71)`. Its only payload store is `plane` — the same write-or-create / remove-on-null shape as canon 0x412380 (which removes via 0x40a3f0 on null arg), and the W2-BSEXTRADATA-2 record states that row was implemented following its ledger trace exactly. The field the int6 setter writes, the typed getter reads, and the canon ctor/setter place at +0xC are one and the same slot.
- Trap re-confirmed live on int6: `payload_dword_at` @2172 has NO `ExtraOcclusionPlane` arm (whole-file identifier grep: occurrences only @1559/1562/2002/2133/2642/4228/4231/5160 — none inside `payload_dword_at`), so the w27 body `field_dword_or_zero(113, …)` would have returned 0 for every present entry. It was NOT carried. Route A taken, as pinned.

## (3) Composition identity — wrapper + typed getter vs binary trace
Committed wrapper (new file @6153):
```rust
pub fn field_for_type_113_at_dword_0(&self) -> u32 {
    match self.get_extra_occlusion_plane() {
        Some(v) => v.plane,
        None => 0,
    }
}
```
- Lookup gate: `get_extra_occlusion_plane` @4228 = `match self.get_by_type(0x71) { Some(ExtraData::ExtraOcclusionPlane(v)) => Some(v), _ => None }`. `get_by_type` @262: `has_type` presence-bit gate first (index 0x71>>3 = 0xE < 0x12, bit 0x71&7 — same gate arithmetic as canon 0x40a4c0 @0x40a4c8–0x40a4f4), then the cache probe — dead on int6: the cache's only write in the file is `invalidate_cache` @203 setting `[None; 0x8D]` — then `entries.iter().find(...)` head-to-tail **first match**. This is exactly RA-REHOME-GA's proven int6 `get_by_type` contract (presence gate → never-populated cache → first-match walk), re-judged here against this body per analysis §6.1 (not inherited from RA-B5's w27 seam judgement).
- Presence semantics: presence bit clear → None → 0, even if storage held an entry — canon identical (gate precedes the walk in 0x40a4c0).
- Variant selection: an entry with type byte 0x71 is necessarily the `ExtraOcclusionPlane` variant on int6 (type_id is derived from the variant; the 0x71 arm is unique), so the typed getter's `_ => None` arm is unreachable for a found entry — no observable divergence.
- First-match under duplicates: canon walk returns the head-most chain node; int6 `find` returns the first Vec entry; type 0x71 is not in int6 `add`'s prepend set {0x0C,0x0D,0x0E,0x15,0x2B}, so Vec order == chain order (RA-GA-proven `add` behaviour). First match coincides.
- Result: present → `plane` (= +0xC dword, §2), absent → 0. Element-identical to the binary trace for every reachable state. The inherited seam disclosure (RA-B5 (a): callee 0x40a4c0 itself 未実装) remains NON-BLOCKING, re-judged against int6's `get_by_type` body as §6.1 requires.
- Modelling note (non-blocking, pre-landed): canon's +0xC dword holds a refcounted plane handle (canon setter assigns it via the smart-pointer helper 0x8e9650); int6 holds it as the `u32` handle `plane`. The L590 trace reads the dword verbatim with no arithmetic, so the handle-as-u32 model reproduces this row's every result; the class model itself is the W2 lane's landed, separately-audited decision, not this slice's change.

## (4) Diff exactness — +16/−0, one wrapper + one test, nothing else
- PC `git diff --stat 2b5a302 2dd77e6` (w54 repo): `crates/fo3_gamebryo_core/src/extra_data.rs | 16 ++++++++++++++++` — 1 file, 16 insertions, 0 deletions. Commit parent == 2b5a302 exactly.
- Blob SHA-1 cross-proof: PC `git rev-parse <commit>:…/extra_data.rs` returns base blob `f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf` and new blob `08d5d9f13fbfd7c368ede17992cb88d884e01208`. Files fetched read-only via `git show` + scp to my scratch; `git hash-object`-equivalent SHA-1 computed locally over the fetched bytes reproduces BOTH blob ids exactly (base blob also matches the INT-25/analysis-recorded f22c1d9e…). The audited bytes are the committed bytes.
- Local diff of the two fetched files: exactly 16 added lines, 0 removed — wrapper + doc comment @6153–6160 (placed after the type-112 wrapper, body verbatim the §6.2 route-A form) and test @11054–11061 inside the pre-existing `rehome_bespoke_xd_tests` module (module itself already on int6 from BESPOKE-1-XD; only the test fn is new). No existing body/arm/struct/test modified; no `payload_dword_at` arm added (route B not taken).

## (5) Test audit — expectation is the canon value path
Test `field_for_type_113_defaults_to_zero`: empty list → asserts 0; then `list.add(ExtraData::ExtraOcclusionPlane(ExtraOcclusionPlane::new(0xABCD)))` → asserts 0xABCD.
- 0xABCD is a hand-chosen planted input (the same plant value as the w27 original test, per the RA-B5 record), not an implementation output: the wrapper contains no such constant, and the expectation follows from the binary trace alone (present → return the stored +0xC dword, whatever it is). Any value would do; the assertion is input→output identity through the canon path.
- The present-case assertion is precisely the discriminating case for the §6.2 trap: a verbatim w27 carry (no `payload_dword_at` arm) would return 0 and fail this test. The absent→0 assertion pins the other branch. Both branches of the binary body are pinned.
- Counts: impl record states baseline 278/0 → post 279/0 (PC logs A:\tmp\s2t-w54-baseline.log / s2t-w54-post.log); +1 matches the single added test. (Log contents are the impl lane's PC record; the +1 arithmetic and the test's presence in the committed blob are independently verified here.)

## Naming grep
The 16 added lines grepped: no `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, and no canon addresses (0x0040…/0x0041…/412360 forms) in code, comments, or test. CLEAN. (The doc comment's "byte offset 0xc" is the module's standing convention, matching every sibling wrapper.)

## Gate-marker summary for the batch lane
- PASS (1): L590 0x00412360 — re-point from w27 basis f63768e to commit 2dd77e6a070cf041de74f89da0e50ab5210eedd3 (port/s2-w54, base int6 2b5a302) is permitted.
- Route: A (re-expression on `get_extra_occlusion_plane`), per analysis §6.2 pin; class-B arm not present and not needed.
- Disclosures: lookup-seam (a) NON-BLOCKING as re-judged in §3; no new disclosures.

## Stage log
- [x] Stage 0: early status written; analysis (§6.2 pin), impl status, and original RA-B5 (L590 PASS on w27 basis) read; exe MD5 verified.
- [x] Stage 1: binary re-verification — 0x412360 complete body; canon setter 0x412380 (alloc 0x10, both paths at [entry+0xC]); canon ctor 0x41f640 (type byte 0x71, [esi+0xC]=0 sole payload); lookup 0x40a4c0 gate shape.
- [x] Stage 2: int6 landed code read in whole-file context — variant @1559, unique type_id arm @2133, typed getter @4228, setter @5154, `get_by_type` @262 + dead-cache proof, `payload_dword_at` arm absence (trap live).
- [x] Stage 3: diff/blob-SHA cross-proof (f22c1d9e… → 08d5d9f1…, +16/−0, parent == 2b5a302); naming grep CLEAN; test-expectation audit (canon value path, trap-discriminating).
- Flags: none. No tool result was flagged. PC access read-only throughout (git show/rev-parse/diff via ssh-pc.sh, windowless; scp of two explicit A:\tmp project files with inline quoted options); no code or ledger edits; no key material touched.

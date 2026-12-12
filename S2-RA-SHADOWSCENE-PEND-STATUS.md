# S2-RA-SHADOWSCENE-PEND status — VM independent re-audit, SHADOWSCENE 2 UNPROVEN rows (READ-ONLY)

- Lane: S2-RA-SHADOWSCENE-PEND (VM only, read-only; no commits, no ledger edits)
- Scope state (STEP2-STATUS.md): SHADOWSCENE 52 of 54 flipped (w25 lineage);
  pending exactly the 2 rows below. Prior records read: S2-V-SHADOWSCENE,
  S2-RA-SHADOWSCENE-R, S2-RA-SHADOWSCENE-FULL (PASS 11 / MISMATCH 8 since
  fixed+flipped by BATCH-25 / UNPROVEN 2 = this scope).
- HEAD lineage: w25 @ 88fa58e (audit base) → 51dd050 (BATCH-25 fix batch,
  fo3_render check exit 0, test 42 passed / 0 failed / 1 ignored, on record).
  S2-RA-SHADOWSCENE-FIX §181-184 confirms at 51dd050: no hunk touching
  DEFAULT_LIGHT_COLOR or the ctor's default-light elements — the port state
  audited below is the current port state for both rows.

## Exact rows (stated BEFORE auditing)

| VA | Ledger | Ledger line | Canon file | Canon symbol (ledger field 2) |
|---|---|---|---|---|
| 00ae1460 | audit/chunks/ledger-G008.tsv | 44 | src/bsshader/shadowscenenode.cpp | ?FUN_00b5aac0@FUN_00b5aac0_shell@@QAEXPAUNiDirectionalLight@@@Z (sun assignment, twin/decomp name FUN_00ae1460) |
| 00ae50f0 | audit/chunks/ledger-G008.tsv | 81 | src/bsshader/shadowscenenode.cpp | ??0FUN_00b5e0f0@@QAE@XZ (ctor, twin/decomp name FUN_00ae50f0) |

- Basis note (Improvement #8): the ledger traces name the colour global in
  the twin/decomp address space as DAT_011f4998; f3_decomp units.json maps
  that name to binary VA **0x0108f450** (type NiColor, 3 floats,
  0x108f450/454/458; the next dword 0x108f45c is a separate scalar). Judged
  on the binary address.
- Shared unproven element (per S2-RA-SHADOWSCENE-FULL): the default light
  colour read from 0x108f450 by the ctor (@0xae5384 + @0xae53ae, ambient
  and diffuse) and by the sun fallback (@0xae14ff + @0xae152f). Port:
  `pub const DEFAULT_LIGHT_COLOR: [f32; 3] = [1.0, 1.0, 1.0]`
  (shadow_scene.rs:20 at 88fa58e), used at ctor (lines 1765-1766) and sun
  fallback (lines 1850-1851). Every other element of both rows was
  element-exact in S2-V (ctor/sun listed PASS there with this one item
  disclosed modelled) and re-confirmed in S2-RA-SHADOWSCENE-FULL.

## Verdict: MISMATCH × 2 — the isolation gap is CLOSED, against the port

The runtime value of the global is **(0.0, 0.0, 0.0)** — proven, not
assumed. The port's [1,1,1] is therefore a proven wrong element in both
rows. Exact correction: `DEFAULT_LIGHT_COLOR = [0.0, 0.0, 0.0]`
(one constant; both rows' uses flow through it).

## Proof (all on playercam-work/Fallout3.exe, image base 0x400000)

1. **BSS by construction.** PE section table read directly from the file:
   .data VA 0xf46000, raw size 0x126800 → file-backed range ends at VA
   **0x106c800**; virtual size 0x23579c → section spans to 0x117b79c.
   0x108f450 ∈ (0x106c800, 0x117b79c): no file bytes; the loader
   zero-fills it. Initial value = (0,0,0) unless some code writes it.
2. **No stored pointer / no initializer table.** Raw little-endian dword
   scan of the ENTIRE file for 0x0108f450: 61 occurrences, **all in
   .text** (instruction immediates), zero in .rdata/.data/.reloc or any
   table — so no table-driven initializer or indirect writer holds its
   address. (This is the route the earlier audit could not exclude; it
   is now excluded by enumeration.)
3. **Exhaustive aligned xref sweep** (full objdump of .text, 3,539,097
   lines, scratch xrefs.txt): 141 references to 0x108f450/454/458/45c —
   72 `mov reg,[addr]` loads, 42 `flds [addr]`, 26 `push $addr`
   (24× 0x108f450 + 2× 0x108f45c), 1 `cmp` (0x108f45c). **Zero stores**
   of any form (no mov/fstp/xchg/arithmetic with the address as
   destination), **zero lea**.
4. **Every address-taken (push) callee is a reader of the argument:**
   - 0x914770 / 0x914730 (24 push sites' callees in the b5dxxx/b60xxx
     bodies and others): NiColor equality / inequality — load all 3
     floats from (%ecx) and from the argument pointer, fucompp ×3,
     return bool; no store anywhere in either body.
   - 0x47b1f0 (push site @0x8c72c2): loads [arg], [arg+4], [arg+8] and
     stores them into this+0xd4/0xd8/0xdc — the global is the SOURCE.
   - @0x6e6231: virtual call through vtable+0xb0 with this=light and
     arg=&global — the sibling +0xb4 call in the same body passes a
     stack-built colour the same way; these are the light's
     colour-setter slots taking the colour BY VALUE (const& source).
   - @0x6e6231's callee class writes the OBJECT's fields, never the
     argument storage; same for all push sites.
5. **Indexed-store near-miss excluded:** the only absolute-base indexed
   stores in the page, `fstps 0x108f4dc(%esi)` @0x84bd81 (and
   0x108fce0(%esi) @0x84bd61), run with esi a loop index 0,4,…,<0x800 —
   destinations are ≥ 0x108f4dc, strictly above the colour's end
   0x108f45c. No indexed or base-plus-offset store can reach 0x108f450.
6. Therefore no writer exists in the binary: on every reachable path,
   at both rows' read sites, the global still holds its BSS value
   **(0.0, 0.0, 0.0)**.

## Per-row element enumeration (binary vs port, whole-file context)

### 00ae50f0 (ctor) — MISMATCH (1 element)
All elements element-exact per S2-V + FULL and unchanged at 51dd050:
name "shadow scene node", base ctor, bound radius 1, flags 0x800|0x2000,
fog ranges 500000/500000, fog colours (0.5,0.5,0.5)×2, flag1DC/flag1FC
true, flag130/flag131 false, counts 0, two ambient entries + directional
entry, position = the zero-point global. The ONE differing element:
the wrapped default light's ambient AND diffuse — canon reads
0x108f450 = **(0,0,0)** (binary @0xae5384/@0xae53ae); port sets both to
DEFAULT_LIGHT_COLOR = **[1,1,1]** (shadow_scene.rs:1765-1766).

### 00ae1460 (sun assignment) — MISMATCH (1 element)
All other elements element-exact per S2-V + FULL: existing +0xe0 entry
dropped, given light wrapped in a fresh entry, entry replaced. The ONE
differing element is in the None branch: canon builds a fresh default
directional light with ambient = diffuse = 0x108f450 = **(0,0,0)**
(binary @0xae14ff/@0xae152f); port sets both to **[1,1,1]**
(shadow_scene.rs:1850-1851).

## Naming grep
No FUN_/DAT_/Cls_ identifiers introduced by this audit (read-only lane,
no code written). The port constant's own doc comment ("runtime value is
set by static initialisation outside this unit") states the assumption
this audit disproves: no static initialisation writes the global.

## Build/test evidence statement
No new build/test needed for a MISMATCH verdict. On-record at the
current HEAD: S2-BATCH-25 (PC, w25 @ 51dd050) fo3_render check exit 0,
test 42 passed / 0 failed / 1 ignored. A one-line fix
(DEFAULT_LIGHT_COLOR → [0.0, 0.0, 0.0], plus its doc comment) followed
by the standard RA/CK/batch chain at that HEAD flips both rows.

## Exact verdict list
- MISMATCH: 00ae50f0, 00ae1460 (shared single element; one-constant fix)
- PASS: none. PENDING-with-gap: none — no evidence gap remains.

- S2-RA-SHADOWSCENE-PEND done (VM, read-only; no flips by this lane).
  Scratch: ~/workspace/openfallout3/step2-scratch-ra-shadowscene-pend/
  (full-disasm.txt, xrefs.txt).

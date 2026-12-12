# S2-VV-62-STATUS — conventional audit lane VV-62 (手順⑦の②)

- Run: 2026-12-07 19:29–19:37 JST / VM + read-only PC access (ssh-pc.sh) for Row 2 only.
- Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop occurred. No ledger flip. No port code modified anywhere (VM or PC). PC tree A:\Project\openfo3-claude-pilot treated read-only (coordinator's doubtful-trees list) — read + `git log`/`git status` queries only.
- Task: judge the 2 rows FAST-01 rerouted as class (c). FAST-01 trace notes read first (S2-FAST-01-STATUS.md, reroutes: row 23 = 00ec8d33 (c), row 18 = 00684fb0 (c)).
- Scratch: ~/workspace/openfallout3/vv-62/ (none needed beyond this file; all evidence inline below).
- バグ修正済み proposals: **none** — neither row's divergence (where any) is a canon bug of the 3 defined kinds.

---

## ROW 1 — 00ec8d33 (tesscriptcompiler.cpp) — VERDICT: **MATCH**

### Canon side (f3_decomp, read directly)
- Declaration only: `src/fallout_shared/tesscriptcompiler.cpp:158` — `void __cdecl FUN_00ec8d33(int a, int b, int c);`
- **No body exists anywhere in canon.** Full-canon grep for `FUN_00ec8d33` returns exactly 4 hits: the declaration at tesscriptcompiler.cpp:158, a second identical declaration at `src/havok/common/base/container/string/hkstring.cpp:14`, and two call sites (below). No definition.
- Call site 1 (the site FAST-01 rerouted on): tesscriptcompiler.cpp:160–164 —
  `void __cdecl FUN_005afe10(int aiArg1, int aiArg2, int aiArg3) { FUN_00ec8d33(aiArg1, aiArg2, aiArg3); }`
  Argument computation: **identity pass-through, in order, no transformation**. Return: callee is `void`; caller is `void` — **no return value exists and none is used**. Caller body contains nothing else.
- Call site 2 (**found by this lane; NOT in FAST-01's notes**): hkstring.cpp:17–20 —
  `void __cdecl CallWithZeroMiddleArg(int aiFirst, int aiThird) { FUN_00ec8d33(aiFirst, 0, aiThird); }` (@fnv 0x00cb10f0)
  Argument computation there: first/third pass through, **middle argument is the constant 0**. See the scope note below.

### Draft side (VM, step2-scratch-nextwave-b007/work, read directly)
- `crates/fo3_gamebryo_core/src/nextwave_b007_d.rs:307` —
  `pub fn forward_three_args(a: i32, b: i32, c: i32, events: &mut Vec<(i32, i32, i32)>) { events.push((a, b, c)); }`
  (the `events` parameter is the draft's seam for the outbound call — the standard seam convention in these drafts, not an extra canon argument.)
- Its test (`nextwave_b007_tests.rs:215`, in FAST-01's already-run b007 batch: 28 passed / 0 failed): `forward_three_args(1, 2, 3, &mut events); assert_eq!(events, vec![(1, 2, 3)]);` — exactly one call event, arguments unchanged and in order.

### Element-by-element judgment
| Element (canon's entire defined content for this row) | Canon | Draft | Verdict |
|---|---|---|---|
| Signature: arity / types / order | 3 × `int`, in order (a, b, c) | 3 × `i32`, in order (a, b, c) (+ seam) | MATCH |
| Calling convention / return | `__cdecl`, `void` | Rust fn returning `()` (void) | MATCH |
| Function body / computation | **Does not exist in canon — nothing is defined** | No body modelled (seam event only) | MATCH — there is no canon computation to diverge from |
| Call-site argument computation (site 1, FUN_005afe10) | (aiArg1, aiArg2, aiArg3) passed through unchanged, in order | single event push of (a, b, c) unchanged, in order | MATCH |
| Return-value use at call site 1 | none possible (void callee, void caller) | none (returns `()`, result unused) | MATCH |
| Side effects | none defined in canon | none beyond the seam event recording the call itself | MATCH |

### Reasoning / disposition
A declaration-only canon row's entire defined content is its **call contract**: the signature, the argument computation at its call site, and the (non-)use of its return. The port's call modelling reproduces all of it for the rerouted site. There is no hidden body to be "missing": classifying this row as 関数がない未実装 / mismatch would assert a canon computation that canon does not contain. **Verdict: MATCH** — no reclassification needed; the row is judgeable and passes as a declaration-only row judged on its call contract.

### Scope note for the coordinator (does not change the verdict, needs a routing decision)
Canon contains a **second** call site of the same declared function (hkstring.cpp:14 declaration; CallWithZeroMiddleArg @0x00cb10f0, hkstring.cpp:17–20) whose middle argument is the constant `0`. The b007 draft does not model that wrapper, and no draft for it was found in the b007 tree. My judgment: that site's argument computation is the defined content of **the caller's own row (0x00cb10f0)**, not of row 00ec8d33 — the declaration itself is identical at both sites and is fully reproduced. If the coordinator instead rules that *all* canon call sites of a declaration-only function belong to the callee's row, then this row's coverage is incomplete on that one element (second site unmodelled) and the verdict would need to drop to HOLD pending a draft for CallWithZeroMiddleArg. I propose the caller-row reading; coordinator decides.

---

## ROW 2 — 00684fb0 (f3blk_00680000_o2_2.cpp) — VERDICT: **MISMATCH** (element: entries[6] member construction omitted) — with a stated fallback of HOLD if the coordinator rejects the cross-file canon identity in §2.3

### 2.1 Canon side (f3_decomp `src/f3staging/f3blk_00680000_o2_2.cpp`, read directly, whole file is 46 lines)
- Entry type (l.25–30): `struct FUN_0059acd0 { int unk00; int unk04; FUN_0059acd0(); ~FUN_0059acd0(); };` — ctor/dtor **declaration-only in this file**.
- Class (l.31–37): `class QSlotTable684 { public: int unk00; FUN_0059acd0 entries[6]; int ids[6]; QSlotTable684(); };`
- Ctor body (l.38–44): `unk00 = 0; for (int i = 0; i < 6; i++) ids[i] = -1;`
- Ledger trace (G017, via FAST-01 rows47.txt) agrees verbatim.
- C++ semantics (part of the computation trace): before the ctor body runs, members are constructed in declaration order — `entries[0..5]` are each default-constructed by `FUN_0059acd0()` in index order. That invocation is defined by the canon class declaration itself, independent of the callee's body.

### 2.2 Draft side (PC only, read via ssh-pc.sh, read-only)
- Location confirmed: `A:\Project\openfo3-claude-pilot\crates\fo3_gamebryo_core\src\b006_stand_ins.rs`; tree HEAD = `ef76dca` ("B006 draft part 3 … slot table (5 rows: … G017 l.55 partial)") — matches FAST-01's recorded commit; `git status` clean for that file.
- Draft body (verbatim):
  - Doc comment: 「慣例テーブル 684 の部分実装。`ids` と `unk00` のみ。`entries` の既定構築は本体が無いため未実装。」 — i.e. the pilot itself declares this a **partial** implementation: only `ids` and `unk00`; `entries` default construction unimplemented "because there is no body".
  - `pub struct SlotTablePartial684 { pub unk00: i32, pub ids: [i32; 6] }` — **no `entries` member exists at all**.
  - `impl Default { unk00: 0, ids: [-1; 6] }`
  - Pilot's own test in the same file: `slot_table_684_ids_default_to_minus_one` asserts `unk00 == 0` and `ids == [-1; 6]` only.

### 2.3 Cross-file canon find (this lane; qualifies FAST-01's "unprovable" premise)
The entry ctor is declaration-only **in its own file**, but canon elsewhere defines the ctor at the VA encoded in its name:
- `src/f3staging/f3blk_00580000_o2.cpp:11770–11781`: `// @f3 0x0059acd0 (community match, verified in this file)` — `struct S_0059acd0 { int field0; int field4; S_0059acd0(); }; S_0059acd0::S_0059acd0() { field0 = 0; field4 = 0; }`
- Layout identity: that struct is exactly two `int`s, matching the 684 file's entry struct `{ int unk00; int unk04; }`.
- Ledger corroboration: FUNCTION-INVENTORY.tsv row VA 0059acd0 = `??0S_0059acd0@f3m_0059acd0@@QAE@XZ` in f3blk_00580000_o2.cpp — the ledger itself ties VA 0059acd0 to that ctor.
- So the member-construction effect is canon-provable by cross-reference: **each entries[i] is constructed to {0, 0}** (both int fields zeroed, in index order 0..5, before the ctor body).

### 2.4 Element-by-element judgment
| # | Element | Canon | Draft (ef76dca) | Verdict |
|---|---|---|---|---|
| 1 | `unk00 = 0` (ctor body, first statement) | 0 | `Default` sets `unk00: 0` | **MATCH (proven)** |
| 2 | `ids[i] = -1` for i = 0..5, loop in index order | -1 × 6 | `ids: [-1; 6]` — every element -1; array-literal fill vs sequential loop has no differing observable trace (each element written once, no reads interleaved) | **MATCH (proven)** |
| 3 | `entries[6]` member construction: 6 default constructions in index order, each yielding fields {0, 0} (§2.3) | defined (class decl + cross-file ctor body) | **absent** — the struct has no `entries` member; nothing is constructed | **MISMATCH (proven, subject to §2.5)** |
| 4 | Entry dtor `~FUN_0059acd0()` | declaration-only in the 684 file; not part of this ctor row's trace | not modelled | Not judged — outside this row (ctor) |

### 2.5 Verdict and fallback
- **Row verdict: MISMATCH** — named element: the `entries[6]` member construction is omitted entirely from the draft (the draft is self-declared partial on exactly this element). Elements 1–2 are proven MATCH; the row cannot be MATCH while element 3 is absent.
- **Fallback / coordinator decision point:** FAST-01 (and the pilot) treated element 3 as unprovable because the ctor is declaration-only in f3blk_00680000_o2_2.cpp itself. §2.3's cross-file evidence (VA-encoded name + identical 2-int layout + ledger VA tie) is, in my judgment, sufficient to make it provable. If the coordinator does **not** accept cross-file VA identity as proof for staging-file types, then element 3 reverts to **unprovable** and the correct row verdict is **HOLD** — with elements 1–2 recorded as proven MATCH and element 3 as the sole unprovable element (ground: declaration-only canon content in the row's own file). Under no reading is this row a full MATCH today, because even on the HOLD reading the entries element is unresolved, and on the MISMATCH reading it is affirmatively absent.
- Suggested fix direction (for a drafting lane, not done here): add `entries: [Entry684; 6]` (two i32 fields) defaulting to {0, 0} per §2.3, if the coordinator accepts §2.3; the type name in port code must not carry decompiler identifiers (RULES.md naming rule) — `SlotTablePartial684` would presumably drop the "Partial" once complete.

---

## Summary for coordinator
| Row | Verdict | One-line basis |
|---|---|---|
| 00ec8d33 | **MATCH** | Declaration-only canon; its entire defined content is the call contract (signature 3×int→void, identity pass-through at FUN_005afe10, no return use) and the draft's `forward_three_args` seam reproduces it exactly. Plus a routing note: a second canon call site exists (hkstring CallWithZeroMiddleArg, middle arg = 0) — proposed as the caller row 0x00cb10f0's content, not this row's. |
| 00684fb0 | **MISMATCH** (fallback HOLD) | PC draft @ef76dca proven MATCH on unk00=0 and ids=-1×6, but omits `entries[6]` member construction entirely (self-declared partial). This lane found the entry ctor's body cross-file in canon (@f3 0x0059acd0: both fields zeroed), making the element provable → MISMATCH; if coordinator rejects cross-file identity, verdict is HOLD on that sole element. |

- Ledger: not flipped. Port code: untouched (VM and PC). No バグ修正済み candidates.
- VV-62 DONE.

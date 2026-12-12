# README English Sync — Status

**Deliverable**: `~/workspace/openfallout3/README.en-synced.md` — a faithful English rendering of the corrected Japanese `README-fixed.md`, with identical structure and content. VM only; nothing pushed.

## Sections translated (all of them, in order)

1. Header (tagline, language switcher, badges — test badge kept at 3028)
2. Overview (both paragraphs, including the corrected status text: full load order + world rendering/walking work; script VM, combat/VATS, AI, save/load are parts in progress)
3. Key Features & Architecture (§1–§4, all bullets — including the **Complete Load Order Support** bullet and the **Shadow Mapping & Weather / Image-Space Effects** bullet that the old English draft lacked)
4. Major Updates & Changelog — all 14 rows, including the four December rows (2026-12-05, 2026-12-04 ×2, 2026-12-03) missing from the old English draft, with the audit's softened wording preserved (parts-level implementation, differential verification, in-progress wiring)
5. Workspace Architecture (tree comments translated)
6. Prerequisites & Building (test count 3,028 kept)
7. Viewer Usage (§1–§4, all commands unchanged)
8. Controls (all 16 key rows, including the corrected E/T rows)
9. Roadmap — all 15 rows, including **Phase 11, 12, and 13** (missing from the old English draft) with their In Progress statuses
10. Known Issues / In Progress — the entire section (7 items) is new in English; the old English draft had no such section
11. Disclaimer (all 3 bullets)

## Structural diff check (performed, not eyeballed)

- **Headings**: `grep '^#'` on both files produces the same sequence at the same line numbers (1, 26, 34, 36, 48, 60, 70, 87, 108, 129, 131, 136, 143, 150, 154, 168, 182, 188, 195, 218, 240, 255). Japanese bilingual headings map 1:1 to the English headings, which follow the existing English README's heading forms (e.g. `## Prerequisites & Building`, `## Viewer Usage`).
- **Changelog rows**: 14 in both files. **Roadmap rows**: 15 in both files. **Controls table lines**: 18 in both files.
- **Commands**: all `cargo ...` lines are byte-identical between the two files (diff clean).
- **Images**: all `src="..."` references identical (diff clean).
- **Links**: identical except the language switcher, which correctly points each file at the other (`README.en.md` ↔ `README.md`).
- **Forbidden terms**: scan for `decompil*` / `reverse engineer*` in the synced file — none found. No audit pass/remaining counts anywhere; the only count is the test count 3,028, as in the Japanese version.

## Wording choices forced by translation

- **Changelog titles with English glosses**: where the Japanese title's parenthetical English gloss is identical to the translated title (2026-12-04 "Save Data & Media"), the duplicate gloss was dropped; where it differs (2026-12-05, 2026-12-04 weather row, 2026-12-03), the gloss is kept, matching the September rows' pattern in the existing English README.
- **`fo3_script` tree comment**: the Japanese source reads 「変数量子化」 (literally "variable quantization", apparently a quirk in the source); rendered as "variables", following the existing English draft.
- **Skinning bullet (§4)**: the old English draft added "(see Phase 6-D) / evaluated on the GPU"; the corrected Japanese does not say this, so the synced text follows the Japanese and drops it.
- **Phase 6-C changelog title**: the Japanese gloss is "(In-Cell NPC Assembly)"; the title is rendered "In-Cell Actor Placement & Automatic Assembly" to match the Japanese title text (the old draft's title said "Auto-Assembly & Animation", which does not correspond to the corrected Japanese).
- **Status labels**: 「進行中（部分実装）」 is uniformly rendered "In Progress (Partial)" and 「進行中」 as "In Progress", 「完了」 as "Complete".
- **「実機」** in the Phase 9 font bullet is rendered as "the game's `.fnt` font format", following the existing English draft.

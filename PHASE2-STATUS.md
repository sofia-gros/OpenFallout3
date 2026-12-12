# Phase 2 (SCDA VM) — status: COMPLETE

Updated: 2026-12-04 ~04:40 JST (finisher lane). Owner asleep; work pre-authorized, proceeded without stopping.

## Result (before / after)

| Metric | Before (Phase 0 harness) | After (p2 harness, `scda` mode) |
|---|---|---|
| Blobs fully decoded | 0 / 9,992 | **9,992 / 9,992, 0 errors** |
| Byte coverage | 0 / 1,145,131 (0.00%) | **1,145,131 / 1,145,131 (100%)** |
| Structural opcode frequencies vs census | n/a (old VM had no decode) | **exact match, 0 mismatches** |
| Statement call frequencies (175 fns, 24,779 calls) | old VM fired ≥1 of its 5 ops on 0 blobs | **exact match, 0 mismatches** |
| Sandbox execution of every block/top-level | silent break at first unknown value, Ok returned | **38,703 statements executed; 9,216 modelled + 6,491 seam calls dispatched; UNKNOWN outcomes 0; silent stops 0** |
| Function indices with a table entry | 5 hardcoded (all wrong for FO3) | **281 / 281 used by real data** (175 statement + 106 expression-only) |
| cargo test | 99 passed (repo-wide) | **107 passed / 0 failed** (fo3_script 21 → 29, +8 SCDA tests) |

Harness: `A:\Project\openfo3-re\tools\diff-harness-p2` (mode `scda`), full output `A:\tmp\scda-diff.txt` — verdict **SCDA DIFFERENTIAL: PASS**.
Commits (local only, NO push) on `port/p2-scda-vm` in `A:\Project\openfo3-p2`:
- `d16b226` scda: real SCDA bytecode interpreter (decoder, executor, function table)
- `2818057` vm: execute_bytecode runs the SCDA interpreter; add execute_scpt_block
Base: f2ad34e (port/staged-changeset). Tree clean.

## What was built
- `crates/fo3_script/src/scda.rs` (~2,100 lines): full decoder with all validations (framing, Begin body-size checksum, Begin/End balance, branch skip-count consistency, exact param consumption) + executor using the original's flat program-counter + branch-chain model + postfix expression evaluator + index dispatch. Malformed blobs return explicit `ScdaError`s; a truncated blob can never return Ok.
- `crates/fo3_script/src/scda_table.rs` (generated): all 281 function indices with census-voted names and signature param specs (generic operand / bare u16 / axis byte / string), ShowMessage/ShowWarning special forms.
- `vm.rs`: `execute_bytecode` replaced (was the verified-non-functional 5-opcode scan); new `execute_scpt_block` entry point (decoded-program cache + persistent per-(script, attached-ref) variable instances); new ScriptVm stores for the SCDA path (index-keyed actor values, FormID-keyed globals, cross-script variable store). SetStage result scripts now defer through `pending_stage_scripts` (the original's next-frame semantics) instead of executing inline.
- `lib.rs`: SCTX text interpretation (parser/ast_vm/functions) documented as quarantined debug aid — no longer the runtime path for compiled scripts.

## Grammar (all data-verified; census-scda.md + finisher probes)
- Instruction = [op u16][len u16][data len]. Function call op = 0x1000+fn index; call data = [u16 param_count][params] (some 0-param calls emit empty data, others 00 00 — both accepted).
- 0x1C RefPrefix: [0x1C][ref_idx u16][one nested instruction with own framing] (nested target: call or Set — 7 nested Sets in corpus).
- 0x1D ScriptHeader marker (SCPT only, len 0). Begin 0x10: [blocktype u16][body_size u32][param expr]; body_size == actual Begin..End span, verified on every block. End 0x11. Declaration ops 0x12/0x13/0x14 never occur in SCDA (declarations live in SLSD/SCVR).
- Set 0x15: [target operand][u16 expr_len][postfix expr]. If 0x16 / ElseIf 0x18: [u16 skip][u16 expr_len][expr]; Else 0x17: [u16 skip]; skip = instruction count of that branch's segment (proven 17,123/17,123). EndIf 0x19, Return 0x1E (len 0).
- Operands: 'r' 0x72 +u16 = reference (1-based into combined SCRO/SCRV list); 'n' 0x6E +i32; 'z' 0x7A +f64; 'G' 0x47 +u16 = global; 'Z' 0x5A +u16 = form-value (FormID of a ref-list entry); 's' 0x73 / 'f' 0x66 / 'l' 0x6C +u16 = local vars (int / float-or-ref / long). A 'r' operand may be followed by a var operand = ref.var chain. In argument lists the chain is ambiguous (kill mySelf dismember = 'r' arg + separate 's' arg) — resolved by backtracking under exact-byte + exact-param-count constraints (validated corpus-wide).
- Expressions are POSTFIX (RPN): ASCII number literals, operands, operators as ASCII (+ - * / % == != < > <= >= && ||, '!' = NOT, '~' 0x7E = unary negation; source "-1" compiles to "1 ~"; 780 uses). 0x20 = separator. No parentheses. A bare 'r' operand immediately before an 'X' call is that call's subject (verified 400/400 against SCTX dotted form).
- 'X' 0x58 embedded call: [fn u16 = 0x1000+idx][u16 args_len][args]; args_len=0 => no count field; >0 => [u16 count][params].
- Param specs are signature-typed per function; calls may omit optional trailing params (spec-prefix framing, e.g. IsAnimPlaying with no group) or carry an extra operand (spec + generic tail, e.g. PlayBink's 5th param) — the decoder tries exact / extended / prefix / generic framings, each required to consume the region byte-exactly.
- ShowMessage (0x59) special form: [u16=1][message operand][u16 sub_count][subs][f32 display_time] (trailer exactly 4 B in all 839 calls). ShowWarning (0x1B9): [u16=1][str][u16 sub_count][subs], no trailer.
- Quirks: SCHR compiled_size disagrees with SCDA length in 1,965 blobs (SCDA length authoritative). ~30 scripts have If/EndIf imbalance in source (e.g. a Begin body that is a bare ElseIf chain) — the original executes the FLAT stream with per-level chain flags and skip counts, so the Rust executor mirrors that model exactly (no nested-AST structuring).
- Phase 0 artifact note: the census JSON's `statement_opcodes` call-opcode keys (≥4096) are an undercount artifact of the Phase 0 walker; its `call_functions` table is exact (verified against an independent recount, 0 diffs) and is what the p2 harness compares.

## Modelled vs seam (dispatch outcomes, sandbox run)
Modelled against existing ScriptVm state: SetStage/GetStage/GetStageDone, CompleteQuest, SetObjectiveCompleted/Displayed, CompleteAllObjectives, ResetQuest, SetQuestDelay, AddTopic, AddItem/RemoveItem/GetItemCount (player inventory), Enable/Disable/Lock/Unlock, GetAV/SetAV/ModAV/DamageAV/RestoreAV (new index-keyed store), PlaySound, Say, ShowMessage, EVP, AddScriptPackage, MoveTo, PlayBink, iMod/riMod, PlayGroup, Enable/DisablePlayerControls, GetSecondsPassed, GetIsSex/GetPCIsSex (player), IsActionRef/GetActionRef/GetSelf.
Everything else dispatches to an explicit, recorded seam (`ExecReport.seam_calls` with function, name, subject, reason) — top sandbox seams: Activate 315, GetDead 293, StartCombat 291, GetLinkedRef 274, AddNote 200, Kill 191, GetItemCount on non-player refs 176, ShowBarterMenu 173, SayTo 168, IsAnimPlaying 151. Seam groups: combat/AI state, world/actor state, world transform/animation, spell state, queries against game state not held by ScriptVm, per-reference inventories. No seam is silent; unknown indices (none in real data) are reported separately in `unknown_functions`.

## Follow-up seams (recorded, not faked)
- `event.rs`'s dispatcher still runs SCTX `execute_block` for SCPT events; rewiring it to `execute_scpt_block` is the integration step that makes the engine actually run bytecode in game (the VM + entry point are delivered and verified here).
- Per-reference inventories, linked-ref/dead/open-state, notes, barter and other world state live in the app/world layer, not ScriptVm — their handlers stay seams until that state is reachable from the script layer.
- Two expression-only indices (372, 449) remain unnamed in the table (dispatched as seams; naming them needs a Ghidra-side check).
- GetScriptVariable minor note from the changeset judgment (conditions.rs, quest var == 0.0 fall-through) is Phase 3 scope.

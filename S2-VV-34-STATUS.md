# S2-VV-34 STATUS — src/bsshader/bsdistanttreeshader.cpp (ledger G007, 3 target rows)

Started: 2026-12-07 18:14 JST. Role: verification lane (audit + fix in own clone; never flip ledger).
Global at dispatch: 合格 7,567 / 残り 22,340, 完了ファイル 56/1,267, GitHub main b727ba7 (not re-verified locally).

## Target rows (only the 3 未実装 rows in G007 for this file; all other G007 rows for this file are 現代化層, out of scope)
- 00b382c0 — pass/program selection (switch 0x236/0x237)
- 00b38710 — ZTree::UpdateLighting
- 00b38ba0 — CopyParticlesFromSource

## Draft located
- Working set: step2-scratch-nextwave-b010/work, module crates/fo3_gamebryo_core/src/b010_shader_a.rs
  (distant_tree_select_program, distant_tree_lighting, copy_particles_from_source) + tests in b010_shader_b.rs.
  Census "drafted" mark is TRUE for this file (draft exists).

## Canon read (f3_decomp/src/bsshader/bsdistanttreeshader.cpp + decls + types headers)
- FUN_00bb62b0 (lines 24-37): switch(a){0x236: DAT_0126f74c=m_6c; return dispatch(this+0x28)->Replace(m_80);
  0x237: DAT_0126f74c=m_70; return Replace(m_80);} default: falls off end (undefined return — UB, out of scope per owner rule, recorded only).
- UpdateLighting (lines 1150-1199): fog via FUN_00b55520(DAT_011f91c4); if fog: start=unk2C, end=unk30, color=unk20, power=unk60;
  end==0&&start==0 → unk84=(500000,0,power,0), unk94=DAT_011a9bd0; else unk84=(end,end-start,power,0), unk94=(fogColor,1).
  If fog absent: unk84/unk94 UNTOUCHED. Then if DAT_011f91b8==15: unkAC=sky->unk154, unkCC=DAT_011a9bd0, unkBC=DAT_011a9bd0, RETURN.
  Else light=renderer chain ->unkF8; if light: dir=unkF0 normalised via FUN_004a0c10; unkAC=(light->unkC8,1); unkCC=(light->unkD4,1); unkBC=(-dir,1).
  If light absent: unkAC/BC/CC UNTOUCHED.
- Normalise canon (staging blk_00b80000_o2.cpp B9Point3::FUN_004a0c10): n=sqrt(x²+y²+z²); if n > DAT_01017cf8 { inv=1/n; x*=inv; y*=inv; z*=inv } else { x=y=z=0 }.
  DAT_01017cf8 VALUE NOT PROVEN anywhere in decomp text (extern data constant) — see holds.
- CopyParticlesFromSource (lines 350-371): data=source->m_pUserData; active=data->m_uiActive;
  memmove(dest, data->m_pkParticles, active * sizeof(BB6B90Particle)); sizeof = 0x20 (4 floats Y/X/Scalar/Z + 4 int fields unk10..unk1C).
  i=active; max=GetMaxParticles() [cached global DAT_012007b8: if 0, set to renderer_level>=2 ? 114 : 40]; if i<max: while max>i { Y=0; X=0; Scalar=-100000; Z=0; ++i }.

## Audit findings (draft vs canon)
1. Row 00b382c0 — MISMATCH: draft returns slot_a/slot_b (the m_6c/m_70 values) and has no m_80 / bound-slot input at all.
   Canon returns Replace(m_80): the bound program slot at this+0x28 is replaced with m_80 and that pointer is returned.
   Draft test in b010_shader_b.rs even asserts the wrong return (Some(11)/Some(22)). → FIX (b).
2. Row 00b38710 — MISMATCHES: (i) draft fabricates fog_params=[0;4], fog_color/ambients=default when fog/light absent; canon leaves fields untouched.
   (ii) draft normalises by unconditional per-component division; canon: length guard vs DAT_01017cf8, multiply by reciprocal, else zero vector.
   → FIX structure (inout state + canon normalise shape, threshold as named seam input); row stays HOLD (c) for the unproven threshold value (and DAT_011a9bd0 default colour value, seam-supplied).
3. Row 00b38ba0 — MISMATCHES: (i) draft Particle = [f32;4] (16 bytes) but canon record is 0x20 bytes — memmove copies the 4 trailing int fields too; draft drops them.
   (ii) draft recomputes max from renderer level on every call; canon GetMaxParticles caches in DAT_012007b8 (first call wins, shared cache).
   Fill order/values (Y,X,Scalar=-100000,Z) and loop shape otherwise match. → FIX (b): full 0x20 record + cached-max inout seam.

## Ledger defects
- Ledger/search note for 00b38ba0 says "0x20-byte particle records" in one place and the trace itself is fine; no ledger defect on the 3 target rows themselves.
  (An earlier search-summary line said copies of "0x20-byte" — consistent with canon sizeof 0x20. No defect.)
- Row 00b38710 ledger trace is accurate vs canon body, including the normalise call marked [normalise] without its guard — trace omission, not an error: the guard lives in the callee. Recorded here; canon wins.

## Progress
- [x] Ledger rows, draft, canon bodies read element-by-element.
- [x] Clone created at ~/workspace/openfallout3/vv-34/clone (git clone --local from step2-scratch-nextwave-b010/work @46c071a, origin re-pointed to github.com/sofia-gros/OpenFallout3, git identity set).
- [ ] STOPPED 2026-12-07 ~18:2x JST: the exec result returning the clone output was flagged by an execution-risk check on this project's own git output. Per owner pre-authorization protocol this lane records and ends here; fixes/tests/commit NOT done. Coordinator: re-dispatch a finisher lane with the audit findings above (all three row verdicts and the exact fixes are fully specified in "Audit findings" — the finisher only needs to apply them in the clone, update the b010_shader_b.rs tests, run the scoped fo3_gamebryo_core tests under flock, delete the target dir, and commit locally).

## Classification summary (for the finisher / re-audit lane)
- 00b382c0: (b) fix — return bound program value (Replace semantics), not slot_a/slot_b.
- 00b38710: (b) structural fixes applied by finisher + (c) HOLD — normalise threshold DAT_01017cf8 value unproven; default colour DAT_011a9bd0 value unproven (seam-supplied only). Never assume either value.
- 00b38ba0: (b) fix — full 0x20-byte particle record copy + cached GetMaxParticles semantics.

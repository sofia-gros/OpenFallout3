import sys

ANN = {
 ("ledger-G060.tsv","004af650"): "[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] VA-MISMAP: exe body at 004af650 (MD5 cca1519163124089e768cfe336c416a5) is a TESForm-family virtual (slots in TESLevCharacter/TESLevCreature/TESLevItem vtables only): call 0x454390, then list-load helper 0x457880 at this+0x30. This row's canon_trace instead describes NiBlendQuaternionInterpolator::LoadBinary, whose true body is at 008cf0d0 (RTTI vtable 00e30d7c slot +0x4c). MIS-KEYED DUPLICATE of the 008cf0d0 work item; not TES work under this row. Verdict unchanged by ARB.",
 ("ledger-G060.tsv","004af670"): "[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] VA-MISMAP: exe body at 004af670 is a TESForm-family virtual (TESLevCharacter/Creature/Item vtables only): call 0x78c030 (empty ret-4 stub), then flag-test 0x457a00 at this+0x30. This row's canon_trace instead describes NiBlendQuaternionInterpolator::SaveBinary, whose true body is at 008cf0f0 (RTTI vtable 00e30d7c slot +0x58). MIS-KEYED DUPLICATE of the 008cf0f0 work item; not TES work under this row. Verdict unchanged by ARB.",
 ("ledger-G060.tsv","004afa50"): "[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] VA-MISMAP: exe body at 004afa50 is a TESForm-family virtual (TESLevCharacter/Creature/Item vtables only): call 0x454370, then linked-list writer 0x4571a0 at this+0x30. This row's canon_trace instead describes NiBlendPoint3Interpolator::SaveBinary, whose true body is at 008cf700 (RTTI vtable 00e30e6c slot +0x58). MIS-KEYED DUPLICATE of the 008cf700 work item; not TES work under this row. Verdict unchanged by ARB.",
 ("ledger-G060.tsv","008cf0d0"): "[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] MISATTRIBUTION: exe body at 008cf0d0 is NiBlendQuaternionInterpolator::LoadBinary (RTTI vtable 00e30d7c slot +0x4c): call 0x8b19a0 (NiBlendInterpolator::LoadBinary) FIRST, then 16-byte load helper 0x83faa0 (4 reads x 4 B) at this+0x30. The stored canon_trace (NiBlendColorInterpolator SaveBinary) does NOT describe this body and is superseded by this annotation. NiBlendColorInterpolator::LoadBinary is at 008d0080 (own row, this ledger line 391); its SaveBinary is at 008cfc60 (row in ledger-G041). RA-LOADSAVE-T1-1 verified the port implementation of THIS body element-for-element (audited under the mis-keyed 004af650 row); with this attribution correction the row is flip-eligible on that proof. Verdict unchanged by ARB.",
 ("ledger-G073.tsv","008cf0f0"): "[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] MISATTRIBUTION: exe body at 008cf0f0 is NiBlendQuaternionInterpolator::SaveBinary (RTTI vtable 00e30d7c slot +0x58): call 0x8b1ee0 (NiBlendInterpolator::SaveBinary) FIRST, then quaternion Save helper 0x8377c0 (4 writes x 4 B) at this+0x30. The stored canon_trace (NiPSysVortexFieldModifier LoadBinary) does not describe this body. Verdict unchanged by ARB.",
 ("ledger-G072.tsv","008cf700"): "[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] MISATTRIBUTION: exe body at 008cf700 is NiBlendPoint3Interpolator::SaveBinary (RTTI vtable 00e30e6c slot +0x58): call 0x8b1ee0 (NiBlendInterpolator::SaveBinary) FIRST, then NiPoint3 Save helper 0x83fa20 (3 writes x 4 B) at this+0x30. The stored canon_trace (NiPSysGravityFieldModifier SaveBinary) matches only in direction and offset. Verdict unchanged by ARB.",
 ("ledger-G060.tsv","008d0080"): "[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] VERIFIED: 008d0080 is NiBlendColorInterpolator::LoadBinary (RTTI vtable 00e30f5c slot +0x4c); stored trace matches the exe body element-for-element. The default-color constant named &DAT_011a9430 in the trace is at 0x00f79348 in the exe. Verdict unchanged by ARB.",
}

base = "/home/hatch/workspace/openfallout3/audit/chunks/"
files = {}
for (fn, va), text in ANN.items():
    files.setdefault(fn, []).append((va, text))

for fn, items in files.items():
    path = base + fn
    with open(path, encoding="utf-8") as f:
        lines = f.read().split("\n")
    matched = {va: 0 for va, _ in items}
    verdicts_before = {}
    for i, line in enumerate(lines):
        if not line:
            continue
        fields = line.split("\t")
        if len(fields) != 8:
            continue
        for va, text in items:
            if fields[0] == va:
                matched[va] += 1
                verdicts_before[va] = fields[4]
                fields[7] = (fields[7] + " " + text) if fields[7] else text
                lines[i] = "\t".join(fields)
    for va, n in matched.items():
        print(fn, va, "matched:", n, "verdict:", verdicts_before.get(va))
        if n != 1:
            print("ABORT: match count != 1"); sys.exit(1)
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines))
print("DONE")

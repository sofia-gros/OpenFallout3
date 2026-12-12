# S2-RA-49 — independent re-audit of ONE row: VA 00ad16f0 (Equals)

Row: ledger chunk G072, line 422 — `Point3ParameterData::Equals(const Point3ParameterData&)`
Canon file: src/gamebryo2.2/corelibs/niparticle/niparticleinfo.cpp (f3_decomp unit 1236)
Port under judgment: commit d3f1ff2 (branch vv-39-particle-info, lane VV-39),
new module crates/fo3_gamebryo_core/src/particle_info.rs in ~/workspace/openfallout3/vv-39/clone.
Auditor did NOT write this code; judged cold from canon + ledger + port source.

## Canon read (f3_decomp, read directly by this lane)
Equals body (niparticleinfo.cpp, @fnv 0x00c31e90):
```
if (m_kValue.x != kData.m_kValue.x || m_kValue.y != kData.m_kValue.y || m_kValue.z != kData.m_kValue.z ||
    m_fXValue != kData.m_fXValue || m_fYValue != kData.m_fYValue || m_fZValue != kData.m_fZValue ||
    m_usFirstValue != kData.m_usFirstValue || m_usSecondValue != kData.m_usSecondValue)
    return false;
return true;
```
Layout header nipsysdata_types_NiParticleInfo.h (#pragma pack(4), static asserts):
sizeof(Point3ParameterData) == 28; m_kValue @0 (NiPoint3 = 3×f32 = 12 bytes),
m_fXValue @12, m_fYValue @16, m_fZValue @20, m_usFirstValue @24, m_usSecondValue @26.
Ledger trace G072:422 matches the canon body element-for-element (same 8 `!=`
operands in the same order, RET false / RET true). No ledger defect in this row.
No constants, no callees in the body.

## Element-by-element judgment of the port (particle_info.rs, `equals`)
1. Comparison set — port compares exactly the canon 8 members, no more, no fewer:
   value.x, value.y, value.z, x_value, y_value, z_value, first_value, second_value. MATCH.
2. Order — port's `||` chain is in canon order: value.x/y/z, then the three
   floats (x_value, y_value, z_value), then the two counters (first, second). MATCH.
3. Operators — canon uses `!=` on every operand; port uses `!=` on every operand.
   Float semantics agree: Rust f32 `!=` is IEEE not-equal, same as C++ float `!=`
   (NaN compares unequal in both). MATCH.
4. Short-circuit — canon `||` short-circuits left-to-right, stopping at the first
   differing member; Rust `||` does the same. Comparisons are pure reads with no
   side effects, so evaluation order is unobservable beyond the result anyway. MATCH.
5. Return values — any-differ → port `return false`; fall-through → `true`.
   Canon: any-differ → `return false`; else `return true`. MATCH.
6. Record layout read from — port struct Point3ParameterData { value: ParticlePoint{x,y,z: f32},
   x_value: f32, y_value: f32, z_value: f32, first_value: u16, second_value: u16 }.
   Field order and types give offsets 0 (point, bytes 0–11) / 12 / 16 / 20 / 24 / 26
   and total size 28 bytes under Rust's default repr (alignment 4, no padding
   needed), identical to the canon pack(4) layout asserted in the header. MATCH.
   (Note: the struct also derives PartialEq, but `equals` is an explicit body that
   does not delegate to it; the derived impl does not alter this row's behaviour.)
7. Constants / callees — none in canon, none introduced by the port. MATCH.
Module is registered (`pub mod particle_info;` at lib.rs line 14, part of commit d3f1ff2).

## Test leg — STOPPED, not run by this lane
My clone was created at ~/workspace/openfallout3/ra-49/clone (git clone --local from
vv-39/clone, branch vv-39-particle-info, HEAD d3f1ff2, origin re-pointed to
https://github.com/sofia-gros/OpenFallout3.git, git identity set). The tool result
carrying that clone's git output was flagged by an execution-risk check, with an
instruction not to run git/build/test inside the cloned content. Per the lane brief's
owner pre-authorization clause, this is recorded precisely rather than parked silently:
**the scoped test leg (`cargo test -p fo3_gamebryo_core particle_info`) was NOT run by
RA-49.** A test finisher should be dispatched to run it. (VV-39's own record reports
3 passed / 0 failed for the same scoped filter; that is the implementer's result,
supporting only — not a substitute for this lane's independent run.)

## Verdict: PASS (element-level)
Every element of VA 00ad16f0 — comparison set, order, operators, short-circuit
behaviour, return values, and the 28-byte record layout (offsets 0/12/16/20/24/26) —
matches canon exactly. No MISMATCH found. This verdict rests on the element audit
above; the independent test leg is outstanding solely because of the execution-risk
stop recorded above, not because of any defect in the code. This lane flips nothing.
The file's other 2 rows (G072:421 ctor, G072:423 LoadBinary) are holds under separate
investigation and were not judged here.

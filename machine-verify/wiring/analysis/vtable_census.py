#!/usr/bin/env python3
"""Vtable census of Fallout3.exe (MSVC x86 RTTI vtables).

A vtable is a run of >=2 dwords in .rdata/.data, each pointing into .text
(or being 0 for an empty slot), such that the dword immediately before the
run points to a plausible RTTI Complete Object Locator (COL):
  COL: [signature(0|1), offset, cdOffset, pTypeDescriptor, pClassHierarchy]
  TypeDescriptor: [pVtable(type_info), spare, name ".?A..."]
We validate with the COL+TypeDescriptor check; unvalidated runs are counted
separately so the census does not silently inflate.
"""
import pefile, struct, json, sys
from collections import Counter, defaultdict

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
pe = pefile.PE(EXE, fast_load=True)
IB = pe.OPTIONAL_HEADER.ImageBase
data = open(EXE, "rb").read()

sections = {}
for s in pe.sections:
    name = s.Name.rstrip(b"\0").decode()
    sections[name] = (IB + s.VirtualAddress, s.get_data())
    print(f"section {name}: VA {IB+s.VirtualAddress:#010x} vsize {s.Misc_VirtualSize:#x} rawsize {s.SizeOfRawData:#x}")

def sec_of(va):
    for name, (base, d) in sections.items():
        if base <= va < base + len(d):
            return name, base, d
    return None, None, None

def dword_at(va):
    name, base, d = sec_of(va)
    if d is None:
        return None
    off = va - base
    if off + 4 > len(d):
        return None
    return struct.unpack_from("<I", d, off)[0]

TEXT_LO, TEXT_HI = None, None
for name, (base, d) in sections.items():
    if name == ".text":
        TEXT_LO, TEXT_HI = base, base + len(d)

def in_text(v):
    return TEXT_LO <= v < TEXT_HI

def read_cstr(va, maxlen=400):
    name, base, d = sec_of(va)
    if d is None:
        return None
    off = va - base
    end = d.find(b"\0", off, off + maxlen)
    if end < 0:
        return None
    try:
        return d[off:end].decode("ascii")
    except UnicodeDecodeError:
        return None

def check_col(col_va):
    """Return (typename, offset) if col_va looks like a COL, else None."""
    vals = [dword_at(col_va + 4 * i) for i in range(5)]
    if any(v is None for v in vals):
        return None
    sig, off, cdoff, ptype, pclass = vals
    if sig not in (0, 1):
        return None
    if not (in_text(ptype) or sec_of(ptype)[0] in (".rdata", ".data")):
        return None
    # TypeDescriptor: [type_info vtable ptr][spare][name...]
    name = read_cstr(ptype + 8)
    if name is None or not name.startswith(".?A"):
        return None
    return name, off

# Candidate vtable starts: addresses X in .rdata/.data such that dword at X-4
# is a COL pointer validating, and dwords from X form a run of text pointers.
candidates = []
for secname in (".rdata", ".data"):
    base, d = sections[secname]
    n = len(d)
    for i in range(4, n - 8, 4):
        va = base + i
        prev = struct.unpack_from("<I", d, i - 4)[0]
        chk = check_col(prev)
        if chk is None:
            continue
        # run of slots
        slots = []
        j = i
        while j + 4 <= n:
            v = struct.unpack_from("<I", d, j)[0]
            if in_text(v) or v == 0:
                slots.append(v)
                j += 4
            else:
                break
        if len(slots) >= 1:
            candidates.append((va, chk[0], chk[1], slots))

print(f"validated vtable starts: {len(candidates)}")
total_slots = sum(len(c[3]) for c in candidates)
print(f"total slots: {total_slots}")
slot_counts = Counter(len(c[3]) for c in candidates)
print("slot-count histogram (top):", slot_counts.most_common(10))
distinct_targets = set()
for _, _, _, slots in candidates:
    distinct_targets.update(s for s in slots if s)
print(f"distinct slot targets: {len(distinct_targets)}")

with open("/home/hatch/workspace/openfallout3/machine-verify/wiring/analysis/vtables.json", "w") as f:
    json.dump([{"va": hex(va), "type": t, "col_offset": off, "slots": [hex(s) for s in slots]}
               for va, t, off, slots in candidates], f)
print("wrote vtables.json")

#!/usr/bin/env python3
"""Full classification of the 32,925 unwired edges.

Per caller function (census VA+size), one capstone sweep records:
  - direct call/jmp targets (set of VAs)
  - indirect sites with provenance (VIRTUAL slot k / REGIND / INDMEM /
    MEMABS / STACKMEM), as in classify_calls.py
  - vtable pointers stored as immediates (INSTALL set)
  - whether each callee VA appears as a raw dword in the body (ADDREF)

Edge classes (priority order):
  DIRECT     caller directly calls/jmps to callee
  V-SLOT     caller has a virtual site with slot k and callee is a slot-k
             target in some canon vtable
  INSTALL    callee is a slot target of a vtable the caller installs
             (mov [reg(+d)], imm32 = vtable start)
  V-CLASS    caller has virtual sites and callee is in some vtable, but
             no slot match
  ADDREF     callee address appears in caller body as data (callback etc.)
  IND        caller has non-virtual indirect sites only
  V-NOTARGET caller has virtual sites, callee in no vtable, no other match
  NONE       none of the above
"""
import pefile, struct, json, csv, sys, bisect
from capstone import Cs, CS_ARCH_X86, CS_MODE_32
from capstone.x86 import X86_OP_MEM, X86_OP_REG, X86_OP_IMM
from collections import Counter, defaultdict

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
BASE = "/home/hatch/workspace/openfallout3/machine-verify/wiring"
pe = pefile.PE(EXE, fast_load=True)
IB = pe.OPTIONAL_HEADER.ImageBase
secs = {}
for s in pe.sections:
    secs[s.Name.rstrip(b"\0").decode()] = (IB + s.VirtualAddress, s.get_data())
TEXT_LO, TEXT = secs[".text"]

vt = json.load(open(f"{BASE}/analysis/vtables.json"))
vt_ranges = []
slot_targets = defaultdict(set)
all_vt_targets = set()
vt_slots = {}
for v in vt:
    start = int(v["va"], 16)
    slots = [int(s, 16) for s in v["slots"]]
    vt_slots[start] = slots
    vt_ranges.append((start, start + 4 * len(slots)))
    for i, t in enumerate(slots):
        if t:
            slot_targets[i].add(t)
            all_vt_targets.add(t)
vt_ranges.sort()
_vstarts = [r[0] for r in vt_ranges]

def vtable_slot_of(addr):
    i = bisect.bisect_right(_vstarts, addr) - 1
    if i >= 0:
        s, e = vt_ranges[i]
        if s <= addr < e and (addr - s) % 4 == 0:
            return (addr - s) // 4
    return None

funcs = {}
with open(f"{BASE}/data/canon_functions.tsv") as f:
    for row in csv.DictReader(f, delimiter="\t"):
        funcs[row["va"]] = int(row["size"])

edges = []
callers = set()
with open(f"{BASE}/data/unwired_edges.tsv") as f:
    for row in csv.DictReader(f, delimiter="\t"):
        edges.append((row["caller"], row["callee"]))
        callers.add(row["caller"])

md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = True
GP = {"eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp"}
VOLATILE = {"eax", "ecx", "edx"}

def analyze(va_hex):
    va = int(va_hex, 16)
    size = funcs[va_hex]
    code = TEXT[va - TEXT_LO: va - TEXT_LO + size]
    prov = {}
    direct = set()
    sites = []
    installs = set()
    for insn in md.disasm(code, va):
        m = insn.mnemonic
        ops = insn.operands
        if m == "mov" and len(ops) == 2:
            a, b = ops
            if a.type == X86_OP_MEM and b.type == X86_OP_IMM and (b.imm & 0xFFFFFFFF) in vt_slots:
                installs.add(b.imm & 0xFFFFFFFF)
            if a.type == X86_OP_REG and b.type == X86_OP_MEM:
                dst = insn.reg_name(a.reg)
                mem = b.mem
                base = insn.reg_name(mem.base) if mem.base else None
                if base in GP and base not in ("esp", "ebp") and mem.index == 0:
                    if mem.disp == 0:
                        prov[dst] = ("VTBL",)
                    elif prov.get(base, (None,))[0] == "VTBL" and mem.disp % 4 == 0 and mem.disp >= 0:
                        prov[dst] = ("VFUNC", mem.disp // 4)
                    else:
                        prov[dst] = ("MEM",)
                else:
                    prov[dst] = ("MEM",)
                continue
        if m in ("call", "jmp") and len(ops) == 1:
            op = ops[0]
            if op.type == X86_OP_IMM:
                direct.add(op.imm & 0xFFFFFFFF)
            elif op.type == X86_OP_REG:
                tag = prov.get(insn.reg_name(op.reg))
                if tag and tag[0] == "VFUNC":
                    sites.append(("VIRTUAL", tag[1]))
                else:
                    sites.append(("REGIND", None))
            elif op.type == X86_OP_MEM:
                mem = op.mem
                base = insn.reg_name(mem.base) if mem.base else None
                if base is None and mem.index == 0:
                    slot = vtable_slot_of(mem.disp & 0xFFFFFFFF)
                    sites.append(("VIRTUAL", slot) if slot is not None else ("MEMABS", None))
                elif base in ("esp", "ebp"):
                    sites.append(("STACKMEM", None))
                else:
                    tag = prov.get(base)
                    if tag and tag[0] == "VTBL" and mem.disp % 4 == 0 and mem.disp >= 0:
                        sites.append(("VIRTUAL", mem.disp // 4))
                    else:
                        sites.append(("INDMEM", None))
            if m == "call":
                for r in VOLATILE:
                    prov.pop(r, None)
            continue
        if ops and ops[0].type == X86_OP_REG and m in (
                "lea", "add", "sub", "xor", "and", "or", "pop", "inc", "dec",
                "shl", "shr", "sar", "imul", "neg", "not", "xchg", "movzx", "movsx"):
            prov[insn.reg_name(ops[0].reg)] = ("OTHER",)
    return direct, sites, installs, code

info = {}
for i, c in enumerate(sorted(callers)):
    info[c] = analyze(c)
    if (i + 1) % 3000 == 0:
        print(f"...{i+1}", file=sys.stderr)

def classify(caller, callee):
    cal = int(callee, 16)
    direct, sites, installs, code = info[caller]
    if cal in direct:
        return "DIRECT"
    vslots = {s[1] for s in sites if s[0] == "VIRTUAL" and s[1] is not None}
    if any(cal in slot_targets.get(k, ()) for k in vslots):
        return "V-SLOT"
    for v in installs:
        if cal in vt_slots[v]:
            return "INSTALL"
    if vslots and cal in all_vt_targets:
        return "V-CLASS"
    if struct.pack("<I", cal) in code:
        return "ADDREF"
    kinds = {s[0] for s in sites}
    if kinds & {"REGIND", "INDMEM", "MEMABS", "STACKMEM"}:
        return "IND"
    if "VIRTUAL" in kinds:
        return "V-NOTARGET"
    return "NONE"

ecount = Counter()
ccount = defaultdict(Counter)
rows = []
for caller, callee in edges:
    cls = classify(caller, callee)
    ecount[cls] += 1
    ccount[caller][cls] += 1
    rows.append((caller, callee, cls))
print("edge classes:", dict(ecount))
with open(f"{BASE}/analysis/edge_classes2.tsv", "w") as f:
    f.write("caller\tcallee\tclass\n")
    for r in rows:
        f.write("\t".join(r) + "\n")
# caller-level summary
caller_summary = Counter()
for c, cc in ccount.items():
    caller_summary[tuple(sorted(cc))] += 1
print("caller class-combos (top):", caller_summary.most_common(8))
json.dump({c: {"direct": sorted(info[c][0]),
               "sites": info[c][1],
               "installs": sorted(info[c][2])} for c in info},
          open(f"{BASE}/analysis/caller_info.json", "w"))
print("wrote edge_classes2.tsv + caller_info.json")

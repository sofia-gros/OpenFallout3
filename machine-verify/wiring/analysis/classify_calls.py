#!/usr/bin/env python3
"""Classify indirect call/jump sites inside the 13,094 unwired-edge caller
functions of Fallout3.exe, using a linear capstone sweep with simple
register provenance tracking:

  mov r, [rbase]        -> r holds a vtable pointer (VTBL)
  mov r, [rbase+disp]   -> r holds a generic memory value (MEM)
  mov r2, [VTBL + 4k]   -> r2 holds virtual function pointer (VFUNC k)
  call [VTBL + 4k]      -> VIRTUAL site, slot k
  call r(VFUNC k)       -> VIRTUAL site, slot k
  call [abs in vtable]  -> VIRTUAL site, slot from that vtable
  call reg (other)      -> REGIND (function pointer via register)
  call [base+disp]      -> INDMEM (function pointer field / table)
  call [absolute]       -> MEMABS (IAT / global function pointer)
  call [stack slot]     -> STACKMEM
jmp variants are recorded the same way with tail=True.
After a call, volatile regs (eax/ecx/edx) are clobbered.
"""
import pefile, struct, json, csv, sys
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
TEXT_HI = TEXT_LO + len(TEXT)

def text_bytes(va, size):
    off = va - TEXT_LO
    return TEXT[off:off + size]

# vtable ranges for absolute-slot detection
vt = json.load(open(f"{BASE}/analysis/vtables.json"))
vt_ranges = []  # (start, end, start)
slot_targets = defaultdict(set)
all_vt_targets = set()
for v in vt:
    start = int(v["va"], 16)
    slots = [int(s, 16) for s in v["slots"]]
    vt_ranges.append((start, start + 4 * len(slots)))
    for i, t in enumerate(slots):
        if t:
            slot_targets[i].add(t)
            all_vt_targets.add(t)
vt_ranges.sort()

def vtable_slot_of(addr):
    # binary search over sorted ranges
    import bisect
    starts = [r[0] for r in vt_ranges]
    i = bisect.bisect_right(starts, addr) - 1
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

def classify_function(va_hex):
    va = int(va_hex, 16)
    size = funcs[va_hex]
    code = text_bytes(va, size)
    prov = {}  # reg -> ('VTBL',) | ('VFUNC', k) | ('MEM',) | ('OTHER',)
    sites = []
    for insn in md.disasm(code, va):
        m = insn.mnemonic
        ops = insn.operands
        if m == "mov" and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_MEM:
            dst = insn.reg_name(ops[0].reg)
            mem = ops[1].mem
            base = insn.reg_name(mem.base) if mem.base else None
            if base in GP and base not in ("esp", "ebp") and mem.index == 0:
                src_tag = prov.get(base)
                if mem.disp == 0:
                    prov[dst] = ("VTBL",)
                elif src_tag and src_tag[0] == "VTBL" and mem.disp % 4 == 0 and mem.disp >= 0:
                    prov[dst] = ("VFUNC", mem.disp // 4)
                else:
                    prov[dst] = ("MEM",)
            else:
                prov[dst] = ("MEM",)
            continue
        if m in ("call", "jmp") and len(ops) == 1:
            tail = (m == "jmp")
            op = ops[0]
            site = None
            if op.type == X86_OP_REG:
                r = insn.reg_name(op.reg)
                tag = prov.get(r)
                if tag and tag[0] == "VFUNC":
                    site = ("VIRTUAL", tag[1])
                else:
                    site = ("REGIND", None)
            elif op.type == X86_OP_MEM:
                mem = op.mem
                base = insn.reg_name(mem.base) if mem.base else None
                if base is None and mem.index == 0:
                    slot = vtable_slot_of(mem.disp & 0xFFFFFFFF)
                    if slot is not None:
                        site = ("VIRTUAL", slot)
                    else:
                        site = ("MEMABS", None)
                elif base in ("esp", "ebp"):
                    site = ("STACKMEM", None)
                else:
                    tag = prov.get(base)
                    if tag and tag[0] == "VTBL" and mem.disp % 4 == 0 and mem.disp >= 0:
                        site = ("VIRTUAL", mem.disp // 4)
                    else:
                        site = ("INDMEM", None)
            elif op.type == X86_OP_IMM:
                site = ("DIRECT", None)
            if site:
                sites.append({"at": hex(insn.address), "kind": site[0],
                              "slot": site[1], "tail": tail})
            if m == "call":
                for r in VOLATILE:
                    prov.pop(r, None)
            continue
        # any other write to a GP reg invalidates provenance
        if ops and ops[0].type == X86_OP_REG and m not in ("cmp", "test", "push"):
            r = insn.reg_name(ops[0].reg)
            if r in GP and m in ("mov", "lea", "add", "sub", "xor", "and", "or", "pop",
                                 "inc", "dec", "shl", "shr", "sar", "imul", "neg", "not",
                                 "xchg", "movzx", "movsx", "seta", "setb", "sete", "setne",
                                 "setg", "setl", "setae", "setbe", "setge", "setle", "seto",
                                 "setno", "sets", "setns", "setp", "setnp"):
                if not (m == "mov" and len(ops) == 2 and ops[1].type == X86_OP_REG):
                    prov[r] = ("OTHER",)
                else:
                    prov[r] = prov.get(insn.reg_name(ops[1].reg), ("OTHER",))
    return sites

allsites = {}
for i, c in enumerate(sorted(callers)):
    allsites[c] = classify_function(c)
    if (i + 1) % 3000 == 0:
        print(f"...{i+1} callers", file=sys.stderr)

site_kind_counter = Counter()
for c, ss in allsites.items():
    for s in ss:
        site_kind_counter[(s["kind"], s["tail"])] += 1
print("site kinds:", dict(site_kind_counter))
print("callers with no indirect sites:",
      sum(1 for ss in allsites.values() if not any(s["kind"] != "DIRECT" for s in ss)))

# edge classification
def classify_edge(caller, callee):
    cal = int(callee, 16)
    ss = allsites[caller]
    vslots = {s["slot"] for s in ss if s["kind"] == "VIRTUAL" and s["slot"] is not None}
    if any(cal in slot_targets.get(k, ()) for k in vslots):
        return "V-SLOT"
    if vslots and cal in all_vt_targets:
        return "V-CLASS"
    kinds = {s["kind"] for s in ss}
    if kinds & {"REGIND", "INDMEM", "MEMABS", "STACKMEM"}:
        return "IND"
    if "VIRTUAL" in kinds:
        return "V-NOTARGET"  # virtual sites exist but callee is in no vtable
    return "NONE"

ecount = Counter()
edge_rows = []
for caller, callee in edges:
    cls = classify_edge(caller, callee)
    ecount[cls] += 1
    edge_rows.append({"caller": caller, "callee": callee, "class": cls,
                      "callee_in_vtable": int(callee, 16) in all_vt_targets})
print("edge classes:", dict(ecount))
with open(f"{BASE}/analysis/edge_classes.json", "w") as f:
    json.dump({"sites": allsites, "edges": edge_rows}, f)
print("wrote edge_classes.json")

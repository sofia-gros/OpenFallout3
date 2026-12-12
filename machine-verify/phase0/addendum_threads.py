#!/usr/bin/env python3
"""Phase 0 addendum item 3: thread creation sites and FP use on those threads.
Pass A: from addendum_scan.json — functions calling KERNEL32!CreateThread via
IAT, callers of the Havok thread wrapper (0x00984aa0), and other thread-API
import usage.
Pass B: re-disassemble those caller functions and extract PUSH-immediates in
the 24 instructions before each relevant call, intersected with known
function starts, to identify thread start routines.
Then: x87/FP features of each start routine and its direct callees.
Output: thread_sites.tsv + printed summary.
"""
import json, re, collections
import pypcode, pefile

P0 = "/home/hatch/workspace/openfallout3/machine-verify/phase0"
EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
UNITS = "/home/hatch/workspace/openfallout3/f3_decomp/build/units.json"
_raw = json.load(open(f"{P0}/addendum_scan.json"))
scan = _raw["functions"]
starts = {int(v, 16) for v in scan}

def F(rec): return rec.get("f", {})
def has_fp(rec):
    return bool(F(rec))

# ---------- pass A ----------
ct_sites = []          # (caller_va, insn_va)
other_thread_api = collections.Counter()
wrapper = "00984aa0"
wrapper_callers = []
for va, rec in scan.items():
    for insn_va, name in rec.get("iat", []):
        if name.endswith("!CreateThread"):
            ct_sites.append((va, insn_va))
        elif "Thread" in name or "TimerQueue" in name or "WorkItem" in name:
            other_thread_api[name] += 1
    if int(wrapper, 16) in rec.get("calls", []):
        wrapper_callers.append(va)
print("CreateThread IAT call sites:", len(ct_sites),
      "in", len({c for c, _ in ct_sites}), "functions")
print("other thread-API import calls:", dict(other_thread_api))
print("callers of Havok thread wrapper 0x00984aa0:", len(wrapper_callers))

# ---------- pass B: push-context extraction ----------
units = json.load(open(UNITS))["units"]
fninfo = {}
for u in units:
    for f in u["functions"]:
        fninfo[int(f["address"], 16)] = (f["size"], u["source"], f["symbol"])
pe = pefile.PE(EXE); base = pe.OPTIONAL_HEADER.ImageBase
raw = open(EXE, "rb").read()
def va_bytes(va, n):
    try: off = pe.get_offset_from_rva(va - base)
    except Exception: return b""
    return raw[off:off + n]
ctx = pypcode.Context("x86:LE:32:default")
hexre = re.compile(r"0x[0-9a-fA-F]+")

def push_context(fn_va, want_iat=None, want_direct=None):
    """Return list of (call_insn_va, [candidate start addrs]) for calls of interest."""
    size = fninfo[fn_va][0]
    dis = ctx.disassemble(va_bytes(fn_va, size), base_address=fn_va)
    insns = list(dis.instructions)
    res = []
    for i, ins in enumerate(insns):
        if ins.mnem != "CALL":
            continue
        hit = False
        if want_direct and ins.body.startswith("0x"):
            try: hit = int(ins.body, 16) == want_direct
            except ValueError: pass
        if want_iat:
            mm = hexre.search(ins.body)
            if mm and int(mm.group(0), 16) == want_iat:
                hit = True
        if not hit:
            continue
        cand = []
        for prev in insns[max(0, i - 24):i]:
            if prev.mnem == "PUSH" and prev.body.startswith("0x"):
                try: v = int(prev.body, 16)
                except ValueError: continue
                if v in starts:
                    cand.append(v)
            if prev.mnem == "MOV" and prev.body.startswith("E") is False:
                pass
            # MOV reg, imm of a function start (e.g. MOV EAX, 0x...)
            if prev.mnem in ("MOV", "LEA"):
                mm = hexre.search(prev.body)
                if mm:
                    v = int(mm.group(0), 16)
                    if v in starts:
                        cand.append(v)
        res.append((ins.addr.offset, cand))
    return res

CT_IAT = 0xd9b170
site_rows = []
identified_starts = collections.OrderedDict()
for caller, insn_va in sorted(ct_sites):
    cva = int(caller, 16)
    for cva2, cand in push_context(cva, want_iat=CT_IAT):
        if cva2 != insn_va:
            continue
        uniq = sorted(set(cand))
        site_rows.append((caller, insn_va, uniq, "CreateThread"))
        for s in uniq:
            identified_starts.setdefault(s, []).append((caller, "CreateThread"))
for caller in sorted(wrapper_callers):
    cva = int(caller, 16)
    for cva2, cand in push_context(cva, want_direct=int(wrapper, 16)):
        uniq = sorted(set(cand))
        site_rows.append((caller, cva2, uniq, "hk_wrapper"))
        for s in uniq:
            identified_starts.setdefault(s, []).append((caller, "hk_wrapper"))

print("\nsites (caller, call_insn, candidate starts, via):")
for caller, insn_va, cand, via in site_rows:
    print(f"  {caller} @{insn_va:08x} via {via}: candidates "
          + ", ".join(f"{c:08x}" for c in cand))

# ---------- FP features of start routines + callees ----------
def fp_summary(va):
    rec = scan.get(f"{va:08x}")
    if rec is None:
        return "not-in-units"
    f = F(rec)
    if not f:
        return "no-x87"
    keys = sorted(f.keys())
    return "x87[" + ",".join(f"{k}x{f[k]}" for k in keys) + "]"

print("\nstart routines and FP profile (self / direct callees with x87):")
start_report = {}
for s in identified_starts:
    rec = scan.get(f"{s:08x}")
    callees_fp = []
    if rec:
        for t in rec.get("calls", []):
            tr = scan.get(f"{t:08x}")
            if tr and F(tr):
                callees_fp.append(t)
    start_report[s] = (fp_summary(s), callees_fp)
    print(f"  start {s:08x} sym={rec['symbol'] if rec else '?'}")
    print(f"    self: {fp_summary(s)}")
    print(f"    callees with x87: {len(callees_fp)}"
          + (": " + ", ".join(f"{c:08x}" for c in callees_fp[:12]) if callees_fp else ""))

with open(f"{P0}/thread_sites.tsv", "w", encoding="utf-8") as fh:
    fh.write("caller_va\tcall_insn_va\tvia\tcandidate_starts\n")
    for caller, insn_va, cand, via in site_rows:
        fh.write(f"{caller}\t{insn_va:08x}\t{via}\t"
                 + ",".join(f"{c:08x}" for c in cand) + "\n")
json.dump({"ct_sites": len(ct_sites), "ct_caller_fns": len({c for c, _ in ct_sites}),
           "other_thread_api": dict(other_thread_api),
           "wrapper_callers": len(wrapper_callers),
           "identified_starts": {f"{k:08x}": v for k, v in identified_starts.items()}},
          open(f"{P0}/thread_numbers.json", "w"), ensure_ascii=False, indent=1)
print("\nwrote thread_sites.tsv, thread_numbers.json")

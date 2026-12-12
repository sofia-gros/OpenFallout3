#!/usr/bin/env python3
"""Phase 0 addendum analysis: items 1 & 2 from addendum_scan.json + Phase 0 data.
Outputs: addendum_numbers.json, fstp8_functions.tsv
"""
import json, collections

P0 = "/home/hatch/workspace/openfallout3/machine-verify/phase0"
_raw = json.load(open(f"{P0}/addendum_scan.json"))
scan = _raw["functions"]
for va, rec in _raw.get("fallback", {}).items():
    scan[va] = rec
census = json.load(open(f"{P0}/census.json"))
crt = json.load(open(f"{P0}/crt_callers.json"))

def F(rec):
    return rec.get("f", {})

def has(rec, *keys):
    f = F(rec)
    return any(f.get(k, 0) > 0 for k in keys)

def cnt(rec, *keys):
    f = F(rec)
    return sum(f.get(k, 0) for k in keys)

# ---------- sanity cross-check against Phase 0 census ----------
pf0 = census["per_function_fpu"]
mismatch = 0
for va_hex, c0 in pf0.items():
    rec = scan.get(va_hex)
    if rec is None:
        mismatch += 1
        continue
    # compare FSTP total (all widths+reg) and FLD total
    mine_fstp = cnt(rec, "fstp_w4", "fstp_w8", "fstp_w10", "fstp_w0", "fstp_w-1")
    mine_fld = cnt(rec, "fld_w4", "fld_w8", "fld_w10", "fld_w0", "fld_w-1")
    if mine_fstp != c0.get("FSTP", 0) or mine_fld != c0.get("FLD", 0):
        mismatch += 1
print(f"cross-check vs Phase0 census (FSTP/FLD counts): mismatched functions = {mismatch} / {len(pf0)}")
# full-counter reconciliation against Phase 0 totals
_t = {va: r for va, r in scan.items() if r.get("target")}
_x = {va: r for va, r in _t.items() if F(r)}
tot = lambda *ks: sum(cnt(r, *ks) for r in _x.values())
print("reconcile: FSTP8 =", tot("fstp_w8"), "(Phase0: 2149)  FST8 =", tot("fst_w8"),
      "(Phase0: 188)  FSINCOS insns =", tot("transc_FSINCOS"), "(Phase0: 110)",
      " FLDCW insns =", tot("fldcw"), "(Phase0: 655)",
      " FLDCW fns =", sum(1 for r in _x.values() if F(r).get('fldcw')), "(Phase0: 198)")

targets = {va: r for va, r in scan.items() if r["target"]}
x87_targets = {va: r for va, r in targets.items() if F(r)}
print(f"target functions scanned: {len(targets)}, with x87: {len(x87_targets)} (Phase 0: 8741)")

# ---------- item 1: re-slice ----------
transc_keys = lambda r: [k for k in F(r) if k.startswith("transc_")]
direct_transc = {va for va, r in x87_targets.items() if transc_keys(r)}
# split by instruction kind
by_insn = collections.Counter()
for va in direct_transc:
    for k in transc_keys(x87_targets[va]):
        by_insn[k] += 1

crt_callers = set()
crt_by_name = {}
for name, vas in crt.items():
    s = {v.lower() for v in vas}
    crt_by_name[name] = s
    crt_callers |= s
crt_in_targets = {va for va in crt_callers if va in targets}
sqrt_only = set()
non_sqrt = set()
for va in crt_in_targets:
    names = [n for n, s in crt_by_name.items() if va in s]
    (sqrt_only if names == ["__CIsqrt"] else non_sqrt).add(va)

DOUBLE_IN = ("fld_w8", "fld_w10", "arith_w8", "fild_w8")
DOUBLE_OUT = ("fstp_w8", "fst_w8")
double_in = {va for va, r in x87_targets.items() if has(r, *DOUBLE_IN)}
double_out_only = {va for va, r in x87_targets.items()
                   if has(r, *DOUBLE_OUT) and va not in double_in}
double_any = double_in | double_out_only

union_all = direct_transc | crt_in_targets | double_any
union_nosqrt = direct_transc | non_sqrt | double_any
residual = set(x87_targets) - union_all
print("\n=== item 1 ===")
print("direct transcendental fns:", len(direct_transc), dict(by_insn))
print("CRT callers in target set:", len(crt_in_targets),
      "(sqrt-only:", len(sqrt_only), ", other:", len(non_sqrt), ")")
print("double-in fns:", len(double_in), " double-out-only fns:", len(double_out_only))
print("union (all CRT):", len(union_all))
print("union (excl sqrt-only CRT):", len(union_nosqrt))
print("residual (single-precision flow only):", len(residual))

# residual composition check: what x87 features remain there?
res_feats = collections.Counter()
for va in residual:
    for k in F(x87_targets[va]):
        res_feats[k.split("_w")[0] if "_w" in k else k] += 1
print("residual feature histogram:", dict(res_feats.most_common(15)))

# const-load (FLDPI etc.) functions: 80-bit constants enter registers
constld = {va for va, r in x87_targets.items()
           if any(k.startswith("constld_") and k not in ("constld_FLD1", "constld_FLDZ")
                  for k in F(r))}
print("fns loading 80-bit FP constants (FLDPI/FLDL2E/FLDL2T/FLDLG2/FLDLN2):", len(constld),
      " of which outside union:", len(constld - union_all))

# ---------- item 2: FSTP8 / FST8 functions ----------
def classify(rec):
    """Return class label for a function containing an 8-byte FP store."""
    origin_double = has(rec, "fld_w8", "fld_w10", "arith_w8")
    origin_int = cnt(rec, "fild_w2", "fild_w4", "fild_w8") > 0
    origin_float = has(rec, "fld_w4", "arith_w4")
    arith = F(rec).get("arith_any", 0) > 0
    transc = bool(transc_keys(rec))
    if arith or transc:
        if origin_double: return "A_double_arith"
        if origin_int: return "B_int_arith"
        if origin_float: return "C_float_arith"
        return "D_call_arith"      # value arrives in ST(0) (arg / callee return)
    if origin_double: return "E_double_passthrough"
    if origin_int: return "F_int_convert"
    if origin_float: return "G_float_widen"
    return "H_store_only"

rows = []
for va, r in sorted(targets.items()):
    n8 = cnt(r, "fstp_w8", "fst_w8")
    if n8 == 0:
        continue
    rows.append((va, r, n8, classify(r)))
cls_count = collections.Counter(c for _, _, _, c in rows)
inst8_total = sum(n for _, _, n, _ in rows)
print("\n=== item 2 ===")
print(f"target functions with FSTP8/FST8: {len(rows)}, instructions: {inst8_total} (Phase 0 FSTP8=2149 + FST8=188 = 2337)")
print("class counts:", dict(cls_count.most_common()))
cand = [x for x in rows if x[3] in ("A_double_arith", "B_int_arith", "C_float_arith", "D_call_arith")]
print("rounding-position candidates (arith before 8-byte store):", len(cand))

with open(f"{P0}/fstp8_functions.tsv", "w", encoding="utf-8") as fh:
    fh.write("va\tsymbol\tsource\tfstp8+fst8_count\tclass\tfld8\tarith_mem8\tfild_any\tfld4\tarith_any\ttransc\n")
    for va, r, n8, c in rows:
        f = F(r)
        fh.write("\t".join([
            va, r["symbol"], r["source"], str(n8), c,
            str(cnt(r, "fld_w8", "fld_w10")), str(cnt(r, "arith_w8")),
            str(cnt(r, "fild_w2", "fild_w4", "fild_w8")), str(cnt(r, "fld_w4")),
            str(f.get("arith_any", 0)),
            ",".join(transc_keys(r)) or "-"]) + "\n")

json.dump({
    "crosscheck_mismatch": mismatch,
    "x87_target_functions": len(x87_targets),
    "item1": {
        "direct_transc": len(direct_transc), "direct_transc_by_insn": dict(by_insn),
        "crt_callers_in_targets": len(crt_in_targets), "crt_sqrt_only": len(sqrt_only),
        "crt_other": len(non_sqrt), "double_in": len(double_in),
        "double_out_only": len(double_out_only), "union_all": len(union_all),
        "union_excl_sqrt_only": len(union_nosqrt), "residual": len(residual),
        "constld80": len(constld), "constld80_outside_union": len(constld - union_all),
    },
    "item2": {
        "functions": len(rows), "instructions": inst8_total,
        "classes": dict(cls_count), "candidates": len(cand),
    },
}, open(f"{P0}/addendum_numbers.json", "w"), ensure_ascii=False, indent=1)
print("\nwrote addendum_numbers.json, fstp8_functions.tsv")

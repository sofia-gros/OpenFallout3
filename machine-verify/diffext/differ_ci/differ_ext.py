#!/usr/bin/env python3
"""Extended differ for the gen8 (total-lowering) calibration.

Fork of differ_tl.py (kept byte-identical in behaviour unless an
extension below fires). Extensions, each grounded in the calibration
records themselves (see ../STATUS.md for the measurements):

E1 SETERR validity. The canon driver prints `SETERR <sym>` immediately
   before a CASE line when it fails to apply that case's SET for <sym>
   (the symbol is not in the unit stubmap). If the symbol is one of the
   row's used globals and the case does SET it, the canon side did not
   run the specified experiment for that case: the case is classified
   CANON-SETERR, contributes no diff and no match. A row whose only
   non-matching cases are CANON-SETERR is SETERR-ONLY (not a pass);
   if no case of a row was validly compared it is UNEXECUTED.

E2 Null-derived offset pointers. A canon raw value < 0x100000 can only
   be NULL + field offset in this harness (real driver addresses are
   >= 0x400000); when the rust side's fixture-offset value is numerically
   equal, the two are the same pointer.

E3 Image/stub returns of a VA-named global. When a row's manifest
   globals list's VA-named entries (g_<va> / DAT_<va>) all name one
   distinct image VA, a canon img- or stub-class return matches
   a rust raw return of exactly that VA. (The canon img offset is the
   canon driver's own link layout and is not VA-derivable; the stub
   offset is a stubmap slot with no exported symbol table. The VA on
   the rust side is the identity anchor.)

E4 Stub return backed by an allocation event. A canon stub-class
   return matches a rust local handle only when both sides recorded
   the same allocation call key (operator new / ctor) in the case's
   event stream -- identity by allocation event, not by address.

E5 CALL event keys. Canon stub-call names are reduced to a callee key
   (va:<8hex> when the mangled name embeds a FUN_/B_ VA, else
   opnew[:class] / ctor:<class> / dtor:<class> / base name). The rust
   harness records CALL events with the same key space (EV - CALL
   key=...), and CALL compares by key.

E6 WR comparison. Writes are compared as byte maps (run segmentation
   is a recording artifact). For method rows the comparison is on the
   final fixture state (initial = fill byte + SETFIX, identical by
   construction on both sides), and 4-byte groups that hold pointers
   are translated: canon raw arena addresses become fixture offsets
   via the per-file arena base estimated from corroborating votes
   (>=2 votes, >=80% share) across that canon results file, and the
   rust PTR_NULL encoding (0xFFFFFFFF) matches a canon stored 0.
   Vptr values are NOT translated: the canon side stores the driver
   binary's own vtable addresses, for which no VA mapping is recorded.

Usage: differ_ext.py <results_dir> [--meta casemeta.json]
  results_dir holds results_canon_*.txt, results_canon_m_*.txt,
  results_rust.txt; the differ's own dir holds casemeta_all.json,
  gb_tables.json, cases_resolved/, cases_m_resolved/,
  regen/manifest.jsonl. Verdicts go to verdicts_ext.jsonl here.
"""
import glob
import json
import os
import re
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
META = json.load(open(os.path.join(HERE, "casemeta_all.json"),
                      encoding="utf-8"))
if "--meta" in sys.argv:
    META = json.load(open(sys.argv[sys.argv.index("--meta") + 1],
                          encoding="utf-8"))
GBT = json.load(open(os.path.join(HERE, "gb_tables.json"),
                     encoding="utf-8"))
MANIFEST = {}
for l in open(os.path.join(HERE, "regen", "manifest.jsonl")):
    r = json.loads(l)
    MANIFEST[r["va"]] = r

FIX_SIZE = 4 << 20


def parse_results(path, side, tag=None):
    rows = {}
    seterr = Counter()
    pending_seterr = []
    cur = None
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.rstrip("\n")
        if line.startswith("ROW "):
            va = line.split()[1]
            cur = {"va": va, "cases": {}, "src": tag}
            rows[va] = cur
        elif line.startswith("CASE "):
            cid = line.split()[1]
            cur = {"va": last_va[0], "ret": {}, "events": [], "evstr": {},
                   "evaux": {}, "wr": {}, "gb": [], "reterr": False,
                   "exc": None, "nogenerated": False,
                   "seterr_syms": list(pending_seterr)}
            pending_seterr = []
            rows[last_va[0]]["cases"][cid] = cur
        elif line.startswith("RETERR"):
            cur["reterr"] = True
        elif line.startswith("RET "):
            for kv in line[4:].split():
                k, _, v = kv.partition("=")
                cur["ret"][k] = v
            if "reterr" in cur["ret"]:
                cur["reterr"] = True
            if "exc" in cur["ret"]:
                cur["exc"] = cur["ret"]["exc"]
        elif line.startswith("EVSTR "):
            _e, idx, text = line.split(" ", 2)
            cur["evstr"][int(idx)] = text
        elif line.startswith("EVAUX "):
            _e, idx, kind, name = line.split(" ", 3)
            cur["evaux"].setdefault(int(idx), []).append((kind, name))
        elif line.startswith("EV "):
            parts = line.split()
            if len(parts) < 4:
                cur["events"].append({"kind": "MALFORMED", "name": line})
                if "NO-GENERATED-ROW" in line:
                    cur["nogenerated"] = True
                continue
            if side == "canon":
                name = parts[3]
                kv = dict(p.partition("=")[::2] for p in parts[4:]
                          if "=" in p)
                cur["events"].append({"kind": "CALL", "name": name, **kv})
            else:
                if parts[2] == "-":
                    kind = parts[3]
                    kv = dict(p.partition("=")[::2] for p in parts[4:])
                    cur["events"].append({"kind": kind, **kv})
                else:
                    cur["events"].append({"kind": "CALL", "name": parts[3]})
        elif line.startswith("WR "):
            _w, region, off, ln, *hexb = line.split()
            if region == "arena":
                b = bytes(int(h, 16) for h in hexb)
                cur["wr"][int(off)] = b[:int(ln)]
        elif line.startswith("GB "):
            _g, name, hexs = line.split(" ", 2)
            cur["gb"].append((name, hexs))
        elif line.startswith("GBERR "):
            cur["gb"].append(("GBERR:" + line.split()[1], ""))
        elif line.startswith("SETERR"):
            sym = line.split()[1] if len(line.split()) > 1 else ""
            pending_seterr.append(sym)
            seterr[last_va[0]] += 1
        if line.startswith("ROW "):
            last_va[0] = line.split()[1]
    for rec in rows.values():
        rec["seterr"] = seterr.get(rec["va"], 0)
    return rows


last_va = [None]

_VA_RE = re.compile(r"([0-9a-fA-F]{8})")


def call_key(name):
    """Reduce a canon mangled stub-call name to a callee identity key."""
    m = re.search(r"FUN_([0-9a-fA-F]{8})", name)
    if m:
        return "va:" + m.group(1).lower()
    head = name.split("@")[0]
    m = _VA_RE.search(head)
    if m and (head.startswith("??0") or head.startswith("??1")):
        return "va:" + m.group(1).lower()
    if name.startswith("??2"):
        m2 = re.match(r"\?\?2([A-Za-z0-9_]+)", name)
        return "opnew:" + m2.group(1) if m2 else "opnew"
    if name.startswith("??0"):
        m2 = re.match(r"\?\?0([A-Za-z0-9_]+)", name)
        return "ctor:" + m2.group(1) if m2 else "ctor"
    if name.startswith("??1"):
        m2 = re.match(r"\?\?1([A-Za-z0-9_]+)", name)
        return "dtor:" + m2.group(1) if m2 else "dtor"
    return head.lstrip("?")


def canon_events(rec):
    out = []
    for i, ev in enumerate(rec["events"]):
        name = ev.get("name", "")
        if "006195d0" in name.lower():
            fmt = rec.get("evstr", {}).get(i, "?")
            bits = (int(ev.get("a2", "0"), 16) << 32) | int(ev.get("a1", "0"), 16)
            out.append({"kind": "PRINT", "str": fmt, "value": "%016x" % bits})
        else:
            out.append({"kind": "CALL", "str": call_key(name)})
        for kind, nm in rec.get("evaux", {}).get(i, []):
            if kind == "STUBNAME":
                out.append({"kind": "ATEXIT", "str": nm})
    return out


def rust_events(rec):
    out = []
    for i, ev in enumerate(rec["events"]):
        if ev["kind"] == "PRINT":
            s = rec.get("evstr", {}).get(i, ev.get("key", ""))
            out.append({"kind": "PRINT", "str": s, "value": ev["value"]})
        elif ev["kind"] == "CALL":
            out.append({"kind": "CALL", "str": ev.get("key", "")})
        else:
            out.append({"kind": "OTHER", "str": str(ev)})
    return out


def hex_eq(a, b):
    ba = bytes.fromhex(a) if a else b""
    bb = bytes.fromhex(b) if b else b""
    n = min(len(ba), len(bb))
    if ba[:n] != bb[:n]:
        return False
    return all(x == 0 for x in ba[n:]) and all(x == 0 for x in bb[n:])


def ptr_class_canon(eax):
    v = int(eax, 16)
    if v == 0:
        return ("null", 0)
    if v >> 28 == 0xF:
        return ("fix", v & 0x0FFFFFFF)
    if v >> 28 == 0xE:
        return ("stub", v & 0x0FFFFFFF)
    if v >> 28 == 0xD:
        return ("img", v & 0xFFFFFFF)
    return ("raw", v)


def ptr_class_rust(eax):
    v = int(eax, 16)
    if v == 0xFFFFFFFF:
        return ("null", 0)
    if v < (4 << 20):
        return ("fix", v)
    if 3000000 <= v < 3100000:
        return ("local", v)
    return ("raw", v)


_VA_NAME_RE = re.compile(r"^(?:_?DAT_|g_)([0-9a-fA-F]{8})(?:_|$)")


def unique_va_global(va):
    """The image VA of the row's returned global, when the manifest
    globals list's VA-named entries all name one distinct VA (the
    same global may appear under g_ and _g_ spellings)."""
    gs = (MANIFEST.get(va) or {}).get("globals") or []
    vas = set()
    for g in gs:
        m = _VA_NAME_RE.match(g.get("name", ""))
        if m:
            vas.add(int(m.group(1), 16))
    return vas.pop() if len(vas) == 1 else None


def ptr_match(c, r, ctx=None):
    if int(c, 16) == 0 and int(r, 16) == 0:
        return True
    cc, cv = ptr_class_canon(c)
    rc, rv = ptr_class_rust(r)
    if cc == "null" and rc == "null":
        return True
    if cc == "fix" and rc == "fix":
        return cv == rv
    if cc == "raw" and rc == "raw":
        return cv == rv
    if cc == "img" and rc == "raw":
        if rv == 0x400000 + cv:
            return True
        # E3: VA-keyed image return
        if ctx and rv == unique_va_global(ctx["va"]):
            return True
    if cc == "raw" and rc == "local":
        return True
    # E2: null-derived offset (numeric equality, small value)
    if cc == "raw" and rc == "fix" and cv == rv and 0 < cv < 0x100000:
        return True
    # E3: stub-resident global returned by VA
    if cc == "stub" and rc == "raw" and ctx:
        if rv == unique_va_global(ctx["va"]):
            return True
    # E4: stub return backed by the same allocation event on both sides
    if cc == "stub" and rc == "local" and ctx:
        common = ctx["canon_keys"] & ctx["rust_keys"]
        if any(k.startswith(("opnew", "ctor:")) or k == ctx.get("alloc_va")
               for k in common):
            return True
    return False


def case_sets(path):
    out = {}
    cur = None
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("CASE "):
            cur = line.split()[1]
            out[cur] = {}
        elif line.startswith("SET ") and cur:
            _s, _k, sym, hexs = line.split(" ", 3)
            out[cur][sym] = bytes.fromhex(hexs)
    return out


def case_inits(path):
    """Per-case initial fixture: (fill byte, {offset: byte}) from the
    CASE header fill and SETFIX lines of a resolved case file."""
    out = {}
    cur = None
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("CASE "):
            toks = line.split()
            cur = toks[1]
            fill = int(toks[4], 16) if len(toks) > 4 else 0
            out[cur] = (fill, {})
        elif line.startswith("SETFIX ") and cur:
            _s, off, hexs = line.split(" ", 2)
            b = bytes.fromhex(hexs)
            for i, x in enumerate(b):
                out[cur][1][int(off) + i] = x
    return out


def base_symbol(sym):
    s = sym.lstrip("?")
    return s.split("@")[0]


INT_PRIMS = {"bool", "char", "signed char", "unsigned char", "short",
             "unsigned short", "int", "unsigned int", "long",
             "unsigned long", "long long", "unsigned long long",
             "int", "wchar_t"}


def method_ret_class(va):
    dd = (MANIFEST.get(va) or {}).get("driver_data") or {}
    ret = dd.get("ret")
    if ret is None:
        return "void"
    if isinstance(ret, list):
        if ret[0] == "prim":
            n = ret[1]
            if n in ("float",):
                return "f32"
            if n in ("double", "long double"):
                return "f64"
            if n == "void":
                return "void"
            return "int"
        if ret[0] in ("ptr", "ref"):
            return "ptr"
        if ret[0] == "struct":
            return "struct"
    return "other"


def compare_events(c, r, diffs):
    ce, re_ = canon_events(c), rust_events(r)
    if len(ce) != len(re_):
        diffs.append("EV-count canon=%d rust=%d" % (len(ce), len(re_)))
        return
    for a, b in zip(ce, re_):
        if a["kind"] != b["kind"]:
            diffs.append("EV-kind canon=%s rust=%s" % (a["kind"], b["kind"]))
        elif a["kind"] == "PRINT":
            if a["value"] != b["value"]:
                diffs.append("EV-value canon=%s rust=%s" % (a["value"], b["value"]))
            elif a["str"] != b["str"]:
                diffs.append("EV-string canon=%r rust=%r" % (a["str"], b["str"]))
        elif a["str"] != b["str"]:
            diffs.append("EV-call canon=%s rust=%s" % (a["str"], b["str"]))


def byte_map(wr):
    m = {}
    for off, b in wr.items():
        for i, x in enumerate(b):
            m[off + i] = x
    return m


def compare_wr(c, r, diffs, ctx):
    cm, rm = byte_map(c["wr"]), byte_map(r["wr"])
    if ctx["family"] != "method":
        if cm != rm:
            diffs.append("WR-arena canon-runs=%s rust-runs=%s"
                         % (sorted(c["wr"])[:6], sorted(r["wr"])[:6]))
            for off in sorted(set(cm) & set(rm)):
                if cm[off] != rm[off]:
                    lo = off & ~3
                    cv = bytes(cm.get(lo + i, 0) for i in range(4)).hex()
                    rv = bytes(rm.get(lo + i, 0) for i in range(4)).hex()
                    diffs.append("WR-bytes off=%d canon=%s rust=%s"
                                 % (off, cv, rv))
                    break
        return
    # method rows: final fixture state comparison (E6)
    init = ctx["init"]

    def initb(o):
        return init[1].get(o, init[0])

    offs = sorted(set(cm) | set(rm))
    differing = [o for o in offs
                 if cm.get(o, initb(o)) != rm.get(o, initb(o))]
    if not differing:
        return
    # pointer translation over aligned 4-byte groups of final values
    def final_val(m, lo):
        return int.from_bytes(
            bytes(m.get(lo + i, initb(lo + i)) for i in range(4)), "little")

    remaining = []
    groups = sorted({o & ~3 for o in differing})
    grouped = set()
    for lo in groups:
        cv, rv = final_val(cm, lo), final_val(rm, lo)
        ok = False
        if cv == 0 and rv == 0xFFFFFFFF:
            ok = True
        elif (ctx["arena_base"] is not None and rv < FIX_SIZE
              and cv - rv == ctx["arena_base"]):
            ok = True
        if ok:
            grouped.update(o for o in differing if (o & ~3) == lo)
    remaining = [o for o in differing if o not in grouped]
    if remaining:
        diffs.append("WR-arena canon-runs=%s rust-runs=%s"
                     % (sorted(c["wr"])[:6], sorted(r["wr"])[:6]))
        lo = remaining[0] & ~3
        diffs.append("WR-bytes off=%d canon=%s rust=%s"
                     % (remaining[0],
                        "%08x" % final_val(cm, lo),
                        "%08x" % final_val(rm, lo)))


def compare_gb(c, r, gbtab, sets, diffs):
    rust_gb = {}
    for name, hexs in r["gb"]:
        rust_gb[name] = hexs
    canon_gb = defaultdict(list)
    for name, hexs in c["gb"]:
        canon_gb[name].append(hexs)
    for ent in gbtab:
        name = ent["name"]
        if "unresolved" in ent:
            continue
        if name not in rust_gb:
            diffs.append("GB-missing-rust %s" % name)
            continue
        cands = canon_gb.get(name, [])
        if not cands:
            diffs.append("GB-missing-canon %s" % name)
            continue
        initial = sets.get(ent["sym"], b"").hex()
        differing = [h for h in cands if not hex_eq(h, initial)]
        if len(differing) == 1:
            eff = differing[0]
        elif len(differing) > 1:
            eff = next((h for h in differing if hex_eq(h, rust_gb[name])),
                       differing[0])
        else:
            eff = cands[0]
        if not hex_eq(eff, rust_gb[name]):
            diffs.append("GB %s canon=%s rust=%s" % (name, eff, rust_gb[name]))


def seterr_invalid(c, meta, sets):
    """E1: a SETERR symbol that the case SETs and the row uses."""
    if not c.get("seterr_syms"):
        return None
    used = {g.get("name") for g in meta.get("used_globals") or []}
    if not used:
        return None
    set_keys = {base_symbol(k) for k in (sets or {})}
    for sym in c["seterr_syms"]:
        if sym in used and sym in set_keys:
            return sym
    return None


def compare_case(va, c, r, meta, gbtab, sets, wr_ctx):
    diffs = []
    if c["reterr"]:
        return ["UNEXECUTED-canon-reterr"]
    if r is None:
        return ["UNEXECUTED-rust-missing"]
    if r.get("nogenerated"):
        return ["UNEXECUTED-rust-missing"]
    if r["reterr"]:
        return ["UNEXECUTED-rust-reterr"]
    if c.get("exc"):
        return ["CANON-EXC %s" % c["exc"]]
    bad = seterr_invalid(c, meta, sets)
    if bad:
        return ["CANON-SETERR %s" % bad]
    family = wr_ctx["family"]
    if family == "method":
        rc = method_ret_class(va)
    else:
        rc = meta["ret_class"]
    for field in ("f32", "f64"):
        if field in c["ret"] or field in r["ret"]:
            if c["ret"].get(field) != r["ret"].get(field):
                diffs.append("RET-%s canon=%s rust=%s"
                             % (field, c["ret"].get(field), r["ret"].get(field)))
    if meta.get("out64_args") or rc == "struct":
        cv, rv = c["ret"].get("out64"), r["ret"].get("out64")
        if cv != rv and not (cv is None and rv is None):
            if family == "method" or rc == "struct" or meta.get("out64_args"):
                if cv is None or rv is None:
                    diffs.append("RET-out64 canon=%s rust=%s" % (cv, rv))
                elif cv != rv:
                    diffs.append("RET-out64 canon=%s rust=%s" % (cv, rv))
    if family == "method":
        if rc == "int":
            ca = int(c["ret"].get("eax", "0"), 16)
            ra = int(r["ret"].get("eax", "0"), 16)
            if ca != ra:
                diffs.append("RET-eax canon=%08x rust=%08x" % (ca, ra))
        elif rc == "ptr":
            ca = int(c["ret"].get("eax", "0"), 16)
            ra = int(r["ret"].get("eax", "0"), 16)
            if ca != ra:
                diffs.append("RET-ptr canon=%08x rust=%08x" % (ca, ra))
    else:
        if rc in ("u32", "u16", "u8", "bool"):
            mask = {"u32": 0xFFFFFFFF, "u16": 0xFFFF,
                    "u8": 0xFF, "bool": 0xFF}[rc]
            ca = int(c["ret"].get("eax", "0"), 16) & mask
            ra = int(r["ret"].get("eax", "0"), 16) & mask
            if ca != ra:
                diffs.append("RET-eax canon=%08x rust=%08x" % (ca, ra))
        elif rc == "ptr":
            ctx = {"va": va,
                   "canon_keys": {e["str"] for e in canon_events(c)
                                  if e["kind"] == "CALL"},
                   "rust_keys": {e["str"] for e in rust_events(r)
                                 if e["kind"] == "CALL"}}
            if not ptr_match(c["ret"].get("eax", "0"),
                             r["ret"].get("eax", "0"), ctx):
                diffs.append("RET-ptr canon=%s(%s) rust=%s(%s)"
                             % (c["ret"].get("eax"),
                                ptr_class_canon(c["ret"].get("eax", "0")),
                                r["ret"].get("eax"),
                                ptr_class_rust(r["ret"].get("eax", "0"))))
    compare_events(c, r, diffs)
    compare_wr(c, r, diffs, wr_ctx)
    compare_gb(c, r, gbtab, sets, diffs)
    return diffs


def estimate_arena_bases(canon, rust):
    """Per canon results file: the mode of (canon WR value - rust WR
    value) over aligned 4-byte groups written by both sides, where the
    rust value is a fixture offset and the canon value a raw address.
    Accepted with >=2 votes and >=80% share, else None."""
    votes = defaultdict(Counter)
    for va, crow in canon.items():
        src = crow.get("src")
        rrow = rust.get(va, {}).get("cases", {})
        for cid, c in crow["cases"].items():
            r = rrow.get(cid)
            if r is None:
                continue
            cm, rm = byte_map(c["wr"]), byte_map(r["wr"])
            for lo in set(cm) & set(rm):
                if lo % 4:
                    continue
                if all(lo + i in cm for i in range(4)) and \
                        all(lo + i in rm for i in range(4)):
                    cv = int.from_bytes(bytes(cm[lo + i] for i in range(4)),
                                        "little")
                    rv = int.from_bytes(bytes(rm[lo + i] for i in range(4)),
                                        "little")
                    if cv != rv and rv < FIX_SIZE and cv >= 0x1000000:
                        votes[src][cv - rv] += 1
    bases = {}
    for src, cnt in votes.items():
        total = sum(cnt.values())
        base, n = cnt.most_common(1)[0]
        bases[src] = base if (n >= 2 and n >= 0.8 * total) else None
    return bases


def main():
    results_dir = sys.argv[1]
    canon = {}
    for path in sorted(glob.glob(os.path.join(results_dir,
                                              "results_canon_*.txt"))):
        tag = os.path.basename(path)
        for va, rec in parse_results(path, "canon", tag).items():
            canon.setdefault(va, rec)
    rust = parse_results(os.path.join(results_dir, "results_rust.txt"),
                         "rust")
    bases = estimate_arena_bases(canon, rust)
    sets = {}
    inits = {}
    for d in ("cases_resolved", "cases_m_resolved"):
        for path in sorted(glob.glob(os.path.join(HERE, d, "*.cases.txt"))):
            sets.update(case_sets(path))
            inits.update(case_inits(path))
    verdicts = {}
    for va, meta in META.items():
        ncases = meta["n_cases"]
        family = "method" if meta.get("kind") in ("method", "ctor", "dtor") \
            else "free"
        pref = "m" if family == "method" else ""
        row_diffs = Counter()
        case_details = {}
        nunexec = 0
        ncanon_exc = 0
        nseterr = 0
        crow = canon.get(va, {}).get("cases", {})
        rrow = rust.get(va, {}).get("cases", {})
        src = canon.get(va, {}).get("src")
        for ci in range(1, ncases + 1):
            if pref:
                cid = "m%s_%02d" % (va, ci)
            else:
                cid = "%s_%d" % (va, ci - 1)
            c = crow.get(cid)
            if c is None:
                nunexec += 1
                case_details[cid] = ["UNEXECUTED-canon-missing"]
                continue
            wr_ctx = {"family": family,
                      "init": inits.get(cid, (0, {})),
                      "arena_base": bases.get(src)}
            d = compare_case(va, c, rrow.get(cid), meta, GBT.get(va, []),
                             sets.get(cid, {}), wr_ctx)
            if d and d[0].startswith("UNEXECUTED"):
                nunexec += 1
            if d and d[0].startswith("CANON-EXC"):
                ncanon_exc += 1
            if d and d[0].startswith("CANON-SETERR"):
                nseterr += 1
            for x in d:
                row_diffs[x.split(" ")[0]] += 1
            if d:
                case_details[cid] = d
        real_dims = {k: v for k, v in row_diffs.items()
                     if k not in ("CANON-EXC", "CANON-SETERR")}
        comparable = ncases - nunexec - ncanon_exc - nseterr
        if nunexec == ncases:
            verdict = "UNEXECUTED"
        elif real_dims:
            verdict = "DIFF"
        elif nseterr and comparable == 0:
            verdict = "UNEXECUTED"
        elif nseterr:
            verdict = "SETERR-ONLY"
        elif ncanon_exc:
            verdict = "EXC-ONLY"
        else:
            verdict = "PASS"
        seterr = canon.get(va, {}).get("seterr", 0)
        verdicts[va] = {"va": va, "unit": meta["unit"], "gt": meta["gt"],
                        "kind": meta.get("kind", "free"),
                        "verdict": verdict, "n_cases": ncases,
                        "n_unexecuted": nunexec, "n_canon_exc": ncanon_exc,
                        "n_seterr": nseterr,
                        "seterr": seterr,
                        "diff_dims": dict(row_diffs),
                        "constructs": meta["constructs"],
                        "ret_class": meta["ret_class"],
                        "cases": case_details}
    with open(os.path.join(HERE, "verdicts_ext.jsonl"), "w") as f:
        for va in sorted(verdicts):
            f.write(json.dumps(verdicts[va], ensure_ascii=False) + "\n")
    agg = Counter(v["verdict"] for v in verdicts.values())
    print("rows:", dict(agg))
    dims = Counter()
    for v in verdicts.values():
        for d in v["diff_dims"]:
            dims[d] += 1
    print("diff dimensions (rows):", dict(dims))
    print("arena bases:", {k: (hex(v) if v else None)
                           for k, v in bases.items() if v})


if __name__ == "__main__":
    main()

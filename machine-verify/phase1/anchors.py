#!/usr/bin/env python3
"""Anchor extraction for the Phase-1 location pilot.

An anchor is a high-distinctiveness feature of a canon function, extracted
from the ledger canon_trace, that can be searched for in the Rust corpus:

  float   - floating-point constant, keyed by its exact bit pattern
            (f32 bits when the canon value is an f32 widened to f64,
            otherwise f64 bits)
  int     - integer constant / mask, keyed by value
  string  - string literal appearing in the canon trace
  global  - DAT_xxxxxxxx / g_xxxxxxxx global address referenced by the trace
  call    - named (non-opaque) callee, keyed by squashed lowercase name

Each anchor carries a set of textual spellings for the ripgrep candidate
search (the Rust side may write the same value in many forms), plus a
canon-corpus document frequency (over all 81,427 ledger traces) used as a
distinctiveness weight.  Verification is always by value, never by text.
"""
import re
import struct
import sys
import os
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import engine  # noqa: E402

# ------------------------------------------------------------------ floats

def f32_bits(v: float) -> int:
    return struct.unpack("<I", struct.pack("<f", v))[0]


def f64_bits(v: float) -> int:
    return struct.unpack("<Q", struct.pack("<d", v))[0]


def float_key(v: float):
    """Bit-exact key for a canon float constant."""
    if v == engine.f32key(v):
        return ("f32", f32_bits(v))
    return ("f64", f64_bits(v))


def _shortest_f32(v: float) -> str:
    target = f32_bits(v)
    for p in range(1, 11):
        s = format(v, f".{p}g")
        try:
            if f32_bits(float(s)) == target:
                return s
        except (ValueError, OverflowError):
            continue
    return repr(v)


def _sci_variants(s: str):
    """'1e-3' <-> '1.0e-3' style variants."""
    out = set()
    m = re.fullmatch(r"(-?\d+)(?:\.(\d+))?[eE]([+-]?\d+)", s)
    if m:
        mant_i, mant_f, exp = m.group(1), m.group(2) or "", int(m.group(3))
        out.add(f"{mant_i}e{exp}")
        out.add(f"{mant_i}.{mant_f or '0'}e{exp}")
    return out


def float_spellings(v: float, canon_token: str):
    sp = set()
    kind, bits = float_key(v)
    if kind == "f32":
        short = _shortest_f32(v)
        sp.add(short)
        sp.add(short + "f32")  # 0.001f32 suffix form (word-boundary safe)
        sp.add(short + "f64")
        sp.add(format(v, ".9g"))
        sp.add("0x%08x" % bits)
        sp.add("0x%08X" % bits)
        sp.add(str(bits))  # from_bits(1065353216) style
    else:
        sp.add(repr(v))
        sp.add(format(v, ".17g"))
    if canon_token:
        sp.add(canon_token.lstrip("+"))
    for s in list(sp):
        sp |= _sci_variants(s)
        # plain-decimal expansion of scientific notation
        if "e" in s or "E" in s:
            try:
                sp.add(("%f" % float(s)).rstrip("0").rstrip("."))
            except ValueError:
                pass
    return {s for s in sp if s and len(s) >= 3}


# ------------------------------------------------------------------ ints

def int_spellings(v: int):
    sp = set()
    sp.add(str(v))
    if v > 2 ** 31:
        sp.add(str(v - 2 ** 32))
    if v < 0:
        sp.add(str(v + 2 ** 32))
    if abs(v) >= 0x10:
        h = "%x" % abs(v)
        sp.add(("0x" if v >= 0 else "-0x") + h)
        sp.add(("0x" if v >= 0 else "-0x") + h.upper())
        if len(h) >= 5:  # underscore grouping, Rust style: 0x8000_8000
            grp = "_".join(h[max(0, i - 4):i] for i in range(len(h), 0, -4)
                           if h[max(0, i - 4):i])
            # build from the right in 4s
            parts = []
            t = h
            while t:
                parts.append(t[-4:])
                t = t[:-4]
            sp.add("0x" + "_".join(reversed(parts)))
        if abs(v) < 2 ** 32:
            sp.add("0x%08x" % abs(v))
    return {s for s in sp if len(s) >= 3}


# ------------------------------------------------------------------ strings

STR_RE = re.compile(r'"([^"\\]{4,80})"')


JUNK_STR = (";", "FUN_", "CALL", "IF(", "ASN", "->", "RET ", "STMT")


def string_anchors(trace: str):
    out = []
    for m in STR_RE.finditer(trace or ""):
        s = m.group(1)
        if not any(c.isalpha() for c in s):
            continue
        # canon traces are statement lists; a "string" spanning statements
        # is a quoting artifact, not a literal
        if any(j in s for j in JUNK_STR):
            continue
        out.append(s)
    return out


# ------------------------------------------------------------------ globals

GLOB_RE = re.compile(r"\b(?:DAT|g)_([0-9a-fA-F]{8})\b")


def global_anchors(trace: str):
    return [int(m.group(1), 16) for m in GLOB_RE.finditer(trace or "")]


def global_spellings(addr: int):
    return {"0x%08x" % addr, "0x%08X" % addr, "%08x" % addr,
            "DAT_%08x" % addr, "g_%08x" % addr}


# ------------------------------------------------------------------ calls

CALLNAME_RE = re.compile(r"(?:->|::|\.)\s*([A-Za-z_][A-Za-z0-9_]*)\s*\(")
CALLTAG_RE = re.compile(r"CALL\s+(?:[^\s(]*?)([A-Za-z_][A-Za-z0-9_]*)\s*\(")


def _snake(name: str) -> str:
    s = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name)
    s = re.sub(r"(?<=[A-Z])(?=[A-Z][a-z])", "_", s)
    return s.lower()


def squash(name: str) -> str:
    return name.replace("_", "").lower()


def call_anchors(trace: str):
    """Named callees mentioned anywhere in the trace (method calls and
    CALL-tagged statements), excluding opaque FUN_/DAT_ names."""
    names = set()
    for m in CALLNAME_RE.finditer(trace or ""):
        names.add(m.group(1))
    for m in CALLTAG_RE.finditer(trace or ""):
        names.add(m.group(1))
    out = {}
    for n in names:
        if re.fullmatch(r"(FUN|DAT|UNK|SUB)_[0-9a-fA-Fx]+", n):
            continue
        if len(n) < 5:
            continue
        out[squash(n)] = n
    return out  # squashed key -> original name


def call_spellings(orig: str):
    return {orig, _snake(orig), squash(orig)}


# ------------------------------------------------------------------ per-row

NUMTOK_RE = re.compile(r"""
    (?<![\w.])
    -?
    (?:
        0x[0-9a-fA-F_]+
      | \d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?
    )
    (?![\w])
""", re.VERBOSE)

NOISE_FLOATS = {0.0, 1.0, -1.0, 0.5, -0.5, 2.0, -2.0}
NOISE_INTS = {0, 1, -1, 2, -2, 3, 4, 8, 16, 32, 64, 100, 255, 256}


def row_anchors(trace: str):
    """Extract all anchors of one canon trace.
    Returns dict: key -> {'cls':..., 'spellings':set, 'raw':...}
    key forms: ('f32', bits) ('f64', bits) ('i', v) ('s', str)
               ('g', addr) ('c', squashed_name)
    """
    out = {}
    trace = trace or ""
    for m in NUMTOK_RE.finditer(trace):
        tok = m.group(0)
        t = tok.replace("_", "")
        try:
            if t.lower().lstrip("-").startswith("0x"):
                v = int(t, 16)
                if abs(v) >= 0x10 and v not in NOISE_INTS:
                    out[("i", v)] = {"cls": "int",
                                     "spellings": int_spellings(v),
                                     "raw": tok}
                continue
            if any(c in t for c in ".eE") and not t.lstrip("-").isdigit():
                v = float(t)
                if v in NOISE_FLOATS:
                    continue
                k = float_key(v)
                out[k] = {"cls": "float", "spellings": float_spellings(v, tok),
                          "raw": tok}
            else:
                v = int(t)
                if abs(v) >= 0x10 and v not in NOISE_INTS:
                    out[("i", v)] = {"cls": "int",
                                     "spellings": int_spellings(v),
                                     "raw": tok}
        except ValueError:
            continue
    for s in string_anchors(trace):
        out[("s", s)] = {"cls": "string", "spellings": {s}, "raw": s}
    for a in global_anchors(trace):
        out[("g", a)] = {"cls": "global", "spellings": global_spellings(a),
                         "raw": "0x%08x" % a}
    for sq, orig in call_anchors(trace).items():
        out[("c", sq)] = {"cls": "call", "spellings": call_spellings(orig),
                          "raw": orig}
    return out


# ------------------------------------------------------------------ corpus df

def corpus_df(dataset_rows):
    """Document frequency of every anchor key over all ledger traces."""
    df = Counter()
    for r in dataset_rows:
        for k in row_anchors(r.get("canon_trace") or ""):
            df[k] += 1
    return df


def key_str(k):
    if k[0] in ("f32", "f64"):
        return f"{k[0]}:0x{k[1]:x}"
    if k[0] == "i":
        return f"i:{k[1]}"
    if k[0] == "g":
        return f"g:0x{k[1]:08x}"
    return f"{k[0]}:{k[1]}"

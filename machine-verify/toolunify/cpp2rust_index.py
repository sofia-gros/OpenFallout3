#!/usr/bin/env python3
"""Cpp2Rust side of the unified tool: row index + function extraction.

The index is gen7-prod's full-population attribution
(gen7/prod/full/row_results.jsonl): a row counts as Cpp2Rust-generated
iff its stage is "ok" there -- the emitted form of its function exists
in the shim-applied unit output and the function's line range was
error-free under gen7's rustc check (the CALIB-GEN yardstick).

Extraction pulls one function item out of a unit output file
(rs_shim/ preferred, rs/ otherwise -- the same preference gen7's
attribution used), restoring the item's attribute lines and, for
methods, the enclosing impl header so the item keeps its context.
"""
import json, os, re

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
FULL = os.path.join(BASE, "gen7", "prod", "full")
ROW_RESULTS = os.path.join(FULL, "row_results.jsonl")
RS_SHIM = os.path.join(FULL, "rs_shim")
RS_RAW = os.path.join(FULL, "rs")

_index = None


def load_index():
    global _index
    if _index is None:
        _index = {}
        for line in open(ROW_RESULTS):
            r = json.loads(line)
            _index[r["va"].lower()] = r
    return _index


def unit_output_path(rs_name):
    """Shim-applied output if present, else the raw output (gen7's
    attribution used the same preference)."""
    p = os.path.join(RS_SHIM, rs_name)
    if os.path.exists(p):
        return p, "rs_shim"
    p = os.path.join(RS_RAW, rs_name)
    if os.path.exists(p):
        return p, "rs"
    return None, None


FN_RE = re.compile(
    r"^(\s*)(pub\s+)?(unsafe\s+)?(const\s+)?(async\s+)?fn\s+"
    r"([A-Za-z_][\w]*)\s*[(<]")
IMPL_RE = re.compile(r"^\s*(pub\s+)?(unsafe\s+)?impl\b(.*)$")
ATTR_RE = re.compile(r"^\s*#\[")


def _strip_code(line, state):
    """Remove string/char/comment content from one line for brace
    counting. `state` carries block-comment state across lines.
    Returns the code-only text. Char literals vs lifetimes: a quote
    followed by a single char and a closing quote is a char; anything
    else starting with ' is treated as a lifetime and kept (it holds
    no braces)."""
    out = []
    i = 0
    n = len(line)
    while i < n:
        if state.get("block"):
            j = line.find("*/", i)
            if j < 0:
                return "".join(out)
            state["block"] = False
            i = j + 2
            continue
        c = line[i]
        if c == "/" and i + 1 < n and line[i + 1] == "/":
            break
        if c == "/" and i + 1 < n and line[i + 1] == "*":
            state["block"] = True
            i += 2
            continue
        if c == '"':
            i += 1
            while i < n:
                if line[i] == "\\":
                    i += 2
                    continue
                if line[i] == '"':
                    i += 1
                    break
                i += 1
            continue
        if c == "'":
            # char literal: '<c>' or '\<c>' with a closing quote nearby
            m = re.match(r"'(\\.|[^\\'])'", line[i:])
            if m:
                i += len(m.group(0))
                continue
            out.append(c)  # lifetime tick: no brace content
            i += 1
            continue
        out.append(c)
        i += 1
    return "".join(out)


def _scan(lines):
    """Yield per-line brace depth (after the line) with strings and
    comments stripped, plus the stack of enclosing item headers."""
    depths = []
    state = {}
    depth = 0
    for ln in lines:
        code = _strip_code(ln, state)
        depth += code.count("{") - code.count("}")
        depths.append(depth)
    return depths


def extract_fn(text, fn_name):
    """Extract one function item from a Cpp2Rust unit output.

    Returns dict(item, start_line, end_line, impl_header) or None.
    Line numbers are 1-based, matching gen7's fn_ranges convention
    (range of the fn item itself, without attributes)."""
    lines = text.splitlines()
    depths = _scan(lines)
    cand = None
    for i, ln in enumerate(lines):
        m = FN_RE.match(ln)
        if m and m.group(6) == fn_name:
            cand = i
            break
    if cand is None:
        return None
    # The definition's opening brace: first line >= cand whose code
    # raises the depth; the item ends when depth returns to the level
    # just before that brace. A ';' before any '{' means a trait
    # declaration without a body -- not a definition.
    base_depth = depths[cand - 1] if cand > 0 else 0
    state = {}
    end = None
    started = False
    for j in range(cand, len(lines)):
        code = _strip_code(lines[j], state)
        if not started:
            if "{" in code:
                started = True
            elif ";" in code:
                return None
        if started and depths[j] <= base_depth:
            end = j
            break
    if end is None:
        return None
    # Item start: pull in immediately preceding attribute lines.
    start = cand
    while start > 0 and ATTR_RE.match(lines[start - 1]):
        start -= 1
    # Enclosing impl: the nearest unmatched item header above the fn
    # whose block opens before the fn and closes after it.
    impl_header = None
    depth_before = depths[start - 1] if start > 0 else 0
    if depth_before > 0:
        # walk up to find a header line at depth_before-1 that is an
        # impl opener
        d = depth_before
        k = start - 1
        while k >= 0:
            dk = depths[k - 1] if k > 0 else 0
            if dk < d:
                m = IMPL_RE.match(lines[k])
                if m and "{" in _strip_code(lines[k], {}):
                    impl_header = lines[k].strip()
                    break
                d = dk
                if d <= 0:
                    break
            k -= 1
    item = "\n".join(lines[start:end + 1]) + "\n"
    return {"item": item, "start_line": cand + 1, "end_line": end + 1,
            "impl_header": impl_header}


def adapt_module(va, unit, rec, extracted, src_kind):
    """Wrap an extracted Cpp2Rust item as a unified-tool module (gen8
    layout: one file per row) with the shared provenance header."""
    hdr = (
        "// toolunify module\n"
        "// va: %s\n"
        "// unit: %s\n"
        "// engine: cpp2rust-fallback\n"
        "// source: gen7/prod/full/%s/%s fn %s (lines %d-%d)\n"
        "// calibration: PENDING -- the cpp2rust route is not covered "
        "by the gen8\n"
        "//   calibration (CALIB-TL); it requires separate calibration "
        "before its\n"
        "//   rows can be counted as implemented.\n"
        "// form: item extracted from the shim-applied Cpp2Rust unit "
        "output\n"
        "//   (unsafe model). The unit's type definitions and shim "
        "items remain\n"
        "//   in the source file; this module is the per-row view.\n"
        "// note: shim items in the source unit are scaffolding "
        "(unreachable!()\n"
        "//   stubs, per-unit zero-initialised globals), not "
        "implementations.\n"
        "//   Substituting real entities goes through the indexes "
        "(gen7/prod/\n"
        "//   full/harvest.json and row_results.jsonl), never by "
        "linking the\n"
        "//   shimmed unit as-is.\n"
        % (va, unit, src_kind, rec["rs"], rec["fn"],
           extracted["start_line"], extracted["end_line"]))
    body = extracted["item"]
    if extracted["impl_header"]:
        hdr_impl = extracted["impl_header"]
        if not hdr_impl.endswith("{"):
            hdr_impl += " {"
        body = (hdr_impl + "\n" + body + "}\n")
    return hdr + body


def fallback(va):
    """Look up a row in the Cpp2Rust index and, if it is generated
    there, extract and adapt its module. Returns (module_text, info)
    or (None, info)."""
    idx = load_index()
    rec = idx.get(va.lower())
    if rec is None:
        return None, {"cpp_stage": "absent"}
    info = {"cpp_stage": rec["stage"], "cpp_reason": rec.get("reason"),
            "cpp_fn": rec.get("fn"), "cpp_rs": rec.get("rs"),
            "cpp_strict_ok": rec.get("strict_ok")}
    if rec["stage"] != "ok":
        return None, info
    path, kind = unit_output_path(rec["rs"])
    if path is None:
        info["cpp_note"] = "unit output file missing"
        return None, info
    text = open(path, encoding="utf-8", errors="replace").read()
    ext = extract_fn(text, rec["fn"])
    if ext is None:
        info["cpp_note"] = "fn item not extractable from unit output"
        return None, info
    info["cpp_src_kind"] = kind
    info["cpp_lines"] = [ext["start_line"], ext["end_line"]]
    info["cpp_impl"] = ext["impl_header"]
    return adapt_module(va, rec["unit"], rec, ext, kind), info

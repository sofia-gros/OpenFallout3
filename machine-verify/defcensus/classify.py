#!/usr/bin/env python3
"""Automatic existence classification for all 762,408 declarations.

Classes (task definition):
  confirmed  definition located in the canon definition indexes
  generated  definition confirmed to arise from template / macro /
             inline expansion
  external   definition sits at an external boundary (DLL import)
  absent     no definition exists inside the closed canon range,
             backed by exhaustive negative evidence
  unresolved anything that cannot be decided with the available
             evidence (kept unresolved by design: an unprovable
             absence is never recorded as absence)

Evidence sources (all read-only):
  typedb/decl_methods.jsonl  the population + name-join result
  typedb/defs_parsed.jsonl   parsed struct texts (owner -> method ->
                             sigs with body flags, tparams flag)
  typedb/functions.jsonl     VA-keyed definition census
  typedb/methods.jsonl       member definitions (owner-name matched)
  typedb/types.jsonl         declaration-side identities (body flag)
  oracle/defscan.json        definition sites over all canon units
  oracle/markers.json        VA markers in the canon text
  exports/imports.tsv        the original exe's DLL import table
  raw guard index            an independent, deliberately simple
                             re-scan of the canon text (f3_decomp
                             src+include) for definition-shaped
                             occurrences; used ONLY as a safety net
                             for the absent class (a hit there can
                             only push a row OUT of absent)

Classification is ordered; the first matching rule wins and the
subtype records which rule fired.  Every row keeps its evidence
flags so the decision is auditable.
"""
import json
import os
import re
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
ROOT = os.path.dirname(MV)
TYPEDB = os.path.join(MV, "typedb")
CANON = os.path.join(ROOT, "f3_decomp")
WORK = os.path.join(HERE, "work")
os.makedirs(WORK, exist_ok=True)

FUN_VA_RE = re.compile(r"^FUN_([0-9a-fA-F]{8})$")


def jsonl(path):
    with open(path) as f:
        for line in f:
            yield json.loads(line)


# ---------------------------------------------------------------- raw
# guard index over the canon text.  Two deliberately simple patterns:
#   A: qualified definition  Owner::name(  / Owner::~name( /
#      Owner::operator...( 
#   B: name(...) [const] {   -- free or in-class definition shape
# Keywords and control words are excluded from B.  The index is an
# over-approximation of "a definition-shaped occurrence exists"; it
# is only ever used to keep rows out of the absent class.
_KEYWORDS = {
    "if", "for", "while", "switch", "return", "sizeof", "catch",
    "struct", "class", "union", "enum", "typedef", "template",
    "else", "do", "case", "static_assert", "reinterpret_cast",
    "static_cast", "const_cast", "dynamic_cast",
}
_RE_QUAL = re.compile(
    r"([A-Za-z_]\w*)::(~?[A-Za-z_]\w*|operator\s*[^\s(]{1,3})\s*\(")
_RE_BODY = re.compile(
    r"(~?[A-Za-z_]\w*|operator\s*[^\s(]{1,3})\s*\([^;{}()]*\)"
    r"\s*(?:const\s*)?\{")


def build_raw_guard():
    raw_names = set()
    raw_qual = set()
    nfiles = 0
    for sub in ("src", "include"):
        base = os.path.join(CANON, sub)
        for dirpath, _dirs, files in os.walk(base):
            for fn in files:
                if not fn.endswith((".cpp", ".h", ".hpp", ".inl")):
                    continue
                nfiles += 1
                try:
                    text = open(os.path.join(dirpath, fn),
                                encoding="utf-8",
                                errors="replace").read()
                except OSError:
                    continue
                for m in _RE_QUAL.finditer(text):
                    raw_qual.add((m.group(1), m.group(2)))
                    raw_names.add(m.group(2))
                for m in _RE_BODY.finditer(text):
                    name = m.group(1)
                    if name in _KEYWORDS or name.startswith("~") \
                            and name[1:] in _KEYWORDS:
                        continue
                    raw_names.add(name)
    return raw_names, raw_qual, nfiles


def main():
    print("building raw guard index ...", flush=True)
    raw_names, raw_qual, nfiles = build_raw_guard()
    print(f"  files={nfiles} raw_def_names={len(raw_names)} "
          f"raw_qualified={len(raw_qual)}", flush=True)

    print("loading defscan / markers / imports ...", flush=True)
    defscan = json.load(open(os.path.join(MV, "oracle",
                                          "defscan.json")))
    markers = json.load(open(os.path.join(MV, "oracle",
                                          "markers.json")))
    imports = set()
    with open(os.path.join(ROOT, "exports", "imports.tsv")) as f:
        header = f.readline()
        for line in f:
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 2:
                imports.add(parts[1])
    print(f"  defscan names={len(defscan)} markers={len(markers)} "
          f"imports={len(imports)}", flush=True)

    print("loading definition census (functions + methods) ...",
          flush=True)
    census_names = set()          # any def with this name
    census_owner = set()          # (owner_name, name) def exists
    census_vas = set()            # VAs with a definition
    for r in jsonl(os.path.join(TYPEDB, "functions.jsonl")):
        if r.get("name"):
            census_names.add(r["name"])
            if r.get("owner"):
                census_owner.add((r["owner"], r["name"]))
        if r.get("va"):
            census_vas.add(r["va"].lower())
    for r in jsonl(os.path.join(TYPEDB, "methods.jsonl")):
        if r.get("name"):
            census_names.add(r["name"])
            if r.get("owner_name"):
                census_owner.add((r["owner_name"], r["name"]))
        if r.get("va"):
            census_vas.add(r["va"].lower())
    print(f"  census names={len(census_names)} "
          f"owner pairs={len(census_owner)} vas={len(census_vas)}",
          flush=True)

    print("loading parsed definitions (defs_parsed) ...", flush=True)
    parsed_body_owner = set()     # (owner, method) with a body
    parsed_body_owner_tmpl = set()  # same, from a template text
    parsed_body_any = set()       # method names with a body anywhere
    for r in jsonl(os.path.join(TYPEDB, "defs_parsed.jsonl")):
        owner = r.get("name")
        tmpl = bool(r.get("tparams"))
        for mname, sigs in (r.get("methods") or {}).items():
            if any(s.get("body") for s in sigs):
                parsed_body_any.add(mname)
                if owner:
                    parsed_body_owner.add((owner, mname))
                    if tmpl:
                        parsed_body_owner_tmpl.add((owner, mname))
    print(f"  parsed body owner pairs={len(parsed_body_owner)} "
          f"(template {len(parsed_body_owner_tmpl)}) "
          f"any={len(parsed_body_any)}", flush=True)

    print("loading declaration identities (types) ...", flush=True)
    body_decl = set()             # (identity, method) body in decl
    ident_known = set()
    for t in jsonl(os.path.join(TYPEDB, "types.jsonl")):
        ident_known.add(t["id"])
        for mname, info in (t.get("methods") or {}).items():
            if info.get("body"):
                body_decl.add((t["id"], mname))
    print(f"  identities={len(ident_known)} body_decl={len(body_decl)}",
          flush=True)

    print("classifying ...", flush=True)
    counts = Counter()
    subtypes = Counter()
    reasons = Counter()
    out = open(os.path.join(WORK, "classified.jsonl"), "w")
    n = 0
    for d in jsonl(os.path.join(TYPEDB, "decl_methods.jsonl")):
        n += 1
        ident = d["identity"]
        owner = d["owner_name"]
        method = d["method"]
        is_ctor = (method == owner)
        is_dtor = (method == "~" + (owner or ""))
        fm = FUN_VA_RE.match(method or "")
        va = fm.group(1).lower() if fm else None

        sites = defscan.get(method) or []
        # defscan evidence is unusable for ctor/dtor: the name is the
        # class name, so sites describe the struct itself.
        if is_ctor or is_dtor:
            ds_any = False
            ds_owner = False
        else:
            ds_any = bool(sites)
            ds_owner = any(s.get("owner") == owner for s in sites)
        ev = {
            "join": bool(d.get("def_vas")),
            "parsed_owner": (owner, method) in parsed_body_owner,
            "parsed_tmpl": (owner, method) in parsed_body_owner_tmpl,
            "parsed_any": method in parsed_body_any,
            "defscan_owner": ds_owner,
            "defscan_any": ds_any,
            "census_owner": (owner, method) in census_owner,
            "census_any": method in census_names,
            "body_decl": (ident, method) in body_decl,
            "va_census": bool(va) and va in census_vas,
            "marker_name": False,
            "marker_hit": False,
            "import": method in imports,
            "raw_name": method in raw_names,
            "raw_qual": (owner, method) in raw_qual,
            "ident_known": ident in ident_known,
        }
        if va:
            msites = markers.get(va) or []
            ev["marker_hit"] = bool(msites)
            ev["marker_name"] = any(s.get("name") == method
                                    for s in msites)

        cls = None
        sub = None
        if ev["join"]:
            cls, sub = "confirmed", "join"
        elif ev["parsed_tmpl"]:
            cls, sub = "generated", "template"
        elif ev["parsed_owner"]:
            cls, sub = "confirmed", "parsed"
        elif ev["defscan_owner"]:
            cls, sub = "confirmed", "defscan"
        elif ev["census_owner"]:
            cls, sub = "confirmed", "census"
        elif ev["body_decl"]:
            cls, sub = "generated", "inline"
        elif ev["va_census"]:
            cls, sub = "confirmed", "va"
        elif ev["import"] and not (ev["defscan_any"]
                                   or ev["census_any"]
                                   or ev["parsed_any"]
                                   or ev["raw_name"]):
            cls, sub = "external", "import"
        else:
            no_evidence = not (
                ev["defscan_any"] or ev["census_any"]
                or ev["parsed_any"] or ev["marker_name"]
                or ev["marker_hit"] or ev["raw_name"]
                or ev["raw_qual"])
            opaque = (
                method.startswith("operator")
                or any(c in method for c in " <>*&,")
                or len(method) <= 2)
            if no_evidence and not opaque and ev["ident_known"]:
                cls, sub = "absent", "no-trace"
            else:
                cls, sub = "unresolved", None
                if not ev["ident_known"]:
                    reasons["identity-not-in-types"] += 1
                elif not no_evidence:
                    if ev["defscan_any"] or ev["census_any"] \
                            or ev["parsed_any"]:
                        reasons["exists-unlinked"] += 1
                    elif ev["marker_hit"]:
                        reasons["fun-marker-only"] += 1
                    elif ev["raw_name"] or ev["raw_qual"]:
                        reasons["raw-text-only"] += 1
                    else:
                        reasons["other-evidence"] += 1
                else:
                    reasons["opaque-name"] += 1
        counts[cls] += 1
        subtypes[(cls, sub)] += 1
        out.write(json.dumps(
            {"identity": ident, "owner_name": owner,
             "method": method, "class": cls, "subtype": sub,
             "evidence": ev}, ensure_ascii=False) + "\n")
    out.close()
    summary = {
        "population": n,
        "counts": dict(counts),
        "subtypes": {f"{k[0]}/{k[1]}": v
                     for k, v in sorted(subtypes.items())},
        "unresolved_reasons": dict(reasons),
        "raw_guard": {"files": nfiles,
                      "raw_def_names": len(raw_names),
                      "raw_qualified": len(raw_qual)},
    }
    with open(os.path.join(WORK, "summary.json"), "w") as f:
        json.dump(summary, f, indent=1, ensure_ascii=False)
    print(json.dumps(summary, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Adapter generator for judged main-tree implementations.

For every insertable implementation (data/insertions/<va>.rs, produced by
tools/extract_insertions.py from the main tree) this tool parses the port
function signature and the decoded canon signature (data/canon_functions.tsv)
and classifies the difference precisely. An adapter (a forwarder with the
canon slot signature whose body calls the port implementation) is generated
only where the conversion is purely mechanical: the signatures already agree
after the `this` adjustment. Everything else is counted with a reason code;
no semantic conversion is invented.

Outputs (auto/):
  adapter_report.tsv   per-VA classification, generatable flag, reason
  adapters/adapters.rs forwarders for generatable VAs (call crate::impls)
  adapters/impls.rs    port signatures with placeholder bodies, so the
                       generated adapters can be type-checked standalone
Canon addresses appear only as hex literals/comments; no decompiler
identifiers are emitted.
"""
import csv, os, re, sys, collections

BASE = "/home/hatch/workspace/openfallout3/machine-verify/wiring"
OUT = f"{BASE}/auto"

def norm_ty(t):
    return re.sub(r"\s+", "", t or "")

def split_top(s):
    parts, depth, cur = [], 0, ""
    i = 0
    while i < len(s):
        ch = s[i]
        if ch == "-" and i + 1 < len(s) and s[i + 1] == ">":
            cur += "->"; i += 2; continue
        if ch in "(<[{": depth += 1
        elif ch in ")>]}": depth -= 1
        if ch == "," and depth == 0:
            parts.append(cur); cur = ""
        else:
            cur += ch
        i += 1
    if cur.strip(): parts.append(cur)
    return [p.strip() for p in parts if p.strip()]

SELF_FORMS = {"self", "&self", "&mutself", "mutself"}

def parse_port_sig(text, va):
    """Extract (self_kind, [(name, type)], ret) from an insertion file."""
    m = re.search(r"(?:pub\s+)?fn\s+slot_" + va + r"\s*\(", text)
    if not m:
        return None
    start = m.end() - 1  # at '('
    depth, i = 0, start
    while i < len(text):
        if text[i] == "(": depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0: break
        i += 1
    params_raw = text[start + 1:i]
    rest = text[i + 1:]
    brace = rest.find("{")
    header_tail = rest[:brace] if brace >= 0 else rest
    ret = "()"
    am = re.search(r"->\s*(.+)$", header_tail.strip(), re.S)
    if am:
        ret = am.group(1).strip()
    params = split_top(params_raw) if params_raw.strip() else []
    self_kind = None
    typed = []
    for p in params:
        key = norm_ty(p).replace("mut", "mut", 1)
        base = norm_ty(p)
        if base in SELF_FORMS or base in ("&self", "&mutself"):
            self_kind = base
            continue
        if ":" in p:
            name, ty = p.split(":", 1)
            typed.append((name.strip(), ty.strip()))
        else:
            typed.append((p, p))
    return self_kind, typed, ret

def main():
    canon = {}
    with open(f"{BASE}/data/canon_functions.tsv") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            canon[row["va"]] = row
    prev = {}
    with open(f"{BASE}/data/insertion_report.tsv") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            prev[row["va"]] = row

    rows = []
    adapters = []   # (va, self_kind, typed_params, ret, impl_file, impl_fn)
    impls = []
    counts = collections.Counter()
    reason_counts = collections.Counter()

    ins_dir = f"{BASE}/data/insertions"
    for name in sorted(os.listdir(ins_dir)):
        if not name.endswith(".rs"):
            continue
        va = name[:-3]
        text = open(os.path.join(ins_dir, name)).read()
        crow = canon.get(va)
        parsed = parse_port_sig(text, va)
        if crow is None or parsed is None:
            if crow is None:
                cls, gen, reason = "OUT_OF_CENSUS", 0, "VA has no canon census row; no canon signature exists to adapt to"
            else:
                cls, gen, reason = "PORT_SIG_UNPARSEABLE", 0, "port signature could not be extracted from the fragment"
            rows.append((va, prev.get(va, {}).get("class", ""), cls, gen, reason, "", ""))
            counts[cls] += 1; reason_counts[reason] += 1
            continue
        self_kind, typed, pret = parsed
        if crow["decode_ok"] != "1":
            cls, gen, reason = "CANON_UNDECODED", 0, "canon signature not decoded; adapter needs the decoded signature first"
            rows.append((va, prev.get(va, {}).get("class", ""), cls, gen, reason,
                         f"self={self_kind} params={typed} ret={pret}", ""))
            counts[cls] += 1; reason_counts[reason] += 1
            continue
        cparams = crow["params"].split(",") if crow["params"] else []
        cret = crow["ret"] or "()"
        is_instance = crow["kind"] == "instance"
        port_has_self = self_kind is not None
        pret_n = norm_ty(pret)
        cret_n = norm_ty(cret)
        cls = gen = reason = None
        # Determine how the port supplies the canon `this`, and the remaining
        # params that correspond to the canon explicit params.
        this_form = None      # 'self' | 'param' | 'factory' | 'none' | 'na'
        rest = typed
        this_ty = None
        if is_instance:
            if port_has_self:
                this_form = "self"
            elif "Self" in pret and (not typed or True):
                # associated fn returning Self and no receiver: constructor form
                this_form = "factory"
            elif typed and norm_ty(typed[0][1]).startswith("&"):
                this_form = "param"
                this_ty = typed[0][1]
                rest = typed[1:]
            else:
                this_form = "none"
        else:
            this_form = "self" if port_has_self else "na"
            if port_has_self:
                rest = typed
        if this_form == "factory":
            cls, gen, reason = "FACTORY_FORM", 0, (
                "canon is an instance method but the port function is an associated "
                "constructor returning Self; mapping the constructed value into the "
                "canon this-object is semantic, not a signature conversion")
        elif this_form == "none":
            cls, gen, reason = "NO_THIS_FORM", 0, (
                "canon is an instance method but the port function has neither a "
                "receiver nor a leading reference parameter to carry `this`")
        elif this_form == "self" and not is_instance:
            cls, gen, reason = "SELF_ON_FREE", 0, (
                "canon is a free function but the port implementation is a method "
                "with a receiver; the receiver's owner type is not in the fragment")
        elif len(rest) != len(cparams):
            cls = "ARITY_FOLD" if len(rest) < len(cparams) else "ARITY_EXTRA"
            gen = 0
            reason = (f"after this-adjustment (form={this_form}) port takes "
                      f"{len(rest)} params vs canon {len(cparams)}; the difference "
                      "is port-side context/state and cannot be unfolded from "
                      "signatures alone")
        else:
            diffs = [(i, cparams[i], rest[i][1]) for i in range(len(cparams))
                     if norm_ty(cparams[i]) != norm_ty(rest[i][1])]
            if diffs:
                cls, gen = "TYPE_DIFF", 0
                reason = "param type differs at " + "; ".join(
                    f"pos{i}: canon {c} vs port {p}" for i, c, p in diffs)
            elif pret_n != cret_n:
                cls, gen = "RET_DIFF", 0
                if re.match(r"(Option|Result|io::Result)<", pret_n):
                    reason = (f"port returns wrapper {pret} around a value; canon returns "
                              f"{cret}; unwrapping needs an error/None policy decision")
                else:
                    reason = f"port returns {pret}; canon returns {cret}; no mechanical conversion"
            elif this_form == "param":
                m = re.fullmatch(r"&(mut)?(?:'[A-Za-z_][A-Za-z0-9_]*)?([A-Za-z_][A-Za-z0-9_:]*)",
                                 norm_ty(this_ty))
                if m:
                    cls, gen = "MATCH_THIS_PARAM", 1
                    reason = (f"this is carried by leading param of type {this_ty}; "
                              "adapter bridges canon this: usize to that reference "
                              "with a pointer cast (type name is explicit)")
                else:
                    cls, gen = "THIS_PARAM_COMPLEX", 0
                    reason = (f"this is carried by leading param of non-plain type "
                              f"{this_ty}; no mechanical bridge")
            else:
                cls, gen = "MATCH", 1
                reason = "signatures agree after this-adjustment; plain forwarder"
        rows.append((va, prev.get(va, {}).get("class", ""), cls, gen, reason,
                     f"self={self_kind} params={[(n, t) for n, t in typed]} ret={pret}",
                     f"params={cparams} ret={cret} kind={crow['kind']}"))
        counts[cls] += 1; reason_counts[reason] += 1
        if gen:
            adapters.append((va, this_form, rest, pret,
                             prev.get(va, {}).get("file", ""), prev.get(va, {}).get("fn", "")))
            impls.append((va, this_form, rest, pret, text))

    os.makedirs(f"{OUT}/adapters", exist_ok=True)
    with open(f"{OUT}/adapter_report.tsv", "w", newline="") as fh:
        w = csv.writer(fh, delimiter="\t")
        w.writerow(["va", "prev_class", "class", "generatable", "reason", "port_sig", "canon_sig"])
        for r in rows:
            w.writerow(r)

    # impls.rs: port signatures with placeholder bodies (type-check scaffold)
    il = ["//! Port implementation signatures with placeholder bodies.",
          "//! Generated so the adapter forwarders can be type-checked without",
          "//! the main tree. Bodies are replaced by the real implementations",
          "//! when the adapters are grafted into the tree.",
          "#![allow(dead_code, unused_variables, non_snake_case)]",
          "pub fn unwired<T>() -> T { panic!(\"unwired\") }", ""]
    for va, this_form, rest, pret, _text in impls:
        # Free-function scaffold shape: the port's `this` carrier (a receiver
        # or a leading reference parameter) is represented by a leading
        # `_this: usize` parameter, matching the canon slot convention. The
        # real bridge (pointer cast to the named port type) is emitted in the
        # adapter at graft time, where the type is in scope.
        ps = []
        if this_form in ("self", "param"):
            ps.append("_this: usize")
        ps += [f"{n}: {t}" for n, t in rest]
        il.append(f"/// canon 0x{va}")
        il.append(f"pub fn slot_{va}({', '.join(ps)}) -> {pret} {{ unwired() }}")
        il.append("")
    open(f"{OUT}/adapters/impls.rs", "w").write("\n".join(il))

    # adapters.rs: canon-shaped forwarders
    al = ["//! Generated adapters: canon slot signature in, port implementation out.",
          "//! Only signature-exact conversions are generated (see adapter_report.tsv).",
          "#![allow(dead_code, unused_variables, non_snake_case)]",
          "use crate::impls;", ""]
    for va, this_form, rest, pret, _f, _fn in adapters:
        crow = canon[va]
        cparams = crow["params"].split(",") if crow["params"] else []
        ps, args = [], []
        if crow["kind"] == "instance":
            ps.append("this: usize")
        for i, t in enumerate(cparams):
            ps.append(f"a{i}: {t}")
            args.append(f"a{i}")
        cret = crow["ret"] or "()"
        call_args = (["this"] if this_form in ("self", "param") else []) + args
        al.append(f"/// canon 0x{va}")
        al.append(f"pub fn adapt_{va}({', '.join(ps)}) -> {cret} {{")
        al.append(f"    impls::slot_{va}({', '.join(call_args)})")
        al.append("}")
        al.append("")
    open(f"{OUT}/adapters/adapters.rs", "w").write("\n".join(al))

    total = sum(counts.values())
    gen_n = sum(1 for r in rows if r[3])
    print(f"insertions classified: {total}")
    for k, v in counts.most_common():
        print(f"  {k}: {v}")
    print(f"generatable adapters: {gen_n}")
    print(f"not generatable: {total - gen_n}")

if __name__ == "__main__":
    main()

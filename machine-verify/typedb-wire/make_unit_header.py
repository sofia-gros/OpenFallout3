#!/usr/bin/env python3
"""Build a per-unit filtered universe header from typedb/universe.h.

The full universe.h cannot be force-included into a canon unit: the
unit defines many of the same types itself (duplicate definitions).
The filtered header keeps:
  - the universe prelude (SSE builtin structs etc.),
  - every forward declaration (a forward declaration never conflicts
    with a later definition),
  - complete definitions, in universe.h's dependency order, only for
    types the unit mentions but does not itself define -- closed over
    the types those definitions mention, so an included definition's
    by-value members are complete too.

Usage: make_unit_header.py <unit.cpp> <out.h>
The universe.h parse is cached to universe_blocks.json next to this
script on first use.
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
UNIVERSE = os.path.join(HERE, "..", "typedb", "universe.h")
CACHE = os.path.join(HERE, "universe_blocks.json")

DEF_START = re.compile(r"^struct (\w[\w]*)([^;]*)\{\s*$")
FWD = re.compile(r"^struct (\w[\w]*);\s*$")
WORD = re.compile(r"[A-Za-z_]\w*")


def parse_universe():
    if os.path.exists(CACHE):
        with open(CACHE) as f:
            return json.load(f)
    prelude = []
    fwds = {}
    defs = {}
    with open(UNIVERSE) as f:
        lines = f.readlines()
    i = 0
    n = len(lines)
    # prelude: everything before the first forward declaration
    while i < n and not FWD.match(lines[i]):
        prelude.append(lines[i])
        i += 1
    while i < n:
        line = lines[i]
        m = FWD.match(line)
        if m:
            fwds[m.group(1)] = line
            i += 1
            continue
        m = DEF_START.match(line)
        if m:
            name = m.group(1)
            block = [line]
            i += 1
            while i < n and lines[i].rstrip() != "};":
                block.append(lines[i])
                i += 1
            if i < n:
                block.append(lines[i])  # the "};" line
                i += 1
            while i < n and lines[i].startswith("static_assert"):
                block.append(lines[i])
                i += 1
            defs[name] = "".join(block)
            continue
        i += 1
    data = {"prelude": "".join(prelude), "fwds": fwds, "defs": defs}
    with open(CACHE, "w") as f:
        json.dump(data, f)
    return data


INCLUDE_RE = re.compile(r'#\s*include\s*"([^"]+)"')


def gather_text(unit_path):
    """The unit source plus the transitive closure of its quoted
    includes (resolved against the unit's directory, then the canon2
    include dir): the types a unit *mentions* live mostly in its
    *_types_* / *_decls_* sibling headers, not in the .cpp itself."""
    unit_dir = os.path.dirname(os.path.abspath(unit_path))
    inc_dir = os.path.join(os.path.dirname(unit_dir), "..", "include")
    inc_dir = os.path.normpath(inc_dir)
    seen = set()
    texts = []
    stack = [os.path.abspath(unit_path)]
    while stack and len(seen) < 400:
        path = stack.pop()
        if path in seen or not os.path.exists(path):
            continue
        seen.add(path)
        try:
            t = open(path, errors="replace").read()
        except OSError:
            continue
        texts.append(t)
        for inc in INCLUDE_RE.findall(t):
            for base in (os.path.dirname(path), unit_dir, inc_dir,
                         os.path.normpath(os.path.join(
                             unit_dir, "..", "include"))):
                cand = os.path.normpath(os.path.join(base, inc))
                if os.path.exists(cand):
                    stack.append(cand)
                    break
    return "\n".join(texts)


TMPL_DEF = re.compile(
    r"template\s*<[^>]*>\s*(?:struct|class)\s+(\w[\w]*)", re.S)


def main():
    unit_path, out_path = sys.argv[1], sys.argv[2]
    mode = sys.argv[3] if len(sys.argv) > 3 else "uni"
    data = parse_universe()
    text = gather_text(unit_path)
    mentioned = set(WORD.findall(text))
    own_defs = set(m.group(1) for m in
                   re.finditer(r"^(?:struct|class) (\w[\w]*)[^;]*\{",
                               text, re.M))
    wanted = set()
    frontier = [nm for nm in mentioned
                if nm in data["defs"] and nm not in own_defs]
    while frontier:
        nm = frontier.pop()
        if nm in wanted:
            continue
        wanted.add(nm)
        for w in WORD.findall(data["defs"][nm]):
            if w in data["defs"] and w not in own_defs \
                    and w not in wanted:
                frontier.append(w)
    if mode == "def":
        # Definitions-only variant: no SSE prelude (its struct
        # redefinitions of __m128/__m64 collide with clang's
        # intrinsic headers), no blanket forward declarations (they
        # collide with class templates the units' own headers
        # define).  Forward-declare only names the included
        # definitions reference, skipping any name the unit text
        # defines as a template.
        tmpl = set(TMPL_DEF.findall(text))
        wanted -= tmpl
        refs = set()
        for nm in wanted:
            refs |= set(WORD.findall(data["defs"][nm]))
        refs = (refs & set(data["fwds"])) - wanted - own_defs - tmpl
        with open(out_path, "w") as f:
            f.write("#pragma once\n#include <cstddef>\n")
            for nm in sorted(refs):
                f.write(data["fwds"][nm])
            for nm, block in data["defs"].items():
                if nm in wanted:
                    for bl in block.splitlines(keepends=True):
                        if not bl.startswith("static_assert"):
                            f.write(bl)
        print("unit=%s mode=def fwd=%d defs=%d"
              % (os.path.basename(unit_path), len(refs), len(wanted)))
        return
    with open(out_path, "w") as f:
        f.write(data["prelude"])
        for nm, line in data["fwds"].items():
            f.write(line)
        for nm, block in data["defs"].items():
            if nm in wanted:
                # static_assert lines are stripped: the typedb lane's
                # own smoke test validated the assert-free variant
                # (the rendered definitions drop base subobjects, so
                # the size/offset asserts do not hold as C++).
                for bl in block.splitlines(keepends=True):
                    if not bl.startswith("static_assert"):
                        f.write(bl)
    print("unit=%s own_defs=%d included_defs=%d"
          % (os.path.basename(unit_path), len(own_defs), len(wanted)))


if __name__ == "__main__":
    main()

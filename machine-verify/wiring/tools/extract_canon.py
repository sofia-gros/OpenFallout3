#!/usr/bin/env python3
"""Extract the canon function census from f3_decomp/build/units.json (read-only).

Outputs:
  data/canon_functions.tsv  va, source, symbol, size, kind, conv, ret, params, arity, decode_ok, proper_name, src_name
  data/name_map.tsv         source-level name (FUN_xxxxxxxx embedded in a symbol, or plain
                            undecorated name) -> va, with collision counts
MSVC mangled-name decoding is a subset decoder: it recovers kind (free/static/instance),
calling convention, return type and the parameter type list at coarse granularity.
Anything it cannot parse completely is marked decode_ok=0 and kept raw in the TSV.
"""
import json, re, sys, collections

DECOMP = "/home/hatch/workspace/openfallout3/f3_decomp"
OUT_FN = "/home/hatch/workspace/openfallout3/machine-verify/wiring/data/canon_functions.tsv"
OUT_MAP = "/home/hatch/workspace/openfallout3/machine-verify/wiring/data/name_map.tsv"

# ---- MSVC type parser -------------------------------------------------------
# Returns (rust_type, new_pos, name_hint) or raises ValueError.
SIMPLE = {
    'X': '()', '_N': 'bool', 'D': 'i8', 'C': 'i8', 'E': 'u8',
    'F': 'i16', 'G': 'u16', 'H': 'i32', 'I': 'u32', 'J': 'i32', 'K': 'u32',
    '_J': 'i64', '_K': 'u64', 'M': 'f32', 'N': 'f64', 'O': 'f64',
}

def parse_name(s, pos):
    """Parse a name component sequence ending at '@'. Returns (name, pos_after_at)."""
    start = pos
    depth = 0
    while pos < len(s):
        c = s[pos]
        if c == '@':
            return s[start:pos], pos + 1
        pos += 1
    raise ValueError("unterminated name")

def parse_type(s, pos, seen_types):
    """Parse one type. Returns (rust_ty, pos, is_named)."""
    if pos >= len(s):
        raise ValueError("eof in type")
    c = s[pos]
    two = s[pos:pos+2]
    if two in SIMPLE:
        return SIMPLE[two], pos + 2, False
    if c in SIMPLE:
        return SIMPLE[c], pos + 1, False
    if c.isdigit():
        # back-reference to a previously seen type
        idx = int(c)
        if idx < len(seen_types):
            return seen_types[idx], pos + 1, False
        return 'usize', pos + 1, False
    if c in 'PQRS' and pos + 1 < len(s) and s[pos+1] == '6':
        # function pointer: <cv>6<conv><ret><params>@Z
        p = pos + 2
        if p >= len(s):
            raise ValueError("eof in fnptr")
        p += 1  # conv char
        _r, p, _ = parse_type(s, p, seen_types)
        _params, p, _va = parse_params(s, p, seen_types)
        return 'usize', p, False
    if two == '$$':
        # $$Q rvalue ref / $$V etc: consume marker then the type
        p = pos + 2
        if p < len(s) and s[p] in 'QV':
            p += 1
            _t, p, _ = parse_type(s, p, seen_types)
            return 'usize', p, False
        raise ValueError("bad $$ type")
    if c == 'P' or c == 'A':  # pointer / reference family: P A/B (cv) <type>; also P8 = member ptr
        if pos + 1 < len(s) and s[pos+1] == '8':
            raise ValueError("member pointer")
        if pos + 1 >= len(s):
            raise ValueError("eof in ptr")
        cv = s[pos+1]
        if cv not in 'ABCD':
            raise ValueError("bad ptr cv")
        inner, npos, _ = parse_type(s, pos + 2, seen_types)
        return 'usize', npos, False
    if c == '$':  # $$Q rvalue ref, $$V etc -> treat complex templates conservatively
        raise ValueError("template/rvalue type")
    if c in 'UVWT':  # named type: nested name, components '@'-suffixed, ends with '@@'
        p = pos + 1
        if c == 'W':
            if p < len(s) and s[p] == '4':
                p += 1
            else:
                raise ValueError("bad enum")
        while True:
            _name, p = parse_name(s, p)
            if p < len(s) and s[p] == '@':
                p += 1
                break
            if p >= len(s):
                raise ValueError("unterminated named type")
        return 'usize', p, True
    if c == 'Y':  # array/co-dim forms -> opaque
        raise ValueError("array type")
    raise ValueError(f"unknown type code {c!r}")

def parse_params(s, pos, seen_types):
    """Parse parameter list starting at pos. Returns (list_of_rust_types, pos_after, varargs)."""
    if pos < len(s) and s[pos] == 'X':
        # void param list: must be followed by Z (end) -- caller checks
        return [], pos + 1, False
    params = []
    varargs = False
    while pos < len(s):
        if s[pos] == '@':
            return params, pos + 1, varargs
        if s[pos] == 'Z':
            varargs = True
            return params, pos + 1, varargs
        t, pos, _ = parse_type(s, pos, seen_types)
        params.append(t)
        seen_types.append(t)
    raise ValueError("unterminated params")

def _decode_rest(rest, special):
    """Decode the part after the name path. Returns dict or None."""
    out = {'kind': '', 'conv': '', 'ret': '', 'params': [], 'decode_ok': 0}
    try:
        seen = []
        if rest.startswith('Y'):
            out['kind'] = 'free'
            convmap = {'A': 'cdecl', 'G': 'stdcall', 'I': 'fastcall', 'C': 'stdcall'}
            if len(rest) < 3 or rest[1] not in convmap:
                return None
            out['conv'] = convmap[rest[1]]
            pos = 2
            ret, pos, _ = parse_type(rest, pos, seen)
            seen.append(ret)
            params, pos, va = parse_params(rest, pos, seen)
            if rest[pos:] not in ('', 'Z'):
                return None
            out['ret'] = ret
            out['params'] = params
            out['decode_ok'] = 1
            return out
        if rest.startswith('W'):
            m = re.match(r'W[0-9A-Z]+@', rest)
            if m:
                rest = rest[m.end():]
        convmap = {'A': 'cdecl', 'C': 'stdcall', 'E': 'thiscall', 'G': 'fastcall', 'I': 'thiscall'}
        # ctor/dtor: after the member prefix comes '@' (no return type)
        if special:
            for plen, kind in ((3, 'instance'), (2, 'static')):
                try:
                    if len(rest) > plen and rest[plen] == '@' and rest[plen-1] in convmap:
                        seen3 = []
                        params, pos, va = parse_params(rest, plen + 1, seen3)
                        if rest[pos:] not in ('', 'Z'):
                            continue
                        out['kind'] = kind
                        out['conv'] = convmap[rest[plen-1]]
                        out['ret'] = '()'
                        out['params'] = params
                        out['decode_ok'] = 1
                        return out
                except ValueError:
                    continue
        for plen, kind in ((3, 'instance'), (2, 'static')):
            try:
                if len(rest) <= plen:
                    continue
                convch = rest[plen-1]
                if convch not in convmap:
                    continue
                seen2 = []
                pos = plen
                ret, pos, _ = parse_type(rest, pos, seen2)
                seen2.append(ret)
                params, pos, va = parse_params(rest, pos, seen2)
                if rest[pos:] not in ('', 'Z'):
                    continue
                out['kind'] = kind
                out['conv'] = convmap[convch]
                out['ret'] = ret
                out['params'] = params
                out['decode_ok'] = 1
                return out
            except ValueError:
                continue
        return None
    except ValueError:
        return None

def decode_symbol(sym):
    """Returns dict(kind, conv, ret, params, decode_ok, proper_name)."""
    out = {'kind': '', 'conv': '', 'ret': '', 'params': [], 'decode_ok': 0, 'proper_name': ''}
    if sym.startswith('_'):
        m = re.match(r'_([A-Za-z_][A-Za-z0-9_]*)(?:@(\d+))?$', sym)
        if m:
            out['proper_name'] = m.group(1)
            out['kind'] = 'free'
            out['conv'] = 'stdcall' if m.group(2) else 'cdecl'
        return out
    if sym.startswith('@'):
        m = re.match(r'@([A-Za-z_][A-Za-z0-9_]*)@(\d+)$', sym)
        if m:
            out['proper_name'] = m.group(1)
            out['kind'] = 'free'
            out['conv'] = 'fastcall'
        return out
    if not sym.startswith('?'):
        return out
    special = ''
    body = sym[1:]
    if body.startswith('?0') or body.startswith('?1'):
        special = body[:2]
    # candidate split points between the name path and the encoding rest:
    # first '@@' first, then every '@' (ascending). First full parse wins.
    candidates = []
    i = body.find('@@')
    if i >= 0:
        candidates.append(i)
    for j, ch in enumerate(body):
        if ch == '@' and j not in candidates:
            candidates.append(j)
    for i in candidates:
        namepath = body[:i]
        rest = body[i+1:] if body[i+1:i+2] == '@' else body[i+1:]
        if body[i+1:i+2] == '@':
            rest = body[i+2:]
        dec = _decode_rest(rest, special)
        if dec is None:
            continue
        parts = namepath.split('@')
        fname = parts[0]
        if special:
            fname = fname[2:]
            parts[0] = fname
        if not fname.startswith('FUN_'):
            base = '::'.join(reversed([p for p in parts if p])) if len(parts) > 1 else fname
            out['proper_name'] = ('~' + base) if special == '?1' else base
        out.update(dec)
        return out
    # no split parsed: still try to salvage a proper name from the first '@@' split
    i = body.find('@@')
    if i >= 0:
        parts = body[:i].split('@')
        fname = parts[0]
        if special:
            fname = fname[2:]
            parts[0] = fname
        if not fname.startswith('FUN_'):
            base = '::'.join(reversed([p for p in parts if p])) if len(parts) > 1 else fname
            out['proper_name'] = ('~' + base) if special == '?1' else base
    return out

def main():
    d = json.load(open(f"{DECOMP}/build/units.json"))
    rows = []
    name_map = collections.defaultdict(set)
    for u in d['units']:
        src = u['source']
        for f in u['functions']:
            va = int(f['address'], 16)
            sym = f['symbol']
            dec = decode_symbol(sym)
            m = re.search(r'FUN_[0-9a-fA-F]{8}', sym)
            src_name = m.group(0) if m else ''
            if src_name:
                name_map[src_name].add(va)
            elif dec['proper_name'] and not sym.startswith('?'):
                name_map[dec['proper_name']].add(va)
            rows.append((va, src, sym, f['size'], dec, src_name))
    rows.sort()
    with open(OUT_FN, 'w') as fh:
        fh.write("va\tsource\tsymbol\tsize\tkind\tconv\tret\tparams\tarity\tdecode_ok\tproper_name\tsrc_name\n")
        for va, src, sym, size, dec, src_name in rows:
            fh.write("\t".join([
                f"{va:08x}", src, sym, str(size), dec['kind'], dec['conv'], dec['ret'],
                ",".join(dec['params']), str(len(dec['params'])), str(dec['decode_ok']),
                dec['proper_name'], src_name]) + "\n")
    with open(OUT_MAP, 'w') as fh:
        fh.write("name\tva\tcandidates\n")
        for name in sorted(name_map):
            vas = sorted(name_map[name])
            fh.write(f"{name}\t{','.join(f'{v:08x}' for v in vas)}\t{len(vas)}\n")
    ok = sum(1 for r in rows if r[4]['decode_ok'])
    print(f"functions: {len(rows)}  decode_ok: {ok}  ({ok/len(rows)*100:.1f}%)")
    kinds = collections.Counter(r[4]['kind'] for r in rows)
    print("kinds:", dict(kinds))
    multi = sum(1 for v in name_map.values() if len(v) > 1)
    print(f"name_map entries: {len(name_map)}  multi-va names: {multi}")

if __name__ == '__main__':
    main()

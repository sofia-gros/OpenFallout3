#!/usr/bin/env python3
"""Parse distinct .rs file contents from vm-drafts: extract fn definitions,
their preceding comment/attribute blocks, and VA-shaped annotations.

Read-only text analysis. Output: functions.jsonl, fileinfo.jsonl, shapes.tsv
"""
import os, re, sys, json, hashlib, collections

BASE = os.path.expanduser('~/workspace/openfallout3/machine-verify/phase1/census_work')
VM = os.path.expanduser('~/workspace/openfallout3/vm-drafts')
FILES_TSV = os.path.join(BASE, 'files.tsv')

VA_LO, VA_HI = 0x00400000, 0x01FFFFFF
RE_VA = re.compile(r'0[xX]([0-9a-fA-F]{8})\b')
RE_FUN = re.compile(r'\bFUN_([0-9a-fA-F]{8})\b')
RE_FN = re.compile(r'\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:<|\(|:|where\b)')
RE_MOD = re.compile(r'\bmod\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:\{|;)')
RE_IMPL = re.compile(r'\bimpl\b')
RE_IMPLTY = re.compile(r'\bimpl(?:\s*<[^;{]*>)?\s+(?:[A-Za-z_][\w:]*\s+for\s+)?([A-Za-z_][\w:]*)')
RE_STR = re.compile(r'"(?:\\.|[^"\\])*"')
RE_CHR = re.compile(r"'(?:\\.|[^'\\])'")
RE_NAME_SUFFIX8 = re.compile(r'_([0-9a-fA-F]{8})$')
RE_NAME_SUFFIX47 = re.compile(r'_([0-9a-fA-F]{4,7})$')

def va_ok(v):
    return VA_LO <= v <= VA_HI

def strip_comments_from_line(line, in_block):
    """Return (code_part, in_block) removing // and /* */ comments, keeping strings."""
    out = []
    i, n = 0, len(line)
    in_str = False
    while i < n:
        if in_block:
            j = line.find('*/', i)
            if j < 0:
                return ''.join(out), True
            i = j + 2
            in_block = False
            continue
        c = line[i]
        if in_str:
            out.append(c)
            if c == '\\' and i + 1 < n:
                out.append(line[i + 1]); i += 2; continue
            if c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            in_str = True; out.append(c); i += 1; continue
        if c == '/' and i + 1 < n and line[i + 1] == '/':
            break
        if c == '/' and i + 1 < n and line[i + 1] == '*':
            in_block = True; i += 2; continue
        out.append(c); i += 1
    return ''.join(out), in_block

def blank_strings(code):
    code = RE_STR.sub('""', code)
    code = RE_CHR.sub("' '", code)
    return code

def parse_file(text):
    lines = text.split('\n')
    n = len(lines)
    # Build skeletons
    skel_keep = []   # comments stripped, strings kept (for body hash)
    skel_blank = []  # comments stripped, strings blanked (for brace counting)
    in_block = False
    for ln in lines:
        code, in_block = strip_comments_from_line(ln, in_block)
        skel_keep.append(code)
        skel_blank.append(blank_strings(code))
    # brace depth per line (depth AFTER line)
    depth = 0
    depth_after = []
    for code in skel_blank:
        depth += code.count('{') - code.count('}')
        depth_after.append(depth)
    # mod/impl context stack: list of (kind, name, depth_at_open_line_end)
    fns = []
    stack = []  # (kind, name, open_depth) where open_depth = depth after the line that opened it
    pending_mod = None
    pending_impl = None
    for i in range(n):
        code = skel_blank[i]
        d_start = depth_after[i - 1] if i > 0 else 0
        d_end = depth_after[i]
        # detect mod/impl headers on this line
        m = RE_MOD.search(code)
        if m and '{' in code:
            pending_mod = (m.group(1), d_end)
        elif RE_IMPL.search(code) and '{' in code:
            mt = RE_IMPLTY.search(code)
            pending_impl = (mt.group(1) if mt else '?', d_end)
        if pending_mod and d_end > d_start:
            stack.append(('mod', pending_mod[0], pending_mod[1])); pending_mod = None
        if pending_impl and d_end > d_start:
            stack.append(('impl', pending_impl[0], pending_impl[1])); pending_impl = None
        # pop contexts whose depth has closed
        while stack and d_end < stack[-1][2]:
            stack.pop()
        fm = RE_FN.search(code)
        if fm:
            name = fm.group(1)
            # body span: scan forward for first '{' ; if ';' first -> declaration
            body_hash = None
            is_decl = False
            dd = d_start
            opened = False
            j = i
            body_lines = []
            while j < n:
                c = skel_blank[j]
                if not opened:
                    if '{' in c:
                        opened = True
                    elif ';' in c and 'fn' in c or (';' in c and j > i):
                        is_decl = True; break
                body_lines.append(skel_keep[j])
                dd += c.count('{') - c.count('}')
                if opened and dd <= d_start:
                    break
                j += 1
                if j - i > 4000:
                    break
            if opened and not is_decl:
                body_txt = '\n'.join(body_lines)
                body_txt = re.sub(r'\s+', ' ', body_txt).strip()
                body_hash = hashlib.sha256(body_txt.encode('utf-8', 'replace')).hexdigest()[:16]
            mods = [nm for k, nm, _ in stack if k == 'mod']
            impls = [nm for k, nm, _ in stack if k == 'impl']
            fns.append({
                'name': name, 'line': i + 1,
                'mods': mods, 'impl': impls[-1] if impls else '',
                'body_hash': body_hash, 'decl': is_decl,
            })
    # annotation blocks: for each fn, walk up over comment/attr lines
    shapes = collections.Counter()
    for fn in fns:
        i = fn['line'] - 2  # 0-based index of line above fn
        block = []
        while i >= 0:
            ln = lines[i]
            s = ln.strip()
            if s.startswith('///') or s.startswith('//!') or s.startswith('//') or \
               s.startswith('/*') or s.startswith('*') or s.startswith('#[') or s == '':
                if s == '':
                    break
                block.append((i, ln))
                i -= 1
            else:
                break
        block.reverse()
        anns = []
        for bi, (li, ln) in enumerate(block):
            kind = 'doc' if ln.strip().startswith('///') else ('linedoc' if ln.strip().startswith('//!') else ('line' if ln.strip().startswith('//') else 'block'))
            for m in RE_VA.finditer(ln):
                v = int(m.group(1), 16)
                if va_ok(v):
                    anns.append({'va': '%08x' % v, 'kind': kind, 'bline': bi,
                                 'lead': False, 'src': 'hex'})
            for m in RE_FUN.finditer(ln):
                v = int(m.group(1), 16)
                if va_ok(v):
                    anns.append({'va': '%08x' % v, 'kind': kind, 'bline': bi,
                                 'lead': False, 'src': 'fun'})
        if block and anns:
            # leading-token check on top line of block
            top = block[0][1].strip()
            top2 = re.sub(r'^(///|//!|//|/\*+|\*+)\s*', '', top)
            m = RE_VA.match(top2) or RE_FUN.match(top2)
            if m:
                tv = '%08x' % int(m.group(1), 16)
                for a in anns:
                    if a['va'] == tv and a['bline'] == 0:
                        a['lead'] = True
            shape = top
            shape = RE_VA.sub('<VA>', shape)
            shape = RE_FUN.sub('<FUN>', shape)
            shape = re.sub(r'0x[0-9a-fA-F]+', '<N>', shape)
            shape = re.sub(r'\d+', '<N>', shape)[:90]
            shapes[shape] += 1
        # trailing comment on fn line itself
        fnline = lines[fn['line'] - 1]
        ci = fnline.find('//')
        trail = []
        if ci >= 0:
            for m in RE_VA.finditer(fnline[ci:]):
                v = int(m.group(1), 16)
                if va_ok(v):
                    trail.append('%08x' % v)
        # attributes in block: test detection
        block_txt = '\n'.join(l for _, l in block)
        fn['anns'] = anns
        fn['trail'] = trail
        fn['is_test'] = ('#[test]' in block_txt or '#[cfg(test)]' in block_txt
                         or any('test' in md.lower() for md in fn['mods']))
        suf = RE_NAME_SUFFIX8.search(fn['name'])
        fn['name_va8'] = ('%08x' % int(suf.group(1), 16)) if suf and va_ok(int(suf.group(1), 16)) else None
        suf2 = RE_NAME_SUFFIX47.search(fn['name'])
        fn['name_va_short'] = suf2.group(1).lower() if (suf2 and not suf) else None
    # file-level comment VA mentions
    mentions = set()
    in_block = False
    header_vas = []
    for idx, ln in enumerate(lines):
        s = ln.strip()
        is_comment = s.startswith('//') or s.startswith('/*') or s.startswith('*') or in_block
        if '/*' in ln and '*/' not in ln:
            in_block = True
        if '*/' in ln:
            in_block = False
        if is_comment:
            for m in RE_VA.finditer(ln):
                v = int(m.group(1), 16)
                if va_ok(v):
                    mentions.add('%08x' % v)
            for m in RE_FUN.finditer(ln):
                v = int(m.group(1), 16)
                if va_ok(v):
                    mentions.add('%08x' % v)
            if idx < 30 and s.startswith('//!'):
                for m in RE_VA.finditer(ln):
                    v = int(m.group(1), 16)
                    if va_ok(v):
                        header_vas.append('%08x' % v)
    return fns, sorted(mentions), header_vas, shapes

def main():
    rep = {}   # hash -> representative relpath
    trees_of_hash = collections.defaultdict(set)
    hash_of_path = {}
    with open(FILES_TSV, encoding='utf-8') as f:
        header = f.readline()
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if len(parts) < 4:
                continue
            tree, rel, h, sz = parts[0], parts[1], parts[2], int(parts[3])
            trees_of_hash[h].add(tree)
            if h not in rep:
                rep[h] = rel
            hash_of_path[rel] = h
    print('distinct contents:', len(rep), flush=True)
    shapes_all = collections.Counter()
    with open(os.path.join(BASE, 'functions.jsonl'), 'w', encoding='utf-8') as fout, \
         open(os.path.join(BASE, 'fileinfo.jsonl'), 'w', encoding='utf-8') as finfo:
        done = 0
        for h, rel in rep.items():
            p = os.path.join(VM, rel)
            try:
                with open(p, encoding='utf-8', errors='replace') as f:
                    text = f.read()
            except OSError:
                continue
            fns, mentions, header_vas, shapes = parse_file(text)
            shapes_all.update(shapes)
            finfo.write(json.dumps({'hash': h, 'path': rel, 'trees': sorted(trees_of_hash[h]),
                                    'n_fns': len(fns), 'mentions': mentions,
                                    'header_vas': header_vas}, ensure_ascii=False) + '\n')
            for fn in fns:
                fn['hash'] = h
                fn['path'] = rel
                fout.write(json.dumps(fn, ensure_ascii=False) + '\n')
            done += 1
            if done % 500 == 0:
                print('parsed', done, flush=True)
    with open(os.path.join(BASE, 'shapes.tsv'), 'w', encoding='utf-8') as f:
        f.write('count\tshape\n')
        for shape, c in shapes_all.most_common():
            f.write(f'{c}\t{shape}\n')
    print('done parsing')

if __name__ == '__main__':
    main()

#!/usr/bin/env python3
"""Minimal COFF (.obj) and .lib (ar) reader/writer for the Phase 2 harness.

Reader: extract symbol tables from .obj files (defined/undefined externals)
and the set of public symbols provided by .lib archives (linker members).
Writer: emit a stubs.obj whose function symbols are tiny push-id/jmp stubs
routing to an external handler, and whose data symbols live in a BSS section.
"""
import struct

MACHINE_I386 = 0x014C
IMAGE_SYM_UNDEFINED = 0
IMAGE_SYM_CLASS_EXTERNAL = 2
IMAGE_REL_I386_REL32 = 0x0014


def _coff_names(data, sym_off, n_syms, strtab_off):
    """Yield (name, value, section, type, class) for each symbol (aux skipped)."""
    out = []
    i = 0
    while i < n_syms:
        off = sym_off + i * 18
        raw_name = data[off:off + 8]
        if raw_name[:4] == b"\x00\x00\x00\x00":
            (soff,) = struct.unpack_from("<I", raw_name, 4)
            end = data.index(b"\x00", strtab_off + soff)
            name = data[strtab_off + soff:end].decode("ascii", "replace")
        else:
            name = raw_name.split(b"\x00")[0].decode("ascii", "replace")
        value, section, typ, sclass, naux = struct.unpack_from("<IhHBB", data, off + 8)
        out.append((name, value, section, typ, sclass))
        i += 1 + naux
    return out


def obj_symbols(path):
    """Return (defined, undefined) external symbol name lists for a .obj file."""
    data = open(path, "rb").read()
    machine, nsec, _ts, sym_off, n_syms, opt_size, _ch = struct.unpack_from("<HHIIIHH", data, 0)
    assert machine == MACHINE_I386, (path, hex(machine))
    strtab_off = sym_off + n_syms * 18
    defined, undefined = [], []
    for name, value, section, typ, sclass in _coff_names(data, sym_off, n_syms, strtab_off):
        if sclass != IMAGE_SYM_CLASS_EXTERNAL:
            continue
        if section == IMAGE_SYM_UNDEFINED:
            undefined.append(name)
        else:
            defined.append(name)
    return defined, undefined


def lib_symbols(path):
    """Return the set of public symbols a .lib archive provides.

    Parses the second linker member (complete index); falls back to the first.
    """
    data = open(path, "rb").read()
    assert data[:8] == b"!<arch>\n", path
    members = []  # (name, offset, size)
    off = 8
    while off + 48 <= len(data):
        hdr = data[off:off + 60]
        if len(hdr) < 60 or hdr[58:60] != b"`\n":
            break
        name = hdr[0:16].decode("ascii", "replace").strip()
        size = int(hdr[48:58].decode("ascii", "replace").strip() or "0")
        members.append((name, off + 60, size))
        off += 60 + size + (size & 1)
    syms = set()
    linker = [m for m in members if m[0] == "/"]
    for _name, moff, msize in linker:
        body = data[moff:moff + msize]
        # Second linker member: u32le member count, offsets, u32le symbol count,
        # u16le indices, then NUL-terminated strings.
        try:
            (nmem,) = struct.unpack_from("<I", body, 0)
            sym_off = 4 + nmem * 4
            (nsym,) = struct.unpack_from("<I", body, sym_off)
            str_off = sym_off + 4 + nsym * 2
            if 0 < nsym < 2_000_000 and str_off < len(body):
                for i in range(nsym):
                    end = body.index(b"\x00", str_off)
                    syms.add(body[str_off:end].decode("ascii", "replace"))
                    str_off = end + 1
                if syms:
                    return syms
        except (struct.error, ValueError):
            pass
        # First linker member: u32be count, u32be offsets, strings.
        try:
            (nsym,) = struct.unpack_from(">I", body, 0)
            str_off = 4 + nsym * 4
            if 0 < nsym < 2_000_000 and str_off < len(body):
                for i in range(nsym):
                    end = body.index(b"\x00", str_off)
                    syms.add(body[str_off:end].decode("ascii", "replace"))
                    str_off = end + 1
        except (struct.error, ValueError):
            pass
    return syms


# ---------------------------------------------------------------------------
# Stub object writer

_TYPE_SIZES = {  # MSVC mangling type code -> stack bytes on x86 (min slot 4)
    "D": 4, "E": 4, "F": 4, "G": 4, "H": 4, "I": 4, "J": 4, "K": 4,
    "M": 4, "N": 8, "O": 8, "_N": 4, "_J": 8, "_K": 8, "_H": 4,
}


def _type_stack_bytes(s, i):
    """Stack bytes for one mangled arg type starting at s[i]; (bytes, next_i) or (None, i)."""
    if i >= len(s):
        return None, i
    c = s[i]
    if c == "X":  # void (valid as a return type)
        return 0, i + 1
    if c == "_":
        code = s[i:i + 2]
        if code in _TYPE_SIZES:
            return _TYPE_SIZES[code], i + 2
        return None, i
    if c in _TYPE_SIZES:
        return _TYPE_SIZES[c], i + 1
    if c in "PQRS" or c == "A":  # pointer / reference: then one cv letter + type
        j = i + 1
        if j < len(s) and s[j] in "ABCD":
            j += 1
        if j < len(s) and s[j] in "TUV":
            # class/struct/union name: components each end with '@', the name
            # ends at '@@'. Consume through it.
            j += 1
            while j < len(s):
                at = s.find("@", j)
                if at < 0:
                    return 4, len(s)
                if at + 1 < len(s) and s[at + 1] == "@":
                    return 4, at + 2
                j = at + 1
            return 4, j
        _b, j2 = _type_stack_bytes(s, j)
        return 4, (j2 if j2 > j else j + 1)
    if c == "W":  # enum: W4<name>@  -> 4 bytes; skip the name
        j = i + 1
        if j < len(s) and s[j] == "4":
            j += 1
        end = s.find("@", j)
        return 4, (end + 1 if end >= 0 else len(s))
    if c in "TUV":  # union/struct/class by value: size unknown
        return None, i
    if c == "$":  # template-ish / special: give up
        return None, i
    if c.isdigit():  # back-reference to an earlier type: assume pointer-sized
        return 4, i + 1
    return None, i


def decode_retbytes(mangled):
    """Callee-clean stack bytes for a mangled function name, or None.

    Returns 0 for __cdecl (caller cleans). None when the convention or an
    argument type cannot be determined (by-value class args, templates...).
    """
    if not mangled.startswith("?"):
        # C symbol: _name@N is __stdcall with N bytes; plain _name is __cdecl.
        if "@" in mangled:
            tail = mangled.rsplit("@", 1)[1]
            if tail.isdigit():
                return int(tail)
        return 0
    at = mangled.find("@@")
    if at < 0:
        return None
    rest = mangled[at + 2:]
    if not rest:
        return None
    conv = None
    i = 0
    if rest[0] == "Y":  # free function: Y<conv>
        if len(rest) < 2:
            return None
        conv = rest[1]
        i = 2
    elif len(rest) >= 3 and rest[1] in "ABCD" and rest[2] in "AEGI":
        # instance member: <access><this-cv><conv>, e.g. QAE = public thiscall
        conv = rest[2]
        i = 3
    elif len(rest) >= 2 and rest[1] in "AEGI":
        # static member: <access><conv>, e.g. SA = public static __cdecl
        conv = rest[1]
        i = 2
    else:
        return None
    if conv == "A":  # __cdecl
        return 0
    if conv not in ("E", "G", "I"):
        return None
    # Skip return type, then sum argument types up to '@' terminator.
    _b, i = _type_stack_bytes(rest, i)
    if i == 0:
        return None
    total = 0
    if i < len(rest) and rest[i] == "X":  # void arg list
        return 0
    while i < len(rest):
        if rest[i] == "@":
            return total
        if rest[i] == "Z":  # varargs marker: callee cannot clean a fixed size
            return None
        b, i2 = _type_stack_bytes(rest, i)
        if b is None or i2 <= i:
            return None
        total += b
        i = i2
    return None


import re as _re

_VAR_MARK = _re.compile(r"@(@|\d+@)[23]")  # @@3 / @1@3 variable, @@2 vftable


def classify(mangled):
    """'func' or 'data' for an undefined game symbol."""
    if mangled.startswith("__imp_"):
        return "imp"
    if mangled.startswith("?") and _VAR_MARK.search(mangled):
        return "data"
    return "func"


def secrel_symbols(path):
    """Symbols referenced with IMAGE_REL_I386_SECREL relocations in a .obj.

    MSVC accesses __declspec(thread) variables through SECREL relocations, so
    the set of symbols a unit references this way is exactly its TLS surface.
    """
    data = open(path, "rb").read()
    machine, nsec, _ts, sym_off, n_syms, opt_size, _ch = struct.unpack_from("<HHIIIHH", data, 0)
    strtab_off = sym_off + n_syms * 18
    names = [n for n, _v, _s, _t, _c in _coff_names(data, sym_off, n_syms, strtab_off)]
    # _coff_names yields one entry per primary symbol; rebuild index->name map
    idx2name = {}
    i = 0
    k = 0
    while i < n_syms:
        off = sym_off + i * 18
        naux = data[off + 17]
        idx2name[i] = names[k]
        k += 1
        i += 1 + naux
    tls = set()
    for s in range(nsec):
        soff = 20 + opt_size + s * 40
        _vsz, _va, _rsz, _roff, reloff, _l, nrel, _nl, _c = struct.unpack_from("<IIIIIIHHI", data, soff + 8)
        for r in range(nrel):
            _addr, sidx, typ = struct.unpack_from("<IIH", data, reloff + r * 10)
            if typ == 0x000B and sidx in idx2name:  # IMAGE_REL_I386_SECREL
                tls.add(idx2name[sidx])
    return tls


def write_stubs_obj(path, funcs, datas, handler="_harness_stub_handler",
                    data_slot=1024, tls_datas=(), init_mgr_datas=()):
    """funcs/datas/tls_datas: symbol names in id order. Emits stubs.obj.

    Sections: 1=.text (function stubs), 2=.bss (data cells), 3=.tls$ZZZ
    (TLS data cells, zero-initialized template). Returns the meta list.

    init_mgr_datas: data symbols placed in an initialized .data section
    (section 4), each a 4-byte cell holding a pointer to a fake manager
    object (also defined here) whose vtable (section 5, .rdata) points to
    16 trap stubs harness_vtbl_0..15 appended to the function list. This
    lets canon static initializers that call manager->Register(this) run
    safely before main()."""
    # Function list: caller funcs, then (optionally) 16 vtable trap stubs.
    all_funcs = list(funcs)
    ntraps = 16 if init_mgr_datas else 0
    trap_names = ["harness_vtbl_%d" % i for i in range(ntraps)]
    all_funcs += trap_names

    # .text layout: per func: push id (2 or 5 bytes) + jmp rel32 (5 bytes)
    text = bytearray()
    text_relocs = []  # (offset_in_text, symbol_index)
    symtab = []  # (name, value, section, type, class)
    sym_index = {}
    def add_sym(name, value, section, typ=0):
        sym_index[name] = len(symtab)
        symtab.append((name, value, section, typ, IMAGE_SYM_CLASS_EXTERNAL))
    add_sym(handler, 0, 0)  # symbol 0: handler (undefined)
    meta = []
    for fid, name in enumerate(all_funcs):
        off = len(text)
        plen = 2 if fid < 128 else 5
        if fid < 128:
            text += bytes([0x6A, fid])
        else:
            text += b"\x68" + struct.pack("<I", fid)
        text += b"\xE9\x00\x00\x00\x00"
        text_relocs.append((off + plen + 1, 0))
        add_sym(name, off, 1, 0x20)
        if fid < len(funcs):
            meta.append({"id": fid, "kind": "func", "name": name,
                         "retbytes": decode_retbytes(name)})
        else:
            # Vtable traps: slot 1 is SettingManager::Register(Setting*),
            # a __thiscall with one pointer argument -> callee cleans 4.
            # Other slots are not exercised by the pilot; default 0.
            slot = fid - len(funcs)
            meta.append({"id": fid, "kind": "vtbl", "name": name,
                         "slot": slot, "retbytes": 4 if slot == 1 else 0})
    bss_size = data_slot * (len(datas) + 1)
    add_sym("__harness_data_base", 0, 2)
    for k, name in enumerate(datas):
        add_sym(name, data_slot * (k + 1), 2)
        meta.append({"id": k, "kind": "data", "name": name,
                     "offset": data_slot * (k + 1), "size": data_slot})
    meta.append({"id": -1, "kind": "anchor", "name": "__harness_data_base",
                 "bss_size": bss_size, "data_slot": data_slot})
    tls_size = data_slot * (len(tls_datas) + 1)
    add_sym("__harness_tls_base", 0, 3)
    for k, name in enumerate(tls_datas):
        add_sym(name, data_slot * (k + 1), 3)
        meta.append({"id": k, "kind": "tls", "name": name,
                     "offset": data_slot * (k + 1), "size": data_slot})
    meta.append({"id": -2, "kind": "anchor_tls", "name": "__harness_tls_base",
                 "tls_size": tls_size})

    # Section 4 (.data): init-mgr cells + fake manager; section 5 (.rdata):
    # the fake vtable. DIR32 relocations wire cell -> manager -> vtable ->
    # trap stubs.
    data_raw = bytearray()
    data_relocs = []
    rdata_raw = bytearray()
    rdata_relocs = []
    if init_mgr_datas:
        mgr_off = 4 * len(init_mgr_datas)
        vtbl_sym_at = None
        for k, name in enumerate(init_mgr_datas):
            add_sym(name, 4 * k, 4)
            data_raw += b"\x00\x00\x00\x00"
            meta.append({"id": k, "kind": "initmgr", "name": name})
        add_sym("__harness_fake_manager", mgr_off, 4)
        data_raw += b"\x00\x00\x00\x00"
        add_sym("__harness_fake_vtable", 0, 5)
        for s in range(16):
            rdata_raw += b"\x00\x00\x00\x00"
            rdata_relocs.append((4 * s, sym_index[trap_names[s]]))
        for k in range(len(init_mgr_datas)):
            data_relocs.append((4 * k, sym_index["__harness_fake_manager"]))
        data_relocs.append((mgr_off, sym_index["__harness_fake_vtable"]))

    # string table
    strtab = bytearray(b"\x04\x00\x00\x00")
    sym_bytes = bytearray()
    for name, value, section, typ, sclass in symtab:
        nb = name.encode("ascii", "replace")
        if len(nb) <= 8:
            field = nb + b"\x00" * (8 - len(nb))
        else:
            field = b"\x00\x00\x00\x00" + struct.pack("<I", len(strtab))
            strtab += nb + b"\x00"
        sym_bytes += field + struct.pack("<IhHBB", value, section, typ, sclass, 0)
    struct.pack_into("<I", strtab, 0, len(strtab))

    nsec = 5 if init_mgr_datas else 3
    text_off = 20 + nsec * 40
    reloc_off = text_off + len(text)
    tls_raw = bytes(tls_size)
    tls_off = reloc_off + len(text_relocs) * 10
    data_off = tls_off + len(tls_raw)
    data_reloc_off = data_off + len(data_raw)
    rdata_off = data_reloc_off + len(data_relocs) * 10
    rdata_reloc_off = rdata_off + len(rdata_raw)
    sym_off = rdata_reloc_off + len(rdata_relocs) * 10
    hdr = struct.pack("<HHIIIHH", MACHINE_I386, nsec, 0, sym_off, len(symtab), 0, 0)
    sec1 = struct.pack("<8sIIIIIIHHI", b".text\x00\x00\x00", 0, 0, len(text),
                       text_off, reloc_off, 0, len(text_relocs), 0, 0x60000020)
    # Object-file convention (as MSVC emits): VirtualSize=0, the size rides
    # in SizeOfRawData with PointerToRawData=0 for uninitialized data.
    sec2 = struct.pack("<8sIIIIIIHHI", b".bss\x00\x00\x00\x00", 0, 0, bss_size,
                       0, 0, 0, 0, 0, 0xC0000080)
    sec3 = struct.pack("<8sIIIIIIHHI", b".tls$ZZZ", 0, 0, tls_size,
                       tls_off, 0, 0, 0, 0, 0xC0000040)
    secs = sec1 + sec2 + sec3
    if init_mgr_datas:
        sec4 = struct.pack("<8sIIIIIIHHI", b".data\x00\x00\x00", 0, 0, len(data_raw),
                           data_off, data_reloc_off, 0, len(data_relocs), 0, 0xC0000040)
        sec5 = struct.pack("<8sIIIIIIHHI", b".rdata\x00\x00", 0, 0, len(rdata_raw),
                           rdata_off, rdata_reloc_off, 0, len(rdata_relocs), 0, 0x40000040)
        secs += sec4 + sec5
    rel_bytes = bytearray()
    for off, sidx in text_relocs:
        rel_bytes += struct.pack("<IIH", off, sidx, IMAGE_REL_I386_REL32)
    data_rel_bytes = bytearray()
    for off, sidx in data_relocs:
        data_rel_bytes += struct.pack("<IIH", off, sidx, 0x0006)  # DIR32
    rdata_rel_bytes = bytearray()
    for off, sidx in rdata_relocs:
        rdata_rel_bytes += struct.pack("<IIH", off, sidx, 0x0006)
    with open(path, "wb") as fh:
        fh.write(hdr + secs + bytes(text) + bytes(rel_bytes) + tls_raw +
                 bytes(data_raw) + bytes(data_rel_bytes) + bytes(rdata_raw) +
                 bytes(rdata_rel_bytes) + bytes(sym_bytes) + bytes(strtab))
    return meta


# ---------------------------------------------------------------------------
# Production stub writer

def write_stubs_obj2(path, funcs, datas, handler="_harness_stub_handler",
                     data_slot=1024, tls_datas=(), init_mgr_datas=(),
                     imps=(), retbytes_map=None, watch_base=None):
    """Production variant of write_stubs_obj.

    Differences:
    - retbytes_map: optional {name: int|None} overriding decode_retbytes.
    - imps: __imp_ symbols get initialized cells in the .data section,
      each holding (via DIR32 relocation) the address of the trap stub
      for the corresponding function, so calls through the import
      pointer reach the stub. An anchor symbol __harness_imp_base marks
      the start of the imp-cell area.
    - watch_base: when set, plain data symbols become COFF absolute
      symbols at watch_base+offset (the driver pre-allocates that range
      with MEM_WRITE_WATCH before CRT startup). The .bss section is
      still emitted (empty) to keep section numbering stable.
    Returns the meta list (imp entries have kind "imp").
    """
    all_funcs = list(funcs)
    ntraps = 16 if init_mgr_datas else 0
    trap_names = ["harness_vtbl_%d" % i for i in range(ntraps)]
    all_funcs += trap_names

    text = bytearray()
    text_relocs = []
    symtab = []
    sym_index = {}

    def add_sym(name, value, section, typ=0):
        sym_index[name] = len(symtab)
        symtab.append((name, value, section, typ, IMAGE_SYM_CLASS_EXTERNAL))

    add_sym(handler, 0, 0)
    meta = []
    for fid, name in enumerate(all_funcs):
        off = len(text)
        plen = 2 if fid < 128 else 5
        if fid < 128:
            text += bytes([0x6A, fid])
        else:
            text += b"\x68" + struct.pack("<I", fid)
        text += b"\xE9\x00\x00\x00\x00"
        text_relocs.append((off + plen + 1, 0))
        add_sym(name, off, 1, 0x20)
        if fid < len(funcs):
            rb = (retbytes_map.get(name) if retbytes_map is not None
                  else decode_retbytes(name))
            meta.append({"id": fid, "kind": "func", "name": name,
                         "retbytes": rb})
        else:
            slot = fid - len(funcs)
            meta.append({"id": fid, "kind": "vtbl", "name": name,
                         "slot": slot, "retbytes": 4 if slot == 1 else 0})
    func_index = {name: sym_index[name] for name in funcs}

    # data symbols: absolute (watch) or .bss section 2
    bss_size = data_slot * (len(datas) + 1)
    if watch_base is not None:
        add_sym("__harness_data_base", watch_base, -1)
        for k, name in enumerate(datas):
            add_sym(name, watch_base + data_slot * (k + 1), -1)
            meta.append({"id": k, "kind": "data", "name": name,
                         "offset": data_slot * (k + 1), "size": data_slot})
    else:
        add_sym("__harness_data_base", 0, 2)
        for k, name in enumerate(datas):
            add_sym(name, data_slot * (k + 1), 2)
            meta.append({"id": k, "kind": "data", "name": name,
                         "offset": data_slot * (k + 1), "size": data_slot})
    meta.append({"id": -1, "kind": "anchor", "name": "__harness_data_base",
                 "bss_size": bss_size, "data_slot": data_slot})
    tls_size = data_slot * (len(tls_datas) + 1)
    add_sym("__harness_tls_base", 0, 3)
    for k, name in enumerate(tls_datas):
        add_sym(name, data_slot * (k + 1), 3)
        meta.append({"id": k, "kind": "tls", "name": name,
                     "offset": data_slot * (k + 1), "size": data_slot})
    meta.append({"id": -2, "kind": "anchor_tls", "name": "__harness_tls_base",
                 "tls_size": tls_size})

    # section 4 (.data): imp cells first (each DIR32 -> its trap stub),
    # then init-mgr cells + fake manager; section 5 (.rdata): fake vtable.
    data_raw = bytearray()
    data_relocs = []
    rdata_raw = bytearray()
    rdata_relocs = []
    have_data = bool(imps or init_mgr_datas)
    if imps:
        add_sym("__harness_imp_base", 0, 4)
        for k, name in enumerate(imps):
            target = name[len("__imp_"):] if name.startswith("__imp_") else name
            add_sym(name, 4 * k, 4)
            data_raw += b"\x00\x00\x00\x00"
            if target in func_index:
                data_relocs.append((4 * k, func_index[target]))
            meta.append({"id": k, "kind": "imp", "name": name,
                         "offset": 4 * k})
    if init_mgr_datas:
        mgr_off = len(data_raw) + 4 * len(init_mgr_datas)
        for k, name in enumerate(init_mgr_datas):
            add_sym(name, len(data_raw), 4)
            data_raw += b"\x00\x00\x00\x00"
            meta.append({"id": k, "kind": "initmgr", "name": name})
        add_sym("__harness_fake_manager", mgr_off, 4)
        data_raw += b"\x00\x00\x00\x00"
        add_sym("__harness_fake_vtable", 0, 5)
        for s in range(16):
            rdata_raw += b"\x00\x00\x00\x00"
            rdata_relocs.append((4 * s, sym_index[trap_names[s]]))
        base0 = mgr_off - 4 * len(init_mgr_datas)
        for k in range(len(init_mgr_datas)):
            data_relocs.append((base0 + 4 * k,
                                sym_index["__harness_fake_manager"]))
        data_relocs.append((mgr_off, sym_index["__harness_fake_vtable"]))

    strtab = bytearray(b"\x04\x00\x00\x00")
    sym_bytes = bytearray()
    for name, value, section, typ, sclass in symtab:
        nb = name.encode("ascii", "replace")
        if len(nb) <= 8:
            field = nb + b"\x00" * (8 - len(nb))
        else:
            field = b"\x00\x00\x00\x00" + struct.pack("<I", len(strtab))
            strtab += nb + b"\x00"
        sym_bytes += field + struct.pack("<IhHBB", value, section, typ,
                                         sclass, 0)
    struct.pack_into("<I", strtab, 0, len(strtab))

    nsec = 3 + (1 if have_data else 0) + (1 if init_mgr_datas else 0)
    text_off = 20 + nsec * 40
    reloc_off = text_off + len(text)
    tls_raw = bytes(tls_size)
    tls_off = reloc_off + len(text_relocs) * 10
    data_off = tls_off + len(tls_raw)
    data_reloc_off = data_off + len(data_raw)
    rdata_off = data_reloc_off + len(data_relocs) * 10
    rdata_reloc_off = rdata_off + len(rdata_raw)
    sym_off = rdata_reloc_off + len(rdata_relocs) * 10
    hdr = struct.pack("<HHIIIHH", MACHINE_I386, nsec, 0, sym_off,
                      len(symtab), 0, 0)
    sec1 = struct.pack("<8sIIIIIIHHI", b".text\x00\x00\x00", 0, 0, len(text),
                       text_off, reloc_off, 0, len(text_relocs), 0, 0x60000020)
    sec2 = struct.pack("<8sIIIIIIHHI", b".bss\x00\x00\x00\x00", 0, 0,
                       0 if watch_base is not None else bss_size,
                       0, 0, 0, 0, 0, 0xC0000080)
    sec3 = struct.pack("<8sIIIIIIHHI", b".tls$ZZZ", 0, 0, tls_size,
                       tls_off, 0, 0, 0, 0, 0xC0000040)
    secs = sec1 + sec2 + sec3
    if have_data:
        sec4 = struct.pack("<8sIIIIIIHHI", b".data\x00\x00\x00", 0, 0,
                           len(data_raw), data_off, data_reloc_off, 0,
                           len(data_relocs), 0, 0xC0000040)
        secs += sec4
    if init_mgr_datas:
        sec5 = struct.pack("<8sIIIIIIHHI", b".rdata\x00\x00", 0, 0,
                           len(rdata_raw), rdata_off, rdata_reloc_off, 0,
                           len(rdata_relocs), 0, 0x40000040)
        secs += sec5
    rel_bytes = bytearray()
    for off, sidx in text_relocs:
        rel_bytes += struct.pack("<IIH", off, sidx, IMAGE_REL_I386_REL32)
    data_rel_bytes = bytearray()
    for off, sidx in data_relocs:
        data_rel_bytes += struct.pack("<IIH", off, sidx, 0x0006)
    rdata_rel_bytes = bytearray()
    for off, sidx in rdata_relocs:
        rdata_rel_bytes += struct.pack("<IIH", off, sidx, 0x0006)
    with open(path, "wb") as fh:
        fh.write(hdr + secs + bytes(text) + bytes(rel_bytes) + tls_raw +
                 bytes(data_raw) + bytes(data_rel_bytes) + bytes(rdata_raw) +
                 bytes(rdata_rel_bytes) + bytes(sym_bytes) + bytes(strtab))
    return meta

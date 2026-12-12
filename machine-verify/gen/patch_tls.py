#!/usr/bin/env python3
"""Neutralize a canon unit obj's TLS directory contribution.

Renames every section whose name starts with ".tls" to ".xts..." in a
copy of the obj. The linker then no longer merges the unit's TLS
directory/template into the harness exe's .tls section, so the OS
loader never invokes the unit's TLS callbacks before main() (they call
into game state that does not exist in the harness process and fault
before the driver's own TLS geometry setup can run). The driver's
stubmap/region machinery models TLS data accesses itself, per the
Phase 2 harness design.

Usage: patch_tls.py <in.obj> <out.obj>
"""
import struct
import sys


def main():
    src, dst = sys.argv[1], sys.argv[2]
    d = bytearray(open(src, "rb").read())
    nsec = struct.unpack_from("<H", d, 2)[0]
    optsz = struct.unpack_from("<H", d, 16)[0]
    off = 20 + optsz
    n = 0
    for _ in range(nsec):
        name = bytes(d[off:off + 8])
        if name.startswith(b".tls"):
            d[off + 1:off + 4] = b"xts"
            n += 1
        off += 40
    open(dst, "wb").write(d)
    print("renamed %d section(s)" % n)


if __name__ == "__main__":
    main()

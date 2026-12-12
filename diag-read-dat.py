import struct, sys

path = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe"
data = open(path, "rb").read()
pe = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, pe + 6)[0]
opt = struct.unpack_from("<H", data, pe + 20)[0]
image_base = struct.unpack_from("<I", data, pe + 24 + 28)[0]
secs = []
off = pe + 24 + opt
for i in range(nsec):
    name = data[off:off+8].rstrip(b"\0").decode("ascii", "replace")
    vsz, va, rsz, rptr = struct.unpack_from("<IIII", data, off + 8)
    secs.append((name, va, vsz, rptr, rsz))
    off += 40
print("image_base", hex(image_base), "sections", [(s[0], hex(s[1])) for s in secs])

def read_va(va, size):
    rva = va - image_base
    for name, sva, vsz, rptr, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            return data[rptr + (rva - sva): rptr + (rva - sva) + size]
    return None

for va, fmt in [(0x00DC2148, "<f"), (0x00E7C748, "<f"), (0x00DB88E8, "<d"), (0x010F2E88, "<f")]:
    raw = read_va(va, 8)
    if raw is None:
        print(hex(va), "NOT MAPPED")
    else:
        print(hex(va), struct.unpack_from(fmt, raw)[0])

#!/usr/bin/env python3
"""Phase 9 probe 3: population dump for AV/DNAM formula fitting.
Per ESM: CLAS (edid, DATA tags, ATTR), NPC_ (edid, ACBS hex, DATA hex, DNAM hex,
CNAM), plus CTDA function-14 (GetActorValue) param1 histogram over all records.
Output: JSON on stdout."""
import os, struct, collections, zlib, json, sys

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESMS = ["Fallout3.esm", "Anchorage.esm", "BrokenSteel.esm",
        "PointLookout.esm", "ThePitt.esm", "Zeta.esm"]
REC_HDR = 24

def parse_subs(data):
    subs, pos, n = [], 0, len(data)
    while pos + 6 <= n:
        sig = data[pos:pos+4]
        sz = struct.unpack_from('<H', data, pos+4)[0]
        pos += 6
        if sig == b'XXXX':
            sz = struct.unpack_from('<I', data, pos)[0]
            pos += 4
            sig = data[pos:pos+4]
            pos += 6
        subs.append((sig.decode('latin1'), data[pos:pos+sz]))
        pos += sz
    return subs

def walk(buf):
    pos, n = 0, len(buf)
    while pos + REC_HDR <= n:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        if sig == b'GRUP':
            yield from walk(buf[pos+24:pos+size])
            pos += size
        else:
            flags = struct.unpack_from('<I', buf, pos+8)[0]
            form_id = struct.unpack_from('<I', buf, pos+12)[0]
            payload = buf[pos+REC_HDR:pos+REC_HDR+size]
            if flags & 0x40000:
                try: payload = zlib.decompress(payload[4:])
                except Exception: payload = b''
            yield sig.decode('latin1'), form_id, payload
            pos += REC_HDR + size

out = {"classes": {}, "npcs": [], "ctda14": collections.Counter()}
for esm in ESMS:
    buf = open(os.path.join(DATA, esm), 'rb').read()
    classes = {}
    npcs = []
    for sig, fid, payload in walk(buf):
        if sig == 'CLAS':
            subs = dict()
            for ss, sd in parse_subs(payload):
                subs.setdefault(ss, []).append(sd)
            edid = subs['EDID'][0].rstrip(b'\0').decode('latin1')
            data = subs['DATA'][0]
            tags = struct.unpack_from('<4i', data, 0)
            rest = struct.unpack_from('<3i', data, 16)
            attr = list(subs['ATTR'][0])
            classes[fid] = {"edid": edid, "tags": tags, "rest": rest, "attr": attr}
        elif sig == 'NPC_':
            d = {"esm": esm, "form": fid}
            for ss, sd in parse_subs(payload):
                if ss == 'EDID': d['edid'] = sd.rstrip(b'\0').decode('latin1')
                elif ss == 'ACBS': d['acbs'] = sd.hex()
                elif ss == 'DATA': d['data'] = sd.hex()
                elif ss == 'DNAM': d['dnam'] = sd.hex()
                elif ss == 'CNAM': d['class'] = struct.unpack('<I', sd)[0]
                elif ss == 'TPLT': d['tplt'] = struct.unpack('<I', sd)[0]
            npcs.append(d)
        # CTDA scan in any record
        if b'CTDA' in payload:
            for ss, sd in parse_subs(payload):
                if ss == 'CTDA' and len(sd) >= 20:
                    fn = struct.unpack_from('<I', sd, 8)[0]
                    if fn == 14:
                        p1 = struct.unpack_from('<I', sd, 12)[0]
                        out["ctda14"][str(p1)] += 1
    out["classes"][esm] = classes
    out["npcs"].extend(npcs)

out["ctda14"] = dict(out["ctca14"]) if "ctca14" in out else dict(out["ctda14"])
json.dump(out, open(r"A:\Project\openfo3-re\staging\p9-pop.json", "w"))
print("classes:", {k: len(v) for k, v in out["classes"].items()})
print("npcs:", len(out["npcs"]))
print("ctda fn14 param1 histogram:", dict(sorted(((int(k), v) for k, v in out["ctda14"].items()))))

import sys

path = r'A:\Project\openfo3-int6\crates\fo3_gamebryo_core\src\lib.rs'
data = open(path, 'rb').read().decode('utf-8')
nl = '\r\n' if '\r\n' in data else '\n'
lines = data.split(nl)
out = []
i = 0
resolved = 0
while i < len(lines):
    if lines[i].startswith('<<<<<<<'):
        head_side = []
        i += 1
        while not lines[i].startswith('======='):
            head_side.append(lines[i])
            i += 1
        i += 1
        inc_side = []
        while not lines[i].startswith('>>>>>>>'):
            inc_side.append(lines[i])
            i += 1
        i += 1
        seen = []
        for line in head_side + inc_side:
            stripped = line.rstrip()
            if stripped not in seen:
                seen.append(stripped)
        out.extend(seen)
        resolved += 1
    else:
        out.append(lines[i])
        i += 1
open(path, 'wb').write(nl.join(out).encode('utf-8'))
print('resolved blocks:', resolved)

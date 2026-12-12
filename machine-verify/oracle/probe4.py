import os, sys
H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H); sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))
import gen
from emit import Emitter
probe = Emitter.__new__(Emitter)
jobs = [
 ("src/f3staging/f3blk_00440000_o2.cpp", "KeyArray", "FUN_00555790"),
 ("src/f3staging/f3blk_004c0000_o2.cpp", "Arr_004de010", "FUN_00555790"),
 ("src/f3staging/f3blk_00aa0000_o2.cpp", "ViewerStrings", "FUN_00555790"),
 ("src/gamebryo2.2/corelibs/nianimation/nisequence.cpp", "AHNameArray", "FUN_0096ae90"),
 ("src/gamebryo2.2/corelibs/nimain/nitexturingproperty.cpp", "LinkArray", "FUN_0096ae90"),
 ("src/f3staging/f3blk_00660000_o2.cpp", "List", "FUN_0066bcc0"),
 ("src/f3staging/f3blk_00aa0000_o2.cpp", "FUN_00ab7320_cls", "FUN_00ab7320"),
 ("src/gamebryo2.2/corelibs/nimain/nitimecontroller.cpp", None, "FUN_00a6cc80"),
 ("src/havok/unplaced/hkmap.cpp", "FUN_00cb1930_t", "LookupHashEntry"),
 ("src/f3staging/f3blk_00460000_o2.cpp", "BipedAnim_471570", "FUN_00471570"),
]
for unit, owner, name in jobs:
    try:
        info = gen._whole_info(unit)
    except Exception as e:
        print(unit, "UNIT FAIL", type(e).__name__, str(e)[:60]); continue
    probe.info = info
    if owner is None:
        e = info.functions.get(name)
        if e is None:
            print(unit, "free", name, "NOT FOUND"); continue
        body = " ".join(t.text for t in e["body_toks"]) if e["body_toks"] else None
        print(unit, "| free", name, "| bodied=", e["body_toks"] is not None,
              "| params=", [p[0] for p in e["params"]], "| ret=", e["ret"],
              "| bodyhash=", hash(body) if body else None)
    else:
        e, o2, _v = probe._find_method(owner, name)
        if e is None:
            print(unit, owner, name, "NOT FOUND"); continue
        body = " ".join(t.text for t in e["body_toks"]) if e["body_toks"] else None
        print(unit, "|", o2, "::", name, "| bodied=", e["body_toks"] is not None,
              "| params=", [p[0] for p in e["params"]], "| ret=", e["ret"],
              "| bodyhash=", hash(body) if body else None)

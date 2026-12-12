import json, sys, time
sys.argv = ["driver.py"]
import driver
t0=time.perf_counter()
driver._init("/home/hatch/workspace/openfallout3/machine-verify/gen8/work/adapter.py")
print("init %.1fs" % (time.perf_counter()-t0), flush=True)
row = json.loads(open("data/smoke_rows.jsonl").readline())
print("row", row, flush=True)
t0=time.perf_counter()
found, stage, reason = driver._locate(row)
print("locate %.1fs ->" % (time.perf_counter()-t0), stage, reason, flush=True)
if found:
    cu, cur, du = found
    t0=time.perf_counter()
    try:
        r = cu.convert(cur)
        print("convert %.1fs OK" % (time.perf_counter()-t0), flush=True)
    except Exception as e:
        print("convert %.1fs FAIL" % (time.perf_counter()-t0), type(e).__name__, getattr(e, "reason", e), flush=True)

#!/usr/bin/env python3
"""Classify the 3,389 call/identifier/virtual-dispatch failures from
gen2's coverage_run2.jsonl into concrete call shapes with counts."""
import json
import re
import collections
import sys

SRC = "/home/hatch/workspace/openfallout3/machine-verify/gen2/out/coverage_run2.jsonl"
MY = ("未モデル呼出", "未解決識別子", "仮想呼出(ディスパッチ未対応)",
      "未モデルメソッド呼出")

CRT = {"sqrt", "sqrtf", "strcmp", "strcpy_s", "memcmp", "strncpy", "strcat",
       "strcat_s", "strncpy_s", "strlen", "memcpy", "memset", "memmove",
       "fabs", "fabsf", "abs", "labs", "pow", "powf", "sin", "cos", "tan",
       "atan", "atan2", "exp", "log", "log10", "floor", "ceil", "fmod",
       "strchr", "strstr", "strrchr", "strncmp", "strcpy", "sprintf",
       "snprintf", "_snprintf", "vsnprintf", "sscanf", "atoi", "atof",
       "strtol", "strtoul", "malloc", "free", "realloc", "calloc",
       "qsort", "rand", "srand", "tolower", "toupper", "isdigit",
       "isspace", "isalpha", "memchr", "strncat", "strncasecmp",
       "_stricmp", "stricmp", "wcslen", "wcscpy", "memicmp", "_memicmp"}
WIN32 = {"InterlockedDecrement", "InterlockedIncrement",
         "EnterCriticalSection", "LeaveCriticalSection", "TlsGetValue",
         "TlsSetValue", "GetTickCount", "Sleep", "GetCurrentThreadId",
         "InitializeCriticalSection", "DeleteCriticalSection",
         "QueryPerformanceCounter", "QueryPerformanceFrequency",
         "GetLastError", "SetLastError", "OutputDebugStringA",
         "IsDebuggerPresent", "CreateEventA", "WaitForSingleObject",
         "SetEvent", "ResetEvent", "CloseHandle", "GetModuleHandleA",
         "GetProcAddress", "LoadLibraryA", "FreeLibrary",
         "VirtualAlloc", "VirtualFree", "HeapAlloc", "HeapFree",
         "GetProcessHeap", "MultiByteToWideChar", "WideCharToMultiByte"}
INTRIN = {"_byteswap_ulong", "_byteswap_ushort", "_byteswap_uint64",
          "_ReadWriteBarrier", "_ReadBarrier", "_WriteBarrier", "__assume",
          "__ArrayUnwind", "__CxxFrameHandler3", "_byteswap", "memcpy_s",
          "__intrinsic", "_rotl", "_rotr", "_bswap", "__debugbreak",
          "_AddressOfReturnAddress", "__readcr0"}


def shape_of(row):
    b, r = row["bucket"], row["reason"]
    if b == "未モデル呼出":
        m = re.fullmatch(r"unmodeled call (FUN_[0-9a-fA-F]{8}) \(extern: unit unknown\)", r)
        if m:
            return ("FUN-extern-unit-unknown", m.group(1))
        m = re.fullmatch(r"unmodeled call (FUN_[0-9a-fA-F]{8}) \(extern: not a free function\)", r)
        if m:
            return ("FUN-extern-not-free", m.group(1))
        m = re.fullmatch(r"unmodeled call (FUN_[0-9a-fA-F]{8}) \(extern: declaration only\)", r)
        if m:
            return ("FUN-extern-decl-only", m.group(1))
        m = re.fullmatch(r"unmodeled call (FUN_[0-9a-fA-F]{8})", r)
        if m:
            return ("FUN-plain", m.group(1))
        m = re.fullmatch(r"unmodeled call (DAT_[0-9a-fA-F]{8})", r)
        if m:
            return ("DAT-fnptr-global", m.group(1))
        m = re.fullmatch(r"unmodeled call (\S+)", r)
        if m:
            name = m.group(1)
            if name in CRT:
                return ("named-CRT", name)
            if name in WIN32:
                return ("named-Win32", name)
            if name in INTRIN:
                return ("named-intrinsic", name)
            if name.startswith("Ni") or name.startswith("_Ni"):
                return ("named-Gamebryo", name)
            if name.startswith("fnv_"):
                return ("named-fnv-helper", name)
            return ("named-other", name)
        return ("unparsed", r)
    if b == "未解決識別子":
        m = re.fullmatch(r"unknown identifier (\S+)", r)
        name = m.group(1) if m else r
        if name in ("void", "static_cast", "const_cast", "reinterpret_cast",
                    "dynamic_cast", "sizeof", "this", "operator", "bool",
                    "true", "false", "NULL", "nullptr"):
            return ("ident-keyword", name)
        if re.fullmatch(r"[A-Z][A-Z0-9_]{2,}", name):
            return ("ident-CONSTANT", name)
        if re.fullmatch(r"(unk|m_|DAT_|FUN_).*", name):
            return ("ident-fieldlike-decomp", name)
        return ("ident-fieldlike", name)
    if b == "仮想呼出(ディスパッチ未対応)":
        m = re.fullmatch(r"virtual dispatch (\S+)", r)
        return ("virtual", m.group(1) if m else r)
    if b == "未モデルメソッド呼出":
        return ("method-on-type", r)
    return ("other", r)


def main():
    rows = []
    for line in open(SRC):
        r = json.loads(line)
        if not r["ok"] and r["bucket"] in MY:
            rows.append(r)
    agg = collections.defaultdict(list)
    for r in rows:
        shape, detail = shape_of(r)
        agg[(r["bucket"], shape)].append((r, detail))
    out = {}
    for (b, s), lst in sorted(agg.items(), key=lambda kv: -len(kv[1])):
        details = collections.Counter(d for _r, d in lst)
        out["%s|%s" % (b, s)] = {
            "count": len(lst),
            "details": details.most_common(60),
            "samples": [r["va"] for r, _d in lst[:5]],
        }
        print("%5d  %-28s %-28s top: %s" % (
            len(lst), b, s,
            ", ".join("%s×%d" % (d, c) for d, c in details.most_common(6))))
    print("TOTAL", len(rows))
    with open("/home/hatch/workspace/openfallout3/machine-verify/gen5/classify.json", "w") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""CRLF-preserving edit helper: python3 edit_helper.py <file> <mode> ...
Modes:
  append <textfile>            append text file content (converted to CRLF) at EOF
  replace <oldfile> <newfile>  replace exact text (LF in files, CRLF in target)
"""
import sys

def to_crlf(s: str) -> str:
    return s.replace("\r\n", "\n").replace("\n", "\r\n")

def main():
    path, mode = sys.argv[1], sys.argv[2]
    with open(path, "rb") as f:
        data = f.read().decode("utf-8")
    if mode == "append":
        add = open(sys.argv[3], encoding="utf-8").read()
        if not data.endswith("\r\n"):
            data += "\r\n"
        data += to_crlf(add)
    elif mode == "replace":
        old = open(sys.argv[3], encoding="utf-8").read()
        new = open(sys.argv[4], encoding="utf-8").read()
        old_c, new_c = to_crlf(old), to_crlf(new)
        if old_c not in data:
            print("OLD TEXT NOT FOUND in", path)
            sys.exit(1)
        if data.count(old_c) > 1:
            print("OLD TEXT AMBIGUOUS in", path)
            sys.exit(1)
        data = data.replace(old_c, new_c)
    with open(path, "wb") as f:
        f.write(data.encode("utf-8"))
    print("OK", path, mode)

if __name__ == "__main__":
    main()

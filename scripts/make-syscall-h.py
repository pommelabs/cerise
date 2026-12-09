#!/usr/bin/env python3
"""Writes sdk/iPhoneOS.sdk/usr/include/sys/syscall.h from XNU's
bsd/kern/syscalls.master (Apple's open-source kernel, APSL 2.0):

    curl -O https://raw.githubusercontent.com/apple-oss-distributions/xnu/main/bsd/kern/syscalls.master
    scripts/make-syscall-h.py syscalls.master

Every numbered system call gets SYS_<name>; unused slots (nosys, enosys)
get none. Run make-c-modulemap.py and make-simulator-sdk.sh afterwards.
"""
import os
import re
import sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
out = os.path.join(root, "sdk", "iPhoneOS.sdk", "usr", "include", "sys", "syscall.h")

names, seen, top = [], set(), 0
for line in open(sys.argv[1]):
    m = re.match(r"^(\d+)\s+\S+\s+\S+\s+\{\s*(.*?)\s*\}", line)
    if not m:
        continue
    number = int(m.group(1))
    top = max(top, number)
    f = re.search(r"([A-Za-z_]\w*)\s*\(", m.group(2))
    if not f or f.group(1) in ("nosys", "enosys") or f.group(1) in seen:
        continue
    seen.add(f.group(1))
    names.append(f"#define\tSYS_{f.group(1)}\t{number}")

with open(out, "w") as h:
    h.write(
        "/* cerise: <sys/syscall.h>, the BSD system call numbers, for syscall(2).\n"
        "   Generated from bsd/kern/syscalls.master in XNU, Apple's open-source\n"
        "   kernel (APSL 2.0, github.com/apple-oss-distributions/xnu), by\n"
        "   scripts/make-syscall-h.py. syscall(2) is deprecated on iOS; code such\n"
        "   as glog only names the numbers. */\n"
        "#ifndef _CERISE_SYS_SYSCALL_H_\n#define _CERISE_SYS_SYSCALL_H_\n\n"
    )
    h.write("\n".join(names))
    h.write(f"\n#define\tSYS_MAXSYSCALL\t{top + 1}\n\n#endif\n")

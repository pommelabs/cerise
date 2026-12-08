#!/usr/bin/env python3
"""Checks that Objective-C classes carry the iOS version Apple's public
documentation gives for them, so apps built for an older iOS weak-link
classes that are newer than their deployment target.

A class reference without an availability attribute is a strong
reference: an iOS 10 app that names a class from iOS 11 fails to launch
(dyld cannot bind it), instead of seeing nil.

    scripts/doc-availability.py fetch   # refresh scripts/data/ios-introduced.json
    scripts/doc-availability.py check   # compare the headers with it (CI)
    scripts/doc-availability.py fix     # add or correct API_AVAILABLE(ios(...))

Source: the "introduced" iOS version on each class's page of Apple's public
developer documentation (developer.apple.com/documentation/<framework>/<class>),
read from the JSON those pages load. Classes Apple does not document are
left alone.
"""
import concurrent.futures
import json
import os
import re
import sys
import urllib.request

import yaml

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SDK = os.path.join(ROOT, "sdk/iPhoneOS.sdk")
FRAMEWORKS = os.path.join(SDK, "System/Library/Frameworks")
DATA = os.path.join(ROOT, "scripts/data/ios-introduced.json")
# Older iOS versions than this need no attribute: nothing below it can be a
# deployment target.
FLOOR = (10, 0)

yaml.add_multi_constructor("!", lambda loader, suffix, node: loader.construct_mapping(node, deep=True))


def classes():
    """(framework, class) for every class a framework stub exports."""
    out = []
    for fw in sorted(os.listdir(FRAMEWORKS)):
        name = fw[:-len(".framework")]
        tbd = os.path.join(FRAMEWORKS, fw, name + ".tbd")
        if not os.path.exists(tbd):
            continue
        doc = yaml.load(open(tbd), yaml.Loader)
        for e in doc.get("exports") or []:
            for c in e.get("objc-classes") or []:
                out.append((name, c))
    return sorted(set(out))


def fetch_one(fw, cls):
    url = f"https://developer.apple.com/tutorials/data/documentation/{fw.lower()}/{cls.lower()}.json"
    try:
        with urllib.request.urlopen(url, timeout=30) as r:
            d = json.load(r)
    except Exception:
        return None
    for p in d.get("metadata", {}).get("platforms", []):
        if p.get("name") == "iOS" and p.get("introducedAt"):
            return p["introducedAt"]
    return None


def fetch():
    todo = classes()
    with concurrent.futures.ThreadPoolExecutor(16) as pool:
        found = list(pool.map(lambda fc: fetch_one(*fc), todo))
    data = {}
    for (fw, cls), v in zip(todo, found):
        if v:
            data.setdefault(fw, {})[cls] = v
    os.makedirs(os.path.dirname(DATA), exist_ok=True)
    with open(DATA, "w") as f:
        json.dump(data, f, indent=1, sort_keys=True)
        f.write("\n")
    print(f"{sum(map(len, data.values()))} of {len(todo)} classes documented")


def version(v):
    return tuple(int(x) for x in v.split("."))[:2] + ((0,) if "." not in v else ())


# An @interface (not a category) and the line before it, where its
# attributes go.
IFACE = re.compile(r"^([^\n]*\n)?@interface (\w+)\b(?!\s*\()", re.M)


def headers(fw):
    d = os.path.join(FRAMEWORKS, fw + ".framework", "Headers")
    if os.path.isdir(d):
        for n in sorted(os.listdir(d)):
            if n.endswith(".h"):
                yield os.path.join(d, n)


def ios_version(attr):
    m = re.search(r"ios\(([\d.]+)\)", attr or "")
    return m.group(1) if m else None


def run(fix):
    data = json.load(open(DATA))
    problems = 0
    for fw, known in sorted(data.items()):
        for h in headers(fw):
            text = open(h).read()

            def repl(m):
                nonlocal problems
                prev, cls = m.group(1) or "", m.group(2)
                want = known.get(cls)
                if not want or version(want) <= FLOOR:
                    return m.group(0)
                attr = prev if "API_AVAILABLE(" in prev and not prev.rstrip().endswith(";") else ""
                have = ios_version(attr)
                if have and version(have) == version(want):
                    return m.group(0)
                problems += 1
                rel = os.path.relpath(h, ROOT)
                print(f"{rel}: {cls} is iOS {want} in Apple's documentation, header says {have or 'nothing'}")
                if attr and not have:
                    return m.group(0)  # an attribute for other platforms only; fix by hand
                if have:
                    return prev.replace(f"ios({have})", f"ios({want})") + m.group(0)[len(prev):]
                return prev + f"API_AVAILABLE(ios({want}))\n" + m.group(0)[len(prev):]

            new = IFACE.sub(repl, text)
            if fix and new != text:
                open(h, "w").write(new)
    if problems and not fix:
        sys.exit(f"{problems} classes lack their iOS version; run scripts/doc-availability.py fix")
    print("ok" if not problems else f"fixed {problems}")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "check"
    if cmd == "fetch":
        fetch()
    else:
        run(cmd == "fix")

#!/usr/bin/env python3
"""Checks that Objective-C classes, methods and properties carry the iOS
version Apple's public documentation gives for them, so apps built for an
older iOS weak-link classes that are newer than their deployment target,
and clang warns when they call a newer method without an @available check.

A class reference without an availability attribute is a strong
reference: an iOS 10 app that names a class from iOS 11 fails to launch
(dyld cannot bind it), instead of seeing nil. An untagged method from
iOS 11 compiles silently and raises "unrecognized selector" on iOS 10.

    scripts/doc-availability.py fetch   # refresh scripts/data/ios-introduced.json
    scripts/doc-availability.py check   # compare the headers with it (CI)
    scripts/doc-availability.py fix     # add or correct API_AVAILABLE(ios(...))
    scripts/doc-availability.py fetch-c # refresh scripts/data/ios-introduced-c.json

C functions and constants (the exported data symbols and functions in each
framework's stub) are tagged too: a constant newer than the device's iOS
that isn't weak-linked stops the app from launching, as dyld binds data
when it loads the app, and an untagged function fails when first called.
Their versions come from the same documentation, found through each
framework's navigator index (/tutorials/data/index/<framework>), whose
Objective-C tree names every documented C symbol.

Source: the "introduced" iOS version on each class's and member's page of
Apple's public developer documentation
(developer.apple.com/documentation/<framework>/<class>), read from the JSON
those pages load, with the member's Objective-C name from its Objective-C
variant. Only versions after iPhone OS 3.1 (the SDK's minimum deployment
target) are kept, and members only where they are newer than their class. Symbols Apple does not document are left alone.
"""
import concurrent.futures
import json
import os
import re
import sys
import urllib.error
import urllib.request

import yaml

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SDK = os.path.join(ROOT, "sdk/iPhoneOS.sdk")
FRAMEWORKS = os.path.join(SDK, "System/Library/Frameworks")
DATA = os.path.join(ROOT, "scripts/data/ios-introduced.json")
MEMBERS = os.path.join(ROOT, "scripts/data/ios-introduced-members.json")
C_SYMBOLS = os.path.join(ROOT, "scripts/data/ios-introduced-c.json")
# Older iOS versions than this need no attribute: nothing below it can be a
# deployment target (armv6's first, iPhone OS 3.1).
FLOOR = (3, 1)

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


def get_json(path):
    url = f"https://developer.apple.com/tutorials/data{path}.json"
    for _ in range(3):
        try:
            with urllib.request.urlopen(url, timeout=30) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
        except Exception:
            pass
    return None


def objc_member(path):
    """(Objective-C name, iOS version) of a member's page."""
    d = get_json(path)
    if not d:
        return None
    meta = dict(d.get("metadata", {}))
    for o in d.get("variantOverrides", []):
        for p in o.get("patch", []):
            if p.get("path", "").startswith("/metadata/") and p.get("op") == "replace":
                meta[p["path"][len("/metadata/"):]] = p["value"]
    ios = next((p.get("introducedAt") for p in meta.get("platforms", []) if p.get("name") == "iOS"), None)
    if meta.get("symbolKind") not in ("method", "property", "instm", "clm", "instp") or not ios:
        return None
    return meta.get("title"), ios


def fetch_members(known):
    """Members newer than the floor and than their class, by class."""
    def members(fc):
        # A class's members are on its page and on the topic group pages
        # it links to (UIColor's standard colors, for example).
        fw, cls = fc
        prefix = f"/documentation/{fw.lower()}/{cls.lower()}/"
        found, seen = set(), set()
        pages = [f"/documentation/{fw.lower()}/{cls.lower()}"]
        for depth in range(3):
            groups = []
            for page in pages:
                if page in seen:
                    continue
                seen.add(page)
                d = get_json(page) or {}
                for r in d.get("references", {}).values():
                    url = r.get("url", "")
                    if r.get("kind") == "symbol" and url.startswith(prefix) \
                            and "/" not in url[len(prefix):]:
                        found.add(url)
                    elif r.get("role") == "collectionGroup" and url.startswith("/documentation/"):
                        groups.append(url)
            pages = groups
        return sorted(found)
    todo = [(fw, c) for fw, cs in known.items() for c in cs]
    with concurrent.futures.ThreadPoolExecutor(32) as pool:
        urls = list(pool.map(members, todo))
        jobs = [(fc, u) for fc, us in zip(todo, urls) for u in us]
        found = list(pool.map(lambda j: objc_member(j[1]), jobs))
    out = {}
    for ((fw, cls), _), r in zip(jobs, found):
        if not r or not r[0]:
            continue
        name, v = r
        if version(v) <= FLOOR or version(v) <= version(known[fw][cls]):
            continue
        out.setdefault(cls, {})[name] = v
    with open(MEMBERS, "w") as f:
        json.dump(out, f, indent=1, sort_keys=True)
        f.write("\n")
    print(f"{sum(map(len, out.values()))} members newer than iOS {FLOOR[0]}.{FLOOR[1]} and their class, of {len(jobs)}")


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
    fetch_members(data)


def version(v):
    return tuple(int(x) for x in v.split("."))[:2] + ((0,) if "." not in v else ())


# An @interface (not a category) and the line before it, where its
# attributes go.
IFACE = re.compile(r"^([^\n]*\n)?@interface (\w+)\b(?!\s*\()", re.M)


def headers(fw):
    """A framework's headers, subdirectories included (OpenGLES's ES3/)."""
    d = os.path.join(FRAMEWORKS, fw + ".framework", "Headers")
    for root, dirs, names in os.walk(d):
        dirs.sort()
        for n in sorted(names):
            if n.endswith(".h"):
                yield os.path.join(root, n)


def ios_version(attr):
    # API_AVAILABLE(ios(8.0)), else API_DEPRECATED("...", ios(8.0, 17.0)).
    m = re.search(r"API_AVAILABLE\([^;]*?ios\(([\d.]+)\)", attr or "") \
        or re.search(r"ios\(([\d.]+)\s*[,)]", attr or "")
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
    members = run_members(fix)
    c = run_c(fix)
    if (problems or members or c) and not fix:
        sys.exit(f"{problems} classes, {members} methods or properties and {c} C functions "
                 "or constants lack their iOS version; run scripts/doc-availability.py fix")
    print("ok" if not problems + members + c
          else f"fixed {problems} classes, {members} members, {c} C symbols")


CONTEXT = re.compile(r"^@interface (\w+)\b")
MACROS = r"(?:\s*[A-Z][A-Z0-9_]*(?:\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))?)*"
PROPERTY = re.compile(r"^@property\b.*?(?:\(\^(\w+)\)\s*\([^;]*\)|\b(\w+))" + MACROS + r"\s*;\s*$")


def balanced(text, i):
    """Index after the parenthesised group starting at text[i] == "("."""
    depth = 0
    for j in range(i, len(text)):
        depth += {"(": 1, ")": -1}.get(text[j], 0)
        if depth == 0:
            return j + 1
    return len(text)


def selector(line):
    """The selector a one-line method declaration declares, or None."""
    t = line.strip()
    if not t or t[0] not in "-+":
        return None
    i = t.find("(")
    if i < 0:
        return None
    i = balanced(t, i)
    parts = []
    while True:
        m = re.compile(r"\s*(\w*)\s*(:)?").match(t, i)
        if not m or not m.group(1) and not m.group(2):
            break
        if not m.group(2):
            if not parts:
                parts.append(m.group(1))
            break
        parts.append(m.group(1) + ":")
        i = m.end()
        m2 = re.compile(r"\s*\(").match(t, i)
        if m2:
            i = balanced(t, m2.end() - 1)
        m3 = re.compile(r"\s*\w+").match(t, i)  # the parameter name
        if m3:
            i = m3.end()
        if re.compile(r"\s*,\s*\.\.\.").match(t, i):
            break
    return "".join(parts) if parts else None


def run_members(fix):
    members = json.load(open(MEMBERS))
    problems = 0
    for fw in sorted(os.listdir(FRAMEWORKS)):
        for h in headers(fw[:-len(".framework")]):
            lines = open(h).read().split("\n")
            cls, changed = None, False
            for n, line in enumerate(lines):
                m = CONTEXT.match(line)
                if m:
                    cls = m.group(1)
                    continue
                if line.startswith("@end") or line.startswith("@protocol"):
                    cls = None
                    continue
                known = members.get(cls) if cls else None
                if not known or not line.rstrip().endswith(";"):
                    continue
                if line.lstrip().startswith("@property"):
                    p = PROPERTY.match(line.strip())
                    name = p and (p.group(1) or p.group(2))
                else:
                    name = selector(line)
                want = known.get(name) if name else None
                if not want:
                    continue
                have = ios_version(line)
                if have and version(have) >= version(want):
                    continue
                if "API_AVAILABLE(" in line and not have:
                    continue  # other platforms only; fix by hand
                problems += 1
                print(f"{os.path.relpath(h, ROOT)}:{n + 1}: {cls} {name} is iOS {want}, header says {have or 'nothing'}")
                if have:
                    lines[n] = line.replace(f"ios({have})", f"ios({want})")
                else:
                    body = line.rstrip()[:-1].rstrip()
                    lines[n] = f"{body} API_AVAILABLE(ios({want}));"
                changed = True
            if fix and changed:
                open(h, "w").write("\n".join(lines))
    return problems


def exported_symbols(fw):
    """The C symbols (without the leading underscore) a framework's stub exports."""
    tbd = os.path.join(FRAMEWORKS, fw + ".framework", fw + ".tbd")
    if not os.path.exists(tbd):
        return set()
    doc = yaml.load(open(tbd), yaml.Loader)
    out = set()
    for e in (doc.get("exports") or []) + (doc.get("re-exports") or []):
        for sym in e.get("symbols") or []:
            if sym.startswith("_"):
                out.add(sym[1:])
    return out


# Versions the documentation gets wrong, by framework and version, with
# the names that version is right for. JavaScriptCore's C API is
# documented as iOS 16.0, but it is the API the framework shipped with in
# iOS 7 (JSGlobalContextCreate and its neighbours are documented as 7.0);
# only the inspectable calls are from iOS 16.
DOC_ERRORS = {
    ("JavaScriptCore", "16.0"): {"JSGlobalContextIsInspectable", "JSGlobalContextSetInspectable"},
}


def fetch_c():
    """Documented C functions and constants newer than the floor, by framework."""
    fws = sorted(f[:-len(".framework")] for f in os.listdir(FRAMEWORKS) if f.endswith(".framework"))

    def documented(fw):
        exported = exported_symbols(fw)
        try:
            url = f"https://developer.apple.com/tutorials/data/index/{fw.lower()}"
            with urllib.request.urlopen(url, timeout=60) as r:
                d = json.load(r)
        except Exception:
            d = {}
        found = {}

        def walk(nodes):
            for n in nodes:
                if n.get("type") in ("var", "func") and n.get("title") in exported and n.get("path"):
                    found.setdefault(n["title"], n["path"])
                walk(n.get("children") or [])
        walk((d.get("interfaceLanguages") or {}).get("occ") or [])
        return [(fw, name, path) for name, path in sorted(found.items())]

    with concurrent.futures.ThreadPoolExecutor(16) as pool:
        jobs = [j for js in pool.map(documented, fws) for j in js]

        def introduced(job):
            d = get_json(job[2]) or {}
            return next((p.get("introducedAt") for p in d.get("metadata", {}).get("platforms", [])
                         if p.get("name") == "iOS"), None)
        found = list(pool.map(introduced, jobs))
    out = {}
    for (fw, name, _), v in zip(jobs, found):
        if (fw, v) in DOC_ERRORS and name not in DOC_ERRORS[fw, v]:
            continue
        if v and version(v) > FLOOR:
            out.setdefault(fw, {})[name] = v
    with open(C_SYMBOLS, "w") as f:
        json.dump(out, f, indent=1, sort_keys=True)
        f.write("\n")
    print(f"{sum(map(len, out.values()))} C symbols newer than iOS {FLOOR[0]}.{FLOOR[1]}, of {len(jobs)} documented")


def run_c(fix):
    """Tags the declaration of each C function and constant in C_SYMBOLS."""
    if not os.path.exists(C_SYMBOLS):
        return 0
    data = json.load(open(C_SYMBOLS))
    problems = 0
    for fw, known in sorted(data.items()):
        for h in headers(fw):
            text = open(h).read()
            new = text
            for name, want in sorted(known.items()):
                # A declaration: the name, then its parameters or the end of
                # the declaration, up to the next ";" with no body between.
                for m in reversed(list(re.finditer(r"^([^\n#/]*)\b" + re.escape(name) + r"\s*(\(|;|\b[A-Z_]+)", new, re.M))):
                    line, at = m.group(1), m.start() + len(m.group(1))
                    # A declaration starts its line: with an export macro
                    # (UIKIT_EXTERN, GL_API, ...) or, inside the
                    # extern "C" blocks CoreFoundation-style headers use,
                    # with the return type.
                    if not line or line[0].isspace() or line.lstrip().startswith(("typedef", "return")):
                        continue
                    end = new.find(";", at)
                    if end < 0 or "{" in new[at:end] or "}" in new[at:end]:
                        continue
                    stmt = new[m.start():end]
                    have = ios_version(stmt)
                    if have and version(have) >= version(want):
                        continue
                    if "API_AVAILABLE(" in stmt and not have:
                        continue  # other platforms only; fix by hand
                    problems += 1
                    print(f"{os.path.relpath(h, ROOT)}: {name} is iOS {want}, header says {have or 'nothing'}")
                    if have:
                        new = new[:m.start()] + stmt.replace(f"ios({have}", f"ios({want}", 1) + new[end:]
                    else:
                        new = new[:end].rstrip() + f" API_AVAILABLE(ios({want}))" + new[end:]
            if fix and new != text:
                open(h, "w").write(new)
    return problems


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "check"
    if cmd == "fetch":
        fetch()
    elif cmd == "fetch-c":
        fetch_c()
    elif cmd == "fetch-members":
        fetch_members(json.load(open(DATA)))
    else:
        run(cmd == "fix")

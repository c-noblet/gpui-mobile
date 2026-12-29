#!/usr/bin/env python3
# Modified by gpui-pocket (c-noblet/gpui-pocket).
"""Checks the JNI symbols and class names of the Rust side against the Kotlin and Java sources."""

import pathlib
import re
import sys

PKG = "io.github.c_noblet.gpui_pocket"
root = pathlib.Path(__file__).resolve().parent.parent
errors = []


def mangle(name):
    return name.replace("_", "_1").replace(".", "_").replace("$", "_00024")


classes, natives = {}, set()
for path in sorted([*root.glob("src/**/*.java"), *root.glob("src/**/*.kt")]):
    text = path.read_text()
    package = re.search(r"^package\s+([\w.]+)", text, re.M).group(1)
    folder = "java/" + PKG.replace(".", "/")
    if package != PKG or not path.parent.as_posix().endswith(folder):
        errors.append(f"bad package or folder: {path.relative_to(root)} {package}")
    name = f"{PKG}.{path.stem}"
    classes[name] = path
    declared = (
        r"\bexternal\s+fun\s+(\w+)"
        if path.suffix == ".kt"
        else r"\bnative\s+[\w.\[\]<>]+\s+(\w+)\s*\("
    )
    for found in re.finditer(declared, text):
        natives.add(f"Java_{mangle(name)}_{mangle(found.group(1))}")

rust = list(root.glob("src/**/*.rs"))
exports = {s for p in rust for s in re.findall(r"\bfn\s+(Java_\w+)", p.read_text())}
errors += [f"native without Rust export: {s}" for s in sorted(natives - exports)]
errors += [f"Rust export without native: {s}" for s in sorted(exports - natives)]

# Class names written as strings, in Rust, Kotlin, Java, manifests and ProGuard files.
named = 0
scanned = [*rust, *classes.values()]
scanned += [p for g in ("*.xml", "*.pro") for p in root.glob(f"example/android/**/{g}")]
written = re.compile(
    r'io[./]github[./]c_noblet[./]gpui_pocket[./](Gpui\w+)|createPackageView\(\s*activity,\s*"(\w+)"'
)
for path in scanned:
    if "build" in path.relative_to(root).parts:
        continue
    for found in written.finditer(path.read_text()):
        name = f"{PKG}.{found.group(1) or found.group(2)}"
        named += 1
        if name not in classes:
            errors.append(f"unknown class {name} in {path.relative_to(root)}")

print(f"{len(classes)} classes, {len(natives)} natives, {len(exports)} exports, {named} class names")
for error in errors:
    print(error)
sys.exit(1 if errors or not natives else 0)

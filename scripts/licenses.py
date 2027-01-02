#!/usr/bin/env python3
"""Writes THIRD_PARTY_LICENSES.txt: the notices that must travel with every copy
of the program. With --check, fails if the file is out of date."""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "THIRD_PARTY_LICENSES.txt"
NAMES = ("license", "licence", "copying", "notice", "copyright", "unlicense")
RULE = "=" * 78


def text_of(path):
    return path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()


def packages():
    """Every crate linked into a build, on any platform; not the test-only ones."""
    run = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    )
    data = json.loads(run.stdout)
    by_id = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    root = data["resolve"]["root"]
    seen, queue = set(), [root]
    while queue:
        for dep in nodes[queue.pop()]["deps"]:
            normal = any(k["kind"] is None for k in dep["dep_kinds"])
            if normal and dep["pkg"] not in seen:
                seen.add(dep["pkg"])
                queue.append(dep["pkg"])
    return sorted((by_id[i] for i in seen), key=lambda p: (p["name"], p["version"]))


def build():
    # Identical texts are printed once, under the names of all who use them.
    texts, without = {}, []
    for package in packages():
        folder = pathlib.Path(package["manifest_path"]).parent
        who = f"{package['name']} {package['version']} ({package['license']})"
        found = sorted(
            p for p in folder.rglob("*")
            if p.is_file() and p.suffix != ".rs"
            and (p.name.lower().startswith(NAMES)
                 or p.parent.name == "fonts" and p.suffix == ".txt")
        )
        for path in found:
            texts.setdefault(text_of(path), []).append(
                f"{who}: {path.relative_to(folder).as_posix()}"
            )
        if not found:
            authors = ", ".join(package["authors"]) or "its authors"
            where = package["repository"] or "no repository listed"
            without.append(f"{who}\n    Copyright: {authors}\n    Source: {where}")

    parts = [
        "Third-party notices for OrbitCalc.\n\n"
        "OrbitCalc includes the work listed here. Each keeps its own license;\n"
        "where a crate offers a choice, any of the offered licenses may apply.\n"
        "Nobody listed here endorses OrbitCalc."
    ]

    def section(title, body):
        parts.append(f"{RULE}\n{title}\n{RULE}\n\n{body}")

    section(
        "Atmosphere density table: transcription from\n"
        "SatelliteToolboxAtmosphericModels.jl (values of Vallado, table 8-4)",
        text_of(ROOT / "packaging/third_party/SatelliteToolboxAtmosphericModels.txt"),
    )
    section(
        "The Rust standard library (MIT OR Apache-2.0)",
        "Copyright (c) The Rust Project Developers. https://github.com/rust-lang/rust",
    )
    if without:
        section(
            "Crates published without a license file.\n"
            "The texts of MIT and Apache-2.0 follow at the end.",
            "\n".join(without),
        )
    for text, users in sorted(texts.items(), key=lambda item: item[1][0]):
        section("\n".join(users), text)
    section(
        "MIT License (for the crates above that ship no file)",
        "Permission is hereby granted, free of charge, to any person obtaining a copy\n"
        "of this software and associated documentation files (the \"Software\"), to deal\n"
        "in the Software without restriction, including without limitation the rights\n"
        "to use, copy, modify, merge, publish, distribute, sublicense, and/or sell\n"
        "copies of the Software, and to permit persons to whom the Software is\n"
        "furnished to do so, subject to the following conditions:\n\n"
        "The above copyright notice and this permission notice shall be included in all\n"
        "copies or substantial portions of the Software.\n\n"
        "THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR\n"
        "IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,\n"
        "FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE\n"
        "AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER\n"
        "LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,\n"
        "OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE\n"
        "SOFTWARE.",
    )
    section("Apache License 2.0", text_of(ROOT / "LICENSE"))
    return "\n\n".join(parts) + "\n"


def main():
    new = build()
    if "--check" in sys.argv[1:]:
        if not OUTPUT.exists() or OUTPUT.read_text(encoding="utf-8") != new:
            sys.exit("THIRD_PARTY_LICENSES.txt is out of date: run scripts/licenses.py")
    else:
        OUTPUT.write_text(new, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()

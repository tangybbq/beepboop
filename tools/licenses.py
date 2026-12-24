#!/usr/bin/env python3
"""Print the license texts of every library built into the program.

Usage: licenses.py TARGET, such as x86_64-pc-windows-msvc.
"""

import json
import pathlib
import re
import subprocess
import sys

NAMES = re.compile(r"(licen[sc]e|copying|copyright|notice|ofl|ufl)", re.IGNORECASE)
SKIP = {".rs", ".toml", ".json", ".html", ".ttf", ".otf", ".py", ".sh"}


def license_files(root):
    for path in sorted(root.rglob("*")):
        if path.is_file() and NAMES.match(path.name) and path.suffix not in SKIP:
            yield path


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--locked", "--format-version=1"]
            + ["--filter-platform", sys.argv[1]]
        )
    )
    used = {node["id"] for node in metadata["resolve"]["nodes"]}
    ours = set(metadata["workspace_members"])
    packages = [p for p in metadata["packages"] if p["id"] in used - ours]

    print("Beep Boop is built with the libraries below, under these licenses.")
    for package in sorted(packages, key=lambda p: (p["name"], p["version"])):
        print(f"\n{'=' * 78}\n{package['name']} {package['version']}")
        print(f"License: {package['license'] or 'see below'}")
        if package["repository"]:
            print(package["repository"])
        files = list(license_files(pathlib.Path(package["manifest_path"]).parent))
        if not files:
            if "Apache-2.0" not in (package["license"] or ""):
                sys.exit(f"{package['name']}: no license text to include")
            print("Used under Apache-2.0, whose text is at the end.")
        for path in files:
            text = path.read_text(encoding="utf-8", errors="replace").strip()
            print(f"\n--- {path.name} ---\n\n{text}")

    apache = pathlib.Path(__file__).parent.parent / "LICENSE-APACHE"
    print(f"\n{'=' * 78}\nApache License 2.0\n")
    print(apache.read_text(encoding="utf-8").strip("\n"))


if __name__ == "__main__":
    main()

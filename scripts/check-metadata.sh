#!/usr/bin/env bash
set -euo pipefail

# Verify version, MSRV, and XML policy metadata consistency across the repository.

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${PROJECT_ROOT}"

python3 - <<'PY'
import pathlib
import re
import sys
import tomllib
import xml.etree.ElementTree as ET

errors: list[str] = []

def fail(msg: str) -> None:
    errors.append(msg)

# 1. Read Cargo.toml workspace version & rust-version (MSRV)
cargo_path = pathlib.Path("Cargo.toml")
with cargo_path.open("rb") as f:
    cargo_data = tomllib.load(f)

workspace_pkg = cargo_data.get("workspace", {}).get("package", {})
cargo_version = workspace_pkg.get("version")
cargo_msrv = workspace_pkg.get("rust-version")

if not cargo_version:
    fail("Cargo.toml: missing [workspace.package].version")
if not cargo_msrv:
    fail("Cargo.toml: missing [workspace.package].rust-version")

# 2. Read packaging/rpm/gihomo.spec Version and BuildRequires: rust >= ...
spec_path = pathlib.Path("packaging/rpm/gihomo.spec")
spec_text = spec_path.read_text(encoding="utf-8")

spec_ver_match = re.search(r"^Version:\s*(\S+)\s*$", spec_text, re.MULTILINE)
spec_version = spec_ver_match.group(1) if spec_ver_match else None
if not spec_version:
    fail(f"{spec_path}: missing Version field")

spec_rust_match = re.search(r"^BuildRequires:\s*rust\s*>=\s*(\S+)\s*$", spec_text, re.MULTILINE)
spec_msrv = spec_rust_match.group(1) if spec_rust_match else None
if not spec_msrv:
    fail(f"{spec_path}: missing 'BuildRequires: rust >= <version>'")

# 3. Read packaging/arch/PKGBUILD pkgver
pkgbuild_path = pathlib.Path("packaging/arch/PKGBUILD")
pkgbuild_text = pkgbuild_path.read_text(encoding="utf-8")

pkgbuild_ver_match = re.search(r"^pkgver=([^\s#]+)\s*$", pkgbuild_text, re.MULTILINE)
pkgbuild_version = pkgbuild_ver_match.group(1).strip("'\"") if pkgbuild_ver_match else None
if not pkgbuild_version:
    fail(f"{pkgbuild_path}: missing pkgver field")

# 4. Read latest <release version="..."> from data/art.artforge.Gihomo.metainfo.xml.in
metainfo_path = pathlib.Path("data/art.artforge.Gihomo.metainfo.xml.in")
metainfo_version = None
try:
    metainfo_root = ET.parse(metainfo_path).getroot()
    releases = metainfo_root.findall("./releases/release")
    if not releases:
        fail(f"{metainfo_path}: missing <releases>/<release> entries")
    else:
        metainfo_version = releases[0].attrib.get("version")
        if not metainfo_version:
            fail(f"{metainfo_path}: latest <release> is missing version attribute")
except ET.ParseError as exc:
    fail(f"{metainfo_path}: invalid XML: {exc}")

# 5. Validate version consistency
versions = {
    "Cargo.toml [workspace.package].version": cargo_version,
    "packaging/rpm/gihomo.spec Version": spec_version,
    "packaging/arch/PKGBUILD pkgver": pkgbuild_version,
    "data/art.artforge.Gihomo.metainfo.xml.in latest <release>": metainfo_version,
}
if all(v is not None for v in versions.values()):
    unique_versions = set(versions.values())
    if len(unique_versions) != 1:
        details = "\n".join(f"  - {label}: {val}" for label, val in versions.items())
        fail(f"Version mismatch detected:\n{details}")

# 6. Validate MSRV consistency
if cargo_msrv is not None and spec_msrv is not None and cargo_msrv != spec_msrv:
    fail(
        "Rust MSRV mismatch detected:\n"
        f"  - Cargo.toml [workspace.package].rust-version: {cargo_msrv}\n"
        f"  - packaging/rpm/gihomo.spec BuildRequires rust >=: {spec_msrv}"
    )

# 7. Validate Polkit policy XML well-formedness
policy_path = pathlib.Path("data/art.artforge.Gihomo.policy")
try:
    ET.parse(policy_path)
except ET.ParseError as exc:
    fail(f"{policy_path}: invalid XML: {exc}")

if errors:
    print("Metadata check FAILED:", file=sys.stderr)
    for err in errors:
        print(f"ERROR: {err}", file=sys.stderr)
    sys.exit(1)

print(
    f"Metadata check OK: version={cargo_version}, "
    f"rust-version={cargo_msrv}, "
    f"policy={policy_path} valid XML"
)
PY

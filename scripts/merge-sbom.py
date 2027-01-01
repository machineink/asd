#!/usr/bin/env python3
"""Put several CycloneDX files into one, with each component once.

    scripts/merge-sbom.py OUT IN...

The first file says what it is about. The same package can be in several, and then the first wins.
"""
import json
import sys

out, first, *rest = sys.argv[1:]
bom = json.load(open(first))
parts = {c.get("purl") or c["bom-ref"]: c for c in bom["components"]}
depends = {d["ref"]: d for d in bom.get("dependencies", [])}
for path in rest:
    other = json.load(open(path))
    # What each one is about is a component of the whole.
    for c in [other["metadata"]["component"], *other["components"]]:
        parts.setdefault(c.get("purl") or c["bom-ref"], c)
    for d in other.get("dependencies", []):
        depends.setdefault(d["ref"], d)
bom["components"] = list(parts.values())
bom["dependencies"] = list(depends.values())
names = {c["name"] for c in parts.values()}
for must in ("doltlite", "axum", "asd-server", "react"):
    assert must in names, f"{must} is missing"
json.dump(bom, open(out, "w"), indent=1)
print(f"{len(parts)} components")

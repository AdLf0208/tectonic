#!/usr/bin/env python3
"""Gate-first expressibility + vanilla-copy audit for Tectonic overlay packs.

Per physical overlay directory in the jar this reports, from the jar and
the prepared 26.3 vanilla resources (never from names):
  * the pack.mcmeta declaration (section, formats, conditions) and
    whether the directory is referenced at all (active as shipped);
  * namespaces touched and every file's size + sha256 prefix;
  * vanilla-copy verdicts: raw byte-identical to the same-path prepared
    26.3 file, canonical-identical (after the census normalisation), or
    neither (the 120-byte subtree census itself lives in
    tools/audit_overlays.py / tools/census_vanilla.py);
  * the `type`s named, split into density-function types, placement
    types and everything else.

It then measures the pin surfaces the packs would need, by searching
the pinned SDK sources and the pin's worldgen decoders:
  * Registrar methods present in horizon-mod-vocab (structure type,
    chunk generator, biome source, density-function type, feature type)
    and the placement-modifier registrar (measured, never assumed);
  * whole-pack contribution surfaces (add_pack_finders / PackRegistration
    / always_active, data_pack_files) in the SDK;
  * density-function and placement-modifier type strings the pin's
    decoders accept (lithostitched:fast_noise, lithostitched:cellular,
    tectonic:height_stabilized_count);
  * any datapack-overlay condition handling (`neoforge:overlays`,
    `tectonic:config`) in the SDK;
  * the package namespace fence (horizon-mod-package content.rs).

`--sdk`/`--pin` re-measure another pin (the slice-9 re-verification ran
11cd443 and 7ec3f5b side by side); the default is the campaign pin.

Exit 0 always: this is an audit record, the verdicts are in the text.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CAMPAIGN = ROOT.parent.parent
JAR = CAMPAIGN / "ports/_shared/licence-cache/tectonic.jar"
PACK = "resourcepacks/tectonic/"
VANILLA = Path("/home/adlf/Desktop/horizon/.local/horizon-client/26.3/data/minecraft/worldgen")
# The campaign pin is the default; --sdk/--pin re-measure an older pin for the
# before/after record (slice 9 re-verification compares 11cd443 with 7ec3f5b).
DEFAULT_SDK = CAMPAIGN / "ports/_shared/sdk/7ec3f5b/crates"
DEFAULT_PIN = CAMPAIGN / "ports/_shared/pins/horizon-7ec3f5b/crates"

sys.path.insert(0, str(ROOT / "tools"))
import census_vanilla as cv  # noqa: E402


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def collect_types(node, out):
    if isinstance(node, dict):
        if isinstance(node.get("type"), str):
            out.add(node["type"])
        for v in node.values():
            collect_types(v, out)
    elif isinstance(node, list):
        for v in node:
            collect_types(v, out)


def scan_tree(root: Path, needles: list[str]) -> dict[str, int]:
    counts = {n: 0 for n in needles}
    files = [p for p in root.rglob("*.rs")] if root.is_dir() else []
    for p in files:
        try:
            text = p.read_text(errors="replace")
        except OSError:
            continue
        for n in needles:
            counts[n] += text.count(n)
    return counts


def main(argv=None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--sdk", default=str(DEFAULT_SDK),
                    help="SDK crates dir (default: the campaign pin's)")
    ap.add_argument("--pin", default=str(DEFAULT_PIN),
                    help="Horizon pin checkout crates dir (default: the campaign pin's)")
    args = ap.parse_args(argv)
    sdk = Path(args.sdk)
    pin = Path(args.pin)
    print(f"sdk: {sdk}\npin: {pin}")
    with zipfile.ZipFile(JAR) as zf:
        names = zf.namelist()
        mcmeta = json.loads(zf.read(PACK + "pack.mcmeta"))
        declared: dict[str, list] = {}
        for key in ("overlays", "neoforge:overlays", "fabric:overlays"):
            for e in mcmeta.get(key, {}).get("entries", []):
                conditions = e.get("neoforge:conditions") or e.get("condition")
                declared.setdefault(e["directory"], []).append(
                    {"section": key, "formats": e.get("formats"),
                     "conditions": conditions})
        overlay_dirs = sorted({
            n.split("/")[2] for n in names if n.startswith(PACK + "overlay.")})
        base_files = {
            n[len(PACK):]: zf.read(n)
            for n in names
            if n.startswith(PACK + "data/") and n.endswith(".json")}

        # Same-path prepared vanilla files, for raw/canonical identity.
        vanilla_by_rel: dict[str, bytes] = {}
        for p in VANILLA.rglob("*.json"):
            vanilla_by_rel["data/minecraft/worldgen/" +
                           str(p.relative_to(VANILLA))] = p.read_bytes()

        print(f"jar: {JAR} sha256={sha(JAR.read_bytes())[:16]}")
        print(f"vanilla root: {VANILLA}")
        for od in overlay_dirs:
            prefix = f"{PACK}{od}/data/"
            files = sorted(
                "data/" + n[len(prefix):] for n in names
                if n.startswith(prefix) and n.endswith(".json"))
            raw = {rel: zf.read(f"{PACK}{od}/{rel}") for rel in files}
            namespaces = sorted({rel.split("/")[1] for rel in files})
            types: set[str] = set()
            for rel in files:
                collect_types(json.loads(raw[rel]), types)
            entries = declared.get(od)
            active = "ACTIVE as shipped" if entries else "INACTIVE as shipped (not referenced in pack.mcmeta)"
            print(f"\n=== {od}: {active} namespaces={namespaces} files={len(files)} ===")
            print(f"declared: {json.dumps(entries) if entries else 'none'}")
            for rel in files:
                status = "IDENTICAL-to-base" if base_files.get(rel) == raw[rel] else \
                    ("REDEFINED" if rel in base_files else "NEW")
                verdict = "no same-path vanilla file"
                vbytes = vanilla_by_rel.get(rel)
                if vbytes is not None:
                    if vbytes == raw[rel]:
                        verdict = "RAW-BYTE-IDENTICAL to prepared 26.3 vanilla"
                    else:
                        try:
                            same = cv.canon(json.loads(raw[rel])) == \
                                cv.canon(json.loads(vbytes))
                        except Exception:
                            same = False
                        verdict = ("CANONICAL-IDENTICAL to prepared 26.3 vanilla"
                                   if same else "differs from prepared 26.3 vanilla")
                print(f"  {status} {rel} bytes={len(raw[rel])} sha={sha(raw[rel])[:12]} vanilla: {verdict}")
            print(f"  types: {sorted(types)}")

    print("\n=== PIN SURFACES (SDK horizon-mod-vocab) ===")
    registrars = ["register_structure_type", "register_chunk_generator",
                  "register_biome_source", "register_density_function_type",
                  "register_placement_modifier", "register_feature_type",
                  "PlacementModifier", "FeatureType"]
    for needle, count in scan_tree(sdk / "horizon-mod-vocab" / "src",
                                   registrars).items():
        print(f"  {needle}: {count}")
    print("=== PACK CONTRIBUTION SURFACES (SDK horizon-mod-vocab) ===")
    pack_needles = ["add_pack_finders", "AddPackFindersEvent", "PackRegistration",
                    "always_active", "data_pack_finders", "data_pack_files",
                    "DataPackFilesEvent"]
    for needle, count in scan_tree(sdk / "horizon-mod-vocab" / "src",
                                   pack_needles).items():
        print(f"  {needle}: {count}")
    print("=== PIN DECODERS (horizon-world worldgen) ===")
    density_rs = pin / "horizon-world/src/worldgen/density.rs"
    placement_rs = pin / "horizon-world/src/worldgen/placement.rs"
    dtext = density_rs.read_text(errors="replace")
    ptext = placement_rs.read_text(errors="replace")
    for needle in ("lithostitched:fast_noise", "lithostitched:cellular",
                   "tectonic:invert", "minecraft:invert", "minecraft:reciprocal",
                   "tectonic:config_noise", "tectonic:config_constant"):
        print(f"  density.rs {needle}: {dtext.count(needle)}")
    for needle in ("tectonic:height_stabilized_count",
                   "minecraft:in_square", "minecraft:biome",
                   "placement modifier type"):
        print(f"  placement.rs {needle}: {ptext.count(needle)}")
    print("=== OVERLAY CONDITION HANDLING (SDK crates) ===")
    for needle, count in scan_tree(sdk, ["neoforge:overlays",
                                         "tectonic:config",
                                         "worldgen_modifier",
                                         "fast_noise",
                                         "height_stabilized"]).items():
        print(f"  {needle}: {count}")
    print("=== LITHOSTITCHED IN PIN WORLDGEN (context only) ===")
    hits = scan_tree(pin / "horizon-world/src/worldgen",
                     ["lithostitched:reference", "lithostitched:fast_noise",
                      "worldgen_modifier"])
    for needle, count in hits.items():
        print(f"  {needle}: {count}")
    print("=== PACKAGE NAMESPACE FENCE (horizon-mod-package content.rs) ===")
    fence = pin / "horizon-mod-package/src/content.rs"
    if fence.is_file():
        for i, line in enumerate(fence.read_text(errors="replace").splitlines(), 1):
            if ("let allowed" in line or "shared = matches!" in line
                    or "atlas =" in line or "villager_poi =" in line
                    or "fn check_namespace" in line):
                print(f"  {fence.name}:{i}: {line.strip()}")
    print("\nGATE RESULT: audit complete (verdicts per pack in notes.md)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

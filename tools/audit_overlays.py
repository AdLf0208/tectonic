#!/usr/bin/env python3
"""Overlay-pack census for Tectonic (slice 7, audit-first).

The jar's data pack (`resourcepacks/tectonic/`) declares overlay packs in
its `pack.mcmeta`: two unconditional format overlays (`overlay.26_1`,
`overlay.26_2`, selected by datapack format range) and six conditional
ones (`neoforge:overlays` / `fabric:overlays` entries gated on a tectonic
config key or on another mod being loaded). A ninth directory,
`overlay.terratonic_26_2`, exists in the jar but is referenced by no
`pack.mcmeta` entry, so it is not an active pack as shipped.

For every physical overlay directory this tool reports, from the jar
itself (never from names):

* the declared condition (from `pack.mcmeta`) and whether the pack is
  active as shipped;
* each JSON file's status against the base pack (NEW / IDENTICAL /
  REDEFINED), with hashes;
* the density-function / placement / feature `type`s it names and the
  ids it references;
* the vanilla census at the warnrecomp slice's lowered threshold (120
  canonical bytes, or a spline with >= 4 points; a noise equal after
  trailing-zero trimming), reusing `tools/census_vanilla.py`'s index
  and normalisation, plus a whole-file canonical comparison against
  the same path in prepared vanilla 26.3 when that file exists;
* dependency closure inside the effective pack (base overlaid with
  this pack): for each tectonic density/noise id the pack touches,
  the ids it references that resolve nowhere (not in the effective
  pack, not in prepared vanilla) and its transitive reverse
  dependents.

Exit 1 when any pack has a flagged census row, 0 otherwise. The audit
is the deliverable; a red census here blocks carrying that pack, it
does not fail the slice.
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
DEFAULT_VANILLA = Path(
    "/home/adlf/Desktop/horizon/.local/horizon-client/26.3/data/minecraft/worldgen")

sys.path.insert(0, str(ROOT / "tools"))
import census_vanilla as cv  # noqa: E402

ID_RE = cv.ID_RE


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def collect(node, out_types, out_refs):
    if isinstance(node, dict):
        if isinstance(node.get("type"), str):
            out_types.add(node["type"])
        for v in node.values():
            collect(v, out_types, out_refs)
    elif isinstance(node, list):
        for v in node:
            collect(v, out_types, out_refs)
    elif isinstance(node, str) and ID_RE.match(node):
        out_refs.add(node)


def pack_of(rel: str) -> str | None:
    """(namespace, kind, id) for a data/<ns>/... path, else None."""
    parts = rel.split("/")
    if len(parts) < 3 or parts[0] != "data":
        return None
    ns, rest = parts[1], "/".join(parts[2:])
    if rest.startswith("worldgen/density_function/"):
        return ns, "density_function", f"{ns}:{rest[len('worldgen/density_function/'):-5]}"
    if rest.startswith("worldgen/noise/"):
        return ns, "noise", f"{ns}:{rest[len('worldgen/noise/'):-5]}"
    return ns, rest.split("/")[0] + "/" + (rest.split("/")[1] if "/" in rest else ""), rel


def census_rows(rel, doc, exact_idx, struct_idx, vanilla_noises):
    """Flagged vanilla matches in one doc, at the 120-byte threshold."""
    rows = []
    parsed = pack_of(rel)
    kind = parsed[1] if parsed else ""
    if kind == "noise":
        first = doc.get("firstOctave", doc.get("base_octave"))
        amps = [float(a) for a in doc.get(
            "amplitudes", doc.get("amplitude_modifiers", []))]
        for vname, (vfirst, vamps) in sorted(vanilla_noises.items()):
            if first == vfirst and amps == vamps:
                rows.append(f"noise-exact vs minecraft:{vname} ({first}, {amps})")
                break
            if first == vfirst and cv.trim_zeros(amps) == cv.trim_zeros(vamps):
                rows.append(f"noise-trimmed-equal vs minecraft:{vname} ({first}, {amps})")
                break
        return rows

    def visit(node, path="$"):
        if isinstance(node, (dict, list)) and node:
            for mode, table in (("exact", exact_idx), ("structural", struct_idx)):
                c = cv.canon(node, structural=(mode == "structural"))
                key = cv.sha_text(c)
                if key in table and len(c) >= 120:
                    vfile, vpath, _vlen, _vn, _vp = table[key]
                    npts = (cv.spline_points(node) if cv.is_spline(node)
                            else cv.points_dict_points(node))
                    rows.append(
                        f"subtree-{mode} at {path} matches {vfile}{vpath} "
                        f"bytes={len(c)} spline_points={npts}")
                    return  # maximal match only
        if isinstance(node, dict):
            for k, v in node.items():
                visit(v, f"{path}.{k}")
        elif isinstance(node, list):
            for i, v in enumerate(node):
                visit(v, f"{path}[{i}]")

    visit(doc)
    return rows


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--vanilla", default=str(DEFAULT_VANILLA))
    ap.add_argument("--json", default="")
    args = ap.parse_args(argv)

    vanilla_root = Path(args.vanilla)
    exact_idx, struct_idx, vanilla_noises = cv.build_vanilla_index(vanilla_root)
    vanilla_density_ids = {
        "minecraft:" + str(p.relative_to(vanilla_root / "density_function"))[:-5]
        for p in (vanilla_root / "density_function").rglob("*.json")}
    vanilla_noise_ids = {"minecraft:" + n[6:] for n in vanilla_noises}

    with zipfile.ZipFile(JAR) as zf:
        names = zf.namelist()
        mcmeta = json.loads(zf.read(PACK + "pack.mcmeta"))
        base = {}
        for n in names:
            if n.startswith(PACK + "data/") and n.endswith(".json"):
                base[n[len(PACK):]] = zf.read(n)
        overlay_dirs = sorted({
            n.split("/")[2] for n in names
            if n.startswith(PACK + "overlay.")})
        declared = {}
        for key in ("overlays", "neoforge:overlays", "fabric:overlays"):
            for e in mcmeta.get(key, {}).get("entries", []):
                conditions = e.get("neoforge:conditions") or e.get("condition")
                declared.setdefault(e["directory"], []).append(
                    {"section": key, "formats": e.get("formats"),
                     "conditions": conditions})
        docs = {}
        for n in names:
            if n.endswith(".json"):
                try:
                    docs[n] = json.loads(zf.read(n))
                except Exception:
                    pass

    def graph(tree):
        """id -> refs and reverse dependents, for density/noise ids."""
        ids, refs = {}, {}
        for rel, raw in sorted(tree.items()):
            parsed = pack_of(rel)
            if not parsed or parsed[1] not in ("density_function", "noise"):
                continue
            _t, _k, nid = parsed
            ids[nid] = rel
            found = set()
            try:
                collect(json.loads(raw), set(), found)
            except Exception:
                pass
            refs[nid] = found
        return ids, refs

    def dependents(refs, target):
        reverse = {}
        for src, tgts in refs.items():
            for t in tgts:
                reverse.setdefault(t, set()).add(src)
        seen, frontier = set(), [target]
        while frontier:
            cur = frontier.pop()
            for dep in reverse.get(cur, ()):
                if dep not in seen:
                    seen.add(dep)
                    frontier.append(dep)
        return sorted(seen)

    report = {"jar": str(JAR), "declared": declared, "packs": {}}
    any_flagged = False

    for od in overlay_dirs:
        directory = od  # split already yields the full "overlay.<name>"
        prefix = f"{PACK}{directory}/data/"
        files = sorted(
            "data/" + n[len(prefix):] for n in names
            if n.startswith(prefix) and n.endswith(".json"))
        effective = dict(base)
        pack_docs = {}
        for rel in files:
            raw = None
            with zipfile.ZipFile(JAR) as zf:
                raw = zf.read(f"{PACK}{directory}/{rel}")
            effective[rel] = raw
            pack_docs[rel] = json.loads(raw)
        eff_ids, eff_refs = graph(effective)
        base_ids, _ = graph(base)

        print(f"\n=== {directory} ===")
        entries = declared.get(directory)
        print(f"declared: {json.dumps(entries) if entries else 'NOT REFERENCED in pack.mcmeta (inactive as shipped)'}")
        pack_report = {"declared": entries, "files": {}}
        for rel in files:
            raw = effective[rel]
            doc = pack_docs[rel]
            if rel in base:
                status = ("IDENTICAL" if sha(raw) == sha(base[rel])
                          else "REDEFINED-DIFF")
            else:
                status = "NEW"
            types, refs = set(), set()
            collect(doc, types, refs)
            refs -= types  # a type name is not an id reference
            rows = census_rows(rel, doc, exact_idx, struct_idx, vanilla_noises)
            whole = ""
            parsed = pack_of(rel)
            if parsed and parsed[0] == "minecraft":
                vfile = vanilla_root / rel[len("data/minecraft/worldgen/"):] \
                    if rel.startswith("data/minecraft/worldgen/") else None
                if vfile is not None and vfile.is_file():
                    try:
                        same = cv.canon(doc) == cv.canon(json.loads(vfile.read_text()))
                    except Exception:
                        same = False
                    whole = f" whole-file-vs-vanilla={'IDENTICAL' if same else 'differs'}"
            flag = " FLAGGED" if rows else ""
            if rows:
                any_flagged = True
            print(f"{status}{flag} {rel} sha={sha(raw)[:12]} bytes={len(raw)}{whole}")
            print(f"  types: {sorted(types)}")
            print(f"  refs: {sorted(refs)}")
            for r in rows:
                print(f"  census: {r}")
            entry = {"status": status, "sha256": sha(raw), "bytes": len(raw),
                     "types": sorted(types), "refs": sorted(refs),
                     "census": rows, "whole_file_vanilla": whole.strip()}
            if parsed and parsed[1] in ("density_function", "noise"):
                nid = parsed[2]
                mine = sorted(r for r in refs if re.match(
                    r"^(tectonic|terralith|clifftree|minecraft):", r)
                    and ("/" in r or r.startswith("minecraft:")))
                unresolved = sorted({
                    r for r in mine
                    if r not in eff_ids
                    and r not in vanilla_density_ids
                    and r not in vanilla_noise_ids
                    and ":" in r and r.split(":", 1)[0] != "minecraft"})
                deps = dependents(eff_refs, nid)
                entry.update({"id": nid, "unresolved_refs": unresolved,
                              "dependents": deps})
                print(f"  id: {nid} unresolved_refs={unresolved}")
                print(f"  dependents(transitive, effective pack): {deps}")
            pack_report["files"][rel] = entry
        report["packs"][directory] = pack_report

    print("\n=== SUMMARY ===")
    for directory in sorted(report["packs"]):
        files = report["packs"][directory]["files"]
        flagged = [r for r, e in files.items() if e["census"]]
        print(f"{directory}: files={len(files)} flagged={len(flagged)} "
              f"declared={'yes' if report['packs'][directory]['declared'] else 'NO'}")
        for r in flagged:
            print(f"  FLAGGED {r}")

    if args.json:
        Path(args.json).write_text(
            json.dumps(report, indent=2, sort_keys=True) + "\n")
    if any_flagged:
        print("CENSUS RESULT: at least one pack has 120-byte-threshold flagged rows")
        return 1
    print("CENSUS RESULT: no flagged rows in any pack")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

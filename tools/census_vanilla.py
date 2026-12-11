#!/usr/bin/env python3
"""Census of packaged worldgen data against prepared vanilla 26.3.

Compares every JSON file under data/tectonic/worldgen/** in the port tree
against the prepared vanilla resources (data/minecraft/worldgen/**):

* noise files: (firstOctave, amplitudes) in the 1.21 shape against
  (base_octave, amplitude_modifiers) in the 26.3 shape, compared exactly
  and with trailing zero amplitudes trimmed;
* density-function files: every subtree, normalised for the 1.21.1 ->
  26.3 field names (argument1/argument2/argument -> left/right/input,
  cache_once -> cache), compared in two modes:
    - exact: string values preserved;
    - structural: id-like string values (other than `type`) replaced,
      so a spline table carried under a tectonic coordinate still
      matches the same table under a minecraft coordinate;
* a subtree is FLAGGED when it matches a vanilla subtree and is either
  a spline with >= 4 points, or >= 120 canonical bytes (lowered from
  250 bytes with a >= 8-node minimum by the warnrecomp slice: the
  warn-level recompositions of 120-208 bytes are reproduced fragments,
  not generic idioms; smaller matches are not indexed). A noise file
  equal to a vanilla noise after trailing-zero trimming is likewise
  flagged (its trailing zeros are inert in both shapes);
* dependency closure: string references between packaged density
  functions and noises are graphed, and for every flagged file the
  transitive reverse dependents inside the package are listed.

Exit 1 when any file is flagged, 0 otherwise. This is the slice's
red/green census test: it was red on the 0.1.3 package and must stay
green after the fixes.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_VANILLA = Path("/home/adlf/Desktop/horizon/.local/horizon-client/26.3/data/minecraft/worldgen")
ID_RE = re.compile(r"^[a-z0-9_.\-]+:[a-z0-9_./\-]+$")

KEY_RENAME = {"argument1": "left", "argument2": "right", "argument": "input"}
TYPE_RENAME = {"minecraft:cache_once": "minecraft:cache"}


COMMUTATIVE = {"minecraft:mul", "minecraft:add", "minecraft:min", "minecraft:max"}


def normalize(node, structural=False):
    if isinstance(node, dict):
        out = {}
        for key, value in node.items():
            nkey = KEY_RENAME.get(key, key)
            if key == "type" and isinstance(value, str):
                out[nkey] = TYPE_RENAME.get(value, value)
            else:
                out[nkey] = normalize(value, structural)
        # mul/add/min/max operand order is not part of the table.
        if out.get("type") in COMMUTATIVE and set(out) == {"type", "left", "right"}:
            left = json.dumps(out["left"], sort_keys=True, separators=(",", ":"))
            right = json.dumps(out["right"], sort_keys=True, separators=(",", ":"))
            if right < left:
                out["left"], out["right"] = out["right"], out["left"]
        return out
    if isinstance(node, list):
        return [normalize(v, structural) for v in node]
    if structural and isinstance(node, str) and ID_RE.match(node):
        return "*ID*"
    if isinstance(node, int) and not isinstance(node, bool):
        return float(node)
    return node


def canon(node, structural=False):
    return json.dumps(normalize(node, structural), sort_keys=True, separators=(",", ":"))


def node_count(node):
    if isinstance(node, dict):
        return 1 + sum(node_count(v) for v in node.values())
    if isinstance(node, list):
        return sum(node_count(v) for v in node)
    return 0


def sha_text(text):
    return hashlib.sha256(text.encode()).hexdigest()


def walk_subtrees(node, path="$"):
    yield path, node
    if isinstance(node, dict):
        for key, value in node.items():
            yield from walk_subtrees(value, f"{path}.{key}")
    elif isinstance(node, list):
        for i, value in enumerate(node):
            yield from walk_subtrees(value, f"{path}[{i}]")


def is_spline(node):
    return (
        isinstance(node, dict)
        and node.get("type") == "minecraft:spline"
        and isinstance(node.get("spline"), dict)
        and isinstance(node["spline"].get("points"), list)
    )


def spline_points(node):
    return len(node["spline"]["points"])


def points_dict_points(node):
    """A raw spline body {"coordinate": ..., "points": [...]} (no `type`)."""
    if isinstance(node, dict) and isinstance(node.get("points"), list) and "coordinate" in node:
        return len(node["points"])
    return 0


def build_vanilla_index(vanilla_root):
    """hash -> (mode, file, path, byte_len, node_count, npoints)"""
    exact, structural = {}, {}

    def index_doc(rel, doc):
        for path, sub in walk_subtrees(doc):
            if not isinstance(sub, (dict, list)):
                continue
            for mode, table in (("exact", exact), ("structural", structural)):
                c = canon(sub, structural=(mode == "structural"))
                if len(c) < 120:
                    continue
                key = sha_text(c)
                rec = (rel, path, len(c), node_count(sub),
                       spline_points(sub) if is_spline(sub) else 0)
                table.setdefault(key, rec)

    for sub in ("density_function", "noise_settings"):
        base = vanilla_root / sub
        if not base.is_dir():
            continue
        for p in sorted(base.rglob("*.json")):
            index_doc(str(p.relative_to(vanilla_root)), json.loads(p.read_text()))

    noises = {}
    noise_dir = vanilla_root / "noise"
    for p in sorted(noise_dir.rglob("*.json")) if noise_dir.is_dir() else []:
        rel = "noise/" + str(p.relative_to(noise_dir))[:-5]
        doc = json.loads(p.read_text())
        amps = [float(a) for a in doc.get("amplitude_modifiers", [])]
        noises[rel] = (doc.get("base_octave"), amps)
    return exact, structural, noises


def trim_zeros(amps):
    amps = list(amps)
    while amps and amps[-1] == 0.0:
        amps.pop()
    return amps


def collect_refs(node, out):
    if isinstance(node, dict):
        for v in node.values():
            collect_refs(v, out)
    elif isinstance(node, list):
        for v in node:
            collect_refs(v, out)
    elif isinstance(node, str) and ID_RE.match(node):
        out.add(node)


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--vanilla", default=str(DEFAULT_VANILLA))
    ap.add_argument("--json", default="", help="write machine-readable census here")
    ap.add_argument("--package", default="", help="also census this .hmod's entries")
    args = ap.parse_args(argv)

    vanilla_root = Path(args.vanilla)
    exact_idx, struct_idx, vanilla_noises = build_vanilla_index(vanilla_root)

    # packaged files: tree data/ (and optionally package entries)
    packaged = {}  # relpath -> normalised rel id info
    worldgen = ROOT / "data/tectonic/worldgen"
    for p in sorted(worldgen.rglob("*.json")):
        rel = "data/tectonic/worldgen/" + str(p.relative_to(worldgen))
        packaged[rel] = p.read_bytes()

    rows = []
    flagged_files = {}

    def record(rel, kind, detail, mode="", vfile="", vpath="", nbytes=0, npoints=0, key=""):
        row = {
            "file": rel, "kind": kind, "detail": detail, "mode": mode,
            "vanilla_file": vfile, "vanilla_path": vpath,
            "canonical_bytes": nbytes, "spline_points": npoints, "key": key,
            "sha256_file": sha_text(packaged[rel].decode(errors="replace")) if rel in packaged else "",
        }
        rows.append(row)
        if kind in ("noise-exact", "noise-trimmed-equal", "subtree-exact", "subtree-structural"):
            flagged_files.setdefault(rel, []).append(row)

    # ---- noise files ----
    noise_dir = worldgen / "noise"
    for p in sorted(noise_dir.rglob("*.json")) if noise_dir.is_dir() else []:
        rel = "data/tectonic/worldgen/noise/" + str(p.relative_to(noise_dir))
        doc = json.loads(p.read_text())
        first = doc.get("firstOctave")
        amps = [float(a) for a in doc.get("amplitudes", [])]
        for vrel, (vfirst, vamps) in vanilla_noises.items():
            if first == vfirst and amps == vamps:
                record(rel, "noise-exact",
                       f"amplitudes/firstOctave identical to minecraft:{vrel[6:]}: firstOctave={first} amplitudes={amps} sha256={hashlib.sha256(p.read_bytes()).hexdigest()}",
                       vfile=f"noise/{vrel[6:]}.json")
                break
            if first == vfirst and trim_zeros(amps) == trim_zeros(vamps) and amps != vamps:
                record(rel, "noise-trimmed-equal",
                       f"equal to minecraft:{vrel[6:]} after trailing-zero trim ({first}, {trim_zeros(amps)})",
                       vfile=f"noise/{vrel[6:]}.json")
                break

    # ---- density subtrees ----
    dens_dir = worldgen / "density_function"
    for p in sorted(dens_dir.rglob("*.json")) if dens_dir.is_dir() else []:
        rel = "data/tectonic/worldgen/density_function/" + str(p.relative_to(dens_dir))
        doc = json.loads(p.read_text())

        def visit(node, path="$"):
            if isinstance(node, (dict, list)) and node:
                flagged = False
                for mode, table in (("exact", exact_idx), ("structural", struct_idx)):
                    c = canon(node, structural=(mode == "structural"))
                    key = sha_text(c)
                    if key in table and len(c) >= 120:
                        vfile, vpath, vlen, vnodes, vpts = table[key]
                        npts = spline_points(node) if is_spline(node) else points_dict_points(node)
                        is_flag = (npts >= 4) or len(c) >= 120
                        kind = f"subtree-{mode}" if is_flag else f"warn-{mode}"
                        record(rel, kind,
                               f"subtree at {path} matches {vfile}{vpath}",
                               mode=mode, vfile=vfile, vpath=vpath,
                               nbytes=len(c), npoints=npts, key=key)
                        flagged = is_flag
                        break
                if flagged:
                    return  # maximal match only; do not descend
            if isinstance(node, dict):
                for k, v in node.items():
                    visit(v, f"{path}.{k}")
            elif isinstance(node, list):
                for i, v in enumerate(node):
                    visit(v, f"{path}[{i}]")

        visit(doc)

    # ---- dependency closure ----
    # nodes: tectonic density ids and noise ids present in the package
    nodes = {}  # id -> rel file
    refs = {}   # id -> set(ids it references)
    files_by_id = {}
    for p in sorted(worldgen.rglob("*.json")):
        rel = str(p.relative_to(ROOT))
        sub = str(p.relative_to(worldgen))
        if sub.startswith("density_function/"):
            nid = "tectonic:" + sub[len("density_function/"):-5]
        elif sub.startswith("noise/"):
            nid = "tectonic:" + sub[len("noise/"):-5]
        else:
            continue
        nodes[nid] = rel
        files_by_id[nid] = rel
        found = set()
        collect_refs(json.loads(p.read_text()), found)
        refs[nid] = found

    reverse = {}
    for src, targets in refs.items():
        for t in targets:
            reverse.setdefault(t, set()).add(src)

    def closure(start_ids):
        seen, frontier = set(), list(start_ids)
        while frontier:
            cur = frontier.pop()
            for dep in reverse.get(cur, ()):
                if dep not in seen:
                    seen.add(dep)
                    frontier.append(dep)
        return sorted(seen)

    closure_info = {}
    for rel in sorted(flagged_files):
        # id for this file
        nid = None
        for cand, r in nodes.items():
            if r == rel:
                nid = cand
                break
        deps = closure([nid]) if nid else []
        closure_info[rel] = {"id": nid, "dependents": deps}
        print(f"FLAGGED {rel} id={nid} dependents={deps}")

    for row in rows:
        if row["kind"].startswith("warn"):
            print(f"WARN   {row['file']} {row['kind']} {row['detail']} bytes={row['canonical_bytes']}")
        elif row["kind"] == "noise-trimmed-equal":
            print(f"FLAGGED {row['file']} noise-trimmed-equal {row['detail']}")

    # references already pointing at minecraft (evidence referencing works)
    minecraft_refs = sorted({t for ts in refs.values() for t in ts if t.startswith("minecraft:")})
    print(f"minecraft: references already in package ({len(minecraft_refs)}): {minecraft_refs}")

    result = {
        "vanilla_root": str(vanilla_root),
        "packaged_worldgen_files": len(packaged),
        "flagged": {k: v for k, v in closure_info.items()},
        "rows": rows,
        "reverse_closure": closure_info,
        "minecraft_refs": minecraft_refs,
    }
    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")

    if flagged_files:
        print(f"CENSUS FAIL: {len(flagged_files)} flagged file(s)")
        return 1
    print("CENSUS PASS: no flagged vanilla copies remain")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

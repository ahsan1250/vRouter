#!/usr/bin/env python3
"""Enforce the module dependency rules and reject workspace cycles."""

from __future__ import annotations

import json
import subprocess
import sys


ALLOWED = {
    "vrouter-common": set(),
    "vrouter-proto": set(),
    "vrouter-dp": {"vrouter-common"},
    "vrouter-config": {"vrouter-common", "vrouter-dp"},
    "vrouter-routing": {"vrouter-common", "vrouter-dp"},
    "vrouter-bgp": {"vrouter-routing"},
    "vrouter-ospf": {"vrouter-routing"},
    "vrouter-isis": {"vrouter-routing"},
    "vrouter-bfd": {"vrouter-routing"},
    "vrouter-subscriber": {"vrouter-common", "vrouter-dp", "vrouter-radius"},
    "vrouter-pppoe": {"vrouter-subscriber"},
    "vrouter-ipoe": {"vrouter-subscriber"},
    "vrouter-radius": {"vrouter-common"},
    "vrouter-policy": {"vrouter-common", "vrouter-dp"},
    "vrouter-telemetry": {"vrouter-common", "vrouter-dp"},
    "vrouter-log": {"vrouter-common"},
    "vrouter-api": {
        "vrouter-common",
        "vrouter-config",
        "vrouter-routing",
        "vrouter-subscriber",
        "vrouter-policy",
        "vrouter-dp",
        "vrouter-telemetry",
        "vrouter-log",
        "vrouter-hwprobe",
    },
    "vrouter-cli": {"vrouter-api"},
    "vrouter-hwprobe": {"vrouter-common"},
}


def main() -> int:
    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--no-deps"],
            text=True,
        )
    )
    packages = {
        package["name"]: package
        for package in metadata["packages"]
        if package["name"].startswith("vrouter-")
    }
    errors: list[str] = []
    graph: dict[str, set[str]] = {}

    for name, package in packages.items():
        if name not in ALLOWED:
            errors.append(f"{name}: no dependency rule registered")
            continue
        deps = {
            dependency["name"]
            for dependency in package["dependencies"]
            if dependency["name"].startswith("vrouter-")
        }
        graph[name] = deps
        unexpected = deps - ALLOWED[name]
        if unexpected:
            errors.append(f"{name}: unexpected crate dependencies {sorted(unexpected)}")

    for name in ALLOWED:
        if name not in packages:
            errors.append(f"{name}: workspace member missing")

    visiting: set[str] = set()
    visited: set[str] = set()

    def visit(node: str, trail: list[str]) -> None:
        if node in visiting:
            errors.append("cycle: " + " -> ".join([*trail, node]))
            return
        if node in visited:
            return
        visiting.add(node)
        for dependency in sorted(graph.get(node, set())):
            if dependency in graph:
                visit(dependency, [*trail, node])
        visiting.remove(node)
        visited.add(node)

    for name in sorted(graph):
        visit(name, [])

    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"crate graph OK ({len(packages)} workspace crates, no cycles)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

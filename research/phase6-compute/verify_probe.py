#!/usr/bin/env python3
"""Identifica los tres shaders de firma gfx803 documentados para Linux VFIO."""

import argparse
import hashlib
import json
from pathlib import Path
import sys

SHADERS = Path(__file__).resolve().parents[2] / "crates/polaris-linux/src/shaders"
ARCHIVE = "dae7a50bf2e5c988092a8ba45f8f1b03eadf8dcf"
DOCUMENTATION = "497ad99e74f1fd1f130de66317e11f1833e4e22a:docs/es/fase-4.md"

# SHA-256 de los blobs .s y .bin del árbol histórico ARCHIVE, no del checkout.
PROBES = {
    "flat": (
        "probe-gfx803", "N2", "0x4b495100", 32,
        "ae85285f5625939fc1c5c56ccfe89f3d236ebd71d2ddb622569f2b3fac3bbb19",
        "7b96a762fddb3dd7a59d4ca0a9cbda5174ee840abab61f021b42e06983e47d3a",
    ),
    "mubuf": (
        "probe-gfx803-mubuf", "N3", "0x4b495101", 36,
        "362bd713254d9b627f2d6cedf0af01fc8691945755279d1f013110a59eac5141",
        "b3aa7fc6c85f9f220596f3925c99a71b1b3db38d222e806f3d63c15b5d1bb722",
    ),
    "smem": (
        "probe-gfx803-smem", "N4", "0x4b495102", 32,
        "4cedf2a433e419b2ad88dc4092cb593faba4df057c62b521857c3d90f4fa5d36",
        "82dc85f76be183eb91dee279a20224b7af5bde750ca036488b2d27940d1c1c53",
    ),
}


def verify_file(path, expected_digest, label, expected_size=None):
    with path.open("rb") as stream:
        if expected_size is None:
            # Los .s históricos miden menos de 1 KiB.
            data = stream.read(1025)
            if len(data) > 1024:
                raise ValueError(f"fuente demasiado grande: {path}")
        else:
            data = stream.read(expected_size + 1)
            if len(data) != expected_size:
                raise ValueError(f"tamaño incorrecto del binario (esperado {expected_size} B): {path}")
    digest = hashlib.sha256(data).hexdigest()
    if digest != expected_digest:
        raise ValueError(f"SHA-256 del {label} no coincide: {path} ({digest})")
    return digest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("variant", choices=PROBES)
    parser.add_argument("--binary", type=Path, help="ISA cruda candidata; por defecto el .bin del repo")
    parser.add_argument("--source", type=Path, help="fuente candidata; por defecto el .s del repo")
    args = parser.parse_args()
    stem, stage, signature, size, source_sha, binary_sha = PROBES[args.variant]
    source = args.source or SHADERS / (stem + ".s")
    binary = args.binary or SHADERS / (stem + ".bin")
    try:
        source_sha = verify_file(source, source_sha, "fuente")
        binary_sha = verify_file(binary, binary_sha, "binario", size)
    except (OSError, ValueError) as exc:
        print(f"FALLA: {exc}", file=sys.stderr)
        return 1
    print(json.dumps({
        "variant": args.variant,
        "artifact": "raw-gcn-isa",
        "target": "gfx803",
        "bytes": size,
        "source_sha256": source_sha,
        "binary_sha256": binary_sha,
        "evidence": {
            "scope": "historical-documentation",
            "platform": "Linux VFIO",
            "device": "RX 580",
            "engine": "GFX ring, VMID 0",
            "run": "20261204-233315",
            "stage": stage,
            "expected_signature": signature,
            "pass_criteria": {
                "signature": signature,
                "guard_unchanged": "0xcafedead",
                "fence": {"N2": "0x52", "N3": "0x53", "N4": "0x54"}[stage],
                "ring_read_pointer": "equals-published-write-pointer",
            },
            "archive_revision": ARCHIVE,
            "documentation": DOCUMENTATION,
        },
        "macos_hardware_validated": False,
    }, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())

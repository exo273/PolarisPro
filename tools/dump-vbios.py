#!/usr/bin/env python3
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
"""Vuelca la VBIOS de la Polaris desde el registro IOKit (propiedad ATY,bin_image).

Solo lectura: no toca la GPU. La ROM es firmware de AMD/Sapphire; se guarda en
target/ (ignorado por git) y NO se versiona.

    python3 tools/dump-vbios.py [salida]   # por defecto target/vbios/polaris.rom
"""
import pathlib
import plistlib
import subprocess
import sys


def find_rom(node):
    """Busca recursivamente un IOPCIDevice de AMD (vendor 0x1002) con ATY,bin_image."""
    if isinstance(node, dict):
        rom = node.get("ATY,bin_image")
        vendor = node.get("vendor-id")
        if rom and vendor and vendor[:2] == b"\x02\x10":
            return node
        for child in node.get("IORegistryEntryChildren", []):
            hit = find_rom(child)
            if hit:
                return hit
    elif isinstance(node, list):
        for item in node:
            hit = find_rom(item)
            if hit:
                return hit
    return None


def main() -> None:
    out = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "target/vbios/polaris.rom")
    raw = subprocess.check_output(["ioreg", "-a", "-l", "-r", "-c", "IOPCIDevice"])
    node = find_rom(plistlib.loads(raw))
    if node is None:
        sys.exit("No encontré una GPU AMD con ATY,bin_image en IOKit")
    rom = bytes(node["ATY,bin_image"])
    if rom[:2] != b"\x55\xaa":
        sys.exit(f"Firma de option ROM inválida: {rom[:2].hex()}")
    device = int.from_bytes(node["device-id"][:2], "little")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(rom)
    print(f"{out}: {len(rom)} bytes, dispositivo 1002:{device:04x}, "
          f"tamaño declarado {rom[2] * 512} bytes")


if __name__ == "__main__":
    main()

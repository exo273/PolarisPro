#!/usr/bin/env python3
# Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
"""Inspección estática del kext de laboratorio CARGABLE.

A diferencia del probe, este kext SÍ tiene personalidad, pero debe matchear
IOResources y nunca la GPU. Comprueba también que el binario no traiga FP/SIMD
ni accesos bajo el stack pointer, y que exporte el símbolo de autoprueba Rust.
"""
import pathlib
import plistlib
import re
import subprocess
import sys


def check(binary: pathlib.Path, manifest: pathlib.Path) -> None:
    info = plistlib.loads(manifest.read_bytes())
    assert info["CFBundlePackageType"] == "KEXT"
    assert info["CFBundleExecutable"] == binary.name

    personalities = info.get("IOKitPersonalities") or {}
    assert personalities, "el kext cargable necesita una personalidad para ejecutar start()"
    for name, p in personalities.items():
        provider = p.get("IOProviderClass", "")
        assert provider == "IOResources", f"{name}: provider debe ser IOResources, no {provider!r}"
        # Nunca debe aparecer un match de la GPU en el laboratorio.
        blob = repr(p).lower()
        assert "pci" not in blob and "1002" not in blob and "67df" not in blob, \
            f"{name}: personalidad de laboratorio no debe referenciar la GPU"

    header = subprocess.check_output(["otool", "-hv", str(binary)], text=True)
    assert "X86_64" in header and "KEXTBUNDLE" in header, header

    symbols = subprocess.check_output(["nm", "-g", str(binary)], text=True)
    assert "_polaris_pro_probe_abi" in symbols
    assert "_polaris_pro_lab_selftest" in symbols, "falta la autoprueba Rust"
    assert "_ZN17PolarisProLabLoad5startEP9IOService" in symbols
    assert "_ZN17PolarisProLabLoad4stopEP9IOService" in symbols
    assert "U _polaris_pro_probe_abi" not in symbols, "símbolo Rust sin resolver"
    assert "U _polaris_pro_lab_selftest" not in symbols, "autoprueba Rust sin resolver"
    assert "_kmod_info" in symbols, "falta declaración de módulo kext"

    image = binary.read_bytes()
    assert info["CFBundleIdentifier"].encode() + b"\x00" in image, "kmod_info no coincide con bundle ID"

    disassembly = subprocess.check_output(["otool", "-tV", str(binary)], text=True)
    assert not re.search(r"\b(?:xmm|ymm|zmm)\d+\b", disassembly), "instrucciones SIMD en el binario"
    assert not re.search(r"-0x[0-9a-f]+\(%rsp\)", disassembly), "acceso bajo el stack pointer"
    print(f"OK: {binary.name}, KEXTBUNDLE x86_64 cargable, personalidad IOResources, autoprueba Rust enlazada")


if __name__ == "__main__":
    check(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))

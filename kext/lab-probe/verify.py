#!/usr/bin/env python3
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
"""Inspección estática del kext de laboratorio; no instala ni carga nada."""
import pathlib
import plistlib
import re
import subprocess
import sys


def check(binary: pathlib.Path, manifest: pathlib.Path) -> None:
    info = plistlib.loads(manifest.read_bytes())
    assert info["CFBundlePackageType"] == "KEXT"
    assert info["CFBundleExecutable"] == binary.name
    assert not info.get("IOKitPersonalities"), "el kext de laboratorio no debe enlazar hardware"
    assert info["OSBundleRequired"] == "Auxiliary"
    header = subprocess.check_output(["otool", "-hv", str(binary)], text=True)
    assert "X86_64" in header and "KEXTBUNDLE" in header, header
    symbols = subprocess.check_output(["nm", "-g", str(binary)], text=True)
    assert "_polaris_pro_probe_abi" in symbols
    assert "_ZN18PolarisProLabProbe5startEP9IOService" in symbols
    assert "_ZN18PolarisProLabProbe4stopEP9IOService" in symbols
    assert "U _polaris_pro_probe_abi" not in symbols, "símbolo Rust sin resolver"
    assert "_kmod_info" in symbols, "falta declaración de módulo kext"
    image = binary.read_bytes()
    assert info["CFBundleIdentifier"].encode() + b"\x00" in image, "kmod_info no coincide con bundle ID"
    disassembly = subprocess.check_output(["otool", "-tV", str(binary)], text=True)
    assert not re.search(r"\b(?:xmm|ymm|zmm)\d+\b", disassembly), "instrucciones SIMD en el binario"
    assert not re.search(r"-0x[0-9a-f]+\(%rsp\)", disassembly), "acceso bajo el stack pointer"
    print(f"OK: {binary.name}, Mach-O KEXTBUNDLE x86_64, símbolo Rust enlazado, sin personalidad IOKit")


if __name__ == "__main__":
    check(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))

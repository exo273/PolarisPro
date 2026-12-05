#!/usr/bin/env python3
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
"""Inspección estática del kext de laboratorio CARGABLE (solo-C, sin IOKit).

Comprueba: no hay clase IOKit ni personalidad que referencie la GPU; el binario
es KEXTBUNDLE x86_64 sin FP/SIMD ni accesos bajo el stack pointer; exporta las
funciones de arranque y los símbolos Rust, y define _realmain/_antimain.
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

    # El kext de laboratorio no debe tener personalidad (solo-C, no matchea nada).
    personalities = info.get("IOKitPersonalities") or {}
    assert not personalities, "el kext de laboratorio solo-C no debe declarar personalidad"

    header = subprocess.check_output(["otool", "-hv", str(binary)], text=True)
    assert "X86_64" in header and "KEXTBUNDLE" in header, header

    symbols = subprocess.check_output(["nm", "-g", str(binary)], text=True)
    assert "_polaris_pro_probe_abi" in symbols
    assert "_polaris_pro_lab_selftest" in symbols, "falta la autoprueba Rust"
    assert "_PolarisProLabStart" in symbols, "falta la función de arranque"
    assert "_PolarisProLabStop" in symbols, "falta la función de parada"
    assert "U _polaris_pro_probe_abi" not in symbols, "símbolo Rust sin resolver"
    assert "U _polaris_pro_lab_selftest" not in symbols, "autoprueba Rust sin resolver"
    assert "_kmod_info" in symbols, "falta declaración de módulo kext"

    # Sin clase IOKit no debe haber vtable de OSMetaClass/IOService en el binario.
    assert "OSMetaClass" not in symbols, "no debe enlazar OSMetaClass (evita el NX fault de vtable)"
    assert "_ZTV9IOService" not in symbols, "no debe referenciar la vtable de IOService"

    image = binary.read_bytes()
    assert info["CFBundleIdentifier"].encode() + b"\x00" in image, "kmod_info no coincide con bundle ID"

    # _realmain / _antimain deben estar definidos (no importados): sin ellos no carga.
    undef = subprocess.check_output(["nm", "-u", str(binary)], text=True)
    assert "_realmain" not in undef and "_antimain" not in undef, "_realmain/_antimain sin resolver"

    disassembly = subprocess.check_output(["otool", "-tV", str(binary)], text=True)
    assert not re.search(r"\b(?:xmm|ymm|zmm)\d+\b", disassembly), "instrucciones SIMD en el binario"
    assert not re.search(r"-0x[0-9a-f]+\(%rsp\)", disassembly), "acceso bajo el stack pointer"
    print(f"OK: {binary.name}, KEXTBUNDLE x86_64 cargable solo-C, sin IOKit, autoprueba Rust enlazada")


if __name__ == "__main__":
    check(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))

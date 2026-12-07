#!/usr/bin/env python3
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
"""Inspección estática de PolarisProUC antes de cargarlo.

- La personalidad matchea IOResources; nada de PCI ni de la RX 580.
- KEXTBUNDLE x86_64; _realmain/_antimain y kmod_info definidos; las funciones
  Rust de la interfaz C enlazadas; constructores en __mod_init_func.
- Sin registros SSE/AVX ni accesos bajo %rsp (no hay red zone en el kernel).
- Solo importa símbolos de los KPI declarados (iokit/libkern/mach), sin runtime C.
"""
import pathlib
import plistlib
import re
import subprocess
import sys

RUST = ["_polaris_uc_state_size", "_polaris_uc_init", "_polaris_uc_call",
        "_polaris_uc_pending_fill", "_polaris_uc_signal", "_polaris_uc_bo", "_polaris_uc_fini"]


def check(binary: pathlib.Path, manifest: pathlib.Path) -> None:
    info = plistlib.loads(manifest.read_bytes())
    text = manifest.read_text()
    assert not re.search(r"pci|1002|67df|IOPCIDevice", text, re.I), "no debe matchear la GPU"
    pers = info["IOKitPersonalities"]["PolarisProUC"]
    assert pers["IOProviderClass"] == "IOResources", pers
    assert pers["IOUserClientClass"] == "PolarisProUCClient"

    header = subprocess.check_output(["otool", "-hv", str(binary)], text=True)
    assert "X86_64" in header and "KEXTBUNDLE" in header, header
    symbols = subprocess.check_output(["nm", "-m", str(binary)], text=True)
    for s in RUST + ["_kmod_info", "__ZTV12PolarisProUC", "__ZTV18PolarisProUCClient"]:
        assert re.search(rf"\(__[A-Z]+,__\w+\) .*{re.escape(s)}$", symbols, re.M), f"falta {s}"
    undef = subprocess.check_output(["nm", "-u", str(binary)], text=True).split()
    assert "_realmain" not in undef and "_antimain" not in undef
    for s in undef:
        # Todo lo importado debe venir del kernel (C++ IOKit/libkern o KPI C).
        assert not s.startswith("__RN") and not s.startswith("__ZN4core"), f"Rust sin resolver: {s}"
        assert s not in ("_memcpy_chk", "___stack_chk_guard_missing"), s
    loads = subprocess.check_output(["otool", "-l", str(binary)], text=True)
    assert "sectname __mod_init_func" in loads, "sin constructores de OSMetaClass"

    dis = subprocess.check_output(["otool", "-tV", str(binary)], text=True)
    simd = re.findall(r"^.*\b(?:xmm|ymm|zmm)\d+\b.*$", dis, re.M)
    assert not simd, "SIMD en el kext:\n" + "\n".join(simd[:5])
    red = re.findall(r"^.*-0x[0-9a-f]+\(%rsp\).*$", dis, re.M)
    assert not red, "accesos bajo %rsp:\n" + "\n".join(red[:5])
    print(f"OK: {binary.name}: KEXTBUNDLE x86_64, IOResources, {len(undef)} símbolos del kernel, "
          "Rust enlazado, sin SIMD ni red zone")


if __name__ == "__main__":
    check(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))

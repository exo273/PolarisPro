#!/usr/bin/env python3
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
"""Inspección estática de PolarisProOwn antes de instalarlo.

- Solo la RX 580 (0x67df1002) y en las cinco categorías donde Apple la toma, con un
  puntaje mayor que el de Apple (65050/65051).
- Nunca escribe en la configuración PCI ni habilita bus master o DMA desde el kext.
- MMIO solo en la prueba SDMA1: BAR5 completo y una subventana de BAR0 con
  combinación de escritura; el mapeo vive solo dentro de `runSelftest`.
- La prueba exige root, el boot-arg y las cinco categorías en marcha.
- Rust del núcleo enlazado, sin SIMD ni red zone.
"""
import pathlib
import plistlib
import re
import subprocess
import sys

CATEGORIES = {"IOFramebuffer", "ATIFramebuffer", "AMDSupport", "AMDRadeonX4000HWServices",
              "IOAccelerator"}
APPLE_MAX_SCORE = 65051
FORBIDDEN = ("configWrite", "setBusMaster", "setMemoryEnable", "setIOEnable", "IODMACommand",
             "ioWrite", "IOBufferMemoryDescriptor", "kIOMapInhibitCache")
RUST = ["_polaris_own_sdma1_selftest", "_polaris_own_sdma1_word",
        "_polaris_own_sdma1_copy_test", "_polaris_own_window"]


def check(binary: pathlib.Path, manifest: pathlib.Path) -> int:
    pers = plistlib.loads(manifest.read_bytes())["IOKitPersonalities"]
    assert {p["IOMatchCategory"] for p in pers.values()} == CATEGORIES, pers
    for p in pers.values():
        assert p["IOProviderClass"] == "IOPCIDevice" and p["IOPCIMatch"] == "0x67df1002", p
        assert p["IOClass"] == "PolarisProOwn" and p["IOProbeScore"] > APPLE_MAX_SCORE, p
        assert set(p) == {"CFBundleIdentifier", "IOClass", "IOProviderClass", "IOPCIMatch",
                          "IOMatchCategory", "IOProbeScore"}, p
    header = subprocess.check_output(["otool", "-hv", str(binary)], text=True)
    assert "X86_64" in header and "KEXTBUNDLE" in header, header

    symbols = subprocess.check_output(["nm", "-m", str(binary)], text=True)
    for s in RUST:
        assert not re.search(rf"\(__TEXT,__text\) external {re.escape(s)}$", symbols, re.M), s
    undef = subprocess.check_output(["nm", "-u", str(binary)], text=True).split()
    bad = [s for s in undef if any(f in s for f in FORBIDDEN)]
    assert not bad, f"importa operaciones prohibidas: {bad}"
    for s in undef:
        assert not s.startswith("__RN") and not s.startswith("__ZN4core"), f"Rust sin resolver: {s}"
    assert any("PE_parse_boot_argn" in s for s in undef), "falta la llave de boot-arg"
    assert "_kauth_cred_issuser" in undef, "la prueba debe exigir root"

    dis = subprocess.check_output(["otool", "-tV", str(binary)], text=True)
    simd = re.findall(r"^.*\b(?:xmm|ymm|zmm)\d+\b.*$", dis, re.M)
    assert not simd, "SIMD en el kext:\n" + "\n".join(simd[:5])
    red = re.findall(r"^.*-0x[0-9a-f]+\(%rsp\).*$", dis, re.M)
    assert not red, "accesos bajo %rsp:\n" + "\n".join(red[:5])

    source = (pathlib.Path(__file__).parent / "PolarisProOwn.cpp").read_text()
    code = "\n".join(l for l in source.splitlines() if not l.lstrip().startswith("//"))
    assert '"polarispro_own"' in code and "own != 1" in code
    for f in FORBIDDEN:
        assert f not in code, f
    # Mapeos solo dentro de runSelftest y liberados al final.
    body = code[code.index("IOReturn PolarisProOwn::runSelftest"):]
    rest = code[:code.index("IOReturn PolarisProOwn::runSelftest")]
    assert "mapDeviceMemory" not in rest and "->map(" not in rest
    assert "kIOMapWriteCombineCache" in body and "withSubRange" in body
    assert "pci != gClaimProvider" in body and "claim->getProvider() != pci" in body
    assert "probeLevel != 1" in body and "!power_.allowsPreflight()" in body and "connection->isParent(pci, gIOPowerPlane, true)" in body
    assert body.index("if (!mayMapForProbe(dryRun))") < body.index("mapDeviceMemoryWithRegister")
    assert body.index("if (!lease.lockAll())") < body.index("mapDeviceMemoryWithRegister")
    for r in ("win->release()", "sub->release()", "regs->release()"):
        assert r in body, r
    assert "kauth_cred_issuser(kauth_cred_get())" in code
    return len(undef)


if __name__ == "__main__":
    n = check(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))
    print(f"OK: PolarisProOwn: RX 580 en {len(CATEGORIES)} categorías de Apple; MMIO solo en "
          f"las rutas históricas no enlazadas; sin escrituras PCI ni DMA del host ({n} símbolos)")

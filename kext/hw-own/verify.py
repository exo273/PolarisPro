#!/usr/bin/env python3
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
"""Inspección estática de PolarisProOwn antes de instalarlo.

- Solo la RX 580 (0x67df1002) y en las cinco categorías donde Apple la toma, con un
  puntaje mayor que el de Apple (65050/65051).
- No importa nada que mapee BAR, escriba en PCI o habilite DMA.
- Exige el boot-arg `polarispro_own`.
"""
import pathlib
import plistlib
import subprocess
import sys

CATEGORIES = {"IOFramebuffer", "ATIFramebuffer", "AMDSupport", "AMDRadeonX4000HWServices",
              "IOAccelerator"}
APPLE_MAX_SCORE = 65051
FORBIDDEN = ("configWrite", "setBusMaster", "setMemoryEnable", "setIOEnable", "IODMACommand",
             "prepare", "ioWrite", "mapDeviceMemory", "getDeviceMemory", "IOMemoryMap")
# Las entradas de la vtable de IOService aparecen en `nm -u` de cualquier subclase; lo que
# cuenta son las llamadas directas del código y la fuente.
ALLOWED_CALLS = {"_IOLog", "_PE_parse_boot_argn", "IOPCIDevice20extendedConfigRead32",
                 "OSMetaClass", "OSObject", "IOService", "safeMetaCast", "cxx_global_var_init",
                 "PolarisProOwn"}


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
    undef = subprocess.check_output(["nm", "-u", str(binary)], text=True).split()
    text = subprocess.check_output(["otool", "-tvV", str(binary)], text=True)
    calls = {line.split()[-1] for line in text.splitlines()
             if "\tcall" in line and "*" not in line and not line.rstrip().endswith(")")}
    bad = [c for c in calls if any(f in c for f in FORBIDDEN)
           or not any(a in c for a in ALLOWED_CALLS)]
    assert not bad, f"llamadas fuera de la lista: {bad}"
    assert any("PE_parse_boot_argn" in s for s in undef), "falta la llave de boot-arg"
    source = (pathlib.Path(__file__).parent / "PolarisProOwn.cpp").read_text()
    assert '"polarispro_own"' in source and "own != 1" in source
    for f in FORBIDDEN:
        assert f not in source, f
    return len(undef)


if __name__ == "__main__":
    n = check(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))
    print(f"OK: PolarisProOwn: RX 580 en {len(CATEGORIES)} categorías de Apple, "
          f"sin MMIO, PCI ni DMA ({n} símbolos del kernel)")

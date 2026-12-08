#!/usr/bin/env python3
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
"""Inspección estática de PolarisProHW antes de cargarlo.

- Solo la RX 580 (0x67df1002), en su propia IOMatchCategory y con puntaje 0, para
  no desplazar a los drivers de Apple.
- El binario no importa nada que escriba en PCI ni que active memoria o bus master.
- La fuente no escribe en el MMIO: el puntero es `const volatile`.
"""
import pathlib
import plistlib
import re
import subprocess
import sys

FORBIDDEN = ("configWrite", "setBusMaster", "setMemoryEnable", "setIOEnable",
             "IODMACommand", "prepare", "ioWrite")


def check(binary: pathlib.Path, manifest: pathlib.Path) -> None:
    pers = plistlib.loads(manifest.read_bytes())["IOKitPersonalities"]
    assert list(pers) == ["PolarisProHW"], pers
    p = pers["PolarisProHW"]
    assert p["IOProviderClass"] == "IOPCIDevice" and p["IOPCIMatch"] == "0x67df1002", p
    assert p["IOMatchCategory"] == "PolarisProHW" and p["IOProbeScore"] == 0, p

    header = subprocess.check_output(["otool", "-hv", str(binary)], text=True)
    assert "X86_64" in header and "KEXTBUNDLE" in header, header
    undef = subprocess.check_output(["nm", "-u", str(binary)], text=True).split()
    bad = [s for s in undef if any(f in s for f in FORBIDDEN)]
    assert not bad, f"importa operaciones de escritura o DMA: {bad}"
    assert any("PE_parse_boot_argn" in s for s in undef), "falta la llave de boot-arg"

    source = (pathlib.Path(__file__).parent / "PolarisProHW.cpp").read_text()
    assert "const volatile uint32_t *mmio" in source
    # Los métodos virtuales de IOPCIDevice no aparecen como importaciones: revisar la fuente.
    assert "mapDeviceMemoryWithRegister(kIOPCIConfigBaseAddress5)" in source, "no mapea BAR5"
    calls = set(re.findall(r"pci->(\w+)", source))
    assert calls <= {"configRead32", "mapDeviceMemoryWithRegister"}, f"llamadas PCI no permitidas: {calls}"
    assert not re.search(r"mmio\s*\[[^]]*\]\s*=[^=]", source), "escritura MMIO en la fuente"
    print(f"OK: {binary.name}: solo 0x67df1002 en categoría propia, BAR5 de solo lectura, "
          f"sin escrituras PCI ni DMA ({len(undef)} símbolos del kernel)")


if __name__ == "__main__":
    check(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))

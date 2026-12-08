"""Contratos de PolarisProOwn: reclama la RX 580 frente a Apple solo con su boot-arg."""
import pathlib
import plistlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
OWN = ROOT / "kext/hw-own"
APPLE_PERSONALITIES = {
    # categoría: puntaje de Apple en macOS 26.7.3 (AMD 7.0.1 / X4000 4.0.8)
    "IOFramebuffer": 65050,
    "ATIFramebuffer": 65050,
    "AMDSupport": 65050,
    "AMDRadeonX4000HWServices": 65051,
    "IOAccelerator": 0,
}


class HwOwn(unittest.TestCase):
    def test_outbids_every_apple_category_on_the_rx580_only(self):
        pers = plistlib.loads((OWN / "Info.plist").read_bytes())["IOKitPersonalities"]
        self.assertEqual({p["IOMatchCategory"] for p in pers.values()}, set(APPLE_PERSONALITIES))
        for p in pers.values():
            self.assertEqual(p["IOPCIMatch"], "0x67df1002")
            self.assertEqual(p["IOClass"], "PolarisProOwn")
            self.assertGreater(p["IOProbeScore"], APPLE_PERSONALITIES[p["IOMatchCategory"]])

    def test_does_nothing_without_the_boot_arg_and_never_touches_the_gpu(self):
        source = (OWN / "PolarisProOwn.cpp").read_text()
        probe = source[source.index("PolarisProOwn::probe"):source.index("PolarisProOwn::start")]
        self.assertLess(probe.index('"polarispro_own"'), probe.index("configRead32"))
        self.assertIn("own != 1", probe)
        self.assertEqual(set(re.findall(r"pci->(\w+)", source)), {"configRead32"})
        code = "\n".join(l for l in source.splitlines() if not l.lstrip().startswith("//"))
        for forbidden in ("map", "configWrite", "setBusMaster", "setMemoryEnable",
                          "IODMACommand", "IOMemory", "volatile"):
            self.assertNotIn(forbidden, code)

    def test_install_script_never_adds_the_boot_arg(self):
        script = (OWN / "install.sh").read_text()
        self.assertNotIn("nvram", script)
        self.assertNotIn("bless", script)


if __name__ == "__main__":
    unittest.main()

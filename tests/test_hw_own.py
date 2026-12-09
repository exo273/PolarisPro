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

    def test_does_nothing_without_the_boot_arg_and_claims_before_any_mmio(self):
        source = (OWN / "PolarisProOwn.cpp").read_text()
        code = "\n".join(l for l in source.splitlines() if not l.lstrip().startswith("//"))
        probe = code[code.index("PolarisProOwn::probe"):code.index("PolarisProOwn::start")]
        self.assertLess(probe.index('"polarispro_own"'), probe.index("configRead32"))
        self.assertIn("own != 1", probe)
        self.assertEqual(set(re.findall(r"pci->(\w+)", code)),
                         {"configRead32", "mapDeviceMemoryWithRegister",
                          "getDeviceMemoryWithRegister", "isInactive"})
        for forbidden in ("configWrite", "setBusMaster", "setMemoryEnable", "IODMACommand",
                          "kIOMapInhibitCache"):
            self.assertNotIn(forbidden, code)
        # Nada se mapea fuera de la prueba pedida por root.
        before = code[:code.index("IOReturn PolarisProOwn::runSelftest")]
        self.assertNotIn("mapDeviceMemory", before)
        self.assertNotIn("->map(", before)

    def test_selftest_requires_root_all_categories_and_only_a_bar0_subwindow(self):
        source = (OWN / "PolarisProOwn.cpp").read_text()
        sp = source[source.index("IOReturn PolarisProOwn::setProperties"):
                    source.index("IOReturn PolarisProOwn::runSelftest")]
        self.assertIn('isEqualTo("AMDRadeonX4000HWServices")', sp)
        self.assertIn("kauth_cred_issuser(kauth_cred_get())", sp)
        body = source[source.index("IOReturn PolarisProOwn::runSelftest"):]
        mapping = body.index("mapDeviceMemoryWithRegister")
        for gate in ("liveProbeEnabled = false", "if (!liveProbeEnabled)",
                     "!lease.lockAll()", "claim->getProvider() != pci"):
            self.assertLess(body.index(gate), mapping)
        self.assertIn("IODeviceMemory::withSubRange(bar0, winOffset, winBytes)", body)
        self.assertIn("sub->map(kIOMapWriteCombineCache)", body)
        self.assertIn("PE_state.video", body)
        for r in ("win->release()", "sub->release()", "regs->release()"):
            self.assertIn(r, body)

    def test_client_cannot_send_an_active_request(self):
        self.assertNotIn("IORegistryEntrySetCFProperty", (OWN / "own-sdma1.c").read_text())

    def test_firmware_is_generated_not_committed(self):
        self.assertFalse((OWN / "sdma1_fw.h").exists())
        self.assertIn("target/firmware/amdgpu/polaris10_sdma1.bin", (OWN / "build.sh").read_text())

    def test_install_script_never_adds_the_boot_arg(self):
        script = (OWN / "install.sh").read_text()
        self.assertNotIn("nvram", script)
        self.assertNotIn("bless", script)


if __name__ == "__main__":
    unittest.main()

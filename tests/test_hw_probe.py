"""Contratos de la sonda PolarisProHW: solo lectura, llave de boot-arg y sin desplazar a Apple."""
import pathlib
import plistlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
PROBE = ROOT / "kext/hw-probe"


class HwProbe(unittest.TestCase):
    def test_personality_shares_the_gpu_without_replacing_apple_drivers(self):
        info = plistlib.loads((PROBE / "Info.plist").read_bytes())
        personality = info["IOKitPersonalities"]["PolarisProHW"]
        self.assertEqual(personality["IOPCIMatch"], "0x67df1002")
        self.assertEqual(personality["IOMatchCategory"], "PolarisProHW")
        self.assertEqual(personality["IOProbeScore"], 0)

    def test_source_is_read_only_and_gated(self):
        source = (PROBE / "PolarisProHW.cpp").read_text()
        self.assertIn('PE_parse_boot_argn("polarispro_hw"', source)
        self.assertIn("const volatile uint32_t *mmio", source)
        self.assertNotRegex(source, r"mmio\s*\[[^]]*\]\s*=[^=]")
        self.assertEqual(set(re.findall(r"pci->(\w+)", source)),
                         {"configRead32", "mapDeviceMemoryWithRegister"})
        for forbidden in ("configWrite", "setBusMaster", "setMemoryEnable", "IODMACommand"):
            self.assertNotIn(forbidden, source)

    def test_register_list_stays_inside_the_first_256_kib(self):
        source = (PROBE / "PolarisProHW.cpp").read_text()
        offsets = [int(x, 16) for x in re.findall(r'\{"\w+",\s*(0x[0-9a-f]+)\}', source)]
        self.assertEqual(len(offsets), 39)
        self.assertEqual(len(set(offsets)), len(offsets))
        self.assertTrue(all(o * 4 < 0x40000 for o in offsets))


if __name__ == "__main__":
    unittest.main()


class HwProbeNoPorts(unittest.TestCase):
    def test_no_microcode_ports_or_banked_queue_registers(self):
        source = (PROBE / "PolarisProHW.cpp").read_text()
        names = re.findall(r'\{"(\w+)",', source)
        for name in names:
            self.assertNotIn("UCODE", name)
            self.assertFalse(name.startswith("CP_HQD"), name)

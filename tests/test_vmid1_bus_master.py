"""Contrato de orden para la prueba VFIO de fase 5.

K y P escriben una página host por PCIe; P no puede correr después de
restaurar PCI COMMAND sin el bit Bus Master.
"""
import pathlib
import unittest


SOURCE = pathlib.Path(__file__).resolve().parents[1] / "crates/polaris-linux/src/bin/polaris-post.rs"


class Vmid1BusMasterOrder(unittest.TestCase):
    def test_probe_runs_before_restoring_bus_master(self):
        body = SOURCE.read_text().split("fn vmid1_stage(", 1)[0]
        stage = body.split('if std::env::var("POLARIS_VMID1").ok().as_deref() == Some("1")', 1)[1]
        enable = stage.index("vfio.set_bus_master(true)")
        probe = stage.index("vmid1_stage(vfio, &mut card, memsize, text, &mut summary, &save);")
        restore = stage.index("vfio.set_bus_master(false);")
        self.assertLess(enable, probe)
        self.assertLess(probe, restore, "P necesita bus mastering para escribir la página host")
        buffers = stage.index("buffers_stage(vfio, &mut card, memsize, text, &mut summary, &save);")
        self.assertLess(probe, buffers, "Q/R necesita el control P antes de reutilizar las tablas")
        self.assertLess(buffers, restore, "Q/R también necesita bus mastering")
        isolation = stage.index("isolation_stage(vfio, &mut card, memsize, text, &mut summary, &save);")
        self.assertLess(buffers, isolation, "S necesita los controles Q/R antes de compartir las VA")
        self.assertLess(isolation, restore, "S también necesita bus mastering")


if __name__ == "__main__":
    unittest.main()

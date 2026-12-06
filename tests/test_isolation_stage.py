"""Contratos de --aislamiento: propagación al servicio y revisión real del informe."""
import pathlib
import subprocess
import tempfile
import unittest


ROOT = pathlib.Path(__file__).resolve().parents[1]
LAUNCHER = ROOT / "tools/polaris-linux.sh"
REVIEWER = ROOT / "scripts/revisar-linux.sh"


class IsolationStage(unittest.TestCase):
    def test_launcher_enables_phase5_and_exports_isolation_to_service(self):
        source = LAUNCHER.read_text()
        self.assertIn("--aislamiento) aislamiento=1; fase5=1 ;;", source)
        self.assertIn('export POLARIS_AISLAMIENTO="$aislamiento"', source)
        self.assertIn('--setenv=POLARIS_AISLAMIENTO="$aislamiento"', source)
        self.assertIn('echo "aislamiento: $aislamiento"', source)

    def test_isolation_requires_real_vfio_post(self):
        for skip in ("--sin-post", "--sin-vfio"):
            with self.subTest(skip=skip):
                completed = subprocess.run(
                    ["bash", str(LAUNCHER), "--aislamiento", skip],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(completed.returncode, 2, completed.stdout + completed.stderr)
                self.assertIn("requiere POST real y VFIO", completed.stderr)

    def test_reviewer_rejects_missing_p_report(self):
        with tempfile.TemporaryDirectory() as temporary:
            result = pathlib.Path(temporary)
            card = result / "post-real/0000-02-00.0"
            card.mkdir(parents=True)
            (result / "resumen.txt").write_text("post-real: OK\nfin: sin reiniciar 00:00:00\n")
            (result / "sistema.txt").write_text("vmid1: 1\n")
            (card / "post-resumen.txt").write_text("modo: REAL\nerrores de acceso: 0\n")
            missing = subprocess.run(
                ["bash", str(REVIEWER), str(result)],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(missing.returncode, 0, missing.stdout + missing.stderr)
            self.assertIn("sin gfx-resumen.txt", missing.stdout)

    def test_reviewer_rejects_missing_or_incomplete_s(self):
        with tempfile.TemporaryDirectory() as temporary:
            result = pathlib.Path(temporary)
            card = result / "post-real/0000-02-00.0"
            card.mkdir(parents=True)
            (result / "resumen.txt").write_text("post-real: OK\nfin: sin reiniciar 00:00:00\n")
            (result / "sistema.txt").write_text("fase5: 1\naislamiento: 1\n")
            (card / "post-resumen.txt").write_text("modo: REAL\nerrores de acceso: 0\n")
            report = card / "gfx-resumen.txt"
            report.write_text("gfx-P: OK\ngfx-Q: OK\ngfx-R: OK\ngfx-S: OK\n")
            good = subprocess.run(
                ["bash", str(REVIEWER), str(result)],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(good.returncode, 0, good.stdout + good.stderr)
            self.assertIn("0 comparación(es) con diferencias", good.stdout)
            report.write_text("gfx-P: OK\ngfx-Q: OK\ngfx-R: OK\ngfx-S: EMPEZADA\n")
            bad = subprocess.run(
                ["bash", str(REVIEWER), str(result)],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(bad.returncode, 0, bad.stdout + bad.stderr)
            self.assertIn("se pidió --aislamiento y S no pasó", bad.stdout)
            report.unlink()
            missing = subprocess.run(
                ["bash", str(REVIEWER), str(result)],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(missing.returncode, 0, missing.stdout + missing.stderr)
            self.assertIn("sin gfx-resumen.txt", missing.stdout)


if __name__ == "__main__":
    unittest.main()

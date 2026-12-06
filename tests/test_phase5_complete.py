"""Contratos de --fase5-completa: propagación al servicio y revisión de T/U."""
import pathlib
import subprocess
import tempfile
import unittest


ROOT = pathlib.Path(__file__).resolve().parents[1]
LAUNCHER = ROOT / "tools/polaris-linux.sh"
REVIEWER = ROOT / "scripts/revisar-linux.sh"


class Phase5Complete(unittest.TestCase):
    def test_complete_option_enables_every_stage_and_exports_to_service(self):
        source = LAUNCHER.read_text()
        self.assertIn(
            "--fase5-completa) completa=1; aislamiento=1; fase5=1; sweep=1; kcq=1 ;;",
            source,
        )
        for variable in ("POLARIS_VMID_SWEEP", "POLARIS_KCQ"):
            self.assertIn(f'export {variable}=', source)
            self.assertIn(f'--setenv={variable}=', source)
        self.assertIn('echo "sweep: $sweep"', source)
        self.assertIn('echo "kcq: $kcq"', source)
        self.assertIn('echo "completa: $completa"', source)

    def test_new_stages_require_real_vfio_post(self):
        for option in ("--fase5-completa", "--vmid-sweep", "--kcq"):
            for skip in ("--sin-post", "--sin-vfio"):
                with self.subTest(option=option, skip=skip):
                    completed = subprocess.run(
                        ["bash", str(LAUNCHER), option, skip],
                        cwd=ROOT,
                        capture_output=True,
                        text=True,
                        check=False,
                    )
                    self.assertEqual(
                        completed.returncode, 2, completed.stdout + completed.stderr
                    )
                    self.assertIn("requiere POST real y VFIO", completed.stderr)

    def test_complete_option_cannot_mix_with_loads(self):
        completed = subprocess.run(
            ["bash", str(LAUNCHER), "--fase5-completa", "--carga=1"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(completed.returncode, 2, completed.stdout + completed.stderr)
        self.assertIn("corridas separadas", completed.stderr)

    def fixture(self, result, summary):
        card = result / "post-real/0000-02-00.0"
        card.mkdir(parents=True)
        (result / "resumen.txt").write_text("post-real: OK\nfin: sin reiniciar 00:00:00\n")
        (result / "sistema.txt").write_text(
            "fase5: 1\naislamiento: 1\nsweep: 1\nkcq: 1\ncompleta: 1\n"
        )
        (card / "post-resumen.txt").write_text("modo: REAL\nerrores de acceso: 0\n")
        (card / "gfx-resumen.txt").write_text(summary)
        return card

    def review(self, result):
        return subprocess.run(
            ["bash", str(REVIEWER), str(result)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )

    def test_reviewer_accepts_only_complete_t_and_u(self):
        with tempfile.TemporaryDirectory() as temporary:
            result = pathlib.Path(temporary)
            card = self.fixture(
                result,
                "gfx-P: OK\ngfx-Q: OK\ngfx-R: OK\ngfx-S: OK\ngfx-T: OK\ngfx-U: OK\n",
            )
            good = self.review(result)
            self.assertEqual(good.returncode, 0, good.stdout + good.stderr)
            self.assertIn("0 comparación(es) con diferencias", good.stdout)

            report = card / "gfx-resumen.txt"
            report.write_text(
                "gfx-P: OK\ngfx-Q: OK\ngfx-R: OK\ngfx-S: OK\ngfx-T: SALTADO\ngfx-U: OK\n"
            )
            bad = self.review(result)
            self.assertNotEqual(bad.returncode, 0, bad.stdout + bad.stderr)
            self.assertIn("se pidió --vmid-sweep y T no pasó", bad.stdout)

            report.write_text(
                "gfx-P: OK\ngfx-Q: OK\ngfx-R: OK\ngfx-S: OK\ngfx-T: OK\ngfx-U: EMPEZADA\n"
            )
            bad = self.review(result)
            self.assertNotEqual(bad.returncode, 0, bad.stdout + bad.stderr)
            self.assertIn("se pidió --kcq y U no pasó", bad.stdout)

            report.unlink()
            missing = self.review(result)
            self.assertNotEqual(missing.returncode, 0, missing.stdout + missing.stderr)
            self.assertIn("sin gfx-resumen.txt", missing.stdout)

    def test_each_new_flag_rejects_missing_or_incomplete_report(self):
        for system, required, message in (
            ("sweep: 1\n", "gfx-T: OK\n", "se pidió --vmid-sweep y T no pasó"),
            ("kcq: 1\n", "gfx-U: OK\n", "se pidió --kcq y U no pasó"),
        ):
            with self.subTest(system=system), tempfile.TemporaryDirectory() as temporary:
                result = pathlib.Path(temporary)
                card = result / "post-real/0000-02-00.0"
                card.mkdir(parents=True)
                (result / "resumen.txt").write_text(
                    "post-real: OK\nfin: sin reiniciar 00:00:00\n"
                )
                (result / "sistema.txt").write_text(system)
                (card / "post-resumen.txt").write_text(
                    "modo: REAL\nerrores de acceso: 0\n"
                )
                missing = self.review(result)
                self.assertNotEqual(missing.returncode, 0, missing.stdout + missing.stderr)
                self.assertIn("sin gfx-resumen.txt", missing.stdout)

                report = card / "gfx-resumen.txt"
                report.write_text("gfx-P: OK\n")
                incomplete = self.review(result)
                self.assertNotEqual(
                    incomplete.returncode, 0, incomplete.stdout + incomplete.stderr
                )
                self.assertIn(message, incomplete.stdout)

                report.write_text("gfx-P: OK\n" + required)
                good = self.review(result)
                self.assertEqual(good.returncode, 0, good.stdout + good.stderr)


if __name__ == "__main__":
    unittest.main()

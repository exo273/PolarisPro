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
            "--fase5-completa) completa=1; aislamiento=1; fase5=1; sweep=1; kcq=1; kcq2=1; tlb=1; fallos=1 ;;",
            source,
        )
        for variable in ("POLARIS_VMID_SWEEP", "POLARIS_KCQ", "POLARIS_FALLOS"):
            self.assertIn(f'export {variable}=', source)
            self.assertIn(f'--setenv={variable}=', source)
        self.assertIn('echo "sweep: $sweep"', source)
        self.assertIn('echo "kcq: $kcq"', source)
        self.assertIn('echo "fallos: $fallos"', source)
        self.assertIn('echo "completa: $completa"', source)

    def test_new_stages_require_real_vfio_post(self):
        for option in ("--fase5-completa", "--vmid-sweep", "--kcq", "--fallos", "--recuperar"):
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

    def test_recovery_option_is_exported_and_kept_out_of_phase5(self):
        source = LAUNCHER.read_text()
        self.assertIn("--recuperar) recuperar=1 ;;", source)
        self.assertIn('export POLARIS_RECUPERAR="$recuperar"', source)
        self.assertIn('--setenv=POLARIS_RECUPERAR="$recuperar"', source)
        self.assertIn('echo "recuperar: $recuperar"', source)
        # Y resetea la tarjeta: no va dentro de --fase5-completa.
        complete = next(l for l in source.splitlines() if "--fase5-completa)" in l)
        self.assertNotIn("recuperar", complete)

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

    def test_post_reset_diagnostic_is_explicit_and_requires_kcq(self):
        source = LAUNCHER.read_text()
        self.assertIn("diag_post_reset=0", source)
        self.assertIn("--diag-post-reset) diag_post_reset=1 ;;", source)
        self.assertIn('if [ "$diag_post_reset" = 1 ]; then', source)
        self.assertIn("kcq-timeout-plan.txt", source)
        self.assertIn("kcq-post-reset.txt", source)
        self.assertNotIn("kcq-diag-host.txt", source)

        rejected = subprocess.run(
            ["bash", str(LAUNCHER), "--diag-post-reset"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(rejected.returncode, 2, rejected.stdout + rejected.stderr)
        self.assertIn("requiere --kcq", rejected.stderr)

        accepted_option = subprocess.run(
            ["bash", str(LAUNCHER), "--kcq", "--diag-post-reset", "--sin-post"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(accepted_option.returncode, 2, accepted_option.stdout + accepted_option.stderr)
        self.assertIn("requiere POST real y VFIO", accepted_option.stderr)

    def test_w_capture_is_its_own_flag_and_requires_kcq2(self):
        source = LAUNCHER.read_text()
        self.assertIn("--diag-w) diag_w=1 ;;", source)
        self.assertIn('export POLARIS_PRE_FAULT="$pre_fault"', source)
        self.assertIn('--setenv=POLARIS_PRE_FAULT="$pre_fault"', source)
        self.assertIn('echo "diag_w: $diag_w"', source)
        rejected = subprocess.run(
            ["bash", str(LAUNCHER), "--diag-w"],
            cwd=ROOT, capture_output=True, text=True, check=False,
        )
        self.assertEqual(rejected.returncode, 2, rejected.stdout + rejected.stderr)
        self.assertIn("requiere --kcq2", rejected.stderr)
        # Con --kcq2 pasa la validación de flags (falla después por --sin-post).
        accepted = subprocess.run(
            ["bash", str(LAUNCHER), "--kcq2", "--diag-w", "--sin-post"],
            cwd=ROOT, capture_output=True, text=True, check=False,
        )
        self.assertEqual(accepted.returncode, 2)
        self.assertIn("requiere POST real y VFIO", accepted.stderr)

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
                "gfx-J: OK\ngfx-P: OK\ngfx-Q: OK\ngfx-R: OK\ngfx-S: OK\ngfx-T: OK\n"
            "gfx-U: OK (KCQ VMID8 vía runlist MEC: prueba)\n",
            )
            good = self.review(result)
            self.assertEqual(good.returncode, 0, good.stdout + good.stderr)
            self.assertIn("0 comparación(es) con diferencias", good.stdout)

            report = card / "gfx-resumen.txt"
            report.write_text(
                "gfx-P: OK\ngfx-Q: OK\ngfx-R: OK\ngfx-S: OK\ngfx-T: SALTADO\ngfx-U: OK (KCQ VMID8 vía runlist MEC: prueba)\n"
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

    def test_reviewer_rejects_direct_hqd_instead_of_runlist(self):
        with tempfile.TemporaryDirectory() as temporary:
            result = pathlib.Path(temporary)
            self.fixture(
                result,
                "gfx-P: OK\ngfx-Q: OK\ngfx-R: OK\ngfx-S: OK\ngfx-T: OK\n"
                "gfx-U: OK (KCQ VMID1: activación directa)\n",
            )
            reviewed = self.review(result)
            self.assertNotEqual(reviewed.returncode, 0, reviewed.stdout + reviewed.stderr)
            self.assertIn("se pidió --kcq y U no pasó", reviewed.stdout)

    def test_kcq_reviewer_requires_kiq_and_vmid1_controls(self):
        for missing in ("gfx-J: OK\n", "gfx-P: OK\n"):
            with self.subTest(missing=missing), tempfile.TemporaryDirectory() as temporary:
                result = pathlib.Path(temporary)
                summary = "gfx-J: OK\ngfx-P: OK\ngfx-U: OK (KCQ VMID8 vía runlist MEC: prueba)\n"
                self.fixture(result, summary.replace(missing, ""))
                reviewed = self.review(result)
                self.assertNotEqual(reviewed.returncode, 0, reviewed.stdout + reviewed.stderr)
                self.assertIn("se pidió --kcq y el control", reviewed.stdout)

    def test_each_new_flag_rejects_missing_or_incomplete_report(self):
        for system, required, message in (
            ("sweep: 1\n", "gfx-T: OK\n", "se pidió --vmid-sweep y T no pasó"),
            ("kcq: 1\n", "gfx-U: OK (KCQ VMID8 vía runlist MEC: prueba)\n", "se pidió --kcq y U no pasó"),
            ("kcq2: 1\n", "gfx-W: OK\n", "se pidió --kcq2 y W no pasó"),
            ("tlb: 1\n", "gfx-V: OK\n", "se pidió --tlb y V no pasó"),
            ("fallos: 1\n", "gfx-X: OK\n", "se pidió --fallos y X no pasó"),
            ("recuperar: 1\n", "gfx-Y: OK\n", "se pidió --recuperar y Y no pasó"),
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

                report.write_text(
                    ("gfx-J: OK\n" if "kcq: 1" in system else "")
                    + "gfx-P: OK\n"
                    + required
                )
                good = self.review(result)
                self.assertEqual(good.returncode, 0, good.stdout + good.stderr)


if __name__ == "__main__":
    unittest.main()
